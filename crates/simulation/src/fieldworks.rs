//! What men make of the ground during the War: trenches that they dig, concrete bunkers that they build, and
//! houses that burn down.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::day::{DAY, HOUR};
use crate::dispatches::STAFF_TAKES;
use crate::ground::Works;
use crate::sector::{PART_OF_A_TRENCH, Sector};
use crate::terrain::{Point, along};
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::Unit;
use crate::{Ground, Land, Place, Side, Site};

/// A platoon or a group that stays has dug a trench after this long.
pub(crate) const TRENCH_TAKES: u64 = 3 * DAY;
/// Its trench is this long to each side of the middle, in metres. Whoever stands this close is in it.
const TRENCH_REACHES: f32 = 58.0;
const IN_IT: f32 = 30.0;
/// Half of its width, for someone who is fought man by man.
const HALF_ITS_WIDTH: f32 = 1.75;
/// Before the War, Finland built two or three concrete bunkers a year.
const BUNKER_TAKES: u64 = 146 * DAY;
/// A company this close to a building site works there, in metres.
const BUILDS_WITHIN: f32 = 500.0;
/// Houses burn square by square, this wide, in metres.
const SQUARE: i32 = 48;
/// A burning house burns down within this time.
const BURNS_FOR: u64 = 3 * HOUR;
/// Chance that a square with houses begins to burn under one shelling.
const CATCHES_FIRE: f32 = 0.4;
/// Houses this close to each other belong to one village, in metres.
const NEXT_HOUSES: f32 = 200.0;
/// Men who are ordered to burn a village set fire to every house this close to it, if they are this close
/// themselves.
const BURNS_WITHIN: f32 = 400.0;
const LIGHT_IT_WITHIN: f32 = 800.0;
/// Nobody burns a village later than this after the Order.
const STILL_BURNS_IT: u64 = DAY;

/// A trench that was dug in the field, from one end to the other.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dug {
    /// Whose men have dug it.
    pub by: Side,
    pub from: Point,
    pub to: Point,
}

impl Dug {
    fn away(&self, at: Point) -> f32 {
        along(&[self.from, self.to], at).1
    }

    /// Which of two comes first where they are kept.
    fn order(&self, other: &Self) -> Ordering {
        let all = |it: &Self| {
            [
                f32::from(it.by == Side::Finns),
                it.from.east,
                it.from.north,
                it.to.east,
                it.to.north,
            ]
        };
        let pairs = all(self).into_iter().zip(all(other));
        let order = pairs.map(|(one, other)| one.total_cmp(&other));
        order.fold(Ordering::Equal, Ordering::then)
    }
}

/// A square of a village that burns or has burnt down, by its number, and since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Fire {
    square: (i32, i32),
    since: u64,
}

fn square_at(at: Point) -> (i32, i32) {
    let square = |metres: f32| (metres / SQUARE as f32).floor() as i32;
    (square(at.east), square(at.north))
}

fn middle_of((east, north): (i32, i32)) -> Point {
    let middle = |square: i32| (square as f32 + 0.5) * SQUARE as f32;
    Point {
        east: middle(east),
        north: middle(north),
    }
}

fn has_houses(land: Land, (east, north): (i32, i32)) -> bool {
    let corner = Place {
        east: east * SQUARE,
        north: north * SQUARE,
    };
    !land.ground.houses(corner, SQUARE).is_empty()
}

/// How far the houses of the village or town around this place reach from it, in metres, if there are any.
pub(crate) fn village_around(land: Land, at: Point) -> Option<f32> {
    const REACHES: f32 = 2_000.0;
    let begins = squares_within(at, NEXT_HOUSES).filter(|it| has_houses(land, *it));
    let mut waiting: Vec<(i32, i32)> = begins.collect();
    let mut all: BTreeSet<(i32, i32)> = waiting.iter().copied().collect();
    while let Some(square) = waiting.pop() {
        for next in squares_within(middle_of(square), NEXT_HOUSES) {
            let is_one = middle_of(next).distance(at) <= REACHES && has_houses(land, next);
            if is_one && all.insert(next) {
                waiting.push(next);
            }
        }
    }
    let away = all.iter().map(|it| middle_of(*it).distance(at));
    let furthest = away.reduce(f32::max)?;
    Some(furthest + SQUARE as f32)
}

