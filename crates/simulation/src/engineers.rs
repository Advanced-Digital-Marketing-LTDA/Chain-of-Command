//! The engineers of a division, and what they repair: bunkers that were lost, and telephone wires. There are only so
//! many of them, and whoever works in one place can't be in another. They go to what is broken by themselves, unless
//! the player wants to send them.

use serde::{Deserialize, Serialize};

use crate::gang::{Conditions, Gang};
use crate::ground::{Cover, hit_by_shells};
use crate::sector::{Falling, LOOKS_EVERY, PART_OF_A_TRENCH, REPAIR_TAKES, Sector};
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::Unit;
use crate::war::steps_in;
use crate::{Place, Side};

/// A division has two companies of engineers with three platoons each. Its 280 men make 93 in each of them.
const PLATOONS: usize = 6;
pub(crate) const MEN: usize = 93;
/// The Supreme Commander has three more companies, for the most important parts of the front.
const OF_THE_ARMY: usize = 9;

/// How much darkness a platoon needs for a concrete bunker that is damaged, which is five nights, and for one of
/// logs in place of one that is destroyed, which is two. Nobody works on a bunker by day.
const MENDS_IN: u64 = steps_in(75 * 3600);
const REBUILDS_IN: u64 = steps_in(30 * 3600);
/// How fast they get around, in metres a second, and how close to enemies they don't work, in metres.
const GO: f32 = 2.0;
pub(crate) const ENEMIES_WITHIN: f32 = 600.0;
/// Whoever names a place means what is broken within so many metres of it.
pub(crate) const MEANT_WITHIN: f32 = 1_500.0;
/// A line is under attack if anyone fights this close to it, in metres, or has in the last hours.
const ATTACKED_WITHIN: f32 = 2_000.0;
/// Chance that the shells before an attack bring down a bunker of logs. They do nothing to concrete.
const SHELLS_BREAK_LOGS: f32 = 0.1;

/// A telephone wire that is cut.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CutWire {
    pub since: u64,
    /// How many steps of work are left for a full and rested platoon.
    pub left: f32,
}

impl CutWire {
    pub fn at(now: u64) -> Self {
        Self {
            since: now,
            left: REPAIR_TAKES as f32,
        }
    }

    #[cfg(test)]
    pub const NEW: Self = Self {
        since: 0,
        left: REPAIR_TAKES as f32,
    };
}

/// What has happened to a bunker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Harm {
    /// Tanks have shot it to pieces. The concrete still stands.
    Damaged,
    /// It was blown up.
    Destroyed,
}

impl Harm {
    fn takes(self) -> u64 {
        match self {
            Self::Damaged => MENDS_IN,
            Self::Destroyed => REBUILDS_IN,
        }
    }
}

/// A bunker that nobody can fight from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Ruin {
    number: u64,
    pub at: Point,
    harm: Harm,
    since: u64,
    /// How many steps of work are left for a full platoon.
    left: f32,
    /// Whether the player has sent engineers to the company that had it.
    is_ordered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Job {
    Bunker(u64),
    /// Some of them are with this company, or on the way to it, for its wire.
    Wire(usize),
}

/// A platoon of engineers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Platoon {
    gang: Gang,
    at: Point,
    job: Option<Job>,
    /// Whether the Supreme Commander has lent it, and gets it back.
    is_lent: bool,
}

impl Platoon {
    fn new(at: Point, is_lent: bool) -> Self {
        Self {
            gang: Gang::of(MEN, MEN),
            at,
            job: None,
            is_lent,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Engineers {
    platoons: Vec<Platoon>,
    pub ruins: Vec<Ruin>,
    /// Where bunkers of logs stand in place of concrete ones.
    logs: Vec<Point>,
    next_number: u64,
}

/// What is broken somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    Bunker(Harm),
    /// The telephone wire of this company.
    Wire(usize),
    Railway(crate::Cut),
    Road(crate::Cut),
    /// So many craters are in the runway.
    Runway(usize),
}

/// How far a repair has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// A crew is on its way.
    Goes,
    Works,
    Waits(WaitsFor),
}

/// Why nobody works on something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    ACrew,
    /// Enemies are too close, or hold the place.
    Enemies,
    /// A bunker is only worked on in the dark.
    Darkness,
    /// The player has switched off automatic repairs, and hasn't named it.
    AnOrder,
}

