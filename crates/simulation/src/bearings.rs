use serde::{Deserialize, Serialize};

use crate::terrain::Point;

/// Where the ground of a neighbour lies, seen from a Sector: the place of its south-western corner, and
/// by how many degrees its north is turned to the right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bearings {
    pub east: i32,
    pub north: i32,
    pub turned: i32,
}

impl Bearings {
    /// The same Sector, seen from one that lies at `from` on the same map.
    pub fn seen_from(self, from: Self) -> Self {
        let corner = Point {
            east: self.east as f32,
            north: self.north as f32,
        };
        let Point { east, north } = from.there(corner);
        Self {
            east: east.round() as i32,
            north: north.round() as i32,
            turned: (self.turned - from.turned).rem_euclid(360),
        }
    }

    fn sin_cos(self) -> (f32, f32) {
        match self.turned.rem_euclid(360) {
            // Exact, so that nothing drifts between Sectors that face the same way.
            0 => (0.0, 1.0),
            turned => (turned as f32).to_radians().sin_cos(),
        }
    }

    /// Where a point of the neighbour is on the Sector's own map.
    pub fn here(self, there: Point) -> Point {
        let (sin, cos) = self.sin_cos();
        Point {
            east: self.east as f32 + cos * there.east + sin * there.north,
            north: self.north as f32 - sin * there.east + cos * there.north,
        }
    }

    /// Where a point of the Sector is on the neighbour's map.
    pub fn there(self, here: Point) -> Point {
        let (sin, cos) = self.sin_cos();
        let (east, north) = (here.east - self.east as f32, here.north - self.north as f32);
        Point {
            east: cos * east - sin * north,
            north: sin * east + cos * north,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn a_point_is_the_same_on_both_maps(
            east in -9_000..9_000, north in -9_000..9_000, turned in -360..360,
            to_the_east in 0.0_f32..7_000.0, to_the_north in 0.0_f32..6_000.0,
        ) {
            let bearings = Bearings { east, north, turned };
            let there = Point { east: to_the_east, north: to_the_north };
            prop_assert!(bearings.there(bearings.here(there)).distance(there) < 0.02);
        }
    }

    #[test]
    fn a_neighbour_who_faces_east_has_its_north_there() {
        let faces_east = Bearings {
            east: 100,
            north: 200,
            turned: 90,
        };
        let ahead = faces_east.here(Point {
            east: 0.0,
            north: 50.0,
        });
        let there = Point {
            east: 150.0,
            north: 200.0,
        };
        assert!(ahead.distance(there) < 0.01, "{ahead:?}");
    }
}
