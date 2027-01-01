//! Someone who walks over the Isthmus on skis, by hand or along a way.

use crate::land::CELL;
use crate::{Isthmus, Place, Point, Site, Tree};

use super::region::{Extent, REGIONS};

/// Where the walker is, in metres. A step of a slow walk is smaller than what an `f32` can tell apart this
/// far from the corner of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    east: f64,
    north: f64,
    /// The points still ahead on the way, the last one first.
    way: Vec<Point>,
}

/// Nobody goes further than this without looking at the ground again, in metres.
const STEP: f32 = 5.0;
/// A point on the way counts as reached this close to it.
const REACHED: f32 = 6.0;
/// How far one can come to the middle of a house and of a bunker.
const HOUSE: f32 = 5.0;
const BUNKER: f32 = 3.5;
/// The same for the trunk of a tree. Someone who follows a way finds their own way between the trees.
const TRUNK: f32 = 0.7;
/// Without a tree in the squares around someone, none is in the way for so many metres.
const CLEAR: f32 = CELL as f32 - TRUNK;

impl Walk {
    pub fn from(at: Point) -> Self {
        let at = Isthmus::inside(at);
        Self {
            east: at.east.into(),
            north: at.north.into(),
            way: Vec::new(),
        }
    }

    pub fn at(&self) -> Point {
        Point {
            east: self.east as f32,
            north: self.north as f32,
        }
    }

    /// The same, exactly.
    pub fn east_and_north(&self) -> [f64; 2] {
        [self.east, self.north]
    }

    /// The points still ahead on the way, the last one first.
    pub fn way(&self) -> &[Point] {
        &self.way
    }

    /// Starts to follow a way.
    pub fn sets_out(&mut self, way: Vec<Point>) {
        self.way = way;
        self.way.reverse();
    }

    pub fn halts(&mut self) {
        self.way.clear();
    }

    /// Goes for so many seconds along a bearing in radians to the right of north, as fast as the ground
    /// lets it.
    pub fn goes(&mut self, bearing: f32, seconds: f32) {
        self.halts();
        let mut left = seconds;
        while left > 0.0 {
            let trunks = Isthmus::get().trunks_around(self.at());
            // In short steps between trees, or one could pass a trunk without coming near it.
            let longest = if trunks.is_empty() {
                CLEAR
            } else {
                TRUNK / 2.0
            };
            left -= self.steps(bearing, left, longest);
            for trunk in trunks {
                self.stays_outside(trunk, TRUNK);
            }
            self.stays_on_the_map();
        }
    }

    /// Follows its way for so many seconds.
    pub fn marches(&mut self, seconds: f32) {
        let mut left = seconds;
        while left > 0.0 {
            let Some(next) = self.way.last().copied() else {
                return;
            };
            let away = self.at().distance(next);
            if away <= REACHED {
                self.way.pop();
                continue;
            }
            let bearing = Site::bearing(self.at(), next) + self.around_what_stands(next);
            left -= self.steps(bearing, left, away.min(STEP));
        }
    }

    /// Takes one step and says how many seconds it took.
    fn steps(&mut self, bearing: f32, seconds: f32, longest: f32) -> f32 {
        let pace = Isthmus::get().pace_at(self.at());
        let takes = seconds.min(longest / pace);
        let far = f64::from(pace * takes);
        let (sin, cos) = f64::from(bearing).sin_cos();
        self.east += sin * far;
        self.north += cos * far;
        self.stays_on_the_map();
        for (middle, reach) in what_stands_around(self.at()) {
            self.stays_outside(middle, reach);
        }
        self.stays_on_the_map();
        takes
    }

    fn stays_on_the_map(&mut self) {
        let region = REGIONS[Extent::of(self.at())];
        let clamp = |metres: f64, from: i32, far: i32| {
            metres.clamp(f64::from(from), f64::from(from + far - 1))
        };
        self.east = clamp(self.east, region.corner.east, region.wide);
        self.north = clamp(self.north, region.corner.north, region.deep);
    }

    /// Nobody walks through what stands here.
    fn stays_outside(&mut self, middle: Point, reach: f32) {
        let east = self.east - f64::from(middle.east);
        let north = self.north - f64::from(middle.north);
        let away = east.hypot(north).max(0.001);
        let reach = f64::from(reach);
        if away < reach {
            self.east = f64::from(middle.east) + east / away * reach;
            self.north = f64::from(middle.north) + north / away * reach;
        }
    }

    /// How far to turn from the straight way there to get around what stands in it, in radians.
    fn around_what_stands(&self, next: Point) -> f32 {
        let here = self.at();
        let straight = Site::bearing(here, next);
        let turns = what_stands_around(here).into_iter().map(|(middle, reach)| {
            let away = here.distance(middle);
            let off = Site::bearing(here, middle) - straight;
            let off = off.sin().atan2(off.cos());
            // The edge of it, seen from here.
            let half = ((reach + 0.5) / away).min(1.0).asin();
            let is_before_it = away - reach < here.distance(next);
            if is_before_it && off.abs() < half {
                if off > 0.0 { off - half } else { off + half }
            } else {
                0.0
            }
        });
        turns
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    }
}

