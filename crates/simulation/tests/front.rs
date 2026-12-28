use proptest::prelude::*;
use simulation::{Alert, Command, Deed, Ending, Fighter, Front, Mood, Role, Side, Spot, Unit, War};

const MINUTE: u64 = 60 * War::STEPS_PER_SECOND as u64;
const DAY: u64 = 24 * 60 * MINUTE;

fn play_until(front: &mut Front, mut done: impl FnMut(&Front) -> bool) -> bool {
    while !done(front) {
        if front.war().ending().is_some() {
            return false;
        }
        front.step();
    }
    true
}

fn play_out(front: &mut Front) -> Ending {
    play_until(front, |_| false);
    front.war().ending().unwrap()
}

/// The platoon that attacks come to on the first day, once its first men have run.
fn once_men_run() -> impl Iterator<Item = Front> {
    let fronts = (0..60).map(Front::new);
    fronts.filter_map(|mut front| {
        let ran = |front: &Front| running(front).next().is_some();
        (play_until(&mut front, ran) && !front.war().battle().leader().fallen).then_some(front)
    })
}

fn running(front: &Front) -> impl Iterator<Item = &Fighter> {
    let fighters = front.war().battle().fighters().iter();
    fighters.filter(|man| man.flees && !man.fallen)
}

fn alive(front: &Front) -> usize {
    let fighters = front.war().battle().fighters().iter();
    let ours = fighters.filter(|man| matches!(man.role, Role::Leader | Role::Finn(_)));
    ours.filter(|man| !man.fallen).count()
}

fn towards(from: Spot, to: Spot) -> Command {
    Command::Walk(Spot::new(to.x - from.x, to.z - from.z))
}

#[test]
fn the_platoon_is_one_of_the_eighteen_on_the_map() {
    let mut fought = 0;
    for seed in 0..12 {
        let mut front = Front::new(seed);
        let platoons = |front: &Front| {
            let platoons = front.sector().units().iter().flat_map(Unit::platoons);
            let here = platoons.filter(|it| it.place() == front.place());
            here.map(|it| it.men()).collect::<Vec<_>>()
        };
        assert_eq!(platoons(&front), [40]);
        while front.war().ending().is_none() {
            let steps = front.sector().steps();
            assert_eq!(front.war().steps(), steps);
            assert_eq!(front.war().unix_time(), front.sector().unix_time());
            if steps.is_multiple_of(5 * MINUTE) {
                assert!(platoons(&front).contains(&alive(&front)), "{seed}");
            }
            fought += usize::from(front.step().contains(&Alert::AttackBeaten));
        }
    }
    assert!(fought > 3, "{fought}");
}

#[test]
fn what_the_platoon_kills_is_gone_from_the_whole_battle() {
    let mut killed = 0;
    for seed in 0..12 {
        let mut front = Front::new(seed);
        play_out(&mut front);
        let here = front.war().battle().soviet_losses();
        assert!(here <= front.sector().soviet_losses());
        killed += here;
    }
    assert!(killed > 200, "{killed}");
}

#[test]
fn the_battle_goes_on_the_next_day_until_a_side_wins() {
    let (mut days, mut lost, mut stayed) = (0, 0, 0);
    for seed in 0..8 {
        let mut front = Front::new(seed);
        assert!(!front.next_day());
        for day in 1..=25 {
            play_out(&mut front);
            let evening = front.clone();
            if !front.next_day() {
                assert!(front.winner().is_some());
                lost += usize::from(front.winner() == Some(Side::Soviets));
                break;
            }
            days += 1;
            assert_eq!(front.war().steps(), day * DAY);
            assert_eq!(front.war().ending(), None);
            assert_eq!(front.war().battle().losses(), 0);
            assert!(!front.war().battle().leader().fallen);
            assert!(front.sector().losses() >= evening.sector().losses());
            assert_eq!(front.war().relations().day, day as u32);
            if evening.war().ending() == Some(Ending::Held) && alive(&evening) >= 8 {
                // Whoever held the line is still there, with craters and all.
                assert_eq!(front.place(), evening.place());
                assert_eq!(front.war().craters(), evening.war().craters());
                assert!(alive(&front) >= alive(&evening));
                stayed += 1;
            }
        }
    }
    assert!(
        days > 10 && (1..8).contains(&lost) && stayed > 4,
        "{days} {lost} {stayed}"
    );
}

