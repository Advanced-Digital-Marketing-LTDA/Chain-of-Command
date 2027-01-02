use std::sync::LazyLock;

use proptest::prelude::*;

use super::*;
use crate::{Extent, Ground, Hole, Holes, Land, REGIONS, Site, Tree};

const PIECE: u64 = UnitBattle::PIECE;
const NORTH: f32 = 0.0;
/// Those that begin to the west and to the east of the map's own corner, both of them far to the north.
const FAR_REGIONS: [usize; 2] = [3, 4];

fn ground() -> &'static Terrain {
    &Land::summa().setting().ground
}

/// Whether something that stops bullets is right before someone here, on the side where the enemy is.
fn something_covers(holes: &Holes, place: Point, stance: Stance, enemy: f32) -> bool {
    let all: Vec<Obstacle> = holes.what_is_left_near(ground(), place, 10.0).collect();
    let is_there = |at: Point| {
        all.iter().any(|it| match it {
            Obstacle::Tree(tree) => {
                stance == Stance::Kneels && tree.height >= 5.0 && tree.at().distance(at) < 0.1
            }
            Obstacle::Lying(it) => {
                let (nearest, reach) = it.nearest_to(at);
                stance == Stance::Lies && nearest.distance(at) <= reach
            }
        })
    };
    (1..=10).any(|tenths| is_there(beside(place, enemy, tenths as f32 / 10.0, 0.0)))
}

/// Trees and boulders on the whole map that are close to a place in the woods, and how close men get to them.
fn in_the_woods() -> &'static [(Point, f32)] {
    static ALL: LazyLock<Vec<(Point, f32)>> = LazyLock::new(|| {
        let corner = Place::from(amid(Ground::Woods, 30.0));
        let corner = Place {
            east: corner.east / 4 * 4 - 100,
            north: corner.north / 4 * 4 - 100,
        };
        let all = ground().what_stands(corner, 200).into_iter();
        let size = |it: Obstacle| match it {
            Obstacle::Tree(tree) => Some((tree.at(), TRUNK)),
            Obstacle::Lying(it) => match it.kind {
                LyingKind::Boulder(reach) => Some((it.at, reach + BESIDE_A_BOULDER)),
                _ => None,
            },
        };
        all.filter_map(size).collect()
    });
    &ALL
}

fn every_house() -> &'static [Point] {
    static ALL: LazyLock<Vec<Point>> = LazyLock::new(|| {
        let corner = Place { east: 0, north: 0 };
        ground().houses(corner, Terrain::WIDTH.max(Terrain::DEPTH))
    });
    &ALL
}

/// A place on the map with this ground for so many metres around it.
fn amid(wanted: Ground, metres: f32) -> Point {
    let is_all = |at: Point| {
        let around = (0..8).map(|way| beside(at, way as f32 * 0.785, metres, 0.0));
        around.chain([at]).all(|it| ground().exactly(it) == wanted)
    };
    let all = (5..60).flat_map(|east| (5..50).map(move |north| (east, north)));
    let mut all = all.map(|(east, north)| Point {
        east: east as f32 * 100.0,
        north: north as f32 * 100.0,
    });
    all.find(|at| is_all(*at)).expect("there is such a place")
}

fn soviets(men: usize, at: Point) -> Formation {
    Formation {
        faces: NORTH,
        ..Formation::of(Side::Soviets, 3, men, at)
    }
}

/// Everyone goes north by so many metres in every piece, for so many of them. Gives what each did in each.
fn go_north(
    start: &Formation,
    metres: f32,
    pieces: u64,
    in_danger: bool,
) -> Vec<Vec<(Point, Stride)>> {
    let mut formation = start.clone();
    let mut men: Vec<_> = start.ranks().map(|it| (it.at, Stance::Up)).collect();
    let mut all = Vec::new();
    for piece in 0..pieces {
        let from = formation.at;
        formation.at.north += metres;
        let march = March {
            ground: ground(),
            formation: &formation,
            from,
            now: piece * PIECE,
            in_danger,
            is_close: true,
            holes: &Holes::default(),
        };
        let strides: Vec<_> = formation
            .ranks()
            .zip(&men)
            .map(|(place, man)| (man.0, march.stride(*man, place)))
            .collect();
        men = strides.iter().map(|(_, it)| (it.to, it.then)).collect();
        all.push(strides);
    }
    all
}