/// A concrete bunker that is being built, and how much work is left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Building {
    at: Point,
    left: u64,
}

/// Everything that men have changed in a Sector.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fieldworks {
    /// In their own order, so that those of many days are found at once.
    trenches: Vec<Dug>,
    /// In the order of their squares.
    fires: Vec<Fire>,
    buildings: Vec<Building>,
    /// Bunkers that have been built since the War began.
    bunkers: Vec<Point>,
    /// Villages that someone shall burn, and from when on.
    to_burn: Vec<(Place, u64)>,
}

impl Fieldworks {
    pub fn trenches(&self) -> &[Dug] {
        &self.trenches
    }

    /// Whether someone here is in a trench that was dug during the War.
    pub(crate) fn is_trench(&self, at: Point) -> bool {
        // Only those that begin close enough in the east or in the west, because there are thousands of them.
        const FAR: f32 = 2.0 * TRENCH_REACHES + IN_IT + 1.0;
        [false, true].into_iter().any(|by_finns| {
            let begins_west_of = |east: f32| {
                let place = |it: &Dug| (it.by == Side::Finns, it.from.east);
                self.trenches
                    .partition_point(|it| place(it) < (by_finns, east))
            };
            let near = begins_west_of(at.east - FAR)..begins_west_of(at.east + FAR);
            self.trenches[near].iter().any(|it| it.away(at) <= IN_IT)
        })
    }

    /// Whether the houses here burn or have burnt.
    pub fn is_burnt(&self, at: Point) -> bool {
        self.since(square_at(at)).is_ok()
    }

    /// Whether there are houses here that keep the cold out.
    pub(crate) fn keeps_warm(&self, land: Land, at: Point) -> bool {
        let is_in_a_village = land.ground.ground(at) == Ground::Village;
        is_in_a_village && !self.is_burnt(at) && has_houses(land, square_at(at))
    }

    fn since(&self, square: (i32, i32)) -> Result<usize, usize> {
        self.fires.binary_search_by_key(&square, |it| it.square)
    }

    /// The middle of every square that has burnt down or burns, and whether it still does now.
    pub fn fires(&self, now: u64) -> impl Iterator<Item = (Point, bool)> {
        let all = self.fires.iter();
        all.map(move |it| (middle_of(it.square), now < it.since + BURNS_FOR))
    }

    /// How wide each of them is, in metres.
    pub const FIRE_WIDTH: i32 = SQUARE;

    /// The bunkers that are being built here, and how much of each is done, from 0 to 1.
    pub fn buildings(&self) -> impl Iterator<Item = (Point, f32)> {
        let done = |left: u64| 1.0 - left as f32 / BUNKER_TAKES as f32;
        self.buildings.iter().map(move |it| (it.at, done(it.left)))
    }

    pub(crate) fn bunkers_built_at(&self, line: Point) -> usize {
        let near = |at: &&Point| at.distance(line) < PART_OF_A_TRENCH;
        self.bunkers.iter().filter(near).count()
    }

    fn digs(&mut self, by: Side, land: Land, at: Point) {
        let (sin, cos) = land.faces().sin_cos();
        let end = |along: f32| Point {
            east: at.east + cos * along,
            north: at.north - sin * along,
        };
        self.has_trench(Dug {
            by,
            from: end(-TRENCH_REACHES),
            to: end(TRENCH_REACHES),
        });
    }

    /// There is this trench from now on, if there wasn't yet.
    fn has_trench(&mut self, trench: Dug) {
        if let Err(place) = self.trenches.binary_search_by(|it| it.order(&trench)) {
            self.trenches.insert(place, trench);
        }
    }

    /// The houses in this square begin to burn. Returns whether there are any that don't yet.
    fn catches_fire(&mut self, land: Land, square: (i32, i32), now: u64) -> bool {
        let Err(place) = self.since(square) else {
            return false;
        };
        let burns = has_houses(land, square);
        if burns {
            self.fires.insert(place, Fire { square, since: now });
        }
        burns
    }

    /// What others have changed on the same ground, which is here too from now on.
    pub(crate) fn hears_of(&mut self, other: &Self) {
        for fire in &other.fires {
            if let Err(place) = self.since(fire.square) {
                self.fires.insert(place, *fire);
            }
        }
        for trench in &other.trenches {
            self.has_trench(*trench);
        }
    }