/// Something that is broken, and who works on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repair {
    pub what: Broken,
    pub at: Place,
    pub since: u64,
    pub progress: Progress,
    /// How many men work on it or are on their way.
    pub men: usize,
    /// When it is done, if everything stays as it is now.
    pub done_at: Option<u64>,
}

impl Engineers {
    pub fn of_a_division(at: Point) -> Self {
        Self {
            platoons: vec![Platoon::new(at, false); PLATOONS],
            ruins: Vec::new(),
            logs: Vec::new(),
            next_number: 0,
        }
    }

    /// Those with nothing to do.
    fn free(&self) -> impl Iterator<Item = usize> {
        let all = self.platoons.iter().enumerate();
        all.filter(|(_, it)| it.job.is_none() && it.gang.men() > 0)
            .map(|(number, _)| number)
    }

    /// The free platoon that is closest to a place.
    fn closest_to(&self, at: Point) -> Option<usize> {
        let away = |it: &usize| self.platoons[*it].at.distance(at);
        self.free().min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    fn who_does(&self, job: Job) -> Option<&Platoon> {
        self.platoons.iter().find(|it| it.job == Some(job))
    }

    fn with_company(&mut self, unit: usize) -> Option<&mut Platoon> {
        let mut all = self.platoons.iter_mut();
        all.find(|it| it.job == Some(Job::Wire(unit)))
    }

    /// How many men all of them lack.
    pub fn lack(&self) -> usize {
        self.platoons.iter().map(|it| it.gang.lacks()).sum()
    }

    /// New men fill up the weakest platoons first. Returns how many they take.
    pub fn get(&mut self, men: usize) -> usize {
        let mut left = men;
        let mut all: Vec<&mut Platoon> = self.platoons.iter_mut().collect();
        all.sort_by_key(|it| it.gang.men());
        for platoon in all {
            left -= platoon.gang.gets(left);
        }
        men - left
    }

    fn is_waiting(&self, ruin: &Ruin) -> bool {
        self.who_does(Job::Bunker(ruin.number)).is_none()
    }

    /// How many bunkers of logs stand around here.
    fn logs_at(&self, line: Point, within: f32) -> usize {
        let near = self.logs.iter().filter(|at| at.distance(line) < within);
        near.count()
    }
}

impl Sector {
    /// So many bunkers around here can't be used any more, and this is why. One of logs is always destroyed, and goes
    /// first.
    pub(crate) fn bunkers_are_lost(
        &mut self,
        at: Point,
        (damaged, destroyed): (usize, usize),
        because: Option<EventId>,
    ) {
        let (now, its) = (self.steps, &mut self.engineers);
        let harms = [(Harm::Damaged, damaged), (Harm::Destroyed, destroyed)];
        for (harm, many) in harms {
            for _ in 0..many {
                let near = |log: &Point| log.distance(at) < PART_OF_A_TRENCH;
                let log = its.logs.iter().position(near);
                let harm = match log {
                    Some(log) => {
                        its.logs.swap_remove(log);
                        Harm::Destroyed
                    }
                    None => harm,
                };
                let number = its.next_number;
                its.next_number += 1;
                its.ruins.push(Ruin {
                    number,
                    at,
                    harm,
                    since: now,
                    left: harm.takes() as f32,
                    is_ordered: false,
                });
                self.trace.is_because(Thing::Ruin(number), because);
            }
        }
    }

    /// The shells before an attack bring down bunkers of logs here. Returns how many fall.
    pub(crate) fn shells_break_logs(&mut self, at: Point) -> usize {
        let logs = self.engineers.logs_at(at, PART_OF_A_TRENCH);
        let hits = (0..logs).filter(|_| self.random.chance(SHELLS_BREAK_LOGS));
        hits.count()
    }

    /// Engineers get as large a part of these new men as they are of everyone whom the division lacks. Returns how
    /// many they take.
    pub(crate) fn engineers_get_some_of(&mut self, men: usize) -> usize {
        let own = self.engineers.lack();
        let all = own + self.companies_lack();
        if all == 0 {
            return 0;
        }
        self.engineers.get(men * own / all)
    }

    /// How many platoons of engineers are ready to go somewhere, and how many there are.
    pub fn engineers(&self) -> (usize, usize) {
        let its = &self.engineers;
        (its.free().count(), its.platoons.len())
    }