#[test]
fn squads_take_turns_to_run_while_the_others_are_down() {
    let start = soviets(36, amid(Ground::Open, 150.0));
    let ways = go_north(&start, 5.0, 12, true);
    for squad in 0..3 {
        let runs = |strides: &Vec<(Point, Stride)>| {
            let its = &strides[squad * 12..(squad + 1) * 12];
            its.iter()
                .filter(|(at, it)| it.to.distance(*at) > 3.0)
                .count()
        };
        let turns: Vec<usize> = ways.iter().map(runs).collect();
        // Some are late, and catch up in the next piece.
        assert_eq!(
            turns.iter().filter(|men| **men >= 8).count(),
            4,
            "{turns:?}"
        );
    }
    for strides in &ways {
        let running = strides.iter().filter(|(at, it)| it.to.distance(*at) > 3.0);
        assert!((8..=16).contains(&running.count()));
        assert!(strides.iter().all(|(_, it)| it.then != Stance::Up));
    }
}

#[test]
fn whoever_goes_in_rushes_keeps_up_with_his_group() {
    for (metres, furthest) in [(4.0, 17.0), (7.0, 20.0)] {
        let start = soviets(36, amid(Ground::Open, 200.0));
        let ways = go_north(&start, metres, 24, true);
        for (piece, strides) in ways.iter().enumerate() {
            let mut now = start.clone();
            now.at.north += metres * (piece + 1) as f32;
            for (place, (at, stride)) in now.ranks().zip(strides) {
                let behind = place.at.distance(stride.to);
                assert!(behind < furthest, "{metres} {piece}: {behind}");
                // He can run that far in the time that he takes.
                let time = (stride.arrives - stride.sets_off) * UnitBattle::SECONDS as f32;
                assert!(at.distance(stride.to) / time < 7.0);
            }
        }
    }
}

#[test]
fn nobody_who_marches_goes_exactly_like_the_next_man() {
    let start = soviets(36, amid(Ground::Open, 200.0));
    let ways = go_north(&start, 5.0, 20, false);
    let went = |strides: &Vec<(Point, Stride)>| -> Vec<(f32, f32)> {
        let all = strides.iter();
        all.map(|(at, it)| seen_along(NORTH, *at, it.to)).collect()
    };
    let steps: Vec<_> = ways[1..].iter().map(went).collect();
    for all in &steps {
        for (index, one) in all.iter().enumerate() {
            // Always forward, and never far to the side.
            assert!((1.0..9.0).contains(&one.0) && one.1.abs() < 4.0, "{one:?}");
            let same = |it: &(f32, f32)| (it.0 - one.0).abs() + (it.1 - one.1).abs() < 0.001;
            assert!(!all[index + 1..].iter().any(same));
        }
    }
    // A squad keeps together more than the whole group does.
    let apart = |men: &[(f32, f32)]| {
        let (least, most) = men.iter().fold((f32::MAX, f32::MIN), |it, man| {
            (it.0.min(man.0), it.1.max(man.0))
        });
        most - least
    };
    let mean = |men: std::ops::Range<usize>| {
        steps.iter().map(|it| apart(&it[men.clone()])).sum::<f32>() / steps.len() as f32
    };
    assert!(mean(0..36) > 0.4 && mean(0..12) < mean(0..36));
}

#[test]
fn men_who_wait_go_exactly_to_their_places_and_hide_if_enemies_are_close() {
    let formation = soviets(24, amid(Ground::Open, 100.0));
    let middle = Point {
        east: formation.men_in_it().next().unwrap().east + 1.5,
        ..formation.men_in_it().next().unwrap()
    };
    let hole: Holes = [Hole {
        at: middle,
        radius: 1.0,
    }]
    .into_iter()
    .collect();
    let march = |in_danger, is_close| March {
        ground: ground(),
        formation: &formation,
        from: formation.at,
        now: 0,
        in_danger,
        is_close,
        holes: &hole,
    };
    for place in formation.ranks() {
        let here = (place.at, Stance::Up);
        assert_eq!(
            march(false, true).stride(here, place),
            Stride::straight_to(place.at)
        );
        let hides = march(true, true).stride(here, place);
        assert_ne!(hides.then, Stance::Up);
        assert!(hides.to.distance(place.at) <= COVER_BESIDE);
        let is_in_it = hides.to.distance(middle) < 1.0;
        assert_eq!(is_in_it, hides.to != place.at);
        // From far away nobody can tell, so he looks for nothing.
        assert_eq!(march(true, false).stride(here, place).to, place.at);
    }
    let first = formation.ranks().next().unwrap();
    let hides = march(true, true).stride((first.at, Stance::Up), first);
    assert!(hides.then == Stance::Lies && hides.to.distance(middle) < 1.0);
}

