use proptest::prelude::*;

use super::between::{Cover, MAPPED, cover};
use super::map::cover_number;
use super::way::pace;
use super::*;
use crate::Battlefield;

fn isthmus() -> &'static Isthmus {
    Isthmus::get()
}

pub(crate) fn any_region() -> impl Strategy<Value = Extent> {
    prop::sample::select(REGIONS.to_vec())
}

/// Anywhere in this rectangle, in metres, and so far from its edges.
pub(crate) fn anywhere_in(extent: Extent, from_the_edge: i32) -> impl Strategy<Value = Point> {
    let along = |from: i32, far: i32| from + from_the_edge..from + far - from_the_edge;
    let east = along(extent.corner.east, extent.wide);
    let north = along(extent.corner.north, extent.deep);
    (east, north).prop_map(|(east, north)| Place { east, north }.into())
}

/// Anywhere on any of the grounds.
pub(crate) fn anywhere() -> impl Strategy<Value = Point> {
    any_region().prop_flat_map(|region| anywhere_in(region, 0))
}

/// Anywhere on Summa's own map, its edges included.
fn in_summa() -> impl Strategy<Value = Point> {
    (0..Terrain::WIDTH, 0..Terrain::DEPTH).prop_map(|(east, north)| Place { east, north }.into())
}

/// Around the edge of Summa, where two grounds meet, or anywhere.
fn places() -> impl Strategy<Value = Point> {
    let around = (in_summa(), 0..4, -600i32..600).prop_map(|(at, edge, out)| {
        let out = out as f32;
        let (width, depth) = (Terrain::WIDTH as f32, Terrain::DEPTH as f32);
        let on_the_edge = match edge {
            0 => Point { east: out, ..at },
            1 => Point {
                east: width + out,
                ..at
            },
            2 => Point { north: out, ..at },
            _ => Point {
                north: depth + out,
                ..at
            },
        };
        isthmus().here(on_the_edge)
    });
    prop_oneof![anywhere(), around]
}

fn beside(at: Point, bearing: f32, metres: f32) -> Point {
    Point {
        east: at.east + bearing.sin() * metres,
        north: at.north + bearing.cos() * metres,
    }
}

fn corner_of(at: Point, step: i32) -> Place {
    let Place { east, north } = Isthmus::inside(at).into();
    Place {
        east: east.div_euclid(step) * step,
        north: north.div_euclid(step) * step,
    }
}

fn bearings() -> impl Strategy<Value = f32> {
    (0..360).prop_map(|degrees| (degrees as f32).to_radians())
}

fn length(points: &[Point]) -> f32 {
    points.windows(2).map(|leg| leg[0].distance(leg[1])).sum()
}

/// How long someone needs to march along these points, or nothing if they never arrive.
fn seconds_for(from: Point, way: Vec<Point>) -> Option<f32> {
    let slowest = pace(Ground::Swamp);
    let mut whole = way.clone();
    whole.insert(0, from);
    let at_most = 2.0 * length(&whole) / slowest + 100.0;
    let mut walk = Walk::from(from);
    walk.sets_out(way);
    let mut seconds = 0.0;
    while !walk.way().is_empty() {
        walk.marches(1.0);
        seconds += 1.0;
        if seconds > at_most {
            return None;
        }
    }
    Some(seconds)
}

