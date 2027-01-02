//! The Soviet battleships that shell the coastal fort off Koivisto until the sea freezes, and the fort, which fires
//! back. Where a ship is follows from when it left and when it turned back.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::air::{Emplacement, Flak, Flight, Target, flak_fires};
use crate::calendar::{Calendar, Day};
use crate::corps::Desk;
use crate::day::{DAY, HOUR};
use crate::forts::Battery;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Alert, Land, Place, Sector, SeededRandom, Side, War, Water};

const FILE: &str = include_str!("../sectors/navy.json");
/// A ship steams back and forth on a line this long while it fires, in metres.
const BACK_AND_FORTH: f32 = 4_000.0;
/// It wants to be there this long after the light comes, and has to see this far to fire, in metres.
const AFTER_DAWN: u64 = HOUR;
const SEES_THE_FORT: f32 = 10_000.0;
/// The lookouts of the fort see a ship this close, in metres.
const IS_SEEN_WITHIN: f32 = 30_000.0;
/// Bombers find a ship this close to where they were sent, in metres.
const IS_FOUND_WITHIN: f32 = 10_000.0;
/// A bomb this close to its side shakes a ship as much as a near miss of the fort does, in metres.
const SHAKES_WITHIN: f32 = 50.0;

#[derive(Debug, Deserialize)]
struct Records {
    ships: Vec<String>,
    fort: String,
    harbour: Place,
    /// Where they fire from.
    station: Place,
    comes_from: Day,
    /// Before the same ship comes again.
    rests_for_days: u64,
    stays_for_minutes: u64,
    /// In metres a second, and in metres.
    speed: f32,
    length: f32,
    beam: f32,
    /// How often an undamaged ship fires, and how many shells it needs for each gun that it silences.
    shells_a_minute: f32,
    shells_for_each_gun: f32,
    /// What the fort keeps for them as long as they can come.
    fort_keeps_shells: usize,
    /// How often it fires with all of its guns, and how many shells it needs.
    fort_shells_a_minute: f32,
    fort_shells_for_each_hit: f32,
    fort_shells_for_each_near_miss: f32,
    leaves_after_near_misses: usize,
    /// How much a ship bears before it sinks, and how much of it is repaired each day.
    sinks_after_kg: f32,
    repairs_kg_a_day: f32,
    guns_back_after_days: u64,
    flak_mm: u32,
    flak_guns: usize,
}

fn records() -> &'static Records {
    static ALL: LazyLock<Records> = LazyLock::new(|| {
        serde_json::from_str(FILE).expect("the records of the ships are complete")
    });
    &ALL
}

/// The number of the fort that the ships fire at.
fn fort() -> usize {
    static ITS: LazyLock<usize> = LazyLock::new(|| {
        let mut all = Calendar::get().forts.iter();
        let its = all.position(|it| it.name == records().fort);
        its.expect("the ships fire at one of the forts")
    });
    *ITS
}

/// How a fight between a ship and the fort ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeaFightEnd {
    /// It has fired for as long as it wanted to, or couldn't see the fort any more.
    GoesHome,
    /// It was hit, or too much landed close to it.
    IsDrivenOff,
    Sinks,
}

/// What happened while a ship was at sea.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeaFight {
    /// The number of the ship.
    pub ship: usize,
    pub sailed_at: u64,
    /// How many shells it has fired, and how many guns of the fort they have silenced.
    pub shells: usize,
    pub guns_silenced: usize,
    /// How many shells the fort has fired, how many of them have hit, and how many landed close.
    pub fort_shells: usize,
    pub fort_hits: usize,
    pub fort_near: usize,
    /// How many bombs have hit it, and how many landed close.
    pub bomb_hits: usize,
    pub bombs_near: usize,
    /// When it turned back or sank, and why.
    pub ended: Option<(u64, SeaFightEnd)>,
}

impl SeaFight {
    fn hits(&self) -> usize {
        self.fort_hits + self.bomb_hits
    }

    fn near(&self) -> usize {
        self.fort_near + self.bombs_near
    }

    /// Whether it has had enough.
    fn drives_it_off(&self) -> bool {
        self.hits() > 0 || self.near() >= records().leaves_after_near_misses
    }
}

/// What the bombs of a flight did to the ship that it went for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipStruck {
    pub ship: usize,
    pub hits: usize,
    pub near: usize,
    pub sank: bool,
}

/// A ship on its way to the fort, in front of it or on its way home.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Voyage {
    fight: SeaFight,
    /// When and where it turned back.
    turned: Option<(u64, Place)>,
    is_sighted: bool,
    flak: Flak,
}

/// How many metres a ship goes in one step.
fn step() -> f32 {
    records().speed / War::STEPS_PER_SECOND as f32
}

/// How long a ship needs to where it fires from.
fn way_there() -> u64 {
    let way = Point::from(records().harbour).distance(records().station.into());
    (way / step()) as u64
}

