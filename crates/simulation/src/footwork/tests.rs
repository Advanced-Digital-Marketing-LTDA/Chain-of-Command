use proptest::prelude::*;

use super::*;
use crate::{Ground, Land, Site};

const PIECE: u64 = UnitBattle::PIECE;
const NORTH: f32 = 0.0;

fn ground() -> &'static Terrain {
    &Land::summa().setting().ground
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
            holes: &[],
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
    let hole = Point {
        east: formation.men_in_it().next().unwrap().east + 1.5,
        ..formation.men_in_it().next().unwrap()
    };
    let march = |in_danger, is_close| March {
        ground: ground(),
        formation: &formation,
        from: formation.at,
        now: 0,
        in_danger,
        is_close,
        holes: std::slice::from_ref(&hole),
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
        let is_in_it = hides.to.distance(hole) < 1.0;
        assert_eq!(is_in_it, hides.to != place.at);
        // From far away nobody can tell, so he looks for nothing.
        assert_eq!(march(true, false).stride(here, place).to, place.at);
    }
    let first = formation.ranks().next().unwrap();
    let hides = march(true, true).stride((first.at, Stance::Up), first);
    assert!(hides.then == Stance::Lies && hides.to.distance(hole) < 1.0);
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
            holes: &[],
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
    let trunks = trunks_near(ground(), amid(Ground::Woods, 30.0), 30.0);
    let trunks: Vec<_> = trunks.map(|it| (it, TRUNK)).collect();
    assert!(trunks.len() > 20);
    let houses = houses_on(ground()).iter().map(|it| (*it, HOUSE));
    for (thing, within) in houses.chain(trunks) {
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
    let holes = [beside(open, 0.0, 4.0, 0.0), beside(open, 0.0, -2.0, 0.0)];
    let finds = |within, who| cover_near(ground(), open, NORTH, within, &holes, who);
    assert_eq!(finds(1.0, 0.0), None);
    let (one, stance) = finds(5.0, 0.1).expect("there is a hole");
    let (other, _) = finds(5.0, 0.6).expect("there is a hole");
    assert_eq!(stance, Stance::Lies);
    assert!(one.distance(holes[1]) < 1.0 && other.distance(holes[1]) < 1.0);
    assert!(one.distance(other) > 0.5);
    // The trunk is between him and the enemy.
    let woods = amid(Ground::Woods, 30.0);
    for enemy in [0.0, 1.5, 3.0, 4.5] {
        let (place, stance) = cover_near(ground(), woods, enemy, 5.0, &[], 0.5).expect("trees");
        let trunk = beside(place, enemy, BEHIND_A_TRUNK, 0.0);
        assert_eq!(stance, Stance::Kneels);
        assert!(place.distance(woods) <= 5.0);
        assert!(trunks_near(ground(), trunk, 0.05).next().is_some());
    }
    // Next to a house he is at one of its corners.
    let house = houses_on(ground())[0];
    let beside_it = beside(house, NORTH, -3.5, 3.0);
    let (corner, stance) = cover_near(ground(), beside_it, NORTH, 1.0, &[], 0.5).expect("a corner");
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
    /// Also at the edge of the map, and beyond it.
    #[test]
    fn the_trunks_near_a_place_are_all_those_that_stand_there(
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
        let rows = || around(at.north, PATCHES_DEEP);
        let all = around(at.east, PATCHES_WIDE).flat_map(|column| rows().map(move |row| (column, row)));
        let there = all.flat_map(|(column, row)| trees_of(ground(), column, row));
        let there = there.filter(|tree| tree.distance(at) <= within).count();
        prop_assert_eq!(trunks_near(ground(), at, within).count(), there);
    }

    /// A way is clear only if it keeps out of every trunk and house, except those that he stands against
    /// already.
    #[test]
    fn a_way_is_clear_if_nothing_stands_on_it(
        (east, north) in (0.0..1.0_f32, 0.0..1.0_f32),
        bearing in 0.0..std::f32::consts::TAU,
        metres in 1.0..40.0_f32,
        house in prop::option::of(any::<prop::sample::Index>()),
    ) {
        const CLOSE_CALL: f32 = 0.01;
        let from = match house {
            Some(house) => {
                let house = house.get(houses_on(ground()));
                Point { east: house.east + 30.0 * (east - 0.5), north: house.north + 30.0 * (north - 0.5) }
            }
            None => Point {
                east: 100.0 + east * (Terrain::WIDTH as f32 - 200.0),
                north: 100.0 + north * (Terrain::DEPTH as f32 - 200.0),
            },
        };
        let to = beside(from, bearing, metres, 0.0);
        let trunks = trunks_near(ground(), from, metres + 1.0).map(|it| (it, TRUNK));
        let things = trunks.chain(houses_on(ground()).iter().map(|it| (*it, HOUSE)));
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
        trunk in any::<prop::sample::Index>(),
        (ahead, aside) in (0.0..12.0_f32, -0.5..0.5_f32),
        bearing in 0.0..std::f32::consts::TAU,
        metres in prop_oneof![0.1..0.99_f32, 1.0..15.0_f32],
    ) {
        let trunks: Vec<Point> = trunks_near(ground(), amid(Ground::Woods, 30.0), 30.0).collect();
        let from = beside(*trunk.get(&trunks), bearing, -ahead.min(metres), aside);
        let to = beside(from, bearing, metres, 0.0);
        let goes = way_around(ground(), from, to);
        if metres < 1.0 || is_clear(ground(), from, to) {
            prop_assert_eq!(goes, to);
        } else if goes != to {
            let (on, aside) = seen_along(bearing, to, goes);
            prop_assert!(on.abs() < 0.01 && aside.abs() <= metres + 0.01);
            prop_assert!(is_clear(ground(), from, goes));
        }
    }
}