/// Whether one of the covers a few metres around here is the ground here, or something was built here.
fn is_covered_so(at: Point) -> bool {
    let Surface::Ground(ground) = isthmus().exactly(at) else {
        return true;
    };
    let wanders = WANDERS as i32;
    let aside = || (-wanders..=wanders).map(|metres| metres as f32);
    let mut nearby = aside().flat_map(|east| {
        aside().map(move |north| {
            isthmus().region(at).covers.at(Point {
                east: at.east + east,
                north: at.north + north,
            })
        })
    });
    ground == Ground::Road || isthmus().is_cleared(at) || nearby.any(|cover| cover == ground)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, ..Default::default() })]

    /// Not at the edge of a block, not at the edge of Summa, and not in the drawn triangles either.
    #[test]
    fn the_ground_has_no_cliffs(at in places(), bearing in bearings()) {
        const STEP: f32 = 0.25;
        // Nothing here is steeper than this.
        const STEEPEST: f32 = 2.0;
        let there = beside(at, bearing, STEP);
        let rises = (isthmus().height(there) - isthmus().height(at)).abs();
        prop_assert!(rises <= STEEPEST * STEP + 0.05, "{rises}");
        let drawn = |at: Point| isthmus().drawn_height(at.east.into(), at.north.into());
        let rises = (drawn(there) - drawn(at)).abs();
        prop_assert!(rises <= STEEPEST * STEP + 0.05, "{rises}");
    }

    #[test]
    fn the_drawn_ground_goes_through_the_heights_and_stays_between_them(
        at in places(), right in 0..=Piece::APART, up in 0..=Piece::APART,
    ) {
        let corner = corner_of(at, Piece::APART);
        const SIDE: i32 = Piece::APART;
        let corners = [(0, 0), (SIDE, 0), (0, SIDE), (SIDE, SIDE)].map(|(east, north)| {
            isthmus().height(Place { east: corner.east + east, north: corner.north + north }.into())
        });
        let low = corners.into_iter().fold(f32::INFINITY, f32::min);
        let high = corners.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let (east, north) = (f64::from(corner.east + right), f64::from(corner.north + up));
        let drawn = isthmus().drawn_height(east, north);
        prop_assert!((low - 0.01..=high + 0.01).contains(&drawn));
        if right % SIDE == 0 && up % SIDE == 0 {
            let its_own = corners[(right / SIDE + up / SIDE * 2) as usize];
            prop_assert!((drawn - its_own).abs() < 0.01);
        }
    }

    #[test]
    fn summa_keeps_its_ground(at in in_summa(), other in in_summa()) {
        let summa = &Land::summa().ground;
        let here = isthmus().here(at);
        let is_a_river = summa.exactly(at) != Ground::Road && summa.is_in_a_river(at);
        let expected = if is_a_river { Surface::River } else { Surface::Ground(summa.exactly(at)) };
        prop_assert_eq!(isthmus().exactly(here), expected);
        let rises = isthmus().height(isthmus().here(other)) - isthmus().height(here);
        prop_assert!((rises - (summa.height(other) - summa.height(at))).abs() < 0.01);
    }

    #[test]
    fn away_from_summa_the_ground_is_what_covers_it_nearby(at in places()) {
        let is_away = isthmus().on_summas_map(at).1 >= COVERS_MEET_WITHIN;
        prop_assert!(!is_away || is_covered_so(at));
    }

    /// Nearly all of it is gone just before the place where it ends.
    #[test]
    fn summas_ground_fades_out(edge in 0..4, from in 0i32..100) {
        let out = 0.95 * COVERS_MEET_WITHIN;
        let (width, depth) = (Terrain::WIDTH as f32, Terrain::DEPTH as f32);
        let covered = (0..100).filter(|index| {
            let along = (*index as f32 + from as f32 / 100.0) / 100.0;
            let at = match edge {
                0 => Point { east: -out, north: along * depth },
                1 => Point { east: width + out, north: along * depth },
                2 => Point { east: along * width, north: -out },
                _ => Point { east: along * width, north: depth + out },
            };
            is_covered_so(isthmus().here(at))
        });
        let covered = covered.count();
        prop_assert!(covered >= 90, "{covered} of 100");
    }

    #[test]
    fn nothing_hides_anyone_in_front_of_a_trench(
        part in 0..isthmus().parts.len(), ahead in 0i32..=50, aside in -4i32..=4,
    ) {
        let part = isthmus().parts[part];
        let at = stands(part.at, part.faces, aside as f32, ahead as f32).at;
        let surface = isthmus().exactly(at);
        prop_assert_ne!(surface, Surface::Ground(Ground::Woods));
        prop_assert_ne!(surface, Surface::Ground(Ground::Village));
        let corner = Place { east: at.east as i32 - 2, north: at.north as i32 - 2 };
        prop_assert!(isthmus().houses(corner, 4).is_empty());
    }

    #[test]
    fn trees_grow_in_the_woods_and_houses_stand_beside_the_roads(at in places()) {
        let corner = corner_of(at, 100);
        for tree in isthmus().trees(corner, 100) {
            let at = Point { east: -tree.x, north: tree.z };
            prop_assert_eq!(isthmus().exactly(at), Surface::Ground(Ground::Woods));
        }
        for house in isthmus().houses(corner, 100) {
            let surface = isthmus().exactly(house);
            prop_assert_ne!(surface, Surface::Ground(Ground::Road));
            prop_assert_ne!(surface, Surface::Railway);
        }
    }

    /// Its corner anywhere, also where the square lies only partly in Summa.
    #[test]
    fn summas_own_trees_stand_everywhere_but_in_its_brooks(at in in_summa(), aside in (0i32..=100, 0i32..=100)) {
        let summa = &Land::summa().ground;
        let step = |metres: i32| metres / 4 * 4;
        let there: Place = at.into();
        let own_corner = Place { east: step(there.east - aside.0), north: step(there.north - aside.1) };
        let own = summa.trees(own_corner, 100).into_iter().map(|tree| Point { east: -tree.x, north: tree.z });
        let expected = own.filter(|at| !summa.is_in_a_river(*at)).count();
        let here = isthmus().here(own_corner.into());
        let stand = isthmus().trees(here.into(), 100).into_iter();
        let stand = stand.filter(|tree| isthmus().on_summas_map(Point { east: -tree.x, north: tree.z }).1 == 0.0);
        prop_assert_eq!(stand.count(), expected);
    }

    #[test]
    fn deep_woods_are_full_of_trees(at in places()) {
        let corner = corner_of(at, 100);
        let points = (0..26 * 26).map(|index| Point {
            east: (corner.east + index % 26 * 4) as f32,
            north: (corner.north + index / 26 * 4) as f32,
        });
        let wooded = points.filter(|at| isthmus().exactly(*at) == Surface::Ground(Ground::Woods)).count();
        let trees = isthmus().trees(corner, 100).len();
        // At least one for every 20 of the 676 places looked at.
        prop_assert!(trees * 20 + 40 >= wooded, "{trees} {wooded}");
    }

    /// So no straight line shows where Summa ends.
    #[test]
    fn summas_woods_and_fields_go_on_over_its_edge(edge in 0..4, from in 0i32..100) {
        let (width, depth) = (Terrain::WIDTH as f32, Terrain::DEPTH as f32);
        let long = if edge < 2 { depth } else { width };
        let mut same = 0;
        let mut looked_at = 0;
        for index in 0..100 {
            let along = (index as f32 + from as f32 / 100.0) * long / 100.0;
            let at = match edge {
                0 => Point { east: -2.0, north: along },
                1 => Point { east: width + 1.0, north: along },
                2 => Point { east: along, north: -2.0 },
                _ => Point { east: along, north: depth + 1.0 },
            };
            let here = isthmus().here(at);
            if let Surface::Ground(ground) = isthmus().exactly(here)
                && ground != Ground::Road
                && !isthmus().is_cleared(here)
            {
                looked_at += 1;
                same += i32::from(ground == Land::summa().ground.lies_here(Land::summa().ground.within(at)));
            }
        }
        prop_assert!(same * 10 >= looked_at * 9, "{same} of {looked_at}");
    }

    /// No tree is lost or there twice where squares meet.
    #[test]
    fn a_square_has_the_trees_of_its_quarters(at in places()) {
        let corner = corner_of(at, 200);
        let key = |tree: &Tree| (tree.x.to_bits(), tree.z.to_bits());
        let sorted = |mut trees: Vec<(u32, u32)>| {
            trees.sort_unstable();
            trees
        };
        let whole = isthmus().trees(corner, 200).iter().map(key).collect();
        let quarters = [(0, 0), (0, 100), (100, 0), (100, 100)].into_iter();
        let quarters = quarters.flat_map(|(east, north)| {
            isthmus().trees(Place { east: corner.east + east, north: corner.north + north }, 100)
        });
        prop_assert_eq!(sorted(whole), sorted(quarters.map(|tree| key(&tree)).collect()));
    }

    #[test]
    fn nobody_walks_through_a_house_a_bunker_or_a_tree(
        house in 0..isthmus().by_hand.trenches.len() * 100, near_a_bunker in any::<bool>(),
        from in bearings(), away in 6i32..30, off in -20i32..=20, seconds in 1i32..60,
    ) {
        let houses = isthmus().region_of(0).houses.in_square(Place { east: 60_000, north: 20_000 }, 40_000);
        let houses: Vec<Point> = houses.collect();
        let stands = if near_a_bunker {
            isthmus().bunkers[house % isthmus().bunkers.len()].at
        } else {
            houses[house * 7 % houses.len()]
        };
        let mut walk = Walk::from(beside(stands, from, away as f32));
        // Towards it, or a little past it.
        walk.goes(from + std::f32::consts::PI + (off as f32).to_radians(), seconds as f32);
        let at = walk.at();
        let corner = Place { east: at.east as i32 - 10, north: at.north as i32 - 10 };
        // The walls of a house are 3 metres from its middle, those of a bunker 2.
        for house in isthmus().houses(corner, 20) {
            prop_assert!(house.distance(at) > 3.0);
        }
        for bunker in isthmus().bunkers(corner, 20) {
            prop_assert!(bunker.at.distance(at) > 2.0);
        }
        for trunk in isthmus().trunks_around(at) {
            prop_assert!(trunk.distance(at) > 0.2);
        }
    }

    /// In one go and in many short ones.
    #[test]
    fn nobody_goes_straight_through_a_tree(
        at in places(), from in bearings(), away in 10i32..80, tenths in 1i32..60,
    ) {
        let Some(trunk) = isthmus().trunks_around(at).first().copied() else {
            return Ok(());
        };
        let start = beside(trunk, from, away as f32 / 10.0);
        let mut walk = Walk::from(start);
        walk.goes(Site::bearing(start, trunk), tenths as f32 / 10.0);
        let (sin, cos) = Site::bearing(start, trunk).sin_cos();
        let (east, north) = (walk.at().east - trunk.east, walk.at().north - trunk.north);
        let is_behind_it = east * sin + north * cos > 0.0;
        let beside_the_line = (east * cos - north * sin).abs();
        prop_assert!(!is_behind_it || beside_the_line > 0.05);
    }

    /// However long they go, on however bad ground.
    #[test]
    fn nobody_leaves_the_map_or_goes_faster_than_on_a_road(
        at in places(), bearing in bearings(), seconds in 0i32..400,
    ) {
        let mut walk = Walk::from(at);
        let from = walk.at();
        walk.goes(bearing, seconds as f32);
        prop_assert_eq!(Isthmus::inside(walk.at()), walk.at());
        // Whoever starts in a house is put beside it.
        let pushed = 2.0 * 5.0;
        prop_assert!(from.distance(walk.at()) <= pace(Ground::Road) * seconds as f32 + pushed);
    }

    /// So the edges of woods bend, without a jump and without repeating themselves.
    #[test]
    fn what_wanders_does_so_smoothly(
        at in places(), bearing in bearings(), bend in 5i32..60, which in any::<u64>(),
    ) {
        let bend = bend as f32;
        let along = |bends: f32| wandering(beside(at, bearing, bends * bend), bend, which);
        let steps: Vec<f32> = (0..400).map(|step| along(step as f32 / 20.0)).collect();
        prop_assert!(steps.iter().all(|value| (0.0..=1.0).contains(value)));
        // No bend is steeper than 1.5 to the east and 1.5 to the north.
        prop_assert!(steps.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.13));
        let low = steps.iter().copied().fold(f32::INFINITY, f32::min);
        let high = steps.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        prop_assert!(high - low > 0.2, "{low} {high}");
    }

    /// The parts of the front have as many bunkers as they are said to, at the trench.
    #[test]
    fn bunkers_stand_evenly_along_a_trench(
        turns in prop::collection::vec((100i32..900, -60i32..60), 1..6), count in 0usize..12,
    ) {
        let mut trench = vec![Point { east: 50_000.0, north: 50_000.0 }];
        for (far, degrees) in turns {
            trench.push(beside(trench[trench.len() - 1], (degrees as f32).to_radians(), far as f32));
        }
        let bunkers = evenly(&trench, count);
        prop_assert_eq!(bunkers.len(), count);
        let along = |bunker: &Stands| crate::terrain::along(&trench, bunker.at);
        let apart = length(&trench) / count.max(1) as f32;
        for pair in bunkers.windows(2) {
            let between = along(&pair[1]).0 - along(&pair[0]).0;
            prop_assert!((between - apart).abs() < 2.0, "{between} {apart}");
        }
        for bunker in &bunkers {
            prop_assert!(along(bunker).1 < 1.0);
            // The trench runs north, and the enemy is to the east.
            prop_assert!(bunker.faces.sin() > 0.0);
        }
    }
}

