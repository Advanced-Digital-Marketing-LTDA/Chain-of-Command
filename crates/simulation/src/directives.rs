//! What the generals above a division order it to do, and what its general earns or loses by doing so or
//! by doing something else.

use serde::{Deserialize, Serialize};

use crate::day::HOUR;
use crate::points::TAKEN_WITHIN;
use crate::sector::Sector;
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::Unit;
use crate::{Alert, Ending, Line, Place, Relations, Side, Task};

/// Nobody is judged by an Order that they have had for less than this.
const HAS_TIME_FOR_IT: u64 = 12 * HOUR;
/// An Order to attack a place is carried out by at least so many companies that are sent this close to it, in
/// metres.
const COMPANIES_THAT_ATTACK: usize = 3;
const SENT_THERE: f32 = 1_000.0;

/// What a division has to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    /// Hold this line, and go there first if it is somewhere else.
    Hold(Line),
    /// Take this place from the enemy.
    Attack(Place),
}

/// Why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    /// Nothing calls for anything else.
    StandFast,
    /// The enemy has been behind the line for days, and is stronger.
    BrokenThrough,
    /// The divisions beside it have gone back, and it would be alone.
    NeighboursWentBack,
    /// What was lost can be taken back.
    CanBeTakenBack,
    /// The enemy is so weak that the line can move forward.
    EnemyIsWeak,
    /// Another division can't hold out alone.
    HelpsANeighbour,
}

/// An Order from a general above the division.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Directive {
    pub goal: Goal,
    pub reason: Reason,
    /// Who gave it, among those above the Division General from the closest to the highest.
    pub from: usize,
    pub written_at: u64,
    pub arrives_at: u64,
    /// The last thing in the trace that has happened to it.
    event: EventId,
    has_arrived: bool,
    is_judged: bool,
}

/// How an Order from above has turned out for the Division General.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judged {
    pub goal: Goal,
    pub was_obeyed: bool,
    pub went_well: bool,
    pub standing: i32,
}

impl Sector {
    /// Whether anyone above commands the Division General, as on the whole front.
    pub(crate) fn has_generals_above(&self) -> bool {
        !self.land.finns.above.is_empty()
    }

    /// Every Order from above that has arrived, the newest last.
    pub fn directives(&self) -> impl DoubleEndedIterator<Item = &Directive> {
        self.directives.iter().filter(|it| it.has_arrived)
    }

    /// What the division has to do now, if anyone above it has ordered anything.
    pub fn goal(&self) -> Option<Goal> {
        self.directives().next_back().map(|it| it.goal)
    }

    /// What the last day has changed, Order by Order.
    pub fn judged(&self) -> &[Judged] {
        &self.judged
    }

    /// One of those above the Division General writes them an Order, which takes so long to arrive.
    pub(crate) fn is_directed(&mut self, from: usize, (goal, reason): (Goal, Reason), takes: u64) {
        let because = self.trace.why_all([Thing::Day, Thing::Directive]);
        let event = self.happens(Who::Above(from), What::Directs(goal, reason), because);
        self.directives.push(Directive {
            goal,
            reason,
            from,
            written_at: self.steps,
            arrives_at: self.steps + takes,
            event,
            has_arrived: false,
            is_judged: false,
        });
    }

    /// Reads whatever has arrived from above. Returns the alert for an Order that changes anything.
    pub(crate) fn directives_arrive(&mut self) -> Option<Alert> {
        let before = self.goal();
        for index in 0..self.directives.len() {
            let it = self.directives[index];
            if it.has_arrived || it.arrives_at > self.steps {
                continue;
            }
            let id = self.happens(Who::General, What::IsDirected(it.goal), [it.event]);
            self.trace.is_because(Thing::Directive, [id]);
            let its = &mut self.directives[index];
            (its.has_arrived, its.event) = (true, id);
        }
        (self.goal() != before).then_some(Alert::Directed)
    }

    /// Whether the division does what it was told.
    fn does(&self, it: &Directive) -> bool {
        match it.goal {
            Goal::Hold(line) => self.land.line() == line,
            Goal::Attack(place) => {
                let is_sent = |unit: &&Unit| {
                    let orders = unit.dispatches().orders().iter();
                    let mut since = orders.filter(|order| order.written_at >= it.arrives_at);
                    since.any(|order| {
                        matches!(order.task, Task::Attack(to)
                            if Point::from(to).distance(place.into()) <= SENT_THERE)
                    })
                };
                let sent = self.units.iter().filter(is_sent).count();
                self.is_ours(place) || sent >= COMPANIES_THAT_ATTACK
            }
        }
    }

    /// Whether the Finns have this place, which can belong to another division.
    fn is_ours(&self, place: Place) -> bool {
        let own = self.holders().find(|(point, _)| point.place == place);
        own.map_or_else(
            || {
                let platoons = self.units.iter().flat_map(Unit::platoons);
                let mut there = platoons.filter(|it| it.men > 0);
                there.any(|it| it.at.distance(place.into()) <= TAKEN_WITHIN)
                    && !self.soviets_within(TAKEN_WITHIN, place.into())
            },
            |(_, holder)| holder == Side::Finns,
        )
    }

    /// What the day does to the Standing of the general, Order by Order. Whoever ignores one is right if it
    /// ends well, or if the generals above have come to want the same since.
    pub(crate) fn is_judged_by_those_above(&mut self, ending: Ending, few_fell: bool) -> i32 {
        let holds_out = ending == Ending::Held && few_fell;
        let newest = self.directives().next_back().copied();
        let is_due = |it: &Directive| {
            it.has_arrived && !it.is_judged && self.steps >= it.arrives_at + HAS_TIME_FOR_IT
        };
        let judged = self.directives.iter().filter(|it| is_due(it)).map(|it| {
            let was_obeyed = self.does(it);
            let went_well = match it.goal {
                Goal::Attack(place) if was_obeyed => self.is_ours(place),
                Goal::Attack(_) => holds_out,
                // Nobody may give up ground that they were told to hold.
                Goal::Hold(line) => holds_out && self.land.line() <= line,
            };
            let is_wanted_now = newest.is_some_and(|new| new.goal != it.goal && self.does(&new));
            let went_well = went_well || !was_obeyed && is_wanted_now;
            Judged {
                goal: it.goal,
                was_obeyed,
                went_well,
                standing: Relations::judge_an_order(was_obeyed, went_well),
            }
        });
        self.judged = judged.collect();
        let now = self.steps;
        for it in &mut self.directives {
            it.is_judged |= it.has_arrived && now >= it.arrives_at + HAS_TIME_FOR_IT;
        }
        // Only the newest one still counts once it is judged.
        let last = self.directives.iter().rposition(|it| it.has_arrived);
        let mut index = 0;
        self.directives.retain(|it| {
            let stays = !it.is_judged || Some(index) == last;
            index += 1;
            stays
        });
        self.judged.iter().map(|it| it.standing).sum()
    }
}
