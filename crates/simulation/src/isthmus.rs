//! The ground of the whole war as it was in 1939, one to one: the Karelian Isthmus and the south as far as
//! Helsinki, and the grounds in the north where the roads cross the border. The scripts in `art/isthmus` and
//! `art/finland` make it from maps and heights, and Summa keeps the ground it has.

mod between;
mod far;
mod lines;
mod map;
mod packed;
mod piece;
mod region;
#[cfg(test)]
pub(crate) mod tests;
mod walk;
mod way;

use std::sync::{LazyLock, OnceLock};

use serde::Deserialize;

use crate::ground::LINE;
use crate::land::{CELL, Obstacle, what_stands_where};
use crate::relief;
use crate::terrain::{HALF_A_RIVER, HALF_A_ROAD, divide, is_cleared_by};
use crate::{Ground, Land, Place, Point, SeededRandom, Site, Strongpoint, Terrain, Tree};
use lines::{Lines, Places};
use packed::{Covers, Heights};
use way::Ways;

pub use far::Far;
pub use map::{Inks, Sheet};
pub use piece::{Paint, Piece};
pub use region::{Extent, REGIONS};
pub use walk::Walk;

/// What lies on the ground at one point, as the map draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Ground(Ground),
    River,
    Railway,
}

/// A place with a name on the map.
#[derive(Debug, Deserialize)]
pub struct Name {
    pub name: String,
    pub at: Place,
    /// 2 is on every map, 1 on closer ones and 0 only on the closest.
    pub size: u8,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Kind {
    Place,
    Water,
    Swamp,
}

/// A piece of the Mannerheim Line, from corner to corner. The enemy is to the right of its way.
#[derive(Debug, Deserialize)]
struct PieceOfLine {
    name: String,
    corners: Vec<Place>,
    /// Concrete bunkers that stood here.
    bunkers: usize,
    /// Whether it was dug in the field, without any place for bunkers.
    #[serde(default)]
    is_field: bool,
}

/// What was put in by hand.
#[derive(Debug, Deserialize)]
struct ByHand {
    /// The south-western corner of Summa's own ground.
    summa: Place,
    /// How high the plain of Summa lies above the sea, in metres.
    summa_lies: f32,
    names: Vec<Name>,
    /// Between Finland and the Soviet Union.
    border: Vec<Place>,
    trenches: Vec<PieceOfLine>,
    /// Those that lead from the traced roads to the Strategic Points and to where the Soviets come from.
    roads: Vec<Vec<Place>>,
    /// Water that is too narrow to be seen on the maps at this size, but that nobody wades through.
    straits: Vec<Vec<Place>>,
}

/// The same for what lies beyond the Isthmus.
#[derive(Debug, Deserialize)]
struct Beyond {
    names: Vec<Name>,
    /// The border in every region after the first.
    borders: Vec<Vec<Place>>,
    trenches: Vec<PieceOfLine>,
    roads: Vec<Vec<Place>>,
    straits: Vec<Vec<Place>>,
}

/// A bunker whose place is known.
#[derive(Debug, Deserialize)]
struct Known {
    at: Place,
}

/// What was traced from the maps.
#[derive(Debug, Default, Deserialize)]
struct Traced {
    roads: Vec<Vec<Place>>,
    /// The numbers of the roads that are paved.
    #[serde(default)]
    paved: Vec<usize>,
    railways: Vec<Vec<Place>>,
    rivers: Vec<Vec<Place>>,
    houses: Vec<Place>,
}

/// The ground of one region, and what lies on it.
#[derive(Debug)]
struct Region {
    extent: Extent,
    covers: Covers,
    heights: Heights,
    roads: Lines,
    /// Those of the roads that are paved.
    paved: Vec<Vec<Point>>,
    railways: Lines,
    rivers: Lines,
    trenches: Lines,
    houses: Places,
    ways: OnceLock<Ways>,
}

#[derive(Debug)]
pub struct Isthmus {
    by_hand: ByHand,
    /// Between Finland and the Soviet Union, in each region.
    borders: Vec<Vec<Place>>,
    /// Each is there once someone asks for it.
    regions: [OnceLock<Region>; REGIONS.len()],
    /// Those of Summa come first.
    trenches: Vec<Vec<Point>>,
    bunkers: Vec<Stands>,
    parts: Vec<Strongpoint>,
}

/// What was traced in each region, as it is packed.
static TRACED: [&[&[u8]]; REGIONS.len()] = [
    &[
        include_bytes!("../isthmus/south.lines.bin"),
        include_bytes!("../isthmus/north-of-the-isthmus.lines.bin"),
    ],
    &[include_bytes!("../isthmus/ladoga.lines.bin")],
    &[include_bytes!("../isthmus/kainuu.lines.bin")],
    &[include_bytes!("../isthmus/salla.lines.bin")],
    &[include_bytes!("../isthmus/petsamo.lines.bin")],
];

/// Where a bunker stands, and where its men look, as a bearing in radians to the right of north.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub at: Point,
    pub faces: f32,
}

