//! Work for other cores, which goes on while the game does something else.

use std::ops::{Deref, DerefMut};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;

/// Something that one core at a time works on. Whoever wants to look at it waits until that is done.
#[derive(Debug)]
pub(crate) struct Shared<T> {
    state: Mutex<State<T>>,
    is_done: Condvar,
}

#[derive(Debug)]
struct State<T> {
    it: T,
    is_waited_for: bool,
}

/// Someone has it for themselves until they drop this.
#[derive(Debug)]
pub(crate) struct Look<'a, T>(MutexGuard<'a, State<T>>);

type Work = Box<dyn FnOnce() + Send>;

/// Threads that take whatever work is next.
#[derive(Debug)]
pub(crate) struct Crew {
    work: Sender<Work>,
}

/// Wakes whoever waits, also if the work panics.
struct Wakes<'a>(&'a Condvar);

impl Drop for Wakes<'_> {
    fn drop(&mut self) {
        self.0.notify_all();
    }
}

impl<T> Shared<T> {
    pub fn new(it: T) -> Self {
        Self {
            state: Mutex::new(State {
                it,
                is_waited_for: false,
            }),
            is_done: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().expect("a Sector was calculated wrongly")
    }

    /// Waits until nobody works on it any more.
    pub fn look(&self) -> Look<'_, T> {
        let state = self.is_done.wait_while(self.state(), |it| it.is_waited_for);
        Look(state.expect("a Sector was calculated wrongly"))
    }
}

impl<T> Deref for Look<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0.it
    }
}

impl<T> DerefMut for Look<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0.it
    }
}

impl<T: Send + 'static> Shared<T> {
    /// Has the crew do this with it. Until that is done, nobody can look at it.
    pub fn is_worked_on(self: &Arc<Self>, crew: &Crew, work: impl FnOnce(&mut T) + Send + 'static) {
        self.state().is_waited_for = true;
        let its = Arc::clone(self);
        crew.does(move || {
            let _wakes = Wakes(&its.is_done);
            let mut state = its.state();
            work(&mut state.it);
            state.is_waited_for = false;
        });
    }
}

impl Crew {
    pub fn of(threads: usize) -> Self {
        let (work, waiting) = channel::<Work>();
        let waiting = Arc::new(Mutex::new(waiting));
        for _ in 0..threads {
            let waiting = Arc::clone(&waiting);
            thread::spawn(move || {
                while let Some(work) = next(&waiting) {
                    work();
                }
            });
        }
        Self { work }
    }

    fn does(&self, work: impl FnOnce() + Send + 'static) {
        let sent = self.work.send(Box::new(work));
        sent.expect("the crew waits for work");
    }
}

/// Waits for the next work. There is none once the crew isn't needed any more.
fn next(waiting: &Mutex<Receiver<Work>>) -> Option<Work> {
    waiting.lock().ok()?.recv().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_looks_sees_what_has_been_done_in_order() {
        let crew = Crew::of(3);
        let all: Vec<_> = (0..50).map(|it| Arc::new(Shared::new(vec![it]))).collect();
        for round in 1..=3 {
            for its in &all {
                its.is_worked_on(&crew, move |its| its.push(its[0] * round));
            }
            for its in &all {
                assert_eq!(its.look().len(), 1 + round);
            }
        }
        for (it, its) in all.iter().enumerate() {
            assert_eq!(*its.look(), [it, it, 2 * it, 3 * it]);
        }
    }

    #[test]
    #[should_panic(expected = "calculated wrongly")]
    fn nobody_waits_for_ever_for_work_that_went_wrong() {
        let its = Arc::new(Shared::new(0));
        its.is_worked_on(&Crew::of(1), |_| panic!("it goes wrong"));
        its.look();
    }
}