    /// The player wants the bunkers in the trenches of this company back.
    pub(crate) fn engineers_are_ordered_to(&mut self, unit: usize) {
        let platoons = self.units[unit].platoons.iter();
        for ruin in &mut self.engineers.ruins {
            let near = |it: &crate::platoon::Platoon| it.at.distance(ruin.at) < PART_OF_A_TRENCH;
            ruin.is_ordered |= platoons.clone().any(near);
        }
    }

    /// Some of the closest platoon go to this company, if one is free.
    pub(crate) fn engineers_set_out(&mut self, unit: usize) {
        let at = self.units[unit].command_post();
        let now = self.steps;
        if self.units[unit].dispatches().engineers().is_some() {
            return;
        }
        if let Some(number) = self.engineers.closest_to(at) {
            let platoon = &mut self.engineers.platoons[number];
            platoon.job = Some(Job::Wire(unit));
            self.units[unit].engineers = platoon.gang.craft;
            self.units[unit].send_engineers(now);
        }
    }

    /// The engineers who are with this company work on its wire for so many steps. Returns whether it is mended.
    pub(crate) fn work_on_the_wire(&mut self, unit: usize, telephone: usize, steps: u64) -> bool {
        let here = at_a_wire(self.land, self.units[unit].command_post(), self.steps);
        let platoon = self.engineers.with_company(unit);
        let platoon = platoon.expect("only a platoon that has the job comes to a company");
        let Some(cut) = &mut self.cut_wires[telephone] else {
            return false;
        };
        platoon.gang.craft = self.units[unit].engineers;
        cut.left -= platoon.gang.works(steps, here);
        cut.left <= 0.0
    }

    /// Those who were with this company are free again, where it is now, and as good as they have become.
    pub(crate) fn engineers_come_back(&mut self, unit: usize) {
        let (at, craft) = (self.units[unit].command_post(), self.units[unit].engineers);
        if let Some(platoon) = self.engineers.with_company(unit) {
            (platoon.job, platoon.at, platoon.gang.craft) = (None, at, craft);
        }
    }

    /// Whether nobody can work here, because enemies are close or have taken the place.
    pub(crate) fn is_too_close_to_enemies(&self, at: Point) -> bool {
        let groups = self.army.groups.iter().chain(&self.beyond.soviets);
        let mut groups = groups.filter(|it| it.is_there() && !it.is_retreating());
        groups.any(|it| it.at.is_within(ENEMIES_WITHIN, at))
            || self.side_around(at) == Side::Soviets
    }

    /// Who holds the closest Strategic Point.
    fn side_around(&self, at: Point) -> Side {
        let away = |place: Place| Point::from(place).distance(at);
        let all = self.holders.each();
        let nearest = all.min_by(|(a, _), (b, _)| away(a.place).total_cmp(&away(b.place)));
        nearest.expect("every division has some").1
    }

    /// Whether the player has named what is broken here.
    fn is_meant(&self, at: Point) -> bool {
        let first = self.mends_first(Side::Finns);
        first.is_some_and(|it| at.is_within(MEANT_WITHIN, it.into()))
    }

    fn is_named(&self, ruin: &Ruin) -> bool {
        ruin.is_ordered || self.is_meant(ruin.at)
    }

    fn is_attacked_around(&self, at: Point) -> bool {
        let mut platoons = self.units.iter().flat_map(Unit::platoons);
        platoons.any(|it| it.is_fighting() && it.at.is_within(ATTACKED_WITHIN, at))
    }

    /// Whether a bunker is missing here. A new one of concrete takes the place of a ruin.
    fn is_missing_one(&self, ruin: &Ruin) -> bool {
        self.bunkers_lost_at(ruin.at) > 0
    }

    /// Whether engineers can go to this ruin.
    fn can_be_rebuilt(&self, ruin: &Ruin) -> bool {
        let may = !self.repairs_by_hand || self.is_named(ruin);
        may && self.is_missing_one(ruin) && !self.is_too_close_to_enemies(ruin.at)
    }