/// Half the width of a railway.
const HALF_A_RAILWAY: f32 = 2.5;
/// Summa's own height goes over into the height around it within so many metres.
const HEIGHTS_MEET_WITHIN: f32 = 500.0;
/// Its woods and fields do so within these.
const COVERS_MEET_WITHIN: f32 = 200.0;
/// The edges of woods and fields wander by up to so many metres, in bends this long.
const WANDERS: f32 = 5.0;
const BEND: f32 = 14.0;
const PATCH: f32 = 45.0;
/// The bunkers of a strongpoint stand this far from its middle.
const BUNKERS_BESIDE: f32 = 36.0;
/// They stand this far ahead of the middle of the trench.
const BUNKERS_AHEAD: f32 = 0.5;

/// A number from 0 to 1 that wanders over the ground, in bends of so many metres.
pub(crate) fn wandering(at: Point, bend: f32, which: u64) -> f32 {
    let (x, y) = (at.east / bend, at.north / bend);
    let (left, below) = (x.floor(), y.floor());
    let smooth = |part: f32| part * part * (3.0 - 2.0 * part);
    let (right, above) = (smooth(x - left), smooth(y - below));
    let corner = |column: f32, row: f32| {
        let place = (column as i64 * 1_000_003 + row as i64).cast_unsigned();
        SeededRandom::new(place.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ which).unit()
    };
    let row = |row: f32| corner(left, row) * (1.0 - right) + corner(left + 1.0, row) * right;
    row(below) * (1.0 - above) + row(below + 1.0) * above
}

