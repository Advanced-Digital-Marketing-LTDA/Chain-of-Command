use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::unit::PLATOONS;

/// A place on the map of the sector, in whole metres from its south-western corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// An area of one kind of ground, with straight sides.
pub struct Area {
    pub ground: Ground,
    pub corners: &'static [Place],
}

/// The ground around Summa and Lähde, simplified, with north at the top. The front ran for 4 km from
/// the bend of the river Summajoki to the lake Summajärvi, and for 2 km from there to the swamp
/// Munasuo. The support line lay about 1.5 km behind the main one.
pub struct Terrain {
    grounds: Vec<Ground>,
}

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

/// Places in a row, each written as metres to the east and to the north.
macro_rules! places {
    ($($east:literal $north:literal),+) => {
        &[$(at($east, $north)),+]
    };
}

/// Side of the squares that the ground is worked out in.
const SQUARE: i32 = 100;
const COLUMNS: usize = (Terrain::WIDTH / SQUARE) as usize;
const ROWS: usize = (Terrain::DEPTH / SQUARE) as usize;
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
const HALF_A_ROAD: f32 = 3.0;
const HALF_A_RIVER: f32 = 5.0;
/// How far the hills rise above the ground around them.
const HILLS_RISE: f32 = 15.0;
/// How far a platoon looks for trees or houses to stand among.
const COVER_WITHIN: i32 = 200;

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

static PARTS: LazyLock<Vec<Vec<Strongpoint>>> = LazyLock::new(|| {
    let trenches = Terrain::TRENCHES.iter();
    trenches.map(|trench| divide(trench)).collect()
});

