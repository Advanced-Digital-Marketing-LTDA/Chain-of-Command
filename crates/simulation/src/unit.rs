use serde::{Deserialize, Serialize};

use crate::battle::PLATOON;
use crate::dispatches::Conditions;
use crate::in_charge::InCharge;
use crate::links::RADIO_LASTS_UP_TO;
use crate::stretch::PLATOONS;
use crate::war::NOON;
use crate::{
    Answer, Carrier, Claim, Dispatches, Location, Officer, Relations, Report, SeededRandom,
    Stretch, Task,
};

/// Everyone in a unit at the start of a day.
const MEN: usize = PLATOONS * PLATOON;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// At Headquarters, waiting to be sent.
    Reserve,
    Marching {
        to: usize,
        arrives_at: u64,
    },
    /// In the trenches of this stretch.
    Line(usize),
}

/// A company of three platoons, which the Branch General commands as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    standing: usize,
    pub(crate) place: Place,
    /// Where it goes once it is out of the line it is leaving.
    leaves_for: Option<Destination>,
    /// Men it had when it took over the line it is in.
    men_here: usize,
    dispatches: Dispatches,
    radio_man_stands: bool,
    radio_breaks_at: u64,
    has_engineers: bool,
    in_charge: InCharge,
    disobeyed_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Destination {
    Reserve,
    Stretch(usize),
}

impl Unit {
    pub(crate) fn new(
        place: Place,
        officer: Officer,
        relations: &Relations,
        random: &mut SeededRandom,
    ) -> Self {
        let order = match place {
            Place::Line(_) => Task::HoldUntilDark,
            Place::Reserve | Place::Marching { .. } => Task::Withdraw,
        };
        Self {
            standing: MEN,
            place,
            leaves_for: None,
            men_here: MEN,
            dispatches: Dispatches::new(random.next_u64(), order),
            radio_man_stands: true,
            radio_breaks_at: random.pick(1..=RADIO_LASTS_UP_TO),
            has_engineers: false,
            in_charge: InCharge::new(officer, relations, random),
            disobeyed_at: None,
        }
    }

    /// Where it really is.
    pub fn place(&self) -> Place {
        self.place
    }

    pub fn men(&self) -> usize {
        MEN
    }

    pub fn standing(&self) -> usize {
        self.standing
    }

    pub fn losses(&self) -> usize {
        MEN - self.standing
    }

    pub fn dispatches(&self) -> &Dispatches {
        &self.dispatches
    }

    /// Its commander, as Headquarters knows them.
    pub fn officer(&self) -> Officer {
        self.in_charge.officer
    }

    pub fn awaits_a_replacement(&self) -> bool {
        self.in_charge.awaits_a_replacement()
    }

    pub fn lies(&self) -> usize {
        let reports = self.dispatches.reports().iter();
        reports.filter(|report| report.is_lie).count()
    }

    /// Whether it refused an Order today, or left the line against one.
    pub fn disobeyed(&self) -> bool {
        self.disobeyed_at.is_some()
    }

    /// Whether its commander has lied or disobeyed since they took over.
    pub(crate) fn is_guilty(&self) -> bool {
        let since = self.in_charge.since;
        let lied = |report: &Report| report.is_lie && report.written_at >= since;
        self.officer().offended
            || self.disobeyed_at.is_some_and(|at| at >= since)
            || self.dispatches.reports().iter().any(lied)
    }

    /// The commander who leads it the day after.
    pub(crate) fn officer_tomorrow(&self, random: &mut SeededRandom) -> Officer {
        if self.awaits_a_replacement() {
            return Officer::any(random);
        }
        Officer {
            offended: self.is_guilty(),
            ..self.officer()
        }
    }

    /// Those who now lead it do what its commander refused to do.
    pub(crate) fn punish_commander(&mut self, now: u64) {
        let refused = self.in_charge.refuses;
        let replacement_at = self.dispatches.arrives_after_a_march(now);
        self.in_charge.is_punished(replacement_at);
        if refused {
            self.set_out(self.dispatches.order(now).task, now);
        }
    }

