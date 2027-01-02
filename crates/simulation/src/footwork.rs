//! How men get from one place to the next. Each goes in his own way, around trees and houses, and with
//! enemies close by his squad runs from cover to cover while the others lie in the snow.

use std::ops::RangeInclusive;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::scene::Standing;
use crate::terrain::Point;
use crate::{Extent, Formation, Place, Side, Terrain, UnitBattle};

/// Groups with an enemy this close go in rushes, in metres.
pub(crate) const RUSHES_WITHIN: f32 = 300.0;
/// Only this close to the player do men look where they step. Nobody can see it from further away.
pub(crate) const LOOKS_WITHIN: f32 = 500.0;
/// The fastest that anyone runs, in metres a second.
pub(crate) const FASTEST: f32 = 4.0;

/// Squads of a group take turns to run, so many of them, or two if the group is too fast for that.
const TAKE_TURNS: u64 = 3;
const TOO_FAST: f32 = 1.3 * UnitBattle::SECONDS as f32;
/// A group that is moved further than this at once hasn't walked there.
const NO_WALK: f32 = 5.0 * UnitBattle::SECONDS as f32;
/// Whoever is this far behind runs even if it isn't his turn.
const FAR_BEHIND: f32 = 8.0;
/// How far a man looks for cover from where he wants to be, on the way and once he is there.
const COVER_WITHIN: f32 = 4.0;
const COVER_BESIDE: f32 = 2.5;

/// How far a squad and each of its men drift ahead, back and to the side on the march.
const SQUAD_DRIFTS: f32 = 5.0;
const MAN_DRIFTS: f32 = 1.2;

/// How close men get to the middle of a trunk and of a house.
const TRUNK: f32 = 0.4;
const HOUSE: f32 = 4.6;
/// How far behind a trunk someone kneels.
const BEHIND_A_TRUNK: f32 = 0.8;
/// The way around something leads this far to either side of where he wanted to go.
const ASIDE: [f32; 11] = [0.0, 0.8, -0.8, 1.6, -1.6, 2.8, -2.8, 4.5, -4.5, 7.0, -7.0];
/// The trees of so many metres by as many are kept together.
const PATCH: i32 = 20;

/// How someone keeps himself where he stops.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stance {
    #[default]
    Up,
    Kneels,
    Lies,
}

/// One man's next five seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stride {
    pub to: Point,
    /// When he sets off and when he is there, as parts of that time.
    pub sets_off: f32,
    pub arrives: f32,
    /// What he does there.
    pub then: Stance,
}

/// What a man knows about where his group goes.
pub(crate) struct March<'a> {
    pub ground: &'a Terrain,
    pub formation: &'a Formation,
    /// Where the middle of the group was five seconds ago.
    pub from: Point,
    pub now: u64,
    /// Whether enemies are close.
    pub in_danger: bool,
    /// Whether the player could see where he steps.
    pub is_close: bool,
    /// Where shells have left holes.
    pub holes: &'a [Point],
}

