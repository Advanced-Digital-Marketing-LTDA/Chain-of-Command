//! The air war over the Isthmus. No general of the air force is played: whoever commands a division asks for an
//! Air Mission, and the air force sends aircraft or says why not. Each side flies as often as it really did.
//! Where a flight is follows from when it left, so that every Sector knows all of them once it hears of them.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::calendar::Day;
use crate::day::DAY;
use crate::dispatches::STAFF_TAKES;
use crate::supply::A_SHELL_WEIGHS;
use crate::terrain::Point;
use crate::unit_battle::UnitBattle;
use crate::war::steps_in;
use crate::{Effort, Land, Place, Sector, SeededRandom, Side, War, Weather};

const FILE: &str = include_str!("../sectors/air.json");
/// The bombs of a flight fall for this long, and this far from the middle at most, in metres.
pub(crate) const BOMBS_FALL_FOR: u64 = steps_in(15);
pub(crate) const BOMBS_REACH: f32 = 300.0;
/// In metres a second, each second.
const GRAVITY: f32 = 9.81;
/// Flights of both sides find each other this far apart, in metres.
const MEET_WITHIN: f32 = 5_000.0;
/// Standing with those above from which on nobody comes before this general.
const COMES_FIRST: i32 = 50;
/// How often the Soviets go for Finns in the line, and not for what is behind it.
const GO_FOR_THE_LINE: f32 = 0.4;
/// Nobody flies under more clouds than this part of the sky, where one sees less far than this, in metres, or
/// where it is colder than this, in °C.
const CLOUDS: f32 = 0.5;
const SEES_AHEAD: f32 = 3_000.0;
const COLDEST: f32 = -40.0;
/// The War that these numbers are about had this many days.
const DAYS: u64 = 105;

/// What a general can ask the air force for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AirMission {
    /// Bombs on a place.
    Strike,
    /// Fighters who wait over a place for enemy aircraft.
    Fighters,
    /// Someone who looks at the ground around a place.
    Reconnaissance,
}

/// Why no aircraft come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// It would be dark by the time they were there.
    Dark,
    /// Nobody flies in the weather that they would meet there.
    Weather,
    /// All of this kind have flown as often as they can today.
    NoneLeft,
    /// The last ones are kept for generals of whom those above think more.
    OthersFirst,
}

/// What the air force has answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirAnswer {
    pub mission: AirMission,
    pub at: Place,
    pub answered_at: u64,
    /// When they are there, or why nobody comes.
    pub answer: Result<u64, Refusal>,
}

/// A request that nobody has answered yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Asked {
    pub mission: AirMission,
    pub at: Place,
    /// Of whoever asks.
    pub standing: i32,
}

#[derive(Clone, Debug, Deserialize)]
struct Kind {
    aircraft: usize,
    /// For each of them.
    bombs: usize,
    bomb_kg: f32,
    /// In metres a second.
    speed: f32,
    height: f32,
    /// How often they circle over the place, and how far from its middle.
    turns: u32,
    radius: f32,
}

#[derive(Debug, Deserialize)]
struct FinnishDays {
    from: Day,
    aircraft: usize,
    strike: f64,
    reconnaissance: f64,
    fighters: f64,
}

#[derive(Debug, Deserialize)]
struct SovietDays {
    from: Day,
    aircraft: usize,
    bombers: f64,
}

#[derive(Debug, Deserialize)]
struct Lost {
    finns: usize,
    soviets: usize,
}

/// What one anti-aircraft gun of a kind can do.
#[derive(Debug, Deserialize)]
pub(crate) struct Gun {
    pub shots_for_each_kill: f32,
    pub shots_a_minute: usize,
    pub shells_a_day: usize,
    pub reach: f32,
}

#[derive(Debug, Deserialize)]
struct FinnishGuns {
    with: String,
    at: String,
    mm: u32,
    guns: usize,
    from: Day,
}

#[derive(Debug, Deserialize)]
struct GunsOfADivision {
    mm: u32,
    guns: usize,
    from: Day,
}

#[derive(Debug, Deserialize)]
struct SovietBatteries {
    mm: u32,
    guns: usize,
    /// Against each division.
    batteries: usize,
}

#[derive(Debug, Deserialize)]
struct Kinds {
    strike: Kind,
    fighters: Kind,
    reconnaissance: Kind,
    bombers: Kind,
}

#[derive(Debug, Deserialize)]
struct Records {
    kinds: Kinds,
    finnish_airfields: Vec<Place>,
    soviet_airfields: Vec<Place>,
    finnish_days: Vec<FinnishDays>,
    soviet_days: Vec<SovietDays>,
    lost_in_the_war: Lost,
    fighters_for_each_kill: f32,
    finns_for_each_loss: f32,
    guns: BTreeMap<String, Gun>,
    finnish_guns: Vec<FinnishGuns>,
    guns_of_every_division: GunsOfADivision,
    soviet_batteries: SovietBatteries,
}

fn records() -> &'static Records {
    static ALL: LazyLock<Records> = LazyLock::new(|| {
        serde_json::from_str(FILE).expect("the records of the air war are complete")
    });
    &ALL
}

/// Where anti-aircraft guns stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Emplacement {
    /// At a Strategic Point, for as long as the Finns hold it.
    Point(Place),
    Headquarters,
    /// At the Strategic Point of the Soviets that is so many places behind the one closest to the Finns.
    BehindTheSoviets(usize),
}