#[test]
fn men_in_a_trench_or_on_the_run_or_moved_far_go_straight() {
    let at = amid(Ground::Open, 100.0);
    let there = soviets(12, at);
    let straight = |change: fn(&mut Formation), metres: f32| {
        let mut formation = there.clone();
        change(&mut formation);
        formation.at.north += metres;
        let march = March {
            ground: ground(),
            formation: &formation,
            from: at,
            now: 0,
            in_danger: true,
            is_close: false,
            holes: &Holes::default(),
        };
        let here = (at, Stance::Up);
        let mut all = formation.ranks();
        all.all(|it| march.stride(here, it) == Stride::straight_to(it.at))
    };
    assert!(straight(|it| it.in_a_trench = true, 5.0));
    assert!(straight(|it| it.lies_down = true, 5.0));
    assert!(straight(|it| it.runs_back = true, 5.0));
    assert!(straight(|_| {}, 26.0) && !straight(|_| {}, 24.0));
}

#[test]
fn everyone_goes_around_houses_and_trunks() {
    let mut met = 0;
    let middle = amid(Ground::Woods, 30.0);
    let things = in_the_woods().iter().copied();
    let things: Vec<_> = things
        .filter(|(it, _)| it.distance(middle) < 30.0)
        .collect();
    assert!(things.len() > 20);
    let houses = ground()
        .houses(Place::default(), 7_000)
        .into_iter()
        .map(|it| (it, HOUSE));
    for (thing, within) in houses.chain(things) {
        for way in 0..8 {
            let bearing = way as f32 * 0.785;
            let (from, to) = (
                beside(thing, bearing, -12.0, 0.0),
                beside(thing, bearing, 12.0, 0.0),
            );
            let from = free_place(ground(), from);
            let goes = way_around(ground(), from, to);
            if goes == to {
                // Nothing leads around here, or he came from the side.
                continue;
            }
            met += 1;
            assert!(goes.distance(to) <= 7.01);
            for part in 0..=20 {
                let on_the_way = from.towards(goes, part as f32 / 20.0);
                assert!(
                    on_the_way.distance(thing) >= within - 0.01,
                    "{thing:?} {way}"
                );
            }
        }
        let out = free_place(ground(), beside(thing, 1.0, 0.1, 0.0));
        assert!(out.distance(thing) >= within);
        assert!(free_place(ground(), thing).distance(thing) >= within);
    }
    assert!(met > 200, "{met}");
    let open = amid(Ground::Open, 60.0);
    let there = beside(open, 1.0, 20.0, 0.0);
    assert_eq!(way_around(ground(), open, there), there);
    assert_eq!(free_place(ground(), open), open);
}

#[test]
fn men_hide_in_the_nearest_hole_or_behind_a_trunk() {
    let open = amid(Ground::Open, 60.0);
    let middles = [beside(open, 0.0, 4.0, 0.0), beside(open, 0.0, -2.0, 0.0)];
    let holes: Holes = middles
        .map(|at| Hole { at, radius: 1.0 })
        .into_iter()
        .collect();
    let finds = |within, who| cover_near(ground(), open, NORTH, within, &holes, who);
    assert_eq!(finds(0.5, 0.0), None);
    let (one, stance) = finds(5.0, 0.1).expect("there is a hole");
    let (other, _) = finds(5.0, 0.6).expect("there is a hole");
    assert_eq!(stance, Stance::Lies);
    assert!(one.distance(middles[1]) < 1.0 && other.distance(middles[1]) < 1.0);
    assert!(one.distance(other) > 0.4);
    // The trunk is between him and the enemy.
    let woods = amid(Ground::Woods, 30.0);
    for enemy in [0.0, 1.5, 3.0, 4.5] {
        let (place, stance) =
            cover_near(ground(), woods, enemy, 5.0, &Holes::default(), 0.5).expect("trees");
        assert!(place.distance(woods) <= 5.0);
        assert!(something_covers(&Holes::default(), place, stance, enemy));
    }
    // Next to a house he is at one of its corners.
    let house = ground().houses(Place::default(), 7_000)[0];
    let beside_it = beside(house, NORTH, -3.5, 3.0);
    let (corner, stance) =
        cover_near(ground(), beside_it, NORTH, 1.0, &Holes::default(), 0.5).expect("a corner");
    assert_eq!(stance, Stance::Kneels);
    assert!(corner.distance(beside(house, NORTH, -3.5, 3.2)) < 0.01);
}

#[test]
fn everyone_has_his_own_number_and_most_lie_down() {
    let all: Vec<f32> = (0..50)
        .flat_map(|one| (0..40).map(move |it| own(one, it)))
        .collect();
    assert!(all.iter().all(|it| (0.0..1.0).contains(it)));
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    assert!((0.45..0.55).contains(&mean), "{mean}");
    let lie = all
        .iter()
        .filter(|it| gets_down(**it) == Stance::Lies)
        .count();
    assert!((1_300..1_500).contains(&lie), "{lie}");
    assert_eq!(gets_down(0.9), Stance::Kneels);
}

