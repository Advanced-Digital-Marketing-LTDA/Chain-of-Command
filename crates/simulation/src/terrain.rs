use std::cmp::Reverse;
use std::collections::VecDeque;
use std::collections::{BinaryHeap, HashSet};
use std::ops::Range;
use std::sync::{Arc, OnceLock, RwLock};

use serde::{Deserialize, Serialize};

use crate::country::Country;
use crate::footwork::Obstacles;
use crate::relief;
use crate::unit::PLATOONS;
use crate::{Extent, Frozen, Ice, Isthmus, REGIONS, Surface, Water};

/// A place on the map of the sector, in whole metres from its south-western corner.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Place {
    pub east: i32,
    pub north: i32,
}

/// Where someone really is on the map, in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub east: f32,
    pub north: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Ground {
    Open,
    Woods,
    Swamp,
    /// A frozen lake.
    Ice,
    Road,
    Village,
}

/// Who or what moves over the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mover {
    /// Finns, who ski.
    Skis,
    Foot,
    Tanks,
    Trucks,
    SovietTrucks,
    /// Sleds with a horse before each.
    Sleds,
    SovietSleds,
}

impl Mover {
    /// In their order.
    pub(crate) const ALL: [Self; 7] = [
        Self::Skis,
        Self::Foot,
        Self::Tanks,
        Self::Trucks,
        Self::SovietTrucks,
        Self::Sleds,
        Self::SovietSleds,
    ];

    /// The Finns blow up their bridges behind them, so only they get over open water.
    fn has_bridges(self) -> bool {
        matches!(self, Self::Skis | Self::Trucks | Self::Sleds)
    }

    /// The ice that bears them. A truck weighs almost as much as a light tank.
    fn needs(self) -> Ice {
        match self {
            Self::Skis | Self::Foot | Self::Sleds | Self::SovietSleds => Ice::Men,
            Self::Tanks | Self::Trucks | Self::SovietTrucks => Ice::Tanks,
        }
    }
}

/// An area of one kind of ground, with straight sides.
#[derive(Debug, Deserialize)]
pub struct Area {
    pub ground: Ground,
    pub corners: Vec<Place>,
}

/// The ground of a Sector. Summa has its own, and all Sectors of the whole war in one region share its
/// ground.
#[derive(Debug, Default, Deserialize)]
pub struct Terrain {
    pub headquarters: Place,
    /// Villages that everyone knows, the most important one first.
    pub towns: Vec<Place>,
    /// Places that have a name on the map.
    pub names: Vec<(String, Place)>,
    /// Later ones lie on top of earlier ones, and everything else is woods.
    pub areas: Vec<Area>,
    pub roads: Vec<Vec<Place>>,
    pub rivers: Vec<Vec<Place>>,
    /// Those of the main line come first, and so many of them there are.
    pub trenches: Vec<Vec<Place>>,
    pub(crate) main_trenches: usize,
    /// The roads that the Soviets come along, by their number.
    #[serde(default)]
    pub(crate) main_roads: Vec<usize>,
    /// Where the guns against tanks are, if they aren't by the main roads.
    #[serde(skip)]
    pub(crate) main_guns: Vec<Place>,
    /// Hills to see far from, with how far they reach.
    pub hills: Vec<(Place, i32)>,
    /// Places with a telephone wire to Headquarters.
    pub telephones: Vec<Place>,
    #[serde(skip)]
    known: Known,
    /// How many of the last trenches belong to other Sectors.
    #[serde(skip)]
    pub(crate) trenches_of_others: usize,
    /// Which region of the whole war this is, or nothing for the ground of Summa.
    #[serde(skip)]
    pub(crate) region: Option<usize>,
}

/// The squares of the ground that is known, from its south-western corner.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Squares {
    corner: Place,
    columns: usize,
    rows: usize,
}

/// What is worked out from the rest, once.
#[derive(Debug, Default)]
struct Known {
    squares: Squares,
    grounds: Arc<[Ground]>,
    /// The water in each square, or nothing at all where every lake is frozen from the first day.
    waters: Arc<[Option<Water>]>,
    /// The squares that one can get to without crossing water, or nothing at all where that is every one.
    mainland: Arc<[bool]>,
    joined: Arc<Joined>,
    roads: Vec<Vec<Point>>,
    rivers: Vec<Vec<Point>>,
    trenches: Vec<Vec<Point>>,
    /// Where each trench and each area lies. Battles ask for every man all the time what is where he is,
    /// and almost all of them are far from him.
    around_trenches: Vec<Around>,
    around_areas: Vec<Around>,
    hills: Vec<(Point, i32)>,
    /// The parts of each trench.
    parts: Vec<Vec<Strongpoint>>,
    /// Which trench each telephone is in.
    trenches_with_telephones: Vec<Option<usize>>,
    obstacles: Obstacles,
    /// How much of the small dips and mounds is left in squares of 20 metres.
    relief_left: OnceLock<Vec<f32>>,
}

/// The number of the part of the map that each square belongs to, for one state of the ice.
type Parts = (Frozen, Arc<[u32]>);

/// Which squares hang together for everyone who moves, for the last states of the ice that somebody asked
/// about. One of them takes megabytes for a whole region, and a winter has many.
#[derive(Debug, Default)]
pub(crate) struct Joined {
    parts: [RwLock<VecDeque<Parts>>; Mover::ALL.len()],
}

impl Joined {
    /// Today's ice, with and without tanks, and as much again for the next change of the weather.
    const KEEPS: usize = 4;

    /// The parts for this ice, which `finds` works out unless they are still there.
    fn parts(&self, mover: Mover, ice: Frozen, finds: impl FnOnce() -> Vec<u32>) -> Arc<[u32]> {
        const WHOLE: &str = "nobody fails while they work them out";
        let all = &self.parts[mover as usize];
        let kept = |all: &VecDeque<Parts>| {
            let its = all.iter().find(|(its, _)| *its == ice);
            its.map(|(_, parts)| Arc::clone(parts))
        };
        if let Some(parts) = kept(&all.read().expect(WHOLE)) {
            return parts;
        }
        let mut all = all.write().expect(WHOLE);
        // Someone else may have worked them out in the meantime.
        if let Some(parts) = kept(&all) {
            return parts;
        }
        let parts: Arc<[u32]> = finds().into();
        if all.len() == Self::KEEPS {
            all.pop_front();
        }
        all.push_back((ice, Arc::clone(&parts)));
        parts
    }
}

/// Side of the squares that the ground is worked out in.
pub(crate) const SQUARE: i32 = 100;
/// Whoever looks for a way looks this far around the straight one first, and then further.
const LOOKS_AROUND: usize = 30;
/// If there is no way there, they look this many times as far around it, and no further.
const WIDER: usize = 4;
/// No part of the map.
const NOWHERE: u32 = 0;
/// Neighbouring platoons stand this far apart.
const BETWEEN_PLATOONS: f32 = 125.0;
/// A company goes into prepared trenches if they are this close to where it was sent.
const TRENCH_WITHIN: f32 = 200.0;
/// Beside a road, in metres from it.
const BESIDE_A_ROAD: f32 = 100.0;
/// Trees and houses are gone this far in front of a trench, so that its men can see and shoot, and this
/// far behind it.
const CLEARED_IN_FRONT: f32 = 52.0;
const CLEARED_BEHIND: f32 = 4.0;
/// Half the width of a road, and of a river.
pub(crate) const HALF_A_ROAD: f32 = 3.0;
/// How far a trench reaches to either side of the line that the map shows, in metres.
const HALF_A_TRENCH: f32 = 2.5;
pub(crate) const HALF_A_RIVER: f32 = 5.0;
/// How far the hills rise above the ground around them.
const HILLS_RISE: f32 = 15.0;
/// How far a platoon looks for trees or houses to stand among.
const COVER_WITHIN: i32 = 200;

/// The smallest rectangle around some points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Around {
    from: Point,
    to: Point,
}

impl Around {
    /// Nothing if there are no points.
    pub fn all(points: impl IntoIterator<Item = Point>) -> Option<Self> {
        points.into_iter().fold(None, |around, at| {
            let Self { from, to } = around.unwrap_or(Self { from: at, to: at });
            Some(Self {
                from: Point {
                    east: from.east.min(at.east),
                    north: from.north.min(at.north),
                },
                to: Point {
                    east: to.east.max(at.east),
                    north: to.north.max(at.north),
                },
            })
        })
    }

