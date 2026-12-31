//! The War on the Isthmus on 30 November 1939: every Finnish division with its part of the main line, its
//! covering group, and the Soviets who come at it. They all share the ground of the whole Isthmus.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::front_line::FrontLine;
use crate::sector::BATTALION;
use crate::setting::{Commander, Finns, Land, Setting, Soviets};
use crate::terrain::{Point, Strongpoint, every_metres};
use crate::{Isthmus, Place, StrategicPoint, Terrain};

const FILE: &str = include_str!("../sectors/isthmus.json");

/// A division has three regiments with three battalions of three companies each.
const COMPANIES: usize = 9 * BATTALION;
/// The third company of each battalion waits this far behind the other two, in metres.
const RESERVE_BEHIND: f32 = 1_500.0;
/// How far apart the parts of the front are, as its Soviet commander thinks of it.
const PARTS_APART: f32 = 500.0;
/// Whatever is this far behind the line is behind it.
const BEHIND: f32 = 150.0;
/// Close to a road, a tank gun can stop whoever drives on it.
const BY_A_ROAD: f32 = 60.0;
/// No more Soviets than this come at one division at a time.
const FIRST_ECHELON: usize = 6_000;
/// Men on the map for every one of the first echelon, with those who bring supplies.
const FED_FOR_EACH: f32 = 1.2;
const FINNISH_LEADERS: f32 = 0.6;
const SOVIET_LEADERS: f32 = 0.3;
const FINNISH_SHELLS_A_DAY: usize = 1_200;
const FINNISH_TRUCKS: usize = 36;
const SOVIET_TRUCKS: usize = 36;

#[derive(Debug, Deserialize)]
struct War {
    first_midnight: i64,
    divisions: Vec<Division>,
}

/// One Finnish division and whoever comes at it.
#[derive(Debug, Deserialize)]
struct Division {
    name: String,
    general: Commander,
    regiments: Vec<String>,
    /// Who commands the general, from the closest to the highest.
    above: Vec<Commander>,
    rear: f32,
    headquarters: Place,
    main_line: Vec<PartOfTrench>,
    second_line: Vec<PartOfTrench>,
    tank_guns: usize,
    points: Vec<StrategicPoint>,
    covering: Option<Covering>,
    soviets: Attackers,
}

/// A piece of the line by its name, or what is of it between these metres east.
#[derive(Debug, Deserialize)]
struct PartOfTrench {
    trench: String,
    #[serde(default)]
    from_east: f32,
    #[serde(default = "to_the_end")]
    to_east: f32,
}

fn to_the_end() -> f32 {
    f32::INFINITY
}

/// Those who stand between the border and the main line, and delay the enemy there.
#[derive(Debug, Deserialize)]
struct Covering {
    name: String,
    companies: usize,
    /// Where they make a stand, one line after the other, from corner to corner.
    lines: Vec<Vec<Place>>,
    /// Where they go when they are back behind the main line.
    home: Vec<Place>,
}

#[derive(Debug, Deserialize)]
struct Attackers {
    /// Nobody, where the division is still a reserve.
    commander: Option<Commander>,
    /// The generals under them.
    divisions: Vec<Commander>,
    men: usize,
    tanks: usize,
    bases: Vec<Place>,
    shells_a_day: f32,
}

/// So many points along a line, all as far apart, and half of that from its ends.
fn evenly(line: &[Point], count: usize) -> Vec<Point> {
    evenly_where(line, count, |_| true)
}

/// The same for those parts of the line where someone can be.
fn evenly_where(line: &[Point], count: usize, can_be: impl Fn(&Point) -> bool) -> Vec<Point> {
    const FINE: f32 = 10.0;
    let fine: Vec<Point> = every_metres(line, FINE).filter(can_be).collect();
    let at = |index: usize| fine[(2 * index + 1) * fine.len() / (2 * count)];
    (0..count).map(at).collect()
}

fn points(corners: &[Place]) -> Vec<Point> {
    corners.iter().map(|at| (*at).into()).collect()
}

impl PartOfTrench {
    fn lines(&self) -> Vec<Vec<Point>> {
        let of_it = Isthmus::get().trenches_of(&self.trench);
        let is_in = |at: &Point| (self.from_east..self.to_east).contains(&at.east);
        let parts = of_it
            .into_iter()
            .map(|line| line.into_iter().filter(is_in).collect());
        let parts: Vec<Vec<Point>> = parts.collect();
        assert!(
            !parts.is_empty(),
            "there is no trench named {}",
            self.trench
        );
        parts
    }
}

