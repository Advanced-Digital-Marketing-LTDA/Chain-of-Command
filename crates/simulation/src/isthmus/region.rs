//! The grounds that the war is fought on. Each is a rectangle of the same map, with nothing between them.

use crate::{Place, Point};

/// A rectangle of ground, in whole blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    /// Its south-western corner.
    pub corner: Place,
    /// How far it reaches from west to east and from south to north, in metres.
    pub wide: i32,
    pub deep: i32,
}

/// The side of the blocks that the ground is packed in, in metres.
pub(crate) const BLOCK: i32 = 2_000;

const fn extent(east: i32, north: i32, wide: i32, deep: i32) -> Extent {
    assert!(east % BLOCK == 0 && north % BLOCK == 0 && wide % BLOCK == 0 && deep % BLOCK == 0);
    Extent {
        corner: Place { east, north },
        wide,
        deep,
    }
}

/// The south from Helsinki to Lake Ladoga, Ladoga Karelia, Kainuu, Salla and Petsamo. Everything is
/// measured from the south-western corner of the Karelian Isthmus.
pub const REGIONS: [Extent; 5] = [
    extent(-200_000, 0, 340_000, 104_000),
    extent(112_000, 138_000, 142_000, 178_000),
    extent(10_000, 428_000, 116_000, 158_000),
    extent(-38_000, 714_000, 126_000, 102_000),
    extent(28_000, 982_000, 146_000, 112_000),
];

impl Extent {
    /// The nearest place that is on it.
    pub fn inside(self, at: Point) -> Point {
        let clamp = |metres: f32, from: i32, far: i32| {
            metres.clamp(from as f32, (from + far) as f32 - 1.0)
        };
        Point {
            east: clamp(at.east, self.corner.east, self.wide),
            north: clamp(at.north, self.corner.north, self.deep),
        }
    }

    pub fn has(self, at: Point) -> bool {
        self.inside(at) == at
    }

    /// Of squares this wide, the column and the row that this is in, or the nearest there is.
    pub(crate) fn square(self, at: Point, side: i32) -> (i32, i32) {
        let at = self.inside(at);
        (
            (at.east - self.corner.east as f32) as i32 / side,
            (at.north - self.corner.north as f32) as i32 / side,
        )
    }

    /// The region that this is in, or that is closest to it.
    pub fn around(at: Point) -> Self {
        REGIONS[Self::of(at)]
    }

    /// The number of the region that this is in, or that is closest to it.
    pub(crate) fn of(at: Point) -> usize {
        let mut nearest = (0, f32::INFINITY);
        for (number, region) in REGIONS.into_iter().enumerate() {
            let away = region.inside(at).distance(at);
            if away == 0.0 {
                return number;
            }
            if away < nearest.1 {
                nearest = (number, away);
            }
        }
        nearest.0
    }
}