/// The middle of each house and bunker around here, and how close one can come to it.
fn what_stands_around(at: Point) -> Vec<(Point, f32)> {
    what_stands_near(Isthmus::get(), at.into(), 0)
}

/// The same in and around a square, by its south-western corner.
fn what_stands_near(isthmus: &Isthmus, corner: Place, side: i32) -> Vec<(Point, f32)> {
    const AROUND: i32 = 12;
    let corner = Place {
        east: corner.east - AROUND,
        north: corner.north - AROUND,
    };
    let houses = isthmus.houses(corner, side + 2 * AROUND);
    let bunkers = isthmus.bunkers(corner, side + 2 * AROUND);
    let houses = houses.into_iter().map(|house| (house, HOUSE));
    houses
        .chain(bunkers.into_iter().map(|bunker| (bunker.at, BUNKER)))
        .collect()
}

/// Without the trees of a square that are so close to a house or a bunker that nobody could stand between.
pub(super) fn leaves_room(isthmus: &Isthmus, corner: Place, side: i32, trees: &mut Vec<Tree>) {
    let stands = what_stands_near(isthmus, corner, side);
    trees.retain(|tree| {
        let at = Point {
            east: -tree.x,
            north: tree.z,
        };
        let has_room = |&(middle, reach): &(Point, f32)| at.distance(middle) > reach + TRUNK;
        stands.iter().all(has_room)
    });
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::super::tests::{any_region, anywhere_in};
    use super::super::way::pace;
    use super::*;
    use crate::{Ground, Surface};

    fn on_the_map() -> impl Strategy<Value = Point> {
        any_region().prop_flat_map(|region| anywhere_in(region, 100))
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 400, ..Default::default() })]

        #[test]
        fn whoever_skis_gets_where_they_look_as_fast_as_the_ground_allows(
            from in on_the_map(), degrees in 0i32..360, tenths in 1i32..15,
        ) {
            let isthmus = Isthmus::get();
            let mut walk = Walk::from(from);
            let [east, north] = walk.east_and_north();
            let ground = match isthmus.exactly(walk.at()) {
                Surface::Ground(ground) => ground,
                Surface::River => Ground::Ice,
                Surface::Railway => Ground::Road,
            };
            let seconds = tenths as f32 / 10.0;
            let far = f64::from(pace(ground) * seconds);
            prop_assert!(far > 0.0);
            let is_free = what_stands_around(walk.at()).is_empty()
                && isthmus.trunks_around(walk.at()).is_empty();
            walk.goes((degrees as f32).to_radians(), seconds);
            // On one kind of ground, with nothing in the way.
            if is_free && far < f64::from(CLEAR) {
                let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
                let [now_east, now_north] = walk.east_and_north();
                let off = (now_east - east - sin * far).hypot(now_north - north - cos * far);
                prop_assert!(off < 0.01, "{off}");
            }
        }

        #[test]
        fn whoever_comes_too_close_is_put_at_the_edge_and_others_stay_where_they_are(
            middle in on_the_map(), degrees in 0i32..360, away in 1i32..80, reach in 5i32..50,
        ) {
            let (away, reach) = (f64::from(away) / 10.0, reach as f32 / 10.0);
            let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
            let (east, north) = (f64::from(middle.east), f64::from(middle.north));
            let mut walk = Walk::from(middle);
            walk.east = east + sin * away;
            walk.north = north + cos * away;
            walk.stays_outside(middle, reach);
            let there = away.max(f64::from(reach));
            let off = (walk.east - east - sin * there).hypot(walk.north - north - cos * there);
            prop_assert!(off < 0.001, "{off}");
        }

        /// So nobody passes a tree in a step that they take because they see none.
        #[test]
        fn every_tree_that_a_step_could_pass_is_seen(
            from in on_the_map(), tenths in (0..10, 0..10),
        ) {
            let isthmus = Isthmus::get();
            let at = Point {
                east: from.east + tenths.0 as f32 / 10.0,
                north: from.north + tenths.1 as f32 / 10.0,
            };
            let Place { east, north } = from.into();
            let cell = |metres: i32| metres.div_euclid(CELL) * CELL - 5 * CELL;
            let corner = Place { east: cell(east), north: cell(north) };
            let seen = isthmus.trunks_around(at);
            for tree in isthmus.trees(corner, 11 * CELL) {
                let trunk = Point { east: -tree.x, north: tree.z };
                prop_assert!(trunk.distance(at) >= CLEAR + TRUNK || seen.contains(&trunk));
            }
        }
    }
}
