//! The ground far away: the shapes of hills, woods and shores, without single trees.

use crate::{Battlefield, Ground, Isthmus, Place, Point};

use super::map::cover_number;
use super::piece::{Paint, bytes};
use super::region::{Extent, REGIONS};

/// One large square of ground as it looks from afar, measured from its south-western corner. Beyond the edge
/// of the map, the ground goes on as in a mirror.
#[derive(Clone, Debug, PartialEq)]
pub struct Far {
    pub corner: Place,
    /// `Far::POINTS` from west to east, then the same further north. Woods are as high as their trees.
    pub heights: Vec<f32>,
    /// How far it rises in a metre to the east and to the north, at the same points.
    pub slopes: Vec<[f32; 2]>,
    /// `Far::PIXELS` on each side, three bytes each, from the north-west to the south-east.
    pub picture: Vec<u8>,
}

impl Far {
    /// Its side in metres.
    pub const SIDE: i32 = 2_000;
    /// Heights are taken this far apart, in metres, and so many on each side.
    pub const APART: i32 = 50;
    pub const POINTS: i32 = Self::SIDE / Self::APART + 1;
    pub const PIXELS: i32 = 125;

    /// The square with this south-western corner. The colors are for woods, open ground, swamp, ice and
    /// villages.
    pub fn new(corner: Place, colors: &[Paint; 5]) -> Self {
        let isthmus = Isthmus::get();
        let at = |east: f32, north: f32| Point {
            east: corner.east as f32 + east,
            north: corner.north as f32 + north,
        };
        // One more on every side, for the slopes at the edges.
        let wide = Self::POINTS + 2;
        let around: Vec<f32> = (0..wide * wide)
            .map(|index| {
                let metres = |point: i32| ((point - 1) * Self::APART) as f32;
                isthmus.height_from_afar(at(metres(index % wide), metres(index / wide)))
            })
            .collect();
        let points = (0..Self::POINTS * Self::POINTS)
            .map(|index| ((index / Self::POINTS + 1) * wide + index % Self::POINTS + 1) as usize);
        let rises = |index: usize, by: usize| {
            (around[index + by] - around[index - by]) / (2 * Self::APART) as f32
        };
        let metres = Self::SIDE as f32 / Self::PIXELS as f32;
        let picture = (0..Self::PIXELS * Self::PIXELS).flat_map(|index| {
            let (column, row) = (index % Self::PIXELS, index / Self::PIXELS);
            let middle = |pixel: i32| (pixel as f32 + 0.5) * metres;
            let there = Isthmus::mirrored(at(middle(column), middle(Self::PIXELS - 1 - row)));
            bytes(colors[cover_number(isthmus.on_a_map(there, metres))], 1.0)
        });
        Self {
            corner,
            heights: points.clone().map(|index| around[index]).collect(),
            slopes: points
                .map(|index| [rises(index, 1), rises(index, wide as usize)])
                .collect(),
            picture: picture.collect(),
        }
    }
}

impl Isthmus {
    /// This place, or the one on the map that it mirrors.
    pub(super) fn mirrored(at: Point) -> Point {
        let region = REGIONS[Extent::of(at)];
        let back = |at: f32, from: i32, far: i32| {
            let (from, far) = (from as f32, far as f32);
            from + (far - (far - (at - from).abs()).abs()).abs()
        };
        region.inside(Point {
            east: back(at.east, region.corner.east, region.wide),
            north: back(at.north, region.corner.north, region.deep),
        })
    }

    /// How high the ground looks from afar, where nobody sees between the trees. At the edge of the woods it
    /// is in between.
    pub(super) fn height_from_afar(&self, at: Point) -> f32 {
        let trees = Battlefield::TREE_HEIGHTS;
        let half = Far::APART as f32 / 2.0;
        let sides = [(-half, -half), (-half, half), (half, -half), (half, half)];
        let woods = sides.iter().filter(|(east, north)| {
            let there = Point {
                east: at.east + east,
                north: at.north + north,
            };
            self.mostly(Self::mirrored(there)) == Ground::Woods
        });
        let share = woods.count() as f32 / sides.len() as f32;
        self.height_on_maps(Self::mirrored(at))
            + f32::midpoint(*trees.start(), *trees.end()) * share
    }
}