/// Divides each straight piece of a trench evenly among platoons.
fn divide(trench: &[Place]) -> Vec<Strongpoint> {
    let mut parts = Vec::new();
    let mut before = 0.0;
    for (from, to) in legs(trench) {
        let leg = from.distance(to);
        let count = (leg / BETWEEN_PLATOONS).round();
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

fn parts_of(trench: &[Place]) -> &'static [Strongpoint] {
    let index = Terrain::TRENCHES.iter().position(|it| *it == trench);
    &PARTS[index.expect("it is one of them")]
}

static TRENCHES_WITH_TELEPHONES: LazyLock<Vec<Option<usize>>> = LazyLock::new(|| {
    let telephones = Terrain::TELEPHONES.iter();
    telephones
        .map(|at| Terrain::trench_at((*at).into()))
        .collect()
});

static SUMMA: LazyLock<Terrain> = LazyLock::new(Terrain::build);

impl Terrain {
    pub const WIDTH: i32 = 7_000;
    pub const DEPTH: i32 = 6_000;
    pub const HEADQUARTERS: Place = at(3_700, 5_500);
    pub const SUMMA_VILLAGE: Place = at(3_300, 2_650);
    pub const LAHDE: Place = at(4_700, 4_050);

    /// Places that have a name on the map.
    pub const NAMES: &[(&str, Place)] = &[
        ("Headquarters", Self::HEADQUARTERS),
        ("Summa", Self::SUMMA_VILLAGE),
        ("Lähde", Self::LAHDE),
        ("Summajärvi", at(4_500, 2_800)),
        ("Munasuo", at(6_700, 2_600)),
        ("Hill 65.5", at(5_700, 2_400)),
    ];

    /// Later ones lie on top of earlier ones, and everything else is woods.
    pub const AREAS: &[Area] = &[
        // The fields around Summa, and those south of the line.
        Area {
            ground: Ground::Open,
            corners: places![
                2_000 3_050, 2_300 1_900, 2_900 1_450, 3_900 1_500, 4_100 2_300,
                3_800 3_050, 2_900 3_300
            ],
        },
        // The river meadows in the west.
        Area {
            ground: Ground::Open,
            corners: places![300 2_900, 200 1_500, 900 1_300, 1_300 2_000, 1_100 2_700],
        },
        // The clearing before the Lähde road strongpoint.
        Area {
            ground: Ground::Open,
            corners: places![
                5_150 2_350, 5_250 1_600, 5_900 1_350, 6_250 1_700, 6_100 2_450,
                5_500 2_750
            ],
        },
        Area {
            ground: Ground::Open,
            corners: places![4_350 4_350, 4_300 3_850, 4_800 3_600, 5_150 3_900, 4_950 4_400],
        },
        // The valley of the Majajoki, south of the lake.
        Area {
            ground: Ground::Swamp,
            corners: places![
                4_250 2_250, 4_350 1_300, 4_250 500, 4_600 500, 4_750 1_300,
                4_800 2_250
            ],
        },
        // Munasuo.
        Area {
            ground: Ground::Swamp,
            corners: places![6_450 3_300, 6_350 2_300, 6_550 1_300, 7_000 1_000, 7_000 3_500],
        },
        // Summajärvi.
        Area {
            ground: Ground::Ice,
            corners: places![
                4_150 2_500, 4_350 2_200, 4_700 2_200, 4_900 2_550, 4_850 3_050,
                4_600 3_350, 4_300 3_200
            ],
        },
        Area {
            ground: Ground::Village,
            corners: places![3_100 2_800, 3_100 2_500, 3_500 2_500, 3_500 2_800],
        },
    ];

    /// The main road from Leningrad to Viipuri, the road to Lähde and on to Kämärä, and the lanes
    /// between them.
    pub const ROADS: &[&[Place]] = &[
        places![
            3_900 0, 3_650 900, 3_450 1_800, 3_300 2_650, 2_900 3_600,
            2_300 4_700, 1_700 6_000
        ],
        places![
            6_000 0, 5_850 900, 5_700 1_800, 5_500 2_600, 5_100 3_300,
            4_700 4_050, 4_900 5_000, 5_100 6_000
        ],
        places![2_900 3_600, 3_800 3_800, 4_700 4_050, 3_700 5_500, 2_300 4_700],
        places![0 700, 1_500 600, 3_700 700, 5_880 700, 7_000 600],
    ];

    pub const RIVERS: &[&[Place]] = &[
        places![0 1_700, 300 2_300, 600 2_550, 500 3_100, 100 3_600],
        places![4_500 2_200, 4_550 1_500, 4_400 800, 4_500 0],
    ];

    /// The main line west and east of the lake, and the support line.
    pub const TRENCHES: &[&[Place]] = &[
        places![700 2_350, 1_600 2_300, 2_600 2_250, 3_500 2_350, 4_050 2_500],
        places![4_900 2_450, 5_600 2_350, 6_400 2_350],
        places![1_600 3_800, 2_900 3_900, 3_700 3_700],
        places![4_100 3_750, 4_900 3_750, 6_000 3_800],
    ];

    /// Hills to see far from, with how far they reach.
    pub const HILLS: &[(Place, i32)] = &[
        // Hill 65.5.
        (at(5_700, 2_400), 300),
        (at(5_050, 2_500), 250),
        (at(2_300, 2_700), 300),
        (at(3_200, 1_100), 250),
    ];

    /// Places with a telephone wire to Headquarters.
    pub const TELEPHONES: &[Place] = places![
        // In the trenches.
        1_085 2_328, 1_975 2_281, 2_250 3_850, 2_855 2_277, 3_610 2_380,
        3_243 3_815, 5_250 2_400, 6_000 2_350, 4_633 3_750,
        // Summa, Lähde, and the supply points in the west and east.
        3_300 2_650, 4_700 4_050, 1_700 5_900, 5_080 5_900
    ];

    pub fn summa() -> &'static Self {
        &SUMMA
    }

    fn build() -> Self {
        let mut grounds = vec![Ground::Woods; COLUMNS * ROWS];
        for (square, ground) in grounds.iter_mut().enumerate() {
            let middle = middle_of(square);
            let on_top = Self::AREAS.iter().rev().find(|area| area.contains(middle));
            if let Some(area) = on_top {
                *ground = area.ground;
            }
        }
        for road in Self::ROADS {
            for along in every_metres(road, 25.0) {
                let square = square_at(along);
                if grounds[square] != Ground::Village {
                    grounds[square] = Ground::Road;
                }
            }
        }
        Self { grounds }
    }

    pub fn ground_at(&self, place: Place) -> Ground {
        self.ground(place.into())
    }

    pub(crate) fn ground(&self, point: Point) -> Ground {
        self.grounds[square_at(point)]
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
                self.ground(beside.within_the_map())
            }
            ground => ground,
        }
    }

    /// The ground at exactly this point, as the map draws it.
    pub fn exactly(point: Point) -> Ground {
        if Self::from_a_road(point) <= HALF_A_ROAD {
            return Ground::Road;
        }
        let on_top = Self::AREAS.iter().rev().find(|area| area.contains(point));
        match on_top.map_or(Ground::Woods, |area| area.ground) {
            Ground::Woods | Ground::Village if Self::is_cleared(point) => Ground::Open,
            ground => ground,
        }
    }

    /// Whether everything that could hide someone is gone here, in front of a trench.
    fn is_cleared(point: Point) -> bool {
        Self::TRENCHES.iter().any(|trench| {
            legs(trench).any(|(from, to)| {
                let leg = from.distance(to);
                let (east, north) = ((to.east - from.east) / leg, (to.north - from.north) / leg);
                let there = (point.east - from.east, point.north - from.north);
                let along = there.0 * east + there.1 * north;
                // To the south, where the Soviets come from.
                let ahead = there.0 * north - there.1 * east;
                (0.0..=leg).contains(&along)
                    && (-CLEARED_BEHIND..=CLEARED_IN_FRONT).contains(&ahead)
            })
        })
    }

    /// Whether this is in a river or a brook.
    pub fn is_in_a_river(point: Point) -> bool {
        Self::RIVERS
            .iter()
            .any(|river| along(river, point).1 <= HALF_A_RIVER)
    }

    /// How far it is from here to the middle of this road.
    pub(crate) fn from_road(road: usize, point: Point) -> f32 {
        along(Self::ROADS[road], point).1
    }

    /// The stretches of this road behind the main line that are this close to one of these places.
    pub(crate) fn stretches_near(road: usize, places: &[Point], within: f32) -> Vec<[Place; 2]> {
        const LONG: f32 = 50.0;
        let points: Vec<Point> = every_metres(Self::ROADS[road], LONG).collect();
        let behind_the_line = |at: Point| at.north >= MAIN_LINE_NORTH;
        let is_near = |at: Point| places.iter().any(|place| place.distance(at) <= within);
        let stretches = points.windows(2).filter(|ends| {
            ends.iter()
                .all(|end| behind_the_line(*end) && is_near(*end))
        });
        stretches
            .map(|ends| [ends[0].into(), ends[1].into()])
            .collect()
    }

    pub(crate) fn from_a_road(point: Point) -> f32 {
        let far = Self::ROADS.iter().map(|road| along(road, point).1);
        far.fold(f32::INFINITY, f32::min)
    }

    /// The ground in front of each straight piece of a trench where trees and houses are gone.
    pub fn cleared() -> Vec<[Point; 4]> {
        let pieces = Self::TRENCHES.iter().flat_map(|trench| legs(trench));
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

    /// How far it is from here to the middle of the nearest trench.
    pub(crate) fn from_a_trench(point: Point) -> f32 {
        let far = Self::TRENCHES.iter().map(|trench| along(trench, point).1);
        far.fold(f32::INFINITY, f32::min)
    }

    /// How high the ground is here, in metres above the plain.
    pub fn height(point: Point) -> f32 {
        let rises = |(top, reach): &(Place, i32)| {
            let part = point.distance((*top).into()) / *reach as f32;
            if part < 1.0 {
                HILLS_RISE * (1.0 - part * part).powi(2)
            } else {
                0.0
            }
        };
        Self::HILLS.iter().map(rises).sum()
    }

    pub(crate) fn is_on_a_hill(point: Point) -> bool {
        let on = |(top, reach): &(Place, i32)| point.distance((*top).into()) <= *reach as f32;
        Self::HILLS.iter().any(on)
    }

    /// Whether this is in a prepared trench.
    pub(crate) fn is_entrenched(point: Point) -> bool {
        let near = |trench: &&[Place]| along(trench, point).1 <= 30.0;
        Self::TRENCHES.iter().any(near)
    }

    /// The closest place in a trench, if one is this near.
    pub(crate) fn trench_near(point: Point, within: f32) -> Option<Point> {
        let trenches = Self::TRENCHES
            .iter()
            .map(|trench| (along(trench, point), *trench));
        let nearest = trenches.min_by(|a, b| a.0.1.total_cmp(&b.0.1));
        nearest
            .filter(|((_, distance), _)| *distance <= within)
            .map(|((metres, _), trench)| walk_along(trench, metres))
    }

    /// Where the platoons' parts of all trenches are.
    pub fn strongpoints() -> impl Iterator<Item = Strongpoint> {
        Self::TRENCHES
            .iter()
            .flat_map(|trench| parts_of(trench))
            .copied()
    }

    /// The strongpoints of the main line that are closest to where the two main roads go through it.
    pub(crate) fn by_the_main_roads() -> [Point; 2] {
        let main_line = &Self::TRENCHES[..2];
        [0, 1].map(|road| {
            let away = |part: &&Strongpoint| along(Self::ROADS[road], part.at).1;
            let parts = main_line.iter().flat_map(|trench| parts_of(trench));
            let nearest = parts.min_by(|a, b| away(a).total_cmp(&away(b)));
            nearest.expect("there are trenches").at
        })
    }

    /// Which way someone in the trench here looks, as a bearing in radians to the right of north.
    pub(crate) fn trench_faces(point: Point) -> f32 {
        let away = |part: &Strongpoint| part.at.distance(point);
        let nearest = Self::strongpoints().min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.expect("there are trenches").faces
    }

    /// Which trench this is in or next to, if any.
    pub(crate) fn trench_at(point: Point) -> Option<usize> {
        let mut trenches = Self::TRENCHES.iter();
        trenches.position(|trench| along(trench, point).1 <= 100.0)
    }

    /// Which trench this telephone is in, if any.
    pub(crate) fn trench_of_telephone(index: usize) -> Option<usize> {
        TRENCHES_WITH_TELEPHONES[index]
    }

    /// Where the Staff puts the platoons of a company that is sent here: in a prepared trench
    /// if there is one, or else among trees or houses.
    pub(crate) fn positions(&self, place: Place) -> [Point; PLATOONS] {
        let middle = Point::from(place);
        let nearest = Self::TRENCHES
            .iter()
            .map(|trench| (along(trench, middle), *trench))
            .min_by(|a, b| a.0.1.total_cmp(&b.0.1));
        match nearest {
            Some(((metres, distance), trench)) if distance <= TRENCH_WITHIN => {
                let parts = parts_of(trench);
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
                self.cover_near(spot.within_the_map())
            }),
        }
    }

    /// Where the Staff puts a single platoon that is sent here.
    pub(crate) fn position(&self, place: Place) -> Point {
        let spot = Point::from(place);
        let away = |part: &Strongpoint| part.at.distance(spot);
        let nearest = Self::strongpoints().min_by(|a, b| away(a).total_cmp(&away(b)));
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
            if found.within_the_map() == found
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
        let (start, goal) = (square_at(from), square_at(to));
        let mut cost = vec![u32::MAX; self.grounds.len()];
        let mut before = vec![start; self.grounds.len()];
        let mut open = BinaryHeap::from([(Reverse(0), start)]);
        cost[start] = 0;
        while let Some((Reverse(so_far), square)) = open.pop() {
            if square == goal {
                break;
            }
            if so_far > cost[square] {
                continue;
            }
            for (next, metres) in neighbours(square) {
                let Some(pace) = self.grounds[next].pace(mover) else {
                    continue;
                };
                let there = so_far + (metres / pace * 10.0) as u32;
                if there < cost[next] && !is_avoided(middle_of(next)) {
                    cost[next] = there;
                    before[next] = square;
                    open.push((Reverse(there), next));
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
                way.push(middle_of(square));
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

    /// From how far away men who stand here can be seen, in metres.
    pub(crate) fn seen_from(self) -> f32 {
        match self {
            Self::Woods | Self::Village => 500.0,
            Self::Open | Self::Swamp | Self::Ice | Self::Road => 800.0,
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

    /// This far of the way to another point, from 0 to 1.
    pub fn towards(self, other: Self, part: f32) -> Self {
        Self {
            east: self.east + (other.east - self.east) * part,
            north: self.north + (other.north - self.north) * part,
        }
    }

    pub fn within_the_map(self) -> Self {
        Self {
            east: self.east.clamp(0.0, (Terrain::WIDTH - 1) as f32),
            north: self.north.clamp(0.0, (Terrain::DEPTH - 1) as f32),
        }
    }
}

impl From<Place> for Point {
    fn from(place: Place) -> Self {
        Self {
            east: place.east as f32,
            north: place.north as f32,
        }
        .within_the_map()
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

fn square_at(point: Point) -> usize {
    let side = SQUARE as f32;
    (point.north / side) as usize * COLUMNS + (point.east / side) as usize
}

fn middle_of(square: usize) -> Point {
    let middle = |index: usize| (index as f32 + 0.5) * SQUARE as f32;
    Point {
        east: middle(square % COLUMNS),
        north: middle(square / COLUMNS),
    }
}

/// The squares around this one, and how far their middles are.
fn neighbours(square: usize) -> impl Iterator<Item = (usize, f32)> {
    let (column, row) = (square % COLUMNS, square / COLUMNS);
    let columns = column.saturating_sub(1)..=(column + 1).min(COLUMNS - 1);
    let rows = row.saturating_sub(1)..=(row + 1).min(ROWS - 1);
    let around = rows.flat_map(move |row| columns.clone().map(move |column| (column, row)));
    around
        .filter(move |next| *next != (column, row))
        .map(move |(next, up)| {
            let diagonal = next != column && up != row;
            let metres = SQUARE as f32
                * if diagonal {
                    std::f32::consts::SQRT_2
                } else {
                    1.0
                };
            (up * COLUMNS + next, metres)
        })
}

fn legs(line: &[Place]) -> impl Iterator<Item = (Point, Point)> {
    line.windows(2)
        .map(|leg| (Point::from(leg[0]), Point::from(leg[1])))
}

fn length(line: &[Place]) -> f32 {
    legs(line).map(|(from, to)| from.distance(to)).sum()
}

/// The point after this many metres of the line.
fn walk_along(line: &[Place], mut metres: f32) -> Point {
    for (from, to) in legs(line) {
        let leg = from.distance(to);
        if metres <= leg {
            return from.towards(to, metres / leg);
        }
        metres -= leg;
    }
    line[line.len() - 1].into()
}

fn every_metres(line: &[Place], step: f32) -> impl Iterator<Item = Point> {
    let steps = (length(line) / step) as usize;
    (0..=steps).map(move |index| walk_along(line, index as f32 * step))
}

/// Whatever is north of this is behind the main line of the Finns.
const MAIN_LINE_NORTH: f32 = 2_500.0;

/// How many metres along the line the nearest point of it is, and how far away.
fn along(line: &[Place], point: Point) -> (f32, f32) {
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
