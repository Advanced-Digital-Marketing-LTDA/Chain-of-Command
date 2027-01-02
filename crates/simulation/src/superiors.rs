//! The officers between the general and the companies: one for each regiment and each battalion, and one for
//! the group that covers the main line. Every Order goes down through them, and every Report goes up.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dispatches::MARCH_TAKES;
use crate::in_charge::InCharge;
use crate::relations::{COMMANDER_REMOVED_BELOW, DayOfAUnit, MOST, share};
use crate::sector::{BATTALION, REGIMENT};
use crate::temperament::steadied;
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::{Land, News, Officer, Punishment, Regard, Sector, SeededRandom, Task, Temperament};

/// So many officers at most are between the general and a company.
pub(crate) const BETWEEN: usize = 2;
/// How often an officer who doesn't trust the general at all puts their own view into what they pass on.
const MEDDLES: f32 = 0.5;
/// How far before the place a Cautious officer lets an attack end, in metres.
const STOPS_SHORT: f32 = 400.0;

/// A made-up name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfficerName {
    initials: [u8; 2],
    surname: u8,
}

const INITIALS: &[u8] = b"AEHJKLMOPRTUVY";
/// The most common surnames in Finland.
const SURNAMES: [&str; 50] = [
    "Korhonen",
    "Virtanen",
    "Mäkinen",
    "Nieminen",
    "Mäkelä",
    "Hämäläinen",
    "Laine",
    "Heikkinen",
    "Koskinen",
    "Järvinen",
    "Lehtonen",
    "Lehtinen",
    "Saarinen",
    "Salminen",
    "Heinonen",
    "Niemi",
    "Heikkilä",
    "Kinnunen",
    "Salonen",
    "Turunen",
    "Salo",
    "Laitinen",
    "Rantanen",
    "Tuominen",
    "Karjalainen",
    "Jokinen",
    "Mattila",
    "Savolainen",
    "Lahtinen",
    "Ahonen",
    "Ojala",
    "Leppänen",
    "Kallio",
    "Leinonen",
    "Väisänen",
    "Hiltunen",
    "Pitkänen",
    "Miettinen",
    "Aaltonen",
    "Manninen",
    "Koivisto",
    "Hakala",
    "Anttila",
    "Laaksonen",
    "Hirvonen",
    "Lehto",
    "Räsänen",
    "Laakso",
    "Toivonen",
    "Rantala",
];

impl fmt::Display for OfficerName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [first, second] = self.initials.map(char::from);
        let surname = SURNAMES[usize::from(self.surname)];
        write!(f, "{first}. {second}. {surname}")
    }
}

impl Officer {
    pub fn name(&self) -> OfficerName {
        // The bytes that neither their skills nor the line of their service record come from.
        let [_, _, first, second, surname, ..] = self.service_record.to_le_bytes();
        let initial = |byte: u8| INITIALS[usize::from(byte) % INITIALS.len()];
        OfficerName {
            initials: [initial(first), initial(second)],
            surname: surname % SURNAMES.len() as u8,
        }
    }
}

/// What such an officer does to an Order or a Report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    /// The attack is to end before the place.
    StopsShort,
    /// The company is told to go back later than it should.
    Later,
    MoreLosses,
    FewerLosses,
    MoreEnemies,
    HidesTrouble,
}

/// An officer has passed on an Order or a Report, or will.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassedOn {
    /// Their number among those between the general and the companies.
    pub by: usize,
    pub name: OfficerName,
    /// When they pass it on.
    pub at: u64,
    pub change: Option<Change>,
    /// Whether they keep quiet about the change. It comes out at the end of the day.
    pub is_hidden: bool,
}

/// What an officer between the general and the companies leads, by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    Regiment(usize),
    Battalion(usize),
    /// The group that covers the main line.
    CoveringGroup,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Superior {
    pub(crate) in_charge: InCharge,
    pub(crate) regard: Regard,
    /// How often they have changed something today and kept quiet about it, since they took over.
    lies: usize,
}

impl Superior {
    pub(crate) fn new(regard: Regard, random: &mut SeededRandom) -> Self {
        let officer = Officer::of_a_unit(random);
        Self {
            in_charge: InCharge::new(officer, regard, random),
            regard,
            lies: 0,
        }
    }

    pub fn officer(&self) -> Officer {
        self.in_charge.officer
    }

    /// What they and the general think of each other.
    pub fn regard(&self) -> Regard {
        self.regard
    }

    pub fn awaits_a_replacement(&self) -> bool {
        self.in_charge.awaits_a_replacement()
    }

    pub fn lies(&self) -> usize {
        self.lies
    }