impl Voyage {
    fn new(ship: usize, now: u64) -> Self {
        let fight = SeaFight {
            ship,
            sailed_at: now,
            shells: 0,
            guns_silenced: 0,
            fort_shells: 0,
            fort_hits: 0,
            fort_near: 0,
            bomb_hits: 0,
            bombs_near: 0,
            ended: None,
        };
        let (mm, guns) = (records().flak_mm, records().flak_guns);
        Self {
            fight,
            turned: None,
            is_sighted: false,
            flak: Flak::new(Emplacement::Ship, mm, guns, Day(0)),
        }
    }

    fn arrives_at(&self) -> u64 {
        self.fight.sailed_at + way_there()
    }

    /// Where it is, or nowhere once it is back or has sunk.
    fn at(&self, now: u64) -> Option<Point> {
        let (harbour, station) = (
            Point::from(records().harbour),
            Point::from(records().station),
        );
        let ahead = |from: Point, to: Point, metres: f32| {
            let way = from.heads_for(to);
            Point {
                east: from.east + way.east * metres,
                north: from.north + way.north * metres,
            }
        };
        let since = |then: u64| now.saturating_sub(then) as f32 * step();
        if let Some((_, SeaFightEnd::Sinks)) = self.fight.ended {
            return None;
        }
        if let Some((then, place)) = self.turned {
            let (from, gone) = (Point::from(place), since(then));
            return (gone < from.distance(harbour)).then(|| ahead(from, harbour, gone));
        }
        if now < self.arrives_at() {
            return Some(ahead(harbour, station, since(self.fight.sailed_at)));
        }
        let part = since(self.arrives_at()) % (2.0 * BACK_AND_FORTH);
        let west = part.min(2.0 * BACK_AND_FORTH - part);
        Some(Point {
            east: station.east - west,
            ..station
        })
    }

    /// Whether it is where it can fire at the fort, and wants to.
    fn is_there(&self, now: u64) -> bool {
        self.turned.is_none() && now >= self.arrives_at()
    }

    fn turns_back(&mut self, now: u64, why: SeaFightEnd) {
        if let Some(at) = self.at(now).filter(|_| self.turned.is_none()) {
            self.turned = Some((now, at.into()));
            self.fight.ended = Some((now, why));
        }
    }
}

/// A battleship, wherever it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Battleship {
    /// What has hit it and isn't repaired, in kilograms.
    damage: f32,
    has_sunk: bool,
    /// It doesn't leave before then.
    rests_until: u64,
    voyage: Option<Voyage>,
}

impl Battleship {
    /// Which part of it still fights, from 0 to 1.
    fn left(&self) -> f32 {
        (1.0 - self.damage / records().sinks_after_kg).max(0.0)
    }

    /// Something of this weight has hit it. Returns whether that was too much.
    fn is_hit(&mut self, kg: f32, now: u64) -> bool {
        self.damage += kg;
        if self.left() > 0.0 {
            return false;
        }
        self.has_sunk = true;
        if let Some(voyage) = &mut self.voyage {
            voyage.fight.ended = Some((now, SeaFightEnd::Sinks));
        }
        true
    }
}

/// A battleship that the Finns see.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShipInSight {
    pub ship: usize,
    pub at: Point,
    /// Where bombers find it if they set out now.
    pub goes_to: Place,
    pub is_firing: bool,
    pub turns_back: bool,
    /// Which part of it still fights, from 0 to 1.
    pub left: f32,
    /// What has happened to it so far.
    pub fight: SeaFight,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Navy {
    random: SeededRandom,
    ships: Vec<Battleship>,
    /// When each gun of the fort that is silent fires again.
    guns_back_at: Vec<u64>,
    /// Since the War began, the last one at the end.
    fights: Vec<SeaFight>,
}

/// How many bombs out of one that falls up to so many metres from the middle of a ship hit it, and how many more land
/// close to it, on average.
pub(crate) fn part_on_a_ship(reach: f32) -> (f32, f32) {
    let (length, beam) = (records().length, records().beam);
    let ground = std::f32::consts::PI * reach * reach;
    let around = (length + 2.0 * SHAKES_WITHIN) * (beam + 2.0 * SHAKES_WITHIN);
    (length * beam / ground, (around - length * beam) / ground)
}

/// So many things on average, as a whole number.
fn rounded(random: &mut SeededRandom, average: f32) -> usize {
    average as usize + usize::from(random.chance(average.fract()))
}

