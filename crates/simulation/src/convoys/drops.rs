//! Supply from the air for those whom nothing else can reach. It leaves a depot, falls in crates around the place that
//! the crews aim at, and belongs to whoever it lands beside. What falls where nobody is, is lost.

use super::number;
use crate::air::{Deeds, Dropped, Flight};
use crate::day::DAY;
use crate::sky::first_piece;
use crate::supply::{Good, Goods};
use crate::terrain::Point;
use crate::trace::{EventId, What, Who};
use crate::{Place, Sector, Side};

/// Those who are cut off this close to each other get their Supply together, in metres.
const TOGETHER: f32 = 1_500.0;
/// Nobody flies for less than this, in kilograms.
const WORTH_A_FLIGHT: f32 = 400.0;
/// What one crate or sack weighs, in kilograms.
const A_CRATE: f32 = 100.0;
/// Surrounded men hold so many square metres for each of them.
const GROUND_OF_A_MAN: f32 = 500.0;
/// Whoever is this close to where a crate lands fetches it, in metres.
const FETCHES_WITHIN: f32 = 500.0;
/// How far crates fall from the place, in metres: always up to this far, and so much further for each metre of
/// height.
const SCATTERS: f32 = 100.0;
const DRIFTS: f32 = 1.0;
/// Crews who see nothing scatter their loads this many times as far as those who see everything.
const BLIND: f32 = 3.0;
/// Crews fly low, in metres. Where one of them was shot down in the last days, the others stay high.
const LOW: u32 = 100;
const HIGH: u32 = 400;
const REMEMBER_FOR: u64 = 3 * DAY;
/// Rifles and machine guns reach this far up and around. Each man brings a low aircraft down with this chance in one
/// piece of time.
const RIFLES_REACH: f32 = 800.0;
const A_MAN_HITS: f32 = 0.000_005;
/// Once the enemy has seen a drop, men this close set out false marks, and a crew falls for them with this chance.
const FALSE_MARK_WITHIN: f32 = 2_000.0;
const FALLS_FOR_IT: f32 = 0.15;

/// How far from their middle so many men hold the ground, in metres.
fn holds_within(men: usize) -> f32 {
    (men as f32 * GROUND_OF_A_MAN / std::f32::consts::PI).sqrt()
}

/// How far the crates of a flight fall from where it aims, in metres.
fn scatters(flight: &Flight) -> f32 {
    (SCATTERS + DRIFTS * flight.height()) * (BLIND - (BLIND - 1.0) * flight.sees())
}

/// The chance that so many men on the ground bring down an aircraft that flies so high above them.
fn rifles_hit(men: usize, height: f32) -> f32 {
    let close = (1.0 - height / RIFLES_REACH).max(0.0);
    // A tiny chance of one man would be rounded away in 1 - (1 - chance)^men.
    -(men as f32 * (-A_MAN_HITS * close * close).ln_1p()).exp_m1()
}

/// Men whom a crate can come to.
#[derive(Clone, Copy, Debug)]
struct Receiver {
    who: Who,
    side: Side,
    at: Point,
    men: usize,
}

impl Receiver {
    /// How far a place is from the ground that they hold.
    fn away(&self, from: Point) -> f32 {
        (self.at.distance(from) - holds_within(self.men)).max(0.0)
    }
}

/// Who gets what lands here: the closest ones, if they are close enough.
fn who_gets(receivers: &[Receiver], lands_at: Point) -> Option<Receiver> {
    let close = receivers.iter().copied();
    let close = close.filter(|it| it.away(lands_at) <= FETCHES_WITHIN);
    close.min_by(|a, b| {
        let away = |it: &Receiver| (it.away(lands_at), it.at.distance(lands_at));
        let (a, b) = (away(a), away(b));
        a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
    })
}

impl Sector {
    /// Those of a side here whom neither trucks nor sleds can reach, and what they lack.
    fn cut_off_men(&self, side: Side) -> Vec<(Point, Goods)> {
        match side {
            Side::Finns => {
                let units = self.units.iter().zip(&self.convoys.cut_off);
                let units = units.filter(|(unit, it)| it.is_some() && unit.standing() > 0);
                let lacks = |unit: &crate::Unit| {
                    Goods::kept_by(unit.standing(), 0).beyond(unit.stores.goods)
                };
                units
                    .map(|(unit, _)| (unit.command_post(), lacks(unit)))
                    .collect()
            }
            Side::Soviets => {
                let groups = self.army.groups.iter();
                let groups = groups.filter(|it| it.is_there() && it.is_surrounded());
                groups
                    .map(|it| {
                        let keeps = Goods::kept_by(it.men, it.tanks);
                        (it.at, keeps.beyond(it.stores.goods))
                    })
                    .collect()
            }
        }
    }

