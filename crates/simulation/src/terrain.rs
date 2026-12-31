use std::collections::BinaryHeap;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::bearings::Bearings;
use crate::footwork::Obstacles;
use crate::unit::PLATOONS;

/// A place on the map of the sector, in whole metres from its south-western corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
}

impl Mover {
    const ALL: [Self; 4] = [Self::Skis, Self::Foot, Self::Tanks, Self::Trucks];
}

/// An area of one kind of ground, with straight sides.
#[derive(Debug, Deserialize)]
pub struct Area {
    pub ground: Ground,
    pub corners: Vec<Place>,
}

/// The ground of a Sector, with north at the top, and of its neighbours as far as it knows them.
///
/// North is always where the Soviets want to get to. The place of a Sector in the War says which way that
/// really is.
#[derive(Debug, Deserialize)]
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
    main_trenches: usize,
    /// The roads that the Soviets come along, by their number.
    main_roads: [usize; 2],
    /// Hills to see far from, with how far they reach.
    pub hills: Vec<(Place, i32)>,
    /// Places with a telephone wire to Headquarters.
    pub telephones: Vec<Place>,
    #[serde(skip)]
    known: Known,
}

/// The squares of the ground that is known, from its south-western corner.
#[derive(Clone, Copy, Debug, Default)]
struct Squares {
    from: Place,
    columns: usize,
    rows: usize,
}

/// What is worked out from the rest, once. The Sector's own roads and trenches come before those of its
/// neighbours.
#[derive(Debug, Default)]
struct Known {
    squares: Squares,
    grounds: Vec<Ground>,
    /// How long it takes from each square to those around it, for each mover.
    steps: [Vec<[u32; 8]>; Mover::ALL.len()],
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
    neighbours: Vec<(Bearings, Land)>,
    obstacles: Obstacles,
}