impl Navy {
    pub fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            ships: vec![Battleship::default(); records().ships.len()],
            guns_back_at: Vec::new(),
            fights: Vec::new(),
        }
    }

    pub fn name(ship: usize) -> &'static str {
        &records().ships[ship]
    }

    /// Whether the fort that they fire at is with this division.
    pub fn is_with(land: Land) -> bool {
        land.division() == Calendar::get().forts[fort()].of
    }

    pub fn near_misses_drive_off() -> usize {
        records().leaves_after_near_misses
    }

    /// The place from which they fire.
    pub fn station() -> Place {
        records().station
    }

    pub fn fights(&self) -> &[SeaFight] {
        &self.fights
    }

    /// One ship has just come to where it fires from, for tests of who goes after it.
    #[cfg(test)]
    pub(crate) fn has_a_ship_off_the_fort(&mut self, now: u64) {
        self.ships[0].voyage = Some(Voyage::new(0, now - way_there()));
    }

    /// Everyone at sea whom the lookouts of the fort see.
    pub fn in_sight(&self, now: u64) -> impl Iterator<Item = ShipInSight> {
        let fort = Point::from(Calendar::get().forts[fort()].at);
        let all = self.ships.iter().enumerate();
        all.filter_map(move |(ship, it)| {
            let voyage = it.voyage?;
            let at = voyage.at(now)?;
            let turns_back = voyage.turned.is_some();
            at.is_within(IS_SEEN_WITHIN, fort).then(|| ShipInSight {
                ship,
                at,
                goes_to: if turns_back || voyage.is_there(now) {
                    at.into()
                } else {
                    Self::station()
                },
                is_firing: voyage.is_there(now),
                turns_back,
                left: it.left(),
                fight: voyage.fight,
            })
        })
    }

    /// A minute goes by at sea. Returns how many aircraft of which flight the ships have shot down.
    pub fn goes_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
        flights: &mut [Flight],
        desk: &mut Desk,
    ) -> Vec<(u32, usize)> {
        let owner = sectors.iter().position(|it| Self::is_with(it.land));
        let Some(owner) = owner else {
            return Vec::new();
        };
        if now.is_multiple_of(DAY) {
            for ship in &mut self.ships {
                ship.damage = (ship.damage - records().repairs_kg_a_day).max(0.0);
            }
        }
        self.guns_back_at.retain(|it| now < *it);
        let mut fort_fires = false;
        let mut fallen = Vec::new();
        for number in 0..self.ships.len() {
            if self.ships[number].voyage.is_none() {
                continue;
            }
            fallen.extend(self.fires_at_aircraft(number, now, flights, sectors[owner]));
            self.is_bombed(number, now, flights, sectors[owner], desk);
            fort_fires |= self.fights_the_fort(number, now, sectors, owner, desk);
            self.comes_home(number, now, sectors[owner], desk);
        }
        let working = Self::guns().saturating_sub(self.guns_back_at.len());
        let can_come =
            is_open(sectors[owner].land, now) && self.ships.iter().any(|it| !it.has_sunk);
        let keeps = if can_come {
            records().fort_keeps_shells
        } else {
            0
        };
        for battery in batteries(sectors) {
            battery.has_guns(working);
            battery.keeps_for_ships(keeps);
            if fort_fires {
                battery.is_busy_until(now + MEETS_EVERY);
            }
        }
        self.one_sails(now, sectors, owner);
        fallen
    }

    /// How many guns the fort has if none is silent.
    fn guns() -> usize {
        Calendar::get().forts[fort()].count
    }

    /// A ship that has rested leaves in time to be there in the light, if the sea is open and it should see the fort.
    fn one_sails(&mut self, now: u64, sectors: &mut [&mut Sector], owner: usize) {
        let land = sectors[owner].land;
        if self.ships.iter().any(|it| it.voyage.is_some())
            || Day::at(now) < records().comes_from
            || !is_time_to_leave(land, now)
            || !is_open(land, now)
            || !is_held(sectors)
        {
            return;
        }
        let there = now + way_there();
        let expected = land.expects(records().station.into(), now, there);
        if expected.visibility < SEES_THE_FORT || expected.is_a_storm() {
            return;
        }
        let ready = self.ships.iter().enumerate();
        let ready = ready.filter(|(_, it)| {
            !it.has_sunk && now >= it.rests_until && it.damage < records().sinks_after_kg / 2.0
        });
        let longest = ready.min_by_key(|(_, it)| it.rests_until);
        let Some((number, _)) = longest else {
            return;
        };
        self.ships[number].voyage = Some(Voyage::new(number, now));
        let sector = &mut *sectors[owner];
        let why = sector.trace.why(Thing::Day);
        let what = What::ShipSails(Self::station());
        let id = sector.happens(Who::SovietCommander, what, why);
        sector.trace.is_because(Thing::Ship(number), [id]);
    }

    /// The ship fires at the fort, and the fort at the ship. Returns whether the fort has fired.
    fn fights_the_fort(
        &mut self,
        number: usize,
        now: u64,
        sectors: &mut [&mut Sector],
        owner: usize,
        desk: &mut Desk,
    ) -> bool {
        let ship = &mut self.ships[number];
        let left = ship.left();
        let Some(voyage) = &mut ship.voyage else {
            return false;
        };
        let (land, battery) = (sectors[owner].land, batteries(sectors).next().copied());
        let held = battery.filter(|it| it.is_held);
        if voyage.turned.is_some() || voyage.fight.ended.is_some() {
            return false;
        }
        if !is_open(land, now) || held.is_none() {
            voyage.turns_back(now, SeaFightEnd::GoesHome);
            return false;
        }
        if !voyage.is_there(now) {
            return false;
        }
        let weather = land.weather(records().station.into(), now);
        let stays_until = voyage.arrives_at() + steps_in(records().stays_for_minutes * 60);
        if now >= stays_until || land.is_dark(now) || weather.visibility < SEES_THE_FORT {
            voyage.turns_back(now, SeaFightEnd::GoesHome);
            return false;
        }
        let random = &mut self.random;
        let begins = voyage.fight.shells == 0;
        let shells = rounded(random, records().shells_a_minute * left);
        voyage.fight.shells += shells;
        let working = Self::guns() - self.guns_back_at.len();
        let hits = (0..shells).filter(|_| random.chance(1.0 / records().shells_for_each_gun));
        let silenced = hits.count().min(working);
        voyage.fight.guns_silenced += silenced;
        let back_at = now + records().guns_back_after_days * DAY;
        self.guns_back_at
            .extend(std::iter::repeat_n(back_at, silenced));
        let fort = Place::from(Point::from(Calendar::get().forts[fort()].at));
        let sector = &mut *sectors[owner];
        if begins && shells > 0 {
            let why = sector.trace.why(Thing::Ship(number));
            let id = sector.happens(Who::SovietCommander, What::ShipShells(fort), why);
            sector.trace.is_also_because(Thing::Ship(number), id);
        }
        if silenced > 0 {
            let why = sector.trace.why(Thing::Ship(number));
            sector.happens(Who::General, What::FortLosesGuns(fort, silenced), why);
        }
        // It fires only if nobody else has its fire now.
        let has = held.filter(|it| it.is_free(now)).map_or(0, |it| it.shells);
        let part = (working - silenced) as f32 / Self::guns() as f32;
        let answers = rounded(random, records().fort_shells_a_minute * part).min(has);
        if answers == 0 {
            return false;
        }
        let first = voyage.fight.fort_shells == 0;
        voyage.fight.fort_shells += answers;
        for battery in batteries(sectors) {
            battery.shells -= answers;
        }
        let sector = &mut *sectors[owner];
        let at = Place::from(voyage.at(now).expect("it is at sea"));
        if first {
            let why = sector.trace.why(Thing::Ship(number));
            let id = sector.happens(Who::General, What::FortFiresAtAShip(at), why);
            sector.trace.is_also_because(Thing::Ship(number), id);
        }
        let hit = 1.0 / records().fort_shells_for_each_hit;
        let near = 1.0 / records().fort_shells_for_each_near_miss;
        let mut struck = 0;
        for _ in 0..answers {
            let lands = self.random.unit();
            if lands < hit {
                struck += 1;
            } else if lands < hit + near {
                voyage.fight.fort_near += 1;
            }
        }
        voyage.fight.fort_hits += struck;
        let kg = struck as f32 * Calendar::get().forts[self::fort()].shell_kg;
        self.is_struck(number, kg, now, sector, desk);
        true
    }

    /// Whatever has just landed on a ship or close to it can sink it or drive it off.
    fn is_struck(
        &mut self,
        number: usize,
        kg: f32,
        now: u64,
        sector: &mut Sector,
        desk: &mut Desk,
    ) {
        let ship = &mut self.ships[number];
        let at = ship.voyage.and_then(|it| it.at(now));
        let Some(at) = at.map(Place::from) else {
            return;
        };
        let what = if ship.is_hit(kg, now) {
            What::ShipSinks(at)
        } else {
            let voyage = ship.voyage.as_mut().expect("it is at sea");
            if voyage.turned.is_some() || !voyage.fight.drives_it_off() {
                return;
            }
            voyage.turns_back(now, SeaFightEnd::IsDrivenOff);
            What::ShipIsDrivenOff(at)
        };
        let why = sector.trace.why(Thing::Ship(number));
        sector.happens(Who::SovietCommander, what, why);
        let alert = if ship.has_sunk {
            Alert::BattleshipSunk
        } else {
            Alert::BattleshipDrivenOff
        };
        desk.hears(alert);
        sector.sky.ships.push(alert);
    }

    /// The bombs of every flight that was sent for a ship and has found this one.
    fn is_bombed(
        &mut self,
        number: usize,
        now: u64,
        flights: &mut [Flight],
        sector: &mut Sector,
        desk: &mut Desk,
    ) {
        for flight in flights {
            let is_for_it = flight.aims_at == Target::Ship && flight.ship.is_none();
            if !is_for_it || !flight.has_just_bombed(now) {
                continue;
            }
            let found = self.ships[number].voyage.and_then(|it| it.at(now));
            let target = Point::from(flight.target);
            let Some(at) = found.filter(|it| it.is_within(IS_FOUND_WITHIN, target)) else {
                continue;
            };
            let (mut hits, mut near) = (0, 0);
            let (length, beam) = (records().length, records().beam);
            for bomb in flight.craters() {
                let (along, aside) = (
                    (bomb.east - target.east).abs() - length / 2.0,
                    (bomb.north - target.north).abs() - beam / 2.0,
                );
                match along.max(aside) {
                    ..=0.0 => hits += 1,
                    ..=SHAKES_WITHIN => near += 1,
                    _ => {}
                }
            }
            let fight = &mut self.ships[number]
                .voyage
                .as_mut()
                .expect("it is at sea")
                .fight;
            fight.bomb_hits += hits;
            fight.bombs_near += near;
            let drops = sector.drops_bombs(*flight);
            let what = What::ShipIsBombed {
                at: at.into(),
                hits,
                near,
            };
            let id = sector.happens(Who::SovietCommander, what, [drops]);
            sector.trace.is_also_because(Thing::Ship(number), id);
            self.is_struck(number, hits as f32 * flight.bomb_kg(), now, sector, desk);
            flight.ship = Some(ShipStruck {
                ship: number,
                hits,
                near,
                sank: self.ships[number].has_sunk,
            });
        }
    }

    fn fires_at_aircraft(
        &mut self,
        number: usize,
        now: u64,
        flights: &[Flight],
        sector: &mut Sector,
    ) -> Vec<(u32, usize)> {
        let Some(voyage) = &mut self.ships[number].voyage else {
            return Vec::new();
        };
        let Some(at) = voyage.at(now) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for flight in flights.iter().filter(|it| it.side == Side::Finns) {
            let guns = std::slice::from_mut(&mut voyage.flak);
            let fallen = flak_fires(guns, at, flight, now, &mut self.random);
            for _ in 0..fallen {
                let why = sector.why_it_flies(*flight);
                let what = What::ShootsDownAircraft(flight.side);
                sector.happens(Who::SovietCommander, what, why);
            }
            if fallen > 0 {
                all.push((flight.id, fallen));
            }
        }
        all
    }

    /// The lookouts report a ship once. One that is back, or has sunk, leaves what it did behind.
    fn comes_home(&mut self, number: usize, now: u64, sector: &mut Sector, desk: &mut Desk) {
        let is_seen = self.in_sight(now).any(|it| it.ship == number);
        let ship = &mut self.ships[number];
        let Some(voyage) = &mut ship.voyage else {
            return;
        };
        if is_seen && !voyage.is_sighted {
            voyage.is_sighted = true;
            desk.hears(Alert::BattleshipSighted);
            sector.sky.ships.push(Alert::BattleshipSighted);
        }
        if voyage.at(now).is_none() {
            self.fights.push(voyage.fight);
            ship.voyage = None;
            ship.rests_until = now + records().rests_for_days * DAY;
            sector.trace.is_over(Thing::Ship(number));
        }
    }
}

