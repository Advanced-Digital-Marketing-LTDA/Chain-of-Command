use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::ground::LINE;
use crate::terrain::Point;
use crate::{Ground, SeededRandom, Spot, Terrain, Tree, Works};

/// Half the side of the ground that was cleared and built on around a strongpoint, in metres.
const AROUND: f32 = 100.0;
/// Trees grow at most one to a square this wide.
const CELL: f32 = 4.0;
const CELL_MARGIN: f32 = 0.5;
const TREE_CHANCE: f32 = 0.45;

/// The piece of ground that a platoon fights on, and which way it faces. Spots in a `Battle` are
/// measured from its middle, with the enemy towards -z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Site {
    middle: Point,
    /// Where -z is, as a bearing in radians to the right of north.
    facing: f32,
    /// Whether this is a strongpoint, with a trench, bunkers and barbed wire.
    pub(crate) is_built: bool,
}

pub(crate) const SOUTH: f32 = PI;

impl Site {
    /// Ground without any works, where a platoon here has its line and looks this way.
    pub(crate) fn in_the_country(line: Point, facing: f32) -> Self {
        let ahead = Self {
            middle: line,
            facing,
            is_built: false,
        };
        Self {
            middle: ahead.point(Spot::new(0.0, -LINE)),
            ..ahead
        }
    }

    /// A strongpoint whose trench runs through here. All of them face south, where the Soviets are.
    pub(crate) fn strongpoint(line: Point) -> Self {
        Self {
            is_built: true,
            ..Self::in_the_country(line, SOUTH)
        }
    }

    /// Which way someone here has to look to see `there`.
    pub(crate) fn bearing(here: Point, there: Point) -> f32 {
        (there.east - here.east).atan2(there.north - here.north)
    }

    pub(crate) fn facing(&self) -> f32 {
        self.facing
    }

    /// The middle of the platoon's line.
    pub(crate) fn line(&self) -> Point {
        self.point(Spot::new(0.0, LINE))
    }

    /// Where a spot is on the map.
    pub(crate) fn point(&self, spot: Spot) -> Point {
        let (sin, cos) = self.facing.sin_cos();
        Point {
            east: self.middle.east + cos * spot.x - sin * spot.z,
            north: self.middle.north - sin * spot.x - cos * spot.z,
        }
    }

    /// Where a point on the map is on this ground.
    pub(crate) fn spot(&self, point: Point) -> Spot {
        let (sin, cos) = self.facing.sin_cos();
        let (east, north) = (
            point.east - self.middle.east,
            point.north - self.middle.north,
        );
        Spot::new(cos * east - sin * north, -sin * east - cos * north)
    }

    /// The same spot, measured from another piece of ground.
    pub(crate) fn moved(&self, spot: Spot, to: &Self) -> Spot {
        to.spot(self.point(spot))
    }

    /// How much further left someone is seen to look than their heading here says.
    pub fn turn(&self) -> f32 {
        SOUTH - self.facing
    }

    /// Where a spot is drawn. All ground is drawn as one, with north towards +z and east towards -x.
    pub fn drawn(&self, spot: Spot) -> Spot {
        let point = self.point(spot);
        Spot::new(-point.east, point.north)
    }

    /// The spot that is drawn here.
    pub fn under(&self, drawn: Spot) -> Spot {
        self.spot(Point {
            east: -drawn.x,
            north: drawn.z,
        })
    }

    /// A direction on the screen as a direction here.
    pub fn way(&self, drawn: Spot) -> Spot {
        let middle = self.drawn(Spot::new(0.0, 0.0));
        self.under(Spot::new(middle.x + drawn.x, middle.z + drawn.z))
    }

    /// Whether men can hide among trees or houses at a spot.
    pub(crate) fn has_cover(&self, spot: Spot) -> bool {
        let ground = Terrain::summa().ground(self.point(spot).within_the_map());
        matches!(ground, Ground::Woods | Ground::Village)
    }

    fn reaches(&self, point: Point) -> bool {
        let spot = self.spot(point);
        spot.x.abs() <= AROUND && spot.z.abs() <= AROUND
    }
}

