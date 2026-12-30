use proptest::prelude::*;

use super::way::pace;
use super::*;

fn isthmus() -> &'static Isthmus {
    Isthmus::get()
}

/// Anywhere on the map, in decimetres.
fn anywhere() -> impl Strategy<Value = Point> {
    let far = |metres: i32| 0..metres * 10;
    (far(Isthmus::WIDTH), far(Isthmus::DEPTH)).prop_map(|(east, north)| Point {
        east: east as f32 / 10.0,
        north: north as f32 / 10.0,
    })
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
        east: east / step * step,
        north: north / step * step,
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
        at in places(), right in 0i32..=10, up in 0i32..=10,
    ) {
        let corner = corner_of(at, Piece::APART);
        let corners = [(0, 0), (10, 0), (0, 10), (10, 10)].map(|(east, north)| {
            isthmus().height(Place { east: corner.east + east, north: corner.north + north }.into())
        });
        let low = corners.into_iter().fold(f32::INFINITY, f32::min);
        let high = corners.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let (east, north) = (f64::from(corner.east + right), f64::from(corner.north + up));
        let drawn = isthmus().drawn_height(east, north);
        prop_assert!((low - 0.01..=high + 0.01).contains(&drawn));
        if right % 10 == 0 && up % 10 == 0 {
            let its_own = corners[(right / 10 + up / 10 * 2) as usize];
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
        let houses = isthmus().houses.in_square(Place { east: 60_000, north: 20_000 }, 40_000);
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
    covers: [[0.5, 0.0, 0.0]; 5],
    nothing: [0.0, 0.0, 0.0],
    road: [0.5, 0.0, 0.0],
    river: [0.5, 0.0, 0.0],
    railway: [0.5, 0.0, 0.0],
    trench: [0.0, 1.0, 0.0],
    border: [0.0, 0.0, 1.0],
};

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
        for [east, north, ground, tall] in here.trees {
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

    #[test]
    fn beyond_the_edge_the_map_shows_nothing(
        along in 0i32..90_000, out in 1i32..19, metres in 2i32..100, edge in 0..4,
    ) {
        let (along, metres) = (along as f32, metres as f32);
        let out = (out as f32 + 1.0) * metres;
        let (width, depth) = (Isthmus::WIDTH as f32, Isthmus::DEPTH as f32);
        let at = match edge {
            0 => Point { east: -out, north: along },
            1 => Point { east: width + out, north: along },
            2 => Point { east: along, north: -out },
            _ => Point { east: along, north: depth + out },
        };
        let sheet = sheet_around(at, metres);
        let picture = isthmus().map(sheet, &INKS);
        let middle = (sheet.height / 2 * sheet.width + sheet.width / 2) * 3;
        prop_assert_eq!(&picture[middle..middle + 3], &[0, 0, 0]);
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
