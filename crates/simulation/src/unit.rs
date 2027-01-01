use std::cmp::Reverse;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::battle::PLATOON;
use crate::day::DAY;
use crate::dispatches::{Conditions, misplace};
use crate::footing::Digging;
use crate::in_charge::InCharge;
use crate::jobs::Craft;
use crate::links::{RADIO_IS_HIT_TOO, RadioHelp, RadioRequest};
use crate::morale::Morale;
use crate::patrol::{LEAVES_BEHIND, MEN as MEN_IN_A_PATROL};
use crate::platoon::Platoon;
use crate::relations::DayOfAUnit;
use crate::skill;
use crate::supply::{Goods, Stores};
use crate::tactics::Mastery;
use crate::terrain::Point;
use crate::unit_battle::hits;
use crate::war::steps_in;
use crate::{
    Answer, Carrier, Claim, Dispatches, Location, Officer, Order, Patrol, Place, Regard,
    SeededRandom, Task,
};

pub const PLATOONS: usize = 6;
/// The middle platoon comes first, and those at the ends last.
const FROM_THE_MIDDLE: [usize; PLATOONS] = [2, 3, 1, 4, 0, 5];
/// Everyone in a company on the first day.
pub(crate) const MEN: usize = PLATOONS * PLATOON;
/// How far a company that gives up goes back by itself, in metres.
const FALLS_BACK: f32 = 1_000.0;
/// Out of touch for this long, a commander writes that nothing has happened.
const WRITES_AT_LEAST_EVERY: u64 = steps_in(60 * 60);
/// At midnight, Reports older than this are put away.
const KEEPS_REPORTS_FOR: u64 = steps_in(6 * 60 * 60);
/// Chance that a Report with a mistake in it also puts platoons out in the country in the wrong place.
const MISPLACED: f32 = 0.3;
/// How much of what there is to learn a Patrol that comes back has learned.
const A_PATROL_TEACHES: f32 = 0.15;
/// A commander who trusts the Branch General less than this writes that the company has less than it has,
/// and one who is afraid writes that it has at least this part of what it needs.
const ASKS_FOR_MORE_BELOW: i32 = 30;
const SAYS_IT_HAS: f32 = 0.6;
const ASKS_AGAIN_AFTER: u64 = DAY;
/// Platoons attack together once they are this close to each other, in metres.
const TOGETHER: f32 = 700.0;

/// What a company is doing about its last Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stance {
    Defending,
    Attacking,
    /// Going back without stopping to fight.
    Withdrawing,
}

/// Where the platoons of a company are, as one of its Reports says.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Whereabouts {
    pub written_at: u64,
    /// Nothing for a platoon that is gone.
    pub platoons: [Option<Place>; PLATOONS],
    /// How many men the company has, and what they have with them.
    pub men: usize,
    pub goods: Goods,
}

impl Whereabouts {
    /// Where the platoon closest to the middle of the company is.
    pub fn middle(&self) -> Option<Place> {
        FROM_THE_MIDDLE
            .into_iter()
            .find_map(|index| self.platoons[index])
    }
}

