use serde::{Deserialize, Serialize};

use crate::battle::PLATOON;
use crate::dispatches::{Conditions, misplace};
use crate::in_charge::InCharge;
use crate::links::RADIO_LASTS_UP_TO;
use crate::platoon::Platoon;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{
    Answer, Carrier, Claim, Dispatches, Location, Officer, Order, Place, Relations, Report,
    SeededRandom, Task, Terrain,
};

pub const PLATOONS: usize = 3;
/// Everyone in a company at the start of a day.
const MEN: usize = PLATOONS * PLATOON;
/// How far a company that gives up goes back by itself, in metres.
const FALLS_BACK: f32 = 1_000.0;
/// Out of touch for this long, a commander writes that nothing has happened.
const WRITES_AT_LEAST_EVERY: u64 = steps_in(60 * 60);
/// Chance that a Report with a mistake in it also puts the platoons in the wrong place.
const MISPLACED: f32 = 0.3;

/// What a company is doing about its last Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stance {
    Defending,
    Attacking,
    /// Going back without stopping to fight.
    Withdrawing,
}

/// Where the platoons of a company are, as one of its Reports says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Whereabouts {
    pub written_at: u64,
    /// Nothing for a platoon that is gone.
    pub platoons: [Option<Place>; PLATOONS],
}

/// A company of three platoons, which the Branch General commands as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub(crate) platoons: Vec<Platoon>,
    pub(crate) stance: Stance,
    /// Where the Staff has put its platoons.
    posts: [Point; PLATOONS],
    /// Men it had when it took up those positions.
    men_here: usize,
    /// An Order to withdraw that its commander hasn't acted on yet.
    withdraws_to: Option<(Place, u64)>,
    dispatches: Dispatches,
    /// One for the start of the day, and then one for each Report.
    whereabouts: Vec<Whereabouts>,
    radio_man_stands: bool,
    radio_breaks_at: u64,
    pub(crate) has_engineers: bool,
    in_charge: InCharge,
    disobeyed_at: Option<u64>,
    /// Whether it still has to report that it got where it was sent.
    is_expected: bool,
}

/// What a company needs to know about the wires to write a Report.
#[derive(Clone, Copy)]
pub(crate) struct Lines<'a> {
    pub now: u64,
    /// Which of the telephones work.
    pub telephones: &'a [bool],
}

impl Unit {
    pub(crate) fn new(
        place: Place,
        officer: Officer,
        relations: &Relations,
        random: &mut SeededRandom,
    ) -> Self {
        let posts = Terrain::summa().positions(place);
        let start = Whereabouts {
            written_at: 0,
            platoons: posts.map(|post| Some(post.into())),
        };
        Self {
            platoons: posts
                .into_iter()
                .map(|post| Platoon::new(PLATOON, post))
                .collect(),
            stance: Stance::Defending,
            posts,
            men_here: MEN,
            withdraws_to: None,
            dispatches: Dispatches::new(random.next_u64(), Task::Defend(place), MEN),
            whereabouts: vec![start],
            radio_man_stands: true,
            radio_breaks_at: random.pick(1..=RADIO_LASTS_UP_TO),
            has_engineers: false,
            in_charge: InCharge::new(officer, relations, random),
            disobeyed_at: None,
            is_expected: false,
        }
    }

    /// Its platoons as they really are, fallen or not.
    pub fn platoons(&self) -> &[Platoon] {
        &self.platoons
    }

    pub fn men(&self) -> usize {
        MEN
    }

    pub fn standing(&self) -> usize {
        self.platoons.iter().map(Platoon::men).sum()
    }

    pub fn losses(&self) -> usize {
        MEN - self.standing()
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

    /// Whether it refused an Order today, or fell back without one.
    pub fn disobeyed(&self) -> bool {
        self.disobeyed_at.is_some()
    }

    /// Where the newest Report that has arrived puts its platoons. Until one does, they are where
    /// they started the day.
    pub fn believed_at(&self, now: u64) -> Whereabouts {
        let reports = self.dispatches.reports().iter();
        let told = reports.zip(&self.whereabouts[1..]);
        told.filter(|(report, _)| report.has_arrived(now))
            .map(|(_, whereabouts)| *whereabouts)
            .max_by_key(|whereabouts| whereabouts.written_at)
            .unwrap_or(self.whereabouts[0])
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
            self.does(self.dispatches.order(now).task, now);
        }
    }

    pub(crate) fn give(&mut self, task: Task, now: u64) {
        self.dispatches.give(task, now);
    }