    /// What those around a place lack whom nothing else can reach.
    fn lack_around(&self, side: Side, at: Point) -> Goods {
        let all = self.cut_off_men(side).into_iter();
        let near = all.filter(|(there, _)| there.is_within(TOGETHER, at));
        near.fold(Goods::default(), |sum, (_, lacks)| sum.plus(lacks))
    }

    /// Where Supply from the air is needed most, and how many kilograms, if it is worth a flight.
    pub(crate) fn wants_from_the_air(&self, side: Side) -> Option<(Place, f32)> {
        let all = self.cut_off_men(side).into_iter();
        let all = all.map(|(at, _)| (at.into(), self.lack_around(side, at).weight()));
        let most: (Place, f32) = all.max_by(|a, b| a.1.total_cmp(&b.1))?;
        (most.1 >= WORTH_A_FLIGHT).then_some(most)
    }

    /// How high crews with Supply fly here, in metres.
    pub(crate) fn height_for_a_drop(&self, side: Side) -> u32 {
        let was_shot_down = self.sky.supply_shot_down[number(side)];
        if was_shot_down.is_some_and(|at| self.steps < at + REMEMBER_FOR) {
            HIGH
        } else {
            LOW
        }
    }

    /// Aircraft that have set out for men of this division take what those lack from its fullest depot. Whatever was
    /// on board of those who didn't come is lost.
    pub(crate) fn aircraft_are_loaded(&mut self, division: usize) {
        let flights = self.sky.flights.iter();
        let flights = flights.filter(|it| it.supplies == Some(division) && it.all() > 0);
        let flights: Vec<Flight> = flights.copied().collect();
        let is_flying = |id: u32| flights.iter().any(|it| it.id == id);
        let gone = self
            .convoys
            .in_the_air
            .extract_if(.., |it| !is_flying(it.0));
        let gone: Vec<_> = gone.collect();
        for (_, side, goods) in gone {
            self.convoys.books[number(side)].lost += goods;
        }
        for flight in flights {
            let is_loaded = self.convoys.in_the_air.iter().any(|it| it.0 == flight.id);
            if is_loaded || self.steps >= flight.arrives_at() {
                continue;
            }
            let goods = self.takes_for_the_air(&flight);
            self.convoys
                .in_the_air
                .push((flight.id, flight.side, goods));
        }
    }

    fn takes_for_the_air(&mut self, flight: &Flight) -> Goods {
        let lacks = self.lack_around(flight.side, flight.target.into());
        let holders = &self.holders;
        let depots = self.convoys.depots.iter_mut();
        let own = depots.filter(|it| it.side == flight.side && it.is_held(holders));
        let fullest = own.max_by(|a, b| a.goods.weight().total_cmp(&b.goods.weight()));
        let Some(depot) = fullest else {
            return Goods::default();
        };
        let there = lacks.at_most(depot.goods);
        let takes = there.times((flight.carries() / there.weight().max(1.0)).min(1.0));
        depot.goods -= takes;
        takes
    }

    /// One piece of the time in which aircraft with Supply are in the air.
    pub(crate) fn supplies_go_on(&mut self, index: usize, at: Point) {
        self.rifles_fire_at(index, at);
        let flight = self.sky.flights[index];
        if self.steps != first_piece(flight) {
            return;
        }
        let mut loads = self.convoys.in_the_air.iter();
        if let Some(load) = loads.position(|it| it.0 == flight.id) {
            let (.., goods) = self.convoys.in_the_air.remove(load);
            // Whoever fell on the way had the same on board as the others.
            let there = goods.times(flight.aircraft as f32 / flight.sent as f32);
            self.convoys.books[number(flight.side)].lost += goods.beyond(there);
            self.supplies_fall(flight, there);
        }
    }