/// A rifle company of four platoons with the two machine gun platoons that fight beside it, which the
/// Branch General commands as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    land: Land,
    pub(crate) platoons: Vec<Platoon>,
    /// Whether it only goes where the player sends it.
    pub(crate) is_manual: bool,
    pub(crate) stance: Stance,
    /// Where the Staff has put its platoons.
    pub(crate) posts: [Point; PLATOONS],
    /// Men it had when it took up those positions.
    pub(crate) men_here: usize,
    /// An Order to withdraw that its commander hasn't acted on yet.
    withdraws_to: Option<(Place, u64)>,
    /// Where it makes its next stands, if it covers the ground before the main line. The last one is
    /// behind it.
    pub(crate) stands: Vec<Place>,
    dispatches: Dispatches,
    /// One for the start of the day, and then one for each Report.
    whereabouts: Vec<Whereabouts>,
    /// Where other Finns last saw each of its platoons, and when. Headquarters hears of that at once.
    seen: [Option<(Place, u64)>; PLATOONS],
    radio_is_broken: bool,
    /// When the radio man of another platoon gets to the radio, if he had to take over.
    radio_man_comes_at: u64,
    radio_request: RadioRequest,
    /// When each runner who was killed should have been back.
    lost_runners: Vec<u64>,
    pub(crate) has_engineers: bool,
    /// How good the engineers are whom it gets.
    pub(crate) engineers: Craft,
    /// How long its engineers have worked on a destroyed bunker.
    pub(crate) worked_on_a_bunker: u64,
    /// Everyone who has ever been in it.
    men: usize,
    /// When this day began.
    day_began: u64,
    /// Its losses before this day.
    lost_before: usize,
    pub(crate) in_charge: InCharge,
    /// What its commander and the Branch General think of each other.
    pub(crate) regard: Regard,
    pub(crate) patrols: Vec<Patrol>,
    /// Fights it has been through.
    fights: u32,
    /// Everyone who has ever surrendered.
    pub(crate) prisoners: usize,
    /// Its men who fell to the Branch General's guns today.
    pub(crate) hit_by_our_guns: usize,
    disobeyed_at: Option<u64>,
    /// What it has with it.
    pub(crate) stores: Stores,
    /// When it last asked for supplies.
    asked_for_supplies: Option<u64>,
    /// Whether it still has to report that it got where it was sent.
    pub(crate) is_expected: bool,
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
        land: Land,
        place: Place,
        officer: Officer,
        regard: Regard,
        random: &mut SeededRandom,
    ) -> Self {
        let posts = land.ground.positions(place);
        let start = Whereabouts {
            written_at: 0,
            platoons: posts.map(|post| Some(post.into())),
            men: MEN,
            goods: Goods::kept_by(MEN, 0),
        };
        Self {
            land,
            platoons: posts
                .into_iter()
                .map(|post| Platoon::new(land, PLATOON, post, Morale::usual(regard.trust, 1.0)))
                .collect(),
            is_manual: false,
            stance: Stance::Defending,
            posts,
            men_here: MEN,
            withdraws_to: None,
            stands: Vec::new(),
            dispatches: Dispatches::new(land, random.next_u64(), Task::Defend(place), MEN),
            whereabouts: vec![start],
            seen: [None; PLATOONS],
            radio_is_broken: false,
            radio_man_comes_at: 0,
            radio_request: RadioRequest::default(),
            lost_runners: Vec::new(),
            has_engineers: false,
            engineers: Craft::TRAINED,
            worked_on_a_bunker: 0,
            men: MEN,
            day_began: 0,
            lost_before: 0,
            in_charge: InCharge::new(officer, regard, random),
            regard,
            patrols: Vec::new(),
            fights: 0,
            prisoners: 0,
            hit_by_our_guns: 0,
            disobeyed_at: None,
            stores: Stores::full(MEN, 0),
            asked_for_supplies: None,
            is_expected: false,
        }
    }

    /// Its division holds another line, with other Headquarters.
    pub(crate) fn moves_to(&mut self, land: Land) {
        self.land = land;
        self.dispatches.moves_to(land);
        for platoon in &mut self.platoons {
            platoon.land = land;
        }
        for patrol in &mut self.patrols {
            patrol.moves_to(land);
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

    /// Everyone who is left, even if they have run or are on Patrol.
    pub(crate) fn everyone(&self) -> usize {
        let on_patrol: usize = self.patrols.iter().map(Patrol::men).sum();
        self.platoons.iter().map(Platoon::everyone).sum::<usize>() + on_patrol
    }

    /// Everyone gives up, wherever they are.
    pub(crate) fn surrenders(&mut self) {
        self.prisoners += self.everyone();
        self.patrols.clear();
        for platoon in &mut self.platoons {
            platoon.surrenders();
            platoon.away = 0;
        }
    }

    /// Everyone who is left as far as its commander knows, who hasn't missed the fallen of a Patrol
    /// that is still out.
    fn believed(&self) -> usize {
        let fallen = self.patrols.iter().map(|it| MEN_IN_A_PATROL - it.men());
        self.everyone() + fallen.sum::<usize>()
    }

    /// Fights it has been through since the first day.
    pub fn fights(&self) -> u32 {
        self.fights
    }

    /// Men who have surrendered since the first day.
    pub fn prisoners(&self) -> usize {
        self.prisoners
    }

    /// What its commander and the Branch General think of each other.
    pub fn regard(&self) -> Regard {
        self.regard
    }

    /// Its Patrols that are out, as they really are.
    pub fn patrols(&self) -> &[Patrol] {
        &self.patrols
    }

    pub fn losses(&self) -> usize {
        self.men - self.everyone()
    }

    pub fn losses_today(&self) -> usize {
        self.losses() - self.lost_before
    }

    /// The men it began the day with.
    pub(crate) fn men_this_morning(&self) -> usize {
        self.men - self.lost_before
    }

    /// Whether the Branch General's own guns have hit any of them today.
    pub(crate) fn was_shelled(&self) -> bool {
        self.hit_by_our_guns > 0
    }

    pub fn dispatches(&self) -> &Dispatches {
        &self.dispatches
    }

    pub(crate) fn dispatches_mut(&mut self) -> &mut Dispatches {
        &mut self.dispatches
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
        self.lies_since(self.day_began)
    }

    fn lies_since(&self, at: u64) -> usize {
        let reports = self.dispatches.reports().iter();
        let since = reports.filter(|report| report.written_at >= at);
        since.filter(|report| report.is_lie).count()
    }

    /// Whether it refused an Order today, or fell back without one.
    pub fn disobeyed(&self) -> bool {
        self.disobeyed_since(self.day_began)
    }

    fn disobeyed_since(&self, start: u64) -> bool {
        self.disobeyed_at.is_some_and(|at| at >= start)
    }

    /// Where other Finns see its platoons, or saw them after its newest Report that has arrived was written.
    /// That Report tells where the others are. Until one arrives, they are where they started.
    pub fn believed_at(&self, now: u64) -> Whereabouts {
        let mut known = self.reported_at(now);
        for (at, seen) in known.platoons.iter_mut().zip(self.seen) {
            if let Some((place, _)) = seen.filter(|(_, when)| *when > known.written_at) {
                *at = Some(place);
            }
        }
        known
    }

    /// When Headquarters last heard where this platoon is.
    pub fn located_at(&self, now: u64, platoon: usize) -> u64 {
        let seen = self.seen[platoon].map_or(0, |(_, when)| when);
        self.reported_at(now).written_at.max(seen)
    }

    pub(crate) fn is_seen(&mut self, platoon: usize, now: u64) {
        self.seen[platoon] = Some((self.platoons[platoon].at.into(), now));
    }

    fn reported_at(&self, now: u64) -> Whereabouts {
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
        self.officer().offended || self.disobeyed_since(since) || self.lies_since(since) > 0
    }

    /// What its commander will think after this day.
    pub(crate) fn regard_tomorrow(&self) -> Regard {
        if self.everyone() == 0 {
            return self.regard;
        }
        // Nobody answers for what the one before them did.
        let since = self.day_began.max(self.in_charge.since);
        self.regard.after_a_day(DayOfAUnit {
            losses: self.losses_today() as f32 / self.men_this_morning() as f32,
            was_shelled: self.was_shelled(),
            disobeyed: self.disobeyed_since(since),
            lies: self.lies_since(since),
        })
    }

    /// A new day begins, with a commander who thinks this of the Branch General. Platoons
    /// that were thrown back return to their company in the dark.
    /// It has just come to the front.
    pub(crate) fn arrives(&mut self, now: u64) {
        self.day_began = now;
        self.whereabouts[0].written_at = now;
    }

    pub(crate) fn new_day(&mut self, now: u64, regard: Regard, random: &mut SeededRandom) {
        self.regard = regard;
        self.hit_by_our_guns = 0;
        self.day_began = now;
        self.lost_before = self.losses();
        self.in_charge.officer.offended = self.is_guilty();
        self.puts_away_reports(now);
        self.in_charge.sleeps_on_it(self.regard, random);
        self.radio_request = RadioRequest::default();
        self.men_here = self.believed();
        for index in 0..PLATOONS {
            let (stays, post) = (self.leaves_alone(index), self.posts[index]);
            let platoon = &mut self.platoons[index];
            platoon.morale.learns(skill::A_DAY_TEACHES);
            let is_led =
                platoon.men > 0 && !platoon.is_fighting() && !platoon.flees && !platoon.by_hand;
            if self.stance == Stance::Defending && is_led {
                platoon.is_beaten = false;
                if !stays {
                    platoon.sets_out(post, now);
                }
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
    /// So many already wait to join the player's.
    pub(crate) fn weakest_platoon(&self, wait: usize) -> Option<usize> {
        let men = |index: usize| {
            let platoon = &self.platoons[index];
            platoon.everyone() + if platoon.by_hand { wait } else { 0 }
        };
        let needy = |index: &usize| men(*index) < PLATOON && !self.platoons[*index].is_fighting();
        (0..PLATOONS)
            .filter(|_| self.standing() > 0)
            .filter(needy)
            .min_by_key(|index| men(*index))
    }

    /// Its platoons calm down while they don't fight, and go back to their posts once they can be led
    /// again. Returns those who do now.
    pub(crate) fn rests(&mut self, now: u64, steps: u64, general: Mastery) -> Vec<usize> {
        let mut back = Vec::new();
        let usual = self.usual_morale(general);
        let fear = self.regard.fear;
        let steps = (steps as f32 * self.in_charge.leading()) as u64;
        for index in 0..PLATOONS {
            let stays = self.leaves_alone(index);
            let platoon = &mut self.platoons[index];
            if platoon.is_fighting() {
                continue;
            }
            let comes_back = platoon.rests(steps, usual, fear);
            let was_thrown_back = self.stance == Stance::Defending && platoon.is_thrown_back();
            if comes_back || was_thrown_back {
                platoon.is_beaten = false;
                if stays {
                    // It waits for the player where it has got to.
                    self.posts[index] = platoon.at;
                    continue;
                }
                platoon.sets_out(self.posts[index], now);
                back.push(index);
            }
        }
        back
    }

    /// One of its platoons is thrown back. If that was an attack, it stays there afterwards.
    pub(crate) fn throws_back(&mut self, index: usize, metres: f32, now: u64) {
        if self.platoons[index].by_hand {
            // The player decides where theirs goes.
            return;
        }
        self.platoons[index].runs(metres, now);
        if self.attacks(index) {
            self.posts[index] = self.platoons[index].goes_to();
        }
    }

    /// Whether all of its platoons that can attack are close enough to this one to do it together.
    pub(crate) fn attacks_together(&self, index: usize) -> bool {
        let from = self.platoons[index].at;
        self.platoons[index].attacks_alone.is_some()
            || self.platoons.iter().all(|other| {
                let is_up = other.way.is_empty()
                    || other.at.distance(from) <= TOGETHER
                    || other.attacks_alone.is_some();
                is_up || !other.can_attack()
            })
    }

    /// What its men go back to in quiet hours.
    pub(crate) fn usual_morale(&self, general: Mastery) -> Morale {
        Morale::usual(self.regard.trust, self.stores.comfort()).led_by(general)
    }

    /// What it has with it, as it really is.
    pub fn goods(&self) -> Goods {
        self.stores.goods
    }

    /// What its commander writes that it has. Whoever doesn't trust the Branch General to send enough asks
    /// for more, and whoever is afraid hides that it is running out.
    fn writes_of_goods(&self, men: usize) -> Goods {
        let has = self.stores.goods;
        if self.in_charge.hides_trouble() {
            let enough = Goods::kept_by(men, 0).times(SAYS_IT_HAS);
            has.beyond(enough).plus(enough)
        } else if self.regard.trust < ASKS_FOR_MORE_BELOW {
            has.times(SAYS_IT_HAS)
        } else {
            has
        }
    }

    #[cfg(test)]
    pub(crate) fn everyone_knows_what_it_has(&mut self) {
        self.whereabouts[0].men = self.standing();
        self.whereabouts[0].goods = self.goods();
    }

    /// Whether it writes that it runs short, which it repeats after a while.
    pub(crate) fn asks_for_supplies(&mut self, now: u64) -> bool {
        let men = self.standing();
        let is_short = self.writes_of_goods(men).runs_short(men).next().is_some();
        let has_asked = self
            .asked_for_supplies
            .is_some_and(|at| now < at + ASKS_AGAIN_AFTER);
        let asks = is_short && !has_asked && men > 0;
        if asks {
            self.asked_for_supplies = Some(now);
        }
        asks
    }

    /// Its men eat and keep warm for this long, for which they need so many times the usual. Those who can't fall sick.
    pub(crate) fn lives_on_its_stores(
        &mut self,
        minutes: f32,
        warmth: f32,
        random: &mut SeededRandom,
    ) {
        self.stores.last(minutes, self.everyone(), 0, warmth);
        let chance = self.stores.sickens(minutes);
        if chance > 0.0 {
            let free = |it: &&mut Platoon| !it.is_fighting() && !it.by_hand;
            for platoon in self.platoons.iter_mut().filter(free) {
                platoon.men -= hits(platoon.men as f32, chance, random).min(platoon.men);
            }
        }
    }

    /// How few mistakes its commander makes in Reports, where 1 is average.
    pub(crate) fn care(&self) -> f32 {
        self.in_charge.reporting()
    }

    /// Its commander learns from it too.
    pub(crate) fn has_fought(&mut self) {
        self.fights += 1;
        if !self.awaits_a_replacement() {
            self.in_charge.officer.fights += 1;
        }
    }

    /// Sends ten men here from its platoons that can be led and aren't fighting, the strongest first.
    /// Returns whether they can spare them.
    fn sends_a_patrol(&mut self, to: Place, now: u64) -> bool {
        let can_go = |it: &&mut Platoon| !it.is_fighting() && !it.flees && !it.by_hand;
        let mut platoons: Vec<_> = self.platoons.iter_mut().filter(can_go).collect();
        let men: usize = platoons.iter().map(|platoon| platoon.men).sum();
        if men < MEN_IN_A_PATROL + LEAVES_BEHIND {
            return false;
        }
        platoons.sort_by_key(|platoon| Reverse(platoon.men));
        let from = platoons[0].at;
        for _ in 0..MEN_IN_A_PATROL {
            let strongest = platoons.iter_mut().max_by_key(|platoon| platoon.men);
            strongest.expect("someone can go").men -= 1;
        }
        self.patrols.push(Patrol::new(self.land, from, to, now));
        true
    }

    /// What its men have been through on average, from 0 to 1.
    pub(crate) fn experience(&self) -> f32 {
        let standing = self.platoons.iter().filter(|platoon| platoon.men > 0);
        Morale::of_all(standing.map(|platoon| platoon.morale)).map_or(0.0, Morale::experience)
    }

    /// Its Patrols go on. Returns those who are back, if anyone has room for them.
    pub(crate) fn patrols_go_on(
        &mut self,
        now: u64,
        seconds: impl Fn(Point) -> f32,
    ) -> Vec<Patrol> {
        let company = self.command_post();
        let platoons = &mut self.platoons;
        let mut told = Vec::new();
        self.patrols.retain_mut(|patrol| {
            if !patrol.goes_on(now, seconds(patrol.at()), company) {
                return true;
            }
            let free = |it: &&mut Platoon| {
                let is_led = !it.flees || it.everyone() == 0;
                is_led && !it.is_fighting() && !it.by_hand
            };
            let near = |platoon: &Platoon| platoon.at.distance(patrol.at());
            let nearest = platoons.iter_mut().filter(free);
            let nearest = nearest.min_by(|a, b| near(a).total_cmp(&near(b)));
            let Some(platoon) = nearest else {
                return true;
            };
            platoon.flees = false;
            platoon.men += patrol.men();
            let share = patrol.men() as f32 / platoon.men as f32;
            platoon.morale.learns(A_PATROL_TEACHES * share);
            told.push(patrol.clone());
            false
        });
        told
    }

    /// Gives up on Patrols that should have been back long ago. Returns whether there were any.
    pub(crate) fn misses_a_patrol(&mut self, now: u64) -> bool {
        let before = self.patrols.len();
        self.patrols.retain(|patrol| !patrol.is_missed(now));
        self.patrols.len() < before
    }

    /// What this platoon has been told to do, and where.
    pub(crate) fn task_of(&self, platoon: usize) -> Task {
        let post = self.posts[platoon].into();
        match self.stance {
            Stance::Defending => Task::Defend(post),
            Stance::Attacking => Task::Attack(post),
            Stance::Withdrawing => Task::WithdrawTo(post),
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
                digging: Digging::default(),
                ..Platoon::new(self.land, 0, at, morale)
            };
        }
        joined.morale.is_joined(joined.men);
        joined.men += 1;
        self.men_join(1);
    }

    /// A radio man isn't counted among its men, like the engineers.
    fn gets_radio_help(&mut self, help: RadioHelp, now: u64) {
        if help.brings_a_man() {
            let with = self.leading_platoon();
            self.platoons[with].radio_man = true;
            self.platoons[with].on_the_radio = Craft::NEW;
            self.radio_man_comes_at = now;
        }
        if help.brings_a_radio() {
            self.radio_is_broken = false;
        }
    }

    /// What it has to ask for to get the radio working, if it is time to.
    pub(crate) fn asks_for_radio(&mut self, lines: Lines) -> Option<RadioHelp> {
        if self.standing() == 0 {
            return None;
        }
        self.finds_a_radio_man(lines.now);
        let has_a_man = self.platoons[self.leading_platoon()].radio_man;
        let missing = RadioHelp::for_the_lack_of(self.radio_is_broken, !has_a_man);
        let carrier = self.carrier(lines);
        // Whoever lacks nothing any more forgets what they asked for.
        let is_due = self.radio_request.is_due(missing, carrier, lines.now);
        missing.filter(|_| is_due)
    }

    /// The nearest radio man of another platoon takes over if its commander has none.
    fn finds_a_radio_man(&mut self, now: u64) {
        let to = self.leading_platoon();
        if self.platoons[to].radio_man {
            return;
        }
        let goal = self.platoons[to].at;
        let distance = |index: &usize| self.platoons[*index].at.distance(goal);
        let can_spare_him = |index: &usize| {
            let platoon = &self.platoons[*index];
            platoon.has_a_radio_man() && !platoon.by_hand
        };
        let nearest = (0..PLATOONS)
            .filter(can_spare_him)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        if let Some(from) = nearest {
            self.radio_man_comes_at = now + trip(distance(&from) as u32);
            self.platoons[from].radio_man = false;
            self.platoons[to].radio_man = true;
            self.platoons[to].on_the_radio = self.platoons[from].on_the_radio;
        }
    }

    pub(crate) fn radio_works(&self, now: u64) -> bool {
        let man = self.platoons[self.leading_platoon()].has_a_radio_man();
        man && now >= self.radio_man_comes_at && !self.radio_is_broken
    }

    /// Runners who should have been back by now are dead. Each came from a platoon that isn't
    /// fighting now.
    pub(crate) fn misses_runners(&mut self, now: u64) {
        while let Some(runner) = self.lost_runners.iter().position(|back_at| *back_at <= now) {
            let free = |platoon: &&mut Platoon| {
                platoon.men > 1 && !platoon.is_fighting() && !platoon.by_hand
            };
            let platoons = self.platoons.iter_mut().filter(free);
            let Some(platoon) = platoons.max_by_key(|platoon| platoon.men) else {
                return;
            };
            platoon.men -= 1;
            self.lost_runners.remove(runner);
        }
    }

    pub(crate) fn send_radio(&mut self, help: RadioHelp, now: u64) {
        self.dispatches.send_radio(help, now);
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

    pub(crate) fn send_engineers(&mut self, now: u64) {
        self.dispatches.send_engineers(now);
    }

    pub(crate) fn engineers_go_back(&mut self) {
        self.has_engineers = false;
        self.dispatches.engineers_are_back();
    }

    /// Where its commander is: with the middle platoon, or with whoever is left.
    pub(crate) fn command_post(&self) -> Point {
        self.platoons[self.leading_platoon()].at
    }

    fn leading_platoon(&self) -> usize {
        self.leading_among(|index| self.platoons[index].men > 0)
    }

    fn leading_among(&self, stands: impl Fn(usize) -> bool) -> usize {
        let mut platoons = FROM_THE_MIDDLE.into_iter();
        platoons
            .find(|index| stands(*index))
            .unwrap_or(FROM_THE_MIDDLE[0])
    }

    /// The telephone its commander can use, if the wire holds.
    pub(crate) fn telephone(&self) -> Option<usize> {
        const WITHIN: f32 = 300.0;
        let from = self.command_post();
        let ground = &self.land.ground;
        let distance = |index: usize| from.distance(ground.telephones[index].into());
        let trench = ground.trench_at(from);
        let reaches = |index: &usize| {
            let is_along_the_trench =
                trench.is_some() && trench == ground.trench_of_telephone(*index);
            distance(*index) <= WITHIN || is_along_the_trench
        };
        (0..ground.telephones.len())
            .filter(reaches)
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
    }

    /// What would carry a message to or from it right now.
    pub(crate) fn carrier(&self, lines: Lines) -> Carrier {
        if self
            .telephone()
            .is_some_and(|index| lines.cut_wires[index].is_none())
        {
            Carrier::Telephone
        } else if self.radio_works(lines.now) {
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
        let metres = self
            .command_post()
            .distance(self.land.ground.headquarters.into());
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
            care: self.care(),
            on_the_radio: self.platoons[self.leading_platoon()].on_the_radio,
        }
    }

    /// How long a runner takes from Headquarters to it, in steps.
    pub fn runner_takes(&self) -> u64 {
        self.location().trip()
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
        // Nobody knows yet what has become of a Patrol that is still out.
        let counted = self.lost_before;
        let new = (self.men - self.believed()).saturating_sub(counted);
        let mut news = self.in_charge.writes(claim, new);
        news.losses = (counted + news.losses).min(self.men);
        let is_lie = self.in_charge.lies_about(claim, new);
        let conditions = self.conditions(lines);
        if conditions.carrier == Carrier::Radio {
            let leading = self.leading_platoon();
            self.platoons[leading].on_the_radio.sends_a_message();
        }
        let killed = (self.dispatches).report(news, counted + new, counted, is_lie, 1, conditions);
        if killed.contains(&true) {
            let back_at = lines.now + self.location().runner_overdue();
            self.lost_runners.push(back_at);
        }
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
            platoons = misplace_in_the_country(self.land, platoons, random);
        }
        let men = self.men - news.losses;
        self.whereabouts.push(Whereabouts {
            written_at: lines.now,
            platoons,
            men,
            goods: self.writes_of_goods(men),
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
    pub(crate) fn receive(&mut self, lines: Lines, random: &mut SeededRandom) {
        let now = lines.now;
        if self.in_charge.replacement_at == Some(now) {
            self.regard = self.regard.of_a_replacement();
        }
        self.in_charge
            .receive_replacement(now, self.regard, Officer::of_a_unit, random);
        let engineers = self.dispatches.engineers();
        self.has_engineers |= engineers.is_some_and(|sent| sent.arrives_at == now);
        if let Some(help) = self.dispatches.radio_arriving(now) {
            self.gets_radio_help(help, now);
        }
        if !self.dispatches.orders_move(now) {
            return;
        }
        for order in self.dispatches.move_orders(self.conditions(lines)) {
            if order.task == Task::SendReport {
                self.report(self.how_it_is(), lines, random);
                continue;
            }
            if let Task::Patrol(to) = order.task {
                self.hears_of_a_patrol(to, lines, random);
                continue;
            }
            if let Task::SendPlatoon {
                platoon,
                to,
                attacks,
            } = order.task
            {
                self.hears_about_one_platoon(platoon, to, attacks, lines, random);
                continue;
            }
            // An old Order that was overtaken by a newer one changes nothing, and isn't confirmed.
            if self.dispatches.order(now) != order {
                continue;
            }
            let refuses = self.in_charge.is_against_it(self.regard, random);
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

    /// Whoever refuses to send a Patrol still does everything else.
    fn hears_of_a_patrol(&mut self, to: Place, lines: Lines, random: &mut SeededRandom) {
        if self.in_charge.is_against_it(self.regard, random) {
            self.disobeyed_at = Some(lines.now);
            self.report(Claim::RefusesAPatrol, lines, random);
        } else if self.sends_a_patrol(to, lines.now) {
            self.report(Claim::Received(Answer::Obey), lines, random);
        } else {
            self.report(Claim::NoMenForAPatrol, lines, random);
        }
    }

    /// The same goes for whoever refuses to send one platoon somewhere else.
    fn hears_about_one_platoon(
        &mut self,
        index: usize,
        to: Place,
        attacks: bool,
        lines: Lines,
        random: &mut SeededRandom,
    ) {
        if self.in_charge.is_against_it(self.regard, random) {
            self.disobeyed_at = Some(lines.now);
            self.report(Claim::Received(Answer::Refuse), lines, random);
            return;
        }
        self.posts[index] = self.land.ground.position(to);
        let platoon = &mut self.platoons[index];
        if platoon.men > 0 && !platoon.flees && !platoon.by_hand {
            platoon.is_beaten = false;
            platoon.attacks_alone = Some(attacks);
            platoon.sets_out(self.posts[index], lines.now);
        }
        self.is_expected = true;
        self.report(Claim::Received(Answer::Obey), lines, random);
    }

    /// Whether this platoon goes for enemies on its way.
    pub(crate) fn attacks(&self, index: usize) -> bool {
        let alone = self.platoons[index].attacks_alone;
        alone.unwrap_or(self.stance == Stance::Attacking)
    }

    /// When it next hears something, or Headquarters hears from it.
    pub(crate) fn next_event(&self, now: u64) -> u64 {
        let messages = self.dispatches.next_event(now);
        let replacement = self.in_charge.replacement_at.filter(|at| *at > now);
        replacement.map_or(messages, |at| messages.min(at))
    }

    pub(crate) fn does(&mut self, task: Task, now: u64) {
        self.withdraws_to = None;
        // Whoever covers the main line goes where the General sends it from now on.
        if matches!(
            task,
            Task::Defend(_) | Task::Attack(_) | Task::WithdrawTo(_)
        ) {
            self.stands.clear();
        }
        match task {
            Task::Defend(place) => self.goes_to(place, Stance::Defending, now),
            Task::Attack(place) => self.goes_to(place, Stance::Attacking, now),
            Task::WithdrawTo(place) if self.stance == Stance::Withdrawing => {
                self.goes_to(place, Stance::Withdrawing, now);
            }
            Task::WithdrawTo(place) => self.withdraws_to = Some((place, now)),
            Task::HoldUntilDark
            | Task::HoldUntilNoon
            | Task::Hold
            | Task::Withdraw
            | Task::Patrol(_)
            | Task::SendPlatoon { .. }
            | Task::SendReport => {}
        }
    }

    /// Whether this platoon doesn't go along with its company, because only the player sends it anywhere. If the
    /// company itself is manual, whatever it is told comes from the player.
    pub(crate) fn leaves_alone(&self, index: usize) -> bool {
        self.platoons[index].is_manual && !self.is_manual
    }

    fn goes_to(&mut self, place: Place, stance: Stance, now: u64) {
        let posts = self.land.ground.positions(place);
        self.stance = stance;
        self.is_expected = true;
        self.men_here = self.believed();
        let mut shared: Vec<Vec<Point>> = Vec::new();
        for (index, post) in posts.into_iter().enumerate() {
            if self.leaves_alone(index) {
                continue;
            }
            self.posts[index] = post;
            let platoon = &mut self.platoons[index];
            platoon.attacks_alone = None;
            if platoon.men > 0 && !platoon.flees && !platoon.by_hand {
                platoon.is_beaten = false;
                if !shared.iter().any(|way| platoon.goes_along(way, post, now)) {
                    platoon.sets_out(post, now);
                    shared.extend(platoon.way_to_share());
                }
            }
        }
    }

    /// Once most of its platoons have run, the others run too. Returns whether they did just now.
    pub(crate) fn breaks(&mut self) -> bool {
        let flee = |platoon: &&Platoon| platoon.flees || platoon.men == 0;
        let calm = PLATOONS - self.platoons.iter().filter(flee).count();
        (1..=PLATOONS / 3).contains(&calm)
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
        if self.is_manual && ordered_at.is_none() {
            return false;
        }
        let losses = self.men_here - self.believed();
        if !self
            .in_charge
            .leaves(now, ordered_at, losses, self.men_here)
        {
            return false;
        }
        if self.is_covering() {
            self.leaves_its_stand(now);
            return false;
        }
        let ordered = self.withdraws_to.take();
        let place = ordered.map_or_else(
            || {
                self.land
                    .behind(self.command_post(), FALLS_BACK, now)
                    .into()
            },
            |(place, _)| place,
        );
        self.goes_back_to(place, now);
        if ordered.is_none() {
            self.disobeyed_at = Some(now);
        }
        ordered.is_none()
    }

    fn goes_back_to(&mut self, place: Place, now: u64) {
        self.goes_to(place, Stance::Withdrawing, now);
        for index in 0..PLATOONS {
            if !self.platoons[index].by_hand && !self.leaves_alone(index) {
                self.platoons[index].breaks_off(now);
            }
        }
    }

    /// Goes back to where it makes its next stand, as its first Order says. Whoever goes back
    /// to the last one belongs to the division from then on.
    pub(crate) fn leaves_its_stand(&mut self, now: u64) {
        let next = self.stands.remove(0);
        self.goes_back_to(next, now);
    }

    pub(crate) fn is_on_the_way_back(&self) -> bool {
        self.stance == Stance::Withdrawing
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
            for platoon in &mut self.platoons {
                platoon.attacks_alone = None;
            }
        }
        let at_its_post = |(it, post): (&Platoon, Point)| {
            it.men == 0 || it.by_hand || (it.at == post && !it.is_beaten)
        };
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
            .claim_after_an_attack(self.men_here - self.believed(), self.men_here)
    }

    pub(crate) fn wire_is_cut(&mut self, now: u64) {
        self.dispatches.wire_is_cut(now);
    }

    /// So many of the men whom a platoon had before have fallen. Its radio man can be among them. The
    /// radio is with the platoon that led the company. Returns whether the radio man was among them.
    pub(crate) fn loses(
        &mut self,
        index: usize,
        (fallen, before): (usize, usize),
        random: &mut SeededRandom,
    ) -> bool {
        let led = self.leading_among(|it| it == index || self.platoons[it].men > 0) == index;
        let platoon = &mut self.platoons[index];
        if fallen == 0 || !platoon.radio_man || !random.chance(fallen as f32 / before as f32) {
            return false;
        }
        platoon.radio_man = false;
        if led && random.chance(RADIO_IS_HIT_TOO) {
            self.radio_is_broken = true;
        }
        true
    }

    /// The men it has left and those it has lost, as far as Headquarters knows. The Roll Call at
    /// midnight was right, and after that only Reports tell.
    pub fn told_strength(&self, now: u64) -> (usize, usize) {
        let reports = self.dispatches.reports().iter();
        let today = reports.filter(|it| it.has_arrived(now) && it.written_at >= self.day_began);
        let newest = today.max_by_key(|report| report.written_at);
        let losses = newest.map_or(self.lost_before, |report| report.read.losses);
        (self.men - losses, losses)
    }
}

/// How long a man takes for this many metres on foot.
fn trip(metres_to_headquarters: u32) -> u64 {
    let way = Location {
        has_wires: false,
        metres_to_headquarters,
    };
    way.trip()
}

/// Puts the platoons that aren't in a trench, a town or at a supply point in another place. Whoever is
/// there knows where that is.
fn misplace_in_the_country(
    land: Land,
    platoons: [Option<Place>; PLATOONS],
    random: &mut SeededRandom,
) -> [Option<Place>; PLATOONS] {
    let outside = |at: &Place| !land.is_known_to_all((*at).into());
    let wrong = misplace_together(land, platoons.map(|at| at.filter(outside)), random);
    std::array::from_fn(|index| wrong[index].or(platoons[index]))
}

/// Puts these platoons in another place, as far apart as they are.
fn misplace_together(
    land: Land,
    platoons: [Option<Place>; PLATOONS],
    random: &mut SeededRandom,
) -> [Option<Place>; PLATOONS] {
    let Some(first) = platoons.into_iter().flatten().next() else {
        return platoons;
    };
    let to = misplace(land, first, random);
    let mut shift = (to.east - first.east, to.north - first.north);
    let shifted = |at: Place, (east, north): (i32, i32)| Place {
        east: at.east + east,
        north: at.north + north,
    };
    // Everyone stops once one of them is at the edge of the map.
    for at in platoons.into_iter().flatten() {
        let inside: Place = land.ground.within(shifted(at, shift).into()).into();
        shift = (inside.east - at.east, inside.north - at.north);
    }
    platoons.map(|at| at.map(|at| shifted(at, shift)))
}

#[cfg(test)]
impl Unit {
    pub(crate) fn loses_radio(&mut self, help: RadioHelp) {
        for platoon in &mut self.platoons {
            platoon.radio_man = !help.brings_a_man();
        }
        self.radio_is_broken = help.brings_a_radio();
    }
}

#[cfg(test)]
mod tests {
    use crate::isthmus::Extent;
    use proptest::prelude::*;

    use super::*;
    use crate::Good;
    use crate::Sector;

    /// Summa's telephones.
    const TELEPHONES: usize = 13;

    #[test]
    fn telephones_are_only_in_trenches_towns_and_supply_points() {
        let mut unit = Sector::new(1).units()[1].clone();
        for (east, north, has_one) in [
            // Along the main trench, but far from where the wire ends.
            (2_300.0, 2_270.0, true),
            (3_300.0, 2_900.0, true),
            (5_080.0, 5_700.0, true),
            (2_200.0, 1_900.0, false),
            (5_700.0, 1_300.0, false),
        ] {
            unit.platoons[2].at = Point { east, north };
            assert_eq!(unit.telephone().is_some(), has_one, "{east} {north}");
        }
    }

    #[test]
    fn a_platoon_sent_by_itself_attacks_only_if_told_to() {
        let mut unit = Sector::new(1).units()[1].clone();
        for (stance, together) in [(Stance::Attacking, true), (Stance::Defending, false)] {
            unit.stance = stance;
            for (alone, attacks) in [(None, together), (Some(true), true), (Some(false), false)] {
                unit.platoons[1].attacks_alone = alone;
                assert_eq!(unit.attacks(1), attacks);
                assert_eq!(unit.attacks(0), together);
            }
        }
    }

    #[test]
    fn the_others_do_not_wait_for_a_platoon_sent_somewhere_else() {
        let mut unit = Sector::new(1).units()[1].clone();
        let far = unit.platoons[1].at;
        unit.platoons[1].at.north -= 2.0 * TOGETHER;
        unit.platoons[1].way = vec![far];
        assert!(!unit.attacks_together(0));
        unit.platoons[1].attacks_alone = Some(false);
        assert!(unit.attacks_together(0));
    }

    #[test]
    fn a_platoon_that_was_thrown_back_returns_once_it_is_calm() {
        for (stance, returns) in [(Stance::Defending, true), (Stance::Attacking, false)] {
            let mut unit = Sector::new(1).units()[1].clone();
            unit.stance = stance;
            let post = unit.platoons[1].at;
            unit.throws_back(1, 800.0, 0);
            assert!(unit.platoons[1].gets_away() && !unit.platoons[1].can_attack());
            while unit.platoons[1].is_on_the_way() {
                assert!(
                    unit.rests(0, 1, Land::summa().finns.general.skill)
                        .is_empty()
                );
                unit.platoons[1].moves(0, 60.0);
            }
            // The attack is over, and it defends where it is.
            unit.stance = Stance::Defending;
            unit.rests(0, 1, Land::summa().finns.general.skill);
            assert!(!unit.platoons[1].is_beaten);
            assert_eq!(unit.platoons[1].goes_to() == post, returns);
        }
    }

    #[test]
    fn platoons_in_trenches_towns_and_at_supply_points_are_never_misplaced() {
        let at = |east, north| Some(Place { east, north });
        let real = [
            at(5_308, 2_392),
            at(3_300, 2_800),
            at(4_800, 4_200),
            at(1_700, 5_700),
            at(3_000, 3_000),
            at(5_100, 5_000),
        ];
        let random = &mut SeededRandom::new(1);
        for _ in 0..200 {
            let told = misplace_in_the_country(Land::summa(), real, random);
            assert_eq!(told[..4], real[..4]);
            for (told, real) in told[4..].iter().zip(&real[4..]) {
                assert_ne!(told, real);
            }
        }
    }

    #[test]
    fn a_misplaced_company_keeps_its_shape_and_stays_on_the_map() {
        let apart = |[a, b]: [Place; 2]| (b.east - a.east, b.north - a.north);
        let random = &mut SeededRandom::new(1);
        for unit in Sector::new(1).units() {
            let real: [Place; PLATOONS] = std::array::from_fn(|it| unit.platoons[it].place());
            for _ in 0..200 {
                let wrong =
                    misplace_together(Land::summa(), real.map(Some), random).map(Option::unwrap);
                assert_ne!(wrong, real);
                for pair in [[0, 1], [1, 2]] {
                    assert_eq!(
                        apart(pair.map(|it| wrong[it])),
                        apart(pair.map(|it| real[it]))
                    );
                }
                for at in wrong {
                    let at = Point::from(at);
                    assert_eq!(Land::summa().ground.within(at), at);
                }
            }
        }
        let gone = [
            None,
            Some(Place {
                east: 3_000,
                north: 3_000,
            }),
            None,
            None,
            None,
            None,
        ];
        let [None, Some(at), None, None, None, None] =
            misplace_together(Land::summa(), gone, random)
        else {
            panic!("only the second is left");
        };
        assert!(
            Point::from(at).distance(Point {
                east: 3_000.0,
                north: 3_000.0
            }) > 490.0
        );
    }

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
        unit.new_day(0, Regard::new(50, 0), &mut SeededRandom::new(1));
        let beaten: Vec<bool> = unit.platoons.iter().map(|it| it.is_beaten).collect();
        assert_eq!(beaten, [false, true, true, false, false, false]);
        let moves: Vec<bool> = unit.platoons.iter().map(Platoon::is_on_the_way).collect();
        assert_eq!(moves, [true, false, false, true, true, true]);
        assert_eq!(unit.men_here, everyone);
    }

    #[test]
    fn a_replacement_does_not_answer_for_the_one_before_them() {
        let mut unit = Sector::new(1).units()[1].clone();
        let blameless = unit.regard_tomorrow().standing;
        unit.disobeyed_at = Some(10);
        assert!(unit.regard_tomorrow().standing < blameless);
        unit.in_charge.since = 11;
        assert_eq!(unit.regard_tomorrow().standing, blameless);
        assert!(unit.disobeyed());
        unit.disobeyed_at = Some(11);
        assert!(unit.regard_tomorrow().standing < blameless);
    }

    #[test]
    fn new_men_go_to_the_weakest_platoon_of_a_company_that_still_stands() {
        let mut unit = Sector::new(1).units()[1].clone();
        assert_eq!(unit.weakest_platoon(0), None);
        unit.platoons[0].men = 30;
        unit.platoons[2].men = 0;
        assert_eq!(unit.weakest_platoon(0), Some(2));
        unit.platoons[2].away = 4;
        let men = unit.men();
        unit.man_joins(2, Morale::usual(50, 1.0));
        assert_eq!((unit.platoons[2].men, unit.platoons[2].away), (1, 4));
        assert_eq!(unit.men(), men + 1);
        for platoon in &mut unit.platoons {
            platoon.men = 0;
        }
        assert_eq!(unit.weakest_platoon(0), None);
    }

    /// A company in the open, without a telephone and with a radio that lasts.
    fn on_the_radio() -> Unit {
        let mut unit = Sector::new(1).units()[1].clone();
        for (index, platoon) in unit.platoons.iter_mut().enumerate() {
            platoon.at = Point {
                east: 2_200.0 + 300.0 * index as f32,
                north: 1_900.0,
            };
        }
        unit
    }

    fn carrier(unit: &Unit, now: u64) -> Carrier {
        unit.carrier(Lines {
            now,
            cut_wires: &[None; TELEPHONES],
        })
    }

    proptest! {
        #[test]
        fn a_radio_works_until_its_platoon_loses_men(
            passes in prop::collection::vec(0..DAY, 1..20), platoon in 0..PLATOONS, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut unit = on_the_radio();
            let mut now = 0;
            for time in passes {
                now += time;
                unit.loses(platoon, (0, 40), random);
                prop_assert!(unit.radio_works(now));
                prop_assert_eq!(unit.asks_for_radio(Lines { now, cut_wires: &[] }), None);
            }
            // All of its radio men fall, and it asks for whatever is missing.
            for index in 0..PLATOONS {
                unit.loses(index, (40, 40), random);
            }
            prop_assert!(!unit.radio_works(now));
            let help = unit.asks_for_radio(Lines { now, cut_wires: &[] });
            prop_assert!(help.is_some_and(RadioHelp::brings_a_man));
        }
    }

    /// Two places on the same ground, as far apart as platoons share a way, or much closer together.
    fn a_trip() -> impl Strategy<Value = (Land, Place, Place)> {
        let lands = Land::on_the_first_day().iter();
        let places = lands.flat_map(|land| land.points.iter().map(move |it| (*land, it.place)));
        let places: Vec<(Land, Place)> = places.collect();
        let mut pairs = Vec::new();
        for (land, from) in &places {
            let ground = |place: Place| Extent::of(place.into());
            let there = places.iter().filter(|(_, to)| ground(*to) == ground(*from));
            pairs.extend(there.map(|(_, to)| (*land, *from, *to)));
        }
        let away = |(_, from, to): &(Land, Place, Place)| Point::from(*from).distance((*to).into());
        let (far, close): (Vec<_>, Vec<_>) = pairs.into_iter().partition(|it| away(it) > 55_000.0);
        prop_oneof![3 => prop::sample::select(far), 1 => prop::sample::select(close)]
    }

    proptest! {
        #![proptest_config(ProptestConfig { max_shrink_iters: 0, ..ProptestConfig::with_cases(8) })]

        /// Every platoon gets to its own post without a gap in its way, and none goes much further than it would
        /// alone. On a long trip they march together for most of it.
        #[test]
        fn a_company_goes_far_away_together(
            (land, from, to) in a_trip(), apart in prop::collection::vec(-1_500..1_500_i32, 2 * PLATOONS),
        ) {
            let mut unit = on_the_radio();
            unit.land = land;
            for (platoon, apart) in unit.platoons.iter_mut().zip(apart.chunks(2)) {
                platoon.land = land;
                let at = Place { east: from.east + apart[0], north: from.north + apart[1] };
                platoon.at = land.ground.shore(at.into(), land.ice(0));
            }
            let mut alone = unit.platoons[PLATOONS - 1].clone();
            unit.goes_to(to, Stance::Defending, 0);
            let length = |platoon: &Platoon| -> f32 {
                let whole: Vec<Point> = platoon.way.iter().copied().chain([platoon.at]).collect();
                whole.windows(2).map(|leg| leg[0].distance(leg[1])).sum()
            };
            for (platoon, post) in unit.platoons.iter().zip(&unit.posts) {
                prop_assert!(platoon.way.is_empty() || platoon.way[0] == *post);
                let steps = platoon.way.iter().copied().chain([platoon.at]).collect::<Vec<_>>();
                let longest = steps.windows(2).map(|leg| leg[0].distance(leg[1])).fold(0.0, f32::max);
                prop_assert!(longest <= 2.0 * crate::terrain::SQUARE as f32 * std::f32::consts::SQRT_2, "{longest}");
            }
            alone.sets_out(unit.posts[PLATOONS - 1], 0);
            let last = &unit.platoons[PLATOONS - 1];
            prop_assert_eq!(last.way.is_empty(), alone.way.is_empty());
            let (length, by_itself) = (length(last), length(&alone));
            prop_assert!(length <= 1.1 * by_itself + 15_000.0, "{length} instead of {by_itself}");
            let far = |it: &&Platoon| it.way.first().is_some_and(|to| to.distance(it.at) > 55_000.0);
            let far: Vec<&Platoon> = unit.platoons.iter().filter(far).collect();
            let joins = |one: &Platoon, other: &Platoon| {
                let middle = &other.way[40..other.way.len() - 40];
                one.way.windows(middle.len()).any(|it| it == middle)
            };
            let goes_with = |one: &Platoon, other: &Platoon| {
                !std::ptr::eq(one, other) && (joins(one, other) || joins(other, one))
            };
            let together = far.iter().filter(|one| far.iter().any(|other| goes_with(one, other))).count();
            prop_assert!(far.len() < 2 || together * 2 > far.len(), "{together} of {}", far.len());
        }
    }

    #[test]
    fn a_company_whose_new_radio_breaks_too_asks_for_another() {
        let mut unit = on_the_radio();
        let lines = Lines {
            now: 0,
            cut_wires: &[],
        };
        let mut asks_once_it_breaks = || {
            unit.radio_is_broken = true;
            let asks = [(); 2].map(|()| unit.asks_for_radio(lines));
            unit.radio_is_broken = false;
            assert_eq!(unit.asks_for_radio(lines), None);
            asks
        };
        assert_eq!(asks_once_it_breaks(), [Some(RadioHelp::Radio), None]);
        assert_eq!(asks_once_it_breaks(), [Some(RadioHelp::Radio), None]);
    }

    #[test]
    fn a_radio_man_from_another_platoon_takes_over_after_his_walk() {
        let lines = |now| Lines {
            now,
            cut_wires: &[None; TELEPHONES],
        };
        let mut unit = on_the_radio();
        unit.platoons[0].by_hand = true;
        for platoon in &mut unit.platoons[3..] {
            platoon.radio_man = false;
        }
        let mut now = 1_000;
        for _ in 0..2 {
            unit.platoons[2].radio_man = false;
            assert_eq!(carrier(&unit, now), Carrier::Runner);
            // The player's own radio man stays with the player.
            let can_come = unit.platoons[1].radio_man;
            let asks = unit.asks_for_radio(lines(now));
            assert_eq!(asks, (!can_come).then_some(RadioHelp::RadioMan));
            if can_come {
                // 300 metres at 2 metres a second.
                let there = now + 150 * 20;
                assert_eq!(carrier(&unit, there - 1), Carrier::Runner);
                assert_eq!(carrier(&unit, there), Carrier::Radio);
                assert!(!unit.platoons[1].radio_man);
                now = there + 1;
            }
        }
        assert!(unit.platoons[0].radio_man);
    }

    #[test]
    fn only_a_platoon_that_loses_men_loses_its_radio_man() {
        let (mut hit, mut lost) = (0, 0);
        for seed in 0..200 {
            let random = &mut SeededRandom::new(seed);
            let mut unit = on_the_radio();
            assert!(!unit.loses(2, (0, 40), random));
            assert!(unit.platoons[2].radio_man);
            assert!(unit.loses(0, (40, 40), random));
            assert!(!unit.platoons[0].radio_man && unit.platoons[2].radio_man);
            // The radio isn't with that platoon.
            assert_eq!(carrier(&unit, 5), Carrier::Radio);
            let is_lost = unit.loses(2, (10, 40), random);
            assert_eq!(is_lost, !unit.platoons[2].radio_man);
            lost += usize::from(!unit.platoons[2].radio_man);
            hit += usize::from(unit.radio_is_broken);
            assert!(unit.platoons[2].radio_man || carrier(&unit, 5) == Carrier::Runner);
        }
        assert!((35..=65).contains(&lost), "{lost}");
        assert!((15..=35).contains(&hit), "{hit}");
    }

    #[test]
    fn a_runner_who_is_killed_is_missed_once_he_should_be_back() {
        let lines = |now| Lines {
            now,
            cut_wires: &[Some(0); TELEPHONES],
        };
        let mut unit = on_the_radio();
        unit.radio_is_broken = true;
        let mut random = SeededRandom::new(1);
        for now in 1..=100 {
            unit.report(Claim::Holding, lines(now), &mut random);
        }
        let lost = unit.lost_runners.len();
        assert!((5..=30).contains(&lost), "{lost}");
        let back_at = unit.location().runner_overdue();
        unit.misses_runners(back_at);
        assert_eq!(unit.losses(), 0);
        unit.misses_runners(back_at + 100);
        assert_eq!(unit.losses(), lost);
        assert_eq!(unit.told_strength(1), (MEN, 0));
        assert!(unit.lost_runners.is_empty());
    }

    #[test]
    fn a_company_spares_a_patrol_by_the_men_it_has_now() {
        let place = Place {
            east: 3_300,
            north: 1_700,
        };
        let three_platoons = || {
            let mut unit = on_the_radio();
            unit.platoons.iter_mut().for_each(|platoon| platoon.men = 0);
            unit
        };
        for (men, sent) in [
            ([24, 24, 24], Some([21, 21, 20])),
            ([9, 8, 8], Some([5, 5, 5])),
            ([25, 0, 0], Some([15, 0, 0])),
            ([8, 8, 8], None),
        ] {
            let mut unit = three_platoons();
            for (platoon, men) in unit.platoons.iter_mut().zip(men) {
                platoon.men = men;
            }
            assert_eq!(unit.sends_a_patrol(place, 0), sent.is_some());
            assert_eq!(unit.patrols.len(), usize::from(sent.is_some()));
            let mut left: Vec<_> = unit.platoons[..3].iter().map(Platoon::men).collect();
            left.sort_by_key(|men| Reverse(*men));
            assert_eq!(left, sent.unwrap_or(men));
        }
        // Men who run can't be sent, and neither can those who are fighting for the player.
        let mut unit = three_platoons();
        unit.platoons[0].flees = true;
        unit.platoons[1].by_hand = true;
        unit.platoons[2].men = 24;
        assert!(!unit.sends_a_patrol(place, 0));
        unit.platoons[2].men = 25;
        assert!(unit.sends_a_patrol(place, 0));
        assert_eq!(unit.patrols[0].place(), unit.platoons[2].place());
    }

    #[test]
    fn losses_that_were_replaced_are_never_reported_wrong() {
        let mut random = SeededRandom::new(1);
        for seed in 0..40 {
            let mut unit = Sector::new(seed).units()[1].clone();
            for platoon in &mut unit.platoons {
                platoon.men -= 20;
            }
            unit.new_day(10, unit.regard, &mut random);
            for man in 0..20 * PLATOONS {
                unit.man_joins(man % PLATOONS, Morale::usual(50, 1.0));
            }
            let lines = Lines {
                now: 20,
                cut_wires: &[None; TELEPHONES],
            };
            unit.report(Claim::Holding, lines, &mut random);
            let report = unit.dispatches.reports()[0];
            assert_eq!(report.true_losses, 20 * PLATOONS);
            assert!(
                (20 * PLATOONS..=140).contains(&report.read.losses),
                "{report:?}"
            );
            let (men, _) = unit.told_strength(u64::MAX);
            assert!((MEN - 20..=MEN).contains(&men), "{men}");
        }
    }

    #[test]
    fn headquarters_knows_a_company_by_its_newest_report() {
        let mut unit = on_the_radio();
        unit.platoons[0].men -= 7;
        let mut random = SeededRandom::new(1);
        let whole = Lines {
            now: 10,
            cut_wires: &[None; TELEPHONES],
        };
        unit.report(Claim::Holding, whole, &mut random);
        let report = unit.dispatches.reports()[0];
        let read = report.read.losses;
        assert_eq!(unit.told_strength(report.arrives_at - 1), (MEN, 0));
        assert_eq!(unit.told_strength(report.arrives_at), (MEN - read, read));
        // The Roll Call finds out what is true.
        unit.new_day(report.arrives_at + 1, unit.regard, &mut random);
        let (men, losses) = unit.told_strength(report.arrives_at + 1);
        assert_eq!((men, losses), (MEN - 7, 7));
    }

    #[test]
    fn a_commander_writes_what_there_is_unless_they_are_afraid_or_do_not_trust_the_general() {
        let kept = Goods::kept_by(MEN, 0);
        let part = |goods: Goods| goods[Good::Food] / kept[Good::Food];
        for (trust, afraid, has, writes) in [
            (30, false, 1.0, 1.0),
            (29, false, 1.0, 0.6),
            (29, true, 0.1, 0.6),
            (50, true, 0.8, 0.8),
            (50, false, 0.1, 0.1),
        ] {
            let mut unit = Sector::new(1).units()[1].clone();
            unit.regard.trust = trust;
            let regard = Regard::new(50, if afraid { 100 } else { 0 });
            unit.in_charge
                .sleeps_on_it(regard, &mut SeededRandom::new(1));
            assert_eq!(unit.in_charge.hides_trouble(), afraid);
            unit.stores.goods = kept.times(has);
            let written = part(unit.writes_of_goods(MEN));
            assert!(
                (written - writes).abs() < 1e-4,
                "{trust} {afraid}: {written}"
            );
        }
    }

    proptest::proptest! {
        #[test]
        fn a_company_that_runs_short_asks_again_only_after_a_while(
            unit in 0..9_usize, waits in proptest::collection::vec(0..2 * ASKS_AGAIN_AFTER, 1..12),
            lacks: bool, stands: bool,
        ) {
            let mut unit = Sector::new(1).units()[unit].clone();
            if lacks {
                unit.stores.goods[Good::Winter] = 0.0;
            }
            if !stands {
                unit.platoons.iter_mut().for_each(|it| it.men = 0);
            }
            let (mut now, mut asked_at) = (0, None);
            for wait in waits {
                now += wait;
                let may = asked_at.is_none_or(|at| now - at >= ASKS_AGAIN_AFTER);
                let asks = unit.asks_for_supplies(now);
                proptest::prop_assert_eq!(asks, lacks && stands && may);
                if asks {
                    asked_at = Some(now);
                }
            }
        }
    }

    #[test]
    fn men_without_food_and_warmth_lose_morale_and_fall_sick_unless_the_player_leads_them() {
        let mut unit = Sector::new(1).units()[1].clone();
        let random = &mut SeededRandom::new(1);
        let usual = unit.usual_morale(Land::summa().finns.general.skill);
        unit.platoons[0].by_hand = true;
        unit.stores.goods = Goods::default();
        for _ in 0..24 * 60 {
            unit.lives_on_its_stores(1.0, 1.0, random);
        }
        assert!(unit.usual_morale(Land::summa().finns.general.skill).left() + 0.1 < usual.left());
        let [first, others @ ..] = &unit.platoons[..] else {
            panic!("a company has platoons");
        };
        assert_eq!(first.men, PLATOON);
        // Half of one in ten on the first day, on average.
        let left: usize = others.iter().map(|it| it.men).sum();
        let sick = others.len() * PLATOON - left;
        assert!((3..25).contains(&sick), "{sick}");
    }
}