/// Anti-aircraft guns that stand together. Nobody moves them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Flak {
    pub at: Emplacement,
    pub mm: u32,
    pub guns: usize,
    /// The first day on which they are there.
    from: u64,
    /// What is left for today.
    pub shells: usize,
}

impl Flak {
    fn new(at: Emplacement, mm: u32, guns: usize, from: Day) -> Self {
        let mut new = Self {
            at,
            mm,
            guns,
            from: from.0,
            shells: 0,
        };
        new.gets_shells();
        new
    }

    /// Everything that protects this division, and the Soviets against it.
    pub fn of(land: Land) -> Vec<Self> {
        let records = records();
        let own = records.finnish_guns.iter();
        let own = own.filter(|it| it.with == land.division()).map(|it| {
            let mut points = land.setting().points.iter();
            let point = points.find(|point| point.name == it.at);
            let place = point.expect("the guns are at a Strategic Point").place;
            Self::new(Emplacement::Point(place), it.mm, it.guns, it.from)
        });
        let every = &records.guns_of_every_division;
        let every = Self::new(Emplacement::Headquarters, every.mm, every.guns, every.from);
        let theirs = &records.soviet_batteries;
        let soviets = (0..theirs.batteries).map(|number| {
            let at = Emplacement::BehindTheSoviets(number);
            Self::new(at, theirs.mm, theirs.guns, Day(0))
        });
        own.chain([every]).chain(soviets).collect()
    }

    pub fn gun(&self) -> &'static Gun {
        &records().guns[&self.mm.to_string()]
    }

    pub fn side(&self) -> Side {
        match self.at {
            Emplacement::BehindTheSoviets(_) => Side::Soviets,
            Emplacement::Point(_) | Emplacement::Headquarters => Side::Finns,
        }
    }

    pub fn is_there(&self, now: u64) -> bool {
        Day::at(now) >= Day(self.from)
    }

    /// The shells of a new day.
    pub fn gets_shells(&mut self) {
        self.shells = self.guns * self.gun().shells_a_day;
    }

    /// How many shots it fires at aircraft this far away on the ground and this high in one piece of time.
    pub fn fires(&mut self, away: f32, height: f32) -> usize {
        let gun = self.gun();
        if away.hypot(height) > gun.reach {
            return 0;
        }
        let shots = self.guns * gun.shots_a_minute * UnitBattle::SECONDS as usize / 60;
        let shots = shots.min(self.shells);
        self.shells -= shots;
        shots
    }

    /// The chance that so many shots bring an aircraft down.
    pub fn hits(&self, shots: usize) -> f32 {
        1.0 - (1.0 - 1.0 / self.gun().shots_for_each_kill).powi(shots as i32)
    }
}

/// Aircraft that fly together from their airfield to a place and back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flight {
    pub(crate) id: u32,
    pub side: Side,
    pub mission: AirMission,
    /// How many are left.
    pub aircraft: usize,
    pub target: Place,
    pub(crate) leaves_at: u64,
    /// Whether it has met enemy aircraft.
    pub(crate) has_fought: bool,
}

impl Flight {
    /// One that has just left, for tests of what it does.
    #[cfg(test)]
    pub(crate) fn on_its_way(side: Side, mission: AirMission, target: Place) -> Self {
        AirForce::new(0).has_left(side, mission, target, 0)
    }