    fn is_guilty(&self) -> bool {
        self.officer().offended || self.lies > 0
    }

    /// The chance that they put their own view into what they pass on. Trust and good judgement keep them
    /// from it.
    fn meddles(&self) -> f32 {
        let own = MEDDLES * share(MOST - self.regard.trust, MOST);
        steadied(own, 0.0, self.officer().judgement())
    }

    /// What they make of this Order.
    fn changes(&self, task: Task, random: &mut SeededRandom) -> Option<Change> {
        let change = match (self.in_charge.temperament(), task) {
            (Temperament::Cautious, Task::Attack(_) | Task::SendPlatoon { attacks: true, .. }) => {
                Change::StopsShort
            }
            (Temperament::Stubborn, Task::WithdrawTo(_)) => Change::Later,
            _ => return None,
        };
        random.chance(self.meddles()).then_some(change)
    }

    /// What is left of a Report that says this once they have passed it on. Nobody gets the losses wrong that
    /// were counted already, or writes of more than everyone.
    fn passes_up(
        &self,
        news: News,
        counted: usize,
        everyone: usize,
        random: &mut SeededRandom,
    ) -> News {
        let new = news.losses.saturating_sub(counted);
        let told = if self.in_charge.lies_about(news.claim, new) {
            self.in_charge.writes(news.claim, new)
        } else if self.in_charge.temperament() != Temperament::Steady
            && random.chance(self.meddles())
        {
            News {
                losses: self.in_charge.temperament().writes(new),
                ..news
            }
        } else {
            return news;
        };
        News {
            losses: (counted + told.losses).min(everyone.max(news.losses)),
            ..told
        }
    }

    /// What they will think after a day that cost their companies this much.
    fn regard_tomorrow(&self, losses: f32, was_shelled: bool) -> Regard {
        self.regard.after_a_day(DayOfAUnit {
            losses,
            was_shelled,
            disobeyed: false,
            lies: self.lies,
        })
    }

    fn new_day(&mut self, regard: Regard, random: &mut SeededRandom) {
        self.in_charge.officer.offended = self.is_guilty();
        self.lies = 0;
        self.regard = regard;
        self.in_charge.sleeps_on_it(regard, random);
    }
}

/// How one version of a Report differs from the one before.
fn difference(before: News, after: News) -> Option<Change> {
    if before.claim != after.claim {
        return Some(if after.claim.sighting().is_some() {
            Change::MoreEnemies
        } else {
            Change::HidesTrouble
        });
    }
    match after.losses.cmp(&before.losses) {
        std::cmp::Ordering::Greater => Some(Change::MoreLosses),
        std::cmp::Ordering::Less => Some(Change::FewerLosses),
        std::cmp::Ordering::Equal => None,
    }
}

/// The task as the officer passes it on.
fn changed(land: Land, task: Task, change: Change, now: u64) -> Task {
    match (change, task.place()) {
        (Change::StopsShort, Some(place)) => {
            let short = land.behind(Point::from(place), STOPS_SHORT, now);
            task.elsewhere(short.into())
        }
        _ => task,
    }
}

/// So many regiments and battalions have these companies, which the general commands.
fn regiments_and_battalions(commanded: usize) -> (usize, usize) {
    let battalions = commanded.div_ceil(BATTALION);
    (battalions.div_ceil(REGIMENT), battalions)
}

/// One officer for everyone who needs one.
pub(crate) fn at_first(
    commanded: usize,
    companies: usize,
    regard: Regard,
    random: &mut SeededRandom,
) -> Vec<Superior> {
    let (regiments, battalions) = regiments_and_battalions(commanded.min(companies));
    let groups = usize::from(companies > commanded);
    let all = 0..regiments + battalions + groups;
    all.map(|_| Superior::new(regard, random)).collect()
}

impl Sector {
    /// The officers between the general and the companies: the regiments, the battalions and the group that
    /// covers the main line, in this order.
    pub fn superiors(&self) -> &[Superior] {
        &self.superiors
    }

    fn commanded(&self) -> usize {
        self.land.companies().min(self.units.len())
    }

    pub fn leads(&self, superior: usize) -> Leads {
        let (regiments, battalions) = regiments_and_battalions(self.commanded());
        if superior < regiments {
            Leads::Regiment(superior)
        } else if superior < regiments + battalions {
            Leads::Battalion(superior - regiments)
        } else {
            Leads::CoveringGroup
        }
    }