    /// Whoever is free goes to what comes first: what the player has named, then bunkers in a line under attack,
    /// then wires, then every other bunker, the closest one first.
    pub(crate) fn engineers_look_for_work(&mut self) {
        for number in 0..self.engineers.platoons.len() {
            let Some(Job::Bunker(ruin)) = self.engineers.platoons[number].job else {
                continue;
            };
            let its = self.engineers.ruins.iter().find(|it| it.number == ruin);
            if !its.is_some_and(|it| self.can_be_rebuilt(it)) {
                self.engineers.platoons[number].job = None;
            }
        }
        if self.engineers.free().next().is_none() {
            return;
        }
        let waiting = self.engineers.ruins.iter();
        let waiting = waiting.filter(|it| self.engineers.is_waiting(it) && self.can_be_rebuilt(it));
        let rank = |ruin: &Ruin| match () {
            () if self.is_named(ruin) => 0,
            () if self.is_attacked_around(ruin.at) => 1,
            () => 3,
        };
        let mut jobs: Vec<(u8, Job, Point)> = waiting
            .map(|it| (rank(it), Job::Bunker(it.number), it.at))
            .collect();
        if !self.repairs_by_hand {
            let units = self.units.iter().enumerate();
            let cut = units.filter(|(_, unit)| {
                let is_cut = |it: usize| self.cut_wires[it].is_some();
                unit.telephone().is_some_and(is_cut) && unit.dispatches().engineers().is_none()
            });
            jobs.extend(cut.map(|(unit, it)| (2, Job::Wire(unit), it.command_post())));
        }
        jobs.sort_by_key(|(rank, ..)| *rank);
        while let Some(&(rank, ..)) = jobs.first() {
            let same = jobs.iter().enumerate();
            let same = same.take_while(|(_, it)| it.0 == rank);
            let pairs = same.filter_map(|(job, it)| {
                let platoon = self.engineers.closest_to(it.2)?;
                let away = self.engineers.platoons[platoon].at.distance(it.2);
                Some((job, platoon, away))
            });
            let Some((job, platoon, _)) = pairs.min_by(|a, b| a.2.total_cmp(&b.2)) else {
                return;
            };
            match jobs.remove(job).1 {
                Job::Wire(unit) => {
                    self.engineers_set_out(unit);
                    let wire = self.units[unit].telephone().map(Thing::Wire);
                    let why = wire.map(|it| self.trace.why(it)).unwrap_or_default();
                    let company = Who::Company(unit);
                    let id = self.happens(Who::General, What::SendsEngineers(company), why);
                    self.trace.is_because(Thing::Engineers(company), [id]);
                }
                job @ Job::Bunker(_) => self.engineers.platoons[platoon].job = Some(job),
            }
        }
    }

    /// One minute for all engineers.
    pub(crate) fn engineers_go_on(&mut self) {
        self.engineers_look_for_work();
        let is_dark = self.land.is_dark(self.steps);
        let mut done = Vec::new();
        for platoon in &mut self.engineers.platoons {
            let Some(Job::Bunker(number)) = platoon.job else {
                platoon.gang.rests(LOOKS_EVERY);
                continue;
            };
            let mut ruins = self.engineers.ruins.iter_mut();
            let ruin = ruins.find(|it| it.number == number);
            let ruin = ruin.expect("whoever has lost their job has looked for another one");
            let goes = GO * (LOOKS_EVERY / steps_in(1)) as f32;
            let away = platoon.at.distance(ruin.at);
            if away > goes {
                platoon.at = platoon.at.towards(ruin.at, goes / away);
                continue;
            }
            platoon.at = ruin.at;
            if !is_dark {
                platoon.gang.rests(LOOKS_EVERY);
                continue;
            }
            let here = at_a_bunker(self.land, ruin.at, self.steps);
            ruin.left -= platoon.gang.works(LOOKS_EVERY, here);
            if ruin.left <= 0.0 {
                platoon.gang.craft.repairs_something();
                platoon.job = None;
                done.push(number);
            }
        }
        for number in done {
            let mut ruins = self.engineers.ruins.iter();
            let ruin = ruins.position(|it| it.number == number);
            let ruin = self
                .engineers
                .ruins
                .remove(ruin.expect("someone has just worked on it"));
            if ruin.harm == Harm::Destroyed {
                self.engineers.logs.push(ruin.at);
            }
            let why = self.trace.is_over(Thing::Ruin(number));
            let what = What::BunkerIsRebuilt(ruin.at.into(), ruin.harm);
            self.happens(Who::General, what, why);
        }
    }

    /// What one piece of a shelling does to engineers who work on a bunker there. Returns how many fall.
    pub(crate) fn fall_on_the_engineers(&mut self, falling: Falling, fires: EventId) -> usize {
        let chance = hit_by_shells(Cover::Trench.shells_left(), falling.shells, falling.area());
        let works = |it: &&mut Platoon| matches!(it.job, Some(Job::Bunker(_)));
        let all = self.engineers.platoons.iter_mut().filter(works);
        let hit = all.filter(|it| falling.hits(it.at));
        let fallen = hit.map(|it| it.gang.is_hit(chance, &mut self.random)).sum();
        if fallen > 0 {
            self.happens(Who::General, What::RepairCrewsFall(fallen), [fires]);
        }
        fallen
    }