impl Isthmus {
    pub fn get() -> &'static Self {
        static ISTHMUS: LazyLock<Isthmus> = LazyLock::new(Isthmus::read);
        &ISTHMUS
    }

    fn read() -> Self {
        let by_hand = include_str!("../isthmus/isthmus.json");
        let mut by_hand: ByHand = serde_json::from_str(by_hand).expect("the places can be read");
        let beyond = include_str!("../isthmus/beyond.json");
        let beyond: Beyond = serde_json::from_str(beyond).expect("the places beyond can be read");
        by_hand.names.extend(beyond.names);
        by_hand.trenches.extend(beyond.trenches);
        by_hand.roads.extend(beyond.roads);
        by_hand.straits.extend(beyond.straits);
        let mut borders = vec![by_hand.border.clone()];
        borders.extend(beyond.borders);
        let known = include_str!("../isthmus/bunkers.json");
        let known: Vec<Known> = serde_json::from_str(known).expect("the bunkers can be read");
        let corner = Point::from(by_hand.summa);
        let summa = Self::summa();
        let pieces: Vec<Vec<Point>> = by_hand
            .trenches
            .iter()
            .map(|it| points(&it.corners))
            .collect();
        let summas_parts = summa.strongpoints().map(|mut part| {
            part.at = moved(part.at, corner);
            part
        });
        let summas_parts: Vec<Strongpoint> = summas_parts.collect();
        let beside = |part: &Strongpoint| {
            [-BUNKERS_BESIDE, BUNKERS_BESIDE]
                .map(|aside| stands(part.at, part.faces, aside, BUNKERS_AHEAD))
        };
        let mut bunkers: Vec<Stands> = summas_parts.iter().flat_map(beside).collect();
        for (piece, trench) in by_hand.trenches.iter().zip(&pieces) {
            bunkers.extend(evenly(trench, piece.bunkers));
        }
        bunkers.extend(known.iter().map(|bunker| Stands {
            at: bunker.at.into(),
            faces: looks_from(&pieces, bunker.at.into()),
        }));
        let mut parts = summas_parts;
        parts.extend(pieces.iter().flat_map(|trench| divide(trench)));
        let mut trenches = on_the_map(&summa.trenches, corner);
        trenches.extend(pieces);
        Self {
            regions: Default::default(),
            trenches,
            bunkers,
            parts,
            borders,
            by_hand,
        }
    }

    /// The region that this is in, or the one closest to it.
    fn region(&self, at: Point) -> &Region {
        self.region_of(Extent::of(at))
    }

    fn region_of(&self, number: usize) -> &Region {
        self.regions[number].get_or_init(|| self.reads_region(number))
    }

    fn reads_region(&self, number: usize) -> Region {
        let extent = REGIONS[number];
        let mut traced = Traced::default();
        if number == 0 {
            let of_the_isthmus = include_str!("../isthmus/lines.json");
            traced = serde_json::from_str(of_the_isthmus).expect("the lines can be read");
            let corner = Point::from(self.by_hand.summa);
            traced.roads.extend(
                on_the_map(&Self::summa().roads, corner)
                    .into_iter()
                    .map(|road| road.into_iter().map(Place::from).collect()),
            );
        }
        for packed in TRACED[number] {
            let text = miniz_oxide::inflate::decompress_to_vec(packed);
            let more = serde_json::from_slice(&text.expect("the lines can be unpacked"));
            let more: Traced = more.expect("the lines can be read");
            let before = traced.roads.len();
            (traced.paved).extend(more.paved.iter().map(|road| before + road));
            traced.roads.extend(more.roads);
            traced.railways.extend(more.railways);
            traced.rivers.extend(more.rivers);
            traced.houses.extend(more.houses);
        }
        let is_here = |line: &&Vec<Place>| Extent::of(line[0].into()) == number;
        let by_hand = |all: &[Vec<Place>]| all.iter().filter(is_here).cloned().collect::<Vec<_>>();
        traced.roads.extend(by_hand(&self.by_hand.roads));
        traced.rivers.extend(by_hand(&self.by_hand.straits));
        let lines = |all: Vec<Vec<Place>>| {
            Lines::new(extent, all.iter().map(|line| points(line)).collect())
        };
        let trenches = self.trenches.iter();
        let trenches = trenches.filter(|line| Extent::of(line[0]) == number);
        Region {
            extent,
            covers: Covers::packed(extent),
            heights: Heights::packed(extent),
            paved: (traced.paved.iter())
                .map(|road| points(&traced.roads[*road]))
                .collect(),
            roads: lines(traced.roads),
            railways: lines(traced.railways),
            rivers: lines(traced.rivers),
            trenches: Lines::new(extent, trenches.cloned().collect()),
            houses: Places::new(extent, points(&traced.houses)),
            ways: OnceLock::new(),
        }
    }

    fn summa() -> &'static Terrain {
        &Land::summa().setting().ground
    }

    /// Where a place on Summa's own map is on this one.
    pub fn here(&self, summa: Point) -> Point {
        moved(summa, self.by_hand.summa.into())
    }

    /// The same place on Summa's own map, and how far it is outside of it.
    fn on_summas_map(&self, at: Point) -> (Point, f32) {
        let corner = Point::from(self.by_hand.summa);
        let there = Point {
            east: at.east - corner.east,
            north: at.north - corner.north,
        };
        (there, Self::summa().within(there).distance(there))
    }

    /// The same, if it is on Summa's own map.
    pub(crate) fn in_summa(&self, at: Point) -> Option<Point> {
        let (there, outside) = self.on_summas_map(at);
        (outside == 0.0).then_some(there)
    }

    /// The widest roads on the maps of the time in a region, which had a hard surface.
    pub fn paved_roads_in(&self, region: usize) -> &[Vec<Point>] {
        &self.region_of(region).paved
    }

    /// Every road in a region, from corner to corner.
    pub(crate) fn roads_in(&self, region: usize) -> &[Vec<Point>] {
        self.region_of(region).roads.all()
    }

    /// The corners of the roads and railways within so many metres.
    pub(crate) fn ways_near(&self, at: Point, within: f32) -> impl Iterator<Item = Point> {
        let region = self.region(at);
        let roads = region.roads.corners_within(at, within);
        roads.chain(region.railways.corners_within(at, within))
    }

    /// Every railway on the maps of a region. Those of the Isthmus come first in the south.
    pub(crate) fn railways_in(&self, region: usize) -> &[Vec<Point>] {
        self.region_of(region).railways.all()
    }

    pub(crate) fn straits(&self) -> impl Iterator<Item = Vec<Point>> {
        let straits = self.by_hand.straits.iter();
        straits.map(|line| line.iter().copied().map(Point::from).collect())
    }

    /// Whether a road is this close, up to 60 metres.
    pub(crate) fn is_by_a_road(&self, at: Point, within: f32) -> bool {
        self.region(at).roads.is_near(at, within)
    }

    /// The nearest place that is on a map.
    pub fn inside(at: Point) -> Point {
        REGIONS[Extent::of(at)].inside(at)
    }

    /// How high the ground is here, in metres above the sea.
    pub fn height(&self, at: Point) -> f32 {
        let region = |at| {
            let region = self.region(at);
            region.heights.at(at) + relief::rises(at, region.covers.relief_left(at))
        };
        self.with_summa(at, Terrain::height, region)
    }

    /// The same without the dips and mounds that are too small for a map.
    pub(crate) fn height_on_maps(&self, at: Point) -> f32 {
        self.with_summa(at, Terrain::height_on_maps, |at| {
            self.region(at).heights.at(at)
        })
    }

    /// Summa's own height on its own ground, and further away more and more that of the ground around it.
    fn with_summa(
        &self,
        at: Point,
        summas: impl Fn(&Terrain, Point) -> f32,
        regions: impl Fn(Point) -> f32,
    ) -> f32 {
        let (there, outside) = self.on_summas_map(at);
        if outside >= HEIGHTS_MEET_WITHIN {
            return regions(at);
        }
        let own = self.by_hand.summa_lies + summas(Self::summa(), there);
        if outside == 0.0 {
            return own;
        }
        let part = outside / HEIGHTS_MEET_WITHIN;
        let part = part * part * (3.0 - 2.0 * part);
        own + (regions(at) - own) * part
    }

    /// The ground at exactly this point, as the map draws it.
    pub fn exactly(&self, at: Point) -> Surface {
        let (there, outside) = self.on_summas_map(at);
        if outside == 0.0 {
            let ground = Self::summa().exactly(there);
            let is_in_a_river = ground != Ground::Road && Self::summa().is_in_a_river(there);
            return if is_in_a_river {
                Surface::River
            } else {
                Surface::Ground(ground)
            };
        }
        let region = self.region(at);
        if region.roads.is_near(at, HALF_A_ROAD) {
            return Surface::Ground(Ground::Road);
        }
        if region.railways.is_near(at, HALF_A_RAILWAY) {
            return Surface::Railway;
        }
        if region.rivers.is_near(at, HALF_A_RIVER) {
            return Surface::River;
        }
        let is_summas =
            outside < COVERS_MEET_WITHIN && wandering(at, PATCH, 3) > outside / COVERS_MEET_WITHIN;
        let cover = if is_summas {
            Self::summa().lies_here(Self::summa().within(there))
        } else {
            let aside = |which| (wandering(at, BEND, which) - 0.5) * 2.0 * WANDERS;
            region.covers.at(Point {
                east: at.east + aside(1),
                north: at.north + aside(2),
            })
        };
        let ground = match cover {
            Ground::Woods | Ground::Village if self.is_cleared(at) => Ground::Open,
            ground => ground,
        };
        Surface::Ground(ground)
    }

    /// Whether everything that could hide someone is gone here, in front of a trench.
    fn is_cleared(&self, at: Point) -> bool {
        self.region(at)
            .trenches
            .legs_around(at)
            .any(|leg| is_cleared_by(leg, at))
    }

    /// The trees in a square, by its south-western corner. The corner and the sides are in steps of 4
    /// metres.
    pub fn trees(&self, corner: Place, side: i32) -> Vec<Tree> {
        let all = self.what_stands(corner, side).into_iter();
        all.filter_map(Obstacle::tree).collect()
    }

    /// The same with what lies in the woods.
    pub(crate) fn what_stands(&self, corner: Place, side: i32) -> Vec<Obstacle> {
        let ground = |at| match self.exactly(at) {
            Surface::Ground(ground) if Self::inside(at) == at => Some(ground),
            _ => None,
        };
        // Summa lies in steps of 4 metres too, but its trees grow as they do on its own map.
        let summa = self.by_hand.summa;
        let is_summas = |at: Point| self.on_summas_map(at).1 == 0.0;
        let others = |at| if is_summas(at) { None } else { ground(at) };
        let mut all = what_stands_where(corner, side, others);
        let its_own = Place {
            east: corner.east - summa.east,
            north: corner.north - summa.north,
        };
        let far = Point {
            east: (its_own.east + side) as f32,
            north: (its_own.north + side) as f32,
        };
        let is_there = far.east > 0.0
            && far.north > 0.0
            && its_own.east < Terrain::WIDTH
            && its_own.north < Terrain::DEPTH;
        if is_there {
            let own = Self::summa().what_stands(its_own, side).into_iter();
            let here = own.map(|it| it.moved_to(self.here(it.at())));
            // Nothing stands in a brook.
            all.extend(
                here.filter(|it| matches!(ground(it.at()), Some(Ground::Woods | Ground::Open))),
            );
        }
        walk::leaves_room(self, corner, side, &mut all);
        all
    }

    /// Where the trees stand that are a few metres from here.
    fn trunks_around(&self, at: Point) -> Vec<Point> {
        let cell = |metres: f32| (metres.floor() as i32).div_euclid(CELL) * CELL - CELL;
        let corner = Place {
            east: cell(at.east),
            north: cell(at.north),
        };
        let trees = self.trees(corner, 3 * CELL);
        trees.iter().map(Tree::at).collect()
    }

    /// Where the houses in a square stand.
    pub fn houses(&self, corner: Place, side: i32) -> Vec<Point> {
        static SUMMAS: OnceLock<Vec<Point>> = OnceLock::new();
        let summas = SUMMAS.get_or_init(|| {
            let everywhere = Terrain::WIDTH.max(Terrain::DEPTH);
            let houses = Self::summa()
                .houses(Place::default(), everywhere)
                .into_iter();
            houses.map(|house| self.here(house)).collect()
        });
        let is_in = |at: &Point| is_in_square(*at, corner, side);
        let own = summas.iter().copied().filter(is_in);
        let others = self.region(corner.into()).houses.in_square(corner, side);
        own.chain(others.filter(|at| !self.is_cleared(*at)))
            .collect()
    }

    /// Where the bunkers in a square stand: those of Summa beside the middle of each strongpoint, as they
    /// do in its battle, and elsewhere as many as there were.
    pub fn bunkers(&self, corner: Place, side: i32) -> Vec<Stands> {
        let all = self.bunkers.iter().copied();
        all.filter(|bunker| is_in_square(bunker.at, corner, side))
            .collect()
    }

    /// The parts of all trenches.
    pub fn strongpoints(&self) -> &[Strongpoint] {
        &self.parts
    }

    /// The middle of the field in front of a platoon's part of a trench, from which its barbed wire is
    /// measured.
    pub fn field(part: &Strongpoint) -> Point {
        stands(part.at, part.faces, 0.0, LINE).at
    }

    /// Every trench, from corner to corner.
    pub fn trenches(&self) -> &[Vec<Point>] {
        &self.trenches
    }

    /// Whether the trench here was dug in the field and has no bunkers.
    pub(crate) fn is_field_trench(&self, at: Point) -> bool {
        const WITHIN: f32 = 30.0;
        let fields = self.by_hand.trenches.iter().filter(|it| it.is_field);
        let legs = fields.flat_map(|it| it.corners.windows(2));
        legs.map(|leg| [Point::from(leg[0]), leg[1].into()])
            .any(|leg| crate::terrain::along(&leg, at).1 <= WITHIN)
    }

    /// The trenches with this name. Summa's own have none on its map, and are "Summa" and "Behind Summa".
    pub(crate) fn trenches_of(&self, name: &str) -> Vec<Vec<Point>> {
        let (main, behind) =
            self.trenches()[..Self::summa().trenches.len()].split_at(Self::summa().main_trenches);
        match name {
            "Summa" => main.to_vec(),
            "Behind Summa" => behind.to_vec(),
            _ => {
                let pieces = self.by_hand.trenches.iter();
                let its = pieces.filter(|piece| piece.name == name);
                let corners = its.map(|piece| piece.corners.iter().map(|at| (*at).into()));
                corners.map(Iterator::collect).collect()
            }
        }
    }

    pub fn names(&self) -> &[Name] {
        &self.by_hand.names
    }

    /// The border between Finland and the Soviet Union in a region, with Finland to the left of its way.
    pub fn border(&self, region: usize) -> Vec<Point> {
        points(&self.borders[region])
    }

    /// Whether this is on the Finnish side of the border, which runs from the south of each region to its
    /// north or its east.
    pub(crate) fn is_in_finland(&self, at: Point) -> bool {
        let region = Extent::of(at);
        let extent = REGIONS[region];
        let border = self.border(region);
        let corner = |east: f32, north: f32| Point { east, north };
        let low = Point::from(extent.corner);
        let high = corner(
            low.east + extent.wide as f32,
            low.north + extent.deep as f32,
        );
        let (first, last) = (border[0], border[border.len() - 1]);
        // The rest of the way around Finland, along the edges of the map.
        let mut around = border;
        around.extend([
            corner(high.east, last.north),
            high,
            corner(low.east, high.north),
            low,
            corner(first.east, low.north),
        ]);
        let next = around.iter().cycle().skip(1);
        let crossed = around.iter().zip(next).filter(|(a, b)| {
            let is_beside = (a.north > at.north) != (b.north > at.north);
            is_beside && {
                let part = (at.north - a.north) / (b.north - a.north);
                at.east < a.east + part * (b.east - a.east)
            }
        });
        crossed.count() % 2 == 1
    }

    /// What covers most of the 50 metres around here, for maps from far away.
    pub fn mostly(&self, at: Point) -> Ground {
        let (there, outside) = self.on_summas_map(at);
        if outside == 0.0 {
            Self::summa().lies_here(there)
        } else {
            self.region(at).covers.mostly(at)
        }
    }
}

