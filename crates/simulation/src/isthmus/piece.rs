//! The ground in the square pieces that it is drawn in.

use crate::land::LyingKind;
use crate::{Ground, Isthmus, Place, Point, Surface};

/// A color as red, green and blue from 0 to 1.
pub type Paint = [f32; 3];

/// One square of ground with all that stands on it. It is measured from its south-western corner, so that
/// everything in it is exact.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub corner: Place,
    /// `Piece::POINTS` from west to east, then the same further north.
    pub heights: Vec<f32>,
    /// How steep the ground is at the same points: how far it rises in a metre to the east and to the
    /// north.
    pub slopes: Vec<[f32; 2]>,
    /// One pixel for each metre, three bytes each, from the north-west to the south-east.
    pub picture: Vec<u8>,
    /// Where they stand to the east and to the north, how high the ground is and how tall they are.
    pub spruces: Vec<[f32; 4]>,
    pub pines: Vec<[f32; 4]>,
    /// The same for what lies on the ground, without how tall it is.
    pub lying: Vec<([f32; 3], LyingKind)>,
}

/// How much steeper slopes look in the picture than they are.
const STEEPER: f32 = 1.0;

impl Surface {
    /// Its number among the colors for pictures: woods, open ground, swamp, ice, villages, roads, rivers and
    /// railways.
    fn color(self) -> usize {
        match self {
            Self::Ground(Ground::Woods) => 0,
            Self::Ground(Ground::Open) => 1,
            Self::Ground(Ground::Swamp) => 2,
            Self::Ground(Ground::Ice) => 3,
            Self::Ground(Ground::Village) => 4,
            Self::Ground(Ground::Road) => 5,
            Self::River => 6,
            Self::Railway => 7,
        }
    }
}

/// How light the ground is for its slope, where 1 is flat ground. Slopes that face the north-west are
/// lighter, like hills on a map.
pub(super) fn shade(here: f32, west: f32, north: f32) -> f32 {
    let falls = (here - west) + (here - north);
    (1.0 + STEEPER * falls).clamp(0.6, 1.1)
}

pub(super) fn bytes(color: Paint, shade: f32) -> [u8; 3] {
    color.map(|part| (part * shade * 255.0).round() as u8)
}

impl Piece {
    /// Its side in metres.
    pub const SIDE: i32 = 100;
    /// Heights are taken this far apart, in metres, and so many on each side.
    pub const APART: i32 = 4;
    pub const POINTS: i32 = Self::SIDE / Self::APART + 1;

    /// The piece with this south-western corner. The colors are in the order of `Surface::color`.
    pub fn new(corner: Place, colors: &[Paint; 8]) -> Self {
        let isthmus = Isthmus::get();
        let at = |east: f32, north: f32| Point {
            east: corner.east as f32 + east,
            north: corner.north as f32 + north,
        };
        let points = || (0..Self::POINTS).map(|index| (index * Self::APART) as f32);
        let grid = || points().flat_map(move |north| points().map(move |east| (east, north)));
        let height = |(east, north)| isthmus.height(at(east, north));
        let slope = |(east, north)| {
            let half = Self::APART as f32 / 2.0;
            let rises = |from, to| (height(to) - height(from)) / Self::APART as f32;
            [
                rises((east - half, north), (east + half, north)),
                rises((east, north - half), (east, north + half)),
            ]
        };
        let drawn = |at: Point| {
            let (east, north) = (f64::from(at.east), f64::from(at.north));
            [
                (east - f64::from(corner.east)) as f32,
                (north - f64::from(corner.north)) as f32,
                isthmus.drawn_height(east, north),
            ]
        };
        let stands = isthmus.what_stands(corner, Self::SIDE);
        let trees = |pines: bool| {
            let trees = stands.iter().filter_map(|it| it.tree());
            let trees = trees.filter(|tree| tree.is_a_pine() == pines);
            let drawn = trees.map(|tree| {
                let [east, north, ground] = drawn(tree.at());
                [east, north, ground, tree.height]
            });
            drawn.collect()
        };
        let lying = stands.iter().filter_map(|it| it.lying());
        Self {
            corner,
            heights: grid().map(height).collect(),
            slopes: grid().map(slope).collect(),
            picture: isthmus.picture(corner, colors),
            spruces: trees(false),
            pines: trees(true),
            lying: lying.map(|it| (drawn(it.at), it.kind)).collect(),
        }
    }
}

impl Isthmus {
    /// How high the ground is drawn here: flat triangles between the points of the pieces.
    pub fn drawn_height(&self, east: f64, north: f64) -> f32 {
        let apart = f64::from(Piece::APART);
        let (column, row) = ((east / apart).floor(), (north / apart).floor());
        let (right, above) = ((east / apart - column) as f32, (north / apart - row) as f32);
        let height = |across: f64, up: f64| {
            self.height(Point {
                east: ((column + across) * apart) as f32,
                north: ((row + up) * apart) as f32,
            })
        };
        let (east_of_it, north_of_it) = (height(1.0, 0.0), height(0.0, 1.0));
        if right + above <= 1.0 {
            let here = height(0.0, 0.0);
            here + right * (east_of_it - here) + above * (north_of_it - here)
        } else {
            let far = height(1.0, 1.0);
            far + (1.0 - right) * (north_of_it - far) + (1.0 - above) * (east_of_it - far)
        }
    }

    fn picture(&self, corner: Place, colors: &[Paint; 8]) -> Vec<u8> {
        let side = Piece::SIDE;
        let at = |east: i32, north: i32, aside: (f32, f32)| Point {
            east: (corner.east + east) as f32 + aside.0,
            north: (corner.north + north) as f32 + aside.1,
        };
        let mut picture = Vec::with_capacity((side * side * 3) as usize);
        for north in (0..side).rev() {
            for east in 0..side {
                // The middle of what is at its four quarters, so that edges are smooth.
                let quarters = [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)];
                let mut mixed = [0.0; 3];
                for aside in quarters {
                    let color = colors[self.exactly(at(east, north, aside)).color()];
                    mixed = std::array::from_fn(|part| mixed[part] + color[part] / 4.0);
                }
                picture.extend(bytes(mixed, 1.0));
            }
        }
        picture
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Until it is as light or as dark as ground can be. Heights are in quarters of a metre, which floats
        /// add up without rounding.
        #[test]
        fn the_steeper_a_slope_the_lighter_or_darker_it_is(
            here in 0..2_000_i32, west in -300..300_i32, north in -300..300_i32, steeper in 2..10_i32,
        ) {
            let light = |times: i32| {
                let height = |by: i32| (here + times * by) as f32 / 4.0;
                shade(height(0), height(west), height(north))
            };
            let (flat, slight, steep) = (light(0), light(1), light(steeper));
            prop_assert!((flat - 1.0).abs() < 0.001);
            let is_between = (flat.min(steep)..=flat.max(steep)).contains(&slight);
            prop_assert!(is_between, "{flat} {slight} {steep}");
            // Both sides fall away, so the slope looks to the north-west.
            if west + north != 0 {
                prop_assert_eq!(slight > flat, west + north < 0);
            }
        }
    }
}