proptest! {
    /// Whichever side of its trench a bunker stands on, its men look where those in the trench do.
    #[test]
    fn a_bunker_looks_where_the_closest_trench_does(
        bearing in bearings(), along in 100i32..900, aside in -80i32..=80, apart in 200i32..2_000,
        turned in bearings(), is_first in any::<bool>(),
    ) {
        let from = Point { east: 50_000.0, north: 50_000.0 };
        let to = beside(from, bearing, 1_000.0);
        let right = bearing + std::f32::consts::FRAC_PI_2;
        let at = beside(beside(from, bearing, along as f32), right, aside as f32);
        // Another trench further off in front, whichever way it goes.
        let middle = beside(at, right, (aside.abs() + apart) as f32);
        let other = vec![middle, beside(middle, turned, 1.0)];
        let mut trenches = vec![vec![from, to], other];
        if !is_first {
            trenches.reverse();
        }
        let faces = looks_from(&trenches, at);
        prop_assert!((faces - right).cos() > 0.999);
        // Seen the other way round, the enemy is on the other side.
        prop_assert!((looks_from(&[vec![to, from]], at) - right).cos() < -0.999);
    }

    /// Two bunkers never stand in each other, and none stands in water.
    #[test]
    fn bunkers_have_room(one in any::<prop::sample::Index>()) {
        let bunkers = &isthmus().bunkers;
        let one = one.index(bunkers.len());
        let at = bunkers[one].at;
        let mut others = bunkers[..one].iter().chain(&bunkers[one + 1..]);
        prop_assert!(others.all(|other| at.distance(other.at) > 7.0));
        prop_assert!(isthmus().exactly(at) != Surface::Ground(Ground::Ice));
    }
}

