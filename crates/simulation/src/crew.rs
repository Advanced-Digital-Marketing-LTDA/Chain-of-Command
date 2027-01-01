//! Work for other cores, which goes on while the game does something else.

use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, TryLockError};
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

    /// Whether nobody works on it any more.
    pub fn is_done(&self) -> bool {
        // Whoever works on it holds the lock, unless they haven't begun.
        match self.state.try_lock() {
            Ok(state) => !state.is_waited_for,
            Err(TryLockError::WouldBlock) => false,
            Err(TryLockError::Poisoned(_)) => panic!("a Sector was calculated wrongly"),
        }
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
                    // Whoever looks at what went wrong is told. The thread goes on with everything else.
                    let _ = catch_unwind(AssertUnwindSafe(work));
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
    use std::time::Duration;

    use proptest::prelude::*;

    use super::*;

    /// Longer than any of this takes, so that work that never ends fails a test instead of holding it up.
    const TOO_LONG: Duration = Duration::from_secs(10);

    /// What it looks like, or nothing if whoever looks waits for ever.
    fn seen<T: Clone + Send + 'static>(its: &Arc<Shared<T>>) -> Option<thread::Result<T>> {
        let (tells, told) = channel();
        let its = Arc::clone(its);
        thread::spawn(move || {
            let look = || its.look().clone();
            let seen = catch_unwind(AssertUnwindSafe(look));
            tells.send(seen)
        });
        told.recv_timeout(TOO_LONG).ok()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(ProptestConfig::default().cases.div_ceil(4)))]

        #[test]
        fn whoever_looks_sees_all_that_was_done_to_it(
            threads in 1..5_usize,
            rounds in prop::collection::vec(prop::collection::vec(any::<u32>(), 1..12), 1..5),
            takes in 0..300_u64,
        ) {
            let crew = Crew::of(threads);
            let most = rounds.iter().map(Vec::len).max().unwrap_or(0);
            let all: Vec<_> = (0..most).map(|_| Arc::new(Shared::new(Vec::new()))).collect();
            let mut expected = vec![Vec::new(); most];
            for round in rounds {
                for (which, more) in round.into_iter().enumerate() {
                    all[which].is_worked_on(&crew, move |its| {
                        thread::sleep(Duration::from_micros(takes));
                        its.push(more);
                    });
                    expected[which].push(more);
                }
                for (its, expected) in all.iter().zip(&mut expected) {
                    let seen = seen(its).expect("it is done some time").expect("nothing goes wrong");
                    prop_assert_eq!(&seen, &*expected);
                    // Whoever looks can change it too.
                    its.look().push(0);
                    expected.push(0);
                }
            }
        }

        #[test]
        fn it_is_done_only_once_nobody_works_on_it_any_more(threads in 1..4_usize, works in 1..6_usize) {
            let crew = Crew::of(threads);
            let (goes_on, may_go_on) = channel::<()>();
            let may_go_on = Arc::new(Mutex::new(may_go_on));
            // Some wait for a thread and some are worked on. None of them is done.
            let all: Vec<_> = (0..works).map(|_| Arc::new(Shared::new(()))).collect();
            prop_assert!(all.iter().all(|its| its.is_done()));
            for its in &all {
                let may_go_on = Arc::clone(&may_go_on);
                its.is_worked_on(&crew, move |()| {
                    let _ = may_go_on.lock().map(|it| it.recv());
                });
            }
            thread::sleep(Duration::from_millis(1));
            prop_assert!(!all.iter().any(|its| its.is_done()));
            drop(goes_on);
            for its in &all {
                prop_assert!(seen(its).is_some());
                prop_assert!(its.is_done());
            }
        }

        #[test]
        fn a_crew_does_as_much_at_once_as_it_has_threads(threads in 1..6_usize) {
            let crew = Crew::of(threads);
            let (comes, came) = channel();
            let (goes_on, may_go_on) = channel::<()>();
            let may_go_on = Arc::new(Mutex::new(may_go_on));
            // One more than there are threads, and none of them ends before it may.
            let all: Vec<_> = (0..=threads).map(|_| Arc::new(Shared::new(false))).collect();
            for its in &all {
                let (comes, may_go_on) = (comes.clone(), Arc::clone(&may_go_on));
                its.is_worked_on(&crew, move |its| {
                    comes.send(()).expect("someone counts them");
                    let _ = may_go_on.lock().map(|it| it.recv());
                    *its = true;
                });
            }
            for _ in 0..threads {
                prop_assert!(came.recv_timeout(TOO_LONG).is_ok());
            }
            prop_assert!(came.recv_timeout(Duration::from_millis(5)).is_err());
            drop(goes_on);
            for its in &all {
                prop_assert_eq!(seen(its).and_then(Result::ok), Some(true));
            }
        }

        #[test]
        fn nobody_waits_for_ever_for_work_that_went_wrong(others in 0..5_usize, threads in 1..5_usize) {
            let crew = Crew::of(threads);
            let its = Arc::new(Shared::new(0));
            its.is_worked_on(&crew, |_| std::panic::resume_unwind(Box::new("it goes wrong")));
            let others: Vec<_> = (0..others).map(|it| Arc::new(Shared::new(it))).collect();
            others.iter().for_each(|its| its.is_worked_on(&crew, |its| *its += 1));
            let seen_wrong = seen(&its).expect("nobody waits for ever");
            prop_assert!(seen_wrong.is_err());
            // The rest of the crew goes on with everything else.
            for (it, its) in others.iter().enumerate() {
                prop_assert_eq!(seen(its).and_then(Result::ok), Some(it + 1));
            }
        }
    }
}