/// Always the same number from 0 to 1 for these two.
pub(crate) fn own(one: usize, other: usize) -> f32 {
    let mut mixed = (one as u64 * 7_919 + other as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    // Without this, numbers in a row would always be the same distance apart.
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (mixed >> 44) as f32 / (1 << 20) as f32
}

/// How far ahead and to the right it is from here to there, for someone who looks along this bearing.
fn seen_along(bearing: f32, from: Point, to: Point) -> (f32, f32) {
    let (sin, cos) = bearing.sin_cos();
    let (east, north) = (to.east - from.east, to.north - from.north);
    (sin * east + cos * north, cos * east - sin * north)
}

pub(crate) fn beside(at: Point, bearing: f32, ahead: f32, right: f32) -> Point {
    let (sin, cos) = bearing.sin_cos();
    Point {
        east: at.east + sin * ahead + cos * right,
        north: at.north + cos * ahead - sin * right,
    }
}

/// So many patches to each side are kept in one block, which is there once someone comes close to it.
const PATCHES: i32 = 25;
const BLOCK: i32 = 500;
const _: () = assert!(BLOCK == PATCH * PATCHES);
/// Everything closer than this to a wall counts as the same house.
const ALL_OF_A_HOUSE: f32 = 10.0;

/// The trunks in a patch, by where they stand.
type Patch = OnceLock<Vec<Point>>;

#[derive(Debug)]
struct Block {
    houses: Vec<Point>,
    trees: Vec<Patch>,
}

/// Trunks and houses, which are worked out once someone comes close to them.
#[derive(Debug, Default)]
pub(crate) struct Obstacles {
    corner: Place,
    columns: i32,
    rows: i32,
    blocks: Vec<OnceLock<Block>>,
}

impl Obstacles {
    /// On a whole map.
    pub fn on(extent: Extent) -> Self {
        let (columns, rows) = (extent.wide / BLOCK, extent.deep / BLOCK);
        Self {
            corner: extent.corner,
            columns,
            rows,
            blocks: (0..columns * rows).map(|_| OnceLock::new()).collect(),
        }
    }
}

/// The numbers of the squares this wide that are so close to a place, without those off the map.
fn squares_near(middle: f32, within: f32, side: i32, count: i32) -> RangeInclusive<i32> {
    let square = |metres: f32| (metres / side as f32).floor() as i32;
    square(middle - within).max(0)..=square(middle + within).min(count - 1)
}

fn block(ground: &Terrain, column: i32, row: i32) -> &Block {
    let all = ground.obstacles();
    all.blocks[(row * all.columns + column) as usize].get_or_init(|| {
        let corner = Place {
            east: all.corner.east + column * BLOCK,
            north: all.corner.north + row * BLOCK,
        };
        Block {
            houses: ground.houses(corner, BLOCK),
            trees: (0..PATCHES * PATCHES).map(|_| Patch::new()).collect(),
        }
    })
}

/// The middle of each house this close to a place.
fn houses_near(ground: &Terrain, at: Point, within: f32) -> impl Iterator<Item = Point> {
    let all = ground.obstacles();
    let columns = squares_near(at.east - all.corner.east as f32, within, BLOCK, all.columns);
    let rows = squares_near(at.north - all.corner.north as f32, within, BLOCK, all.rows);
    let blocks = columns.flat_map(move |column| rows.clone().map(move |row| (column, row)));
    let houses = blocks.flat_map(move |(column, row)| block(ground, column, row).houses.iter());
    houses
        .copied()
        .filter(move |house| house.distance(at) <= within)
}

fn trees_of(ground: &Terrain, column: i32, row: i32) -> &[Point] {
    let its_block = block(ground, column / PATCHES, row / PATCHES);
    let patch = row % PATCHES * PATCHES + column % PATCHES;
    its_block.trees[patch as usize].get_or_init(|| {
        let corner = Place {
            east: ground.obstacles().corner.east + column * PATCH,
            north: ground.obstacles().corner.north + row * PATCH,
        };
        let trees = ground.trees(corner, PATCH).into_iter();
        let on_the_map = trees.map(|tree| Point {
            east: -tree.x,
            north: tree.z,
        });
        on_the_map.collect()
    })
}

/// The trunks this close to a place.
fn trunks_near(ground: &Terrain, at: Point, within: f32) -> impl Iterator<Item = Point> {
    let all = ground.obstacles();
    let columns = squares_near(
        at.east - all.corner.east as f32,
        within,
        PATCH,
        all.columns * PATCHES,
    );
    let rows = squares_near(
        at.north - all.corner.north as f32,
        within,
        PATCH,
        all.rows * PATCHES,
    );
    let trees = columns.flat_map(move |column| {
        let rows = rows.clone();
        rows.flat_map(move |row| trees_of(ground, column, row).iter().copied())
    });
    trees.filter(move |tree| tree.distance(at) <= within)
}

/// The nearest place to this one that is in no trunk and in no house.
pub(crate) fn free_place(ground: &Terrain, at: Point) -> Point {
    let out_of = |middle: Point, within: f32| {
        let away = middle.distance(at);
        let part = if away > 0.01 { within / away } else { 0.0 };
        let north = if away > 0.01 { 0.0 } else { within };
        let out = middle.towards(at, part);
        Point {
            north: out.north + north,
            ..out
        }
    };
    if let Some(house) = houses_near(ground, at, HOUSE).next() {
        return out_of(house, HOUSE + 0.2);
    }
    let trunk = trunks_near(ground, at, TRUNK).next();
    trunk.map_or(at, |trunk| out_of(trunk, TRUNK + 0.1))
}

/// Whether nothing stands on the straight way between these two.
fn is_clear(ground: &Terrain, from: Point, to: Point) -> bool {
    let metres = from.distance(to);
    let middle = from.towards(to, 0.5);
    let is_in_the_way = |it: Point, within: f32| {
        let along = seen_along(crate::Site::bearing(from, to), from, it).0;
        let nearest = from.towards(to, (along / metres).clamp(0.0, 1.0));
        // Whoever already stands against it can only get away from it.
        nearest.distance(it) < within && from.distance(it) >= within
    };
    houses_near(ground, middle, metres / 2.0 + HOUSE).all(|it| !is_in_the_way(it, HOUSE))
        && trunks_near(ground, middle, metres / 2.0 + TRUNK).all(|it| !is_in_the_way(it, TRUNK))
}

/// Where someone goes who wants to get there and finds a tree or a house in his way.
pub(crate) fn way_around(ground: &Terrain, from: Point, to: Point) -> Point {
    let metres = from.distance(to);
    if metres < 1.0 {
        return to;
    }
    let bearing = crate::Site::bearing(from, to);
    let ways = ASIDE.iter().filter(|aside| aside.abs() <= metres);
    let mut ways = ways.map(|aside| beside(to, bearing, 0.0, *aside));
    ways.find(|way| is_clear(ground, from, *way)).unwrap_or(to)
}

/// The best place to hide close to this one from enemies in this direction: a shell hole, or behind a tree
/// or the corner of a house. Everyone has his own place in a hole.
pub(crate) fn cover_near(
    ground: &Terrain,
    at: Point,
    enemy: f32,
    within: f32,
    holes: &[Point],
    who: f32,
) -> Option<(Point, Stance)> {
    const IN_A_HOLE: f32 = 0.7;
    let hole = holes
        .iter()
        .filter(|hole| hole.distance(at) <= within + IN_A_HOLE);
    let hole = hole.map(|hole| {
        let place = beside(*hole, who * std::f32::consts::TAU, IN_A_HOLE, 0.0);
        (place, Stance::Lies)
    });
    let tree = trunks_near(ground, at, within + BEHIND_A_TRUNK).map(|trunk| {
        let place = beside(trunk, enemy, -BEHIND_A_TRUNK, 0.0);
        (place, Stance::Kneels)
    });
    let corner = houses_near(ground, at, within + ALL_OF_A_HOUSE).flat_map(move |house| {
        let corner = move |right| beside(house, enemy, -3.5, right);
        [corner(-3.2), corner(3.2)].map(|place| (place, Stance::Kneels))
    });
    let near = |all: &mut dyn Iterator<Item = (Point, Stance)>| {
        let close = all.filter(|(place, _)| place.distance(at) <= within);
        close.min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)))
    };
    near(&mut { hole }).or_else(|| near(&mut tree.chain(corner)))
}

