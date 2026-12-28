use serde::{Deserialize, Serialize};

use crate::battle::PLATOON;
use crate::dispatches::{Conditions, misplace};
use crate::in_charge::InCharge;
use crate::links::RADIO_LASTS_UP_TO;
use crate::morale::Morale;
use crate::platoon::Platoon;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{
    Answer, Carrier, Claim, Dispatches, Location, Officer, Order, Place, Relations, Report,
    SeededRandom, Task, Terrain,
};

pub const PLATOONS: usize = 3;
/// Everyone in a company on the first day.
const MEN: usize = PLATOONS * PLATOON;
/// How far a company that gives up goes back by itself, in metres.
const FALLS_BACK: f32 = 1_000.0;
/// Out of touch for this long, a commander writes that nothing has happened.
const WRITES_AT_LEAST_EVERY: u64 = steps_in(60 * 60);
/// At midnight, Reports older than this are put away.
const KEEPS_REPORTS_FOR: u64 = steps_in(6 * 60 * 60);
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
    /// How long its engineers have worked on a destroyed bunker.
    pub(crate) worked_on_a_bunker: u64,
    /// Everyone who has ever been in it.
    men: usize,
    /// When this day began.
    day_began: u64,
    /// Its losses before this day.
    lost_before: usize,
    in_charge: InCharge,
    disobeyed_at: Option<u64>,
    /// Whether it still has to report that it got where it was sent.
    is_expected: bool,
}