    fn kind(&self) -> &'static Kind {
        kind(self.side, self.mission)
    }

    fn airfield(&self) -> Point {
        airfield(self.side, self.target.into())
    }

    /// In metres.
    pub fn height(&self) -> f32 {
        self.kind().height
    }

    /// How many metres it flies in one step.
    fn step(&self) -> f32 {
        self.kind().speed / War::STEPS_PER_SECOND as f32
    }

    pub(crate) fn arrives_at(&self) -> u64 {
        let away = self.airfield().distance(self.target.into());
        self.leaves_at + (away / self.step()) as u64
    }

    /// How far it flies in circles over the place, and all in all.
    fn ways(&self) -> (f32, f32) {
        let kind = self.kind();
        let away = self.airfield().distance(self.target.into());
        let around = std::f32::consts::PI * kind.radius * (2 * kind.turns + 1) as f32;
        (around, 2.0 * away + around)
    }

    fn is_over(&self, now: u64) -> bool {
        self.aircraft == 0 || now >= self.leaves_at + (self.ways().1 / self.step()) as u64
    }

    /// Where it is above the ground after so many steps, and which way it flies, as a part of the way to the
    /// east and to the north. Nobody sees it before it leaves or after it has landed.
    pub fn at(&self, now: u64, part_of_step: f32) -> Option<(Point, Point)> {
        if now < self.leaves_at || self.is_over(now) {
            return None;
        }
        let flown = ((now - self.leaves_at) as f32 + part_of_step) * self.step();
        let (from, to) = (self.airfield(), Point::from(self.target));
        let away = from.distance(to);
        let ahead = Point {
            east: (to.east - from.east) / away,
            north: (to.north - from.north) / away,
        };
        let right = Point {
            east: ahead.north,
            north: -ahead.east,
        };
        let there = |forward: f32, aside: f32| Point {
            east: to.east + ahead.east * forward + right.east * aside,
            north: to.north + ahead.north * forward + right.north * aside,
        };
        let radius = self.kind().radius;
        let (around, _) = self.ways();
        let beyond = flown - away;
        Some(if beyond < 0.0 {
            (there(beyond, 0.0), ahead)
        } else if beyond < around {
            let (sin, cos) = (beyond / radius).sin_cos();
            let heading = Point {
                east: ahead.east * cos + right.east * sin,
                north: ahead.north * cos + right.north * sin,
            };
            (there(radius * sin, radius * (1.0 - cos)), heading)
        } else {
            let back = Point {
                east: -ahead.east,
                north: -ahead.north,
            };
            (there(around - beyond, 2.0 * radius), back)
        })
    }

    pub(crate) fn is_at(&self, now: u64) -> Option<Point> {
        self.at(now, 0.0).map(|(at, _)| at)
    }

    /// Whether its bombs are falling.
    pub(crate) fn is_bombing(&self, now: u64) -> bool {
        let begins_at = self.arrives_at();
        self.bombs() > 0.0 && (begins_at..begins_at + BOMBS_FALL_FOR).contains(&now)
    }

    /// As many shells of the usual weight kill on as much ground as its bombs do.
    pub(crate) fn bombs(&self) -> f32 {
        let kind = self.kind();
        let each = (kind.bomb_kg / A_SHELL_WEIGHS).powf(2.0 / 3.0);
        (self.aircraft * kind.bombs) as f32 * each
    }

    /// Where something as deadly as a shell lands on this step, if anything does.
    pub(crate) fn lands_a_bomb(&self, now: u64) -> Option<Point> {
        if !self.is_bombing(now) {
            return None;
        }
        let fallen = now - self.arrives_at();
        let by = |steps: u64| (self.bombs() * steps as f32 / BOMBS_FALL_FOR as f32) as usize;
        (by(fallen + 1) > by(fallen)).then(|| {
            // Whoever watches a bomb fall sees it land where it does.
            let mut random = SeededRandom::new(u64::from(self.id) << 32 | fallen);
            let away = BOMBS_REACH * random.unit().sqrt();
            let (sin, cos) = random.between(0.0, 2.0 * std::f32::consts::PI).sin_cos();
            let middle = Point::from(self.target);
            Point {
                east: middle.east + away * sin,
                north: middle.north + away * cos,
            }
        })
    }

    /// The bombs that are in the air: where each will land, and how high above the ground it is, in metres.
    pub fn falling_bombs(&self, now: u64, part_of_step: f32) -> impl Iterator<Item = (Point, f32)> {
        let takes = (2.0 * self.height() / GRAVITY).sqrt();
        let latest = now + (takes * War::STEPS_PER_SECOND as f32) as u64;
        let landing = (now + 1..=latest).filter(|at| self.is_hit_by_a_whole_bomb(*at));
        let landing = landing.filter_map(|at| Some((at, self.lands_a_bomb(at)?)));
        landing.map(move |(lands_at, place)| {
            let left = (lands_at - now) as f32 - part_of_step;
            let fallen = takes - left / War::STEPS_PER_SECOND as f32;
            (place, self.height() - GRAVITY / 2.0 * fallen * fallen)
        })
    }

    /// Each bomb counts as several shells. Only one of them is seen to fall.
    fn is_hit_by_a_whole_bomb(&self, at: u64) -> bool {
        if !self.is_bombing(at) {
            return false;
        }
        let bombs = (self.aircraft * self.kind().bombs) as f32;
        let each = self.bombs() / bombs;
        let landed = |steps: u64| (self.bombs() * steps as f32 / BOMBS_FALL_FOR as f32) as usize;
        let fallen = at - self.arrives_at();
        let whole = |shells: usize| ((shells as f32 / each).ceil()).min(bombs) as usize;
        whole(landed(fallen + 1)) > whole(landed(fallen))
    }
}

fn kind(side: Side, mission: AirMission) -> &'static Kind {
    let kinds = &records().kinds;
    match (side, mission) {
        (Side::Soviets, AirMission::Strike) => &kinds.bombers,
        (Side::Finns, AirMission::Strike) => &kinds.strike,
        (_, AirMission::Fighters) => &kinds.fighters,
        (_, AirMission::Reconnaissance) => &kinds.reconnaissance,
    }
}

/// The airfield of this side that is closest to there.
fn airfield(side: Side, target: Point) -> Point {
    let records = records();
    let all = match side {
        Side::Finns => &records.finnish_airfields,
        Side::Soviets => &records.soviet_airfields,
    };
    let away = |at: &Point| at.distance(target);
    let all = all.iter().map(|at| Point::from(*at));
    let nearest = all.min_by(|a, b| away(a).total_cmp(&away(b)));
    nearest.expect("both sides have airfields")
}

/// Why nobody of either side flies to this place to be there then, if anything keeps them on the ground.
pub(crate) fn grounds(land: Land, at: Place, then: u64) -> Option<Refusal> {
    if land.is_dark(then) {
        return Some(Refusal::Dark);
    }
    (!can_fly_in(land.weather(at.into(), then))).then_some(Refusal::Weather)
}