    /// Whether the same has been dug and burnt here.
    pub(crate) fn is_as(&self, other: &Self) -> bool {
        self.trenches == other.trenches && self.fires == other.fires
    }

    /// How much there is, which only ever grows.
    pub(crate) fn count(&self) -> usize {
        self.fires.len() + self.trenches.len()
    }

    /// What of this is on this ground, for those who fight there man by man.
    pub(crate) fn are_on(&self, site: &Site, works: &mut Works) {
        const FAR: f32 = 400.0;
        let here = site.line();
        let near = self.trenches.iter().filter(|it| it.away(here) <= FAR);
        works.dug = near.map(|it| [it.from, it.to]).collect();
        let fires = self.fires.iter().map(|it| middle_of(it.square));
        works.burnt = fires.filter(|it| it.distance(here) <= FAR).collect();
    }
}

impl Works {
    pub(crate) fn is_in_a_dug_trench(&self, at: Point) -> bool {
        let mut all = self.dug.iter();
        all.any(|ends| along(ends, at).1 <= HALF_ITS_WIDTH)
    }

    /// Whether only ruins are left of the houses here.
    pub(crate) fn is_burnt(&self, at: Point) -> bool {
        !self.burnt.is_empty() && self.burnt.contains(&middle_of(square_at(at)))
    }
}

fn squares_within(at: Point, within: f32) -> impl Iterator<Item = (i32, i32)> {
    let corner = |by: f32| {
        square_at(Point {
            east: at.east + by,
            north: at.north + by,
        })
    };
    let ((west, south), (east, north)) = (corner(-within), corner(within));
    let all = (west..=east).flat_map(move |it| (south..=north).map(move |other| (it, other)));
    all.filter(move |square| middle_of(*square).distance(at) <= within)
}

impl Sector {
    pub fn fieldworks(&self) -> &Fieldworks {
        &self.fieldworks
    }

    /// Everyone finds what is around them, and whoever has stayed for long enough has a new trench.
    pub(crate) fn fieldworks_go_on(&mut self) {
        let works = &mut self.fieldworks;
        let land = self.land;
        let mut new = Vec::new();
        for (number, unit) in self.units.iter_mut().enumerate() {
            for (index, platoon) in unit.platoons.iter_mut().enumerate() {
                let digs = platoon.men > 0 && platoon.digging.has_a_trench();
                if digs && !land.ground.is_entrenched(platoon.at) && !works.is_trench(platoon.at) {
                    works.digs(Side::Finns, land, platoon.at);
                    new.push((Who::Platoon(number, index), platoon.at));
                }
                let (at, digging) = (platoon.at, &mut platoon.digging);
                digging.finds(works.is_trench(at), works.is_burnt(at));
            }
        }
        for (number, group) in self.army.groups.iter_mut().enumerate() {
            let digs = group.is_there() && group.digging.has_a_trench();
            if digs && !land.ground.is_entrenched(group.at) && !works.is_trench(group.at) {
                works.digs(Side::Soviets, land, group.at);
                new.push((Who::Soviets(number), group.at));
            }
            let (at, digging) = (group.at, &mut group.digging);
            digging.finds(works.is_trench(at), works.is_burnt(at));
        }
        for (who, at) in new {
            let because = self.trace.why(Thing::Post(who));
            self.happens(who, What::DigsATrench(at.into()), because);
        }
        self.villages_are_burnt();
        self.bunkers_are_built();
    }

    /// Shells land among houses here, and some catch fire. Returns whether any did.
    pub(crate) fn shells_set_fire_to(&mut self, at: Point, within: f32, because: EventId) -> bool {
        self.sets_fire_to(at, within, CATCHES_FIRE, because)
    }

    /// Which part of the houses around this place has burnt or burns, if there are any.
    pub(crate) fn burnt_within(&self, at: Point, within: f32) -> Option<f32> {
        let houses = squares_within(at, within).filter(|it| has_houses(self.land, *it));
        let (mut all, mut burnt) = (0, 0);
        for square in houses {
            all += 1;
            burnt += usize::from(self.fieldworks.since(square).is_ok());
        }
        (all > 0).then(|| burnt as f32 / all as f32)
    }

