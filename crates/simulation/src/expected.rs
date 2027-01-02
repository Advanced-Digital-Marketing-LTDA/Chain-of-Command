//! Every link that the rules promise: what should lead to what, between which levels of command. Compared
//! with what has really happened, each one works, has never happened or has no effect. Something that
//! happens for a reason that isn't here is a link that nobody expects.

mod list;

use std::collections::BTreeSet;

use crate::trace::Happening;
use crate::{EventId, Trace, What, Who};

use list::LINKS;

type Fits = fn(&Happening) -> bool;

/// Something that should lead straight to something else.
pub struct Expected {
    pub from: Level,
    pub to: Level,
    /// What happens, and what should come of it, in plain words.
    pub cause: &'static str,
    pub effect: &'static str,
    is_cause: Fits,
    is_effect: Fits,
}

/// Who does something or to whom it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The generals above the division.
    Above,
    General,
    /// The commanders of regiments and battalions.
    Superior,
    Company,
    Platoon,
    Squad,
    Tanks,
    SovietCommander,
    Soviets,
}

/// How often a link had a cause, and how often something came of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Times {
    pub causes: usize,
    pub led_on: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Working,
    NeverHappened,
    WithoutEffect,
}

impl Level {
    pub fn of(who: Who) -> Self {
        match who {
            Who::Above(_) | Who::SupremeCommander => Self::Above,
            Who::General => Self::General,
            Who::Superior(_) => Self::Superior,
            Who::Company(_) => Self::Company,
            Who::Platoon(..) => Self::Platoon,
            Who::Squad(..) => Self::Squad,
            Who::Tanks(_) => Self::Tanks,
            Who::SovietCommander => Self::SovietCommander,
            Who::Soviets(_) => Self::Soviets,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Above => "General above the division",
            Self::General => "Branch General",
            Self::Superior => "Regiment or battalion commander",
            Self::Company => "Company",
            Self::Platoon => "Platoon",
            Self::Squad => "Squad",
            Self::Tanks => "Tank company",
            Self::SovietCommander => "Soviet commander",
            Self::Soviets => "Soviet group",
        }
    }
}

impl Times {
    pub fn status(self) -> Status {
        match self {
            Self { causes: 0, .. } => Status::NeverHappened,
            Self { led_on: 0, .. } => Status::WithoutEffect,
            _ => Status::Working,
        }
    }

    pub fn and(self, other: Self) -> Self {
        Self {
            causes: self.causes + other.causes,
            led_on: self.led_on + other.led_on,
        }
    }
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::NeverHappened => "never happened",
            Self::WithoutEffect => "without effect",
        }
    }
}

impl Expected {
    fn begins_with(&self, event: &Happening) -> bool {
        Level::of(event.who) == self.from && (self.is_cause)(event)
    }

    fn ends_with(&self, event: &Happening) -> bool {
        Level::of(event.who) == self.to && (self.is_effect)(event)
    }
}

pub fn expected() -> &'static [Expected] {
    LINKS
}

/// How each of the links on the list has done in this War, in the same order.
pub fn followed(trace: &Trace) -> Vec<Times> {
    let of = |link: &Expected| {
        let begins = trace.all().filter(|(_, event)| link.begins_with(event));
        let causes: BTreeSet<EventId> = begins.map(|(id, _)| id).collect();
        let effects = trace.all().filter(|(_, event)| link.ends_with(event));
        let led_on: BTreeSet<EventId> = effects
            .flat_map(|(_, event)| event.causes.iter().copied())
            .filter(|cause| causes.contains(cause))
            .collect();
        Times {
            causes: causes.len(),
            led_on: led_on.len(),
        }
    };
    LINKS.iter().map(of).collect()
}