    /// Shells or bombs have hit railway crews of this division.
    pub(crate) fn repair_crews_fall(&mut self, men: usize) {
        let railway = Thing::Railway(Who::General);
        let why = if self.trace.has(railway) {
            railway
        } else {
            Thing::Day
        };
        let why = self.trace.why(why);
        self.happens(Who::General, What::RepairCrewsFall(men), why);
    }

    /// Whether an Order to mend what is broken at this place means a bunker.
    pub fn has_a_ruin_near(&self, at: Place) -> bool {
        let mut ruins = self.engineers.ruins.iter();
        ruins.any(|it| it.at.is_within(MEANT_WITHIN, at.into()) && self.is_missing_one(it))
    }

    /// Every bunker and wire that is broken here, and who works on it.
    pub fn repairs(&self) -> Vec<Repair> {
        let now = self.steps;
        let bunkers = self
            .engineers
            .ruins
            .iter()
            .filter(|it| self.is_missing_one(it));
        let bunkers = bunkers.map(|ruin| {
            let platoon = self.engineers.who_does(Job::Bunker(ruin.number));
            let here = at_a_bunker(self.land, ruin.at, now);
            let progress = match platoon {
                Some(it) if it.at != ruin.at => Progress::Goes,
                Some(_) if !self.land.is_dark(now) => Progress::Waits(WaitsFor::Darkness),
                Some(_) => Progress::Works,
                None if self.is_too_close_to_enemies(ruin.at) => Progress::Waits(WaitsFor::Enemies),
                None if !self.can_be_rebuilt(ruin) => Progress::Waits(WaitsFor::AnOrder),
                None => Progress::Waits(WaitsFor::ACrew),
            };
            let done_at = platoon.and_then(|it| {
                let way = it.at.distance(ruin.at) / GO * steps_in(1) as f32;
                let needs = it.gang.needs(ruin.left, here)?;
                Some(after_so_much_darkness(self.land, now + way as u64, needs))
            });
            Repair {
                what: Broken::Bunker(ruin.harm),
                at: ruin.at.into(),
                since: ruin.since,
                progress,
                men: platoon.map_or(0, |it| it.gang.men()),
                done_at,
            }
        });
        let wires = self.units.iter().enumerate().filter_map(|(number, unit)| {
            let telephone = unit.telephone()?;
            let cut = self.cut_wires[telephone]?;
            let platoon = self.engineers.who_does(Job::Wire(number));
            let progress = match platoon {
                Some(_) if unit.has_engineers => Progress::Works,
                Some(_) => Progress::Goes,
                None if self.repairs_by_hand => Progress::Waits(WaitsFor::AnOrder),
                None => Progress::Waits(WaitsFor::ACrew),
            };
            let sent = unit.dispatches().engineers();
            Some(Repair {
                what: Broken::Wire(number),
                at: unit.command_post().into(),
                since: cut.since,
                progress,
                men: platoon.map_or(0, |it| it.gang.men()),
                done_at: sent.zip(platoon).and_then(|(sent, platoon)| {
                    let begins = now.max(sent.arrives_at);
                    let here = at_a_wire(self.land, unit.command_post(), begins);
                    Some(begins + platoon.gang.needs(cut.left, here)?)
                }),
            })
        });
        bunkers.chain(wires).collect()
    }
}

/// Engineers at a bunker work in the dark, because they have to hide.
fn at_a_bunker(land: crate::Land, at: Point, now: u64) -> Conditions {
    Conditions {
        weather: land.weather(at, now),
        dark: false,
    }
}

/// The dark holds up whoever looks for the ends of a wire.
fn at_a_wire(land: crate::Land, at: Point, now: u64) -> Conditions {
    Conditions {
        weather: land.weather(at, now),
        dark: land.is_dark(now),
    }
}

/// When so many steps of darkness are over, from now on.
fn after_so_much_darkness(land: crate::Land, now: u64, mut needs: u64) -> u64 {
    /// It looks only this often whether it is dark.
    const STEPS: u64 = 10 * LOOKS_EVERY;
    let mut at = now;
    while needs > 0 {
        let goes_on = STEPS.min(needs);
        if land.is_dark(at) {
            needs -= goes_on;
        }
        at += goes_on;
    }
    at
}

/// The engineers of the Supreme Commander, who go to the division where most is waiting for someone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct ArmyEngineers {
    /// Those whom nobody has now.
    waiting: Vec<Platoon>,
}