/// Side of the squares that the ground is worked out in.
const SQUARE: i32 = 100;
/// Instead of how long it takes to a square that a mover can't go to.
const NO_WAY: u32 = u32::MAX;
/// How far a Sector knows the ground of its neighbours, in metres.
pub(crate) const KNOWS_BEYOND: i32 = 2_000;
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
    /// Every Sector is this large, in metres.
    pub const WIDTH: i32 = 7_000;
    pub const DEPTH: i32 = 6_000;

    /// Works out what the rules need, for a Sector with these neighbours.
    pub(crate) fn survey(&mut self, neighbours: Vec<(Bearings, Land)>) {
        let line = |line: &Vec<Place>| line.iter().map(|at| Self::inside((*at).into())).collect();
        let mut known = Known {
            roads: self.roads.iter().map(line).collect(),
            rivers: self.rivers.iter().map(line).collect(),
            trenches: self.trenches.iter().map(line).collect(),
            hills: self
                .hills
                .iter()
                .map(|(at, far)| ((*at).into(), *far))
                .collect(),
            ..Known::default()
        };
        known.reaches_into(&neighbours);
        known.takes_in(&neighbours);
        let around =
            |line: &Vec<Point>| Around::all(line.iter().copied()).expect("a trench has points");
        known.around_trenches = known.trenches.iter().map(around).collect();
        let around = |area: &Area| {
            let corners = area.corners.iter().map(|at| (*at).into());
            Around::all(corners).expect("an area has corners")
        };
        known.around_areas = self.areas.iter().map(around).collect();
        known.parts = known.trenches.iter().map(|trench| divide(trench)).collect();
        known.neighbours = neighbours;
        self.known = known;
        self.known.grounds = self.squares();
        self.known.steps = Mover::ALL.map(|mover| {
            let known = &self.known;
            let steps = |square| known.squares.steps(square, mover, &known.grounds);
            (0..known.grounds.len()).map(steps).collect()
        });
        self.known.trenches_with_telephones = self
            .telephones
            .iter()
            .map(|at| self.trench_at((*at).into()))
            .collect();
    }

    fn squares(&self) -> Vec<Ground> {
        let known = &self.known;
        let mut grounds: Vec<Ground> = (0..known.squares.columns * known.squares.rows)
            .map(|square| self.lies_here(known.squares.middle_of(square)))
            .collect();
        for road in &known.roads {
            for along in every_metres(road, 25.0).filter(|at| known.squares.contains(*at)) {
                let square = known.squares.square_at(along);
                if grounds[square] != Ground::Village {
                    grounds[square] = Ground::Road;
                }
            }
        }
        grounds
    }

    /// What the areas say about this point. Each Sector says it for its own ground.
    pub(crate) fn lies_here(&self, point: Point) -> Ground {
        if Self::inside(point) != point {
            let theirs = self.known.neighbours.iter().find_map(|(bearings, land)| {
                let there = bearings.there(point);
                (Self::inside(there) == there).then(|| land.ground.lies_here(there))
            });
            if let Some(ground) = theirs {
                return ground;
            }
        }
        let mut areas = self.areas.iter().zip(&self.known.around_areas).rev();
        let on_top =
            areas.find(|(area, around)| around.is_within(0.0, point) && area.contains(point));
        on_top.map_or(Ground::Woods, |(area, _)| area.ground)
    }

    pub(crate) fn obstacles(&self) -> &Obstacles {
        &self.known.obstacles
    }

    /// The nearest point that belongs to the Sector itself.
    pub fn inside(point: Point) -> Point {
        Point {
            east: point.east.clamp(0.0, (Self::WIDTH - 1) as f32),
            north: point.north.clamp(0.0, (Self::DEPTH - 1) as f32),
        }
    }

    /// The nearest point of the ground that is known, which can be a neighbour's.
    pub fn within(&self, point: Point) -> Point {
        self.known.squares.within(point)
    }

    pub fn ground_at(&self, place: Place) -> Ground {
        self.ground(place.into())
    }

    pub(crate) fn ground(&self, point: Point) -> Ground {
        self.known.grounds[self.known.squares.square_at(point)]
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
        self.known
            .rivers
            .iter()
            .any(|river| along(river, point).1 <= HALF_A_RIVER)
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
        behind: f32,
        within: f32,
    ) -> Vec<[Place; 2]> {
        const LONG: f32 = 50.0;
        let points: Vec<Point> = every_metres(&self.known.roads[road], LONG).collect();
        let behind_the_line = |at: Point| at.north >= behind;
        let is_near = |at: Point| places.iter().any(|place| place.distance(at) <= within);
        let stretches = points.windows(2).filter(|ends| {
            ends.iter()
                .all(|end| behind_the_line(*end) && is_near(*end))
        });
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
        let on = |(top, reach): &(Point, i32)| point.distance(*top) <= *reach as f32;
        self.known.hills.iter().any(on)
    }

    /// Whether this is in a prepared trench.
    pub(crate) fn is_entrenched(&self, point: Point) -> bool {
        let near = |trench: &Vec<Point>| along(trench, point).1 <= 30.0;
        self.known.trenches.iter().any(near)
    }

    /// The closest place in a trench, if one is this near.
    pub(crate) fn trench_near(&self, point: Point, within: f32) -> Option<Point> {
        let trenches = self.known.trenches.iter();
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
        let own = &self.known.parts[..self.trenches.len()];
        own.iter().flatten().copied()
    }

    /// The strongpoints of the main line that are closest to where the two main roads go through it.
    pub(crate) fn by_the_main_roads(&self) -> [Point; 2] {
        let main_line = &self.known.parts[..self.main_trenches];
        self.main_roads.map(|road| {
            let away = |part: &&Strongpoint| self.away_from_road(road, part.at);
            let parts = main_line.iter().flatten();
            let nearest = parts.min_by(|a, b| away(a).total_cmp(&away(b)));
            nearest.expect("there are trenches").at
        })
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
        let mut trenches = self.known.trenches.iter();
        trenches.position(|trench| along(trench, point).1 <= 100.0)
    }

    /// Which trench this telephone is in, if any.
    pub(crate) fn trench_of_telephone(&self, index: usize) -> Option<usize> {
        self.known.trenches_with_telephones[index]
    }

    /// Where the Staff puts the platoons of a company that is sent here: in a prepared trench
    /// if there is one, or else among trees or houses.
    pub(crate) fn positions(&self, place: Place) -> [Point; PLATOONS] {
        let middle = Point::from(place);
        let trenches = self.known.trenches.iter().zip(&self.known.parts);
        let nearest = trenches
            .map(|(trench, parts)| (along(trench, middle), parts))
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
                    .expect("a company fits into every trench");
                std::array::from_fn(|index| parts[first + index].at)
            }
            _ => std::array::from_fn(|index| {
                let from_the_middle = index as f32 - (PLATOONS - 1) as f32 / 2.0;
                let spot = Point {
                    east: middle.east + from_the_middle * BETWEEN_PLATOONS,
                    ..middle
                };
                self.cover_near(self.within(spot))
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
            _ => self.cover_near(spot),
        }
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

    /// The fastest way there, ending exactly at `to`, or nothing if there is none.
    pub(crate) fn route(&self, from: Point, to: Point, mover: Mover) -> Option<Vec<Point>> {
        self.route_around(from, to, mover, |_| false)
    }

    /// The same, without any place that has to be avoided.
    pub(crate) fn route_around(
        &self,
        from: Point,
        to: Point,
        mover: Mover,
        is_avoided: impl Fn(Point) -> bool,
    ) -> Option<Vec<Point>> {
        let squares = self.known.squares;
        let (start, goal) = (squares.square_at(from), squares.square_at(to));
        let steps = &self.known.steps[mover as usize];
        let beside = squares.beside();
        let mut cost = vec![u32::MAX; steps.len()];
        let mut before = vec![start; steps.len()];
        // The shortest first. One number for how long it takes and for the square is quicker to compare
        // than two.
        let first = |takes: u32, square: usize| u64::from(!takes) << 32 | square as u64;
        let mut open = BinaryHeap::from([first(0, start)]);
        cost[start] = 0;
        while let Some(next) = open.pop() {
            let (so_far, square) = (!((next >> 32) as u32), (next & 0xffff_ffff) as usize);
            if square == goal {
                break;
            }
            if so_far > cost[square] {
                continue;
            }
            for (beside, takes) in beside.iter().zip(steps[square]) {
                if takes == NO_WAY {
                    continue;
                }
                let next = square.wrapping_add_signed(*beside);
                let there = so_far + takes;
                if there < cost[next] && !is_avoided(squares.middle_of(next)) {
                    cost[next] = there;
                    before[next] = square;
                    open.push(first(there, next));
                }
            }
        }
        if cost[goal] == u32::MAX {
            return None;
        }
        let mut way = vec![to];
        let mut square = goal;
        while square != start {
            square = before[square];
            if square != start {
                way.push(self.known.squares.middle_of(square));
            }
        }
        way.reverse();
        Some(way)
    }
}

