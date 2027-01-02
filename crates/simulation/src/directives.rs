//! What the generals above a division order it to do, and what its general earns or loses by doing so or
//! by doing something else.

use serde::{Deserialize, Serialize};

use crate::day::HOUR;
use crate::points::TAKEN_WITHIN;
use crate::sector::Sector;
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::Unit;
use crate::{Alert, Ending, Land, Line, Place, Relations, Side, Task};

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
    /// Take over the line of another division, which is this one.
    Relieve(Land),
    /// Leave the front, and fill up around this place.
    FillUp(Place),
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
    /// It has just arrived at the front.
    Arrives,
    /// It has lost too many men to stay at the front.
    IsBroken,
    /// Another division has.
    OneIsBroken,
    /// The player wants it, who is the Corps General.
    CorpsWantsIt,
    /// The player wants it, who is the General of the Army.
    ArmyWantsIt,
    /// The player wants it, who is or was the Supreme Commander.
    SupremeCommanderWantsIt,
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
        !self.roll.above.is_empty()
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

    /// The army takes the division into its reserve, where nothing from before counts any more. Everyone goes back
    /// to the line that it holds.
    pub(crate) fn waits_in_the_reserve(&mut self) {
        self.directives.clear();
        let holds = Goal::Hold(self.land.line());
        self.is_directed(0, (holds, Reason::ArmyWantsIt), 0);
    }

    /// The player writes the division an Order as its Corps General. Its general hears of it later.
    pub(crate) fn is_ordered_by_the_corps(&mut self, goal: Goal) -> EventId {
        self.trace.acts_as_the_player();
        let id = self.decides(Who::Above(0), What::Directs(goal, Reason::CorpsWantsIt));
        self.trace.has_acted();
        id
    }

    /// The general does what the Corps General has written.
    pub(crate) fn takes_it_up(&mut self, goal: Goal, written_at: u64, event: EventId) {
        self.directives.push(Directive {
            goal,
            reason: Reason::CorpsWantsIt,
            from: 0,
            written_at,
            arrives_at: self.steps,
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
            Goal::Relieve(land) => self.is_at_the_line(land),
            Goal::FillUp(place) => self.is_at_the_camps(place),
            Goal::Attack(place) => {
                let is_sent = |unit: &&Unit| {
                    let orders = unit.dispatches().orders().iter();
                    let mut since = orders.filter(|order| order.written_at >= it.arrives_at);
                    since.any(|order| {
                        matches!(order.asked, Task::Attack(to)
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
                Goal::Relieve(_) | Goal::FillUp(_) => holds_out,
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::SectorCommand;
    use crate::war::steps_in;

    const MINUTE: u64 = steps_in(60);

    /// A division that holds any of its lines, and another line that it has or the same one.
    fn a_division() -> impl Strategy<Value = (Sector, Line)> {
        let which = any::<prop::sample::Index>;
        (
            prop::sample::select(Land::on_the_first_day()),
            which(),
            which(),
            0..9_u64,
        )
            .prop_map(|(land, holds, other, seed)| {
                let lines = land.lines();
                let sector = Sector::at(*holds.get(&lines), seed);
                (sector, other.get(&lines).line())
            })
    }

    fn an_ending() -> impl Strategy<Value = (Ending, bool)> {
        let ending = prop::sample::select(vec![Ending::Held, Ending::Overrun, Ending::GivenUp]);
        (ending, any::<bool>())
    }

    fn gets(sector: &mut Sector, goal: Goal) {
        sector.is_directed(0, (goal, Reason::StandFast), 0);
        sector.directives_arrive();
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        #[test]
        fn an_order_counts_once_it_is_here_and_is_judged_once_there_was_time_for_it(
            (mut sector, line) in a_division(), (ending, few_fell) in an_ending(),
            takes in 0..120_u64, waits in 0..24 * 60_u64,
        ) {
            let goal = Goal::Hold(line);
            sector.is_directed(0, (goal, Reason::StandFast), takes * MINUTE);
            sector.steps += waits * MINUTE;
            prop_assert_eq!(sector.directives_arrive().is_some(), waits >= takes);
            prop_assert_eq!(sector.goal(), (waits >= takes).then_some(goal));
            // Nobody hears of it a second time.
            prop_assert_eq!(sector.directives_arrive(), None);
            let changed = sector.is_judged_by_those_above(ending, few_fell);
            let had_time = waits * MINUTE >= takes * MINUTE + HAS_TIME_FOR_IT;
            prop_assert_eq!(sector.judged().len(), usize::from(had_time));
            prop_assert_eq!(changed != 0, had_time);
            let goal = sector.goal();
            sector.is_judged_by_those_above(ending, few_fell);
            prop_assert!(!had_time || sector.judged().is_empty());
            prop_assert_eq!(sector.goal(), goal);
        }

        #[test]
        fn a_general_obeys_by_holding_the_line_that_they_were_told_to(
            (mut sector, line) in a_division(), (ending, few_fell) in an_ending(),
        ) {
            gets(&mut sector, Goal::Hold(line));
            sector.steps += HAS_TIME_FOR_IT;
            let changed = sector.is_judged_by_those_above(ending, few_fell);
            let it = sector.judged()[0];
            let holds = sector.land.line();
            prop_assert_eq!(it.was_obeyed, holds == line);
            let ends_well = ending == Ending::Held && few_fell;
            // Whoever gives up more ground than they were told to is never right.
            prop_assert_eq!(it.went_well, ends_well && holds <= line);
            prop_assert_eq!(changed > 0, it.went_well);
            prop_assert_eq!(changed, it.standing);
        }

        /// The same day costs nothing if those above have come to want what the general did anyway.
        #[test]
        fn whoever_ignored_an_order_is_right_if_a_newer_one_says_so(
            (mut sector, line) in a_division(), (ending, few_fell) in an_ending(),
        ) {
            let holds = sector.land.line();
            gets(&mut sector, Goal::Hold(line));
            gets(&mut sector, Goal::Hold(holds));
            sector.steps += HAS_TIME_FOR_IT;
            sector.is_judged_by_those_above(ending, few_fell);
            let it = sector.judged()[0];
            prop_assert!(it.went_well || it.was_obeyed);
        }

        #[test]
        fn sending_more_companies_to_a_place_never_disobeys_an_attack(
            seed in 0..9_u64, which in any::<prop::sample::Index>(), sent in 0..6_usize,
        ) {
            let mut sector = Sector::at(*which.get(Land::on_the_first_day()), seed);
            let sent = sent.min(sector.land.companies());
            let place = which.get(&sector.land.points).place;
            let is_it = |at| at == Point::from(place);
            sector.holders.change(|side, at, _| side == Side::Soviets && is_it(at));
            gets(&mut sector, Goal::Attack(place));
            let it = *sector.directives().next_back().unwrap();
            let mut obeyed = vec![sector.does(&it)];
            for unit in 0..sent {
                sector.command(SectorCommand::Order { unit, task: Task::Attack(place) });
                obeyed.push(sector.does(&it));
            }
            prop_assert!(!obeyed[0]);
            prop_assert!(obeyed.is_sorted());
            prop_assert_eq!(obeyed[sent], sent >= COMPANIES_THAT_ATTACK);
        }
    }
}
