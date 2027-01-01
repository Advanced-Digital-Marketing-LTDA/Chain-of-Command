//! The War on the Isthmus on 30 November 1939: every Finnish division with its part of the main line, its
//! covering group, and the Soviets who come at it. They all share the ground of the whole Isthmus.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::calendar::Day;
use crate::front_line::FrontLine;
use crate::sector::BATTALION;
use crate::setting::{Commander, Finns, Land, Line, Setting, Soviets};
use crate::terrain::{Point, every_metres};
use crate::unit::PLATOONS;
use crate::{Frozen, Isthmus, Place, StrategicPoint, Terrain};

const FILE: &str = include_str!("../sectors/isthmus.json");

/// A division has three regiments with three battalions of three companies each.
const COMPANIES: usize = 9 * BATTALION;
/// The third company of each battalion waits this far behind the other two, in metres.
const RESERVE_BEHIND: f32 = 1_500.0;
/// How far apart the parts of the front are, as its Soviet commander thinks of it.
const PARTS_APART: f32 = 500.0;
/// Whatever is this far behind the line is behind it.
const BEHIND: f32 = 150.0;
/// Headquarters is this far behind a line that has no place of its own for it, in metres.
const HEADQUARTERS_BEHIND: f32 = 6_000.0;
/// Close to a road, a tank gun can stop whoever drives on it.
const BY_A_ROAD: f32 = 60.0;
/// No more Soviets than this come at one division at a time.
const FIRST_ECHELON: usize = 6_000;
/// Men on the map for every one of the first echelon, with those who bring supplies.
const FED_FOR_EACH: f32 = 1.2;
const FINNISH_LEADERS: f32 = 0.75;
const SOVIET_LEADERS: f32 = 0.2;
const FINNISH_SHELLS_A_DAY: usize = 1_200;
const FINNISH_TRUCKS: usize = 36;
const SOVIET_TRUCKS: usize = 36;
/// Columns of horse sleds. The Soviets came with few of them.
const FINNISH_SLEDS: usize = 24;
const SOVIET_SLEDS: usize = 12;

#[derive(Debug, Deserialize)]
struct War {
    first_midnight: i64,
    /// Who commands all the Soviets here, and where they want to get.
    soviet_army: Commander,
    soviet_goal: Place,
    divisions: Vec<Division>,
    /// Those that arrive during the War.
    later: Vec<Division>,
}

/// When a division arrives, and where.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(crate) struct Arrival {
    pub from: Day,
    pub at: Place,
}

/// One Finnish division and whoever comes at it.
#[derive(Clone, Debug, Deserialize)]
struct Division {
    name: String,
    #[serde(default)]
    arrives: Option<Arrival>,
    general: Commander,
    regiments: Vec<String>,
    /// Who commands the general, from the closest to the highest.
    above: Vec<Commander>,
    rear: f32,
    headquarters: Place,
    /// Which of the three lines behind each other it begins in.
    #[serde(default)]
    begins_in: Line,
    /// What that one is called.
    line_name: String,
    main_line: Vec<PartOfTrench>,
    second_line: Vec<PartOfTrench>,
    tank_guns: usize,
    points: Vec<StrategicPoint>,
    covering: Option<Covering>,
    /// Where it can make its next stands, from the closest to the furthest back.
    #[serde(default)]
    further_back: Vec<FurtherBack>,
    soviets: Attackers,
}

/// A line behind the one that a division begins in.
#[derive(Clone, Debug, Deserialize)]
struct FurtherBack {
    line: Line,
    name: String,
    rear: f32,
    headquarters: Place,
    trenches: Vec<PartOfTrench>,
    /// The Strategic Points that count most once the division is there.
    majors: Vec<String>,
}

/// A line that a division can hold.
struct Stand {
    line: Line,
    /// What it goes by in a save.
    name: String,
    /// What the player reads. Only the same line of another division is called the same.
    line_name: String,
    rear: f32,
    headquarters: Place,
    trenches: Vec<Vec<Point>>,
    /// How many of them are in the line itself.
    main: usize,
    /// The line itself, from corner to corner.
    corners: Vec<Point>,
    points: Vec<StrategicPoint>,
}