/// What a company needs to know about the wires to write a Report.
#[derive(Clone, Copy)]
pub(crate) struct Lines<'a> {
    pub now: u64,
    /// The telephone wires that are cut.
    pub cut_wires: &'a [Option<u64>],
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
                .map(|post| Platoon::new(PLATOON, post, Morale::usual(relations.trust, 1.0)))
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
            worked_on_a_bunker: 0,
            men: MEN,
            day_began: 0,
            lost_before: 0,
            in_charge: InCharge::new(officer, relations, random),
            disobeyed_at: None,
            is_expected: false,
        }
    }

    /// Its platoons as they really are, fallen or not.
    pub fn platoons(&self) -> &[Platoon] {
        &self.platoons
    }

    /// Everyone who has ever been in it, fallen or not.
    pub fn men(&self) -> usize {
        self.men
    }

    pub fn standing(&self) -> usize {
        self.platoons.iter().map(Platoon::men).sum()
    }

    /// Everyone who is left, even if they have run.
    pub(crate) fn everyone(&self) -> usize {
        self.platoons.iter().map(Platoon::everyone).sum()
    }

    pub fn losses(&self) -> usize {
        self.men - self.everyone()
    }

    pub fn losses_today(&self) -> usize {
        self.losses() - self.lost_before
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

    /// The lies it has written today.
    pub fn lies(&self) -> usize {
        let reports = self.dispatches.reports().iter();
        let today = reports.filter(|report| report.written_at >= self.day_began);
        today.filter(|report| report.is_lie).count()
    }

    /// Whether it refused an Order today, or fell back without one.
    pub fn disobeyed(&self) -> bool {
        self.disobeyed_at.is_some_and(|at| at >= self.day_began)
    }

    /// Where the newest Report that has arrived puts its platoons. Until one does, they are where
    /// they started.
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

    /// A new day begins. Platoons that were thrown back return to their company in the dark.
    pub(crate) fn new_day(&mut self, now: u64, relations: &Relations, random: &mut SeededRandom) {
        self.day_began = now;
        self.lost_before = self.losses();
        self.in_charge.officer.offended = self.is_guilty();
        self.puts_away_reports(now);
        self.in_charge.sleeps_on_it(relations, random);
        self.men_here = self.everyone();
        for (platoon, post) in self.platoons.iter_mut().zip(self.posts) {
            let is_led =
                platoon.men > 0 && !platoon.is_fighting() && !platoon.flees && !platoon.by_hand;
            if self.stance == Stance::Defending && is_led {
                platoon.is_beaten = false;
                platoon.sets_out(post);
            }
        }
    }

    fn puts_away_reports(&mut self, now: u64) {
        let known = self.believed_at(now);
        let kept = self
            .dispatches
            .puts_away(now.saturating_sub(KEEPS_REPORTS_FOR), now);
        let whereabouts = kept.iter().zip(&self.whereabouts[1..]);
        let whereabouts = whereabouts.filter(|(kept, _)| **kept).map(|(_, it)| *it);
        self.whereabouts = std::iter::once(known).chain(whereabouts).collect();
    }

    /// Where a new man is needed most: the platoon with the fewest who isn't in a fight. A platoon
    /// that is gone is raised again, but not a company.
    pub(crate) fn weakest_platoon(&self) -> Option<usize> {
        let needy = |index: &usize| {
            let platoon = &self.platoons[*index];
            platoon.men < PLATOON && !platoon.is_fighting()
        };
        (0..PLATOONS)
            .filter(|_| self.standing() > 0)
            .filter(needy)
            .min_by_key(|index| self.platoons[*index].men)
    }

    /// Its platoons calm down while they don't fight, and go back to their posts once they can be led
    /// again.
    pub(crate) fn rests(&mut self, steps: u64, usual: Morale, fear: i32) {
        for (platoon, post) in self.platoons.iter_mut().zip(self.posts) {
            if !platoon.is_fighting() && platoon.rests(steps, usual, fear) {
                platoon.is_beaten = false;
                platoon.sets_out(post);
            }
        }
    }

    /// Where the Staff wants this platoon.
    pub(crate) fn post(&self, platoon: usize) -> Point {
        self.posts[platoon]
    }

    /// A squad has joined one of its platoons.
    pub(crate) fn men_join(&mut self, men: usize) {
        self.men += men;
        self.men_here += men;
        self.dispatches.men_join(men);
    }

    pub(crate) fn man_joins(&mut self, platoon: usize, morale: Morale) {
        let at = self.command_post();
        let joined = &mut self.platoons[platoon];
        if joined.men == 0 {
            let away = joined.away;
            *joined = Platoon {
                away,
                ..Platoon::new(0, at, morale)
            };
        }
        joined.morale.is_joined(joined.men);
        joined.men += 1;
        self.men_join(1);
    }

    /// Whoever brings new men brings a radio too, and shows one of them how it works.
    pub(crate) fn gets_a_radio(&mut self, now: u64, random: &mut SeededRandom) {
        self.radio_man_stands = true;
        self.radio_breaks_at = self
            .radio_breaks_at
            .max(now + random.pick(1..=RADIO_LASTS_UP_TO));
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
            .is_some_and(|index| lines.cut_wires[index].is_none())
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
        news.losses = news.losses.min(self.men);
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

    /// When it next hears something, or Headquarters hears from it.
    pub(crate) fn next_event(&self, now: u64) -> u64 {
        let messages = self.dispatches.next_event(now);
        let replacement = self.in_charge.replacement_at.filter(|at| *at > now);
        replacement.map_or(messages, |at| messages.min(at))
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
            Task::HoldUntilDark
            | Task::HoldUntilNoon
            | Task::Hold
            | Task::Withdraw
            | Task::SendReport => {}
        }
    }

    fn goes_to(&mut self, place: Place, stance: Stance) {
        self.posts = Terrain::summa().positions(place);
        self.stance = stance;
        self.is_expected = true;
        self.men_here = self.everyone();
        for (platoon, post) in self.platoons.iter_mut().zip(self.posts) {
            if platoon.men > 0 && !platoon.flees && !platoon.by_hand {
                platoon.is_beaten = false;
                platoon.sets_out(post);
            }
        }
    }

    /// Once most of its platoons have run, the others run too. Returns whether they did just now.
    pub(crate) fn breaks(&mut self) -> bool {
        let flee = |platoon: &&Platoon| platoon.flees || platoon.men == 0;
        let calm = PLATOONS - self.platoons.iter().filter(flee).count();
        calm == 1
            && self
                .platoons
                .iter()
                .any(|platoon| platoon.flees && platoon.men > 0)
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
        let losses = self.men_here - self.everyone();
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
        for platoon in self.platoons.iter_mut().filter(|it| !it.by_hand) {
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
        let there =
            |platoon: &Platoon| platoon.men == 0 || platoon.way.is_empty() || platoon.by_hand;
        let arrives = self.is_expected && !self.is_fighting() && self.platoons.iter().all(there);
        if arrives {
            self.is_expected = false;
            self.stance = Stance::Defending;
        }
        let at_its_post =
            |(it, post): (&Platoon, Point)| it.men == 0 || it.at == post || it.by_hand;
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
            .claim_after_an_attack(self.men_here - self.everyone(), self.men_here)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sector;

    #[test]
    fn beaten_platoons_go_back_to_their_posts_at_midnight() {
        let mut unit = Sector::new(1).units()[1].clone();
        for platoon in &mut unit.platoons {
            platoon.is_beaten = true;
            platoon.at.north += 800.0;
        }
        unit.platoons[1].flees = true;
        unit.platoons[2].by_hand = true;
        let everyone = unit.standing();
        unit.platoons[0].men_run(5);
        unit.new_day(0, &Relations::new(1), &mut SeededRandom::new(1));
        let beaten: Vec<bool> = unit.platoons.iter().map(|it| it.is_beaten).collect();
        assert_eq!(beaten, [false, true, true]);
        let moves: Vec<bool> = unit.platoons.iter().map(Platoon::is_on_the_way).collect();
        assert_eq!(moves, [true, false, false]);
        assert_eq!(unit.men_here, everyone);
    }

    #[test]
    fn new_men_go_to_the_weakest_platoon_of_a_company_that_still_stands() {
        let mut unit = Sector::new(1).units()[1].clone();
        assert_eq!(unit.weakest_platoon(), None);
        unit.platoons[0].men = 30;
        unit.platoons[2].men = 0;
        assert_eq!(unit.weakest_platoon(), Some(2));
        unit.platoons[2].away = 4;
        let men = unit.men();
        unit.man_joins(2, Morale::usual(50, 1.0));
        assert_eq!((unit.platoons[2].men, unit.platoons[2].away), (1, 4));
        assert_eq!(unit.men(), men + 1);
        for platoon in &mut unit.platoons {
            platoon.men = 0;
        }
        assert_eq!(unit.weakest_platoon(), None);
    }
}
