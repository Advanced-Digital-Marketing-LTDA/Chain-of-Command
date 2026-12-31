//! Trees and houses, one by one. They are the same in every war, on the map and on the ground.

use crate::isthmus::is_in_square;
use crate::{Battlefield, Ground, Isthmus, Place, Point, SeededRandom, Terrain, Tree};

/// Trees grow at most one to a square this wide.
pub(crate) const CELL: i32 = 4;
/// How far each one is from the edge of its square.
const CELL_MARGIN: f32 = 0.5;
const TREE_CHANCE: f32 = 0.45;
/// Houses stand about this far apart, and this far from the middle of a road.
const HOUSES_APART: i32 = 45;
const FROM_THE_ROAD: f32 = 9.0;
const SEED: u64 = 1939;

/// The same random numbers for the same square, wherever one looks from.
fn random_in(column: i32, row: i32) -> SeededRandom {
    let square = (i64::from(column) * 100_003 + i64::from(row)).cast_unsigned();
    SeededRandom::new(SEED ^ square.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// Somewhere in a square this wide, but not at its edge.
fn within(cell: i32, side: i32, margin: f32, random: &mut SeededRandom) -> f32 {
    (cell * side) as f32 + random.between(margin, side as f32 - margin)
}

/// The trees in a square of woods, by its south-western corner, where they can grow.
pub(crate) fn trees_where(corner: Place, side: i32, can: impl Fn(Point) -> bool) -> Vec<Tree> {
    let cells = |from: i32| {
        assert!(from % CELL == 0 && side % CELL == 0, "{from} {side}");
        from / CELL..(from + side) / CELL
    };
    let mut trees = Vec::new();
    for column in cells(corner.east) {
        for row in cells(corner.north) {
            let mut random = random_in(column, row);
            let at = Point {
                east: within(column, CELL, CELL_MARGIN, &mut random),
                north: within(row, CELL, CELL_MARGIN, &mut random),
            };
            let heights = Battlefield::TREE_HEIGHTS;
            let height = random.between(*heights.start(), *heights.end());
            if random.chance(TREE_CHANCE) && can(at) {
                trees.push(Tree {
                    x: -at.east,
                    z: at.north,
                    height,
                });
            }
        }
    }
    trees
}

impl Terrain {
    /// The trees in a square on the map, by its south-western corner. The corner and the sides are in
    /// steps of 4 metres, so that squares next to each other share no tree.
    pub fn trees(&self, corner: Place, side: i32) -> Vec<Tree> {
        if self.is_isthmus {
            return Isthmus::get().trees(corner, side);
        }
        trees_where(corner, side, |at| {
            self.within(at) == at && self.exactly(at) == Ground::Woods
        })
    }

    /// Where the houses in a square stand, by its south-western corner.
    pub fn houses(&self, corner: Place, side: i32) -> Vec<Point> {
        if self.is_isthmus {
            return Isthmus::get().houses(corner, side);
        }
        let (wide, deep) = self.size();
        let cells = |from: i32, all: i32| {
            from.max(0) / HOUSES_APART..((from + side) / HOUSES_APART + 1).min(all / HOUSES_APART)
        };
        let mut houses = Vec::new();
        for column in cells(corner.east, wide) {
            for row in cells(corner.north, deep) {
                let mut random = random_in(column, row);
                let at = Point {
                    east: within(column, HOUSES_APART, 10.0, &mut random),
                    north: within(row, HOUSES_APART, 10.0, &mut random),
                };
                if is_in_square(at, corner, side)
                    && self.exactly(at) == Ground::Village
                    && self.away_from_roads(at) > FROM_THE_ROAD
                {
                    houses.push(at);
                }
            }
        }
        houses
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Land;

    #[test]
    fn squares_next_to_each_other_share_all_their_trees_with_the_square_around_them() {
        let corner = |east, north| Place { east, north };
        let mut quarters: Vec<Tree> = Vec::new();
        for (east, north) in [(600, 1_200), (600, 1_300), (700, 1_200), (700, 1_300)] {
            quarters.extend(Land::summa().ground.trees(corner(east, north), 100));
        }
        let whole = Land::summa()
            .setting()
            .ground
            .trees(corner(600, 1_200), 200);
        assert!(whole.len() > 300 && whole.len() == quarters.len());
        assert!(whole.iter().all(|tree| quarters.contains(tree)));
        for tree in &whole {
            assert!((600.0..800.0).contains(&-tree.x) && (1_200.0..1_400.0).contains(&tree.z));
        }
    }

    #[test]
    fn trees_grow_only_in_the_woods_of_the_map() {
        // Across a trench, a road and the fields.
        let corner = Place {
            east: 1_500,
            north: 2_100,
        };
        let trees = Land::summa().setting().ground.trees(corner, 600);
        assert!(!trees.is_empty());
        for tree in trees {
            let at = Point {
                east: -tree.x,
                north: tree.z,
            };
            assert_eq!(Land::summa().ground.exactly(at), Ground::Woods);
        }
    }

    #[test]
    fn houses_stand_in_the_village_and_beside_the_road() {
        let houses = Land::summa()
            .setting()
            .ground
            .houses(Place::default(), 7_000);
        assert!((20..60).contains(&houses.len()), "{}", houses.len());
        for (index, house) in houses.iter().enumerate() {
            assert_eq!(Land::summa().ground.exactly(*house), Ground::Village);
            assert!(Land::summa().ground.away_from_roads(*house) > FROM_THE_ROAD);
            assert!(houses[..index].iter().all(|it| it.distance(*house) >= 20.0));
        }
    }
}