#[test]
fn bearings_and_places_fit_together() {
    let at = Point {
        east: 100.0,
        north: 200.0,
    };
    for bearing in [0.0, 0.7, 2.5, -1.2] {
        let there = beside(at, bearing, 6.0, -2.0);
        let (ahead, right) = seen_along(bearing, at, there);
        assert!((ahead - 6.0).abs() < 0.001 && (right + 2.0).abs() < 0.001);
        let ahead = beside(at, bearing, 6.0, 0.0);
        assert!((Site::bearing(at, ahead) - bearing).abs() < 0.001);
    }
}

proptest! {
    /// The trunks and houses near a place are those of its own region, wherever that lies on the map.
    #[test]
    fn every_region_has_its_own_trunks_and_houses(
        region in prop::sample::select(FAR_REGIONS.to_vec()),
        (east, north) in (0.0..1.0_f32, 0.0..1.0_f32),
        (close, far) in (10..60_i32, 1_000..2_500_i32),
    ) {
        let (ground, Extent { corner, wide, deep }) = (Terrain::of_region(region), REGIONS[region]);
        let edge = far + 10;
        let along = |from: i32, all: i32, part: f32| (from + edge) as f32 + part * (all - 2 * edge) as f32;
        let at = Point { east: along(corner.east, wide, east), north: along(corner.north, deep, north) };
        // Trees stand in steps of 4 metres.
        let square = |within: i32| {
            let from = |middle: f32| (middle as i32 - within).div_euclid(4) * 4 - 4;
            (Place { east: from(at.east), north: from(at.north) }, (2 * within).div_euclid(4) * 4 + 12)
        };
        let is_near = |it: Point, within: i32| it.distance(at) <= within as f32;
        let (from, side) = square(close);
        let trees = ground.trees(from, side).into_iter().map(|tree| Point { east: -tree.x, north: tree.z });
        let trees = trees.filter(|it| is_near(*it, close)).count();
        let near = what_stands_near(ground, at, close as f32).filter_map(Obstacle::tree);
        let trunks = near.filter(|tree| is_near(tree.at(), close)).count();
        prop_assert_eq!(trunks, trees);
        let (from, side) = square(far);
        let houses = ground.houses(from, side).into_iter().filter(|it| is_near(*it, far)).count();
        prop_assert_eq!(houses_near(ground, at, far as f32).count(), houses);
    }
}