    pub(crate) fn send_engineers(&mut self, now: u64) {
        self.dispatches.send_engineers(now);
    }

    /// Where its commander is: with the middle platoon, or with whoever is left.
    pub(crate) fn command_post(&self) -> Point {
        let standing = |platoon: &&Platoon| platoon.men > 0;
        let mut platoons = [1, 0, 2].map(|index| &self.platoons[index]).into_iter();
        platoons.find(standing).unwrap_or(&self.platoons[1]).at
    }

    /// The telephone its commander can use, if the wire holds.
    pub(crate) fn telephone(&self) -> Option<usize> {
        const WITHIN: f32 = 500.0;
        let from = self.command_post();
        let distance = |index: usize| from.distance(Terrain::TELEPHONES[index].into());
        (0..Terrain::TELEPHONES.len())
            .filter(|index| distance(*index) <= WITHIN)
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
    }

    /// What would carry a message to or from it right now.
    pub(crate) fn carrier(&self, lines: Lines) -> Carrier {
        if self
            .telephone()
            .is_some_and(|index| lines.telephones[index])
        {
            Carrier::Telephone
        } else if self.radio_man_stands && lines.now < self.radio_breaks_at {
            Carrier::Radio
        } else {
            Carrier::Runner
        }
    }

    pub(crate) fn is_fighting(&self) -> bool {
        self.platoons.iter().any(Platoon::is_fighting)
    }

    /// How far it is from Headquarters, for a runner.
    pub(crate) fn location(&self) -> Location {
        let metres = self.command_post().distance(Terrain::HEADQUARTERS.into());
        Location {
            has_wires: self.telephone().is_some(),
            metres_to_headquarters: metres as u32,
        }
    }

    fn conditions(&self, lines: Lines) -> Conditions {
        let attack = self.is_fighting();
        Conditions {
            now: lines.now,
            carrier: self.carrier(lines),
            trip: self.location().trip(),
            shelling: attack,
            attack,
        }
    }

    /// Whether the runner with this Order should have been back by now.
    pub(crate) fn presumed_lost(&self, order: &Order, now: u64) -> bool {
        order.arrives_at.is_none() && now >= order.leaves_at + self.location().runner_overdue()
    }

    /// The dead send nothing.
    pub(crate) fn report(&mut self, claim: Claim, lines: Lines, random: &mut SeededRandom) {
        if self.standing() == 0 {
            return;
        }
        let losses = self.losses();
        let mut news = self.in_charge.writes(claim, losses);
        news.losses = news.losses.min(MEN);
        let is_lie = self.in_charge.lies_about(claim, losses);
        let conditions = self.conditions(lines);
        self.dispatches.report(news, losses, is_lie, 1, conditions);
        // Whoever hides that they have left writes that they are still there.
        let hides_it = news.claim != claim && news.claim == Claim::Holding;
        let mut platoons = [None; PLATOONS];
        for (index, platoon) in self.platoons.iter().enumerate() {
            let at = if hides_it {
                self.posts[index]
            } else {
                platoon.at
            };
            platoons[index] = (platoon.men > 0).then(|| at.into());
        }
        let reports = self.dispatches.reports();
        let is_wrong = reports[reports.len() - 1].mistake.is_some();
        if is_wrong && random.chance(MISPLACED) {
            platoons = platoons.map(|at| at.map(|at| misplace(at, random)));
        }
        self.whereabouts.push(Whereabouts {
            written_at: lines.now,
            platoons,
        });
    }

    /// Writes if Headquarters has heard nothing for a while.
    pub(crate) fn writes_regularly(&mut self, lines: Lines, random: &mut SeededRandom) {
        let last = self.whereabouts[self.whereabouts.len() - 1].written_at;
        if lines.now >= last + WRITES_AT_LEAST_EVERY {
            self.report(Claim::AllQuiet, lines, random);
        }
    }