/// A piece of the line by its name, or what is of it between these metres east.
#[derive(Clone, Debug, Deserialize)]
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
#[derive(Clone, Debug, Deserialize)]
struct Covering {
    name: String,
    companies: usize,
    /// Where they make a stand, one line after the other.
    lines: Vec<CoveringLine>,
    /// Where they go when they are back behind the main line.
    home: Vec<Place>,
}

#[derive(Clone, Debug, Deserialize)]
struct CoveringLine {
    name: String,
    corners: Vec<Place>,
}

#[derive(Clone, Debug, Deserialize)]
struct Attackers {
    /// Nobody, where the division is still a reserve.
    commander: Option<Commander>,
    #[serde(skip)]
    above: Vec<Commander>,
    #[serde(skip)]
    goal: Option<Place>,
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
        let lines = |parts: &[PartOfTrench]| parts.iter().flat_map(PartOfTrench::lines).collect();
        let mut all: Vec<_> = lines(&self.main_line);
        let main = all.len();
        all.extend(lines(&self.second_line));
        (all, main)
    }

    /// The line that it begins in.
    fn first_stand(&self) -> Stand {
        let (trenches, main) = self.trenches();
        Stand {
            line: self.begins_in,
            name: self.begins_in.to_string(),
            line_name: self.line_name.clone(),
            rear: self.rear,
            headquarters: self.headquarters,
            corners: trenches[..main].concat(),
            trenches,
            main,
            points: self.points.clone(),
        }
    }

    /// Where its covering group makes its stands. There are no trenches.
    fn stands_ahead(&self) -> Vec<Stand> {
        let lines = self.covering.iter().flat_map(|covering| &covering.lines);
        // Two lines close to the same Strategic Point still need a name each.
        let mut unnamed: Vec<&StrategicPoint> = self.points.iter().collect();
        let ahead = lines.enumerate().map(|(number, its)| {
            let corners = points(&its.corners);
            let middle = evenly(&corners, 1)[0];
            let (sin, cos) = self.rear.to_radians().sin_cos();
            let headquarters = Point {
                east: middle.east + sin * HEADQUARTERS_BEHIND,
                north: middle.north + cos * HEADQUARTERS_BEHIND,
            };
            let near = (0..unnamed.len()).min_by(|a, b| {
                let away = |it: usize| Point::from(unnamed[it].place).distance(middle);
                away(*a).total_cmp(&away(*b))
            });
            let near = near.expect("every division has more Strategic Points than lines");
            let near = &unnamed.swap_remove(near).name;
            Stand {
                line: Line::Ahead(number),
                name: format!("the line at {near}"),
                line_name: its.name.clone(),
                rear: self.rear,
                headquarters: Terrain::of_the_isthmus()
                    .shore(headquarters, Frozen::OPEN)
                    .into(),
                trenches: Vec::new(),
                main: 0,
                corners,
                points: self.points.clone(),
            }
        });
        ahead.collect()
    }

    fn stands_behind(&self) -> Vec<Stand> {
        let behind = self.further_back.iter().map(|it| {
            let trenches: Vec<_> = it.trenches.iter().flat_map(PartOfTrench::lines).collect();
            let points = self.points.iter().cloned().map(|point| StrategicPoint {
                is_major: it.majors.contains(&point.name),
                ..point
            });
            Stand {
                line: it.line,
                name: it.line.to_string(),
                line_name: it.name.clone(),
                rear: it.rear,
                headquarters: it.headquarters,
                main: trenches.len(),
                corners: trenches.concat(),
                trenches,
                points: points.collect(),
            }
        });
        behind.collect()
    }

    /// Every line that it can hold, from the border to the rear.
    fn settings(self, first_midnight: i64) -> Vec<Setting> {
        let mut stands = self.stands_ahead();
        stands.push(self.first_stand());
        stands.extend(self.stands_behind());
        let settings = stands.into_iter();
        settings
            .map(|stand| self.clone().setting(first_midnight, stand))
            .collect()
    }

    fn ground(&self, stand: &Stand, posts: &[Place]) -> Terrain {
        let place = |line: &Vec<Point>| line.iter().map(|at| (*at).into()).collect();
        let others = Isthmus::get().trenches().iter();
        let others = others.filter(|line| !stand.trenches.contains(line));
        // One that is divided between two divisions is in both of them.
        let others: Vec<Vec<Place>> = others.map(place).collect();
        let towns: Vec<Place> = self.points.iter().map(|point| point.place).collect();
        let names = self
            .points
            .iter()
            .map(|point| (point.name.clone(), point.place));
        let mut ground = Terrain::default();
        ground.headquarters = stand.headquarters;
        ground.names = names.collect();
        ground.trenches_of_others = others.len();
        ground.trenches = stand.trenches.iter().map(place).chain(others).collect();
        ground.main_trenches = stand.main;
        ground.telephones = posts.iter().chain(&towns).copied().collect();
        ground.towns = towns;
        ground.is_isthmus = true;
        ground.survey();
        ground
    }

    fn setting(self, first_midnight: i64, stand: Stand) -> Setting {
        let line = &stand.corners;
        let parts = (length(line) / PARTS_APART).ceil() as usize;
        let front = FrontLine {
            rear: stand.rear,
            parts: evenly(line, parts).into_iter().map(Place::from).collect(),
            crossings: Vec::new(),
            behind: BEHIND,
        };
        let (sin, cos) = stand.rear.to_radians().sin_cos();
        let plain = Terrain::of_the_isthmus();
        // Two companies of each battalion in the line, and the third behind them.
        let is_dry = |at: &Point| plain.shore(*at, Frozen::OPEN) == *at;
        let in_line = evenly_where(line, COMPANIES / BATTALION * 2, is_dry);
        let behind = evenly(line, COMPANIES / BATTALION).into_iter().map(|at| {
            let there = Point {
                east: at.east + sin * RESERVE_BEHIND,
                north: at.north + cos * RESERVE_BEHIND,
            };
            Place::from(plain.shore(there, Frozen::OPEN))
        });
        let behind: Vec<Place> = behind.collect();
        let in_line: Vec<Place> = in_line.into_iter().map(Place::from).collect();
        let companies = in_line
            .chunks(2)
            .zip(&behind)
            .flat_map(|(two, third)| [two[0], two[1], *third]);
        let mut companies: Vec<Place> = companies.collect();
        let posts: Vec<Place> = in_line.iter().chain(&behind).copied().collect();
        let mut ground = self.ground(&stand, &posts);
        ground.main_guns = if stand.main > 0 {
            by_the_roads(ground.main_line().map(|part| part.at), self.tank_guns)
        } else {
            let fine = evenly_where(line, COMPANIES * PLATOONS, is_dry);
            by_the_roads(fine.into_iter(), self.tank_guns)
        };
        let stands = self.covering.as_ref().map_or_else(Vec::new, |covering| {
            covering.stands(|at| plain.shore(at, Frozen::OPEN).into())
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
            sleds: FINNISH_SLEDS,
        };
        // The line that a division begins in goes by the division's own name.
        let name = if stand.line == self.begins_in {
            self.name.clone()
        } else {
            format!("{}, {}", self.name, stand.name)
        };
        Setting {
            first_midnight,
            can_be_won: false,
            ground,
            points: stand.points,
            front,
            finns,
            soviets: self.soviets.forces(),
            name,
            division: self.name,
            line: stand.line,
            line_name: stand.line_name,
            arrives: self.arrives,
        }
    }
}

