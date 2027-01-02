//! Airfields: the guns that protect them, the craters that close them, the crews who fill those, and the aircraft
//! that stand there. Both sides follow the same rules.

use serde::{Deserialize, Serialize};

use crate::air::{Emplacement, Flak, Flight, records};
use crate::day::{DAY, HOUR};
use crate::engineers::{Broken, Progress, Repair, WaitsFor};
use crate::gang::{Conditions, Gang};
use crate::terrain::Point;
use crate::unit_battle::UnitBattle;
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Land, Place, SeededRandom, Side, Water};

/// The strip that aircraft need to take off and land goes east and west, and is so long and wide, in metres.
const LONG: f32 = 600.0;
const WIDE: f32 = 50.0;
/// How long a full crew needs for a crater in it.
const FILLS_IN: u64 = 2 * HOUR;
/// A full crew, and how many men there are in most of them.
const FULL_CREW: usize = 52;
const CREW: usize = 30;
/// The crew takes cover while enemy aircraft are this close, in metres.
const TAKES_COVER_WITHIN: f32 = 5_000.0;
/// Aircraft and stores on the ground stand up to this far from the middle, in metres. Bombs on an airfield fall on
/// the same ground.
const STAND_WITHIN: f32 = 300.0;
/// The fuel and bombs of an airfield lie in so many stores around it, and so many of those that were destroyed are
/// filled again each day.
const STORES: usize = 10;
const STORES_A_DAY: usize = 1;
/// For how many aircraft a full store of the Finns and of the Soviets has enough, and how much one takes, in
/// kilograms.
const LOADS: [usize; 2] = [30, 250];
pub(crate) const LOAD: f32 = 1_500.0;
/// Nobody uses an airfield this close to enemies, in metres.
pub(crate) const ENEMIES_WITHIN: f32 = 5_000.0;
/// How thick the ice of a lake has to be for an airfield on it, in centimetres.
const ICE: f32 = 40.0;
/// How fast guns are moved, in metres a second, and how long it takes to pack them up and dig them in again.
const GUNS_MOVE: f32 = 4.0;
const DIG_IN: u64 = steps_in(2 * 3600);

/// Which part of the bombs on an airfield land on the strip, if they fall up to so many metres from the middle.
pub(crate) fn part_on_the_strip(reach: f32) -> f32 {
    LONG * WIDE / (std::f32::consts::PI * reach * reach)
}

/// So many guns of a kind, as in the sources.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Guns {
    mm: u32,
    guns: usize,
    from: crate::calendar::Day,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Record {
    name: String,
    side: Side,
    at: Place,
    #[serde(default)]
    is_on_ice: bool,
    guns: Vec<Guns>,
}

/// An airfield as it is now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Airfield {
    number: usize,
    flak: Vec<Flak>,
    /// How many craters are in the strip, and how many steps of work are left for a full crew.
    craters: usize,
    left: f32,
    /// When the first of them landed.
    since: u64,
    crew: Gang,
    /// Whether the crew is in cover.
    hides: bool,
    /// Whether the ice doesn't bear aircraft now, or enemies are too close.
    has_no_ice: bool,
    is_under_threat: bool,
    /// How many aircraft stand here, and how many were destroyed here since midnight.
    parked: usize,
    destroyed: usize,
    /// How many of its stores are left, and for how many aircraft they have fuel and bombs today.
    stores: usize,
    loads: usize,
}

/// What a raid has done to an airfield.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Raid {
    pub craters: usize,
    /// Aircraft on the ground that are destroyed.
    pub aircraft: usize,
    /// For how many aircraft fuel and bombs are destroyed.
    pub loads: usize,
}

impl Airfield {
    /// Every airfield of both sides, as the War begins.
    pub(crate) fn all() -> Vec<Self> {
        let all = records().airfields.iter().enumerate();
        let new = |(number, record): (usize, &Record)| {
            let guns = record.guns.iter();
            let at = Emplacement::Airfield(record.side);
            Self {
                number,
                flak: guns
                    .map(|it| Flak::new(at, it.mm, it.guns, it.from))
                    .collect(),
                craters: 0,
                left: 0.0,
                since: 0,
                crew: Gang::of(CREW, FULL_CREW),
                hides: false,
                has_no_ice: record.is_on_ice,
                is_under_threat: false,
                parked: 0,
                destroyed: 0,
                stores: STORES,
                loads: STORES * LOADS[record.side as usize],
            }
        };
        all.map(new).collect()
    }