    /// Whether any of the points could be this close.
    pub fn is_within(self, metres: f32, at: Point) -> bool {
        (self.from.east - metres..=self.to.east + metres).contains(&at.east)
            && (self.from.north - metres..=self.to.north + metres).contains(&at.north)
    }
}

/// A platoon's part of a trench.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strongpoint {
    /// Its middle, and how far along the trench that is.
    pub at: Point,
    along: f32,
    /// How long it is.
    pub width: f32,
    /// Where its men look, as a bearing in radians to the right of north.
    pub faces: f32,
}

/// Divides each straight piece of a trench evenly among platoons.
pub(crate) fn divide(trench: &[Point]) -> Vec<Strongpoint> {
    let mut parts = Vec::new();
    let mut before = 0.0;
    for (from, to) in legs(trench) {
        let leg = from.distance(to);
        // The same point twice in a row.
        if leg == 0.0 {
            continue;
        }
        let count = (leg / BETWEEN_PLATOONS).round().max(1.0);
        let width = leg / count;
        parts.extend((0..count as usize).map(|part| {
            let along = (part as f32 + 0.5) * width;
            Strongpoint {
                at: from.towards(to, along / leg),
                along: before + along,
                width,
                // To the right of the way from west to east.
                faces: (to.east - from.east).atan2(to.north - from.north)
                    + std::f32::consts::FRAC_PI_2,
            }
        }));
        before += leg;
    }
    parts
}

/// Whether everything that could hide someone is gone here because of this leg of a trench.
pub(crate) fn is_cleared_by([from, to]: [Point; 2], point: Point) -> bool {
    let leg = from.distance(to);
    let (east, north) = ((to.east - from.east) / leg, (to.north - from.north) / leg);
    let there = (point.east - from.east, point.north - from.north);
    let along = there.0 * east + there.1 * north;
    // To the south, where the Soviets come from.
    let ahead = there.0 * north - there.1 * east;
    (0.0..=leg).contains(&along) && (-CLEARED_BEHIND..=CLEARED_IN_FRONT).contains(&ahead)
}