/// Everything that has happened for none of the reasons on the list. The beginning of the War and what
/// the player decides need none, and neither does what came of events that are forgotten.
pub fn unexpected(trace: &Trace) -> impl Iterator<Item = (EventId, &Happening)> {
    trace.all().filter(|(_, event)| {
        let links = || LINKS.iter().filter(|link| link.ends_with(event));
        let mut known = event.causes.iter().filter_map(|id| trace.known(*id));
        !event.by_the_player
            && event.what != What::Begins
            && known.clone().count() == event.causes.len()
            && !known.any(|cause| links().any(|link| link.begins_with(cause)))
    })
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::Task;

    const COMPANY: Who = Who::Company(1);
    const HOLD: What = What::Orders(COMPANY, Task::Hold);

    fn times(trace: &Trace, effect: &str) -> Times {
        let of = |link: &Expected| link.effect == effect && link.from == Level::General;
        let number = LINKS.iter().position(of).expect("it is on the list");
        followed(trace)[number]
    }

    proptest! {
        /// However many Orders there are and whoever gets them, each counts once, and only if it reaches
        /// the company it was for.
        #[test]
        fn a_link_works_as_often_as_something_comes_of_its_cause(
            arrivals in vec(vec(any::<bool>(), 0..4), 0..20),
        ) {
            let mut trace = Trace::default();
            for arrivals in &arrivals {
                let order = trace.happens(0, Who::General, HOLD, []);
                for is_for_them in arrivals {
                    let who = if *is_for_them { COMPANY } else { Who::Platoon(1, 0) };
                    trace.happens(1, who, What::OrderArrives(Task::Hold), [order]);
                }
            }
            // One without a cause says nothing about any Order.
            trace.happens(2, COMPANY, What::OrderArrives(Task::Hold), []);
            let causes = arrivals.len();
            let led_on = arrivals.iter().filter(|it| it.contains(&true)).count();
            let times = times(&trace, "the Order arrives");
            prop_assert_eq!(times, Times { causes, led_on });
            let status = match (causes, led_on) {
                (0, _) => Status::NeverHappened,
                (_, 0) => Status::WithoutEffect,
                _ => Status::Working,
            };
            prop_assert_eq!(times.status(), status);
            let twice = Times { causes: 2 * causes, led_on: 2 * led_on };
            prop_assert_eq!(times.and(times), twice);
        }
    }

    /// Why an Order arrives in a made-up War.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Reason {
        Order,
        /// Nobody expects an Order to arrive because the War began.
        Beginning,
        Nothing,
        OrderAndBeginning,
        Player,
    }

    proptest! {
        /// One reason on the list is enough. The player needs none, and what is forgotten isn't held
        /// against anyone.
        #[test]
        fn only_what_has_no_reason_on_the_list_is_unexpected(
            reasons in vec(prop::sample::select(vec![
                Reason::Order,
                Reason::Beginning,
                Reason::Nothing,
                Reason::OrderAndBeginning,
                Reason::Player,
            ]), 0..12),
            forgets: bool,
        ) {
            let mut trace = Trace::default();
            let begins = trace.happens(0, Who::General, What::Begins, []);
            let order = trace.happens(0, Who::General, HOLD, [begins]);
            let mut strange = Vec::new();
            for reason in reasons {
                let causes = match reason {
                    Reason::Order => vec![order],
                    Reason::Beginning => vec![begins],
                    Reason::OrderAndBeginning => vec![begins, order],
                    Reason::Nothing | Reason::Player => Vec::new(),
                };
                if reason == Reason::Player {
                    trace.acts_as_the_player();
                }
                let id = trace.decides(5, COMPANY, What::OrderArrives(Task::Hold), causes);
                trace.has_acted();
                let is_known = !forgets || reason == Reason::Nothing;
                if matches!(reason, Reason::Beginning | Reason::Nothing) && is_known {
                    strange.push(id);
                }
            }
            if forgets {
                trace.forgets_before(5);
            }
            let found: Vec<EventId> = unexpected(&trace).map(|(id, _)| id).collect();
            prop_assert_eq!(found, strange);
        }
    }

    #[test]
    fn the_list_names_every_link_once() {
        let named = LINKS.iter().map(|it| (it.from, it.cause, it.to, it.effect));
        assert_eq!(named.collect::<BTreeSet<_>>().len(), LINKS.len());
        for name in LINKS.iter().flat_map(|it| [it.from.name(), it.to.name()]) {
            assert!(!name.is_empty());
        }
    }
}
