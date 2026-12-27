use serde::{Deserialize, Serialize};

use crate::{SeededRandom, Works};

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

impl Battlefield {
    /// Length of each side.
    pub const SIDE: f32 = CELL * CELLS_PER_SIDE as f32;
    /// Width of the open field between the two tree lines.
    pub const FIELD_WIDTH: f32 = 48.0;
    pub const TREE_HEIGHTS: std::ops::RangeInclusive<f32> = 5.0..=11.0;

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
                let grows = random.unit() < TREE_CHANCE;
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