    /// What every airfield is called, where it is and whose it is, in the same order.
    pub fn on_the_map() -> impl Iterator<Item = (&'static str, Place, Side)> {
        let all = records().airfields.iter();
        all.map(|it| (it.name.as_str(), it.at, it.side))
    }

    fn record(&self) -> &'static Record {
        &records().airfields[self.number]
    }

    pub fn name(&self) -> &'static str {
        &self.record().name
    }

    pub fn side(&self) -> Side {
        self.record().side
    }

    pub fn place(&self) -> Place {
        self.record().at
    }

    pub(crate) fn at(&self) -> Point {
        self.place().into()
    }

    /// Whether it is on a frozen lake.
    #[cfg(test)]
    pub(crate) fn is_on_ice(&self) -> bool {
        self.record().is_on_ice
    }

    /// Whether aircraft can take off and land.
    pub fn is_open(&self) -> bool {
        self.craters == 0 && !self.has_no_ice && !self.is_under_threat
    }

    /// Whether aircraft can leave it for good, even if the enemy is close.
    pub(crate) fn can_be_left(&self) -> bool {
        self.craters == 0 && !self.has_no_ice
    }

    /// Whether aircraft can belong here. Craters are filled soon.
    pub(crate) fn can_be_lived_in(&self) -> bool {
        !self.has_no_ice && !self.is_under_threat
    }

    pub fn has_ice(&self) -> bool {
        !self.has_no_ice
    }

    pub fn is_under_threat(&self) -> bool {
        self.is_under_threat
    }

    /// How many aircraft stand here.
    pub fn parked(&self) -> usize {
        self.parked
    }

    pub(crate) fn has_parked(&mut self, aircraft: usize) {
        self.parked = aircraft;
    }

    pub(crate) fn destroyed(&self) -> usize {
        self.destroyed
    }

    /// Others come for those who were lost.
    pub(crate) fn day_begins(&mut self) {
        self.destroyed = 0;
    }

    /// How much of its fuel and bombs hasn't been destroyed, from 0 to 1.
    pub fn stores(&self) -> f32 {
        self.stores as f32 / STORES as f32
    }

    /// Whether so many aircraft can take off, with fuel and bombs.
    pub(crate) fn can_send(&self, aircraft: usize) -> bool {
        self.is_open() && self.loads >= aircraft
    }

    /// For how many aircraft it has fuel and bombs.
    pub(crate) fn loads(&self) -> usize {
        self.loads
    }

    /// So many aircraft are fuelled and loaded.
    pub(crate) fn sends(&mut self, aircraft: usize) {
        self.loads -= aircraft;
    }

    /// So many that were loaded don't leave from here after all. What was destroyed meanwhile stays lost.
    pub(crate) fn unloads(&mut self, aircraft: usize) {
        let room = self.stores * LOADS[self.side() as usize];
        self.loads = (self.loads + aircraft).min(room);
    }

    pub fn craters(&self) -> usize {
        self.craters
    }

    /// Its anti-aircraft guns: how large they are in millimetres, how many, and when they are there.
    pub fn guns(&self) -> impl Iterator<Item = (u32, usize, u64)> {
        self.flak.iter().map(|it| (it.mm, it.guns, it.from))
    }

    /// What its crew has to do, if anything.
    pub fn repair(&self, land: Land, now: u64) -> Option<Repair> {
        let needs = self.crew.needs(self.left, self.conditions(land, now))?;
        (self.craters > 0).then(|| Repair {
            what: Broken::Runway(self.craters),
            at: self.place(),
            since: self.since,
            progress: if self.hides {
                Progress::Waits(WaitsFor::Enemies)
            } else {
                Progress::Works
            },
            men: self.crew.men(),
            done_at: Some(now + needs),
        })
    }

    fn conditions(&self, land: Land, now: u64) -> Conditions {
        Conditions {
            weather: land.weather(self.at(), now),
            dark: land.is_dark(now),
        }
    }

    /// A minute goes by here. `enemies` says whether any are close on the ground.
    pub(crate) fn goes_on(&mut self, now: u64, land: Land, flights: &[Flight], enemies: bool) {
        if now.is_multiple_of(DAY) {
            self.flak.iter_mut().for_each(Flak::gets_shells);
            self.stores = STORES.min(self.stores + STORES_A_DAY);
            self.loads = self.stores * LOADS[self.side() as usize];
        }
        self.has_no_ice = self.record().is_on_ice && land.ice_on(Water::Lake, now) < ICE;
        self.is_under_threat = enemies;
        let at = self.at();
        let side = self.side();
        let is_close = |it: &Flight| {
            let there = it.is_at(now).filter(|_| it.side != side);
            there.is_some_and(|there| there.is_within(TAKES_COVER_WITHIN, at))
        };
        self.hides = enemies || flights.iter().any(is_close);
        if self.craters == 0 || self.hides {
            self.crew.rests(MEETS_EVERY);
            return;
        }
        let here = self.conditions(land, now);
        self.left -= self.crew.works(MEETS_EVERY, here);
        let still = (self.left / FILLS_IN as f32).ceil().max(0.0) as usize;
        for _ in still..self.craters {
            self.crew.craft.repairs_something();
        }
        self.craters = still;
    }

    /// Its guns fire at a flight of the enemy as it was in the minute before now. Returns how many aircraft fall.
    pub(crate) fn fires_at(
        &mut self,
        flight: &Flight,
        now: u64,
        random: &mut SeededRandom,
    ) -> usize {
        if flight.side == self.side() {
            return 0;
        }
        let stands = self.at();
        let mut fallen = 0;
        for piece in 0..MEETS_EVERY / UnitBattle::PIECE {
            let then = now.saturating_sub(piece * UnitBattle::PIECE);
            let Some(at) = flight.is_at(then) else {
                continue;
            };
            let away = stands.distance(at);
            for flak in self.flak.iter_mut().filter(|it| it.is_there(then)) {
                let shots = flak.fires(away, flight.height());
                let hits = shots > 0 && random.chance(flak.hits(shots) * flight.sees());
                fallen += usize::from(hits && fallen < flight.aircraft);
            }
        }
        fallen
    }

    /// These bombs have landed, somewhere. Each of them can do damage.
    pub(crate) fn is_bombed(
        &mut self,
        bombs: &[Point],
        now: u64,
        random: &mut SeededRandom,
    ) -> Raid {
        let at = self.at();
        if !bombs.iter().any(|it| it.is_within(STAND_WITHIN + LONG, at)) {
            return Raid::default();
        }
        let on_the_strip = |it: &&Point| {
            (it.east - at.east).abs() <= LONG / 2.0 && (it.north - at.north).abs() <= WIDE / 2.0
        };
        let craters = bombs.iter().filter(on_the_strip).count();
        if craters > 0 && self.craters == 0 {
            (self.since, self.left) = (now, 0.0);
        }
        self.craters += craters;
        self.left += craters as f32 * FILLS_IN as f32;
        let mut is_hit = |_: &usize| {
            let away = STAND_WITHIN * random.unit().sqrt();
            let (sin, cos) = random.between(0.0, 2.0 * std::f32::consts::PI).sin_cos();
            let stands = Point {
                east: at.east + away * sin,
                north: at.north + away * cos,
            };
            let mut close = bombs.iter();
            close.any(|it| it.is_within(crate::air::raids::DESTROYS_WITHIN, stands))
        };
        let aircraft = (0..self.parked).filter(&mut is_hit).count();
        self.parked -= aircraft;
        self.destroyed += aircraft;
        let burnt = (0..self.stores).filter(&mut is_hit).count();
        let loads = self.loads * burnt / self.stores.max(1);
        self.stores -= burnt;
        self.loads -= loads;
        Raid {
            craters,
            aircraft,
            loads,
        }
    }

    /// Guns leave for somewhere else, if they are there.
    pub(crate) fn gives_guns(&mut self, number: usize, now: u64) -> Option<Flak> {
        let is_there = self.flak.get(number)?.is_there(now);
        is_there.then(|| self.flak.remove(number))
    }

    /// Guns set out for this airfield from there.
    pub(crate) fn gets_guns(&mut self, flak: Flak, from: Point, now: u64) {
        let at = Emplacement::Airfield(self.side());
        self.flak
            .push(flak.on_the_way(at, from.distance(self.at()), now));
    }
}