impl Terrain {
    /// The ground of a whole region, with nothing on it that belongs to a Sector.
    pub fn of_region(region: usize) -> &'static Self {
        static GROUNDS: [OnceLock<Terrain>; REGIONS.len()] =
            [const { OnceLock::new() }; REGIONS.len()];
        GROUNDS[region].get_or_init(|| {
            let mut ground = Self {
                region: Some(region),
                ..Self::default()
            };
            ground.survey();
            ground
        })
    }

    pub fn region(&self) -> Option<usize> {
        self.region
    }

    /// How large the ground of Summa is, in metres.
    pub const WIDTH: i32 = 7_000;
    pub const DEPTH: i32 = 6_000;

    /// The rectangle that it reaches over.
    pub fn extent(&self) -> Extent {
        self.region.map_or(
            Extent {
                corner: Place::default(),
                wide: Self::WIDTH,
                deep: Self::DEPTH,
            },
            |region| REGIONS[region],
        )
    }

    /// Works out what the rules need.
    pub(crate) fn survey(&mut self) {
        let extent = self.extent();
        self.known.squares = Squares::of(extent);
        let squares = self.known.squares;
        let line = |line: &Vec<Place>| {
            let points = line.iter().map(|at| squares.within((*at).into()));
            points.collect::<Vec<Point>>()
        };
        let known = Known {
            squares,
            roads: self.roads.iter().map(line).collect(),
            rivers: self.rivers.iter().map(line).collect(),
            trenches: self.trenches.iter().map(line).collect(),
            hills: self
                .hills
                .iter()
                .map(|(at, far)| ((*at).into(), *far))
                .collect(),
            obstacles: Obstacles::on(extent),
            ..Known::default()
        };
        self.known = known;
        let known = &mut self.known;
        let around =
            |line: &Vec<Point>| Around::all(line.iter().copied()).expect("a trench has points");
        known.around_trenches = known.trenches.iter().map(around).collect();
        let around = |area: &Area| {
            let corners = area.corners.iter().map(|at| (*at).into());
            Around::all(corners).expect("an area has corners")
        };
        known.around_areas = self.areas.iter().map(around).collect();
        known.parts = known.trenches.iter().map(|trench| divide(trench)).collect();
        if let Some(region) = self.region {
            let country = Country::get(region);
            self.known.grounds = Arc::clone(&country.grounds);
            self.known.waters = Arc::clone(&country.waters);
            self.known.mainland = Arc::clone(&country.mainland);
            self.known.joined = Arc::clone(&country.joined);
            // Some trenches go on behind a lake or a bay, but nobody stands in the water.
            let mut parts = std::mem::take(&mut self.known.parts);
            for parts in &mut parts {
                parts.retain(|part| {
                    let is_on_the_map = self.within(part.at) == part.at;
                    let square = self.known.squares.square_at(part.at);
                    is_on_the_map && self.is_firm(square, Mover::Foot, Frozen::OPEN)
                });
            }
            self.known.parts = parts;
        } else {
            self.known.grounds = self.squares().into();
        }
        self.known.trenches_with_telephones = self
            .telephones
            .iter()
            .map(|at| self.trench_at((*at).into()))
            .collect();
    }

    fn squares(&self) -> Vec<Ground> {
        let known = &self.known;
        let mut grounds: Vec<Ground> = (0..known.squares.count())
            .map(|square| self.lies_here(known.squares.middle_of(square)))
            .collect();
        for road in &known.roads {
            for along in every_metres(road, 25.0) {
                let square = known.squares.square_at(along);
                if grounds[square] != Ground::Village {
                    grounds[square] = Ground::Road;
                }
            }
        }
        grounds
    }

    /// What the areas say about this point.
    pub(crate) fn lies_here(&self, point: Point) -> Ground {
        if self.region.is_some() {
            return Isthmus::get().mostly(point);
        }
        let mut areas = self.areas.iter().zip(&self.known.around_areas).rev();
        let on_top =
            areas.find(|(area, around)| around.is_within(0.0, point) && area.contains(point));
        on_top.map_or(Ground::Woods, |(area, _)| area.ground)
    }

    pub(crate) fn obstacles(&self) -> &Obstacles {
        &self.known.obstacles
    }

    /// The nearest point that is on the map.
    pub fn within(&self, point: Point) -> Point {
        self.known.squares.within(point)
    }

    pub fn ground_at(&self, place: Place) -> Ground {
        self.ground(place.into())
    }

    pub(crate) fn ground(&self, point: Point) -> Ground {
        self.known.grounds[self.known.squares.square_at(point)]
    }

    /// Whom the ground here bears, which is everyone where there is no water.
    #[cfg(test)]
    pub(crate) fn bears(&self, point: Point, ice: Frozen) -> Ice {
        self.water_in(self.known.squares.square_at(point))
            .map_or(Ice::Tanks, |water| ice.bears(water))
    }

    /// Whether this is open water. A bridge isn't.
    #[cfg(test)]
    pub(crate) fn is_open_water(&self, point: Point, ice: Frozen) -> bool {
        self.ground(point) == Ground::Ice && self.bears(point, ice) == Ice::None
    }

    fn water_in(&self, square: usize) -> Option<Water> {
        self.known.waters.get(square).copied().flatten()
    }

    /// What kind of ground a fight here is fought over. Men and tanks leave a road for what is beside
    /// it.
    pub(crate) fn fought_over(&self, point: Point) -> Ground {
        match self.ground(point) {
            Ground::Road => {
                let beside = Point {
                    east: point.east - BESIDE_A_ROAD,
                    ..point
                };
                self.ground(self.within(beside))
            }
            ground => ground,
        }
    }

    /// The ground at exactly this point, as the map draws it.
    pub fn exactly(&self, point: Point) -> Ground {
        if self.region.is_some() {
            return match Isthmus::get().exactly(point) {
                Surface::Ground(ground) => ground,
                Surface::River => Ground::Ice,
                Surface::Railway => Ground::Road,
            };
        }
        let mut roads = self.known.roads.iter();
        if roads.any(|road| is_near(road, point, HALF_A_ROAD)) {
            return Ground::Road;
        }
        match self.lies_here(point) {
            Ground::Woods | Ground::Village if self.is_cleared(point) => Ground::Open,
            ground => ground,
        }
    }

    /// Whether everything that could hide someone is gone here, in front of a trench.
    fn is_cleared(&self, point: Point) -> bool {
        self.trenches_within(CLEARED_IN_FRONT, point)
            .any(|trench| legs(trench).any(|(from, to)| is_cleared_by([from, to], point)))
    }

    /// Whether this is in a river or a brook.
    pub fn is_in_a_river(&self, point: Point) -> bool {
        if self.region.is_some() {
            return Isthmus::get().exactly(point) == Surface::River;
        }
        let mut rivers = self.known.rivers.iter();
        rivers.any(|river| along(river, point).1 <= HALF_A_RIVER)
    }

    /// How far it is from here to the middle of this road.
    pub(crate) fn away_from_road(&self, road: usize, point: Point) -> f32 {
        along(&self.known.roads[road], point).1
    }

    /// The stretches of this road behind the main line that are this close to one of these places.
    pub(crate) fn stretches_near(
        &self,
        road: usize,
        places: &[Point],
        is_behind: impl Fn(Point) -> bool,
        within: f32,
    ) -> Vec<[Place; 2]> {
        const LONG: f32 = 50.0;
        let points: Vec<Point> = every_metres(&self.known.roads[road], LONG).collect();
        let is_near = |at: Point| places.iter().any(|place| place.distance(at) <= within);
        let stretches = points
            .windows(2)
            .filter(|ends| ends.iter().all(|end| is_behind(*end) && is_near(*end)));
        stretches
            .map(|ends| [ends[0].into(), ends[1].into()])
            .collect()
    }

    pub(crate) fn away_from_roads(&self, point: Point) -> f32 {
        let far = self.known.roads.iter().map(|road| along(road, point).1);
        far.fold(f32::INFINITY, f32::min)
    }

    /// The ground in front of each straight piece of a trench where trees and houses are gone.
    pub fn cleared(&self) -> Vec<[Point; 4]> {
        let pieces = self.known.trenches.iter().flat_map(|trench| legs(trench));
        let corners = pieces.map(|(from, to)| {
            let leg = from.distance(to);
            let (east, north) = ((to.east - from.east) / leg, (to.north - from.north) / leg);
            // To the south, where the Soviets come from.
            let ahead = |point: Point, metres: f32| Point {
                east: point.east + north * metres,
                north: point.north - east * metres,
            };
            [
                ahead(from, -CLEARED_BEHIND),
                ahead(to, -CLEARED_BEHIND),
                ahead(to, CLEARED_IN_FRONT),
                ahead(from, CLEARED_IN_FRONT),
            ]
        });
        corners.collect()
    }

    pub(crate) fn is_in_a_trench(&self, point: Point) -> bool {
        let mut trenches = self.trenches_within(HALF_A_TRENCH, point);
        trenches.any(|trench| is_near(trench, point, HALF_A_TRENCH))
    }

    /// The trenches that could be this close to here.
    fn trenches_within(&self, metres: f32, point: Point) -> impl Iterator<Item = &Vec<Point>> {
        let trenches = self.known.trenches.iter().zip(&self.known.around_trenches);
        let close = trenches.filter(move |(_, around)| around.is_within(metres, point));
        close.map(|(trench, _)| trench)
    }

    /// How high the ground is here, in metres above the plain.
    pub fn height(&self, point: Point) -> f32 {
        if self.region.is_some() {
            return Isthmus::get().height(point);
        }
        self.height_on_maps(point) + relief::rises(point, self.relief_left(point))
    }

    /// How much of the small dips and mounds is left here.
    fn relief_left(&self, at: Point) -> f32 {
        const WIDE: i32 = 20;
        let Extent { corner, wide, deep } = self.extent();
        let (columns, rows) = (wide / WIDE, deep / WIDE);
        let middle = |from: i32, square: i32| from as f32 + (square as f32 + 0.5) * WIDE as f32;
        let left = self.known.relief_left.get_or_init(|| {
            let squares = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
            let left = squares.map(|(column, row)| {
                relief::left_on(self.lies_here(Point {
                    east: middle(corner.east, column),
                    north: middle(corner.north, row),
                }))
            });
            left.collect()
        });
        let from_the_corner = (at.east - corner.east as f32, at.north - corner.north as f32);
        relief::left_between(from_the_corner, WIDE as f32, |column, row| {
            left[(row.clamp(0, rows - 1) * columns + column.clamp(0, columns - 1)) as usize]
        })
    }

    /// The same without the dips and mounds that are too small for a map.
    pub(crate) fn height_on_maps(&self, point: Point) -> f32 {
        if self.region.is_some() {
            return Isthmus::get().height_on_maps(point);
        }
        let rises = |(top, reach): &(Point, i32)| {
            let part = point.distance(*top) / *reach as f32;
            if part < 1.0 {
                HILLS_RISE * (1.0 - part * part).powi(2)
            } else {
                0.0
            }
        };
        self.known.hills.iter().map(rises).sum()
    }

    pub(crate) fn is_on_a_hill(&self, point: Point) -> bool {
        if self.region.is_some() {
            return Country::is_on_a_hill(point);
        }
        let on = |(top, reach): &(Point, i32)| point.distance(*top) <= *reach as f32;
        self.known.hills.iter().any(on)
    }

    /// Whether this is in a prepared trench.
    pub(crate) fn is_entrenched(&self, point: Point) -> bool {
        const WITHIN: f32 = 30.0;
        let mut trenches = self.trenches_within(WITHIN, point);
        trenches.any(|trench| is_near(trench, point, WITHIN))
    }

    /// The closest place in a trench, if one is this near.
    pub(crate) fn trench_near(&self, point: Point, within: f32) -> Option<Point> {
        let trenches = self.trenches_within(within, point);
        let trenches = trenches.map(|trench| (along(trench, point), trench));
        let nearest = trenches.min_by(|a, b| a.0.1.total_cmp(&b.0.1));
        nearest
            .filter(|((_, distance), _)| *distance <= within)
            .map(|((metres, _), trench)| walk_along(trench, metres))
    }

    /// Where the platoons' parts of all trenches are, the Sector's own first.
    pub fn strongpoints(&self) -> impl Iterator<Item = Strongpoint> {
        self.known.parts.iter().flatten().copied()
    }

    /// Only the Sector's own.
    pub fn own_strongpoints(&self) -> impl Iterator<Item = Strongpoint> {
        let own = &self.known.parts[..self.trenches.len() - self.trenches_of_others];
        own.iter().flatten().copied()
    }

    /// Those of the Sector's own part of the main line.
    pub fn main_line(&self) -> impl Iterator<Item = Strongpoint> {
        let own = &self.known.parts[..self.main_trenches];
        own.iter().flatten().copied()
    }

    /// The strongpoints of the main line that are closest to where the two main roads go through it.
    pub(crate) fn by_the_main_roads(&self) -> Vec<Point> {
        let by_the_road = self.main_roads.iter().map(|road| {
            let away = |part: &Strongpoint| self.away_from_road(*road, part.at);
            let nearest = self.main_line().min_by(|a, b| away(a).total_cmp(&away(b)));
            nearest.expect("there are trenches").at
        });
        let others = self.main_guns.iter().map(|at| (*at).into());
        by_the_road.chain(others).collect()
    }

    /// Which way someone in the trench here looks, as a bearing in radians to the right of north.
    pub(crate) fn trench_faces(&self, point: Point) -> f32 {
        let away = |part: &Strongpoint| part.at.distance(point);
        let nearest = self
            .strongpoints()
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.expect("there are trenches").faces
    }

    /// Which trench this is in or next to, if any.
    pub(crate) fn trench_at(&self, point: Point) -> Option<usize> {
        const WITHIN: f32 = 100.0;
        let trenches = self.known.trenches.iter().zip(&self.known.around_trenches);
        let is_here = |(trench, around): (&Vec<Point>, &Around)| {
            around.is_within(WITHIN, point) && is_near(trench, point, WITHIN)
        };
        trenches.into_iter().position(is_here)
    }

    /// Which trench this telephone is in, if any.
    pub(crate) fn trench_of_telephone(&self, index: usize) -> Option<usize> {
        self.known.trenches_with_telephones[index]
    }

    /// Where the Staff puts the platoons of a company that is sent here: in a prepared trench
    /// if there is one, or else among trees or houses. Nobody is put on water.
    pub(crate) fn positions(&self, place: Place) -> [Point; PLATOONS] {
        let middle = Point::from(place);
        let trenches = self.known.trenches.iter().zip(&self.known.around_trenches);
        let trenches = trenches.zip(&self.known.parts);
        let nearest = trenches
            .filter(|((_, around), parts)| {
                parts.len() >= PLATOONS && around.is_within(TRENCH_WITHIN, middle)
            })
            .map(|((trench, _), parts)| (along(trench, middle), parts))
            .min_by(|a, b| a.0.1.total_cmp(&b.0.1));
        match nearest {
            Some(((metres, distance), parts)) if distance <= TRENCH_WITHIN => {
                let off = |first: &usize| {
                    let its = &parts[*first..first + PLATOONS];
                    let middle = (its[0].along + its[PLATOONS - 1].along) / 2.0;
                    (middle - metres).abs()
                };
                let first = (0..=parts.len() - PLATOONS)
                    .min_by(|a, b| off(a).total_cmp(&off(b)))
                    .expect("a company fits into it");
                std::array::from_fn(|index| parts[first + index].at)
            }
            _ => std::array::from_fn(|index| {
                let from_the_middle = index as f32 - (PLATOONS - 1) as f32 / 2.0;
                let spot = Point {
                    east: middle.east + from_the_middle * BETWEEN_PLATOONS,
                    ..middle
                };
                self.shore(self.cover_near(self.within(spot)), Frozen::OPEN)
            }),
        }
    }

    /// Where the Staff puts a single platoon that is sent here.
    pub(crate) fn position(&self, place: Place) -> Point {
        let spot = Point::from(place);
        let away = |part: &Strongpoint| part.at.distance(spot);
        let nearest = self
            .strongpoints()
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        match nearest {
            Some(part) if away(&part) <= BETWEEN_PLATOONS => part.at,
            _ => self.shore(self.cover_near(spot), Frozen::OPEN),
        }
    }

    /// Every dry place that someone on foot can get to from here without going over water, however thick its
    /// ice is. Those that cost the least come first, but never before a place on the way to them.
    pub(crate) fn dry_land_around(
        &self,
        from: Point,
        costs: impl Fn(Point) -> f32,
    ) -> impl Iterator<Item = Point> {
        let squares = self.known.squares;
        let steps = GroundSteps::of(Mover::Skis, Frozen::OPEN);
        let first = squares.square_at(from);
        let mut is_known = HashSet::from([first]);
        let mut open = BinaryHeap::from([Reverse((0, first))]);
        let goes_on = move || {
            let Reverse((_, here)) = open.pop()?;
            for next in squares.around(here).into_iter().flatten() {
                if self.step_into(next, &steps).is_some() && is_known.insert(next) {
                    let cost = (costs(squares.middle_of(next)) * 1_000.0) as u32;
                    open.push(Reverse((cost, next)));
                }
            }
            Some(here)
        };
        let dry =
            std::iter::from_fn(goes_on).filter(|it| self.is_firm(*it, Mover::Foot, Frozen::OPEN));
        dry.map(move |it| {
            if it == first {
                from
            } else {
                squares.middle_of(it)
            }
        })
    }

    fn cover_near(&self, spot: Point) -> Point {
        let around = (-COVER_WITHIN..=COVER_WITHIN).step_by(SQUARE as usize);
        let mut spots = around.clone().flat_map(|east| {
            around.clone().map(move |north| Point {
                east: spot.east + east as f32,
                north: spot.north + north as f32,
            })
        });
        let mut nearest = spot;
        let mut distance = f32::INFINITY;
        for found in &mut spots {
            let away = found.distance(spot);
            if self.within(found) == found
                && matches!(self.ground(found), Ground::Woods | Ground::Village)
                && away < distance
            {
                (nearest, distance) = (found, away);
            }
        }
        nearest
    }

    /// The fastest way there over this ice, ending exactly at `to`, or nothing if there is none.
    pub(crate) fn route(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        ice: Frozen,
    ) -> Option<Vec<Point>> {
        self.route_around(from, to, mover, ice, |_| false)
    }

    /// Whether they can stand here and get away again. Only some have bridges, so for the others even a narrow
    /// river is no place to go to.
    fn is_firm(&self, square: usize, mover: Mover, ice: Frozen) -> bool {
        let bears = |water: Water| ice.bears(water) >= mover.needs();
        let is_bridged = mover.has_bridges() && self.known.grounds[square] != Ground::Ice;
        if !is_bridged && !self.water_in(square).is_none_or(bears) {
            return false;
        }
        let mainland = &self.known.mainland;
        self.known.grounds[square] == Ground::Ice || mainland.is_empty() || mainland[square]
    }

    /// The nearest place to this one that bears anyone on foot now, with or without bridges. Nobody goes to
    /// an island.
    pub(crate) fn shore(&self, point: Point, ice: Frozen) -> Point {
        self.shore_for(point, Mover::Foot, ice)
    }

    /// The same for someone who may have bridges.
    pub(crate) fn shore_for(&self, point: Point, mover: Mover, ice: Frozen) -> Point {
        let point = self.within(point);
        if self.is_firm(self.known.squares.square_at(point), mover, ice) {
            return point;
        }
        let squares = self.known.squares;
        let middle = squares.square_at(point);
        let away = |square: &usize| squares.middle_of(*square).distance(point);
        // A square further out can be closer than one in a corner, but not by more than this.
        let mut found: Option<(usize, f32)> = None;
        for around in 1.. {
            let window = squares.window(middle, middle, around);
            if let Some((square, _)) = found.filter(|(_, away)| {
                *away <= (around - 1) as f32 * SQUARE as f32 || window.is_all_of(squares)
            }) {
                return squares.middle_of(square);
            }
            let edge = window.edge().map(|it| window.on_the_map(squares, it));
            let dry = edge.filter(|it| self.is_firm(*it, mover, ice));
            let nearest = dry
                .map(|it| (it, away(&it)))
                .chain(found)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            found = nearest;
        }
        unreachable!("no map is all water")
    }

    /// The way there, or none at all if they can't get there. Whoever is sent onto open water only goes as
    /// far as the shore.
    pub(crate) fn way_for_men(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        ice: Frozen,
    ) -> Vec<Point> {
        let way = self.route(from, self.shore_for(to, mover, ice), mover, ice);
        way.unwrap_or_default()
    }

    /// Whether the ice on this way bore them before, and doesn't any more.
    pub(crate) fn has_thawed(
        &self,
        way: &[Point],
        mover: Mover,
        before: Frozen,
        ice: Frozen,
    ) -> bool {
        let [before, now] = [before, ice].map(|ice| GroundSteps::of(mover, ice));
        let squares = way.iter().map(|at| self.known.squares.square_at(*at));
        let mut squares = squares.map(|it| [&before, &now].map(|steps| self.step_into(it, steps)));
        squares.any(|[before, now]| before.is_some() && now.is_none())
    }

    /// The way off ice that doesn't bear them, or none at all if they stand on firm ground.
    pub(crate) fn way_ashore(&self, from: Point, mover: Mover, ice: Frozen) -> Vec<Point> {
        let ashore = self.shore_for(from, mover, ice);
        if ashore == from {
            Vec::new()
        } else {
            vec![ashore]
        }
    }

    /// Plans this way again once the ice doesn't bear them any more, with the next point last. Whoever stands
    /// on that ice gets ashore first, and stays there if there is no other way.
    pub(crate) fn plans_again(
        &self,
        way: &mut Vec<Point>,
        from: Point,
        mover: Mover,
        (before, ice): (Frozen, Frozen),
    ) {
        let has_thawed = |way: &[Point]| self.has_thawed(way, mover, before, ice);
        if !has_thawed(way) && !has_thawed(&[from]) {
            return;
        }
        let to = way.first().copied().unwrap_or(from);
        let ashore = self.way_ashore(from, mover, ice);
        let starts = ashore.first().copied().unwrap_or(from);
        *way = self.way_for_men(starts, to, mover, ice);
        way.reverse();
        // It can lead no further than the shore.
        if way.last() != ashore.first() {
            way.extend(ashore);
        }
    }

    /// The fastest way there that leads past every place that has to be avoided.
    pub(crate) fn route_around(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        ice: Frozen,
        is_avoided: impl Fn(Point) -> bool,
    ) -> Option<Vec<Point>> {
        let squares = self.known.squares;
        let way = self.looks_around(from, to, mover, ice, |window, ends, steps| {
            self.way_within(window, ends, steps, &is_avoided)
        })?;
        let on_it = way.into_iter().map(|it| squares.middle_of(it));
        Some(on_it.chain([to]).collect())
    }

    /// Whether `route_around` finds a way, which is quicker to tell than the fastest one is to find.
    pub(crate) fn is_there_a_way_around(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        ice: Frozen,
        is_avoided: impl Fn(Point) -> bool,
    ) -> bool {
        let squares = self.known.squares;
        let found = self.looks_around(from, to, mover, ice, |window, ends, steps| {
            let ends = (
                window.within(squares, ends.0),
                window.within(squares, ends.1),
            );
            self.can_meet_within(window, ends, steps, &is_avoided)
                .then_some(())
        });
        found.is_some()
    }

    /// Looks for something between two places, first close to the straight way and then further around it.
    fn looks_around<T>(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        ice: Frozen,
        look: impl Fn(Window, (usize, usize), &GroundSteps) -> Option<T>,
    ) -> Option<T> {
        let squares = self.known.squares;
        let (start, goal) = (squares.square_at(from), squares.square_at(to));
        let steps = GroundSteps::of(mover, ice);
        if self.step_into(goal, &steps).is_none() && start != goal {
            return None;
        }
        if !self.hang_together(start, goal, mover, ice) {
            return None;
        }
        // Almost every way is close to the straight one.
        let straight = squares.window(start, goal, 0);
        let around = LOOKS_AROUND.max(straight.squares().div_ceil(2));
        for around in [around, around * WIDER] {
            let window = squares.window(start, goal, around);
            let found = look(window, (start, goal), &steps);
            if found.is_some() || window.is_all_of(squares) {
                return found;
            }
        }
        // Nobody marches around half the country.
        None
    }

    /// Every square whose middle is this close to one of these points.
    pub(crate) fn squares_near(&self, points: &[Point], metres: f32) -> SomeSquares {
        let squares = self.known.squares;
        let mut near = SomeSquares(vec![0; squares.count().div_ceil(64)]);
        let reach = (metres / SQUARE as f32).ceil() as i32;
        for point in points {
            for (column, row) in
                (-reach..=reach).flat_map(|it| (-reach..=reach).map(move |row| (it, row)))
            {
                let there = Point {
                    east: point.east + (column * SQUARE) as f32,
                    north: point.north + (row * SQUARE) as f32,
                };
                let square = squares.square_at(there);
                if squares.middle_of(square).distance(*point) <= metres {
                    near.0[square / 64] |= 1 << (square % 64);
                }
            }
        }
        near
    }

    /// Whether the middle of the square that this is in belongs to those.
    pub(crate) fn is_in_one_of(&self, point: Point, squares: &SomeSquares) -> bool {
        let square = self.known.squares.square_at(point);
        squares.0[square / 64] >> (square % 64) & 1 == 1
    }

    /// Whether there is any way at all from one square to the other.
    fn hang_together(&self, start: usize, goal: usize, mover: Mover, ice: Frozen) -> bool {
        let finds = || self.parts_for(&GroundSteps::of(mover, ice));
        let parts = self.known.joined.parts(mover, ice, finds);
        // Whoever stands where nobody can go gets out on any side.
        parts[start] == NOWHERE || parts[start] == parts[goal]
    }

    /// The number of the part of the map that each square belongs to, all of which one can get to from each
    /// other.
    fn parts_for(&self, steps: &GroundSteps) -> Vec<u32> {
        let squares = self.known.squares;
        let all = squares.window(0, squares.count() - 1, 0);
        let mut parts = vec![NOWHERE; squares.count()];
        let mut open = Vec::new();
        for first in 0..squares.count() {
            if parts[first] != NOWHERE || self.step_into(first, steps).is_none() {
                continue;
            }
            parts[first] = first as u32 + 1;
            open.push(first);
            while let Some(square) = open.pop() {
                for (next, is_across) in all.around(square) {
                    if parts[next] == NOWHERE
                        && self.step_into(next, steps).is_some()
                        && !(is_across && self.is_between_waters(all, (square, next), steps))
                    {
                        parts[next] = parts[first];
                        open.push(next);
                    }
                }
            }
        }
        parts
    }

    /// Nobody slips through where two squares of water touch at their corners.
    fn is_between_waters(
        &self,
        window: Window,
        (one, other): (usize, usize),
        steps: &GroundSteps,
    ) -> bool {
        window.beside_both(one, other).into_iter().all(|it| {
            let it = window.on_the_map(self.known.squares, it);
            self.water_in(it).is_some() && self.step_into(it, steps).is_none()
        })
    }

    /// How long it takes into this square from the one beside it and from the one across a corner, in
    /// tenths of a second.
    fn step_into(&self, square: usize, steps: &GroundSteps) -> Option<[u32; 2]> {
        let ground = self.known.grounds[square];
        match self.water_in(square) {
            Some(water) if ground == Ground::Ice => steps.over_water[water as usize],
            Some(water) if !steps.has_bridges && steps.over_water[water as usize].is_none() => None,
            _ => steps.over[ground as usize],
        }
    }

    /// Whether these hang together within a part of the map. It looks from both ends at once, each side going on
    /// from where it is closest to the other end, so that an end with enemies all around it is found out after a few squares.
    fn can_meet_within(
        &self,
        window: Window,
        ends: (usize, usize),
        steps: &GroundSteps,
        is_avoided: &impl Fn(Point) -> bool,
    ) -> bool {
        let squares = self.known.squares;
        let (start, goal) = ends;
        let is_open = |square: usize| {
            let square = window.on_the_map(squares, square);
            self.step_into(square, steps).is_some() && !is_avoided(squares.middle_of(square))
        };
        if start == goal || !is_open(goal) {
            return start == goal;
        }
        let first = |square: usize, towards: usize| {
            let (beside, across) = window.fewest_steps(square, towards);
            Reverse((beside + across, square))
        };
        let mut seen_by: Vec<Option<bool>> = vec![None; window.count()];
        (seen_by[start], seen_by[goal]) = (Some(true), Some(false));
        let from_start = BinaryHeap::from([first(start, goal)]);
        let mut sides = [
            (from_start, goal, true),
            (BinaryHeap::from([first(goal, start)]), start, false),
        ];
        loop {
            for (open, towards, side) in &mut sides {
                let Some(Reverse((_, square))) = open.pop() else {
                    return false;
                };
                for (next, is_across) in window.around(square) {
                    if seen_by[next] == Some(*side)
                        || is_across && self.is_between_waters(window, (square, next), steps)
                    {
                        continue;
                    }
                    if seen_by[next].is_some() {
                        return true;
                    }
                    if is_open(next) {
                        seen_by[next] = Some(*side);
                        open.push(first(next, *towards));
                    }
                }
            }
        }
    }

    /// Every square that one can go to from this one, and how long it takes.
    fn steps_from(
        &self,
        window: Window,
        square: usize,
        steps: &GroundSteps,
    ) -> impl Iterator<Item = (usize, u32)> {
        window.around(square).filter_map(move |(next, is_across)| {
            let step = self.step_into(window.on_the_map(self.known.squares, next), steps)?;
            let is_open = !is_across || !self.is_between_waters(window, (square, next), steps);
            is_open.then_some((next, step[usize::from(is_across)]))
        })
    }

    /// The squares on the fastest way within a part of the map, without the first and the last.
    fn way_within(
        &self,
        window: Window,
        (start, goal): (usize, usize),
        steps: &GroundSteps,
        is_avoided: &impl Fn(Point) -> bool,
    ) -> Option<Vec<usize>> {
        let squares = self.known.squares;
        let (start, goal) = (window.within(squares, start), window.within(squares, goal));
        if !self.can_meet_within(window, (start, goal), steps, is_avoided) {
            return None;
        }
        let mut cost = vec![u32::MAX; window.count()];
        let mut before = vec![start; window.count()];
        let left = |square: usize| window.fewest_steps(square, goal);
        let left = |square| {
            let (beside, across) = left(square);
            beside * steps.fastest[0] + across * steps.fastest[1]
        };
        // The shortest first. One number for how long it takes and for the square is quicker to compare
        // than two.
        let first = |takes: u32, square: usize| u64::from(!takes) << 32 | square as u64;
        let mut open = BinaryHeap::from([first(left(start), start)]);
        cost[start] = 0;
        while let Some(next) = open.pop() {
            let (takes, square) = (!((next >> 32) as u32), (next & 0xffff_ffff) as usize);
            if square == goal {
                break;
            }
            let so_far = cost[square];
            if takes > so_far + left(square) {
                continue;
            }
            for (next, step) in self.steps_from(window, square, steps) {
                let there = so_far + step;
                let at = || squares.middle_of(window.on_the_map(squares, next));
                if there < cost[next] && !is_avoided(at()) {
                    cost[next] = there;
                    before[next] = square;
                    open.push(first(there + left(next), next));
                }
            }
        }
        if cost[goal] == u32::MAX {
            return None;
        }
        let mut way = Vec::new();
        let mut square = goal;
        while square != start {
            square = before[square];
            if square != start {
                way.push(window.on_the_map(squares, square));
            }
        }
        way.reverse();
        Some(way)
    }
}

