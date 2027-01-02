use proptest::prelude::*;
use simulation::{Alert, Battlefield, Post, War};

const HOUR: u64 = 60 * 60 * War::STEPS_PER_SECOND as u64;

/// Steps at which barrages began and shells fell over this many steps.
fn watch(war: &mut War, steps: u64) -> (Vec<u64>, Vec<u64>) {
    let (mut barrages, mut shells) = (Vec::new(), Vec::new());
    let mut last = war.craters().last().copied();
    for _ in 0..steps {
        if war.step().contains(&Alert::ShellingBegan) {
            barrages.push(war.steps());
        }
        let newest = war.craters().last().copied();
        if newest.is_some() && newest != last {
            shells.push(war.steps());
        }
        last = newest;
    }
    (barrages, shells)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn barrages_follow_their_rhythm(seed: u64) {
        let (barrages, shells) = watch(&mut War::new(seed, Post::PlatoonLeader), 24 * HOUR);
        prop_assert!((HOUR / 12..=HOUR / 4).contains(&barrages[0]));
        // The day is over by now, so no attacks are being prepared.
        let night: Vec<u64> = barrages.into_iter().filter(|began| *began > 6 * HOUR).collect();
        prop_assert!(night.len() >= 3);
        for pair in night.windows(2) {
            let fell: Vec<u64> = shells.iter().copied().filter(|shell| (pair[0]..pair[1]).contains(shell)).collect();
            prop_assert_eq!(fell[0], pair[0]);
            for pair in fell.windows(2) {
                prop_assert!((20..=160).contains(&(pair[1] - pair[0])));
            }
            prop_assert!((12..=30).contains(&fell.len()));
            prop_assert!((HOUR..=6 * HOUR).contains(&(pair[1] - fell[fell.len() - 1])));
        }
    }

    #[test]
    fn every_attack_is_prepared_with_a_barrage_on_the_line(seed: u64) {
        let mut war = War::new(seed, Post::PlatoonLeader);
        let mut landed: Vec<(u64, simulation::Crater)> = Vec::new();
        let mut attacks = 0;
        while war.ending().is_none() {
            let alerts = war.step();
            if let Some(newest) = war.craters().last().copied()
                && landed.last().is_none_or(|(_, last)| *last != newest)
            {
                landed.push((war.steps(), newest));
            }
            if alerts.contains(&Alert::AttackBegan) {
                attacks += 1;
                let began = war.steps() - HOUR / 10;
                let barrage: Vec<_> = landed.iter().filter(|(at, _)| *at >= began).collect();
                prop_assert_eq!(barrage[0].0, began);
                prop_assert!(barrage.len() >= 40);
                for (_, crater) in &barrage[..40] {
                    prop_assert!(crater.x.abs() <= 60.0 && (7.0..=57.0).contains(&crater.z));
                }
                let reaches = |test: &dyn Fn(f32) -> bool| barrage[..40].iter().any(|(_, crater)| test(crater.z));
                prop_assert!(reaches(&|z| z < 22.0) && reaches(&|z| z > 42.0));
            }
        }
        prop_assert!(attacks > 0);
    }

    /// Nothing else moves one or takes it away, and it never lies within a metre of another.
    #[test]
    fn a_crater_stays_until_another_shell_lands_around_its_middle(seed: u64) {
        let mut war = War::new(seed, Post::PlatoonLeader);
        let edge = Battlefield::SIDE / 2.0;
        let mut before: Vec<simulation::Crater> = Vec::new();
        for _ in 0..60 * HOUR {
            war.step();
            if war.craters() == before {
                continue;
            }
            let (newest, others) = war.craters().split_last().unwrap();
            prop_assert!(newest.x.abs() <= edge && newest.z.abs() <= edge);
            prop_assert!((1.0..=2.5).contains(&newest.radius));
            let away = |it: &simulation::Crater| (it.x - newest.x).hypot(it.z - newest.z);
            prop_assert!(others.iter().all(|it| before.contains(it) && away(it) >= 1.0));
            let gone = before.iter().filter(|it| !others.contains(it));
            let furthest_gone = gone.map(away).fold(0.0, f32::max);
            let nearest_left = others.iter().map(away).fold(f32::INFINITY, f32::min);
            prop_assert!(furthest_gone <= 2.5 && furthest_gone <= nearest_left);
            before = war.craters().to_vec();
        }
        prop_assert!(!before.is_empty());
    }
}

#[test]
fn shelling_reaches_every_edge_and_leaves_long_quiet_spells() {
    let mut war = War::new(1939, Post::PlatoonLeader);
    let edge = Battlefield::SIDE / 2.0;
    let (mut west, mut east, mut north, mut south) = (false, false, false, false);
    let (mut last_shell, mut longest_quiet) = (0, 0);
    let mut last = None;
    for _ in 0..10 * 24 * HOUR {
        war.step();
        let newest = war.craters().last().copied();
        if let Some(crater) = newest.filter(|_| newest != last) {
            west |= crater.x < 5.0 - edge;
            east |= crater.x > edge - 5.0;
            north |= crater.z < 5.0 - edge;
            south |= crater.z > edge - 5.0;
            longest_quiet = longest_quiet.max(war.steps() - last_shell);
            last_shell = war.steps();
        }
        last = newest;
    }
    assert!(west && east && north && south);
    assert!(longest_quiet > 5 * HOUR);
}