impl Covering {
    /// Where each company makes a stand, one place after the other, and where it goes in the end.
    fn stands(&self, shore: impl Fn(Point) -> Place) -> Vec<Vec<Place>> {
        let lines = self.lines.iter().map(|line| &line.corners);
        let lines = lines.chain([&self.home]);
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
            above: self.above,
            goal: self.goal,
            divisions: self.divisions,
            leaders_skill: SOVIET_LEADERS.into(),
            shells_a_day: self.shells_a_day,
            men_to_feed: (first_echelon as f32 * FED_FOR_EACH) as usize,
            tanks_to_fuel: self.tanks,
            trucks: if self.men > 0 { SOVIET_TRUCKS } else { 0 },
            sleds: if self.men > 0 { SOVIET_SLEDS } else { 0 },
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

/// So many of these places in the line, spread evenly over those by a road.
fn by_the_roads(line: impl Iterator<Item = Point>, guns: usize) -> Vec<Place> {
    let isthmus = Isthmus::get();
    let by_a_road = line.filter(|at| isthmus.is_by_a_road(*at, BY_A_ROAD));
    let by_a_road: Vec<Place> = by_a_road.map(Place::from).collect();
    let guns = guns.min(by_a_road.len());
    let at = |gun: usize| by_a_road[gun * by_a_road.len() / guns];
    (0..guns).map(at).collect()
}

/// Every line of every division, from the border to the rear, and from the west to the east.
static LINES: LazyLock<Vec<Vec<Land>>> = LazyLock::new(|| {
    let war: War = serde_json::from_str(FILE).expect("the file is in order");
    let midnight = war.first_midnight;
    let divisions = war
        .divisions
        .into_iter()
        .chain(war.later)
        .map(|mut division| {
            if division.soviets.commander.is_some() {
                division.soviets.above = vec![war.soviet_army.clone()];
                division.soviets.goal = Some(war.soviet_goal);
            }
            division
        });
    let lines = |division: Division| division.settings(midnight).into_iter().map(Land::of);
    divisions
        .map(|division| lines(division).collect())
        .collect()
});

impl Land {
    /// Every division on the Isthmus on the first day in the line that it begins in, from the west to the
    /// east.
    pub fn isthmus() -> &'static [Self] {
        static DIVISIONS: LazyLock<Vec<Land>> = LazyLock::new(|| {
            let all = Land::whole_war().iter().copied();
            all.filter(|land| land.arrives.is_none()).collect()
        });
        &DIVISIONS
    }

    /// The same with those that arrive later, which come last.
    pub fn whole_war() -> &'static [Self] {
        static DIVISIONS: LazyLock<Vec<Land>> = LazyLock::new(|| {
            let begins = |lines: &Vec<Land>| {
                let mut lines = lines.iter();
                let first = lines.find(|land| land.name() == land.division());
                *first.expect("it begins in one of them")
            };
            LINES.iter().map(begins).collect()
        });
        &DIVISIONS
    }

