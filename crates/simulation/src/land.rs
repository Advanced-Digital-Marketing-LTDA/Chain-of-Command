//! Trees, houses, and what lies in the woods, one by one. They are the same in every war, on the map and on the ground.

use std::f32::consts::PI;

use crate::isthmus::{is_in_square, wandering};
use crate::{Battlefield, Extent, Ground, Isthmus, Place, Point, SeededRandom, Terrain, Tree};

/// Trees grow at most one to a square this wide.
pub(crate) const CELL: i32 = 4;
/// How far each one is from the edge of its square.
const CELL_MARGIN: f32 = 0.5;
const TREE_CHANCE: f32 = 0.45;
/// How many of the other squares have a young tree, in a thicket and elsewhere. So much of the woods is thickets, which
/// are about this wide.
const YOUNG_CHANCES: [f32; 2] = [0.7, 0.2];
const THICKETS: f32 = 0.45;
const A_THICKET: f32 = 30.0;
/// How many of those that are left have a boulder, a stump and a fallen trunk.
const BOULDER_CHANCE: f32 = 0.05;
const STUMP_CHANCE: f32 = 0.04;
const TRUNK_CHANCE: f32 = 0.02;
/// Farmers have cleared most boulders off their fields.
const LEFT_ON_FIELDS: f32 = 0.1;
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

/// Something that lies in the woods and stops a bullet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub at: Point,
    pub kind: LyingKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LyingKind {
    /// How far it reaches from its middle, in metres. It is two thirds as high.
    Boulder(f32),
    Stump,
    /// Half of how long it is, and which way it lies, as a bearing in radians to the right of north.
    Trunk(f32, f32),
}

impl Lying {
    /// How wide a stump and a fallen trunk are to either side.
    const HALF_A_STUMP: f32 = 0.22;
    const HALF_A_TRUNK: f32 = 0.2;
    const BOULDERS: [f32; 2] = [0.5, 1.4];
    /// Half the length of fallen trunks.
    pub(crate) const TRUNKS: [f32; 2] = [2.5, 4.5];
    /// No part of any of them is further from its middle than this.
    pub(crate) const REACHES: f32 = Self::TRUNKS[1] + Self::HALF_A_TRUNK;

    /// How high it is above the ground, in metres.
    pub fn height(self) -> f32 {
        match self.kind {
            LyingKind::Boulder(reach) => reach / 1.5,
            LyingKind::Stump => 0.5,
            LyingKind::Trunk(..) => 0.45,
        }
    }

    /// The closest place on its middle line, and how far it reaches around that.
    pub(crate) fn nearest_to(self, place: Point) -> (Point, f32) {
        match self.kind {
            LyingKind::Boulder(reach) => (self.at, reach),
            LyingKind::Stump => (self.at, Self::HALF_A_STUMP),
            LyingKind::Trunk(half, bearing) => {
                let (sin, cos) = bearing.sin_cos();
                let (east, north) = (place.east - self.at.east, place.north - self.at.north);
                let along = (sin * east + cos * north).clamp(-half, half);
                let nearest = Point {
                    east: self.at.east + sin * along,
                    north: self.at.north + cos * along,
                };
                (nearest, Self::HALF_A_TRUNK)
            }
        }
    }
}

/// What is in one square of the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Obstacle {
    Tree(Tree),
    Lying(Lying),
}

impl Obstacle {
    pub fn at(self) -> Point {
        match self {
            Self::Tree(tree) => tree.at(),
            Self::Lying(it) => it.at,
        }
    }

    pub fn tree(self) -> Option<Tree> {
        match self {
            Self::Tree(tree) => Some(tree),
            Self::Lying(_) => None,
        }
    }

    pub fn lying(self) -> Option<Lying> {
        match self {
            Self::Tree(_) => None,
            Self::Lying(it) => Some(it),
        }
    }

    pub fn moved_to(self, at: Point) -> Self {
        match self {
            Self::Tree(tree) => Self::Tree(Tree {
                x: -at.east,
                z: at.north,
                ..tree
            }),
            Self::Lying(it) => Self::Lying(Lying { at, ..it }),
        }
    }
}