    /// The same for anything that sets this part of them on fire.
    pub(crate) fn sets_fire_to(
        &mut self,
        at: Point,
        within: f32,
        part: f32,
        because: EventId,
    ) -> bool {
        let (land, now) = (self.land, self.steps);
        let is_there = |square: &(i32, i32)| has_houses(land, *square);
        let squares: Vec<_> = squares_within(at, within).filter(is_there).collect();
        let mut burns = false;
        for square in squares {
            if self.random.chance(part) {
                burns |= self.fieldworks.catches_fire(land, square, now);
            }
        }
        if burns {
            self.happens(Who::General, What::HousesBurn(at.into()), [because]);
        }
        burns
    }

    /// The general orders whoever is there to burn a village, so that the enemy finds no houses.
    pub(crate) fn orders_to_burn(&mut self, at: Place) {
        let takes = self.random.pick(STAFF_TAKES);
        // The same Order twice burns nothing twice.
        if !self.villages_to_burn().any(|known| known == at) {
            self.fieldworks.to_burn.push((at, self.steps + takes));
        }
        let id = self.decides(Who::General, What::OrdersToBurn(at));
        self.trace.is_because(Thing::Fire, [id]);
    }

    /// The villages that shall be burnt.
    pub fn villages_to_burn(&self) -> impl Iterator<Item = Place> {
        self.fieldworks.to_burn.iter().map(|(at, _)| *at)
    }

    fn villages_are_burnt(&mut self) {
        let (land, now) = (self.land, self.steps);
        let mut waiting = std::mem::take(&mut self.fieldworks.to_burn);
        waiting.retain(|(place, from)| {
            let at = Point::from(*place);
            let mut platoons = self.units.iter().flat_map(Unit::platoons);
            let is_there = platoons.any(|it| {
                it.men > 0
                    && !it.flees
                    && !it.is_fighting()
                    && it.at.distance(at) <= LIGHT_IT_WITHIN
            });
            if now < *from || !is_there {
                return now < from + STILL_BURNS_IT;
            }
            let mut burns = false;
            for square in squares_within(at, BURNS_WITHIN) {
                burns |= self.fieldworks.catches_fire(land, square, now);
            }
            if burns {
                let because = self.trace.why(Thing::Fire);
                self.happens(Who::General, What::HousesBurn(*place), because);
            }
            false
        });
        self.fieldworks.to_burn = waiting;
    }

    /// Whether a bunker can be built in one of the Finns' trenches here.
    pub fn can_build_a_bunker_at(&self, place: Place) -> bool {
        self.building_site(place).is_some()
    }

    fn building_site(&self, place: Place) -> Option<Point> {
        let parts = self.land.ground.own_strongpoints().map(|it| it.at);
        let away = |at: &Point| at.distance(place.into());
        let nearest = parts.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let is_new = |at: &Point| self.fieldworks.buildings.iter().all(|it| it.at != *at);
        let has_room = self.bunkers_lost_at(nearest) > 0;
        (away(&nearest) <= BUILDS_WITHIN && has_room && is_new(&nearest)).then_some(nearest)
    }

    pub(crate) fn begins_a_bunker(&mut self, place: Place) {
        let Some(at) = self.building_site(place) else {
            return;
        };
        self.fieldworks.buildings.push(Building {
            at,
            left: BUNKER_TAKES,
        });
        self.decides(Who::General, What::OrdersABunker(at.into()));
    }

    /// Whoever holds the trench works on its bunkers, as long as nobody attacks.
    fn bunkers_are_built(&mut self) {
        let platoons = || self.units.iter().flat_map(Unit::platoons);
        let is_worked_on = |at: Point| {
            let near = || platoons().filter(|it| it.men > 0 && it.at.distance(at) <= BUILDS_WITHIN);
            near().next().is_some() && !near().any(|it| it.is_fighting())
        };
        let works = &self.fieldworks.buildings;
        let goes_on: Vec<bool> = works.iter().map(|it| is_worked_on(it.at)).collect();
        for (building, goes_on) in self.fieldworks.buildings.iter_mut().zip(goes_on) {
            if goes_on {
                building.left = building.left.saturating_sub(crate::sector::LOOKS_EVERY);
            }
        }
        let done = self.fieldworks.buildings.extract_if(.., |it| it.left == 0);
        let done: Vec<Point> = done.map(|it| it.at).collect();
        for at in done {
            self.fieldworks.bunkers.push(at);
            let because = self.trace.why(Thing::Day);
            self.happens(Who::General, What::BunkerIsBuilt(at.into()), because);
        }
    }

