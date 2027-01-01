//! Trees and houses, one by one. They are the same in every war, on the map and on the ground.

use crate::isthmus::is_in_square;
use crate::{Battlefield, Extent, Ground, Isthmus, Place, Point, SeededRandom, Terrain, Tree};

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
        if self.region.is_some() {
            return Isthmus::get().trees(corner, side);
        }
        trees_where(corner, side, |at| {
            self.within(at) == at && self.exactly(at) == Ground::Woods
        })
    }

    /// Where the houses in a square stand, by its south-western corner.
    pub fn houses(&self, corner: Place, side: i32) -> Vec<Point> {
        if self.region.is_some() {
            return Isthmus::get().houses(corner, side);
        }
        let Extent { wide, deep, .. } = self.extent();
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
    use std::collections::BTreeSet;
    use std::sync::LazyLock;

    use proptest::prelude::*;
    use serde_json::json;

    use super::*;

    fn at(tree: &Tree) -> Point {
        Point {
            east: -tree.x,
            north: tree.z,
        }
    }

    /// A corner that trees can be asked for, also beyond the edges of a Sector.
    fn corner() -> impl Strategy<Value = Place> {
        (-100..1_800, -100..1_600).prop_map(|(east, north)| Place {
            east: east * CELL,
            north: north * CELL,
        })
    }

    fn places(many: std::ops::Range<usize>) -> impl Strategy<Value = Vec<(i32, i32)>> {
        prop::collection::vec((0..Terrain::WIDTH, 0..Terrain::DEPTH), many)
    }

    /// Some ground with roads and areas, one on top of the other.
    fn terrain(areas: Vec<(&str, Vec<(i32, i32)>)>, roads: &[Vec<(i32, i32)>]) -> Terrain {
        let area = |(ground, corners)| json!({"ground": ground, "corners": corners});
        let areas: Vec<_> = areas.into_iter().map(area).collect();
        let text = json!({
            "headquarters": [0, 0], "towns": [], "names": [], "areas": areas, "roads": roads,
            "rivers": [], "trenches": [], "main_trenches": 0, "main_roads": [0, 0], "hills": [],
            "telephones": [],
        });
        let mut terrain: Terrain = serde_json::from_value(text).expect("it is in order");
        terrain.survey();
        terrain
    }

    type Areas = Vec<(&'static str, Vec<(i32, i32)>)>;

    fn areas() -> impl Strategy<Value = Areas> {
        let ground = prop::sample::select(vec!["Open", "Woods", "Village", "Village", "Ice"]);
        prop::collection::vec((ground, places(3..6)), 0..5)
    }

    fn roads() -> impl Strategy<Value = Vec<Vec<(i32, i32)>>> {
        prop::collection::vec(places(2..4), 0..3)
    }

    /// The houses of a Sector that is one village without roads.
    static ONE_VILLAGE: LazyLock<Vec<Point>> = LazyLock::new(|| {
        let (east, north) = (Terrain::WIDTH, Terrain::DEPTH);
        let everywhere = vec![(-1, -1), (east, -1), (east, north), (-1, north)];
        terrain(vec![("Village", everywhere)], &[]).houses(Place::default(), Terrain::WIDTH)
    });

    proptest! {
        #[test]
        fn squares_next_to_each_other_share_all_their_trees_with_the_square_around_them(
            corner in corner(), side in 1..9_i32, parts in 1..5_i32,
        ) {
            let trees = |corner, side| trees_where(corner, side * CELL, |_| true);
            let whole = trees(corner, side * parts);
            let mut in_parts = Vec::new();
            for (east, north) in (0..parts).flat_map(|east| (0..parts).map(move |north| (east, north))) {
                let [east, north] = [east, north].map(|it| it * side * CELL);
                in_parts.extend(trees(Place { east: corner.east + east, north: corner.north + north }, side));
            }
            prop_assert_eq!(whole.len(), in_parts.len());
            prop_assert!(whole.iter().all(|tree| in_parts.contains(tree)));
        }

        #[test]
        fn each_tree_has_a_square_of_its_own(corner in corner()) {
            const CELLS: i32 = 40;
            let trees = trees_where(corner, CELLS * CELL, |_| true);
            let square = |tree: &Tree| {
                let Point { east, north } = at(tree);
                [east, north].map(|it| it.div_euclid(CELL as f32) as i32)
            };
            let mut squares: Vec<_> = trees.iter().map(square).collect();
            squares.sort_unstable();
            squares.dedup();
            prop_assert_eq!(squares.len(), trees.len());
            let from = [corner.east / CELL, corner.north / CELL];
            for (tree, square) in trees.iter().zip(trees.iter().map(square)) {
                prop_assert!((0..2).all(|it| (from[it]..from[it] + CELLS).contains(&square[it])));
                // None of them stands at the edge.
                let Point { east, north } = at(tree);
                let into = [east, north].map(|it| it.rem_euclid(CELL as f32));
                let inner = CELL_MARGIN - 0.001..=CELL as f32 - CELL_MARGIN + 0.001;
                prop_assert!(into.iter().all(|it| inner.contains(it)), "{into:?}");
                prop_assert!(Battlefield::TREE_HEIGHTS.contains(&tree.height));
            }
            // By chance, some squares have one and no two squares are alike.
            let all = (CELLS * CELLS) as f32;
            let by_chance = 6.0 * (all * TREE_CHANCE * (1.0 - TREE_CHANCE)).sqrt();
            prop_assert!((trees.len() as f32 - all * TREE_CHANCE).abs() < by_chance, "{}", trees.len());
            let mut heights: Vec<u32> = trees.iter().map(|tree| tree.height.to_bits()).collect();
            heights.sort_unstable();
            heights.dedup();
            prop_assert!(trees.len() - heights.len() < 20, "{} of {}", heights.len(), trees.len());
        }

        #[test]
        fn trees_grow_wherever_there_are_woods_and_nowhere_else(
            areas in areas(), roads in roads(), corner in corner(), side in 1..60_i32,
        ) {
            let ground = terrain(areas, &roads);
            let on_the_map = |at: Point| {
                (0.0..=(Terrain::WIDTH - 1) as f32).contains(&at.east)
                    && (0.0..=(Terrain::DEPTH - 1) as f32).contains(&at.north)
            };
            let mut expected = trees_where(corner, side * CELL, |_| true);
            expected.retain(|tree| on_the_map(at(tree)) && ground.exactly(at(tree)) == Ground::Woods);
            prop_assert_eq!(ground.trees(corner, side * CELL), expected);
        }

        #[test]
        fn houses_stand_in_the_villages_beside_the_roads(areas in areas(), roads in roads()) {
            let ground = terrain(areas, &roads);
            let mut expected = ONE_VILLAGE.clone();
            expected.retain(|at| {
                ground.exactly(*at) == Ground::Village && ground.away_from_roads(*at) > FROM_THE_ROAD
            });
            prop_assert_eq!(ground.houses(Place::default(), Terrain::WIDTH), expected);
        }
    }

    #[test]
    fn a_village_has_a_house_in_every_square_and_none_close_to_another() {
        let mut squares = BTreeSet::new();
        for house in ONE_VILLAGE.iter() {
            let into = [house.east, house.north].map(|it| it.rem_euclid(HOUSES_APART as f32));
            // At least 20 metres from the next one, as each is half of that from the edge of its square.
            let inner = 9.99..=HOUSES_APART as f32 - 9.99;
            assert!(into.iter().all(|it| inner.contains(it)), "{house:?}");
            squares.insert([house.east, house.north].map(|it| it as i32 / HOUSES_APART));
        }
        let whole = [Terrain::WIDTH, Terrain::DEPTH].map(|it| it / HOUSES_APART);
        let all = (0..whole[0]).flat_map(|east| (0..whole[1]).map(move |north| [east, north]));
        assert!(ONE_VILLAGE.len() == squares.len() && squares.into_iter().eq(all));
    }
}