/// What stands in this square, if it is woods.
fn in_the_square(column: i32, row: i32) -> Option<(Obstacle, bool)> {
    let mut random = random_in(column, row);
    let at = Point {
        east: within(column, CELL, CELL_MARGIN, &mut random),
        north: within(row, CELL, CELL_MARGIN, &mut random),
    };
    let tree = |height| {
        Obstacle::Tree(Tree {
            x: -at.east,
            z: at.north,
            height,
        })
    };
    let heights = |of: std::ops::RangeInclusive<f32>, random: &mut SeededRandom| {
        random.between(*of.start(), *of.end())
    };
    let height = heights(Battlefield::TREE_HEIGHTS, &mut random);
    if random.chance(TREE_CHANCE) {
        return Some((tree(height), false));
    }
    let is_in_a_thicket = wandering(at, A_THICKET, 13) < THICKETS;
    let [thick, thin] = YOUNG_CHANCES;
    if random.chance(if is_in_a_thicket { thick } else { thin }) {
        let height = heights(Battlefield::YOUNG_HEIGHTS, &mut random);
        return Some((tree(height), false));
    }
    let lying = |kind| Obstacle::Lying(Lying { at, kind });
    if random.chance(BOULDER_CHANCE) {
        // Most are small.
        let size = random.unit() * random.unit();
        let [small, large] = Lying::BOULDERS;
        let boulder = lying(LyingKind::Boulder(small + (large - small) * size));
        return Some((boulder, random.chance(LEFT_ON_FIELDS)));
    }
    if random.chance(STUMP_CHANCE) {
        return Some((lying(LyingKind::Stump), false));
    }
    random.chance(TRUNK_CHANCE).then(|| {
        let half = random.between(Lying::TRUNKS[0], Lying::TRUNKS[1]);
        (
            lying(LyingKind::Trunk(half, random.between(0.0, PI))),
            false,
        )
    })
}

/// What stands in a square, by its south-western corner, if this is the ground there.
pub(crate) fn what_stands_where(
    corner: Place,
    side: i32,
    ground: impl Fn(Point) -> Option<Ground>,
) -> Vec<Obstacle> {
    let cells = |from: i32| {
        assert!(from % CELL == 0 && side % CELL == 0, "{from} {side}");
        from / CELL..(from + side) / CELL
    };
    let squares =
        cells(corner.east).flat_map(|column| cells(corner.north).map(move |row| (column, row)));
    let all = squares.filter_map(|(column, row)| in_the_square(column, row));
    let there = all.filter(|(it, on_fields)| match ground(it.at()) {
        Some(Ground::Woods) => true,
        Some(Ground::Open) => *on_fields,
        _ => false,
    });
    there.map(|(it, _)| it).collect()
}

impl Terrain {
    /// The trees in a square on the map, by its south-western corner. The corner and the sides are in
    /// steps of 4 metres, so that squares next to each other share no tree.
    pub fn trees(&self, corner: Place, side: i32) -> Vec<Tree> {
        let all = self.what_stands(corner, side).into_iter();
        all.filter_map(Obstacle::tree).collect()
    }

    /// The boulders, stumps and fallen trunks in such a square, by where their middle is.
    pub fn lying(&self, corner: Place, side: i32) -> Vec<Lying> {
        let all = self.what_stands(corner, side).into_iter();
        all.filter_map(Obstacle::lying).collect()
    }