/// How long it takes someone into a square with each kind of ground at one time, from beside it and across
/// a corner, in tenths of a second. Nothing where they can't go.
struct GroundSteps {
    over: [Option<[u32; 2]>; Ground::ALL.len()],
    over_water: [Option<[u32; 2]>; Water::ALL.len()],
    has_bridges: bool,
    /// Over the best ground that there is.
    fastest: [u32; 2],
}

/// How long it takes into a square at so many metres each second.
const fn steps_at(pace: f32) -> [u32; 2] {
    let beside = SQUARE as f32 / pace * 10.0;
    [beside as u32, (beside * std::f32::consts::SQRT_2) as u32]
}

impl GroundSteps {
    fn of(mover: Mover, ice: Frozen) -> Self {
        let over = |ground: Ground| ground.pace(mover).map(steps_at);
        let over_water = Water::ALL.map(|water| match mover {
            _ if ice.bears(water) < mover.needs() => None,
            Mover::Tanks => over(Ground::Open),
            _ => over(Ground::Ice),
        });
        let over = Ground::ALL.map(over);
        let all = over.iter().chain(&over_water).flatten();
        Self {
            fastest: *all.min().expect("everyone goes somewhere"),
            over,
            over_water,
            has_bridges: mover.has_bridges(),
        }
    }
}