fn can_fly_in(weather: Weather) -> bool {
    weather.clouds <= CLOUDS
        && weather.visibility >= SEES_AHEAD
        && weather.temperature >= COLDEST
        && !weather.is_a_storm()
}

/// Which part of the light of this day is over, from 0 to 1.
fn daylight_gone(land: Land, now: u64) -> f32 {
    let [dawn, _, _, dusk] = land.daylight(now);
    let now = (now % DAY).clamp(dawn, dusk);
    (now - dawn) as f32 / (dusk - dawn) as f32
}

/// So many aircraft can fly on this day if so many fly on an average one. Parts of one add up over the days.
fn on_day(day: Day, a_day: f64) -> usize {
    let by = |days: u64| (days as f64 * a_day) as usize;
    by(day.0 + 1) - by(day.0)
}

/// Which part of its aircraft a side still has, if it has lost so many over the front. As many as were really
/// lost by then are missing in the numbers already.
fn still_there(aircraft: usize, lost: usize, lost_in_the_war: usize, day: Day) -> f64 {
    let expected = lost_in_the_war as f64 * day.0 as f64 / DAYS as f64;
    let more = lost as f64 - expected;
    (1.0 - more / aircraft as f64).clamp(0.0, 1.0)
}

/// Whether a general with this Standing gets aircraft if so many of the day's are left. Below the middle, the
/// last ones are kept for others.
fn is_served(standing: i32, left: usize, today: usize) -> bool {
    let kept = 1.0 - standing as f32 / COMES_FIRST as f32;
    left as f32 >= kept * today as f32
}

/// Everything that flies over the front, for both sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct AirForce {
    random: SeededRandom,
    flights: Vec<Flight>,
    next_id: u32,
    /// How many Finnish aircraft of each kind have flown today, and how many Soviet bombers.
    flown: BTreeMap<AirMission, usize>,
    bombers_flown: usize,
    /// Shot down since the War began.
    finns_lost: usize,
    soviets_lost: usize,
}