/// What everyone within reach of the fort knows of it.
fn batteries<'a>(sectors: &'a mut [&mut Sector]) -> impl Iterator<Item = &'a mut Battery> {
    let all = sectors.iter_mut().flat_map(|it| it.forts.iter_mut());
    all.filter(|it| it.fort == fort())
}

fn is_held(sectors: &mut [&mut Sector]) -> bool {
    batteries(sectors).any(|it| it.is_held)
}

/// Whether ships get through the sea, which they don't once there is any ice on it.
fn is_open(land: Land, now: u64) -> bool {
    land.ice_on(Water::Sea, now) <= 0.0
}

/// Whether a ship that leaves in this minute is there an hour after dawn.
fn is_time_to_leave(land: Land, now: u64) -> bool {
    let there = land.daylight(now)[0] + AFTER_DAWN;
    let leaves = there.saturating_sub(way_there());
    (leaves..leaves + MEETS_EVERY).contains(&(now % DAY))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::AirMission;
    use crate::forts::forts_are_shared;

    fn sector(seed: u64, now: u64) -> Sector {
        let mut lands = Land::on_the_first_day().iter();
        let land = lands.find(|it| Navy::is_with(**it)).unwrap();
        let mut sector = Sector::at(land.in_the_winter_of(seed), seed);
        sector.steps = now;
        sector
    }

    /// A minute in which a ship off the fort sees it, on this day or the first one after it on which there is one.
    fn a_clear_minute(land: Land, day: u64) -> Option<u64> {
        let hours = (day * 24..(day + 20) * 24).map(|it| it * HOUR);
        hours.into_iter().find(|now| {
            let sees = land.weather(Navy::station().into(), *now).visibility >= SEES_THE_FORT;
            sees && !land.is_dark(*now) && is_open(land, *now)
        })
    }

    /// This one has just come to where it fires from, and the other one is at home.
    fn just_there(seed: u64, now: u64, damage: f32) -> Navy {
        let mut navy = Navy::new(seed);
        navy.ships[0].damage = damage;
        navy.has_a_ship_off_the_fort(now);
        navy
    }

    fn goes_on(navy: &mut Navy, sector: &mut Sector, now: u64, flights: &mut [Flight]) {
        sector.steps = now;
        let mut all = [sector];
        forts_are_shared(&mut all);
        navy.goes_on(now, &mut all, flights, &mut Desk::new(0));
    }

    fn shells(sector: &Sector) -> usize {
        let mut batteries = sector.forts.iter();
        batteries.find(|it| it.fort == fort()).unwrap().shells
    }

    /// How many shells the ship and the fort fire in the same minute if it comes again and again.
    fn fire_in_one_minute(
        seed: u64,
        day: u64,
        damage: f32,
        silent: usize,
    ) -> Option<(usize, usize)> {
        const TIMES: usize = 300;
        let mut sector = sector(seed, 0);
        let now = a_clear_minute(sector.land, day)?;
        let mut navy = just_there(seed, now, damage);
        let first = navy.ships[0];
        let (mut ships, mut forts) = (0, 0);
        for _ in 0..TIMES {
            navy.ships[0] = first;
            navy.guns_back_at = vec![now + DAY; silent];
            for battery in &mut sector.forts {
                battery.shells = 100;
            }
            navy.fights_the_fort(0, now, &mut [&mut sector], 0, &mut Desk::new(0));
            let fight = navy.ships[0].voyage.unwrap().fight;
            ships += fight.shells;
            forts += fight.fort_shells;
        }
        Some((ships, forts))
    }

    /// A flight over this place whose bombs have just landed, no further than this from the middle.
    fn bombers(id: u32, target: Point, reach: u32, aircraft: usize) -> (Flight, u64) {
        let flight = Flight {
            id,
            aims_at: Target::Ship,
            reach,
            aircraft,
            sent: aircraft,
            leaves_at: 12 * DAY,
            ..Flight::on_its_way(Side::Finns, AirMission::ShipAttack, target.into())
        };
        (flight, flight.arrives_at() + flight.bombs_fall_for())
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

        /// A ship steams no faster than it can, from its harbour and back to it, wherever it turns back.
        #[test]
        fn a_ship_never_jumps(sailed_at in 0..90 * DAY, turns_after in 0..600_u64) {
            let mut voyage = Voyage::new(0, sailed_at);
            let harbour = Point::from(records().harbour);
            let mut before = harbour;
            let mut minutes = 0;
            while let Some(at) = voyage.at(sailed_at + minutes * MEETS_EVERY) {
                prop_assert!(before.distance(at) <= step() * MEETS_EVERY as f32 + 1.0);
                before = at;
                if minutes == turns_after {
                    voyage.turns_back(sailed_at + minutes * MEETS_EVERY, SeaFightEnd::GoesHome);
                }
                minutes += 1;
                prop_assert!(minutes < 3_000, "it never comes home");
            }
            prop_assert!(minutes > turns_after);
            prop_assert!(before.distance(harbour) <= step() * MEETS_EVERY as f32 + 1.0);
        }

        /// One ship at a time sails, only over open water and against a fort that the Finns hold. Both fire only where
        /// the ship can see the fort, the fort never more than it has, and whoever has had enough turns back.
        #[test]
        fn ships_fire_where_they_can_and_leave_when_they_have_had_enough(
            seed: u64, from in 8..50_u64, few in 0..200_usize, is_lost in prop::bool::weighted(0.2),
        ) {
            let mut sector = sector(seed, from * DAY);
            for battery in &mut sector.forts {
                battery.shells = few;
            }
            if is_lost {
                sector.holders.are_known_from(|_| Side::Soviets);
            }
            let land = sector.land;
            let mut navy = Navy::new(seed);
            let mut fired_back = 0;
            for minute in from * DAY / MEETS_EVERY..(from + 3) * DAY / MEETS_EVERY {
                let now = minute * MEETS_EVERY;
                let before = navy.clone();
                goes_on(&mut navy, &mut sector, now, &mut []);
                prop_assert!(navy.ships.iter().filter(|it| it.voyage.is_some()).count() <= 1);
                for (was, is) in before.ships.iter().zip(&navy.ships) {
                    let Some(voyage) = is.voyage else { continue };
                    let fight = voyage.fight;
                    let Some(was) = was.voyage else {
                        prop_assert!(!is_lost && is_open(land, now) && Day::at(now) >= records().comes_from);
                        continue;
                    };
                    let sees = land.weather(Navy::station().into(), now).visibility >= SEES_THE_FORT;
                    if fight.shells > was.fight.shells {
                        prop_assert!(sees && !land.is_dark(now) && is_open(land, now) && was.turned.is_none());
                    }
                    if fight.fort_shells > was.fight.fort_shells {
                        prop_assert!(fight.shells > 0, "the ship begins");
                        prop_assert!(sector.forts.iter().any(|it| it.fort == fort() && !it.is_free(now)), "the fort is busy");
                    }
                    fired_back += fight.fort_shells - was.fight.fort_shells;
                    prop_assert!(fight.fort_hits + fight.fort_near <= fight.fort_shells);
                    prop_assert!(fight.guns_silenced <= fight.shells);
                    let has_had_enough = fight.fort_hits > 0 || fight.fort_near >= Navy::near_misses_drive_off();
                    prop_assert_eq!(has_had_enough, matches!(fight.ended, Some((_, SeaFightEnd::IsDrivenOff))));
                    prop_assert_eq!(fight.ended.is_some(), voyage.turned.is_some());
                }
                prop_assert_eq!(shells(&sector), few - fired_back);
                prop_assert!(navy.guns_back_at.len() <= Navy::guns());
            }
        }

        /// Ships that have sunk never sail again, and others do once they have rested, while the sea is open.
        #[test]
        fn a_ship_that_has_sunk_never_comes_again(seed: u64, first_sank: bool, second_sank: bool, rests in 0..3_u64) {
            let from = records().comes_from.0;
            let mut sector = sector(seed, from * DAY);
            let mut navy = Navy::new(seed);
            let sank = [first_sank, second_sank];
            for (ship, has_sunk) in navy.ships.iter_mut().zip(sank) {
                ship.has_sunk = has_sunk;
                ship.rests_until = (from + rests) * DAY;
            }
            let days = 12;
            let can_come = (from + rests..from + days).any(|day| {
                let land = sector.land;
                let leaves = (0..24 * 60).map(|it| day * DAY + it * MEETS_EVERY).find(|it| is_time_to_leave(land, *it));
                leaves.is_some_and(|now| {
                    let expected = land.expects(Navy::station().into(), now, now + way_there());
                    is_open(land, now) && expected.visibility >= SEES_THE_FORT && !expected.is_a_storm()
                })
            });
            for minute in from * DAY / MEETS_EVERY..(from + days) * DAY / MEETS_EVERY {
                goes_on(&mut navy, &mut sector, minute * MEETS_EVERY, &mut []);
                let is_early = minute * MEETS_EVERY < (from + rests) * DAY;
                prop_assert!(!is_early || navy.ships.iter().all(|it| it.voyage.is_none()), "they rest");
            }
            for (ship, has_sunk) in sank.into_iter().enumerate() {
                prop_assert!(!has_sunk || navy.fights.iter().all(|it| it.ship != ship));
            }
            let has_come = !navy.fights.is_empty() || navy.ships.iter().any(|it| it.voyage.is_some());
            prop_assert_eq!(has_come, can_come && sank.contains(&false));
        }

        /// A battered ship fires less, and so does a fort with silent guns. One without any doesn't fire.
        #[test]
        fn damage_takes_shells_from_both(seed: u64, day in 10..20_u64, damage in 0.5..0.9_f32, silent in 3..6_usize) {
            let fire = |damage: f32, silent| {
                fire_in_one_minute(seed, day, damage * records().sinks_after_kg, silent)
            };
            let Some((ship, fort)) = fire(0.0, 0) else { return Ok(()) };
            let ((battered, same), (_, weaker)) = (fire(damage, 0).unwrap(), fire(0.0, silent).unwrap());
            prop_assert!(battered < ship, "{battered} of {ship}");
            prop_assert!(weaker < fort, "{weaker} of {fort}");
            prop_assert!(same > weaker, "the damage of the ship takes nothing from the fort");
            prop_assert_eq!(fire(0.0, Navy::guns()).unwrap().1, 0);
        }

        /// The fort keeps shells for ships only while one can come, and nobody on land gets those.
        #[test]
        fn the_fort_keeps_shells_for_ships_that_can_come(
            seed: u64, day in 0..100_u64, few in 0..815_usize, have_sunk: bool, which in any::<prop::sample::Index>(),
        ) {
            let now = day * DAY + 12 * HOUR;
            let mut sector = sector(seed, now);
            for battery in &mut sector.forts {
                battery.shells = few;
            }
            let mut navy = Navy::new(seed);
            for ship in &mut navy.ships {
                ship.has_sunk = have_sunk;
            }
            goes_on(&mut navy, &mut sector, now, &mut []);
            let can_come = !have_sunk && is_open(sector.land, now);
            let fort = sector.forts().find(|it| it.fort.name == records().fort).unwrap();
            prop_assert_eq!(fort.for_ships, if can_come { records().fort_keeps_shells.min(few) } else { 0 });
            sector.forts.retain(|it| it.fort == super::fort());
            let places = sector.land.points.iter().map(|it| it.place);
            let near: Vec<Place> = places.filter(|it| Point::from(*it).is_within(fort.fort.reach, fort.fort.at.into())).collect();
            prop_assume!(!near.is_empty());
            let can = sector.a_fort_can_fire_at(*which.get(&near));
            prop_assert_eq!(can, few - fort.for_ships >= fort.fort.shells_a_mission);
        }

        /// Guns that were silenced fire again after some days, and the damage of a ship is repaired in its harbour.
        #[test]
        fn what_was_hit_is_repaired(seed: u64, silent in 1..6_usize, hours in 1..72_u64, damage in 1.0..2_000.0_f32) {
            // The ships don't come before then, so nothing else is hit.
            let now = DAY;
            let mut sector = sector(seed, now);
            let mut navy = Navy::new(seed);
            navy.guns_back_at = vec![now + hours * HOUR; silent];
            navy.ships[0].damage = damage;
            let working = |sector: &Sector| sector.forts().find(|it| it.fort.name == records().fort).unwrap().guns;
            let mut before = damage;
            for hour in 0..hours + 24 {
                goes_on(&mut navy, &mut sector, now + hour * HOUR, &mut []);
                let down = if hour < hours { silent } else { 0 };
                prop_assert_eq!(working(&sector), Navy::guns() - down);
                prop_assert!(navy.ships[0].damage <= before);
                before = navy.ships[0].damage;
            }
            prop_assert!((0.0..damage).contains(&before));
        }

        /// Bombs that fall within its sides all hit a ship. A hit drives it off, and enough of them sink it. Bombers
        /// that come somewhere else find nobody.
        #[test]
        fn bombs_drive_a_ship_off_or_sink_it(
            seed: u64, id: u32, damage in 0.0..0.99_f32, aircraft in 1..30_usize, away in 0.0..20_000.0_f32, turn in 0.0..std::f32::consts::TAU,
        ) {
            let damage = damage * records().sinks_after_kg;
            let station = Point::from(Navy::station());
            let target = Point { east: station.east + away * turn.cos(), north: station.north + away * turn.sin() };
            let (flight, now) = bombers(id, target, records().beam as u32 / 2, aircraft);
            let mut navy = just_there(seed, now, damage);
            let mut sector = sector(seed, now);
            let mut flights = [flight, Flight { aims_at: Target::Ground, ..flight }];
            navy.is_bombed(0, now, &mut flights, &mut sector, &mut Desk::new(0));
            prop_assert_eq!(flights[1].ship, None, "it was sent for something else");
            let ship = navy.ships[0];
            let fight = ship.voyage.unwrap().fight;
            if away > IS_FOUND_WITHIN + 1.0 {
                prop_assert_eq!((flights[0].ship, fight.bomb_hits, ship.damage), (None, 0, damage));
                return Ok(());
            }
            prop_assume!(away < IS_FOUND_WITHIN - 1.0);
            let bombs = flight.craters().count();
            let struck = flights[0].ship.unwrap();
            prop_assert_eq!((struck.hits, struck.near, fight.bomb_hits), (bombs, 0, bombs));
            let all = damage + bombs as f32 * flight.bomb_kg();
            prop_assert!((ship.damage - all).abs() < 1.0);
            let sinks = ship.damage >= records().sinks_after_kg;
            prop_assert_eq!((struck.sank, ship.has_sunk), (sinks, sinks));
            let end = match (sinks, bombs) {
                (true, _) => Some(SeaFightEnd::Sinks),
                (_, 1..) => Some(SeaFightEnd::IsDrivenOff),
                _ => None,
            };
            prop_assert_eq!(fight.ended.map(|it| it.1), end);
            prop_assert_eq!(ship.voyage.unwrap().at(now).is_none(), sinks);
        }

        /// Headquarters expects as many hits and close bombs as there are on average, and fewer of both from bombs
        /// that fall further apart.
        #[test]
        fn headquarters_knows_how_often_bombs_hit_a_ship(seed: u64, reach in 200..500_u32, first in 0..1_000_000_u32) {
            let station = Point::from(Navy::station());
            let (mut bombs, mut hits, mut near) = (0, 0, 0);
            for id in 0..10 {
                let (flight, now) = bombers(first + id, station, reach, 360);
                let mut navy = just_there(seed, now, 0.0);
                let mut flights = [flight];
                navy.is_bombed(0, now, &mut flights, &mut sector(seed, now), &mut Desk::new(0));
                let struck = flights[0].ship.unwrap();
                bombs += flight.craters().count();
                hits += struck.hits;
                near += struck.near;
            }
            let (hit, close) = part_on_a_ship(reach as f32);
            for (number, part) in [(hits, hit), (near, close)] {
                let expected = bombs as f32 * part;
                prop_assert!((number as f32 - expected).abs() <= 6.0 * expected.sqrt(), "{number}, not {expected}");
            }
            let (fewer, and_these) = part_on_a_ship(reach as f32 * 1.1);
            prop_assert!(fewer < hit && and_these < close);
        }

        /// A ship fires at every Finnish flight within reach of its guns, and at nobody else.
        #[test]
        fn a_ship_fires_at_bombers_that_come_close(seed: u64, side in prop_oneof![Just(Side::Finns), Just(Side::Soviets)], away in 0.0..20_000.0_f32) {
            let station = Point::from(Navy::station());
            let target = Point { east: station.east, north: station.north + away };
            let flight = Flight { leaves_at: 12 * DAY, ..Flight::on_its_way(side, AirMission::ShipAttack, target.into()) };
            let now = flight.arrives_at();
            let mut navy = just_there(seed, now, 0.0);
            let has = |navy: &Navy| navy.ships[0].voyage.unwrap().flak.shells;
            let before = has(&navy);
            let reach = navy.ships[0].voyage.unwrap().flak.gun().reach;
            let pieces = (0..MEETS_EVERY).filter_map(|it| flight.is_at(now - it));
            let closest = pieces.map(|it| it.distance(station)).fold(f32::INFINITY, f32::min);
            let all = navy.fires_at_aircraft(0, now, &[flight], &mut sector(seed, now));
            if side == Side::Soviets || closest > reach {
                prop_assert_eq!((has(&navy), all.len()), (before, 0));
            } else if closest < reach / 4.0 {
                prop_assert!(has(&navy) < before);
            }
        }
    }
}