impl Ground {
    /// In their order.
    pub(crate) const ALL: [Self; 6] = [
        Self::Open,
        Self::Woods,
        Self::Swamp,
        Self::Ice,
        Self::Road,
        Self::Village,
    ];

    /// Metres each second, or nothing where this mover can't go.
    pub(crate) fn pace(self, mover: Mover) -> Option<f32> {
        // Trucks crawl through snow. Off the roads they follow tracks that men have trodden.
        // Horses walk.
        let (skis, foot, tanks, trucks, sleds) = match self {
            Self::Road | Self::Village => (2.0, 1.4, Some(2.0), 5.0, 1.5),
            Self::Open => (1.5, 1.0, Some(1.5), 1.5, 1.2),
            Self::Ice => (1.6, 1.0, None, 2.5, 1.4),
            Self::Woods => (1.0, 0.6, None, 1.0, 0.9),
            Self::Swamp => (0.8, 0.5, None, 0.7, 0.8),
        };
        match mover {
            Mover::Skis => Some(skis),
            Mover::Foot => Some(foot),
            Mover::Tanks => tanks,
            Mover::Trucks | Mover::SovietTrucks => Some(trucks),
            Mover::Sleds | Mover::SovietSleds => Some(sleds),
        }
    }

    /// How far away men can be seen where nothing hides them, in metres.
    pub(crate) const SEEN_FROM_AFAR: f32 = 800.0;