impl Flak {
    /// The same guns, which are at a new place once they have gone so many metres and dug in.
    pub(crate) fn on_the_way(self, at: Emplacement, metres: f32, now: u64) -> Self {
        let way = steps_in((metres / GUNS_MOVE) as u64);
        Self {
            at,
            from: now.max(self.from) + way + DIG_IN,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::AirMission;

    /// Every gun is there by then.
    const LATE: u64 = 30 * DAY;
    /// Nobody needs longer than this for a few craters.
    const LONG_ENOUGH: u64 = 90 * DAY / MEETS_EVERY;

    fn an_airfield() -> impl Strategy<Value = Airfield> {
        (0..Airfield::all().len()).prop_map(|number| Airfield::all().swap_remove(number))
    }

    fn a_flight(side: Side, mission: AirMission, to: Point) -> Flight {
        let flight = Flight::on_its_way(side, mission, to.into());
        Flight {
            leaves_at: LATE,
            ..flight
        }
    }

    fn off(at: Point, (east, north): (f32, f32)) -> Point {
        Point {
            east: at.east + east,
            north: at.north + north,
        }
    }

    fn shells(airfield: &Airfield) -> usize {
        airfield.flak.iter().map(|it| it.shells).sum()
    }

    /// How many minutes go by until the strip has no craters, if nothing else happens.
    fn minutes_closed(mut airfield: Airfield, land: Land, from: u64) -> u64 {
        let mut minutes = 0;
        while airfield.craters > 0 {
            let before = airfield.craters;
            airfield.goes_on(from + minutes * MEETS_EVERY, land, &[], false);
            assert!(airfield.craters <= before, "no crater comes back");
            minutes += 1;
            assert!(minutes < LONG_ENOUGH, "it is never repaired");
        }
        minutes
    }

    proptest! {
        /// Every airfield of both sides has guns from the first day on that reach whatever bombs it.
        #[test]
        fn no_airfield_is_ever_without_guns(now in 0..110 * DAY) {
            for airfield in Airfield::all() {
                let bombers = a_flight(airfield.side().other(), AirMission::CloseSupport, airfield.at());
                let mut guns = airfield.flak.iter().filter(|it| it.is_there(now) && it.guns > 0);
                prop_assert!(guns.any(|it| it.gun().reach > bombers.height()), "{}", airfield.name());
            }
        }

        /// Every airfield fires at every flight of the enemy that comes within reach, and at nothing else.
        #[test]
        fn guns_fire_at_enemies_within_reach(
            airfield in an_airfield(), is_enemy: bool, aside in (-8_000.0..8_000.0_f32, -8_000.0..8_000.0_f32),
            seed: u64,
        ) {
            let side = if is_enemy { airfield.side().other() } else { airfield.side() };
            let flight = a_flight(side, AirMission::CloseSupport, off(airfield.at(), aside));
            let mut airfield = airfield;
            let mut random = SeededRandom::new(seed);
            let reach = airfield.flak.iter().map(|it| it.gun().reach).fold(0.0, f32::max);
            let (from, until) = (flight.leaves_at, flight.lands_at());
            for now in (from.next_multiple_of(MEETS_EVERY)..until).step_by(MEETS_EVERY as usize) {
                airfield.flak.iter_mut().for_each(Flak::gets_shells);
                let before = shells(&airfield);
                let fallen = airfield.fires_at(&flight, now, &mut random);
                let mut then = (0..MEETS_EVERY / UnitBattle::PIECE).map(|it| now - it * UnitBattle::PIECE);
                let is_close = then.any(|then| flight.is_at(then).is_some_and(|it| {
                    it.distance(airfield.at()).hypot(flight.height()) <= reach
                }));
                prop_assert_eq!(shells(&airfield) < before, is_enemy && is_close);
                prop_assert!(fallen <= flight.aircraft && (fallen == 0 || is_enemy && is_close));
            }
        }

        /// Only bombs on the strip close it, and its crew opens it again by itself.
        #[test]
        fn a_crew_fills_the_craters_in_the_strip(
            airfield in an_airfield(), on in vec((-299.0..299.0_f32, -24.0..24.0_f32), 0..6),
            beside in vec((-900.0..900.0_f32, 26.0..900.0_f32), 0..6), war: u64, day in 1..90_u64,
        ) {
            let land = Land::on_the_first_day()[0].in_the_winter_of(war);
            let mut airfield = Airfield { has_no_ice: false, ..airfield };
            let bombs: Vec<Point> = on.iter().chain(&beside).map(|it| off(airfield.at(), *it)).collect();
            let raid = airfield.is_bombed(&bombs, day * DAY, &mut SeededRandom::new(war));
            prop_assert_eq!(raid.craters, on.len());
            prop_assert_eq!(airfield.is_open(), on.is_empty());
            prop_assert_eq!(airfield.repair(land, day * DAY).is_some(), !on.is_empty());
            let minutes = minutes_closed(airfield.clone(), land, day * DAY);
            prop_assert_eq!(minutes > 0, !on.is_empty());
            // One more crater takes longer.
            airfield.is_bombed(&[airfield.at()], day * DAY, &mut SeededRandom::new(war));
            prop_assert!(minutes_closed(airfield, land, day * DAY) > minutes);
        }

        /// Fewer men need longer, and nobody works under enemy aircraft or close to enemies.
        #[test]
        fn a_crew_works_as_fast_as_it_can(
            airfield in an_airfield(), craters in 1..5_usize, men in 5..CREW, war: u64, day in 1..90_u64,
            on_the_ground: bool,
        ) {
            let land = Land::on_the_first_day()[0].in_the_winter_of(war);
            let mut airfield = airfield;
            let bombs = vec![airfield.at(); craters];
            airfield.is_bombed(&bombs, day * DAY, &mut SeededRandom::new(war));
            let fewer = Airfield { crew: Gang::of(men, FULL_CREW), ..airfield.clone() };
            let usual = minutes_closed(airfield.clone(), land, day * DAY);
            prop_assert!(minutes_closed(fewer, land, day * DAY) > usual);
            let flight = a_flight(airfield.side().other(), AirMission::CloseSupport, airfield.at());
            let over_it = flight.arrives_at();
            let flights = if on_the_ground { vec![] } else { vec![flight] };
            let left = airfield.left;
            airfield.goes_on(over_it, land, &flights, on_the_ground);
            prop_assert_eq!(airfield.left, left);
            prop_assert_eq!(
                airfield.repair(land, over_it).unwrap().progress, Progress::Waits(WaitsFor::Enemies)
            );
            airfield.goes_on(over_it, land, &[], false);
            prop_assert!(airfield.left < left);
        }

        /// No more aircraft are destroyed than stand there, and none by bombs that are far away. More bombs never
        /// destroy fewer of the same ones.
        #[test]
        fn bombs_destroy_aircraft_that_stand_close_to_them(
            airfield in an_airfield(), parked in 0..40_usize,
            bombs in vec((-1_200.0..1_200.0_f32, -1_200.0..1_200.0_f32), 0..60), some in 0..60_usize,
            is_far: bool, seed: u64,
        ) {
            let middle = if is_far { off(airfield.at(), (5_000.0, 0.0)) } else { airfield.at() };
            let bombs: Vec<Point> = bombs.iter().map(|it| off(middle, *it)).collect();
            let lost_of = |bombs: &[Point], parked| {
                let mut airfield = Airfield { parked, ..airfield.clone() };
                airfield.is_bombed(bombs, 0, &mut SeededRandom::new(seed)).aircraft
            };
            let lost = |bombs: &[Point]| lost_of(bombs, parked);
            let all = lost(&bombs);
            prop_assert!(all <= parked && (all == 0 || !is_far));
            // The random numbers say where the aircraft stand, which is the same as long as any bomb is close.
            prop_assert!(lost(&bombs[..some.min(bombs.len())]) <= all);
            // Where bombs lie close together everywhere, nothing is left.
            let everywhere: Vec<Point> = (-50..=50).flat_map(|east| {
                (-50..=50).map(move |north| (east as f32 * 20.0, north as f32 * 20.0))
            }).map(|it| off(middle, it)).collect();
            let few = parked % 5;
            prop_assert_eq!(lost_of(&everywhere, few), if is_far { 0 } else { few });
        }

        /// Fuel and bombs that burn are gone until they are brought again. Nobody takes off without any, and more
        /// bombs never leave more.
        #[test]
        fn a_raid_destroys_fuel_and_bombs(
            airfield in an_airfield(), bombs in vec((-1_000.0..1_000.0_f32, -1_000.0..1_000.0_f32), 0..300),
            some in 0..300_usize, flown in 0..200_usize, aircraft in 1..20_usize, seed: u64,
        ) {
            let bombs: Vec<Point> = bombs.iter().map(|it| off(airfield.at(), *it)).collect();
            let mut fresh = airfield;
            fresh.sends(flown);
            let after = |bombs: &[Point]| {
                let mut airfield = fresh.clone();
                let raid = airfield.is_bombed(bombs, 0, &mut SeededRandom::new(seed));
                (airfield, raid.loads)
            };
            let (hit, burnt) = after(&bombs);
            prop_assert_eq!(hit.loads + burnt, fresh.loads);
            prop_assert_eq!(hit.stores < STORES, burnt > 0);
            let fewer = after(&bombs[..some.min(bombs.len())]).0;
            prop_assert!(fewer.stores >= hit.stores && fewer.loads >= hit.loads);
            let repaired = Airfield { craters: 0, has_no_ice: false, ..hit };
            prop_assert!(repaired.can_send(repaired.loads) && !repaired.can_send(repaired.loads + aircraft));
            // They come back day by day, and never more than there were.
            let land = Land::on_the_first_day()[0];
            let mut later = repaired;
            for day in 1..=STORES as u64 {
                let before = later.stores;
                later.goes_on(day * DAY, land, &[], false);
                prop_assert_eq!(later.stores, STORES.min(before + STORES_A_DAY));
                prop_assert_eq!(later.loads, later.stores * LOADS[later.side() as usize]);
            }
            prop_assert_eq!(later.stores, STORES);
        }

        /// An airfield on a lake is open only while the ice bears aircraft, and nobody flies from one that enemies
        /// have come close to.
        #[test]
        fn ice_and_enemies_close_an_airfield(
            airfield in an_airfield(), war: u64, day in 0..104_u64, enemies: bool,
        ) {
            let land = Land::on_the_first_day()[0].in_the_winter_of(war);
            let mut airfield = airfield;
            airfield.goes_on(day * DAY, land, &[], enemies);
            let bears = !airfield.record().is_on_ice || land.ice_on(Water::Lake, day * DAY) >= ICE;
            prop_assert_eq!(airfield.is_open(), bears && !enemies);
        }

        /// Guns that are moved are at neither place until they have gone all the way, and are the same ones then.
        #[test]
        fn moved_guns_are_missing_on_the_way(
            from in an_airfield(), to in an_airfield(), now in LATE..2 * LATE, further in 0.0..50_000.0_f32,
        ) {
            let (mut from, mut to) = (from, to);
            let had = (from.flak.len(), to.flak.len());
            prop_assert!(from.gives_guns(had.0, now).is_none());
            let moved = from.gives_guns(0, now).unwrap();
            prop_assert_eq!(from.flak.len(), had.0 - 1);
            let start = off(to.at(), (further, 0.0));
            to.gets_guns(moved, start, now);
            prop_assert!(to.gives_guns(had.1, now).is_none());
            let there = to.flak.last().unwrap();
            prop_assert_eq!((there.mm, there.guns, there.shells), (moved.mm, moved.guns, moved.shells));
            prop_assert_eq!(to.flak.len(), had.1 + 1);
            let way = steps_in((start.distance(to.at()) / GUNS_MOVE) as u64);
            prop_assert!(!there.is_there(now + way) && there.is_there(now + way + DIG_IN));
        }
    }
}