    /// What reaches it in this step: a new commander, engineers, and Orders.
    pub(crate) fn receive(
        &mut self,
        lines: Lines,
        relations: &Relations,
        random: &mut SeededRandom,
    ) {
        let now = lines.now;
        self.in_charge.receive_replacement(now, relations, random);
        let engineers = self.dispatches.engineers();
        self.has_engineers |= engineers.is_some_and(|sent| sent.arrives_at == now);
        if !self.dispatches.orders_move(now) {
            return;
        }
        for order in self.dispatches.move_orders(self.conditions(lines)) {
            if order.task == Task::SendReport {
                self.report(self.how_it_is(), lines, random);
                continue;
            }
            // An old Order that was overtaken by a newer one changes nothing, and isn't confirmed.
            if self.dispatches.order(now) != order {
                continue;
            }
            let refuses = self.in_charge.is_against_it(relations, random);
            let answer = if refuses {
                Answer::Refuse
            } else {
                Answer::Obey
            };
            self.in_charge.refuses = refuses;
            self.dispatches.answer = Some(answer);
            self.report(Claim::Received(answer), lines, random);
            if refuses {
                self.disobeyed_at = Some(now);
            } else {
                self.does(order.task, now);
            }
        }
    }

    fn does(&mut self, task: Task, now: u64) {
        self.withdraws_to = None;
        match task {
            Task::Defend(place) => self.goes_to(place, Stance::Defending),
            Task::Attack(place) => self.goes_to(place, Stance::Attacking),
            Task::WithdrawTo(place) if self.stance == Stance::Withdrawing => {
                self.goes_to(place, Stance::Withdrawing);
            }
            Task::WithdrawTo(place) => self.withdraws_to = Some((place, now)),
            Task::HoldUntilDark | Task::HoldUntilNoon | Task::Withdraw | Task::SendReport => {}
        }
    }

    fn goes_to(&mut self, place: Place, stance: Stance) {
        self.posts = Terrain::summa().positions(place);
        self.stance = stance;
        self.is_expected = true;
        self.men_here = self.standing();
        for (platoon, post) in self.platoons.iter_mut().zip(self.posts) {
            if platoon.men > 0 {
                platoon.is_beaten = false;
                platoon.sets_out(post);
            }
        }
    }

    /// Goes back once it is told to, or once its commander has had enough. Returns whether it gave
    /// up by itself.
    pub(crate) fn may_withdraw(&mut self, now: u64) -> bool {
        if self.stance == Stance::Withdrawing || self.standing() == 0 {
            return false;
        }
        let order = self.dispatches.order(now);
        let refuses_to_go = self.in_charge.refuses && matches!(order.task, Task::WithdrawTo(_));
        let ordered_at = if refuses_to_go {
            order.arrives_at
        } else {
            self.withdraws_to.map(|(_, at)| at)
        };
        let losses = self.men_here - self.standing();
        if !self
            .in_charge
            .leaves(now, ordered_at, losses, self.men_here)
        {
            return false;
        }
        let ordered = self.withdraws_to.take();
        let place = ordered.map_or_else(
            || {
                let from = self.command_post();
                let back = Point {
                    north: from.north + FALLS_BACK,
                    ..from
                };
                back.within_the_map().into()
            },
            |(place, _)| place,
        );
        self.goes_to(place, Stance::Withdrawing);
        for platoon in &mut self.platoons {
            platoon.breaks_off(now);
        }
        if ordered.is_none() {
            self.disobeyed_at = Some(now);
        }
        ordered.is_none()
    }

    /// Whether everyone who is left has just stopped where they were sent. A platoon that was thrown
    /// back on the way stops too, and then the company is not in position.
    pub(crate) fn takes_up_positions(&mut self) -> bool {
        let there = |platoon: &Platoon| platoon.men == 0 || platoon.way.is_empty();
        let arrives = self.is_expected && !self.is_fighting() && self.platoons.iter().all(there);
        if arrives {
            self.is_expected = false;
            self.stance = Stance::Defending;
        }
        let at_its_post =
            |(platoon, post): (&Platoon, Point)| platoon.men == 0 || platoon.at == post;
        arrives && self.standing() > 0 && self.platoons.iter().zip(self.posts).all(at_its_post)
    }

    fn how_it_is(&self) -> Claim {
        if self.stance == Stance::Withdrawing {
            Claim::Withdrawing
        } else {
            self.claim_after_an_attack()
        }
    }

    pub(crate) fn claim_after_an_attack(&self) -> Claim {
        self.in_charge
            .claim_after_an_attack(self.men_here - self.standing(), self.men_here)
    }

    pub(crate) fn wire_is_cut(&mut self, now: u64) {
        self.dispatches.wire_is_cut(now);
    }

    /// Its radio man can be among these fallen.
    pub(crate) fn loses(&mut self, fallen: usize, random: &mut SeededRandom) {
        let before = self.standing() + fallen;
        if fallen > 0 && random.chance(fallen as f32 / before as f32) {
            self.radio_man_stands = false;
        }
    }
}