impl Division {
    /// Its own trenches, those of the main line first, and how many are in the main line.
    fn trenches(&self) -> (Vec<Vec<Point>>, usize) {
        let mut all: Vec<_> = self
            .main_line
            .iter()
            .flat_map(PartOfTrench::lines)
            .collect();
        let main = all.len();
        all.extend(self.second_line.iter().flat_map(PartOfTrench::lines));
        (all, main)
    }

    fn ground(&self, trenches: &[Vec<Point>], main: usize, posts: &[Place]) -> Terrain {
        let place = |line: &Vec<Point>| line.iter().map(|at| (*at).into()).collect();
        let others = Isthmus::get().trenches().iter();
        let others = others.filter(|line| !trenches.contains(line));
        // One that is divided between two divisions is in both of them.
        let others: Vec<Vec<Place>> = others.map(place).collect();
        let towns: Vec<Place> = self.points.iter().map(|point| point.place).collect();
        let names = self
            .points
            .iter()
            .map(|point| (point.name.clone(), point.place));
        let mut ground = Terrain::default();
        ground.headquarters = self.headquarters;
        ground.names = names.collect();
        ground.trenches_of_others = others.len();
        ground.trenches = trenches.iter().map(place).chain(others).collect();
        ground.main_trenches = main;
        ground.telephones = posts.iter().chain(&towns).copied().collect();
        ground.towns = towns;
        ground.is_isthmus = true;
        ground.survey();
        ground
    }

    fn setting(self, first_midnight: i64) -> Setting {
        let (trenches, main) = self.trenches();
        let line: Vec<Point> = trenches[..main].concat();
        let parts = (length(&line) / PARTS_APART).ceil() as usize;
        let front = FrontLine {
            rear: self.rear,
            parts: evenly(&line, parts).into_iter().map(Place::from).collect(),
            crossings: Vec::new(),
            behind: BEHIND,
        };
        let (sin, cos) = self.rear.to_radians().sin_cos();
        let plain = Terrain::of_the_isthmus();
        // Two companies of each battalion in the line, and the third behind them.
        let is_dry = |at: &Point| plain.shore(*at, 0) == *at;
        let in_line = evenly_where(&line, COMPANIES / BATTALION * 2, is_dry);
        let behind = evenly(&line, COMPANIES / BATTALION).into_iter().map(|at| {
            let there = Point {
                east: at.east + sin * RESERVE_BEHIND,
                north: at.north + cos * RESERVE_BEHIND,
            };
            Place::from(plain.shore(there, 0))
        });
        let behind: Vec<Place> = behind.collect();
        let in_line: Vec<Place> = in_line.into_iter().map(Place::from).collect();
        let companies = in_line
            .chunks(2)
            .zip(&behind)
            .flat_map(|(two, third)| [two[0], two[1], *third]);
        let mut companies: Vec<Place> = companies.collect();
        let posts: Vec<Place> = in_line.iter().chain(&behind).copied().collect();
        let mut ground = self.ground(&trenches, main, &posts);
        ground.main_guns = by_the_roads(ground.main_line(), self.tank_guns);
        let stands = self.covering.as_ref().map_or_else(Vec::new, |covering| {
            covering.stands(|at| plain.shore(at, 0).into())
        });
        assert_eq!(companies.len(), COMPANIES);
        // Someone who begins in a covering group is in the war from its first morning.
        let player = if stands.is_empty() { 0 } else { COMPANIES };
        companies.extend(stands.iter().map(|stands| stands[0]));
        let finns = Finns {
            companies,
            posts_behind_the_line: 0,
            posts_never_left: in_line.len(),
            posts,
            regiments: self.regiments,
            player: (player, 0),
            behind,
            general: self.general,
            above: self.above,
            covering: stands,
            covering_group: self.covering.map(|covering| covering.name),
            leaders_skill: FINNISH_LEADERS.into(),
            shells_a_day: FINNISH_SHELLS_A_DAY,
            trucks: FINNISH_TRUCKS,
        };
        Setting {
            first_midnight,
            can_be_won: false,
            ground,
            points: self.points,
            front,
            finns,
            soviets: self.soviets.forces(),
            name: self.name,
        }
    }
}

impl Covering {
    /// Where each company makes a stand, one place after the other, and where it goes in the end.
    fn stands(&self, shore: impl Fn(Point) -> Place) -> Vec<Vec<Place>> {
        let lines = self.lines.iter().chain([&self.home]);
        let lines: Vec<Vec<Point>> = lines
            .map(|line| evenly(&points(line), self.companies))
            .collect();
        let stands = |company: usize| lines.iter().map(|line| shore(line[company])).collect();
        (0..self.companies).map(stands).collect()
    }
}