    /// From how far away men who stand here can be seen, in metres.
    pub(crate) fn seen_from(self) -> f32 {
        match self {
            Self::Woods | Self::Village => 500.0,
            Self::Open | Self::Swamp | Self::Ice | Self::Road => Self::SEEN_FROM_AFAR,
        }
    }
}

impl Area {
    fn contains(&self, point: Point) -> bool {
        let mut inside = false;
        for (index, corner) in self.corners.iter().enumerate() {
            let a = Point::from(*corner);
            let b = Point::from(self.corners[(index + 1) % self.corners.len()]);
            let crosses = (a.north > point.north) != (b.north > point.north);
            if crosses {
                let share = (point.north - a.north) / (b.north - a.north);
                inside ^= point.east < a.east + share * (b.east - a.east);
            }
        }
        inside
    }
}

impl Point {
    pub fn distance(self, other: Self) -> f32 {
        // This is asked all day long, and `hypot` is many times slower.
        ((self.east - other.east).powi(2) + (self.north - other.north).powi(2)).sqrt()
    }

    pub(crate) fn is_within(self, metres: f32, other: Self) -> bool {
        self.distance(other) <= metres
    }

    /// Which way another point is, as a part of the way to the east and to the north.
    pub(crate) fn heads_for(self, other: Self) -> Self {
        let away = self.distance(other);
        Self {
            east: (other.east - self.east) / away,
            north: (other.north - self.north) / away,
        }
    }

    /// This far of the way to another point, from 0 to 1.
    pub fn towards(self, other: Self, part: f32) -> Self {
        Self {
            east: self.east + (other.east - self.east) * part,
            north: self.north + (other.north - self.north) * part,
        }
    }
}

impl From<Place> for Point {
    fn from(place: Place) -> Self {
        Self {
            east: place.east as f32,
            north: place.north as f32,
        }
    }
}

impl From<Point> for Place {
    fn from(point: Point) -> Self {
        Self {
            east: point.east.round() as i32,
            north: point.north.round() as i32,
        }
    }
}

impl Squares {
    /// Those of a whole map.
    pub fn of(extent: Extent) -> Self {
        Self {
            corner: extent.corner,
            columns: (extent.wide / SQUARE) as usize,
            rows: (extent.deep / SQUARE) as usize,
        }
    }

    pub fn count(self) -> usize {
        self.columns * self.rows
    }

    fn within(self, point: Point) -> Point {
        let clamp = |metres: f32, from: i32, squares: usize| {
            metres.clamp(from as f32, (from + squares as i32 * SQUARE - 1) as f32)
        };
        Point {
            east: clamp(point.east, self.corner.east, self.columns),
            north: clamp(point.north, self.corner.north, self.rows),
        }
    }

    pub fn square_at(self, point: Point) -> usize {
        let point = self.within(point);
        let square = |metres: f32, from: i32| ((metres - from as f32) / SQUARE as f32) as usize;
        square(point.north, self.corner.north) * self.columns + square(point.east, self.corner.east)
    }

    pub fn middle_of(self, square: usize) -> Point {
        let middle = |from: i32, index: usize| from as f32 + (index as f32 + 0.5) * SQUARE as f32;
        Point {
            east: middle(self.corner.east, square % self.columns),
            north: middle(self.corner.north, square / self.columns),
        }
    }

    /// The four squares beside this one, as far as there are any.
    pub fn around(self, square: usize) -> [Option<usize>; 4] {
        let (column, row) = (square % self.columns, square / self.columns);
        [
            (column > 0).then(|| square - 1),
            (column + 1 < self.columns).then(|| square + 1),
            (row > 0).then(|| square - self.columns),
            (row + 1 < self.rows).then(|| square + self.columns),
        ]
    }

    /// Everything between two squares, and so many squares around that.
    fn window(self, one: usize, other: usize, around: usize) -> Window {
        let reach = |one: usize, other: usize, all: usize| {
            one.min(other).saturating_sub(around)..(one.max(other) + around + 1).min(all)
        };
        let column = |square: usize| square % self.columns;
        let row = |square: usize| square / self.columns;
        let columns = reach(column(one), column(other), self.columns);
        let rows = reach(row(one), row(other), self.rows);
        Window {
            from: (columns.start, rows.start),
            columns: columns.len(),
            rows: rows.len(),
        }
    }
}

/// Some of the squares of a map, with a bit for each square there is.
pub(crate) struct SomeSquares(Vec<u64>);

/// A part of the map in which someone looks for a way.
#[derive(Clone, Copy, Debug)]
struct Window {
    /// Its first column and row on the map.
    from: (usize, usize),
    columns: usize,
    rows: usize,
}

impl Window {
    fn count(self) -> usize {
        self.columns * self.rows
    }

    /// How many squares it is wide or deep, whichever is more.
    fn squares(self) -> usize {
        self.columns.max(self.rows)
    }

    fn is_all_of(self, squares: Squares) -> bool {
        self.count() == squares.count()
    }

    /// The number in here of a square of the map.
    fn within(self, squares: Squares, square: usize) -> usize {
        let (column, row) = (square % squares.columns, square / squares.columns);
        (row - self.from.1) * self.columns + column - self.from.0
    }

    /// The squares that have fewer than all eight around them.
    fn edge(self) -> impl Iterator<Item = usize> {
        (0..self.rows).flat_map(move |row| {
            let is_whole = row == 0 || row + 1 == self.rows;
            let apart = if is_whole {
                1
            } else {
                (self.columns - 1).max(1)
            };
            (0..self.columns)
                .step_by(apart)
                .map(move |column| row * self.columns + column)
        })
    }

