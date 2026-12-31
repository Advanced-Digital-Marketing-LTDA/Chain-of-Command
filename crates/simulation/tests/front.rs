use proptest::prelude::*;
use simulation::{
    Alert, Command, Deed, Ending, Fighter, Front, Mood, Place, Role, SectorCommand, Spot, Task,
    Unit, War,
};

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
    let fronts = (0..30).map(Front::new);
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
    let comes_from_elsewhere =
        |role| matches!(role, Role::Soviet(_) | Role::Engineer | Role::Runner);
    let ours = fighters.filter(|man| !comes_from_elsewhere(man.role));
    ours.filter(|man| !man.fallen).count()
}

fn towards(from: Spot, to: Spot) -> Command {
    Command::Walk(Spot::new(to.x - from.x, to.z - from.z))
}

#[test]
fn the_platoon_is_one_of_the_fifty_four_on_the_map() {
    let mut fought = 0;
    for seed in 1..3 {
        let mut front = Front::new(seed);
        let platoons = |front: &Front| {
            let platoons = front.sector().units().iter().flat_map(Unit::platoons);
            let here = platoons.filter(|it| it.place() == front.place());
            here.map(|it| it.men()).collect::<Vec<_>>()
        };
        assert_eq!(platoons(&front), [38]);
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
    assert!(fought > 0, "{fought}");
}

#[test]
fn what_the_platoon_kills_is_gone_from_the_whole_battle() {
    let mut killed = 0;
    for seed in 1..3 {
        let mut front = Front::new(seed);
        play_out(&mut front);
        let here = front.war().battle().soviet_losses();
        assert!(here <= front.sector().soviet_losses());
        killed += here;
    }
    assert!(killed > 50, "{killed}");
}

#[test]
fn the_battle_goes_on_the_next_day_until_a_side_wins() {
    let (mut days, mut stayed) = (0, 0);
    let mut front = Front::new(6);
    assert!(!front.next_day());
    for day in 1..=25 {
        play_out(&mut front);
        let evening = front.clone();
        if !front.next_day() {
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
    assert!(front.winner().is_some());
    assert!(days > 1 && stayed > 0, "{days} {stayed}");
}

#[test]
fn men_who_run_leave_the_line_and_do_not_fight() {
    let mut watched = 0;
    for mut front in once_men_run().take(3) {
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
    assert!(watched > 1, "{watched}");
}

/// Where the platoon's own men of whom this is true are in the list of fighters.
fn who(front: &Front, is_so: impl Fn(&Fighter) -> bool) -> Vec<usize> {
    let fighters = front.war().battle().fighters().iter().enumerate();
    let ours = fighters.filter(|(_, man)| matches!(man.role, Role::Finn(_)) && is_so(man));
    ours.map(|(at, _)| at).collect()
}

/// Men who stopped running within three minutes without falling, and men who were running before.
fn came_back(runs_after_them: bool) -> (usize, usize) {
    let (mut back, mut ran) = (0, 0);
    for mut front in once_men_run().take(3) {
        ran += running(&front).count();
        for _ in 0..3 * MINUTE {
            let runners = who(&front, |man| man.flees && !man.fallen);
            let leader = front.war().battle().leader().spot;
            let goal = running(&front).next().map(|man| man.spot);
            if runs_after_them && let Some(to) = goal {
                front.command(towards(leader, to));
            }
            front.step();
            let fell = front.war().battle().leader().fallen;
            let stays = who(&front, |man| !man.flees && !man.fallen);
            back += runners.iter().filter(|man| stays.contains(man)).count();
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
    assert!(rallied > 1 && rallied > 2 * alone, "{rallied} {alone}");
}

fn distance(a: Place, b: Place) -> f64 {
    f64::from(a.east - b.east).hypot(f64::from(a.north - b.north))
}

/// Everyone in the platoon who hasn't fallen, as they are drawn.
fn drawn(front: &Front) -> Vec<Spot> {
    let fighters = front.war().battle().fighters().iter();
    let men = fighters.filter(|man| !man.fallen && !man.role.eq(&Role::Engineer));
    men.map(|man| front.site().drawn(man.spot)).collect()
}

/// Marches there, or until something stops the platoon.
fn march(front: &mut Front, to: Place) -> bool {
    front.command(Command::March(to));
    play_until(front, |front| front.marches_to().is_none())
}

const REAR: Place = Place {
    east: 2_900,
    north: 3_600,
};

#[test]
fn a_platoon_marches_across_the_map_with_everyone_and_nobody_jumps() {
    let mut front = Front::new(3);
    let start = front.place();
    front.command(Command::March(REAR));
    assert_eq!(front.marches_to(), Some(REAR));
    let mut before = drawn(&front);
    while front.marches_to().is_some() {
        let alerts = front.step();
        let now = drawn(&front);
        if now.len() == before.len() {
            // On skis nobody gets further than a few metres in a second.
            let furthest = now.iter().zip(&before).map(|(a, b)| a.distance(*b));
            assert!(furthest.fold(0.0, f32::max) < 1.0);
        }
        before = now;
        if front.marches_to().is_none() {
            assert_eq!(alerts, [Alert::PlaceReached]);
        }
    }
    assert!(distance(front.leader_place(), REAR) < 10.0);
    for _ in 0..MINUTE {
        front.step();
    }
    assert!(distance(front.place(), REAR) < 40.0);
    let seconds = front.war().steps() as f64 / f64::from(War::STEPS_PER_SECOND);
    let way = distance(start, REAR);
    assert!(
        (way / 2.0..way / 0.8).contains(&seconds),
        "{seconds} for {way}"
    );
    // The platoon in the sector is where the men are.
    let platoon = &front.sector().units()[4].platoons()[0];
    assert_eq!(platoon.place(), front.place());
}

#[test]
fn whoever_leaves_without_an_order_disobeys_and_whoever_comes_back_does_not() {
    let (mut stayed_away, mut came_back) = (0, 0);
    for seed in 1..3 {
        let mut front = Front::new(seed);
        let home = front.place();
        if !march(&mut front, REAR) {
            continue;
        }
        let mut back = front.clone();
        play_out(&mut front);
        if front.war().dispatches().orders().len() == 1 {
            assert_eq!(front.war().ending(), Some(Ending::GivenUp));
            assert_eq!(
                front.war().roll_call().unwrap().deed,
                Deed::DisobeyedInSecret
            );
            stayed_away += 1;
        }
        march(&mut back, home);
        let is_there = |front: &Front| distance(front.place(), home) < 20.0;
        if play_until(&mut back, |front| {
            front.war().steps().is_multiple_of(MINUTE) && is_there(front)
        }) {
            assert_eq!(back.war().ending(), None);
            assert!(!back.war().battle().works().are_missing());
            came_back += 1;
        }
    }
    println!("{stayed_away} {came_back}");
    assert!(came_back > 0);
}

#[test]
fn the_platoon_can_go_for_soviets_who_hold_a_place() {
    let (mut met, mut beaten, mut got_away) = (0, 0, 0);
    for seed in 1..3 {
        let mut front = Front::new(seed);
        front.command(Command::March(Place {
            east: 2_600,
            north: 640,
        }));
        while front.war().ending().is_none() && front.war().steps() < 10 * 60 * MINUTE {
            let alerts = front.step();
            if alerts.contains(&Alert::SovietsAhead) {
                met += 1;
                assert!(front.war().battle().is_attacked());
            }
            beaten += usize::from(alerts.contains(&Alert::AttackBeaten));
            got_away += usize::from(alerts.contains(&Alert::GotAway));
        }
        println!(
            "{seed} {:?} {:?} {}",
            front.war().ending(),
            front.place(),
            alive(&front)
        );
    }
    println!("{met} {beaten} {got_away}");
    assert!(met > 0);
}

/// Where every platoon in the sector is, and how many men it has.
fn everyone(front: &Front) -> Vec<(Place, usize)> {
    let platoons = front.sector().units().iter();
    let platoons = platoons.flat_map(|unit| unit.platoons());
    platoons
        .map(|it| (it.place(), it.men() + it.away()))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 6, ..Default::default() })]

    #[test]
    fn changing_command_changes_nothing_else(
        seed: u64,
        begins_as_general: bool,
        minutes in prop::collection::vec(0u64..200, 1..12),
    ) {
        let mut front = if begins_as_general {
            Front::of_a_general(seed)
        } else {
            Front::new(seed)
        };
        for minutes in minutes {
            for _ in 0..minutes * MINUTE {
                front.step();
            }
            if !front.can_switch() {
                break;
            }
            let was_led = front.is_led();
            let (steps, before) = (front.sector().steps(), everyone(&front));
            let (reports, losses) = (front.war().dispatches().clone(), front.war().battle().losses());
            let relations = *front.war().relations();
            front.switch();
            prop_assert_eq!(front.is_led(), !was_led);
            prop_assert_eq!((front.sector().steps(), front.war().steps()), (steps, steps));
            for (now, before) in everyone(&front).into_iter().zip(before) {
                prop_assert_eq!(now.1, before.1);
                // Whoever has just left a trench isn't in the middle of it any more.
                prop_assert!(distance(now.0, before.0) < 30.0);
            }
            prop_assert_eq!(front.war().dispatches(), &reports);
            prop_assert!(front.war().battle().losses() >= losses);
            prop_assert_eq!(front.war().relations(), &relations);
        }
    }
}

#[test]
fn the_ai_goes_on_with_whatever_post_the_player_leaves() {
    let mut front = Front::new(5);
    front.step();
    front.switch();
    // As the Branch General, the player sends the platoon's company away.
    let to = Place {
        east: 2_900,
        north: 3_600,
    };
    front.command_sector(SectorCommand::Order {
        unit: 4,
        task: Task::Defend(to),
    });
    let start = front.place();
    for _ in 0..4 * 60 * MINUTE {
        front.step();
    }
    front.switch();
    assert!(distance(front.place(), start) > 300.0);
    assert!(distance(front.place(), to) < 600.0);
    assert!(distance(front.leader_place(), front.place()) < 50.0);
    // The player's commands no longer reach the sector, but do reach the platoon.
    let before = front.clone();
    front.command_sector(SectorCommand::Order {
        unit: 4,
        task: Task::Defend(start),
    });
    assert!(front == before);
    assert!(march(&mut front, start));
}

#[test]
fn a_fallen_leader_cannot_lead_the_platoon_again_that_day() {
    let mut fell = 0;
    for seed in 0..30 {
        if fell == 2 {
            break;
        }
        let mut front = Front::new(seed);
        if !play_until(&mut front, |front| front.war().battle().leader().fallen) {
            continue;
        }
        if front.war().ending().is_none() && front.can_switch() {
            front.switch();
            assert!(!front.can_switch());
            fell += 1;
        }
    }
    assert!(fell > 0);
}

#[test]
fn a_general_plays_on_after_midnight_and_can_lead_the_platoon_on_the_next_day() {
    let mut front = Front::of_a_general(2);
    assert!(!front.is_led());
    while !front.sector().is_day_over() {
        front.step();
    }
    assert!(!front.can_switch());
    assert!(front.next_day());
    front.switch();
    assert_eq!(front.war().ending(), None);
    let men = front.sector().units()[4].platoons()[0].men();
    let alive = front.war().battle().finns() - front.war().battle().losses();
    assert_eq!(alive, men);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 5, ..Default::default() })]

    #[test]
    fn running_spreads_from_men_to_squads_to_the_platoon(seed: u64) {
        let mut front = Front::new(seed);
        let running = |front: &Front| -> Vec<usize> {
            let battle = front.war().battle();
            (0..battle.squads()).filter(|squad| battle.is_running(*squad)).collect()
        };
        let mut a_second_ago = running(&front);
        while front.war().ending().is_none() {
            let (just_before, fallen) = (running(&front), front.war().battle().losses());
            front.step();
            // Everyone looks around once a second.
            if !front.war().steps().is_multiple_of(u64::from(War::STEPS_PER_SECOND)) {
                continue;
            }
            let battle = front.war().battle();
            let now = running(&front);
            for squad in &now {
                prop_assert_eq!(battle.mood(*squad), Some(Mood::Breaking));
            }
            // Whoever falls after that can leave most of a squad on the run until the next second.
            let nobody_fell = battle.losses() == fallen;
            let saw_it = |squad: &&usize| nobody_fell || just_before.contains(squad);
            // In the moment when a squad breaks, all of it runs. Men who are calm again can stay later.
            let broken: Vec<&usize> = now.iter().filter(saw_it).collect();
            for squad in broken.iter().filter(|squad| !a_second_ago.contains(squad)) {
                prop_assert_eq!(battle.strength(**squad), 0);
            }
            let most = |squads: usize| squads * 2 > battle.squads();
            if most(broken.len()) && !most(a_second_ago.len()) {
                prop_assert!((0..battle.squads()).all(|squad| battle.strength(squad) == 0));
            }
            a_second_ago = now;
        }
    }
}