    /// The enemies below fire everything they have at a low aircraft.
    fn rifles_fire_at(&mut self, index: usize, at: Point) {
        let flight = self.sky.flights[index];
        let below = self.receivers().into_iter();
        let below = below.filter(|it| it.side != flight.side && it.at.is_within(RIFLES_REACH, at));
        let men = below.map(|it| it.men).sum();
        let hit = rifles_hit(men, flight.height()) * flight.sees();
        for _ in 0..flight.aircraft {
            if hit > 0.0 && self.random.chance(hit) {
                self.shoots_one_down(index);
            }
        }
    }

    /// Everyone here.
    fn receivers(&self) -> Vec<Receiver> {
        let units = self.units.iter().enumerate();
        let finns = units.flat_map(|(unit, it)| {
            let platoons = it.platoons().iter().filter(|it| it.men > 0);
            platoons.map(move |it| Receiver {
                who: Who::Company(unit),
                side: Side::Finns,
                at: it.at,
                men: it.men,
            })
        });
        let groups = self.army.groups.iter().enumerate();
        let groups = groups.filter(|(_, it)| it.is_there());
        let soviets = groups.map(|(group, it)| Receiver {
            who: Who::Soviets(group),
            side: Side::Soviets,
            at: it.at,
            men: it.men,
        });
        finns.chain(soviets).collect()
    }

    /// Where the enemy has set out a mark like that of the men below, if the crew falls for it.
    fn false_mark(&mut self, flight: &Flight, receivers: &[Receiver]) -> Option<Point> {
        let target = Point::from(flight.target);
        self.sky.supply_came[number(flight.side)]?;
        let enemies = receivers.iter().filter(|it| it.side != flight.side);
        let away = |it: &&Receiver| it.at.distance(target);
        let nearest = enemies.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let is_close = nearest.at.is_within(FALSE_MARK_WITHIN, target);
        (is_close && self.random.chance(FALLS_FOR_IT)).then_some(nearest.at)
    }

    fn supplies_fall(&mut self, flight: Flight, goods: Goods) {
        let (side, receivers) = (flight.side, self.receivers());
        let because = self.why_it_flies(flight);
        let (staff, enemy) = (Self::staff_of(side), Self::staff_of(side.other()));
        let drop = What::AircraftDropSupplies(side, flight.target);
        let mut drop = self.happens(staff, drop, because);
        let mut aims_at = Point::from(flight.target);
        if let Some(at) = self.false_mark(&flight, &receivers) {
            aims_at = at;
            let what = What::FallForAFalseMark(side, at.into());
            drop = self.happens(enemy, what, [drop]);
        }
        self.sky.supply_came[number(side)] = Some(self.steps);
        let crates = (goods.weight() / A_CRATE).ceil().max(1.0);
        let each = goods.times(1.0 / crates);
        let reach = scatters(&flight);
        let (mut dropped, mut gets) = (Dropped::default(), Vec::new());
        for _ in 0..crates as usize {
            let away = reach * self.random.unit().sqrt();
            let (sin, cos) = self
                .random
                .between(0.0, 2.0 * std::f32::consts::PI)
                .sin_cos();
            let lands_at = Point {
                east: aims_at.east + away * sin,
                north: aims_at.north + away * cos,
            };
            let receiver = who_gets(&receivers, lands_at);
            let kg = each.weight();
            match receiver {
                Some(it) if it.side == side => dropped.reached += kg,
                Some(_) => dropped.taken += kg,
                None => dropped.lost += kg,
            }
            self.is_fetched(receiver, side, each);
            if let Some(it) = receiver.filter(|it| !gets.contains(&it.who)) {
                gets.push(it.who);
            }
        }
        for who in gets {
            self.supplies_are_fetched(who, drop);
        }
        if side == Side::Finns {
            let deeds = Deeds {
                dropped,
                ..Deeds::default()
            };
            self.sky.has_done(flight.id, deeds);
        }
    }

    fn supplies_are_fetched(&mut self, who: Who, because: EventId) {
        let side = match who {
            Who::Soviets(_) => Side::Soviets,
            _ => Side::Finns,
        };
        self.truck_is_unloaded(side, Some(who), 0, Some(because));
    }

