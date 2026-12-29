use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::ground::LINE;
use crate::terrain::Point;
use crate::{Ground, Land, Spot, Strongpoint};

/// How far a trench reaches to either side of the line that the map shows, in metres.
const HALF_A_TRENCH: f32 = 2.5;

/// The piece of ground that a platoon fights on, and which way it faces. Spots in a `Battle` are
/// measured from its middle, with the enemy towards -z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Site {
    land: Land,
    middle: Point,
    /// Where -z is, as a bearing in radians to the right of north.
    facing: f32,
    /// Whether this is a strongpoint, with a trench, bunkers and barbed wire.
    pub(crate) is_built: bool,
}

pub(crate) const SOUTH: f32 = PI;

impl Site {
    /// Ground without any works, where a platoon here has its line and looks this way.
    pub(crate) fn in_the_country(land: Land, line: Point, facing: f32) -> Self {
        let ahead = Self {
            land,
            middle: line,
            facing,
            is_built: false,
        };
        Self {
            middle: ahead.point(Spot::new(0.0, -LINE)),
            ..ahead
        }
    }

    /// A strongpoint whose trench runs through here. It faces wherever the trench does.
    pub(crate) fn strongpoint(land: Land, line: Point) -> Self {
        Self {
            is_built: true,
            ..Self::in_the_country(land, line, land.ground.trench_faces(line))
        }
    }

    /// Which way someone here has to look to see `there`.
    pub fn bearing(here: Point, there: Point) -> f32 {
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
    pub fn point(&self, spot: Spot) -> Point {
        let (sin, cos) = self.facing.sin_cos();
        Point {
            east: self.middle.east + cos * spot.x - sin * spot.z,
            north: self.middle.north - sin * spot.x - cos * spot.z,
        }
    }

    /// The same, or the nearest place there is ground.
    pub(crate) fn here(&self, spot: Spot) -> Point {
        self.land.ground.within(self.point(spot))
    }

    /// The Sector that this ground is in.
    pub(crate) fn land(&self) -> Land {
        self.land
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
        let ground = self.land.ground.exactly(self.here(spot));
        matches!(ground, Ground::Woods | Ground::Village)
    }

    /// Whether a spot is in a trench.
    pub(crate) fn is_in_a_trench(&self, spot: Spot) -> bool {
        self.land.ground.away_from_trenches(self.point(spot)) <= HALF_A_TRENCH
    }
}

impl Strongpoint {
    /// The ground that its platoon fights on.
    pub fn site(&self, land: Land) -> Site {
        Site::strongpoint(land, self.at)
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
            let one = Site::in_the_country(Land::summa(), HERE, one);
            let there = Point { east: 3_050.0, north: 2_260.0 };
            let other = Site::in_the_country(Land::summa(), there, other);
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
            let site = Site::in_the_country(Land::summa(), HERE, Site::bearing(HERE, there));
            assert!(site.line().distance(HERE) < 0.01);
            let ahead = site.spot(there);
            assert!(ahead.x.abs() < 0.01 && (ahead.z - (LINE - 50.0)).abs() < 0.01);
        }
        // Someone who looks east while they face east is drawn looking to the left of south.
        let site = Site::in_the_country(Land::summa(), HERE, PI / 2.0);
        assert!((site.turn() - PI / 2.0).abs() < 1e-5);
        let ahead = site.way(Spot::new(-1.0, 0.0));
        assert!(ahead.x.abs() < 1e-2 && (ahead.z + 1.0).abs() < 1e-2);
    }
}