/// White for the kinds of surface whose number is this, and black for all others.
fn only(kind: usize) -> [Paint; 8] {
    std::array::from_fn(|index| [if index == kind { 1.0 } else { 0.0 }; 3])
}

const KINDS: [Surface; 8] = [
    Surface::Ground(Ground::Woods),
    Surface::Ground(Ground::Open),
    Surface::Ground(Ground::Swamp),
    Surface::Ground(Ground::Ice),
    Surface::Ground(Ground::Village),
    Surface::Ground(Ground::Road),
    Surface::River,
    Surface::Railway,
];

const INKS: Inks = Inks {
    covers: [[0.5, 0.0, 0.0]; 3],
    village: [0.5, 0.0, 0.0],
    waters: [[0.5, 0.0, 0.0]; 4],
    nothing: [0.0, 0.0, 0.0],
    road: [0.5, 0.0, 0.0],
    paved_road: [0.5, 0.0, 0.0],
    dark: [0.5, 0.0, 0.0],
    light: [0.5, 0.0, 0.0],
    river: [0.5, 0.0, 0.0],
    trench: [0.0, 1.0, 0.0],
    border: [0.0, 0.0, 1.0],
};

const ONE_COLOR: [Paint; 5] = [[0.5; 3]; 5];

/// On the map, or up to 12 kilometres beyond its edge.
fn around_the_map() -> impl Strategy<Value = Point> {
    const BEYOND: i32 = 12_000;
    let beyond = any_region().prop_flat_map(|region| anywhere_in(region, -BEYOND));
    prop_oneof![places(), beyond]
}