    /// The officers between the general and this company, the highest first.
    pub fn superiors_of(&self, unit: usize) -> Vec<usize> {
        let commanded = self.commanded();
        let (regiments, battalions) = regiments_and_battalions(commanded);
        if unit >= commanded {
            return vec![regiments + battalions];
        }
        let battalion = unit / BATTALION;
        vec![battalion / REGIMENT, regiments + battalion]
    }

    /// What Headquarters knows of what an officer has changed. What they kept quiet about comes out when the
    /// day is over.
    pub fn known_change(&self, it: &PassedOn) -> Option<Change> {
        let today = self.steps / crate::day::DAY * crate::day::DAY;
        let is_out = !it.is_hidden || self.ending().is_some() || it.at < today;
        it.change.filter(|_| it.at <= self.steps && is_out)
    }

    /// Sends an Order down through the officers.
    pub(crate) fn sends_down(&mut self, unit: usize, task: Task) {
        let mut officers = [None; BETWEEN];
        for (place, by) in officers.iter_mut().zip(self.superiors_of(unit)) {
            let superior = &self.superiors[by];
            *place = Some((by, superior.officer().name(), superior.in_charge.leading()));
        }
        let slows = self.general.slows_the_staff();
        let (now, company) = (self.steps, &mut self.units[unit]);
        company
            .dispatches_mut()
            .give_through(task, now, slows, officers);
    }

    /// An officer gets one of a company's Orders and decides how to pass it on.
    pub(crate) fn officer_gets_an_order(&mut self, unit: usize, number: usize, place: usize) {
        let order = self.units[unit].dispatches().orders()[number];
        let Some(by) = order.passed_on[place].map(|it| it.by) else {
            return;
        };
        let superior = &self.superiors[by];
        let name = superior.officer().name();
        // Whoever the player leads by hand does exactly what the player says.
        let change = if self.units[unit].is_manual {
            None
        } else {
            superior.changes(order.task, &mut self.random)
        };
        let task = change.map_or(order.task, |it| {
            changed(self.land, order.task, it, self.steps)
        });
        let waits = match change {
            Some(Change::Later) => superior.in_charge.temperament().lingers(),
            _ => 0,
        };
        let is_hidden = change.is_some() && superior.in_charge.hides_trouble();
        let orders = self.units[unit].dispatches_mut();
        orders.order_is_passed_on(number, place, (name, change, is_hidden), task, waits);
        if let Some(change) = change {
            let what = What::ChangesTheOrder(Who::Company(unit), change);
            let id = self.officer_does(by, what, order.event, is_hidden);
            self.units[unit].dispatches_mut().order_is(number, id);
        }
    }

    fn officer_does(
        &mut self,
        by: usize,
        what: What,
        because: Option<EventId>,
        is_hidden: bool,
    ) -> EventId {
        let who = Who::Superior(by);
        let regard = self.trace.why(Thing::Regard(who));
        let id = self.happens(who, what, regard.into_iter().chain(because));
        if is_hidden {
            self.superiors[by].lies += 1;
            self.trace.is_also_because(Thing::Deeds(who), id);
        }
        id
    }

    /// Replacements arrive, and Orders go from one officer to the next.
    pub(crate) fn superiors_go_on(&mut self) {
        let now = self.steps;
        for number in 0..self.superiors.len() {
            let superior = &mut self.superiors[number];
            if superior.in_charge.replacement_at != Some(now) {
                continue;
            }
            let before = superior.regard;
            superior.regard = before.of_a_replacement();
            superior.lies = 0;
            let (it, regard) = (&mut superior.in_charge, superior.regard);
            it.receive_replacement(now, regard, Officer::of_a_unit, &mut self.random);
            let who = Who::Superior(number);
            let why = self.trace.why(Thing::Replacement(who));
            let id = self.happens(who, What::ReplacementArrives, why);
            self.trace.is_over(Thing::Deeds(who));
            self.trace.is_because(Thing::Standing(who), [id]);
            self.regard_changes(who, before, regard, &[id]);
        }
        for unit in 0..self.units.len() {
            for (number, place) in self.units[unit].dispatches().reach_officers(now) {
                self.officer_gets_an_order(unit, number, place);
            }
        }
    }

    /// The Reports that arrive now have gone up through the officers, the lowest first.
    pub(crate) fn officers_pass_reports_on(&mut self) {
        for unit in 0..self.units.len() {
            let numbers = self.units[unit].dispatches().arriving_now(self.steps);
            for number in numbers {
                let above = self.superiors_of(unit).into_iter().rev();
                for (place, by) in above.enumerate() {
                    self.officer_gets_a_report(unit, number, place, by);
                }
            }
        }
    }