fn points(places: &[Place]) -> Vec<Point> {
    places.iter().map(|at| Point::from(*at)).collect()
}

/// Lines on a map whose south-western corner is here.
fn on_the_map(lines: &[Vec<Place>], corner: Point) -> Vec<Vec<Point>> {
    let moved = |line: &Vec<Place>| line.iter().map(|at| moved((*at).into(), corner)).collect();
    lines.iter().map(moved).collect()
}

/// A place on a map whose south-western corner is here.
fn moved(at: Point, corner: Point) -> Point {
    Point {
        east: corner.east + at.east,
        north: corner.north + at.north,
    }
}

pub(crate) fn is_in_square(at: Point, corner: Place, side: i32) -> bool {
    let within = |at: f32, from: i32| at >= from as f32 && at < (from + side) as f32;
    within(at.east, corner.east) && within(at.north, corner.north)
}

/// What stands so far to the right of a place in a trench and ahead of it.
fn stands(at: Point, faces: f32, aside: f32, ahead: f32) -> Stands {
    let (sin, cos) = faces.sin_cos();
    Stands {
        at: Point {
            east: at.east + ahead * sin + aside * cos,
            north: at.north + ahead * cos - aside * sin,
        },
        faces,
    }
}

/// Where the men look in the closest leg of these trenches: to the right of the way from west to east.
fn looks_from(trenches: &[Vec<Point>], at: Point) -> f32 {
    let legs = trenches.iter().flat_map(|trench| trench.windows(2));
    let away = |leg: &&[Point]| crate::terrain::along(leg, at).1;
    let closest = legs.min_by(|one, other| away(one).total_cmp(&away(other)));
    let leg = closest.expect("the line has trenches");
    Site::bearing(leg[0], leg[1]) + std::f32::consts::FRAC_PI_2
}

/// So many bunkers along a trench, all as far apart.
fn evenly(trench: &[Point], count: usize) -> Vec<Stands> {
    let legs = || trench.windows(2).map(|leg| (leg[0], leg[1]));
    let length: f32 = legs().map(|(from, to)| from.distance(to)).sum();
    let bunkers = (0..count).map(|index| {
        let mut along = (index as f32 + 0.5) / count as f32 * length;
        for (from, to) in legs() {
            let leg = from.distance(to);
            if along <= leg {
                let faces = Site::bearing(from, to) + std::f32::consts::FRAC_PI_2;
                return stands(from.towards(to, along / leg), faces, 0.0, BUNKERS_AHEAD);
            }
            along -= leg;
        }
        unreachable!("the trench is as long as its legs")
    });
    bunkers.collect()
}