fn far_corner_of(at: Point) -> Place {
    let Place { east, north } = at.into();
    Place {
        east: east.div_euclid(Far::SIDE) * Far::SIDE,
        north: north.div_euclid(Far::SIDE) * Far::SIDE,
    }
}

fn sheet_around(at: Point, metres: f32) -> Sheet {
    const SIDE: usize = 41;
    let half = SIDE as f32 / 2.0 * metres;
    Sheet {
        from: Point {
            east: at.east - half,
            north: at.north - half,
        },
        metres,
        width: SIDE,
        height: SIDE,
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 60, ..Default::default() })]

    #[test]
    fn a_picture_of_the_ground_shows_what_lies_there(at in places(), kind in 0usize..8) {
        let corner = corner_of(at, 100);
        let piece = Piece::new(corner, &only(kind));
        for (index, pixel) in piece.picture.chunks(3).enumerate() {
            let (east, south) = (index as i32 % Piece::SIDE, index as i32 / Piece::SIDE);
            let quarters = [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)];
            let is_there = quarters.iter().any(|aside| {
                let at = Point {
                    east: (corner.east + east) as f32 + aside.0,
                    north: (corner.north + Piece::SIDE - 1 - south) as f32 + aside.1,
                };
                isthmus().exactly(at) == KINDS[kind]
            });
            prop_assert_eq!(pixel[0] > 0, is_there);
        }
    }

    /// Without a gap between them.
    #[test]
    fn pieces_meet_at_the_same_height(at in places()) {
        let corner = corner_of(at, 100);
        let points = Piece::POINTS as usize;
        let here = Piece::new(corner, &only(0));
        let east = Piece::new(Place { east: corner.east + 100, ..corner }, &only(0));
        let north = Piece::new(Place { north: corner.north + 100, ..corner }, &only(0));
        for index in 0..points {
            prop_assert_eq!(here.heights[index * points + points - 1], east.heights[index * points]);
            prop_assert_eq!(here.heights[(points - 1) * points + index], north.heights[index]);
        }
        for [east, north, ground, tall] in here.spruces.into_iter().chain(here.pines) {
            prop_assert!((0.0..=100.0).contains(&east) && (0.0..=100.0).contains(&north));
            let at = (f64::from(corner.east) + f64::from(east), f64::from(corner.north) + f64::from(north));
            prop_assert!((ground - isthmus().drawn_height(at.0, at.1)).abs() < 0.05);
            prop_assert!(tall > 0.0);
        }
    }

    #[test]
    fn slopes_point_up_the_hill(at in places()) {
        let piece = Piece::new(corner_of(at, 100), &only(0));
        let points = Piece::POINTS as usize;
        for row in 1..points - 1 {
            for column in 1..points - 1 {
                let index = row * points + column;
                let [east, north] = piece.slopes[index];
                // Between a slope from the neighbours twice as far off, and it.
                let far = 2.0 * Piece::APART as f32;
                let rises_east = (piece.heights[index + 1] - piece.heights[index - 1]) / far;
                let rises_north = (piece.heights[index + points] - piece.heights[index - points]) / far;
                prop_assert!((east - rises_east).abs() < 0.1 && (north - rises_north).abs() < 0.1);
            }
        }
    }

    /// Beyond the edge of the map too.
    #[test]
    fn the_ground_far_away_meets_without_a_gap(at in around_the_map()) {
        let corner = far_corner_of(at);
        let points = Far::POINTS as usize;
        let here = Far::new(corner, &ONE_COLOR);
        let east = Far::new(Place { east: corner.east + Far::SIDE, ..corner }, &ONE_COLOR);
        let north = Far::new(Place { north: corner.north + Far::SIDE, ..corner }, &ONE_COLOR);
        for index in 0..points {
            let (last, first) = (index * points + points - 1, index * points);
            prop_assert_eq!(here.heights[last], east.heights[first]);
            prop_assert_eq!(here.slopes[last], east.slopes[first]);
            let last = (points - 1) * points + index;
            prop_assert_eq!(here.heights[last], north.heights[index]);
            prop_assert_eq!(here.slopes[last], north.slopes[index]);
        }
    }

    #[test]
    fn far_slopes_point_up_the_hill(at in around_the_map()) {
        let far = Far::new(far_corner_of(at), &ONE_COLOR);
        let points = Far::POINTS as usize;
        for row in 1..points - 1 {
            for column in 1..points - 1 {
                let index = row * points + column;
                let [east, north] = far.slopes[index];
                let rises = |by: usize| far.heights[index + by] - far.heights[index - by];
                prop_assert!((east * 2.0 * Far::APART as f32 - rises(1)).abs() < 0.01);
                prop_assert!((north * 2.0 * Far::APART as f32 - rises(points)).abs() < 0.01);
            }
        }
    }

    /// As high as the trees inside a wood, on the ground where there is none, and in between at its edge.
    #[test]
    fn woods_far_away_stand_above_the_ground(at in places()) {
        let trees = Battlefield::TREE_HEIGHTS;
        let corner = far_corner_of(at);
        let far = Far::new(corner, &ONE_COLOR);
        for (index, height) in far.heights.iter().enumerate() {
            let (column, row) = (index as i32 % Far::POINTS, index as i32 / Far::POINTS);
            let there = Point {
                east: (corner.east + column * Far::APART) as f32,
                north: (corner.north + row * Far::APART) as f32,
            };
            if Isthmus::inside(there) != there {
                continue;
            }
            let above = height - isthmus().height_on_maps(there);
            let sides = [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)].map(|(east, north)| {
                let there = Point {
                    east: there.east + east * Far::APART as f32,
                    north: there.north + north * Far::APART as f32,
                };
                isthmus().mostly(Isthmus::inside(there)) == Ground::Woods
            });
            let woods = sides.iter().filter(|is_wood| **is_wood).count();
            if woods == sides.len() {
                prop_assert!(trees.contains(&(above + 0.01)), "{above}");
            } else if woods == 0 {
                prop_assert!(above.abs() < 0.01, "{above}");
            } else {
                prop_assert!(above > 0.0 && above < *trees.end(), "{above}");
            }
        }
    }

    #[test]
    fn a_picture_from_afar_shows_what_covers_the_ground(at in places(), kind in 0usize..5) {
        let colors = std::array::from_fn(|index| [if index == kind { 1.0 } else { 0.0 }; 3]);
        let corner = far_corner_of(at);
        let far = Far::new(corner, &colors);
        let metres = Far::SIDE as f32 / Far::PIXELS as f32;
        for (index, pixel) in far.picture.chunks(3).enumerate() {
            let (column, south) = (index as i32 % Far::PIXELS, index as i32 / Far::PIXELS);
            let middle = Point {
                east: corner.east as f32 + (column as f32 + 0.5) * metres,
                north: corner.north as f32 + ((Far::PIXELS - south) as f32 - 0.5) * metres,
            };
            let covers = [0.0f32, 90.0, 180.0, 270.0].map(|bearing| {
                let there = beside(middle, bearing.to_radians(), metres / 4.0);
                cover_number(isthmus().on_a_map(Isthmus::inside(there), 1.0))
            });
            // Where the same lies all around.
            if covers.iter().all(|cover| *cover == covers[0]) {
                let there = cover_number(isthmus().on_a_map(Isthmus::inside(middle), 1.0));
                prop_assert_eq!(pixel[0] > 0, there == kind);
            }
        }
    }

    #[test]
    fn beyond_the_edge_the_ground_is_a_mirror(at in anywhere(), edge in 0usize..4, out in 1i32..12_000) {
        let out = out as f32;
        let region = Extent::around(at);
        let low = Point::from(region.corner);
        let high = Point { east: low.east + region.wide as f32, north: low.north + region.deep as f32 };
        let (beyond, within) = match edge {
            0 => (Point { east: low.east - out, ..at }, Point { east: low.east + out, ..at }),
            1 => (Point { east: high.east + out, ..at }, Point { east: high.east - out, ..at }),
            2 => (Point { north: low.north - out, ..at }, Point { north: low.north + out, ..at }),
            _ => (Point { north: high.north + out, ..at }, Point { north: high.north - out, ..at }),
        };
        let mirrored = Isthmus::mirrored(beyond);
        prop_assert!(mirrored.distance(Isthmus::inside(within)) < 0.1);
        prop_assert!(Isthmus::mirrored(at).distance(Isthmus::inside(at)) < 0.1);
    }

    #[test]
    fn the_map_shows_what_covers_the_ground(at in places(), metres in 1i32..120, kind in 0usize..5) {
        let grounds = [Ground::Woods, Ground::Open, Ground::Swamp, Ground::Ice, Ground::Village];
        let lines = [0.0, 1.0, 0.0];
        let inks = Inks {
            covers: std::array::from_fn(|index| [if index == kind { 1.0 } else { 0.0 }, 0.0, 0.0]),
            village: [if kind == 4 { 1.0 } else { 0.0 }, 0.0, 0.0],
            waters: [[if kind == 3 { 1.0 } else { 0.0 }, 0.0, 0.0]; 4],
            nothing: lines, road: lines, paved_road: lines, dark: lines, light: lines, river: lines, trench: lines, border: lines,
        };
        let sheet = sheet_around(at, metres as f32);
        let picture = isthmus().map(sheet, &inks);
        for (index, pixel) in picture.chunks(3).enumerate() {
            let (column, row) = (index % sheet.width, sheet.height - 1 - index / sheet.width);
            let there = Point {
                east: sheet.from.east + (column as f32 + 0.5) * sheet.metres,
                north: sheet.from.north + (row as f32 + 0.5) * sheet.metres,
            };
            // A line hides it.
            if pixel[1] == 0 {
                let is_summas = isthmus().on_summas_map(there).1 == 0.0;
                let ground = if metres >= 40 {
                    isthmus().mostly(there)
                } else if is_summas {
                    Land::summa().ground.lies_here(isthmus().on_summas_map(there).0)
                } else {
                    isthmus().region(there).covers.at(there)
                };
                let ground = if ground == Ground::Road { Ground::Open } else { ground };
                prop_assert_eq!(pixel[0] > 0, ground == grounds[kind]);
            }
        }
    }

    /// The light comes from the north-west.
    #[test]
    fn hills_are_light_on_one_side_and_dark_on_the_other(at in places(), metres in 1i32..200) {
        let metres = metres as f32;
        let apart = metres.max(20.0);
        let height = |east: f32, north: f32| {
            isthmus().height_on_maps(Point { east: at.east + east, north: at.north + north })
        };
        let falls = 2.0 * height(0.0, 0.0) - height(-apart, 0.0) - height(0.0, apart);
        let light = isthmus().relief(at, metres);
        // Falling this much is hardly a slope.
        if falls.abs() > apart / 1_000.0 {
            prop_assert_eq!(light > 1.0, falls > 0.0, "{} {}", light, falls);
        }
    }

    /// Wherever the map lies and however close it is, a trench is where it is on the ground.
    #[test]
    fn the_map_shows_a_trench_where_it_is(
        part in 0..isthmus().parts.len(), metres in 2i32..120, column in 5usize..36, row in 5usize..36,
    ) {
        let at = isthmus().parts[part].at;
        let metres = metres as f32;
        let middle = sheet_around(at, metres);
        // Now it is this many pixels off the middle.
        let sheet = Sheet {
            from: Point {
                east: middle.from.east - (column as f32 - 20.0) * metres,
                north: middle.from.north + (row as f32 - 20.0) * metres,
            },
            ..middle
        };
        let picture = isthmus().map(sheet, &INKS);
        let pixel = &picture[(row * sheet.width + column) * 3..][..3];
        prop_assert!(pixel[1] > 200, "{pixel:?}");
    }

    /// Aircraft need dry and even ground, or the ice of a lake.
    #[test]
    fn airfields_lie_on_dry_ground_or_on_ice(which in any::<prop::sample::Index>(), east in -200i32..200, north in -200i32..200) {
        let all = crate::Airfield::all();
        let field = which.get(&all);
        let middle = field.at();
        prop_assume!(Isthmus::inside(middle).distance(middle) < 1.0);
        let at = Point { east: middle.east + east as f32, north: middle.north + north as f32 };
        prop_assert_eq!(isthmus().mostly(at) == Ground::Ice, field.is_on_ice(), "{}", field.name());
    }

    /// From close up and from afar.
    #[test]
    fn the_map_tells_paved_roads_from_others(
        which in any::<prop::sample::Index>(), place in any::<prop::sample::Index>(), is_paved in any::<bool>(),
        region in 0..REGIONS.len(), metres in 2i32..120,
    ) {
        let inks = Inks {
            road: [1.0, 0.0, 0.0],
            paved_road: [0.0, 1.0, 0.0],
            dark: [0.0; 3],
            light: [0.0; 3],
            trench: [0.0; 3],
            border: [0.0; 3],
            river: [0.0; 3],
            covers: [[0.0; 3]; 3],
            village: [0.0; 3],
            waters: [[0.0; 3]; 4],
            ..INKS
        };
        let here = isthmus();
        let of_this_kind: Vec<_> = here.roads_in(region).iter().filter(|it| here.paved_roads_in(region).contains(it) == is_paved).collect();
        let road = of_this_kind[which.index(of_this_kind.len())];
        let at = road[place.index(road.len())];
        let metres = metres as f32;
        // Nothing else may be drawn on top of it.
        let clear = 6.0 * metres;
        let is_near = |lines: &[Vec<Point>]| lines.iter().any(|it| crate::terrain::is_near(it, at, clear));
        prop_assume!(!is_near(here.railways_in(region)) && !is_near(here.region_of(region).trenches.all()) && !is_near(&[here.border(region)]));
        prop_assume!(is_paved || !is_near(here.paved_roads_in(region)));
        let sheet = sheet_around(at, metres);
        let picture = here.map(sheet, &inks);
        let middle = (sheet.height / 2 * sheet.width + sheet.width / 2) * 3;
        let [red, green, _] = picture[middle..middle + 3] else { unreachable!() };
        prop_assert!(if is_paved { green > red } else { red > green }, "{red} {green}");
    }

    /// Between the grounds of the war the map shows the land, but paler, and beyond that nothing.
    #[test]
    fn between_the_grounds_the_map_shows_the_land(
        east in -500_000i32..500_000, north in -220_000i32..1_300_000, metres in 2i32..2_000, kind in 0usize..7,
    ) {
        let at = Point { east: east as f32, north: north as f32 };
        prop_assume!(Isthmus::inside(at).distance(at) > 1.0);
        let is_kind = |number: usize| [if number == kind { 1.0 } else { 0.0 }, 0.0, 0.0];
        // No line may cover it.
        let line = [0.0, 1.0, 0.0];
        let inks = Inks {
            covers: std::array::from_fn(is_kind),
            village: line,
            waters: std::array::from_fn(|water| is_kind(3 + water)),
            nothing: [0.0, 0.0, 1.0],
            road: line, paved_road: line, dark: line, light: line, river: line, trench: line, border: line,
        };
        let sheet = sheet_around(at, metres as f32);
        let picture = isthmus().map(sheet, &inks);
        let middle = (sheet.height / 2 * sheet.width + sheet.width / 2) * 3;
        let [red, green, blue] = picture[middle..middle + 3] else { unreachable!() };
        prop_assume!(green == 0);
        let number = cover(at).map(|it| match it {
            Cover::Land(ground) => cover_number(ground),
            Cover::Water(water) => 3 + water as usize,
        });
        prop_assert_eq!(number.is_some(), MAPPED.has(at));
        prop_assert_eq!(red > 0, number == Some(kind));
        prop_assert!(red < 255 && blue > 0);
        prop_assert_eq!(blue == 255, number.is_none());
    }

    /// The land between the grounds of the war goes on where they end: seen from afar, it has its lakes and
    /// coasts where they have theirs.
    #[test]
    fn the_land_between_them_fits_the_grounds(region in any_region(), around in any::<prop::sample::Index>()) {
        const APART: i32 = 2_000;
        let side = region.wide.min(region.deep) / APART;
        let aside = around.index(((region.wide.max(region.deep)) / APART - side + 1) as usize) as i32;
        let (east, north) = if region.wide > region.deep { (aside, 0) } else { (0, aside) };
        let all = (0..side * side).map(|it| Point {
            east: (region.corner.east + (east + it % side) * APART + APART / 2) as f32,
            north: (region.corner.north + (north + it / side) * APART + APART / 2) as f32,
        });
        let differ = all.filter(|at| {
            let is_water = matches!(cover(*at), Some(Cover::Water(_)));
            is_water != (isthmus().mostly(*at) == Ground::Ice)
        });
        let part = differ.count() as f32 / (side * side) as f32;
        prop_assert!(part < 0.15, "{part} of it differs");
    }

    /// Whoever stands at one end of a road needs no longer to its other end than the road takes. Two minutes
    /// are for getting onto it and off it.
    #[test]
    fn marches_use_the_roads(region in any_region(), which in any::<prop::sample::Index>(), turned in any::<bool>()) {
        let roads = isthmus().region(region.corner.into()).roads.all();
        let road = &roads[which.index(roads.len())];
        let (mut from, mut to) = (road[0], road[road.len() - 1]);
        if turned {
            std::mem::swap(&mut from, &mut to);
        }
        let seconds = seconds_for(from, isthmus().way(from, to));
        prop_assert!(seconds.is_some());
        let on_the_road = length(road) / pace(Ground::Road);
        prop_assert!(seconds.unwrap() <= 1.05 * on_the_road + 120.0, "{seconds:?} {on_the_road}");
    }

    /// The way on the roads is no slower than straight over everything, and it leads there. Its squares make
    /// it a tenth longer at most, and its ends lie anywhere in theirs.
    #[test]
    fn whoever_marches_arrives_and_no_later_than_straight_across(
        from in places(), bearing in bearings(), far in 0i32..9_000,
    ) {
        let to = Isthmus::inside(beside(from, bearing, far as f32));
        let way = isthmus().way(from, to);
        prop_assert_eq!(way.last(), Some(&to));
        let on_the_way = seconds_for(from, way);
        let straight = seconds_for(from, vec![to]);
        prop_assert!(on_the_way.is_some() && straight.is_some(), "{on_the_way:?} {straight:?}");
        let (on_the_way, straight) = (on_the_way.unwrap(), straight.unwrap());
        prop_assert!(on_the_way <= 1.1 * straight + 300.0, "{on_the_way} {straight}");
    }
}