/// The trees within so many metres of a point, as they are drawn. The same ones always grow in the same
/// place.
pub(crate) fn trees_around(
    middle: Point,
    metres: f32,
    strongpoints: &[Site],
    seed: u64,
) -> Vec<Tree> {
    let cells = |around: f32| {
        let first = ((around - metres) / CELL).floor() as i64;
        first..=((around + metres) / CELL).floor() as i64
    };
    let near: Vec<&Site> = strongpoints
        .iter()
        .filter(|site| site.middle.distance(middle) <= metres * 1.5 + AROUND * 1.5)
        .collect();
    let mut trees = Vec::new();
    for column in cells(middle.east) {
        for row in cells(middle.north) {
            let cell = (column * 100_003 + row).cast_unsigned();
            let mut random = SeededRandom::new(seed ^ cell.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut within =
                |cell: i64| cell as f32 * CELL + random.between(CELL_MARGIN, CELL - CELL_MARGIN);
            let point = Point {
                east: within(column),
                north: within(row),
            };
            let heights = crate::Battlefield::TREE_HEIGHTS;
            let height = random.between(*heights.start(), *heights.end());
            if random.chance(TREE_CHANCE) && grows_at(point, &near) {
                trees.push(Tree {
                    x: -point.east,
                    z: point.north,
                    height,
                });
            }
        }
    }
    trees
}

fn grows_at(point: Point, strongpoints: &[&Site]) -> bool {
    match strongpoints.iter().find(|site| site.reaches(point)) {
        Some(site) => {
            let spot = site.spot(point);
            spot.among_trees() && !Works::cleared(spot.x, spot.z)
        }
        None => point.within_the_map() == point && Terrain::summa().ground(point) == Ground::Woods,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const HERE: Point = Point {
        east: 3_000.0,
        north: 2_300.0,
    };

    proptest! {
        #[test]
        fn a_spot_stays_where_it_is_on_any_other_ground(
            x in -97_f32..97.0, z in -97_f32..97.0, one in -PI..PI, other in -PI..PI
        ) {
            let one = Site::in_the_country(HERE, one);
            let there = Point { east: 3_050.0, north: 2_260.0 };
            let other = Site::in_the_country(there, other);
            let (spot, same) = (Spot::new(x, z), other.moved(one.moved(Spot::new(x, z), &other), &one));
            prop_assert!(spot.distance(same) < 0.02);
            let (a, b) = (one.drawn(spot), other.drawn(one.moved(spot, &other)));
            prop_assert!(a.distance(b) < 0.02);
            prop_assert!(one.under(a).distance(spot) < 0.02);
        }
    }

    #[test]
    fn a_site_looks_the_way_it_faces() {
        for (there, facing) in [
            ((0.0, -50.0), SOUTH),
            ((50.0, 0.0), PI / 2.0),
            ((0.0, 50.0), 0.0),
        ] {
            let there = Point {
                east: HERE.east + there.0,
                north: HERE.north + there.1,
            };
            assert!((Site::bearing(HERE, there).abs() - facing).abs() < 1e-4);
            let site = Site::in_the_country(HERE, Site::bearing(HERE, there));
            assert!(site.line().distance(HERE) < 0.01);
            let ahead = site.spot(there);
            assert!(ahead.x.abs() < 0.01 && (ahead.z - (LINE - 50.0)).abs() < 0.01);
        }
        // Someone who looks east while they face east is drawn looking to the left of south.
        let site = Site::in_the_country(HERE, PI / 2.0);
        assert!((site.turn() - PI / 2.0).abs() < 1e-5);
        let ahead = site.way(Spot::new(-1.0, 0.0));
        assert!(ahead.x.abs() < 1e-2 && (ahead.z + 1.0).abs() < 1e-2);
    }

    #[test]
    fn the_same_trees_grow_wherever_one_looks_from() {
        let strongpoint = [Site::strongpoint(HERE)];
        let there = Point {
            east: HERE.east + 60.0,
            ..HERE
        };
        let (one, other) = [HERE, there]
            .map(|from| trees_around(from, 150.0, &strongpoint, 7))
            .into();
        let both = |tree: &&Tree| {
            let near = |from: Point| {
                (tree.x + from.east).abs() < 140.0 && (tree.z - from.north).abs() < 140.0
            };
            near(HERE) && near(there)
        };
        let shared: Vec<_> = one.iter().filter(both).collect();
        assert!(shared.len() > 100 && shared.len() == other.iter().filter(both).count());
        assert!(shared.iter().all(|tree| other.contains(tree)));
        // Nothing grows in the trench or on the open field in front of it.
        let site = strongpoint[0];
        for tree in &one {
            let spot = site.under(Spot::new(tree.x, tree.z));
            let inside = spot.x.abs() < 58.0 && spot.z.abs() < 100.0;
            assert!(!inside || spot.among_trees() && !Works::cleared(spot.x, spot.z));
        }
    }
}