    fn officer_gets_a_report(&mut self, unit: usize, number: usize, place: usize, by: usize) {
        let dispatches = self.units[unit].dispatches();
        let report = dispatches.reports()[number];
        let everyone = dispatches.men();
        let superior = &self.superiors[by];
        let (before, counted) = (report.read, report.counted());
        let read = superior.passes_up(before, counted, everyone, &mut self.random);
        let change = difference(before, read);
        let is_lie = change.is_some() && superior.in_charge.hides_trouble();
        let passed_on = PassedOn {
            by,
            name: superior.officer().name(),
            at: self.steps,
            change,
            // Nobody tells their general that they have put a Report into their own words.
            is_hidden: change.is_some(),
        };
        let dispatches = self.units[unit].dispatches_mut();
        dispatches.report_is_passed_on(number, place, passed_on, read);
        if let Some(change) = change {
            let what = What::ChangesTheReport(Who::Company(unit), change);
            let id = self.officer_does(by, what, report.event, is_lie);
            self.units[unit].dispatches_mut().report_is(number, id);
        }
    }

    /// Nobody is punished twice.
    pub(crate) fn punish_superior(&mut self, number: usize, punishment: Punishment) {
        if self.superiors[number].awaits_a_replacement() {
            return;
        }
        let guilty = self.superiors[number].is_guilty();
        self.everyone_hears_of(Who::Superior(number), punishment, guilty);
        let replacement_at = self.steps + self.random.pick(MARCH_TAKES);
        self.superiors[number].in_charge.is_punished(replacement_at);
    }

    /// What the day has cost the companies of each officer, as a part of their men, and whether the
    /// general's guns have hit any of them.
    fn days_of_the_superiors(&self) -> Vec<Option<(f32, bool)>> {
        let mut days = vec![(0, 0, false); self.superiors.len()];
        for (number, unit) in self.units.iter().enumerate() {
            for by in self.superiors_of(number) {
                let (lost, men, was_shelled) = &mut days[by];
                *lost += unit.losses_today();
                *men += unit.men_this_morning();
                *was_shelled |= unit.was_shelled();
            }
        }
        let days = days.into_iter();
        days.map(|(lost, men, was_shelled)| {
            (men > 0).then(|| (lost as f32 / men as f32, was_shelled))
        })
        .collect()
    }

    /// What the officers will think of the general tomorrow, and the general of them.
    pub(crate) fn superiors_tomorrow(&self) -> Vec<Regard> {
        let days = self.days_of_the_superiors().into_iter();
        let superiors = self.superiors.iter().zip(days);
        superiors
            .map(|(it, day)| match day {
                Some((losses, was_shelled)) => it.regard_tomorrow(losses, was_shelled),
                None => it.regard,
            })
            .collect()
    }

    /// A new day begins for the officers, who think this from now on.
    pub(crate) fn superiors_begin_a_day(&mut self, regards: Vec<Regard>, night: &[EventId]) {
        for (number, regard) in regards.into_iter().enumerate() {
            let superior = &mut self.superiors[number];
            let before = superior.regard;
            superior.new_day(regard, &mut self.random);
            let who = Who::Superior(number);
            self.regard_changes(who, before, regard, night);
            self.standing_changes(who, before.standing, regard.standing, night);
        }
    }

    /// When the next Replacement for one of the officers arrives.
    pub(crate) fn next_superior_arrives(&self) -> Option<u64> {
        let all = self.superiors.iter();
        all.filter_map(|it| it.in_charge.replacement_at).min()
    }