    pub(crate) fn give(&mut self, task: Task, now: u64) {
        self.dispatches.give(task, now);
    }

    pub(crate) fn send_engineers(&mut self, now: u64) {
        self.dispatches.send_engineers(now);
    }

    /// What would carry a message to or from it right now.
    pub(crate) fn carrier(&self, now: u64, stretches: &[Stretch]) -> Carrier {
        let telephone = match self.place {
            Place::Reserve => true,
            Place::Line(stretch) => stretches[stretch].has_telephone(),
            Place::Marching { .. } => false,
        };
        if telephone {
            Carrier::Telephone
        } else if self.radio_man_stands && now < self.radio_breaks_at {
            Carrier::Radio
        } else {
            Carrier::Runner
        }
    }

    fn conditions(&self, now: u64, stretches: &[Stretch]) -> Conditions {
        let (trip, attack) = match self.place {
            Place::Reserve => (0, false),
            Place::Marching { to, .. } => (stretches[to].location().trip(), false),
            Place::Line(at) => (
                stretches[at].location().trip(),
                stretches[at].is_under_attack(),
            ),
        };
        Conditions {
            now,
            carrier: self.carrier(now, stretches),
            trip,
            shelling: attack,
            attack,
        }
    }

    /// The dead send nothing.
    pub(crate) fn report(&mut self, claim: Claim, now: u64, stretches: &[Stretch]) {
        if self.standing == 0 {
            return;
        }
        let losses = self.losses();
        let news = self.in_charge.writes(claim, losses);
        let is_lie = self.in_charge.lies_about(losses);
        let conditions = self.conditions(now, stretches);
        self.dispatches.report(news, losses, is_lie, 1, conditions);
    }

    /// What reaches it in this step: a new commander, engineers, and Orders.
    pub(crate) fn receive(
        &mut self,
        now: u64,
        stretches: &[Stretch],
        relations: &Relations,
        random: &mut SeededRandom,
    ) {
        self.in_charge.receive_replacement(now, relations, random);
        let engineers = self.dispatches.engineers();
        self.has_engineers |= engineers.is_some_and(|sent| sent.arrives_at == now);
        if now == 1 && self.in_the_line() && self.in_charge.is_against_it(relations, random) {
            self.refuse(now, stretches);
        }
        if !self.dispatches.orders_move(now) {
            return;
        }
        for order in self.dispatches.move_orders(self.conditions(now, stretches)) {
            if order.task == Task::SendReport {
                let claim = self.how_it_is();
                self.report(claim, now, stretches);
                continue;
            }
            // An old Order that was overtaken by a newer one changes nothing.
            let counts = self.dispatches.order(now) == order;
            if counts {
                self.dispatches.answer = Some(Answer::Obey);
                self.in_charge.refuses = false;
                if self.in_charge.is_against_it(relations, random) {
                    self.refuse(now, stretches);
                    continue;
                }
            }
            self.report(Claim::Received(self.in_charge.answer()), now, stretches);
            if counts {
                self.set_out(order.task, now);
            }
        }
    }

    fn refuse(&mut self, now: u64, stretches: &[Stretch]) {
        self.in_charge.refuses = true;
        self.dispatches.answer = Some(Answer::Refuse);
        self.disobeyed_at = Some(now);
        self.report(Claim::Received(Answer::Refuse), now, stretches);
    }

    /// Outside the line, it does at once what it is told. While it is leaving the line, it goes on to
    /// wherever the newest Order sends it.
    fn set_out(&mut self, task: Task, now: u64) {
        match (self.place, task) {
            (Place::Line(_), Task::TakeOver(to)) if self.is_leaving() => {
                self.leaves_for = Some(Destination::Stretch(to));
            }
            (Place::Line(_), Task::Withdraw) if self.is_leaving() => {
                self.leaves_for = Some(Destination::Reserve);
            }
            (Place::Line(_), _) => {}
            (_, Task::TakeOver(to)) if self.standing > 0 => {
                let arrives_at = self.dispatches.arrives_after_a_march(now);
                self.place = Place::Marching { to, arrives_at };
            }
            (Place::Marching { .. }, Task::Withdraw) => self.place = Place::Reserve,
            _ => {}
        }
    }