    /// The villages that the Finns leave to the enemy when their line is that of this land from now on.
    pub(crate) fn villages_before(&self, land: Land) -> Vec<Place> {
        let points = self.holders().filter(|(point, holder)| {
            let at = Point::from(point.place);
            let has_houses = matches!(self.land.ground.exactly(at), Ground::Village);
            *holder == Side::Finns && has_houses && !land.is_behind_the_line(at)
        });
        let places = points.map(|(point, _)| point.place);
        places
            .filter(|at| !self.fieldworks.is_burnt((*at).into()))
            .filter(|at| self.villages_to_burn().all(|known| known != *at))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::Group;
    use crate::supply::{Good, Stores};

    /// Squares with houses, all over the Isthmus.
    static HOUSES: LazyLock<Vec<(Land, Place)>> = LazyLock::new(|| {
        let lands = Land::on_the_first_day().iter();
        let all = lands.flat_map(|land| land.points.iter().map(move |it| (*land, it.place)));
        let near = |(land, place): &(Land, Place)| {
            squares_within((*place).into(), 200.0).any(|square| has_houses(*land, square))
        };
        all.filter(near).collect()
    });

    fn a_village() -> impl Strategy<Value = (Land, Place)> {
        prop::sample::select(HOUSES.clone())
    }

    /// Somewhere with bunkers. Much of the long border has none.
    fn a_fortified_land() -> impl Strategy<Value = Land> {
        let lands = Land::on_the_first_day().iter().copied();
        prop::sample::select(
            lands
                .filter(|it| it.ground.own_strongpoints().next().is_some())
                .collect::<Vec<_>>(),
        )
    }

    /// Everyone else is far away from this place.
    fn only_one_platoon_at(land: Land, at: Point, seed: u64) -> Sector {
        let mut sector = Sector::at(land, seed);
        let nowhere = Point {
            east: 1.0,
            north: 1.0,
        };
        for unit in &mut sector.units {
            for platoon in &mut unit.platoons {
                platoon.at = nowhere;
            }
        }
        for group in &mut sector.army.groups {
            group.at = nowhere;
        }
        sector.units[0].platoons[0].at = at;
        sector
    }

    fn fires(sector: &Sector) -> Vec<(i32, i32)> {
        sector.fieldworks.fires.iter().map(|it| it.square).collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Only whoever stays for long enough has a trench, and everyone who comes there later has it too.
        #[test]
        fn a_trench_is_dug_where_men_stay(
            seed: u64, (land, place) in a_village(), stayed in 0..2 * TRENCH_TAKES, away in 0..200_u8,
        ) {
            let at = Point::from(place);
            let mut sector = only_one_platoon_at(land, at, seed);
            let digging = &mut sector.units[0].platoons[0].digging;
            digging.goes_on(false, 0);
            digging.goes_on(true, stayed);
            sector.fieldworks_go_on();
            let dug = sector.fieldworks.trenches().iter().any(|it| it.by == Side::Finns);
            prop_assert_eq!(dug, stayed >= TRENCH_TAKES && !land.ground.is_entrenched(at));
            let known = sector.fieldworks.trenches().len();
            sector.fieldworks_go_on();
            prop_assert_eq!(sector.fieldworks.trenches().len(), known, "nobody digs it twice");
            let beside = Point { east: at.east, north: at.north + f32::from(away) };
            if dug && f32::from(away) <= IN_IT / 2.0 {
                prop_assert!(sector.fieldworks.is_trench(beside));
            }
            if f32::from(away) > TRENCH_REACHES + IN_IT {
                prop_assert!(!sector.fieldworks.is_trench(beside));
            }
        }

        /// Shells burn houses close to where they land. What has burnt never stands again.
        #[test]
        fn shells_burn_only_the_houses_around(
            seed: u64, shots in prop::collection::vec((a_village(), 0..300_u16), 1..6),
        ) {
            let land = shots[0].0.0;
            let mut sector = Sector::at(land, seed);
            for ((_, place), within) in shots {
                let before = fires(&sector);
                let because = sector.trace.why(Thing::Day)[0];
                sector.shells_set_fire_to(place.into(), f32::from(within), because);
                let after = fires(&sector);
                prop_assert!(before.iter().all(|it| after.contains(it)));
                for square in after.iter().filter(|it| !before.contains(it)) {
                    prop_assert!(has_houses(land, *square));
                    prop_assert!(middle_of(*square).distance(place.into()) <= f32::from(within));
                }
                sector.steps += HOUR;
            }
            let burning = |now: u64| sector.fieldworks.fires(now).filter(|(_, burns)| *burns).count();
            let mut left = burning(sector.steps);
            for hours in 1..=BURNS_FOR / HOUR {
                let now = burning(sector.steps + hours * HOUR);
                prop_assert!(now <= left);
                left = now;
            }
            prop_assert_eq!(left, 0);
            for square in fires(&sector) {
                prop_assert!(sector.fieldworks.is_burnt(middle_of(square)));
            }
        }

        #[test]
        fn men_keep_warm_in_houses_until_they_burn(
            seed: u64, (land, place) in a_village(), away in 1..300_u16,
        ) {
            let ground = &land.ground;
            let mut squares = squares_within(place.into(), 200.0).map(middle_of);
            let Some(house) = squares.find(|at| {
                ground.ground(*at) == Ground::Village && has_houses(land, square_at(*at))
            }) else {
                return Err(TestCaseError::reject("no house there"));
            };
            let outside = (0..40).map(|it| Point { east: house.east + f32::from(away + it * 50), ..house });
            let outside = outside.into_iter().find(|at| ground.ground(*at) != Ground::Village);
            prop_assume!(outside.is_some());
            let mut sector = Sector::at(land, seed);
            sector.steps = 1;
            sector.army.groups = vec![Group::arriving(land, 100, 0, house)];
            let burns = |sector: &mut Sector, at: Point| {
                let group = &mut sector.army.groups[0];
                group.at = at;
                group.stores = Stores::full(group.men, group.tanks);
                let had = group.stores.goods[Good::Winter];
                sector.everyone_lives_on_what_they_have();
                had - sector.army.groups[0].stores.goods[Good::Winter]
            };
            let (inside, out) = (burns(&mut sector, house), burns(&mut sector, outside.unwrap()));
            prop_assert!(inside < out);
            let because = sector.trace.why(Thing::Day)[0];
            while !sector.fieldworks.is_burnt(house) {
                sector.shells_set_fire_to(house, 1.0, because);
            }
            prop_assert_eq!(burns(&mut sector, house), out);
        }

        /// An Order to burn a village is carried out by men who are there, and by nobody else.
        #[test]
        fn a_village_burns_on_orders_only_if_men_are_there(
            seed: u64, (land, place) in a_village(), away in 0..2_000_u16, men in 0..2_usize,
            orders in 1..4_usize,
        ) {
            let at = Point { east: f32::from(away) + place.east as f32, north: place.north as f32 };
            let mut sector = only_one_platoon_at(land, at, seed);
            sector.units[0].platoons[0].men *= men;
            (0..orders).for_each(|_| sector.orders_to_burn(place));
            prop_assert_eq!(sector.villages_to_burn().collect::<Vec<_>>(), vec![place]);
            sector.fieldworks_go_on();
            prop_assert!(fires(&sector).is_empty(), "the Order takes its time");
            sector.steps += *STAFF_TAKES.end();
            sector.fieldworks_go_on();
            let can = men > 0 && f32::from(away) <= LIGHT_IT_WITHIN;
            prop_assert_eq!(!fires(&sector).is_empty(), can);
            prop_assert_eq!(sector.villages_to_burn().count(), usize::from(!can));
            sector.steps += STILL_BURNS_IT;
            sector.fieldworks_go_on();
            prop_assert_eq!(sector.villages_to_burn().count(), 0, "the Order is not carried out later");
        }

        /// Whoever is in any of the trenches is found, however many there are and whoever has dug them.
        #[test]
        fn every_trench_is_found_among_many(
            dug in prop::collection::vec((any::<bool>(), 0..8_usize, 0..2_000_u16, 0..2_000_u16), 0..60),
            (east, north) in (0..2_000_u16, 0..2_000_u16),
        ) {
            let at = |east: u16, north: u16| Point { east: east.into(), north: north.into() };
            let mut works = Fieldworks::default();
            for (by_finns, land, east, north) in dug {
                let by = if by_finns { Side::Finns } else { Side::Soviets };
                works.digs(by, Land::on_the_first_day()[land % Land::on_the_first_day().len()], at(east, north));
                prop_assert!(works.is_trench(at(east, north)));
            }
            let here = at(east, north);
            let is_one = works.trenches.iter().any(|it| it.away(here) <= IN_IT);
            prop_assert_eq!(works.is_trench(here), is_one);
        }

        /// Neighbours who tell each other what they know end up knowing the same, whoever tells first.
        #[test]
        fn neighbours_agree_on_what_has_changed(
            seed: u64, here in prop::collection::vec(a_village(), 0..4),
            there in prop::collection::vec(a_village(), 0..4),
        ) {
            let changed = |all: &[(Land, Place)], since: u64| {
                let mut works = Fieldworks::default();
                for (land, place) in all {
                    works.digs(Side::Finns, *land, (*place).into());
                    for square in squares_within((*place).into(), 100.0) {
                        works.catches_fire(*land, square, since);
                    }
                }
                works
            };
            let since = seed % DAY;
            let (one, other) = (changed(&here, since), changed(&there, since));
            let (mut first, mut second) = (one.clone(), other.clone());
            first.hears_of(&other);
            second.hears_of(&one);
            prop_assert!(first.is_as(&second) && second.is_as(&first));
            for fire in one.fires.iter().chain(&other.fires) {
                prop_assert!(first.is_burnt(middle_of(fire.square)));
            }
            for trench in one.trenches.iter().chain(&other.trenches) {
                prop_assert_eq!(first.trenches.iter().filter(|it| *it == trench).count(), 1);
            }
            prop_assert!(first.trenches.iter().all(|it| one.trenches.contains(it) || other.trenches.contains(it)));
            let known = first.clone();
            first.hears_of(&second);
            prop_assert_eq!(first, known, "and hear nothing new after that");
        }

        /// A bunker is only as far as men have worked on it in peace, and then it is one more.
        #[test]
        fn a_bunker_is_built_only_while_men_work_on_it(
            land in a_fortified_land(), seed: u64, part in any::<prop::sample::Index>(), left in 1..60_u64,
            minutes in prop::collection::vec(any::<bool>(), 1..120),
        ) {
            let parts: Vec<Point> = land.ground.own_strongpoints().map(|it| it.at).collect();
            let at = *part.get(&parts);
            let mut sector = only_one_platoon_at(land, at, seed);
            prop_assert_eq!(sector.can_build_a_bunker_at(at.into()), sector.bunkers_lost_at(at) > 0);
            sector.bunkers_are_lost(at, (1, 0), None);
            let lacks = sector.bunkers_lost_at(at);
            prop_assert!(sector.can_build_a_bunker_at(at.into()));
            sector.begins_a_bunker(at.into());
            prop_assert_eq!(sector.fieldworks.buildings().count(), 1);
            sector.fieldworks.buildings[0].left = left * crate::sector::LOOKS_EVERY;
            let mut worked = 0;
            for is_there in minutes {
                let place = if is_there { at } else { Point { east: 1.0, north: 1.0 } };
                sector.units[0].platoons[0].at = place;
                sector.fieldworks_go_on();
                worked += u64::from(is_there);
                prop_assert_eq!(sector.fieldworks.bunkers.len(), usize::from(worked >= left));
            }
            let built = usize::from(worked >= left);
            prop_assert_eq!(sector.bunkers_lost_at(at), lacks - built);
        }
    }

    proptest! {
        /// Burnt houses shelter nobody, and a trench is never worse than none.
        #[test]
        fn ruins_give_no_cover_and_trenches_do((land, place) in a_village(), hours in 0..48_u64) {
            let mut stays = crate::footing::Digging::default();
            stays.goes_on(true, hours * HOUR);
            let found = |trench: bool, burnt: bool| {
                let mut digging = stays;
                digging.finds(trench, burnt);
                crate::footing::Footing::of_infantry(land, place.into(), digging)
            };
            for trench in [false, true] {
                prop_assert!(found(trench, true).hit >= found(trench, false).hit);
                prop_assert!(found(true, trench).hit <= found(false, trench).hit);
                prop_assert!(found(true, trench).shells <= found(false, trench).shells);
            }
            let is_a_village = matches!(land.ground.fought_over(place.into()), Ground::Village);
            if is_a_village && hours == 0 && !land.ground.is_entrenched(place.into()) {
                prop_assert!(found(false, true).hit > found(false, false).hit);
            }
        }
    }
}