    /// The other way round.
    fn on_the_map(self, squares: Squares, square: usize) -> usize {
        let (column, row) = (square % self.columns, square / self.columns);
        (row + self.from.1) * squares.columns + column + self.from.0
    }

    /// The squares around this one, and whether they are across a corner.
    fn around(self, square: usize) -> impl Iterator<Item = (usize, bool)> {
        let (column, row) = (square % self.columns, square / self.columns);
        let reach =
            |at: usize, all: usize| -> Range<usize> { at.saturating_sub(1)..(at + 2).min(all) };
        let columns = reach(column, self.columns);
        reach(row, self.rows)
            .flat_map(move |up| columns.clone().map(move |right| (right, up)))
            .filter(move |there| *there != (column, row))
            .map(move |(right, up)| (up * self.columns + right, right != column && up != row))
    }

    /// The two squares that are beside both of these, which lie across a corner from each other.
    fn beside_both(self, one: usize, other: usize) -> [usize; 2] {
        let (column, row) = (|it: usize| it % self.columns, |it: usize| it / self.columns);
        [
            row(one) * self.columns + column(other),
            row(other) * self.columns + column(one),
        ]
    }

    /// The fewest steps from one square to another, beside each other and across corners.
    fn fewest_steps(self, from: usize, to: usize) -> (u32, u32) {
        let columns = (from % self.columns).abs_diff(to % self.columns);
        let rows = (from / self.columns).abs_diff(to / self.columns);
        let across = columns.min(rows);
        ((columns.max(rows) - across) as u32, across as u32)
    }
}

fn legs(line: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    line.windows(2).map(|leg| (leg[0], leg[1]))
}

fn length(line: &[Point]) -> f32 {
    legs(line).map(|(from, to)| from.distance(to)).sum()
}

/// The point after this many metres of the line.
fn walk_along(line: &[Point], mut metres: f32) -> Point {
    for (from, to) in legs(line) {
        let leg = from.distance(to);
        if metres <= leg {
            return from.towards(to, metres / leg);
        }
        metres -= leg;
    }
    line[line.len() - 1]
}

pub(crate) fn every_metres(line: &[Point], step: f32) -> impl Iterator<Item = Point> {
    let steps = (length(line) / step) as usize;
    (0..=steps).map(move |index| walk_along(line, index as f32 * step))
}

/// Whether a point is this close to a line. Battles ask this for every man all the time, and most legs are
/// so far away that a look at their ends is enough.
pub(crate) fn is_near(line: &[Point], point: Point, within: f32) -> bool {
    let reaches = |one: f32, other: f32, at: f32| {
        at >= one.min(other) - within && at <= one.max(other) + within
    };
    line.windows(2).any(|leg| {
        reaches(leg[0].east, leg[1].east, point.east)
            && reaches(leg[0].north, leg[1].north, point.north)
            && along(leg, point).1 <= within
    })
}

