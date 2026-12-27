use proptest::prelude::*;
use simulation::{Alert, Battlefield, Post, War};

const HOUR: u64 = 60 * 60 * War::STEPS_PER_SECOND as u64;
/// 24 barrages of 30 shells, since barrages are at least an hour apart and snow hides craters after a day.
const MOST_CRATERS: usize = 720;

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
        assert!(war.craters().len() <= MOST_CRATERS);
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
        prop_assert!(barrages.len() >= 4);
        for (index, began) in barrages.iter().enumerate() {
            let next = barrages.get(index + 1).copied().unwrap_or(u64::MAX);
            let fell: Vec<u64> = shells.iter().copied().filter(|shell| (*began..next).contains(shell)).collect();
            prop_assert_eq!(fell[0], *began);
            for pair in fell.windows(2) {
                prop_assert!((20..=160).contains(&(pair[1] - pair[0])));
            }
            if next != u64::MAX {
                prop_assert!((12..=30).contains(&fell.len()));
                prop_assert!((HOUR..=6 * HOUR).contains(&(next - fell[fell.len() - 1])));
            }
        }
    }

    #[test]
    fn craters_stay_on_the_battlefield_for_a_day(seed: u64) {
        let mut war = War::new(seed, Post::PlatoonLeader);
        for _ in 0..HOUR {
            war.step();
            if !war.craters().is_empty() {
                break;
            }
        }
        let first = war.craters()[0];
        let edge = Battlefield::SIDE / 2.0;
        for _ in 1..24 * HOUR {
            war.step();
        }
        prop_assert_eq!(war.craters()[0], first);
        for crater in war.craters() {
            prop_assert!(crater.x.abs() <= edge && crater.z.abs() <= edge);
            prop_assert!((1.0..=2.5).contains(&crater.radius));
        }
        war.step();
        prop_assert!(war.craters().iter().all(|crater| *crater != first));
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
        assert!(war.craters().len() <= MOST_CRATERS);
        last = newest;
    }
    assert!(west && east && north && south);
    assert!(longest_quiet > 5 * HOUR);
}