    /// Those who have lost the general's confidence.
    pub(crate) fn superiors_in_disgrace(&self) -> Vec<usize> {
        let all = self.superiors.iter().enumerate();
        let lost = all.filter(|(_, it)| it.regard.standing < COMMANDER_REMOVED_BELOW);
        lost.map(|(number, _)| number).collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::{Claim, Order, Place, SectorCommand, Sighting};

    const EVERYONE: usize = 150;

    fn regard() -> impl Strategy<Value = Regard> {
        (0..=100, 0..=100, 0..=100).prop_map(|(standing, trust, fear)| Regard {
            standing,
            trust,
            fear,
        })
    }

    /// Any officer, who isn't afraid today.
    fn superior() -> impl Strategy<Value = Superior> {
        (any::<u64>(), regard()).prop_map(|(seed, regard)| {
            let random = &mut SeededRandom::new(seed);
            let fearless = Regard { fear: 0, ..regard };
            let it = Superior::new(fearless, random);
            Superior { regard, ..it }
        })
    }

    fn of(temperament: Temperament, trust: i32, it: &Superior) -> Superior {
        let mut it = it.clone();
        it.in_charge.officer.temperament = temperament;
        it.regard.trust = trust;
        it
    }

    fn afraid(it: &Superior) -> Superior {
        let mut it = it.clone();
        let most = Regard {
            fear: MOST,
            ..it.regard
        };
        it.in_charge = InCharge::new(it.officer(), most, &mut SeededRandom::new(0));
        assert!(it.in_charge.hides_trouble());
        it
    }

    fn a_place() -> impl Strategy<Value = Place> {
        (500..6_500, 500..3_500).prop_map(|(east, north)| Place { east, north })
    }

    fn attack() -> impl Strategy<Value = Task> {
        prop_oneof![
            a_place().prop_map(Task::Attack),
            (0..3_usize, a_place()).prop_map(|(platoon, to)| Task::SendPlatoon {
                platoon,
                to,
                attacks: true
            }),
        ]
    }

    /// What nobody has a reason to change.
    fn anything_else() -> impl Strategy<Value = Task> {
        prop_oneof![
            Just(Task::SendReport),
            a_place().prop_map(Task::Defend),
            a_place().prop_map(Task::Patrol),
            (0..3_usize, a_place()).prop_map(|(platoon, to)| Task::SendPlatoon {
                platoon,
                to,
                attacks: false
            }),
        ]
    }

    fn claim() -> impl Strategy<Value = Claim> {
        let trouble = vec![
            Claim::BrokenThrough,
            Claim::AttackFailed,
            Claim::MenRan,
            Claim::Surrendered,
        ];
        let quiet = vec![Claim::Holding, Claim::AllQuiet, Claim::InPosition];
        let seen = (a_place(), 20..400_usize).prop_map(|(at, men)| {
            Claim::Spotted(Sighting {
                at,
                men,
                tanks: 0,
                seen_at: 0,
            })
        });
        prop_oneof![
            prop::sample::select(trouble),
            prop::sample::select(quiet),
            seen
        ]
    }

    fn sector(seed: u64, temperament: Temperament, trust: i32) -> Sector {
        let mut sector = Sector::new(seed);
        for it in &mut sector.superiors {
            it.in_charge.officer.temperament = temperament;
            it.regard.trust = trust;
        }
        sector
    }

    fn last_order(sector: &Sector, unit: usize) -> Order {
        *sector.units[unit].dispatches().orders().last().unwrap()
    }

    /// Lets the time pass until the last officer has passed on the last Order of this company.
    fn goes_down(sector: &mut Sector, unit: usize) -> Order {
        for place in 0..BETWEEN {
            if let Some(it) = last_order(sector, unit).passed_on[place] {
                sector.steps = it.at;
                sector.superiors_go_on();
            }
        }
        last_order(sector, unit)
    }

    /// How many of these seeds make the officer change this.
    fn often(it: &Superior, task: Task) -> usize {
        let seeds = 0..400_u64;
        let changes = |seed: &u64| it.changes(task, &mut SeededRandom::new(*seed)).is_some();
        seeds.filter(changes).count()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// However many companies there are, each has one officer for its battalion and one for its regiment,
        /// or the one of the covering group, and nobody else has them.
        #[test]
        fn every_officer_leads_the_companies_that_belong_together(seed: u64) {
            let sector = Sector::new(seed);
            let companies = sector.units.len();
            let mut led = vec![0; sector.superiors.len()];
            for unit in 0..companies {
                let chain = sector.superiors_of(unit);
                for by in &chain {
                    led[*by] += 1;
                }
                let leads: Vec<Leads> = chain.iter().map(|it| sector.leads(*it)).collect();
                if unit < sector.commanded() {
                    let battalion = unit / BATTALION;
                    let expected = [Leads::Regiment(battalion / REGIMENT), Leads::Battalion(battalion)];
                    prop_assert_eq!(leads, expected);
                } else {
                    prop_assert_eq!(leads, [Leads::CoveringGroup]);
                }
            }
            prop_assert!(led.iter().all(|companies| *companies > 0), "nobody leads no one");
        }

        #[test]
        fn there_is_an_officer_for_everyone_who_needs_one(
            commanded in 0..40_usize, covering in 0..16_usize, seed: u64, regard in regard(),
        ) {
            let all = |covering| at_first(commanded, commanded + covering, regard, &mut SeededRandom::new(seed)).len();
            let (regiments, battalions) = regiments_and_battalions(commanded);
            prop_assert!(battalions * BATTALION >= commanded && regiments * REGIMENT >= battalions);
            prop_assert!(battalions * BATTALION < commanded + BATTALION);
            prop_assert!(regiments * REGIMENT < battalions + REGIMENT);
            prop_assert_eq!(all(0), regiments + battalions);
            prop_assert_eq!(all(covering) - all(0), usize::from(covering > 0));
        }

        /// The general's own words are kept, and only the officers whose nature it is change them.
        #[test]
        fn an_order_goes_down_officer_by_officer(
            seed: u64, unit in 0..9_usize, task in prop_oneof![attack(), anything_else(), a_place().prop_map(Task::WithdrawTo)],
            temperament in prop::sample::select(&Temperament::ALL[..]), trust in 0..=100, is_manual: bool,
        ) {
            let mut sector = sector(seed, temperament, trust);
            sector.units[unit].is_manual = is_manual;
            let written_at = sector.steps;
            sector.gives(unit, task);
            let order = goes_down(&mut sector, unit);
            prop_assert_eq!(order.asked, task);
            let passed_on: Vec<PassedOn> = order.passed_on.into_iter().flatten().collect();
            let by: Vec<usize> = passed_on.iter().map(|it| it.by).collect();
            prop_assert_eq!(&by, &sector.superiors_of(unit));
            let mut before = written_at;
            for it in &passed_on {
                prop_assert!(it.at > before);
                before = it.at;
                prop_assert_eq!(it.name, sector.superiors[it.by].officer().name());
                prop_assert!(!it.is_hidden, "nobody is afraid yet");
                prop_assert_eq!(sector.known_change(it), it.change);
                let can = match (temperament, task) {
                    (Temperament::Cautious, Task::Attack(_) | Task::SendPlatoon { attacks: true, .. }) => Some(Change::StopsShort),
                    (Temperament::Stubborn, Task::WithdrawTo(_)) => Some(Change::Later),
                    _ => None,
                };
                prop_assert!(it.change.is_none() || it.change == can && !is_manual && trust < MOST);
            }
            prop_assert_eq!(order.leaves_at, before);
            let is_shorter = passed_on.iter().any(|it| it.change == Some(Change::StopsShort));
            prop_assert_eq!(order.task != task, is_shorter);
            if let (Some(there), Some(asked), true) = (order.task.place(), task.place(), is_shorter) {
                let (_, behind) = sector.land.seen_from(asked.into(), there.into());
                prop_assert!(behind > 0.0, "it ends before the place, not past it");
                prop_assert_eq!(order.task.elsewhere(asked), task);
            }
            let events = sector.trace.all().filter(|(_, it)| matches!(it.what, What::ChangesTheOrder(..)));
            let changes = passed_on.iter().filter(|it| it.change.is_some());
            prop_assert_eq!(events.count(), changes.count());
        }

        /// Whoever holds back an Order does so for a while, and everyone after them gets it later.
        #[test]
        fn a_stubborn_officer_keeps_an_order_to_go_back(
            seed: u64, unit in 0..9_usize, to in a_place(),
        ) {
            let give = |temperament| {
                let mut sector = sector(seed, temperament, 0);
                sector.gives(unit, Task::WithdrawTo(to));
                goes_down(&mut sector, unit)
            };
            let [usual, late] = [Temperament::Steady, Temperament::Stubborn].map(give);
            let held = late.passed_on.iter().flatten().filter(|it| it.change == Some(Change::Later));
            let held = held.count() as u64;
            prop_assert_eq!(late.leaves_at - usual.leaves_at, held * Temperament::Stubborn.lingers());
            prop_assert_eq!(late.task, usual.task);
        }

        #[test]
        fn trust_and_judgement_keep_officers_from_changing_orders(
            it in superior(), task in attack(), trust in 0..=100, more in 0..=100_i32,
        ) {
            let cautious = |trust: i32| of(Temperament::Cautious, trust.min(MOST), &it);
            prop_assert!(often(&cautious(trust + more), task) <= often(&cautious(trust), task));
            prop_assert_eq!(often(&cautious(MOST), task), 0);
            prop_assert_eq!(often(&of(Temperament::Steady, 0, &it), task), 0);
            let mut experienced = cautious(0);
            let new = often(&experienced, task);
            experienced.in_charge.officer.fights = 1_000;
            prop_assert!(new > 0 && often(&experienced, task) < new);
            let mut leaderless = cautious(0);
            leaderless.in_charge.is_punished(1);
            prop_assert_eq!(often(&leaderless, task), 0);
        }

        /// They share the time of the Staff, and the better one of them leads, the sooner the Order is there.
        #[test]
        fn better_leaders_pass_an_order_on_sooner(
            seed: u64, percent in vec(60..160_u8, BETWEEN), better in 5..60_u8, which in 0..BETWEEN,
        ) {
            let sector = Sector::new(seed);
            let name = sector.superiors[0].officer().name();
            let leaves_at = |percent: &[u8]| {
                let mut officers = [None; BETWEEN];
                for (by, place) in officers.iter_mut().enumerate() {
                    *place = Some((by, name, f32::from(percent[by]) / 100.0));
                }
                let mut dispatches = sector.units[0].dispatches().clone();
                dispatches.give_through(Task::Hold, 100, 1.0, officers);
                dispatches.orders().last().unwrap().leaves_at
            };
            let mut improved = percent.clone();
            improved[which] += better;
            prop_assert!(leaves_at(&improved) < leaves_at(&percent));
            let mut dispatches = sector.units[0].dispatches().clone();
            dispatches.give(Task::Hold, 100, 1.0);
            let alone = dispatches.orders().last().unwrap().leaves_at;
            prop_assert!(leaves_at(&[100; BETWEEN]).abs_diff(alone) <= BETWEEN as u64);
        }

        /// What an officer makes of a Report is never fewer losses than were counted or more than there are men.
        #[test]
        fn a_report_changes_as_the_officer_is(
            it in superior(), claim in claim(), counted in 0..50_usize, new in 4..50_usize, seed: u64,
        ) {
            let news = News { claim, losses: counted + new };
            let random = || SeededRandom::new(seed);
            let passes = |it: &Superior| it.passes_up(news, counted, EVERYONE, &mut random());
            prop_assert_eq!(passes(&of(Temperament::Steady, 0, &it)), news);
            prop_assert_eq!(passes(&of(Temperament::Cautious, MOST, &it)), news);
            let cautious = passes(&of(Temperament::Cautious, 0, &it));
            let stubborn = passes(&of(Temperament::Stubborn, 0, &it));
            prop_assert!(stubborn.losses <= news.losses && news.losses <= cautious.losses);
            prop_assert!(cautious == news || difference(news, cautious) == Some(Change::MoreLosses));
            prop_assert!(stubborn == news || difference(news, stubborn) == Some(Change::FewerLosses));
            prop_assert_eq!(cautious == news, stubborn == news, "both by the same chance");

            let hides = passes(&afraid(&of(Temperament::Steady, MOST, &it)));
            prop_assert!(hides.losses < news.losses);
            match claim.sighting() {
                Some(seen) => {
                    prop_assert!(hides.claim.sighting().unwrap().men > seen.men);
                    prop_assert_eq!(difference(news, hides), Some(Change::MoreEnemies));
                }
                None if claim.is_trouble() => {
                    prop_assert_eq!(hides.claim, Claim::Holding);
                    prop_assert_eq!(difference(news, hides), Some(Change::HidesTrouble));
                }
                None => prop_assert!(hides.claim == claim || hides.claim == Claim::Holding),
            }
            for read in [cautious, stubborn, hides] {
                prop_assert!((counted..=EVERYONE).contains(&read.losses));
            }
            let nobody_new = News { claim: Claim::AllQuiet, losses: counted };
            for it in [it.clone(), afraid(&it)] {
                prop_assert_eq!(it.passes_up(nobody_new, counted, EVERYONE, &mut random()), nobody_new);
            }
        }

        /// The general reads what the officers have made of a Report, but what the company wrote stays the same,
        /// and the company isn't the one who lied.
        #[test]
        fn a_report_goes_up_officer_by_officer(seed: u64, unit in 0..9_usize, seen in claim()) {
            let mut sector = sector(seed, Temperament::Steady, MOST);
            for it in &mut sector.superiors {
                *it = afraid(it);
            }
            sector.report(unit, seen, &[]);
            let report = *sector.units[unit].dispatches().reports().last().unwrap();
            prop_assume!(!report.is_lost());
            sector.steps = report.arrives_at;
            sector.officers_pass_reports_on();
            let after = *sector.units[unit].dispatches().reports().last().unwrap();
            prop_assert_eq!((after.written, after.is_lie), (report.written, report.is_lie));
            let mut by: Vec<usize> = after.passed_on.iter().flatten().map(|it| it.by).collect();
            by.reverse();
            prop_assert_eq!(&by, &sector.superiors_of(unit));
            let changes = after.passed_on.iter().flatten().filter(|it| it.change.is_some());
            prop_assert_eq!(after.read != report.read, changes.clone().count() > 0);
            for it in after.passed_on.iter().flatten() {
                let is_changed = it.change.is_some();
                prop_assert_eq!(sector.superiors[it.by].lies(), usize::from(is_changed));
                prop_assert_eq!(it.is_hidden, is_changed);
                // It comes out once the day is over.
                prop_assert_eq!(sector.known_change(it), None);
                let mut tomorrow = sector.clone();
                tomorrow.steps = crate::day::DAY + sector.steps;
                prop_assert_eq!(tomorrow.known_change(it), it.change);
            }
        }

        #[test]
        fn a_hidden_change_costs_standing_when_the_day_is_over(
            seed: u64, lies in vec(0..4_usize, 4), lost in 0..40_usize,
        ) {
            let mut sector = Sector::new(seed);
            for (it, lies) in sector.superiors.iter_mut().zip(&lies) {
                it.lies = *lies;
            }
            let before: Vec<Superior> = sector.superiors.clone();
            let quiet = sector.superiors_tomorrow();
            for platoon in &mut sector.units[0].platoons {
                platoon.men -= lost.min(platoon.men) / 2;
            }
            let bloody = sector.superiors_tomorrow();
            let those_above = sector.superiors_of(0);
            for (number, (before, after)) in before.iter().zip(&quiet).enumerate() {
                let (was, is) = (before.regard.standing, after.standing);
                prop_assert_eq!(is < was, lies.get(number).is_some_and(|it| *it > 0));
                prop_assert!(is != was);
                prop_assert!(bloody[number].trust <= after.trust);
                if !those_above.contains(&number) {
                    prop_assert_eq!(bloody[number], *after, "it was another battalion");
                }
            }
            sector.superiors_begin_a_day(quiet.clone(), &[]);
            for (number, it) in sector.superiors.iter().enumerate() {
                prop_assert_eq!(it.regard, quiet[number]);
                prop_assert_eq!(it.lies(), 0);
                prop_assert_eq!(it.officer().offended, before[number].lies > 0, "it isn't forgotten");
            }
        }

        /// Until someone else comes, those below pass everything on as it is. Everyone else has heard of it.
        #[test]
        fn a_punished_officer_is_replaced_after_a_march(
            seed: u64, which in any::<prop::sample::Index>(), is_execution: bool, lied: bool, unit in 0..9_usize, to in a_place(),
        ) {
            let mut sector = sector(seed, Temperament::Cautious, 50);
            let number = which.index(sector.superiors.len());
            sector.superiors[number].lies = usize::from(lied);
            let (regards, before) = (sector.regards(), sector.superiors[number].clone());
            let standing = sector.relations.standing;
            let command = if is_execution { SectorCommand::ExecuteSuperior } else { SectorCommand::RemoveSuperior };
            sector.command(command(number));
            for ((who, before), (_, after)) in regards.iter().zip(sector.regards()) {
                prop_assert!(after.fear > before.fear, "{who:?}");
                prop_assert!(after.trust < before.trust || lied && after.trust == before.trust);
            }
            prop_assert_eq!(sector.relations.standing < standing, is_execution && !lied);
            let arrives_at = sector.superiors[number].in_charge.replacement_at.unwrap();
            prop_assert!(MARCH_TAKES.contains(&(arrives_at - sector.steps)));
            prop_assert_eq!(sector.next_superior_arrives(), Some(arrives_at));

            // Nobody is punished twice.
            let punished = (sector.regards(), sector.superiors.clone());
            sector.command(command(number));
            prop_assert_eq!(&(sector.regards(), sector.superiors.clone()), &punished);

            let mut meanwhile = sector.clone();
            meanwhile.gives(unit, Task::Attack(to));
            for it in goes_down(&mut meanwhile, unit).passed_on.iter().flatten() {
                prop_assert!(it.by != number || it.change.is_none());
            }

            sector.steps = arrives_at;
            sector.superiors_go_on();
            let new = &sector.superiors[number];
            prop_assert!(!new.awaits_a_replacement() && new.lies() == 0);
            prop_assert!(new.officer() != before.officer());
            prop_assert_eq!(new.regard.standing, crate::relations::START);
            prop_assert_eq!(sector.next_superior_arrives(), None);
        }

        #[test]
        fn a_name_belongs_to_an_officer_and_says_nothing_about_them(number: u64, other: u64) {
            let officer = |number: u64| Officer {
                service_record: number,
                ..Officer::of_a_unit(&mut SeededRandom::new(0))
            };
            let name = officer(number).name();
            prop_assert_eq!(name, officer(number).name());
            // Their skills and the line of their service record come from the other bytes.
            const KEPT: u64 = 0x0000_00ff_ffff_0000;
            let same = number & KEPT | other & !KEPT;
            prop_assert_eq!(officer(same).name(), name);
            let told = name.to_string();
            let surname = told.rsplit(' ').next().unwrap();
            prop_assert!(SURNAMES.contains(&surname));
            prop_assert_eq!(told.len(), surname.len() + "A. B. ".len());
        }
    }
}