/// How a man gets down where there is nothing to hide behind.
pub(crate) fn gets_down(who: f32) -> Stance {
    if who < 0.7 {
        Stance::Lies
    } else {
        Stance::Kneels
    }
}

impl March<'_> {
    /// What a man does next who is here and keeps himself like this now.
    pub(crate) fn stride(&self, (at, stance): (Point, Stance), place: Standing) -> Stride {
        let formation = self.formation;
        let straight = Stride::straight_to(if self.is_close {
            free_place(self.ground, place.at)
        } else {
            place.at
        });
        let goes = self.from.distance(formation.at);
        let keeps_in_line = formation.in_a_trench || formation.lies_down || formation.runs_back;
        if keeps_in_line || goes > NO_WALK {
            return straight;
        }
        let stays = goes < 0.1;
        let bearing = if stays {
            formation.faces
        } else {
            crate::Site::bearing(self.from, formation.at)
        };
        match (stays, self.in_danger) {
            (true, false) => straight,
            (true, true) => self.hides(place, straight),
            (false, true) => self.rushes((at, stance), place, bearing, goes),
            (false, false) => Stride {
                to: self.around(at, self.drifts(place, bearing)),
                ..straight
            },
        }
    }

    fn who(&self, place: usize) -> f32 {
        own(self.formation.number, place)
    }

    fn squad(&self, place: usize) -> usize {
        place / self.formation.side.men_in_a_squad()
    }

    fn around(&self, at: Point, to: Point) -> Point {
        if self.is_close {
            way_around(self.ground, at, to)
        } else {
            to
        }
    }

    /// He has found cover close to his place.
    fn hides(&self, place: Standing, straight: Stride) -> Stride {
        let who = self.who(place.place);
        let cover = self.is_close.then(|| {
            let faces = self.formation.faces;
            cover_near(self.ground, place.at, faces, COVER_BESIDE, self.holes, who)
        });
        let (to, then) = cover.flatten().unwrap_or((place.at, gets_down(who)));
        Stride {
            to,
            then,
            ..straight
        }
    }

    /// On the march no squad keeps exactly to its place, and neither does any man in it.
    fn drifts(&self, place: Standing, bearing: f32) -> Point {
        let pieces = (self.now / UnitBattle::PIECE) as f32;
        let sways = |who: f32, slowness: f32| {
            let slowness = slowness * (1.0 + who);
            (pieces / slowness + who * 100.0).sin()
        };
        let squad = own(self.formation.number + 1_000, self.squad(place.place));
        let man = self.who(place.place);
        let ahead = SQUAD_DRIFTS * sways(squad, 4.0) + MAN_DRIFTS * sways(man, 1.5);
        let right = SQUAD_DRIFTS * sways(1.0 - squad, 5.0) + MAN_DRIFTS * sways(1.0 - man, 2.0);
        beside(place.at, bearing, ahead, right)
    }

    /// His squad runs when it is its turn, and lies down again behind whatever there is.
    fn rushes(
        &self,
        (at, stance): (Point, Stance),
        place: Standing,
        bearing: f32,
        goes: f32,
    ) -> Stride {
        const IS_LATE: f32 = 0.88;
        let who = self.who(place.place);
        let turns = if goes > TOO_FAST { 2 } else { TAKE_TURNS };
        // Some men are always slow to follow.
        let late = u64::from(who > IS_LATE);
        let piece = self.now / UnitBattle::PIECE + turns - late;
        let is_his_turn = (piece + self.squad(place.place) as u64).is_multiple_of(turns);
        let behind = seen_along(bearing, at, place.at).0;
        if !is_his_turn && behind <= goes * turns as f32 / 2.0 + FAR_BEHIND {
            return Stride {
                then: if stance == Stance::Up {
                    gets_down(who)
                } else {
                    stance
                },
                ..Stride::straight_to(at)
            };
        }
        let ahead = goes * (turns - 1) as f32 / 2.0;
        let aside = 4.0 * (own(place.place, piece as usize) - 0.5);
        let wants = beside(place.at, bearing, ahead, aside);
        let cover = self
            .is_close
            .then(|| cover_near(self.ground, wants, bearing, COVER_WITHIN, self.holes, who));
        let (to, then) = cover.flatten().unwrap_or((wants, gets_down(who)));
        let to = self.around(at, to);
        Stride {
            to,
            sets_off: 0.2 * own(place.place, 3),
            arrives: 0.9 + 0.1 * own(place.place, 4),
            then,
        }
    }
}

impl Stride {
    pub(crate) fn straight_to(to: Point) -> Self {
        Self {
            to,
            sets_off: 0.0,
            arrives: 1.0,
            then: Stance::Up,
        }
    }

    /// How far someone gets with this, who can get so far in the whole time.
    pub(crate) fn reaches(&self, furthest: f32) -> f32 {
        furthest * (self.arrives - self.sets_off)
    }
}

impl Side {
    pub(crate) fn men_in_a_squad(self) -> usize {
        match self {
            Self::Finns => 10,
            Self::Soviets => crate::battle::MEN_IN_A_SECTION,
        }
    }
}

#[cfg(test)]
mod tests;