#[test]
fn men_who_run_leave_the_line_and_do_not_fight() {
    let mut watched = 0;
    for mut front in once_men_run().take(10) {
        let back = |front: &Front| running(front).map(|man| man.spot.z).fold(0.0, f32::max);
        for man in running(&front) {
            assert!(!man.can_fight() && matches!(man.role, Role::Finn(_)));
            assert!(!front.war().battle().keeps_down(man));
        }
        let before = back(&front);
        for _ in 0..5 * War::STEPS_PER_SECOND {
            front.step();
        }
        if running(&front).next().is_some() {
            assert!(back(&front) > before + 5.0);
            watched += 1;
        }
    }
    assert!(watched > 5, "{watched}");
}

/// Men who came back within three minutes, and men who were running before.
fn came_back(runs_after_them: bool) -> (usize, usize) {
    let (mut back, mut ran) = (0, 0);
    for mut front in once_men_run().take(20) {
        ran += running(&front).count();
        for _ in 0..3 * MINUTE {
            let before = running(&front).count();
            let leader = front.war().battle().leader().spot;
            let goal = running(&front).next().map(|man| man.spot);
            if runs_after_them && let Some(to) = goal {
                front.command(towards(leader, to));
            }
            front.step();
            let fell = front.war().battle().leader().fallen;
            back += before.saturating_sub(running(&front).count());
            if fell || front.war().ending().is_some() {
                break;
            }
        }
    }
    (back, ran)
}

#[test]
fn a_platoon_leader_who_goes_after_men_who_run_brings_them_back() {
    let ((rallied, _), (alone, _)) = (came_back(true), came_back(false));
    assert!(rallied > 10 && rallied > 2 * alone, "{rallied} {alone}");
}

#[test]
fn a_leader_whose_men_lose_the_line_loses_standing_but_is_no_offender() {
    let mut lost = 0;
    // The first seed is quick to get there.
    for seed in 46..86 {
        let mut front = Front::new(seed);
        // Someone who watches from far behind lives to answer for it.
        front.command(Command::Walk(Spot::new(0.0, 1.0)));
        let is_far = |front: &Front| front.war().battle().leader().spot.z > 70.0;
        play_until(&mut front, is_far);
        front.command(Command::Walk(Spot::new(0.0, 0.0)));
        play_out(&mut front);
        if front.war().battle().leader().fallen {
            continue;
        }
        let war = front.war();
        let roll_call = war.roll_call().unwrap();
        if roll_call.deed == Deed::MenRan {
            let blame = -10 - 4 * roll_call.ignored_demands.min(3) as i32;
            assert_eq!(war.verdict().unwrap().standing, blame);
            lost += 1;
        }
        if lost == 2 {
            return;
        }
    }
    panic!("the line was lost only {lost} times");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

    #[test]
    fn running_spreads_from_men_to_squads_to_the_platoon(seed: u64) {
        let mut front = Front::new(seed);
        while front.war().ending().is_none() {
            let battle = front.war().battle();
            let were_broken: Vec<bool> = (0..battle.squads()).map(|it| battle.is_running(it)).collect();
            front.step();
            // Everyone looks around once a second.
            if !front.war().steps().is_multiple_of(u64::from(War::STEPS_PER_SECOND)) {
                continue;
            }
            let battle = front.war().battle();
            let squads = 0..battle.squads();
            // Whoever falls after that can leave most of a squad on the run until the next second.
            let broken = |squad: &usize| were_broken.get(*squad) == Some(&true) && battle.is_running(*squad);
            for squad in squads.clone().filter(broken) {
                prop_assert_eq!(battle.strength(squad), 0);
                prop_assert_eq!(battle.mood(squad), Some(Mood::Breaking));
            }
            if squads.clone().filter(broken).count() * 2 > battle.squads() {
                prop_assert!(squads.clone().all(|squad| battle.strength(squad) == 0));
            }
        }
    }
}