impl AirForce {
    pub fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            flights: Vec::new(),
            next_id: 0,
            flown: BTreeMap::new(),
            bombers_flown: 0,
            finns_lost: 0,
            soviets_lost: 0,
        }
    }

    /// The Sectors meet: the air force hears who was shot down, answers whoever has asked, and tells everyone
    /// what flies now.
    pub fn goes_on(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        for sector in sectors.iter_mut() {
            for (flight, aircraft) in std::mem::take(&mut sector.sky.shot_down) {
                self.loses(flight, aircraft);
            }
        }
        if now.is_multiple_of(DAY) {
            self.flown.clear();
            self.bombers_flown = 0;
        }
        self.flights_meet(now);
        self.flights.retain(|flight| !flight.is_over(now));
        for sector in sectors.iter_mut() {
            for asked in std::mem::take(&mut sector.sky.asked) {
                let answer = self.answers(asked, sector.land, now);
                sector.hears_from_the_air_force(AirAnswer {
                    mission: asked.mission,
                    at: asked.at,
                    answered_at: now,
                    answer,
                });
            }
        }
        self.soviets_set_out(now, sectors);
        for sector in sectors.iter_mut() {
            sector.sky.flights.clone_from(&self.flights);
        }
    }

    /// How many Finnish and how many Soviet aircraft have been shot down.
    pub fn lost(&self) -> (usize, usize) {
        (self.finns_lost, self.soviets_lost)
    }

    fn loses(&mut self, flight: u32, aircraft: usize) {
        let Some(flight) = self.flights.iter_mut().find(|it| it.id == flight) else {
            return;
        };
        let lost = aircraft.min(flight.aircraft);
        flight.aircraft -= lost;
        match flight.side {
            Side::Finns => self.finns_lost += lost,
            Side::Soviets => self.soviets_lost += lost,
        }
    }

    fn has_left(
        &mut self,
        side: Side,
        mission: AirMission,
        target: Place,
        leaves_at: u64,
    ) -> Flight {
        let flight = Flight {
            id: self.next_id,
            side,
            mission,
            aircraft: kind(side, mission).aircraft,
            target,
            leaves_at,
            has_fought: false,
        };
        self.next_id += 1;
        flight
    }

    /// How many aircraft of this kind the Finns can send on this day.
    fn today(&self, mission: AirMission, day: Day) -> usize {
        let days = &records().finnish_days;
        let now = days.iter().rev().find(|it| it.from <= day);
        let now = now.expect("they fly from the first day");
        let a_day = match mission {
            AirMission::Strike => now.strike,
            AirMission::Fighters => now.fighters,
            AirMission::Reconnaissance => now.reconnaissance,
        };
        let lost = records().lost_in_the_war.finns;
        on_day(
            day,
            a_day * still_there(now.aircraft, self.finns_lost, lost, day),
        )
    }

    fn bombers_today(&self, day: Day) -> usize {
        let days = &records().soviet_days;
        let now = days.iter().rev().find(|it| it.from <= day);
        let now = now.expect("they fly from the first day");
        let lost = records().lost_in_the_war.soviets;
        on_day(
            day,
            now.bombers * still_there(now.aircraft, self.soviets_lost, lost, day),
        )
    }

    /// Sends aircraft and says when they are there, or why nobody comes.
    fn answers(&mut self, asked: Asked, land: Land, now: u64) -> Result<u64, Refusal> {
        let Asked {
            mission,
            at,
            standing,
        } = asked;
        let leaves_at = now + self.random.pick(STAFF_TAKES);
        let mut flight = self.has_left(Side::Finns, mission, at, leaves_at);
        let arrives_at = flight.arrives_at();
        if let Some(grounded) = grounds(land, at, arrives_at) {
            return Err(grounded);
        }
        let today = self.today(mission, Day::at(now));
        let flown = self.flown.entry(mission).or_default();
        let left = today.saturating_sub(*flown);
        if left == 0 {
            return Err(Refusal::NoneLeft);
        }
        if !is_served(standing, left, today) {
            return Err(Refusal::OthersFirst);
        }
        flight.aircraft = flight.aircraft.min(left);
        *flown += flight.aircraft;
        self.flights.push(flight);
        Ok(arrives_at)
    }

    /// Finns who meet Soviet aircraft for the first time fight them.
    fn flights_meet(&mut self, now: u64) {
        for finns in 0..self.flights.len() {
            let ours = self.flights[finns];
            let Some(at) = ours
                .is_at(now)
                .filter(|_| ours.side == Side::Finns && !ours.has_fought)
            else {
                continue;
            };
            let is_met = |it: &Flight| {
                it.side == Side::Soviets
                    && it.aircraft > 0
                    && it
                        .is_at(now)
                        .is_some_and(|there| there.distance(at) <= MEET_WITHIN)
            };
            let Some(met) = self.flights.iter().position(is_met) else {
                continue;
            };
            self.flights[finns].has_fought = true;
            let of_them = |random: &mut SeededRandom, each: f32| {
                (0..ours.aircraft)
                    .filter(|_| random.chance(1.0 / each))
                    .count()
            };
            let records = records();
            if ours.mission == AirMission::Fighters {
                let shot_down = of_them(&mut self.random, records.fighters_for_each_kill);
                self.loses(self.flights[met].id, shot_down);
            }
            let lost = of_them(&mut self.random, records.finns_for_each_loss);
            self.loses(ours.id, lost);
        }
    }

    /// The Soviets spread the flights of a day over its light, and fly most where they attack.
    fn soviets_set_out(&mut self, now: u64, sectors: &[&mut Sector]) {
        let today = self.bombers_today(Day::at(now));
        let size = records().kinds.bombers.aircraft;
        let Some(land) = sectors.first().map(|it| it.land) else {
            return;
        };
        while self.bombers_flown + size <= (today as f32 * daylight_gone(land, now)) as usize {
            self.bombers_flown += size;
            let weights: Vec<u64> = sectors.iter().map(|sector| wanted(sector)).collect();
            let all: u64 = weights.iter().sum();
            if all == 0 {
                return;
            }
            let mut picked = self.random.whole_between(1, all);
            let to = weights.iter().position(|weight| {
                let is_it = picked <= *weight;
                picked = picked.saturating_sub(*weight);
                is_it
            });
            let sector = &sectors[to.expect("one of them is picked")];
            let Some(target) = self.soviets_pick(sector, now) else {
                continue;
            };
            let flight = self.has_left(Side::Soviets, AirMission::Strike, target, now);
            if grounds(sector.land, target, flight.arrives_at()).is_none() {
                self.flights.push(flight);
            }
        }
    }

    /// Finns whom the Soviet commander knows of, or a place that Finnish supplies come through.
    fn soviets_pick(&mut self, sector: &Sector, now: u64) -> Option<Place> {
        let line: Vec<Place> = sector.army.knows_of_finns_at(now).collect();
        let held = sector.holders.each();
        let held = held.filter(|(point, side)| *side == Side::Finns && point.brings_supplies());
        let rear: Vec<Place> = held.map(|(point, _)| point.place).collect();
        let goes_for_the_line = self.random.chance(GO_FOR_THE_LINE);
        let all = if rear.is_empty() || goes_for_the_line && !line.is_empty() {
            line
        } else {
            rear
        };
        let last = all.len().checked_sub(1)?;
        Some(all[self.random.whole_between(0, last as u64) as usize])
    }
}