/// How many metres along the line the nearest point of it is, and how far away.
pub(crate) fn along(line: &[Point], point: Point) -> (f32, f32) {
    let mut before = 0.0;
    let mut nearest = (0.0, f32::INFINITY);
    for (from, to) in legs(line) {
        let leg = from.distance(to);
        let ahead = (point.east - from.east) * (to.east - from.east)
            + (point.north - from.north) * (to.north - from.north);
        let part = (ahead / leg.powi(2)).clamp(0.0, 1.0);
        let distance = from.towards(to, part).distance(point);
        if distance < nearest.1 {
            nearest = (before + part * leg, distance);
        }
        before += leg;
    }
    nearest
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Land;
    use crate::isthmus::tests::anywhere;
    use crate::water::tests::{any_frozen, ever_more_frozen};

    proptest! {
        #![proptest_config(ProptestConfig { cases: 2_000, ..Default::default() })]

        #[test]
        fn whoever_is_near_a_line_is_within_that_distance_of_it(
            part in 0.0f32..1.0, east in -9.0f32..9.0, north in -9.0f32..9.0, within in 1.0f32..9.0,
        ) {
            let known = &Land::summa().ground.known;
            for line in known.trenches.iter().chain(&known.roads) {
                let on_it = walk_along(line, part * length(line));
                let point = Point { east: on_it.east + east, north: on_it.north + north };
                let is_near = is_near(line, point, within);
                prop_assert_eq!(is_near, along(line, point).1 <= within);
            }
        }

        #[test]
        fn a_point_that_is_there_twice_changes_no_strongpoint(
            corners in prop::collection::vec((-400i32..400, -400i32..400, 1usize..4), 2..6),
        ) {
            let trench = |repeats: bool| -> Vec<Point> {
                let points = corners.iter().flat_map(|&(east, north, times)| {
                    let point = Point { east: east as f32, north: north as f32 };
                    std::iter::repeat_n(point, if repeats { times } else { 1 })
                });
                points.collect()
            };
            prop_assert_eq!(divide(&trench(true)), divide(&trench(false)));
        }
    }

    /// The ground of the region that this is in.
    pub(crate) fn ground_at(at: Point) -> &'static Terrain {
        Terrain::of_region(Extent::of(at))
    }

    /// Any place on one of the grounds where someone can stand at first.
    pub(crate) fn on_the_isthmus() -> impl Strategy<Value = Point> {
        anywhere().prop_map(|at| ground_at(at).shore(at, Frozen::OPEN))
    }

    /// One of the divisions on the ground that this is on.
    pub(crate) fn a_land_at(at: Point) -> Land {
        let here = Some(Extent::of(at));
        let all = Land::on_the_first_day().iter();
        let its: Vec<_> = all.filter(|it| it.ground.region == here).collect();
        *its[at.east.abs() as usize % its.len()]
    }

    /// Somewhere on a lake, a river or the sea.
    pub(crate) fn on_the_water() -> impl Strategy<Value = Point> {
        anywhere().prop_filter("it is water", |at| {
            ground_at(*at).ground(*at) == Ground::Ice
        })
    }

    /// Whether the ice or a bridge bears them here.
    pub(crate) fn bears_them(at: Point, mover: Mover, ice: Frozen) -> bool {
        let ground = ground_at(at);
        let has_a_bridge = mover.has_bridges() && ground.ground(at) != Ground::Ice;
        ground.bears(at, ice) >= mover.needs() || has_a_bridge
    }

    /// Another place that is this far from it at most.
    pub(crate) fn close_to(from: Point, (east, north): (f32, f32)) -> Point {
        let ground = ground_at(from);
        let there = Point {
            east: from.east + east,
            north: from.north + north,
        };
        ground.shore(there, Frozen::OPEN)
    }

    fn a_mover() -> impl Strategy<Value = Mover> {
        prop::sample::select(Mover::ALL.to_vec())
    }

    fn aside_of_it() -> impl Strategy<Value = (f32, f32)> {
        (-2_000.0f32..2_000.0, -2_000.0f32..2_000.0)
    }

    pub(crate) fn aside() -> impl Strategy<Value = (f32, f32)> {
        (-6_000.0f32..6_000.0, -6_000.0f32..6_000.0)
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 200, ..Default::default() })]

        /// The ice has to bear whoever goes over it, and only the Finns have bridges.
        #[test]
        fn no_way_leads_over_water_that_does_not_bear_them(
            from in on_the_isthmus(), aside in aside(), mover in a_mover(), ice in any_frozen(),
        ) {
            let ground = ground_at(from);
            let way = ground.route(from, close_to(from, aside), mover, ice);
            let mut before = from;
            for at in way.into_iter().flatten() {
                prop_assert!(bears_them(at, mover, ice), "{:?}", at);
                // It goes from one square to the next.
                prop_assert!(before.distance(at) <= 2.0 * SQUARE as f32 * std::f32::consts::SQRT_2);
                before = at;
            }
        }

        /// Nobody else changes their way, and whoever can still get there does.
        #[test]
        fn whoever_was_on_ice_that_thaws_gets_off_it_and_goes_around(
            at in on_the_water(), stands_on_ice: bool, goes: bool, aside in aside(), mover in a_mover(),
            (ice, before) in ever_more_frozen(),
        ) {
            let ground = ground_at(at);
            let from = if stands_on_ice { at } else { close_to(at, (0.0, 0.0)) };
            let to = close_to(at, aside);
            let planned = ground.route(from, to, mover, before).filter(|_| goes);
            let mut planned = planned.unwrap_or_default();
            planned.reverse();
            let mut way = planned.clone();
            ground.plans_again(&mut way, from, mover, (before, ice));
            let bears = |at: &Point| bears_them(*at, mover, ice);
            if planned.iter().chain([&from]).all(bears) {
                prop_assert_eq!(way, planned);
            } else if bears_them(from, mover, before) {
                prop_assert!(way.iter().all(bears));
                prop_assert!(way.windows(2).all(|it| it[0] != it[1]));
                let there = way.first().copied().unwrap_or(from);
                prop_assert!(bears(&there));
                let ashore = ground.shore_for(from, mover, ice);
                if !planned.is_empty() && ground.route(ashore, to, mover, ice).is_some() {
                    prop_assert!(there == ground.shore_for(to, mover, ice));
                }
            }
        }

        #[test]
        fn a_way_that_is_there_stays_there_when_it_gets_colder(
            from in on_the_isthmus(), aside in aside(), mover in a_mover(),
            (ice, later) in ever_more_frozen(),
        ) {
            let ground = ground_at(from);
            let to = close_to(from, aside);
            // However far the way around the water is, it isn't further than this.
            let is_there = |ice| ground.route(from, to, mover, ice).is_some();
            prop_assert!(!is_there(ice) || is_there(later));
        }

        /// Enemies stand around either end, with or without a gap, and across the country. Whoever goes from square to
        /// square until there are no more finds the same.
        #[test]
        fn two_places_meet_exactly_if_one_can_go_all_the_way(
            from in on_the_isthmus(), aside in aside(), mover in a_mover(), ice in any_frozen(),
            (around_the_goal, standing) in (any::<bool>(), 0..=16_usize), away in 300.0..1_500.0f32,
            others in prop::collection::vec(aside(), 0..20), close in 0.0..600.0f32, wider in 0..60_usize,
        ) {
            let ground = ground_at(from);
            let to = close_to(from, aside);
            let middle = if around_the_goal { to } else { from };
            let ring = (0..standing).map(|it| {
                let (sin, cos) = (std::f32::consts::TAU * it as f32 / 16.0).sin_cos();
                Point { east: middle.east + away * sin, north: middle.north + away * cos }
            });
            let others = others.into_iter().map(|aside| close_to(from, aside));
            let enemies = ground.squares_near(&ring.chain(others).collect::<Vec<_>>(), close);
            let is_avoided = |at| ground.is_in_one_of(at, &enemies);
            let steps = GroundSteps::of(mover, ice);
            let squares = ground.known.squares;
            let ends = (squares.square_at(from), squares.square_at(to));
            let window = squares.window(ends.0, ends.1, wider);
            let (start, goal) = (window.within(squares, ends.0), window.within(squares, ends.1));
            let mut is_seen = vec![false; window.count()];
            is_seen[start] = true;
            let mut left = vec![start];
            while let Some(square) = left.pop() {
                for (next, is_across) in window.around(square) {
                    let on_the_map = window.on_the_map(squares, next);
                    let is_open = ground.step_into(on_the_map, &steps).is_some()
                        && !is_avoided(squares.middle_of(on_the_map))
                        && !(is_across && ground.is_between_waters(window, (square, next), &steps));
                    if is_open && !is_seen[next] {
                        is_seen[next] = true;
                        left.push(next);
                    }
                }
            }
            prop_assert_eq!(ground.can_meet_within(window, (start, goal), &steps, &is_avoided), is_seen[goal]);
            let way = ground.way_within(window, ends, &steps, &is_avoided);
            prop_assert_eq!(way.is_some(), is_seen[goal]);
        }

        /// Around nobody, or with enemies across the whole way or around one end of it.
        #[test]
        fn it_knows_whether_there_is_a_way_without_looking_for_the_fastest(
            from in on_the_isthmus(), aside in aside(), mover in a_mover(), ice in any_frozen(),
            enemies in prop::collection::vec((0.0..1.0f32, aside_of_it()), 0..30), close in 0.0..1_500.0f32,
        ) {
            let ground = ground_at(from);
            let to = close_to(from, aside);
            let enemies = enemies.into_iter().map(|(part, aside)| close_to(from.towards(to, part), aside));
            let enemies = ground.squares_near(&enemies.collect::<Vec<_>>(), close);
            let is_avoided = |at| ground.is_in_one_of(at, &enemies);
            let way = ground.route_around(from, to, mover, ice, is_avoided);
            let is_there = ground.is_there_a_way_around(from, to, mover, ice, is_avoided);
            prop_assert_eq!(is_there, way.is_some());
            // The last one is where it was told to go.
            let on_it = way.iter().flat_map(|way| &way[..way.len() - 1]);
            prop_assert!(on_it.copied().all(|at| !is_avoided(at)));
        }

        /// Whatever was asked before, the parts are those for this mover and this ice, and not many are kept.
        #[test]
        fn the_parts_for_the_ice_are_found_again_and_only_a_few_are_kept(
            asks in prop::collection::vec((0..Mover::ALL.len(), 0..6_usize, any::<bool>()), 1..40),
            ices in prop::collection::vec(any_frozen(), 6),
        ) {
            let joined = Joined::default();
            for (mover, ice, again) in asks {
                let (mover, ice) = (Mover::ALL[mover], ices[ice]);
                // They only have to differ between movers and states of the ice.
                let its = || format!("{mover:?} {ice:?}").bytes().map(u32::from).collect::<Vec<u32>>();
                let found = joined.parts(mover, ice, its);
                prop_assert_eq!(&found[..], &its()[..]);
                if again {
                    let worked_out_twice = || -> Vec<u32> { panic!("the last one is still there") };
                    prop_assert!(Arc::ptr_eq(&found, &joined.parts(mover, ice, worked_out_twice)));
                }
                let kept = joined.parts.iter().map(|it| it.read().unwrap().len()).max();
                prop_assert!(kept <= Some(Joined::KEEPS));
            }
        }

        #[test]
        fn whoever_can_go_there_can_come_back(
            from in on_the_isthmus(), aside in aside(), ice in any_frozen(),
        ) {
            let ground = ground_at(from);
            let to = close_to(from, aside);
            for mover in [Mover::Skis, Mover::Foot] {
                let there = ground.route(from, to, mover, ice).is_some();
                prop_assert_eq!(there, ground.route(to, from, mover, ice).is_some());
            }
        }

        /// The Finns get wherever the Soviets do, because they have the bridges too.
        #[test]
        fn a_bridge_never_closes_a_way(
            from in on_the_isthmus(), aside in aside(), ice in any_frozen(),
        ) {
            let ground = ground_at(from);
            let to = close_to(from, aside);
            let is_there = |mover| ground.route(from, to, mover, ice).is_some();
            prop_assert!(!is_there(Mover::Foot) || is_there(Mover::Skis));
            // Sleds get wherever the men of their side do, and trucks only where sleds do.
            prop_assert_eq!(is_there(Mover::Sleds), is_there(Mover::Skis));
            prop_assert_eq!(is_there(Mover::SovietSleds), is_there(Mover::Foot));
            prop_assert!(!is_there(Mover::Trucks) || is_there(Mover::Sleds));
            prop_assert!(!is_there(Mover::SovietTrucks) || is_there(Mover::SovietSleds));
        }

        #[test]
        fn whoever_has_bridges_is_sent_at_least_as_close_as_whoever_has_none(
            at in anywhere(), ice in any_frozen(),
        ) {
            let ground = ground_at(at);
            let sent = |mover| ground.shore_for(at, mover, ice);
            let away = |mover| sent(mover).distance(at);
            prop_assert!(away(Mover::Skis) <= away(Mover::Foot));
            // A bridge is a place to go to, but open water isn't.
            let square = ground.known.squares.square_at(at);
            let is_on_a_bridge = ground.known.grounds[square] != Ground::Ice
                && ground.water_in(square).is_some()
                && (ground.known.mainland.is_empty() || ground.known.mainland[square]);
            prop_assert!(!is_on_a_bridge || sent(Mover::Skis) == at);
            prop_assert!(!ground.is_open_water(sent(Mover::Skis), ice));
        }

        #[test]
        fn the_shore_bears_men_and_is_no_further_once_the_water_freezes(
            at in anywhere(), (ice, later) in ever_more_frozen(),
        ) {
            let ground = ground_at(at);
            let shore = ground.shore(at, ice);
            prop_assert!(!ground.is_open_water(shore, ice));
            prop_assert_eq!(ground.shore(shore, ice), shore);
            let later = ground.shore(at, later);
            prop_assert!(later.distance(at) <= shore.distance(at));
        }
    }
}