impl Attackers {
    fn forces(self) -> Soviets {
        let first_echelon = self.men.min(FIRST_ECHELON);
        Soviets {
            men: self.men,
            first_echelon,
            tanks: self.tanks,
            guns: self.bases[0],
            bases: self.bases,
            commander: self.commander,
            divisions: self.divisions,
            leaders_skill: SOVIET_LEADERS.into(),
            shells_a_day: self.shells_a_day,
            men_to_feed: (first_echelon as f32 * FED_FOR_EACH) as usize,
            tanks_to_fuel: self.tanks,
            trucks: if self.men > 0 { SOVIET_TRUCKS } else { 0 },
            gives_up_below: 0,
            groups_at_each_major_point: 0,
            more_tanks_the_first_night: 0.0,
            tanks_a_night: 0.0,
        }
    }
}

fn length(line: &[Point]) -> f32 {
    line.windows(2).map(|leg| leg[0].distance(leg[1])).sum()
}

/// So many strongpoints of the line, spread evenly over those by a road.
fn by_the_roads(line: impl Iterator<Item = Strongpoint>, guns: usize) -> Vec<Place> {
    let isthmus = Isthmus::get();
    let by_a_road = line.filter(|part| isthmus.is_by_a_road(part.at, BY_A_ROAD));
    let by_a_road: Vec<Place> = by_a_road.map(|part| part.at.into()).collect();
    let guns = guns.min(by_a_road.len());
    let at = |gun: usize| by_a_road[gun * by_a_road.len() / guns];
    (0..guns).map(at).collect()
}

impl Land {
    /// Every division on the Isthmus, from the west to the east.
    pub fn isthmus() -> &'static [Self] {
        static DIVISIONS: LazyLock<Vec<Land>> = LazyLock::new(|| {
            let war: War = serde_json::from_str(FILE).expect("the file is in order");
            let divisions = war.divisions.into_iter();
            divisions
                .map(|division| Land::of(division.setting(war.first_midnight)))
                .collect()
        });
        &DIVISIONS
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;
    use crate::terrain::Mover;

    fn a_division() -> impl Strategy<Value = Land> {
        prop::sample::select(Land::isthmus())
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        /// Nobody of a division begins on water, and everyone can get to its headquarters.
        #[test]
        fn a_division_can_get_to_all_of_its_places(
            land in a_division(), which in any::<prop::sample::Index>(),
        ) {
            let finns = &land.finns;
            let ground = &land.ground;
            let places = finns.companies.iter().chain(&finns.posts).chain(&finns.behind);
            let places: Vec<Place> = places.chain(finns.covering.iter().flatten()).copied().collect();
            let place = Point::from(*which.get(&places));
            prop_assert!(!ground.is_open_water(place, 0));
            let headquarters = ground.shore(ground.headquarters.into(), 0);
            prop_assert!(ground.route(headquarters, place, Mover::Skis, 0).is_some());
            // The same goes for where the Staff puts the platoons of a company there.
            for at in ground.positions(place.into()) {
                prop_assert!(!ground.is_open_water(at, 0));
            }
        }

        #[test]
        fn the_soviets_get_to_everyone_who_covers_the_border(
            land in a_division(), which in any::<prop::sample::Index>(), day in 0..60_u64,
        ) {
            prop_assume!(land.soviets.men > 0 && !land.finns.covering.is_empty());
            let first = Point::from(which.get(&land.finns.covering)[0]);
            let base = land.ground.shore(land.base_near(first), 0);
            prop_assert!(land.ground.route(base, first, Mover::Foot, day * DAY).is_some());
        }

        #[test]
        fn a_line_is_divided_evenly(
            corners in prop::collection::vec((0..9_000_i32, 0..9_000_i32), 2..6), count in 1..40_usize,
        ) {
            let corners: Vec<Point> = corners
                .into_iter()
                .map(|(east, north)| Place { east, north }.into())
                .collect();
            prop_assume!(length(&corners) > 10.0 * 20.0 * count as f32);
            let parts = evenly(&corners, count);
            prop_assert_eq!(parts.len(), count);
            let apart = length(&corners) / count as f32;
            for two in parts.windows(2) {
                // Around a corner they are closer in a straight line.
                prop_assert!(two[0].distance(two[1]) <= apart + 40.0);
            }
            prop_assert!(parts[0].distance(corners[0]) <= apart / 2.0 + 40.0);
            prop_assert!(parts[count - 1].distance(*corners.last().unwrap()) <= apart / 2.0 + 40.0);
        }
    }
}