impl ArmyEngineers {
    pub fn new() -> Self {
        let at = Point {
            east: 0.0,
            north: 0.0,
        };
        Self {
            waiting: vec![Platoon::new(at, true); OF_THE_ARMY],
        }
    }

    /// Divisions give back whoever has nothing left to do, and those that lack a crew get one each.
    pub fn go_on(&mut self, sectors: &mut [&mut Sector]) {
        for sector in sectors.iter_mut() {
            let idle = |it: &mut Platoon| it.is_lent && it.job.is_none();
            self.waiting
                .extend(sector.engineers.platoons.extract_if(.., idle));
        }
        while !self.waiting.is_empty() {
            let lacks = |sector: &Sector| {
                let its = &sector.engineers;
                let ruins = its.ruins.iter().filter(|it| its.is_waiting(it));
                let ruins = ruins.filter(|it| sector.can_be_rebuilt(it)).count();
                ruins.saturating_sub(its.free().count())
            };
            let most = sectors.iter_mut().max_by_key(|it| lacks(it));
            let Some(sector) = most.filter(|it| lacks(it) > 0) else {
                return;
            };
            let platoon = self.waiting.pop().expect("some are waiting");
            // They come by train to Headquarters.
            sector.engineers.platoons.push(Platoon {
                at: sector.land.ground.headquarters.into(),
                ..platoon
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::day::{DAY, HOUR};
    use crate::{Group, SectorCommand};

    /// How far bunkers are from Headquarters here, and what has happened to each.
    fn lost(many: std::ops::Range<usize>) -> impl Strategy<Value = Vec<(f32, f32, bool)>> {
        vec((-800.0..800.0_f32, -800.0..800.0_f32, any::<bool>()), many)
    }

    /// A division without enemies, which has lost these.
    fn sector(lost: &[(f32, f32, bool)]) -> Sector {
        let mut sector = Sector::new(1);
        sector.army.groups.clear();
        let at: Point = sector.land.ground.headquarters.into();
        for (east, north, is_destroyed) in lost {
            let at = Point {
                east: at.east + east,
                north: at.north + north,
            };
            let harm = if *is_destroyed { (0, 1) } else { (1, 0) };
            sector.bunkers_are_lost(at, harm, None);
        }
        sector
    }

    fn goes_on(sector: &mut Sector) {
        sector.steps += LOOKS_EVERY;
        sector.engineers_go_on();
    }

    fn left(sector: &Sector) -> f32 {
        sector.engineers.ruins.iter().map(|it| it.left).sum()
    }

    /// The minutes until nothing is left to do.
    fn takes(mut sector: Sector) -> u64 {
        let began = sector.steps;
        while !sector.engineers.ruins.is_empty() {
            goes_on(&mut sector);
            assert!(sector.steps - began < 60 * DAY, "nobody finishes it");
        }
        sector.steps - began
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Without any Order, everything is repaired. Each platoon works in one place and no two in the same, all of
        /// them work if there is enough for them, the rest waits, and nobody works by day.
        #[test]
        fn engineers_repair_every_bunker_by_themselves(lost in lost(1..14)) {
            let mut sector = sector(&lost);
            let mut minutes = 0;
            while !sector.engineers.ruins.is_empty() {
                let before = left(&sector);
                let is_day = !sector.land.is_dark(sector.steps + LOOKS_EVERY);
                goes_on(&mut sector);
                let its = &sector.engineers;
                let mut jobs: Vec<u64> = its.platoons.iter().filter_map(|it| match it.job {
                    Some(Job::Bunker(ruin)) => Some(ruin),
                    _ => None,
                }).collect();
                jobs.sort_unstable();
                let busy = jobs.len();
                jobs.dedup();
                prop_assert_eq!(jobs.len(), busy);
                prop_assert!(!is_day || left(&sector) == before);
                let (free, all) = sector.engineers();
                prop_assert_eq!((free, all), (PLATOONS - busy, PLATOONS));
                let waits = |it: &&Repair| it.progress == Progress::Waits(WaitsFor::ACrew);
                let waiting = sector.repairs().iter().filter(waits).count();
                prop_assert_eq!(waiting + busy, sector.engineers.ruins.len());
                // Someone who has just finished finds the next one a minute later.
                prop_assert!(waiting == 0 || free == 0 || left(&sector) < before);
                minutes += 1;
                prop_assert!(minutes < 60 * 24 * 60, "nobody finishes it");
            }
            let destroyed = lost.iter().filter(|it| it.2).count();
            prop_assert_eq!(sector.engineers.logs.len(), destroyed);
            for at in &sector.engineers.logs {
                prop_assert_eq!(sector.bunkers_lost_at(*at), 0);
            }
        }

        /// More damage than crews takes longer, and so does everything for platoons that have lost men.
        #[test]
        fn fewer_hands_for_more_work_take_longer(spot in lost(1..2), more in 1..3_usize, part in 0.3..0.8_f32) {
            let usual = takes(sector(&spot));
            let many = vec![spot[0]; PLATOONS * more + 1];
            prop_assert!(takes(sector(&many)) > usual);
            let mut weak = sector(&spot);
            let mut random = crate::SeededRandom::new(7);
            for platoon in &mut weak.engineers.platoons {
                platoon.gang.is_hit(part, &mut random);
            }
            prop_assert!(takes(weak) > usual);
        }

        /// A wire takes those who have lost men or are worn out longer, and a full platoon about as long as it should.
        #[test]
        fn fewer_or_tired_men_mend_a_wire_later(
            part in 0.3..0.8_f32, worked in 1..30_u64, unit: prop::sample::Index,
        ) {
            let takes = |part: f32, worked: u64| {
                let mut sector = sector(&[]);
                let with_one = (0..sector.units.len()).filter(|it| sector.units[*it].telephone().is_some());
                let unit = *unit.get(&with_one.collect::<Vec<_>>());
                let telephone = sector.units[unit].telephone().unwrap();
                sector.cut_wires[telephone] = Some(CutWire::NEW);
                sector.engineers_set_out(unit);
                let gang = &mut sector.engineers.with_company(unit).unwrap().gang;
                gang.is_hit(part, &mut crate::SeededRandom::new(7));
                gang.works(worked * HOUR, Conditions { weather: sector.land.weather_here(0), dark: false });
                (1..).find(|_| sector.work_on_the_wire(unit, telephone, 1)).unwrap()
            };
            let usual: u64 = takes(0.0, 0);
            prop_assert!((REPAIR_TAKES / 2..=4 * REPAIR_TAKES).contains(&usual), "{usual}");
            prop_assert!(takes(part, 0) > usual);
            prop_assert!(takes(0.0, worked) > usual);
        }

        /// With repairs by hand, they only go where the player has sent them or to what the player has named.
        #[test]
        fn nobody_sets_out_alone_if_the_player_wants_to_send_them(lost in lost(1..8), named: prop::sample::Index) {
            let mut sector = sector(&lost);
            sector.repairs_by_hand = true;
            (0..30).for_each(|_| goes_on(&mut sector));
            prop_assert_eq!(sector.engineers(), (PLATOONS, PLATOONS));
            let is_waiting = |it: &Repair| it.progress == Progress::Waits(WaitsFor::AnOrder);
            prop_assert!(sector.repairs().iter().all(is_waiting));
            let place: Place = named.get(&sector.engineers.ruins).at.into();
            prop_assert!(sector.has_a_ruin_near(place));
            sector.command(SectorCommand::MendFirst(place));
            goes_on(&mut sector);
            let (free, _) = sector.engineers();
            prop_assert!(free < PLATOONS);
            for repair in sector.repairs() {
                let meant = Point::from(repair.at).is_within(MEANT_WITHIN, place.into());
                prop_assert!(meant || is_waiting(&repair));
            }
        }

        /// Nobody works close to enemies. They go on once those have left.
        #[test]
        fn engineers_keep_away_from_enemies(spot in lost(1..2), away in 0.0..2.0_f32) {
            let mut sector = sector(&spot);
            let ruin = sector.engineers.ruins[0].at;
            let at = Point { east: ruin.east + away * ENEMIES_WITHIN, ..ruin };
            sector.army.groups.push(Group::arriving(sector.land, 50, 0, at));
            goes_on(&mut sector);
            let (free, all) = sector.engineers();
            prop_assert_eq!(free == all, at.is_within(ENEMIES_WITHIN, ruin));
            sector.army.groups.clear();
            goes_on(&mut sector);
            prop_assert_eq!(sector.engineers().0, all - 1);
        }

        /// Tanks damage concrete and charges destroy it. A bunker of logs is always destroyed.
        #[test]
        fn a_bunker_of_logs_is_always_destroyed(spot in lost(1..2), again: bool) {
            let mut sector = sector(&[]);
            let at = sector.land.ground.headquarters.into();
            sector.bunkers_are_lost(at, (1, 1), None);
            let harms: Vec<Harm> = sector.engineers.ruins.iter().map(|it| it.harm).collect();
            prop_assert_eq!(harms, [Harm::Damaged, Harm::Destroyed]);
            sector.engineers.ruins.clear();
            sector.engineers.logs.push(at);
            let harm = if again { (1, 0) } else { (0, 1) };
            let away = Point { east: at.east + spot[0].0.abs() + PART_OF_A_TRENCH, ..at };
            sector.bunkers_are_lost(away, (1, 0), None);
            prop_assert_eq!(sector.engineers.ruins[0].harm, Harm::Damaged);
            prop_assert_eq!(sector.engineers.logs.len(), 1);
            sector.bunkers_are_lost(at, harm, None);
            prop_assert_eq!(sector.engineers.ruins[1].harm, Harm::Destroyed);
            prop_assert!(sector.engineers.logs.is_empty());
        }

        /// Platoons that the Supreme Commander lends go only where someone waits for a crew, nobody is lost on the
        /// way, and all of them come back.
        #[test]
        fn lent_platoons_go_where_most_is_waiting(many in vec(0..20_usize, 2..4)) {
            let spot = (300.0, 300.0, true);
            let mut all: Vec<Sector> = many.iter().map(|it| sector(&vec![spot; *it])).collect();
            let mut army = ArmyEngineers::new();
            let count = |all: &[Sector], army: &ArmyEngineers| {
                all.iter().map(|it| it.engineers.platoons.len()).sum::<usize>() + army.waiting.len()
            };
            let whole = count(&all, &army);
            let hour = |all: &mut Vec<Sector>, army: &mut ArmyEngineers| {
                for sector in &mut *all {
                    (0..HOUR / LOOKS_EVERY).for_each(|_| goes_on(sector));
                }
                army.go_on(&mut all.iter_mut().collect::<Vec<_>>());
            };
            hour(&mut all, &mut army);
            prop_assert_eq!(count(&all, &army), whole);
            let lacks: Vec<usize> = many.iter().map(|it| it.saturating_sub(PLATOONS)).collect();
            let lent: Vec<usize> = all.iter().map(|it| it.engineers.platoons.len() - PLATOONS).collect();
            let all_lack: usize = lacks.iter().sum();
            prop_assert_eq!(lent.iter().sum::<usize>(), all_lack.min(OF_THE_ARMY));
            prop_assert!(lent.iter().zip(&lacks).all(|(lent, lacks)| lent <= lacks));
            for sector in &mut all {
                sector.engineers.ruins.clear();
            }
            hour(&mut all, &mut army);
            prop_assert_eq!(army.waiting.len(), OF_THE_ARMY);
            prop_assert_eq!(count(&all, &army), whole);
        }

        /// Shells hit those who work where they land and nobody else, and new men take their places.
        #[test]
        fn shells_hit_engineers_at_work(spot in lost(1..2), away in 0.0..3.0_f32, new in 0..200_usize) {
            let mut sector = sector(&spot);
            goes_on(&mut sector);
            let ruin = sector.engineers.ruins[0].at;
            let works = |it: &Platoon| it.job.is_some();
            for platoon in sector.engineers.platoons.iter_mut().filter(|it| works(it)) {
                platoon.at = ruin;
            }
            let reach = 100.0;
            let middle = Point { north: ruin.north + away * reach, ..ruin };
            let falling = Falling { middle, reach, shells: 400.0, is_ours: false };
            let fires = sector.happens(Who::General, What::DayBegins, []);
            let fallen = sector.fall_on_the_engineers(falling, fires);
            prop_assert_eq!(fallen > 0, falling.hits(ruin));
            prop_assert_eq!(sector.engineers.lack(), fallen);
            prop_assert!(sector.engineers.platoons.iter().all(|it| works(it) || it.gang.lacks() == 0));
            prop_assert_eq!(sector.engineers.get(new), new.min(fallen));
            prop_assert_eq!(sector.engineers.lack(), fallen - new.min(fallen));
        }
    }
}