    fn in_the_line(&self) -> bool {
        matches!(self.place, Place::Line(_))
    }

    fn how_it_is(&self) -> Claim {
        if self.leaves_for.is_some() || !self.in_the_line() {
            Claim::Withdrawing
        } else {
            self.claim_after_an_attack()
        }
    }

    fn losses_here(&self) -> usize {
        self.men_here - self.standing
    }

    pub(crate) fn claim_after_an_attack(&self) -> Claim {
        self.in_charge
            .claim_after_an_attack(self.losses_here(), self.men_here)
    }

    pub(crate) fn is_leaving(&self) -> bool {
        self.leaves_for.is_some()
    }

    pub(crate) fn has_engineers(&self) -> bool {
        self.has_engineers
    }

    pub(crate) fn wire_is_cut(&mut self, now: u64) {
        self.dispatches.wire_is_cut(now);
    }

    /// Counts who is left of it in the line. Its radio man can be among the fallen.
    pub(crate) fn count(&mut self, standing: usize, random: &mut SeededRandom) {
        let fallen = self.standing - standing;
        if fallen > 0 && random.chance(fallen as f32 / self.standing as f32) {
            self.radio_man_stands = false;
        }
        self.standing = standing;
    }

    /// Whether it now begins to leave the line, by Order or not.
    pub(crate) fn begins_to_leave(&mut self, stretch: usize, now: u64) -> bool {
        let order = self.dispatches.order(now);
        let ordered_at = match order.task {
            Task::HoldUntilNoon => Some(NOON),
            Task::Withdraw => order.arrives_at,
            Task::TakeOver(to) if to != stretch => order.arrives_at,
            Task::TakeOver(_) | Task::HoldUntilDark | Task::SendReport => None,
        };
        let leaves = self
            .in_charge
            .leaves(now, ordered_at, self.losses_here(), self.men_here);
        if !leaves {
            return false;
        }
        let as_ordered = !self.in_charge.refuses && ordered_at.is_some_and(|at| now >= at);
        self.leaves_for = Some(match order.task {
            Task::TakeOver(to) if as_ordered => Destination::Stretch(to),
            _ => Destination::Reserve,
        });
        if !as_ordered {
            self.disobeyed_at = Some(now);
        }
        true
    }

    /// It is out of the line, and goes on to wherever it is going.
    pub(crate) fn is_out_of_the_line(&mut self, now: u64) {
        self.place = match self.leaves_for.take() {
            // The dead go nowhere.
            Some(Destination::Stretch(to)) if self.standing > 0 => Place::Marching {
                to,
                arrives_at: self.dispatches.arrives_after_a_march(now),
            },
            _ => Place::Reserve,
        };
    }

    /// A fresh unit has taken its place in the line. If it was sent to another stretch, it goes there
    /// even if it hadn't begun to leave.
    pub(crate) fn is_relieved(&mut self, now: u64) {
        let has_begun = self.is_leaving();
        match (self.place, self.dispatches.order(now).task) {
            (Place::Line(here), Task::TakeOver(to))
                if to != here && !has_begun && !self.in_charge.refuses =>
            {
                self.leaves_for = Some(Destination::Stretch(to));
            }
            _ => {}
        }
        self.is_out_of_the_line(now);
    }

    pub(crate) fn takes_over(&mut self, stretch: usize) {
        self.place = Place::Line(stretch);
        self.men_here = self.standing;
    }
}

/// How long a runner is waited for, wherever he was sent.
pub(crate) fn runner_overdue(stretches: &[Stretch]) -> u64 {
    let trips = stretches.iter().map(Stretch::location);
    trips
        .map(|location: Location| location.runner_overdue())
        .max()
        .expect("a sector has stretches")
}