    /// All of these together.
    pub(crate) fn what_stands(&self, corner: Place, side: i32) -> Vec<Obstacle> {
        if self.region.is_some() {
            return Isthmus::get().what_stands(corner, side);
        }
        what_stands_where(corner, side, |at| {
            (self.within(at) == at).then(|| self.exactly(at))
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

    /// A corner that trees can be asked for, also beyond the edges of a Sector.
    fn corner() -> impl Strategy<Value = Place> {
        (-100..1_800, -100..1_600).prop_map(|(east, north)| Place {
            east: east * CELL,
            north: north * CELL,
        })
    }

    fn woods(_: Point) -> Option<Ground> {
        Some(Ground::Woods)
    }

    fn a_ground() -> impl Strategy<Value = Option<Ground>> {
        prop::option::of(prop::sample::select(vec![
            Ground::Open,
            Ground::Woods,
            Ground::Swamp,
            Ground::Ice,
            Ground::Road,
            Ground::Village,
        ]))
    }

    fn lying() -> impl Strategy<Value = Lying> {
        let kind = prop_oneof![
            (0.5..1.4_f32).prop_map(LyingKind::Boulder),
            Just(LyingKind::Stump),
            (2.5..4.5_f32, 0.0..PI).prop_map(|(half, bearing)| LyingKind::Trunk(half, bearing)),
        ];
        (kind, 0.0..100.0_f32, 0.0..100.0_f32).prop_map(|(kind, east, north)| Lying {
            at: Point { east, north },
            kind,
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
        fn squares_next_to_each_other_share_everything_with_the_square_around_them(
            corner in corner(), side in 1..9_i32, parts in 1..5_i32,
        ) {
            let trees = |corner, side| what_stands_where(corner, side * CELL, woods);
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
        fn everything_has_a_square_of_its_own(corner in corner()) {
            const CELLS: i32 = 40;
            let all = what_stands_where(corner, CELLS * CELL, woods);
            let square = |it: &Obstacle| {
                let Point { east, north } = it.at();
                [east, north].map(|it| it.div_euclid(CELL as f32) as i32)
            };
            let mut squares: Vec<_> = all.iter().map(square).collect();
            squares.sort_unstable();
            squares.dedup();
            prop_assert_eq!(squares.len(), all.len());
            let from = [corner.east / CELL, corner.north / CELL];
            for (it, square) in all.iter().zip(all.iter().map(square)) {
                prop_assert!((0..2).all(|it| (from[it]..from[it] + CELLS).contains(&square[it])));
                // None of them stands at the edge.
                let Point { east, north } = it.at();
                let into = [east, north].map(|it| it.rem_euclid(CELL as f32));
                let inner = CELL_MARGIN - 0.001..=CELL as f32 - CELL_MARGIN + 0.001;
                prop_assert!(into.iter().all(|it| inner.contains(it)), "{into:?}");
            }
            let trees: Vec<Tree> = all.iter().filter_map(|it| it.tree()).collect();
            let heights = [Battlefield::TREE_HEIGHTS, Battlefield::YOUNG_HEIGHTS];
            prop_assert!(trees.iter().all(|tree| heights.iter().any(|it| it.contains(&tree.height))));
            let (trees, young): (Vec<Tree>, Vec<Tree>) =
                trees.into_iter().partition(|tree| Battlefield::TREE_HEIGHTS.contains(&tree.height));
            // Light only gets through to young trees here and there.
            prop_assert!(!young.is_empty() && young.len() < all.len() / 2);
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
            let everything = what_stands_where(corner, side * CELL, woods).into_iter();
            let mut expected: Vec<Tree> = everything.filter_map(Obstacle::tree).collect();
            expected.retain(|tree| on_the_map(tree.at()) && ground.exactly(tree.at()) == Ground::Woods);
            prop_assert_eq!(ground.trees(corner, side * CELL), expected);
        }

        #[test]
        fn only_boulders_lie_outside_the_woods_and_nothing_lies_on_ice_roads_or_in_villages(
            corner in corner(), ground in a_ground(),
        ) {
            const SIDE: i32 = 400;
            let all = |ground: Option<Ground>| -> Vec<Lying> {
                let there = what_stands_where(corner, SIDE, |_| ground).into_iter();
                there.filter_map(Obstacle::lying).collect()
            };
            let (here, in_the_woods) = (all(ground), all(Some(Ground::Woods)));
            prop_assert!(here.iter().all(|it| in_the_woods.contains(it)));
            let is_a_boulder = |it: &Lying| matches!(it.kind, LyingKind::Boulder(_));
            match ground {
                Some(Ground::Woods) => {
                    let kinds = [
                        here.iter().any(is_a_boulder),
                        here.iter().any(|it| it.kind == LyingKind::Stump),
                        here.iter().any(|it| matches!(it.kind, LyingKind::Trunk(..))),
                    ];
                    prop_assert_eq!(kinds, [true; 3]);
                }
                Some(Ground::Open) => {
                    prop_assert!(here.iter().all(is_a_boulder));
                    let boulders = in_the_woods.iter().filter(|it| is_a_boulder(it)).count();
                    prop_assert!(here.len() < boulders / 2, "{} of {boulders}", here.len());
                }
                _ => prop_assert!(here.is_empty()),
            }
        }

        /// No other place on it is closer, and none lies further from its middle than it reaches.
        #[test]
        fn the_nearest_place_on_something_is_on_its_middle_line(
            it in lying(), east in -20.0..120.0_f32, north in -20.0..120.0_f32, part in -1.0..=1.0_f32,
        ) {
            let place = Point { east, north };
            let (nearest, around) = it.nearest_to(place);
            prop_assert!(around > 0.0 && nearest.distance(it.at) + around <= Lying::REACHES + 0.01);
            let other = match it.kind {
                LyingKind::Trunk(half, bearing) => Point {
                    east: it.at.east + bearing.sin() * half * part,
                    north: it.at.north + bearing.cos() * half * part,
                },
                _ => it.at,
            };
            prop_assert!(nearest.distance(place) <= other.distance(place) + 0.01);
            prop_assert!(it.nearest_to(nearest).0.distance(nearest) < 0.01);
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