impl Ground {
    /// Metres each second, or nothing where this mover can't go.
    pub(crate) fn pace(self, mover: Mover) -> Option<f32> {
        // Trucks crawl through snow. Off the roads they follow tracks that men have trodden.
        let (skis, foot, tanks, trucks) = match self {
            Self::Road | Self::Village => (2.0, 1.4, Some(2.0), 5.0),
            Self::Open => (1.5, 1.0, Some(1.5), 1.5),
            Self::Ice => (1.6, 1.0, None, 2.5),
            Self::Woods => (1.0, 0.6, None, 1.0),
            Self::Swamp => (0.8, 0.5, None, 0.7),
        };
        match mover {
            Mover::Skis => Some(skis),
            Mover::Foot => Some(foot),
            Mover::Tanks => tanks,
            Mover::Trucks => Some(trucks),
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

impl Known {
    /// Whatever the neighbours have on the ground that is known now.
    fn takes_in(&mut self, neighbours: &[(Bearings, Land)]) {
        let edges = self.squares;
        let is_known = |at: &Point| edges.contains(*at);
        for (bearings, land) in neighbours {
            let theirs = &land.ground.known;
            let lines = |lines: &[Vec<Point>]| -> Vec<Vec<Point>> {
                let lines = lines.iter().map(|line| {
                    let points = line.iter().map(|at| bearings.here(*at));
                    points.collect::<Vec<_>>()
                });
                lines.filter(|line| line.iter().any(is_known)).collect()
            };
            let (roads, rivers) = (lines(&theirs.roads), lines(&theirs.rivers));
            let trenches = lines(&theirs.trenches);
            let hills = theirs
                .hills
                .iter()
                .map(|(at, far)| (bearings.here(*at), *far));
            self.hills.extend(hills);
            self.roads.extend(roads);
            self.rivers.extend(rivers);
            self.trenches.extend(trenches);
        }
    }

    /// Makes room for the ground of the neighbours, as far as it is known.
    fn reaches_into(&mut self, neighbours: &[(Bearings, Land)]) {
        let (mut from, mut to) = ((0, 0), (Terrain::WIDTH, Terrain::DEPTH));
        for (bearings, _) in neighbours {
            for corner in [
                (0, 0),
                (Terrain::WIDTH, 0),
                (0, Terrain::DEPTH),
                (Terrain::WIDTH, Terrain::DEPTH),
            ] {
                let corner = Point {
                    east: corner.0 as f32,
                    north: corner.1 as f32,
                };
                let Place { east, north } = bearings.here(corner).into();
                from = (from.0.min(east), from.1.min(north));
                to = (to.0.max(east), to.1.max(north));
            }
        }
        let whole = |metres: i32| metres.div_euclid(SQUARE) * SQUARE;
        let from = Place {
            east: whole(from.0.max(-KNOWS_BEYOND)),
            north: whole(from.1.max(-KNOWS_BEYOND)),
        };
        let east = to.0.min(Terrain::WIDTH + KNOWS_BEYOND);
        let north = to.1.min(Terrain::DEPTH + KNOWS_BEYOND);
        self.squares = Squares {
            from,
            columns: (whole(east - from.east) / SQUARE) as usize,
            rows: (whole(north - from.north) / SQUARE) as usize,
        };
    }
}

impl Squares {
    fn within(&self, point: Point) -> Point {
        let clamp = |metres: f32, from: i32, squares: usize| {
            metres.clamp(from as f32, (from + squares as i32 * SQUARE - 1) as f32)
        };
        Point {
            east: clamp(point.east, self.from.east, self.columns),
            north: clamp(point.north, self.from.north, self.rows),
        }
    }

    fn contains(&self, point: Point) -> bool {
        self.within(point) == point
    }

    fn square_at(&self, point: Point) -> usize {
        let point = self.within(point);
        let square = |metres: f32, from: i32| ((metres - from as f32) / SQUARE as f32) as usize;
        square(point.north, self.from.north) * self.columns + square(point.east, self.from.east)
    }

    fn middle_of(&self, square: usize) -> Point {
        let middle = |index: usize, from: i32| from as f32 + (index as f32 + 0.5) * SQUARE as f32;
        Point {
            east: middle(square % self.columns, self.from.east),
            north: middle(square / self.columns, self.from.north),
        }
    }

    /// How far the squares around one are from it in a row of all of them.
    fn beside(self) -> [isize; 8] {
        let row = self.columns as isize;
        [-row - 1, -row, -row + 1, -1, 1, row - 1, row, row + 1]
    }

    /// How long it takes from this square to each of those around it, in tenths of a second.
    fn steps(self, square: usize, mover: Mover, grounds: &[Ground]) -> [u32; 8] {
        let (column, row) = (
            (square % self.columns) as isize,
            (square / self.columns) as isize,
        );
        let around = (-1..=1).flat_map(|up| (-1..=1).map(move |right| (right, up)));
        let mut steps = around.filter(|step| *step != (0, 0)).map(|(right, up)| {
            let there = (column + right, row + up);
            let is_known = (0..self.columns as isize).contains(&there.0)
                && (0..self.rows as isize).contains(&there.1);
            let ground =
                is_known.then(|| grounds[there.1 as usize * self.columns + there.0 as usize]);
            let Some(pace) = ground.and_then(|ground| ground.pace(mover)) else {
                return NO_WAY;
            };
            let metres = SQUARE as f32
                * if right != 0 && up != 0 {
                    std::f32::consts::SQRT_2
                } else {
                    1.0
                };
            (metres / pace * 10.0) as u32
        });
        std::array::from_fn(|_| steps.next().expect("there are eight"))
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

fn every_metres(line: &[Point], step: f32) -> impl Iterator<Item = Point> {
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
mod tests {
    use proptest::prelude::*;

    use super::*;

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
}