/// How much the Soviets want to fly here, compared with elsewhere.
fn wanted(sector: &Sector) -> u64 {
    if sector.winner().is_some() || sector.army.standing() == 0 {
        return 0;
    }
    match sector.soviet_effort() {
        Effort::Main => 4,
        Effort::Attack => 2,
        Effort::Hold | Effort::GoBack => 1,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::HOUR;

    fn a_mission() -> impl Strategy<Value = AirMission> {
        prop_oneof![
            Just(AirMission::Strike),
            Just(AirMission::Fighters),
            Just(AirMission::Reconnaissance),
        ]
    }

    fn a_side() -> impl Strategy<Value = Side> {
        prop_oneof![Just(Side::Finns), Just(Side::Soviets)]
    }

    fn a_place() -> impl Strategy<Value = Place> {
        let all = (15_000..250_000_i32, 10_000..1_080_000_i32);
        all.prop_map(|(east, north)| Place { east, north })
    }

    fn a_flight() -> impl Strategy<Value = Flight> {
        (a_side(), a_mission(), a_place(), 0..DAY).prop_map(|(side, mission, target, leaves_at)| {
            AirForce::new(0).has_left(side, mission, target, leaves_at)
        })
    }

    /// In the winter of a war, or in calm and clear weather.
    fn front(seed: u64, in_a_war: bool) -> Vec<Sector> {
        let lands = Land::on_the_first_day().iter();
        let lands = lands.map(|land| {
            if in_a_war {
                land.in_the_winter_of(seed)
            } else {
                *land
            }
        });
        lands.map(|land| Sector::at(land, seed)).collect()
    }

    fn meets(force: &mut AirForce, now: u64, sectors: &mut [Sector]) {
        let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
        force.goes_on(now, &mut all);
    }

    proptest! {
        /// A flight never jumps, points where it flies, is over its target when it says so, and lands where it
        /// began.
        #[test]
        fn a_flight_goes_to_its_target_and_back(flight in a_flight(), part in 0.0..1.0_f32) {
            prop_assert!(flight.leaves_at == 0 || flight.is_at(flight.leaves_at - 1).is_none());
            let home = flight.airfield();
            let all = [&records().finnish_airfields, &records().soviet_airfields];
            let own = all[usize::from(flight.side == Side::Soviets)];
            let target = Point::from(flight.target);
            let is_closer = |it: &Place| target.distance((*it).into()) < target.distance(home);
            prop_assert!(own.contains(&home.into()) && !own.iter().any(is_closer));
            prop_assert!(flight.is_at(flight.leaves_at).unwrap().distance(home) <= 1.0);
            let over_it = flight.is_at(flight.arrives_at()).unwrap();
            prop_assert!(over_it.distance(flight.target.into()) <= 2.0 * flight.step());
            let second = steps_in(1);
            let mut now = flight.leaves_at;
            while let (Some((here, heading)), Some((there, _))) =
                (flight.at(now, part), flight.at(now + second, part))
            {
                let flown = flight.step() * second as f32;
                let away = here.distance(there);
                prop_assert!((away - flown).abs() <= 0.02 * flown + 0.5, "{away} of {flown}");
                let ahead = (there.east - here.east) * heading.east
                    + (there.north - here.north) * heading.north;
                prop_assert!(ahead > 0.9 * flown, "it flies where it points");
                now += second;
            }
            let last = flight.at(now, part).or_else(|| flight.at(now - second, part)).unwrap().0;
            let apart = 2.0 * flight.kind().radius;
            prop_assert!(last.distance(home) <= apart + 2.0 * flight.step() * second as f32);
        }

        /// All of its bombs land, while it says so and nowhere else. Fewer aircraft drop fewer.
        #[test]
        fn a_flight_drops_all_of_its_bombs_around_its_target(
            flight in a_flight(), lost in 0..9_usize,
        ) {
            let mut flight = flight;
            let all = flight.bombs();
            flight.aircraft = flight.aircraft.saturating_sub(lost);
            prop_assert!(flight.bombs() <= all);
            prop_assert!(lost == 0 || all == 0.0 || flight.bombs() < all);
            let mut landed = 0;
            for now in flight.arrives_at() - 50..flight.arrives_at() + BOMBS_FALL_FOR + 50 {
                if let Some(at) = flight.lands_a_bomb(now) {
                    prop_assert!(flight.is_bombing(now));
                    prop_assert!(at.distance(flight.target.into()) <= BOMBS_REACH + 0.1);
                    landed += 1;
                }
            }
            prop_assert!((landed as f32 - flight.bombs()).abs() <= 1.0);
        }

        /// A bomb that is seen in the air only falls, faster and faster, and is at the ground where and when it
        /// lands.
        #[test]
        fn a_bomb_is_seen_to_fall_to_where_it_lands(flight in a_flight(), part in 0.0..1.0_f32) {
            let mut lands = BTreeMap::new();
            for now in flight.arrives_at()..flight.arrives_at() + BOMBS_FALL_FOR {
                if let Some(at) = flight.lands_a_bomb(now) {
                    lands.insert(now, at);
                }
            }
            let mut whole = 0;
            for (now, at) in &lands {
                let height = |before: u64| {
                    let mut falling = flight.falling_bombs(now - before, 0.0);
                    falling.find(|(place, _)| place == at).map(|(_, height)| height)
                };
                let Some(now_is) = height(1) else { continue };
                whole += 1;
                let heights = [height(41).unwrap(), height(21).unwrap(), now_is];
                prop_assert!(heights[2] >= 0.0 && heights[2] < 0.1 * heights[0], "{heights:?}");
                prop_assert!(heights[0] - heights[1] < heights[1] - heights[2], "{heights:?}");
                prop_assert!(flight.falling_bombs(*now, part).all(|(place, _)| place != *at));
                for (place, height) in flight.falling_bombs(now - 60, part) {
                    prop_assert!((0.0..=flight.height()).contains(&height));
                    prop_assert!(lands.values().any(|landed| *landed == place));
                }
            }
            prop_assert_eq!(whole, flight.aircraft * flight.kind().bombs);
        }

        /// Any weather that is worse in one way grounds everyone whom the better one does, and the worst of each
        /// kind grounds them alone.
        #[test]
        fn bad_weather_grounds_everyone(
            temperature in -45.0..5.0_f32, clouds in 0.0..1.0_f32, visibility in 0.0..20_000.0_f32,
            colder in 0.0..20.0_f32, more in 0.0..1.0_f32, less in 0.0..1.0_f32,
        ) {
            let weather = Weather {
                temperature, wind: 0.0, clouds, snowfall: 0.0, rain: 0.0, snow: 30.0, visibility,
            };
            let worse = [
                Weather { temperature: temperature - colder, ..weather },
                Weather { clouds: clouds + more * (1.0 - clouds), ..weather },
                Weather { visibility: visibility * less, ..weather },
            ];
            prop_assert!(worse.iter().all(|it| !can_fly_in(*it) || can_fly_in(weather)));
            let clear = Weather { temperature: -10.0, clouds: 0.0, visibility: 20_000.0, ..weather };
            prop_assert!(can_fly_in(clear));
            for bad in [
                Weather { temperature: COLDEST - 0.1 - colder, ..clear },
                Weather { clouds: 1.0, ..clear },
                Weather { visibility: 500.0 * less, ..clear },
            ] {
                prop_assert!(!can_fly_in(bad));
            }
        }

        /// Over many days as many fly as the average says, however small it is.
        #[test]
        fn parts_of_a_flight_add_up(a_day in 0.0..50.0_f64, days in 1..120_u64) {
            let flown: usize = (0..days).map(|day| on_day(Day(day), a_day)).sum();
            prop_assert!((flown as f64 - a_day * days as f64).abs() <= 1.0);
            for day in 0..days {
                prop_assert!((on_day(Day(day), a_day) as f64 - a_day).abs() <= 1.0);
            }
        }

        /// Only who loses more than in the real war flies less, and nobody flies more.
        #[test]
        fn losses_ground_a_side(
            aircraft in 1..3_000_usize, lost in 0..3_000_usize, more in 1..500_usize,
            real in 0..500_usize, day in 0..105_u64,
        ) {
            let left = |lost| still_there(aircraft, lost, real, Day(day));
            prop_assert!((0.0..=1.0).contains(&left(lost)));
            prop_assert!(left(lost + more) <= left(lost));
            prop_assert!(left(lost + more + aircraft + real) == 0.0);
            let as_many_as_really = (real as u64 * day / DAYS) as usize;
            prop_assert_eq!(left(as_many_as_really.min(lost)), 1.0);
        }

        /// A better Standing never loses a general any aircraft. From the middle on, they get the last ones,
        /// and nobody is refused the first of the day.
        #[test]
        fn standing_decides_who_gets_the_last_ones(
            standing in 0..100_i32, more in 0..50_i32, today in 1..60_usize, flown in 0..60_usize,
        ) {
            let left = today.saturating_sub(flown);
            prop_assert!(!is_served(standing, left, today) || is_served(standing + more, left, today));
            prop_assert!(is_served(standing, today, today));
            prop_assert!(standing < COMES_FIRST || is_served(standing, left, today));
            prop_assert!(is_served(0, left, today) == (left == today));
        }

        /// Guns never fire more than they have or farther than they reach, and bring down one aircraft for as
        /// many shots as the real ones needed.
        #[test]
        fn guns_hit_as_often_as_the_real_ones(
            sector in any::<prop::sample::Index>(), number in any::<prop::sample::Index>(),
            passes in prop::collection::vec((0.0..8_000.0_f32, 500.0..4_000.0_f32), 1..80),
        ) {
            let mut all = Flak::of(*sector.get(Land::on_the_first_day()));
            let flak = number.get_mut(&mut all);
            let had = flak.shells;
            prop_assert_eq!(had, flak.guns * flak.gun().shells_a_day);
            let mut fired = 0;
            for (away, height) in passes {
                let left = flak.shells;
                let shots = flak.fires(away, height);
                prop_assert_eq!(flak.shells + shots, left);
                let reaches = away.hypot(height) <= flak.gun().reach;
                prop_assert_eq!(shots > 0, reaches && left > 0);
                let (chance, each) = (flak.hits(shots), 1.0 / flak.gun().shots_for_each_kill);
                let expected = shots as f32 * each;
                prop_assert!(chance <= expected * 1.001 && chance >= expected * (1.0 - expected));
                fired += shots;
            }
            prop_assert!(fired <= had);
            flak.gets_shells();
            prop_assert_eq!(flak.shells, had);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Everyone who asks is answered. Nobody is sent into the dark, or after the day's aircraft have all
        /// flown, and whoever is refused is told the real reason.
        #[test]
        fn every_request_is_granted_or_refused_for_a_reason(
            seed: u64, in_a_war: bool, day in 0..104_u64,
            asks in prop::collection::vec((0..Land::on_the_first_day().len(), a_mission(), a_place(), 0..100_i32, 1..180_u64), 1..30),
        ) {
            let (mut sectors, mut force) = (front(seed, in_a_war), AirForce::new(seed));
            let mut now = day * DAY + 6 * HOUR;
            let mut granted = BTreeMap::new();
            for (number, mission, at, standing, minutes) in asks {
                now += steps_in(60 * minutes);
                if now >= (day + 1) * DAY {
                    break;
                }
                let today = force.today(mission, Day::at(now));
                let flown = force.flown.get(&mission).copied().unwrap_or(0);
                let (flights, sent) = (force.flights.len(), force.next_id);
                sectors[number].is_asked_for_aircraft(mission, at, standing);
                meets(&mut force, now, &mut sectors);
                prop_assert!(sectors[number].sky.asked.is_empty());
                let answer = *sectors[number].air_answers().last().unwrap();
                prop_assert_eq!((answer.mission, answer.at, answer.answered_at), (mission, at, now));
                let left = today.saturating_sub(flown);
                match answer.answer {
                    Ok(arrives_at) => {
                        prop_assert!(grounds(sectors[number].land, at, arrives_at).is_none() && arrives_at > now);
                        prop_assert!(left > 0 && is_served(standing, left, today));
                        let new = force.flights.iter().find(|it| {
                            it.id >= sent && it.side == Side::Finns && it.target == at
                        });
                        let new = new.expect("they set out");
                        prop_assert_eq!(new.arrives_at(), arrives_at);
                        *granted.entry(mission).or_insert(0) += new.aircraft;
                        prop_assert!(granted[&mission] <= today);
                        prop_assert!(sectors.iter().all(|it| it.flights() == force.flights));
                    }
                    Err(Refusal::NoneLeft) => prop_assert_eq!(left, 0),
                    Err(Refusal::OthersFirst) => {
                        prop_assert!(left > 0 && !is_served(standing, left, today));
                    }
                    Err(Refusal::Weather) => prop_assert!(in_a_war),
                    Err(Refusal::Dark) => {
                        // At noon everyone could have come.
                        let off = now % DAY;
                        prop_assert!(!(10 * HOUR..14 * HOUR).contains(&off));
                    }
                }
                if answer.answer.is_err() {
                    let finns = |it: &&Flight| it.side == Side::Finns;
                    prop_assert!(force.flights.iter().filter(finns).count() <= flights);
                }
            }
        }

    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        /// The Soviets fly as many bombers as they had that day, only while it is light, and never to a place
        /// where nobody fights any more.
        #[test]
        fn the_soviets_fly_by_day_where_there_is_a_war(
            seed: u64, in_a_war: bool, day in 0..104_u64, over in 0..Land::on_the_first_day().len(),
        ) {
            let land = front(seed, in_a_war)[0].land;
            let (mut sectors, mut force) = (front(seed, in_a_war), AirForce::new(seed));
            for sector in &mut sectors[..over] {
                sector.won = Some((Side::Finns, crate::Victory::WipedOut));
            }
            let mut seen = 0;
            for minute in 0..24 * 60 {
                let now = day * DAY + steps_in(60 * minute);
                let before = force.next_id;
                meets(&mut force, now, &mut sectors);
                for flight in force.flights.iter().filter(|it| it.id >= before) {
                    prop_assert!(grounds(land, flight.target, flight.arrives_at()).is_none());
                    prop_assert_eq!(flight.side, Side::Soviets);
                    let is_wanted = sectors[over..].iter().any(|sector| {
                        sector.land.points.iter().any(|point| point.place == flight.target)
                    });
                    prop_assert!(is_wanted);
                    seen += flight.aircraft;
                }
            }
            let today = force.bombers_today(Day(day));
            let size = records().kinds.bombers.aircraft;
            prop_assert_eq!(force.bombers_flown, today / size * size);
            // Those who would have arrived after dusk or in bad weather stay at home.
            prop_assert!(seen <= today, "{seen} of {today}");
            prop_assert!(in_a_war || seen * 10 >= today * 8, "{seen} of {today}");
        }

    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        /// Flights fight only where they meet, each Finnish one once. Whoever is shot down is missing from
        /// his flight and counted, and only fighters shoot anyone down.
        #[test]
        fn flights_fight_where_they_meet(
            seed: u64, mission in a_mission(), target in a_place(), off_by in 0..20_000_i32,
        ) {
            let mut force = AirForce::new(seed);
            let ours = force.has_left(Side::Finns, mission, target, 0);
            let there = Place { east: target.east + off_by, ..target };
            let theirs = force.has_left(Side::Soviets, AirMission::Strike, there, 0);
            // Both are over their targets at the same time.
            let now = ours.arrives_at().max(theirs.arrives_at());
            let at_once = |flight: Flight| Flight { leaves_at: now - flight.arrives_at(), ..flight };
            force.flights = vec![at_once(ours), at_once(theirs)];
            let away = force.flights[0].is_at(now).unwrap().distance(force.flights[1].is_at(now).unwrap());
            for round in 0..40 {
                force.flights[0].has_fought = false;
                let before = force.flights.clone();
                let lost = force.lost();
                force.flights_meet(now);
                let meet = away <= MEET_WITHIN && before.iter().all(|it| it.aircraft > 0);
                prop_assert_eq!(force.flights[0].has_fought, meet, "round {}", round);
                let gone = |which: usize| before[which].aircraft - force.flights[which].aircraft;
                prop_assert_eq!(force.lost(), (lost.0 + gone(0), lost.1 + gone(1)));
                prop_assert!(meet || (gone(0), gone(1)) == (0, 0));
                prop_assert!(mission == AirMission::Fighters || gone(1) == 0);
                let after = force.clone();
                force.flights_meet(now);
                prop_assert!(!meet || force == after, "they fight once");
            }
            if mission == AirMission::Fighters && off_by < 4_000 {
                prop_assert!(force.lost() != (0, 0), "sooner or later someone is hit");
            }
        }
    }
}