proptest! {
    // Some mistakes show in only one of 200 ways.
    #![proptest_config(ProptestConfig { cases: 2048, ..Default::default() })]

    /// Also at the edge of the map, and beyond it.
    #[test]
    fn what_stands_near_a_place_is_all_that_stands_there(
        side in 0..5_usize,
        along in 0.0..1.0_f32,
        off in -30..30_i32,
        within in 1..60_i32,
    ) {
        let (wide, deep) = (Terrain::WIDTH as f32, Terrain::DEPTH as f32);
        let off = off as f32;
        let at = match side {
            0 => Point { east: off, north: along * deep },
            1 => Point { east: wide + off, north: along * deep },
            2 => Point { east: along * wide, north: off },
            3 => Point { east: along * wide, north: deep + off },
            _ => Point { east: along * wide, north: along * deep },
        };
        let within = within as f32;
        let patch = PATCH as f32;
        let around = |middle: f32, patches: i32| {
            let is_near = move |it: &i32| (*it as f32 * patch + patch / 2.0 - middle).abs() <= within + patch;
            (0..patches).filter(is_near)
        };
        let rows = || around(at.north, Terrain::DEPTH / PATCH);
        let all = around(at.east, Terrain::WIDTH / PATCH).flat_map(|column| rows().map(move |row| (column, row)));
        let there = all.flat_map(|(column, row)| super::patch(ground(), column, row));
        let there = there.filter(|it| it.at().distance(at) <= within).count();
        prop_assert_eq!(what_stands_near(ground(), at, within).count(), there);
    }

    /// Also far away from them, and beyond the edge of the map.
    #[test]
    fn the_houses_near_a_place_are_all_those_that_stand_there(
        house in any::<prop::sample::Index>(),
        (bearing, metres) in (0.0..std::f32::consts::TAU, 0.0..2_000.0_f32),
        within in 1..2_500_i32,
    ) {
        let at = beside(*house.get(every_house()), bearing, metres, 0.0);
        let within = within as f32;
        let there = every_house().iter().filter(|it| it.distance(at) <= within).count();
        prop_assert_eq!(houses_near(ground(), at, within).count(), there);
    }

    /// A way is clear only if it keeps out of every trunk and house, except those that he stands against
    /// already.
    #[test]
    fn a_way_is_clear_if_nothing_stands_on_it(
        (east, north) in (0.0..1.0_f32, 0.0..1.0_f32),
        bearing in 0.0..std::f32::consts::TAU,
        metres in prop_oneof![1.0..2.0_f32, 1.0..40.0_f32],
        house in prop::option::weighted(0.75, (any::<prop::sample::Index>(), prop_oneof![
            2 => HOUSE..HOUSE + 1.0,
            1 => 0.0..20.0_f32,
        ])),
    ) {
        const CLOSE_CALL: f32 = 0.01;
        let from = match house {
            Some((house, away)) => beside(*house.get(every_house()), east * std::f32::consts::TAU, away, 0.0),
            None => Point {
                east: 100.0 + east * (Terrain::WIDTH as f32 - 200.0),
                north: 100.0 + north * (Terrain::DEPTH as f32 - 200.0),
            },
        };
        let to = beside(from, bearing, metres, 0.0);
        let things = what_stands_near(ground(), from, metres + 3.0).filter_map(|it| match it {
            Obstacle::Tree(tree) => Some((tree.at(), TRUNK)),
            Obstacle::Lying(Lying { at, kind: LyingKind::Boulder(reach) }) => Some((at, reach + BESIDE_A_BOULDER)),
            Obstacle::Lying(_) => None,
        });
        let things = things.chain(every_house().iter().map(|it| (*it, HOUSE)));
        let (mut blocks, mut is_a_close_call) = (false, false);
        for (thing, within) in things {
            let (ahead, right) = seen_along(bearing, from, thing);
            let misses_by = right.hypot(ahead - ahead.clamp(0.0, metres));
            let away = from.distance(thing);
            is_a_close_call |= (misses_by - within).abs() < CLOSE_CALL || (away - within).abs() < CLOSE_CALL;
            blocks |= misses_by < within && away >= within;
        }
        prop_assume!(!is_a_close_call);
        prop_assert_eq!(is_clear(ground(), from, to), !blocks);
    }

    /// Whoever is almost there goes straight on. Anyone else goes around whatever stands in his way, but
    /// never further to the side than he had to go anyway.
    #[test]
    fn whoever_has_something_in_his_way_goes_around_it(
        thing in any::<prop::sample::Index>(),
        is_house: bool,
        (ahead, aside) in (0.0..12.0_f32, -1.0..1.0_f32),
        bearing in 0.0..std::f32::consts::TAU,
        metres in prop_oneof![1 => 0.1..0.99_f32, 5 => 1.0..15.0_f32],
    ) {
        let (thing, size) = if is_house { (*thing.get(every_house()), HOUSE) } else { *thing.get(in_the_woods()) };
        let from = beside(thing, bearing, -ahead.min(metres), aside * size);
        let to = beside(from, bearing, metres, 0.0);
        let goes = way_around(ground(), from, to);
        if metres < 1.0 || is_clear(ground(), from, to) {
            prop_assert_eq!(goes, to);
            return Ok(());
        }
        // As the places themselves are rounded, the bearing between them is not exactly the same.
        let bearing = crate::Site::bearing(from, to);
        let (on, aside) = seen_along(bearing, to, goes);
        prop_assert!(on.abs() < 0.01 && aside.abs() <= metres + 0.01);
        prop_assert!(goes == to || is_clear(ground(), from, goes));
        // Either side is as good, so nothing closer was free on the other one.
        let limit = if goes == to { metres } else { aside.abs() - 0.01 };
        for other in ASIDE.iter().filter(|it| it.abs() < limit).flat_map(|it| [*it, -*it]) {
            prop_assert!(!is_clear(ground(), from, beside(to, bearing, 0.0, other)));
        }
    }

    /// Whoever would stand in a trunk or a house stands right beside it instead, and no further away than
    /// he has to. Anyone else stays where he is.
    #[test]
    fn nobody_stands_in_a_trunk_or_a_house(
        thing in any::<prop::sample::Index>(),
        is_house: bool,
        bearing in 0.0..std::f32::consts::TAU,
        away in prop_oneof![Just(0.0), 0.05..2.0_f32],
    ) {
        const BESIDE: f32 = 0.3;
        let (thing, size) = if is_house { (*thing.get(every_house()), HOUSE) } else { *thing.get(in_the_woods()) };
        let at = beside(thing, bearing, away * size, 0.0);
        let others = in_the_woods().iter().any(|(it, size)| *it != thing && it.distance(at) < *size);
        prop_assume!(is_house || !others);
        let goes = free_place(ground(), at);
        let is_free = in_the_way_near(ground(), at, 0.0).next().is_none();
        if at.distance(thing) < size {
            prop_assert!((size..size + BESIDE).contains(&goes.distance(thing)));
            prop_assert!(goes.distance(at) < size + BESIDE - at.distance(thing));
        } else if is_free && every_house().iter().all(|it| it.distance(at) >= HOUSE) {
            prop_assert_eq!(goes, at);
        }
    }

    /// He takes the nearest cover, behind which something stands between him and the enemy, and finds none
    /// only if there is none so close. A hole goes before anything else, and everyone has his own place in
    /// it.
    #[test]
    fn a_man_takes_the_nearest_cover_from_the_enemy(
        near in any::<prop::sample::Index>(),
        (bearing, metres) in (0.0..std::f32::consts::TAU, 0.0..5.0_f32),
        enemy in 0.0..std::f32::consts::TAU,
        within in 0.5..5.0_f32,
        holes in prop::collection::vec(((0.0..std::f32::consts::TAU, 0.0..12.0_f32), 1.0..=2.5_f32), 0..4),
        who in 0.0..1.0_f32,
    ) {
        const ROUNDING: f32 = 0.01;
        let at = beside(near.get(in_the_woods()).0, bearing, metres, 0.0);
        let holes = holes.iter().map(|((way, far), radius)| Hole { at: beside(at, *way, *far, 0.0), radius: *radius });
        let holes: Vec<Hole> = holes.collect();
        let finds = |holes: &[Hole], within, who| {
            cover_near(ground(), at, enemy, within, &holes.iter().copied().collect(), who)
        };
        let took = finds(&holes, within, who);
        if let Some((place, _)) = took {
            prop_assert!(place.distance(at) <= within);
        }
        let away = |hole: &Hole| hole.lies_in(enemy, who).distance(at);
        let closest = holes.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
        if let Some(his) = closest.filter(|hole| away(hole) < within - ROUNDING) {
            // In the hole where he has the shortest way.
            let (place, stance) = took.expect("there is a hole");
            prop_assert_eq!(stance, Stance::Lies);
            prop_assert!(place.distance(his.lies_in(enemy, who)) < ROUNDING);
            let next = finds(&[*his], within + 5.0, (who + 0.5) % 1.0);
            let (next, _) = next.expect("there is room for another");
            prop_assert!(next.distance(place) > ROUNDING);
            return Ok(());
        }
        prop_assume!(closest.is_none_or(|hole| away(hole) > within + ROUNDING));
        // Trees that the shells have broken cover nobody any more, and what lies there now does.
        let all: Holes = holes.iter().copied().collect();
        let left = |metres| all.what_is_left_near(ground(), at, metres);
        let behind_a_trunk = |tree: Tree| beside(tree.at(), enemy, -BEHIND_A_TRUNK, 0.0);
        let trees = left(20.0).filter_map(Obstacle::tree);
        let trees = trees.filter(|tree| tree.height >= 5.0).map(|tree| behind_a_trunk(tree).distance(at));
        let round = left(20.0).filter_map(Obstacle::lying);
        let round = round.filter(|it| !matches!(it.kind, LyingKind::Trunk(..)));
        let round = round.map(|it| {
            let reach = it.nearest_to(it.at).1;
            beside(it.at, enemy, -(reach + BEHIND_ITS_EDGE), 0.0).distance(at)
        });
        let nearest = trees.chain(round).fold(f32::MAX, f32::min);
        match took {
            Some((place, stance)) => {
                prop_assert!(something_covers(&all, place, stance, enemy));
                // A fallen trunk may be closer.
                prop_assert!(place.distance(at) <= nearest + ROUNDING);
            }
            None => prop_assert!(nearest > within - ROUNDING),
        }
    }

    /// Whoever lies behind a fallen trunk has it across his way to the enemy, and finds the same place wherever he
    /// comes from beside it.
    #[test]
    fn a_fallen_trunk_covers_from_the_side_and_not_from_its_ends(
        half in 2.5..4.5_f32, bearing in 0.0..std::f32::consts::PI, enemy in 0.0..std::f32::consts::TAU,
        (way, far) in (0.0..std::f32::consts::TAU, 0.0..8.0_f32),
    ) {
        let at = amid(Ground::Woods, 30.0);
        let it = Lying { at, kind: LyingKind::Trunk(half, bearing) };
        let across = (bearing - enemy).sin().abs();
        prop_assume!((across - ACROSS).abs() > 0.01);
        let place = behind(it, beside(at, way, far, 0.0), enemy);
        prop_assert_eq!(place.is_some(), across > ACROSS);
        if let Some(place) = place {
            let steps = (0..=100).map(|step| beside(place, enemy, step as f32 / 50.0, 0.0));
            let meets = steps.map(|step| it.nearest_to(step)).zip((0..=100).map(|step| beside(place, enemy, step as f32 / 50.0, 0.0)));
            prop_assert!(meets.into_iter().any(|((nearest, reach), step)| nearest.distance(step) <= reach));
            let (nearest, reach) = it.nearest_to(place);
            prop_assert!(nearest.distance(place) > reach);
        }
    }

    /// A house covers from the enemy equally well at both of the corners that face away from them, and whoever
    /// is at one finds it however little he looks around.
    #[test]
    fn a_house_covers_at_both_of_its_far_corners(
        house in any::<prop::sample::Index>(),
        enemy in 0.0..std::f32::consts::TAU,
        (back, right) in (HOUSE..2.0 * HOUSE, 0.5..HOUSE),
        looks in 0.05..1.0_f32,
    ) {
        let house = *house.get(every_house());
        let places = [right, -right].map(|right| {
            let at = beside(house, enemy, -back, right);
            let (place, stance) = cover_near(ground(), at, enemy, 2.0 * HOUSE, &Holes::default(), 0.5)
                .expect("the house is close enough");
            let has_trunk = what_stands_near(ground(), place, 2.0 * BEHIND_A_TRUNK + Lying::REACHES).next().is_some();
            let finds = cover_near(ground(), place, enemy, looks, &Holes::default(), 0.5);
            let stays = finds.is_some_and(|(there, _)| there.distance(place) < 0.01);
            (!has_trunk).then_some((seen_along(enemy, place, house), stance, stays))
        });
        // A tree can be closer than the house.
        if let [Some(((ahead, left), one, stays)), Some(((other_ahead, other_left), other, other_stays))] = places {
            prop_assert!(stays && other_stays);
            prop_assert_eq!((one, other), (Stance::Kneels, Stance::Kneels));
            prop_assert!((ahead - other_ahead).abs() < 0.01 && (left + other_left).abs() < 0.01);
            prop_assert!(left < 0.0 && left.abs() < HOUSE && (0.0..HOUSE).contains(&ahead));
        }
    }

    /// On the march nobody strays further from his place than a squad and a man drift, nobody jumps from
    /// one side to the other, and men of one squad keep closer together than squads do.
    #[test]
    fn men_on_the_march_drift_slowly_around_their_places(
        (number, men) in (0..200_usize, 13..120_usize),
        (piece, bearing) in (0..10_000_u64, 0.0..std::f32::consts::TAU),
        metres in 1.0..20.0_f32,
    ) {
        let at = amid(Ground::Open, 100.0);
        let formation = Formation { faces: bearing, ..Formation::of(Side::Soviets, number, men, at) };
        let from = beside(at, bearing, -metres, 0.0);
        let strays = |piece: u64| -> Vec<(f32, f32)> {
            let march = March {
                ground: ground(),
                formation: &formation,
                from,
                now: piece * PIECE,
                in_danger: false,
                is_close: false,
                holes: &Holes::default(),
            };
            let ranks = formation.ranks();
            let all = ranks.map(|it| {
                seen_along(bearing, it.at, march.stride((it.at, Stance::Up), it).to)
            });
            all.collect()
        };
        let (now, next) = (strays(piece), strays(piece + 1));
        for (one, other) in now.iter().zip(&next) {
            for (one, other) in [(one.0, other.0), (one.1, other.1)] {
                prop_assert!(one.abs() <= SQUAD_DRIFTS + MAN_DRIFTS + 0.01);
                prop_assert!((one - other).abs() <= (SQUAD_DRIFTS + MAN_DRIFTS) / 2.0);
            }
        }
        let mut same = 0;
        for squad in now.chunks(Side::Soviets.men_in_a_squad()) {
            for (one, other) in squad.iter().zip(&squad[1..]) {
                prop_assert!((one.0 - other.0).abs() <= 2.0 * MAN_DRIFTS + 0.01);
                prop_assert!((one.1 - other.1).abs() <= 2.0 * MAN_DRIFTS + 0.01);
                same += usize::from(one == other);
            }
        }
        // Two can drift alike by chance, but no more than that.
        prop_assert!(same < 3, "{same}");
    }

    /// A group that goes on under fire has each man run once in every round of turns, as far ahead of his
    /// place as he has fallen behind it, squads one after the other, and men of a squad side by side.
    #[test]
    fn a_man_who_rushes_runs_as_far_ahead_of_his_place_as_he_falls_behind_it(
        number in 0..200_usize,
        metres in prop_oneof![1.0..TOO_FAST - 0.1, TOO_FAST + 0.1..10.0],
        started in 0..1_000_u64,
    ) {
        const ASIDE: f32 = 2.0;
        let turns = if metres > TOO_FAST { 2 } else { TAKE_TURNS };
        let mut formation = Formation::of(Side::Soviets, number, 120, amid(Ground::Open, 200.0));
        formation.faces = NORTH;
        let mut men: Vec<_> = formation.ranks().map(|it| (it.at, Stance::Up)).collect();
        let mut ran: Vec<Vec<u64>> = vec![Vec::new(); men.len()];
        for piece in 0..4 * turns {
            let from = formation.at;
            formation.at.north += metres;
            let march = March {
                ground: ground(),
                formation: &formation,
                from,
                now: (started + piece) * PIECE,
                in_danger: true,
                is_close: false,
                holes: &Holes::default(),
            };
            for ((place, man), ran) in formation.ranks().zip(&mut men).zip(&mut ran) {
                let goes = march.stride(*man, place);
                prop_assert!(goes.then != Stance::Up);
                prop_assert!(goes.sets_off >= 0.0 && goes.arrives <= 1.0);
                prop_assert!(goes.arrives - goes.sets_off > 0.5);
                if goes.to != man.0 {
                    let (behind, _) = seen_along(NORTH, man.0, place.at);
                    let (ahead, aside) = seen_along(NORTH, place.at, goes.to);
                    prop_assert!(aside.abs() <= ASIDE + 0.01);
                    if ran.len() > 1 {
                        prop_assert!((ahead + metres - behind).abs() < 0.05, "{ahead} {behind}");
                    }
                    ran.push(piece);
                } else if man.1 != Stance::Up {
                    prop_assert_eq!(goes.then, man.1);
                }
                *man = (goes.to, goes.then);
            }
        }
        for ran in &ran {
            prop_assert!(ran.windows(2).all(|two| two[1] - two[0] == turns), "{ran:?}");
        }
        // Some men are late, so a squad has its turn when most of its men run.
        let squads: Vec<_> = ran.chunks(12).map(|squad| {
            (0..turns).find(|turn| squad.iter().filter(|ran| ran[1] % turns == *turn).count() > 8)
        }).collect();
        for two in squads.windows(2).filter(|two| two[0].is_some()) {
            prop_assert!(two[0] != two[1], "{squads:?}");
        }
        let mut late = 0;
        for (squad, turn) in ran.chunks(12).zip(&squads) {
            let Some(turn) = turn else { continue };
            for ran in squad.iter().filter(|ran| ran[1] % turns != *turn) {
                prop_assert_eq!(ran[1] % turns, (turn + 1) % turns);
                late += 1;
            }
        }
        prop_assert!(0 < late && late < men.len() / 3, "{late}");
    }

    /// Whoever has fallen far behind his place doesn't wait for his turn.
    #[test]
    fn whoever_is_far_behind_runs_at_once(
        metres in 1.0..10.0_f32,
        (piece, further) in (0..1_000_u64, 0.0..50.0_f32),
    ) {
        let formation = soviets(36, amid(Ground::Open, 200.0));
        let from = beside(formation.at, NORTH, -metres, 0.0);
        let march = March {
            ground: ground(),
            formation: &formation,
            from,
            now: piece * PIECE,
            in_danger: true,
            is_close: false,
            holes: &Holes::default(),
        };
        let far = metres * TAKE_TURNS as f32 + FAR_BEHIND + further;
        for place in formation.ranks() {
            let behind = beside(place.at, NORTH, -far, 0.0);
            prop_assert!(march.stride((behind, Stance::Lies), place).to != behind);
        }
        // Among those who are in their places only some run.
        let runs = formation.ranks().filter(|it| march.stride((it.at, Stance::Lies), *it).to != it.at);
        prop_assert!(runs.count() < 36);
    }

    /// Numbers that men get are spread evenly, whoever they are for.
    #[test]
    fn everyone_gets_a_number_that_tells_nothing_about_the_next(one in 0..100_000_usize) {
        let is_shared = |other: &usize| {
            let near = [own(one + 1, other - 1), own(one + 1, *other), own(one, other + 1)];
            near.contains(&own(one, *other))
        };
        // Two can have the same one by chance, but no more than that.
        prop_assert!((1..50).filter(is_shared).count() < 5);
        const EACH: usize = 200;
        let all: Vec<f32> = (0..10 * EACH).map(|other| own(one, other)).collect();
        let mut tenths = [0; 10];
        for number in &all {
            prop_assert!((0.0..1.0).contains(number));
            tenths[(number * 10.0) as usize] += 1;
        }
        prop_assert!(tenths.iter().all(|it| (EACH / 2..2 * EACH).contains(it)), "{tenths:?}");
        let rises = all.windows(2).filter(|two| two[0] < two[1]).count();
        prop_assert!((4 * EACH..6 * EACH).contains(&rises));
    }
}
