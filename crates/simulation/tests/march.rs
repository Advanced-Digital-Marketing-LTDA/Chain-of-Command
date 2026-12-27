use std::f32::consts::PI;

use proptest::prelude::*;
use simulation::{Kind, Mover, Place, Session, Speed, War};

fn places(war: &War) -> Vec<Place> {
    war.places_at(war.steps() as f64)
        .map(|(_, place)| place)
        .collect()
}

/// The size of the turn between two headings.
fn turned(from: f32, to: f32) -> f32 {
    let turn = (to - from).abs() % (2.0 * PI);
    turn.min(2.0 * PI - turn)
}

#[test]
fn the_whole_battle_is_present() {
    let war = War::new(1);
    let count = |kind| war.places_at(0.0).filter(|(each, _)| *each == kind).count();
    assert_eq!(Kind::ALL.map(count), [40, 150, 5]);
}

#[test]
fn finns_hold_one_side_and_tanks_keep_to_the_open_field() {
    // The open field runs from -24 to 24, with woods on both sides.
    assert_eq!(Kind::Finn.ground(), 20.0..60.0);
    assert_eq!(Kind::Soviet.ground(), -60.0..16.0);
    assert_eq!(Kind::Tank.ground(), -20.0..12.0);
}

#[test]
fn both_sides_use_all_their_ground() {
    let mut war = War::new(1);
    let mut seen = Kind::ALL.map(|_| (f32::MAX, f32::MIN, f32::MAX, f32::MIN));
    for _ in 0..40_000 {
        war.step();
        for (kind, place) in war.places_at(war.steps() as f64) {
            let (west, east, north, south) = &mut seen[kind as usize];
            *west = west.min(place.x);
            *east = east.max(place.x);
            *north = north.min(place.z);
            *south = south.max(place.z);
        }
    }
    for (kind, (west, east, north, south)) in Kind::ALL.into_iter().zip(seen) {
        assert!(west < 6.0 - Mover::REACH && east > Mover::REACH - 6.0);
        assert!(north < kind.ground().start + 3.0 && south > kind.ground().end - 3.0);
    }
}

#[test]
fn a_moment_between_steps_is_drawn_between_them() {
    let mut session = Session::new(1);
    session.clock.set_speed(Speed::Normal);
    for _ in 0..60 {
        session.advance(0.25);
    }
    let before: Vec<Place> = session.places().map(|(_, place)| place).collect();
    session.advance(0.025);
    let between: Vec<Place> = session.places().map(|(_, place)| place).collect();
    session.advance(0.025);
    let after: Vec<Place> = session.places().map(|(_, place)| place).collect();
    assert_ne!(before, after);
    let mut halfway = 0;
    for ((before, between), after) in before.iter().zip(&between).zip(&after) {
        let middle = (before.x + after.x) / 2.0;
        halfway += usize::from((between.x - middle).abs() < 1e-3);
    }
    // Anyone who arrived on this very step has turned a corner.
    assert!(halfway >= 185, "{halfway}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 8, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn everyone_keeps_moving_forwards_on_their_own_ground(seed: u64) {
        let mut war = War::new(seed);
        let kinds: Vec<Kind> = war.places_at(0.0).map(|(kind, _)| kind).collect();
        let mut before = places(&war);
        let mut fastest = 0.0f32;
        for _ in 0..5_000 {
            war.step();
            let after = places(&war);
            for ((kind, before), after) in kinds.iter().zip(&before).zip(&after) {
                prop_assert!(after.x.abs() <= Mover::REACH + 0.001);
                let ground = kind.ground();
                prop_assert!((ground.start - 0.001..=ground.end + 0.001).contains(&after.z));

                let (x, z) = (after.x - before.x, after.z - before.z);
                let pace = x.hypot(z) * War::STEPS_PER_SECOND as f32;
                let turn = turned(before.heading, after.heading);
                prop_assert!(pace <= kind.paces().end + 0.01, "{pace}");
                let sharpest = if *kind == Kind::Tank { PI / 80.0 } else { PI / 10.0 };
                prop_assert!(turn <= sharpest + 0.001, "{turn}");
                if pace > 0.1 {
                    fastest = fastest.max(pace);
                    prop_assert!(turned(after.heading, (-x).atan2(-z)) < 0.02);
                }
            }
            before = after;
        }
        prop_assert!(fastest > 3.0);
    }

    #[test]
    fn nobody_stands_still_for_longer_than_a_turn(seed: u64) {
        let mut war = War::new(seed);
        for _ in 0..400 {
            let before = places(&war);
            // A tank takes four seconds to turn.
            for _ in 0..90 {
                war.step();
            }
            for (before, after) in before.iter().zip(places(&war)) {
                prop_assert!((after.x - before.x).hypot(after.z - before.z) > 0.0);
            }
        }
    }
}