    /// Every line that the division here can hold, from the border to the rear.
    pub fn lines(self) -> Vec<Self> {
        if !self.ground.is_isthmus {
            return vec![self];
        }
        let mut divisions = LINES.iter();
        let its = divisions.find(|lines| lines[0].division() == self.division());
        let its = its.expect("it is on the Isthmus").iter();
        its.map(|line| line.in_winter(self.winter())).collect()
    }

    /// The same division in another of its lines.
    pub(crate) fn at_line(self, line: Line) -> Self {
        let mut lines = self.lines().into_iter();
        let there = lines.find(|land| land.line() == line);
        there.expect("nobody is ordered to a line that isn't there")
    }

    /// The same division in this line, or in the closest one ahead of it if it has no such line. If there is none
    /// ahead, it is in its first one.
    pub fn or_ahead(self, line: Line) -> Self {
        let lines = self.lines();
        let there = lines.iter().rev().find(|land| land.line() <= line);
        *there.unwrap_or(&lines[0])
    }

    /// What a line is called that these divisions hold side by side, such as "Sommee to Salmenkaita" from the
    /// west to the east. Whoever has no such line only counts if none of them has, and then with the closest one
    /// ahead of it.
    pub fn name_of_line(line: Line, divisions: &[Self]) -> String {
        let lines = divisions.iter().flat_map(|land| land.lines());
        let mut its: Vec<Self> = lines.filter(|land| land.line() == line).collect();
        if its.is_empty() {
            its.extend(divisions.iter().map(|land| land.or_ahead(line)));
        }
        its.sort_by_key(|land| land.course()[land.course().len() / 2].east);
        let (first, last) = (its[0].line_name(), its[its.len() - 1].line_name());
        if first == last {
            first.to_owned()
        } else {
            format!("{first} to {last}")
        }
    }

