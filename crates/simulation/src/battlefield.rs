use serde::{Deserialize, Serialize};

use crate::{Point, SeededRandom, Works};

/// Trees grow at most one to a square cell this wide, in metres.
const CELL: f32 = 4.0;
/// Keeps each tree this far inside its cell, so neighbours never overlap.
const CELL_MARGIN: f32 = 0.5;
const CELLS_PER_SIDE: i16 = 50;
const TREE_CHANCE: f32 = 0.45;

/// The ground the lower Posts fight over, centred on the origin. Distances are in metres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battlefield {
    trees: Vec<Tree>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub x: f32,
    pub z: f32,
    pub height: f32,
}

impl Tree {
    /// How much of the trees are pines.
    const PINES: f32 = 0.3;

    pub(crate) fn at(&self) -> Point {
        Point {
            east: -self.x,
            north: self.z,
        }
    }

    /// Young trees are all spruces, because pines don't grow in the shade of others.
    pub fn is_a_pine(&self) -> bool {
        // Only so many digits, because the same tree is known by slightly different numbers.
        let own = (self.height * 1_000.0).rem_euclid(1.0);
        self.height >= *Battlefield::TREE_HEIGHTS.start() && own < Self::PINES
    }

    /// How wide its trunk is to either side.
    pub fn half_a_trunk(&self) -> f32 {
        const OF_ITS_HEIGHT: f32 = 0.025;
        self.height * OF_ITS_HEIGHT
    }

    /// How far its branches are so dense that nobody sees through them, this high above its foot.
    pub(crate) fn hides(&self, above: f32) -> f32 {
        /// The branches of a pine begin this far up, and where they reach furthest.
        const BARE: f32 = 0.38;
        const WIDEST: f32 = 0.62;
        let up = above / self.height;
        if !(0.0..1.0).contains(&up) {
            return 0.0;
        }
        let wide = if !self.is_a_pine() {
            0.17 * (1.0 - up)
        } else if up < BARE {
            return self.half_a_trunk();
        } else {
            0.17 * ((up - BARE) / (WIDEST - BARE)).min((1.0 - up) / (1.0 - WIDEST))
        };
        (wide * self.height).max(self.half_a_trunk())
    }
}

impl Battlefield {
    /// Length of each side.
    pub const SIDE: f32 = CELL * CELLS_PER_SIDE as f32;
    /// Width of the open field between the two tree lines.
    pub const FIELD_WIDTH: f32 = 48.0;
    pub const TREE_HEIGHTS: std::ops::RangeInclusive<f32> = 5.0..=11.0;
    /// The trees that grow up between them.
    pub const YOUNG_HEIGHTS: std::ops::RangeInclusive<f32> = 1.2..=4.0;

    pub fn generate(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut trees = Vec::new();
        for row in 0..CELLS_PER_SIDE {
            for column in 0..CELLS_PER_SIDE {
                let tree = Tree {
                    x: place_in_cell(column, &mut random),
                    z: place_in_cell(row, &mut random),
                    height: random.between(*Self::TREE_HEIGHTS.start(), *Self::TREE_HEIGHTS.end()),
                };
                let grows = random.chance(TREE_CHANCE);
                let in_the_field = tree.z.abs() <= Self::FIELD_WIDTH / 2.0;
                if grows && !in_the_field && !Works::cleared(tree.x, tree.z) {
                    trees.push(tree);
                }
            }
        }
        Self { trees }
    }

    pub fn trees(&self) -> &[Tree] {
        &self.trees
    }
}

fn place_in_cell(index: i16, random: &mut SeededRandom) -> f32 {
    let cell_start = f32::from(index) * CELL - Battlefield::SIDE / 2.0;
    cell_start + random.between(CELL_MARGIN, CELL - CELL_MARGIN)
}