    /// A crate goes to whoever gets it. Nobody can use the shells and the fuel of the other side.
    fn is_fetched(&mut self, by: Option<Receiver>, from: Side, goods: Goods) {
        let Some(by) = by else {
            self.convoys.books[number(from)].lost += goods;
            return;
        };
        let mut takes = goods;
        if by.side != from {
            takes[Good::Fuel] = 0.0;
            takes[Good::Shells] = 0.0;
            self.convoys.books[number(from)].lost += goods;
            self.convoys.books[number(by.side)].came += takes;
        }
        let stores = match by.who {
            Who::Soviets(group) => &mut self.army.groups[group].stores,
            Who::Company(unit) => &mut self.units[unit].stores,
            _ => unreachable!("only these are receivers"),
        };
        stores.goods += takes;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::select;

    use super::*;
    use crate::air::{AirForce, AirMission, is_flown_in};
    use crate::calendar::Day;
    use crate::day::NOON;
    use crate::soviets::Group;
    use crate::{Books, Land, Unit};

    fn side() -> impl Strategy<Value = Side> {
        select(vec![Side::Finns, Side::Soviets])
    }

    /// So far from a point.
    fn beside(from: Point, angle: f32, metres: f32) -> Point {
        let (sin, cos) = angle.sin_cos();
        Point {
            east: from.east + metres * sin,
            north: from.north + metres * cos,
        }
    }

    /// Nobody is here but men of this side in the middle, who are cut off and have nothing, and enemies so far away.
    fn a_pocket(
        seed: u64,
        side: Side,
        men: usize,
        (enemies, angle, away): (usize, f32, f32),
    ) -> Sector {
        let mut sector = Sector::at(Land::summa(), seed);
        let middle = Point {
            east: 3_500.0,
            north: 3_000.0,
        };
        let there = beside(middle, angle, away);
        let platoons = sector.units.iter_mut().flat_map(|it| &mut it.platoons);
        platoons.for_each(|it| it.men = 0);
        let (finns, soviets) = if side == Side::Finns {
            ((men, middle), (enemies, there))
        } else {
            ((enemies, there), (men, middle))
        };
        let platoon = &mut sector.units[0].platoons[0];
        (platoon.men, platoon.at) = finns;
        sector.army.groups = vec![Group::arriving(sector.land, soviets.0, 0, soviets.1)];
        sector.army.groups[0].stores.goods = Goods::default();
        sector
            .units
            .iter_mut()
            .for_each(|it| it.stores.goods = Goods::default());
        sector.steps = NOON;
        match side {
            Side::Finns => sector.convoys.cut_off[0] = Some(crate::convoys::CutOff { by: None }),
            Side::Soviets => sector.army.groups[0].holds_out(NOON),
        }
        let depots = sector.convoys.depots.iter_mut();
        depots.for_each(|it| it.goods = Goods::kept_by(5_000, 0));
        sector
    }

    fn flight(side: Side, sector: &Sector, aircraft: usize, height: u32, chance: u32) -> Flight {
        let at = match side {
            Side::Finns => sector.units[0].command_post(),
            Side::Soviets => sector.army.groups[0].at,
        };
        let its = Flight::on_its_way(side, AirMission::SupplyDrop, at.into());
        Flight {
            aircraft,
            sent: aircraft,
            height,
            chance,
            supplies: Some(0),
            leaves_at: sector.steps,
            ..its
        }
    }

    /// It is loaded, and so many of its aircraft get to the place.
    fn flies(sector: &mut Sector, flight: Flight, come: usize) {
        sector.sky.flights = vec![flight];
        sector.aircraft_are_loaded(0);
        sector.sky.flights[0].aircraft = come;
        sector.steps = first_piece(flight);
        let target = flight.target.into();
        sector.supplies_go_on(0, target);
    }

    fn balance(books: Books) -> [f64; Good::ALL.len()] {
        Good::ALL.map(|it| books.came[it] - books.there[it] - books.used[it] - books.lost[it])
    }

    fn has(sector: &Sector, side: Side) -> f32 {
        match side {
            Side::Finns => sector
                .units
                .iter()
                .map(|it: &Unit| it.stores.goods.weight())
                .sum(),
            Side::Soviets => sector
                .army
                .groups
                .iter()
                .map(|it| it.stores.goods.weight())
                .sum(),
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// Whatever is dropped comes from a depot, and ends with those below, with the enemy or nowhere. Nobody carries
        /// more than there is room for or than is lacked, and what was on board of whoever fell is lost.
        #[test]
        fn what_is_dropped_stays_in_the_books(
            seed: u64, side in side(), men in 1..120_usize, enemies in (0..120_usize, 0.0..6.0_f32, 0.0..3_000.0_f32),
            (aircraft, falls) in (1..6_usize, 0..6_usize), low: bool, chance in 30..=100_u32, came_before: bool,
        ) {
            let mut sector = a_pocket(seed, side, men, enemies);
            sector.sky.supply_came = [came_before.then_some(0); 2];
            let flight = flight(side, &sector, aircraft, if low { LOW } else { HIGH }, chance);
            let sides = [side, side.other()];
            let depots = |it: &Sector| -> f32 {
                let all = it.convoys.depots.iter().filter(|it| it.side == side);
                all.map(|it| it.goods.weight()).sum()
            };
            let (before, full) = (sides.map(|it| balance(sector.books(it))), depots(&sector));
            let lacks = sector.lack_around(side, flight.target.into()).weight();
            flies(&mut sector, flight, aircraft.saturating_sub(falls));
            for (side, before) in sides.into_iter().zip(before) {
                for (now, before) in balance(sector.books(side)).into_iter().zip(before) {
                    prop_assert!((now - before).abs() < 1.0);
                }
            }
            let carried = full - depots(&sector);
            prop_assert!(carried <= flight.carries().min(lacks) + 1.0);
            prop_assert!(has(&sector, side) + has(&sector, side.other()) <= carried + 1.0);
            prop_assert!(falls < aircraft || has(&sector, side) == 0.0);
        }

        /// With the same luck, no less gets to those below if the crew flies lower or sees better, or if there are more
        /// of them on more ground.
        #[test]
        fn low_flights_to_large_pockets_in_clear_weather_lose_the_least(
            seed: u64, side in side(), men in (1..120_usize, 0..600_usize), heights in prop::array::uniform2(50..1_500_u32),
            chances in prop::array::uniform2(30..=100_u32),
        ) {
            let reached = |men: usize, height: u32, chance: u32| {
                let mut sector = a_pocket(seed, side, men, (0, 0.0, 0.0));
                let flight = flight(side, &sector, 1, height, chance);
                let goods = Goods::kept_by(200, 0);
                sector.supplies_fall(flight, goods);
                has(&sector, side)
            };
            let [low, high] = [heights[0].min(heights[1]), heights[0].max(heights[1])];
            let [worse, better] = [chances[0].min(chances[1]), chances[0].max(chances[1])];
            let least = reached(men.0, high, worse);
            prop_assert!(least <= reached(men.0, low, worse) + 0.1);
            prop_assert!(least <= reached(men.0, high, better) + 0.1);
            prop_assert!(least <= reached(men.0 + men.1, high, worse) + 0.1);
        }

        /// Crates go to whoever holds the ground where they land, or else to the closest ones, if they aren't too far.
        #[test]
        fn crates_go_to_whoever_is_closest(
            all in prop::collection::vec((side(), 0..4_000_i16, 0..4_000_i16, 1..3_000_usize), 0..6),
            at in (0..4_000_i16, 0..4_000_i16),
        ) {
            let point = |east: i16, north: i16| Point { east: f32::from(east), north: f32::from(north) };
            let receivers = all.into_iter().enumerate().map(|(index, (side, east, north, men))| {
                Receiver { who: Who::Soviets(index), side, at: point(east, north), men }
            });
            let (receivers, at) = (receivers.collect::<Vec<_>>(), point(at.0, at.1));
            let away = |it: &Receiver| (it.at.distance(at) - holds_within(it.men)).max(0.0);
            match who_gets(&receivers, at) {
                Some(it) => {
                    prop_assert!(away(&it) <= FETCHES_WITHIN);
                    prop_assert!(receivers.iter().all(|other| away(other) >= away(&it)));
                }
                None => prop_assert!(receivers.iter().all(|it| away(it) > FETCHES_WITHIN)),
            }
        }

        /// More men below are more dangerous, and a greater height is safer. Without anyone below it is safe.
        #[test]
        fn rifles_hit_low_aircraft(
            men in (0..5_000_usize, 1..5_000_usize), height in (0.0..1_000.0_f32, 1.0..1_000.0_f32),
        ) {
            let hit = rifles_hit(men.0, height.0);
            prop_assert!((0.0..1.0).contains(&hit));
            prop_assert_eq!(hit > 0.0, men.0 > 0 && height.0 < RIFLES_REACH);
            prop_assert!(hit <= rifles_hit(men.0 + men.1, height.0));
            prop_assert!(hit >= rifles_hit(men.0, height.0 + height.1));
        }

        /// As many aircraft as the surrounded men need set out, if so many have come to the front by then, and nobody
        /// flies in the dark or a storm. Nobody is sent while others are on their way, or has more than is there.
        #[test]
        fn the_soviets_send_what_they_have_to_their_surrounded_men(
            seed: u64, men in 1..5_000_usize, day in 0..105_u64, hour in 0..24_u64,
        ) {
            let mut sector = a_pocket(seed, Side::Soviets, men, (0, 0.0, 0.0));
            sector.steps = day * DAY + hour * DAY / 24;
            let now = sector.steps;
            let mut force = AirForce::new(seed);
            for _ in 0..2 {
                force.soviets_drop_supplies(now, &[&mut sector]);
            }
            let sent = force.soviet_supply_flights();
            let (come, load) = AirForce::soviet_supply_aircraft(Day::at(now));
            let wanted = sector.wants_from_the_air(Side::Soviets);
            let needs = wanted.map_or(0, |(_, kg)| (kg / load).ceil() as usize);
            prop_assert!(sent.len() <= 1);
            if let Some(flight) = sent.first() {
                prop_assert_eq!(flight.aircraft, needs.min(come));
                prop_assert!(is_flown_in(sector.land, flight.target, flight.arrives_at()));
            } else {
                let at = sector.army.groups[0].at.into();
                let then = force.would_drop_at(at, now);
                prop_assert!(needs.min(come) == 0 || !is_flown_in(sector.land, at, then));
            }
        }

        /// Only those whom nothing else can reach get Supply from the air, and only if they lack enough of it.
        #[test]
        fn only_men_who_are_cut_off_want_drops(
            seed: u64, side in side(), men in 1..120_usize, has in 0..=100_u8, is_cut_off: bool,
        ) {
            let mut sector = a_pocket(seed, side, men, (0, 0.0, 0.0));
            let keeps = Goods::kept_by(men, 0);
            let goods = keeps.times(f32::from(has) / 100.0);
            sector.units[0].stores.goods = goods;
            sector.army.groups[0].stores.goods = goods;
            if !is_cut_off {
                sector.convoys.cut_off[0] = None;
                sector.army.groups[0].surrounded_since = None;
            }
            let lacks = keeps.beyond(goods).weight();
            let wants = sector.wants_from_the_air(side);
            prop_assert_eq!(wants.is_some(), is_cut_off && lacks >= WORTH_A_FLIGHT);
            prop_assert!(wants.is_none_or(|(_, kg)| (kg - lacks).abs() < 1.0));
            prop_assert!(sector.wants_from_the_air(side.other()).is_none());
        }

        /// A crew falls for a false mark only if enemies are close who have seen a drop here before.
        #[test]
        fn false_marks_need_enemies_who_have_seen_a_drop(
            seed: u64, side in side(), enemies in (0..120_usize, 0.0..6.0_f32, 0.0..4_000.0_f32), came_before: bool,
        ) {
            let mut sector = a_pocket(seed, side, 60, enemies);
            sector.sky.supply_came = [came_before.then_some(0); 2];
            let flight = flight(side, &sector, 1, LOW, 100);
            let receivers = sector.receivers();
            let can = came_before && receivers.iter().any(|it| {
                it.side != side && it.at.is_within(FALSE_MARK_WITHIN, flight.target.into())
            });
            let fall = (0..200).filter(|_| sector.false_mark(&flight, &receivers).is_some()).count();
            prop_assert_eq!(fall > 0, can);
            prop_assert!(fall < 200);
        }

        /// Crews stay high after one of them was shot down, and dare to go low again later.
        #[test]
        fn crews_stay_high_where_one_was_shot_down(seed: u64, side in side(), days in 0..8_u64) {
            let mut sector = a_pocket(seed, side, 60, (0, 0.0, 0.0));
            let low = sector.height_for_a_drop(side);
            sector.sky.flights = vec![flight(side, &sector, 2, low, 100)];
            sector.shoots_one_down(0);
            prop_assert!(sector.height_for_a_drop(side) > low);
            prop_assert_eq!(sector.height_for_a_drop(side.other()), low);
            sector.steps += days * DAY;
            prop_assert_eq!(sector.height_for_a_drop(side) > low, days * DAY < REMEMBER_FOR);
        }
    }
}