    /// The line that the division here began in. The ground is the same in all of its lines.
    pub(crate) fn at_the_start(self) -> Self {
        if !self.ground.is_isthmus {
            return self;
        }
        let mut divisions = Self::whole_war().iter();
        let its = divisions.find(|land| land.name() == self.division());
        its.expect("it is on the Isthmus").in_winter(self.winter())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::terrain::Mover;
    use crate::water::tests::any_frozen;

    fn a_division() -> impl Strategy<Value = Land> {
        prop::sample::select(Land::whole_war())
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        #[test]
        fn every_line_of_a_division_can_be_told_from_the_others(
            land in a_division(), which in any::<prop::sample::Index>(),
        ) {
            let lines = land.lines();
            let one = *which.get(&lines);
            prop_assert_eq!(land.at_line(one.line()).name(), one.name());
            prop_assert_eq!(lines.iter().filter(|it| it.name() == one.name()).count(), 1);
            prop_assert_eq!(lines.iter().filter(|it| it.line() == one.line()).count(), 1);
        }

        /// Two lines are called the same exactly when they are the same line on the ground.
        #[test]
        fn a_name_belongs_to_one_line_on_the_ground(
            land in a_division(), which in any::<prop::sample::Index>(),
        ) {
            let one = *which.get(&land.lines());
            prop_assert!(!one.line_name().is_empty());
            for other in Land::whole_war().iter().flat_map(|land| land.lines()) {
                prop_assert_eq!(one.line_name() == other.line_name(), one.course() == other.course());
            }
        }

        /// A corps can tell its lines apart, in whatever order its divisions come.
        #[test]
        fn the_name_of_a_line_of_several_divisions_goes_from_the_west_to_the_east(
            mut divisions in prop::sample::subsequence(Land::whole_war().to_vec(), 1..=9).prop_shuffle(),
            line in any::<prop::sample::Index>(), other in any::<prop::sample::Index>(),
        ) {
            let mut lines: Vec<Line> =
                divisions.iter().flat_map(|land| land.lines()).map(Land::line).collect();
            lines.sort_unstable();
            lines.dedup();
            let (line, other) = (*line.get(&lines), *other.get(&lines));
            let name = Land::name_of_line(line, &divisions);
            prop_assert_eq!(name == Land::name_of_line(other, &divisions), line == other);

            let has_it = |land: &Land| land.lines().iter().any(|it| it.line() == line);
            divisions.reverse();
            prop_assert_eq!(&name, &Land::name_of_line(line, &divisions));
            divisions.retain(has_it);
            prop_assert_eq!(&name, &Land::name_of_line(line, &divisions));
            let east = |land: &Land| {
                let course = land.at_line(line).setting().course();
                course[course.len() / 2].east
            };
            divisions.sort_by_key(east);
            let (first, last) = (divisions[0].at_line(line), divisions[divisions.len() - 1].at_line(line));
            prop_assert!(name.starts_with(first.line_name()) && name.ends_with(last.line_name()));
            // Whoever stands between the two ends changes nothing.
            divisions.drain(1..divisions.len().max(2) - 1);
            prop_assert_eq!(&name, &Land::name_of_line(line, &divisions));
        }

        /// A division without such a line is where it would be told to go instead.
        #[test]
        fn a_line_that_a_division_does_not_have_is_called_like_the_one_ahead_of_it(
            land in a_division(), number in 0..9_usize, kind in 0..4_usize,
        ) {
            let line = [Line::Ahead(number), Line::Main, Line::Intermediate, Line::Rear][kind];
            prop_assert_eq!(Land::name_of_line(line, &[land]), land.or_ahead(line).line_name());
        }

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
            prop_assert!(!ground.is_open_water(place, Frozen::OPEN));
            let headquarters = ground.shore(ground.headquarters.into(), Frozen::OPEN);
            prop_assert!(ground.route(headquarters, place, Mover::Skis, Frozen::OPEN).is_some());
            // The same goes for where the Staff puts the platoons of a company there.
            for at in ground.positions(place.into()) {
                prop_assert!(!ground.is_open_water(at, Frozen::OPEN));
            }
        }

        #[test]
        fn the_soviets_get_to_everyone_who_covers_the_border(
            land in a_division(), which in any::<prop::sample::Index>(), ice in any_frozen(),
        ) {
            prop_assume!(land.soviets.men > 0 && !land.finns.covering.is_empty());
            let first = Point::from(which.get(&land.finns.covering)[0]);
            let base = land.ground.shore(land.base_near(first), Frozen::OPEN);
            prop_assert!(land.ground.route(base, first, Mover::Foot, ice).is_some());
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
