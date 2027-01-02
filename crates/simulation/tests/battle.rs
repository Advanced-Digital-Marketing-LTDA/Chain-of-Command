use proptest::prelude::*;
use simulation::{Alert, Battle, Command, Ending, Fighter, Post, Role, Spot, War, Weapon};

const MINUTE: u64 = 60 * War::STEPS_PER_SECOND as u64;

fn leader_war(seed: u64) -> War {
    War::new(seed, Post::PlatoonLeader)
}

fn play(war: &mut War, steps: u64) -> Vec<(u64, Alert)> {
    let mut alerts = Vec::new();
    for _ in 0..steps {
        alerts.extend(war.step().into_iter().map(|alert| (war.steps(), alert)));
    }
    alerts
}

/// Plays until this happens, for at most three hours.
fn play_until(war: &mut War, wanted: Alert) {
    for _ in 0..180 * MINUTE {
        if war.step().contains(&wanted) {
            return;
        }
    }
    panic!("no {wanted:?}");
}

fn standing(battle: &Battle, test: impl Fn(Role) -> bool) -> Vec<Fighter> {
    let fighters = battle.fighters().iter().copied();
    fighters
        .filter(|fighter| !fighter.fallen && test(fighter.role))
        .collect()
}

fn is_soviet(role: Role) -> bool {
    matches!(role, Role::Soviet(_))
}

/// The middle of a squad's line.
/// The middle of a squad's places. Whoever helps the machine gunner stands beside him instead of at his own
/// place, so he and his opposite in the line don't count.
fn middle(war: &War, squad: usize) -> Spot {
    let men = standing(war.battle(), |role| role == Role::Finn(squad));
    let pairs = men.iter().zip(men.iter().rev());
    let at_their_places: Vec<_> = pairs
        .filter(|(one, other)| !one.assists && !other.assists)
        .map(|(one, _)| one.spot)
        .collect();
    assert!(at_their_places.len() + 2 >= men.len());
    let total = at_their_places.len() as f32;
    Spot::new(
        at_their_places.iter().map(|spot| spot.x).sum::<f32>() / total,
        at_their_places.iter().map(|spot| spot.z).sum::<f32>() / total,
    )
}

#[test]
fn the_platoon_starts_whole_and_just_inside_its_trees() {
    let war = leader_war(1);
    let battle = war.battle();
    assert_eq!(battle.squads(), 4);
    let strengths = [0, 1, 2, 3].map(|squad| battle.strength(squad));
    assert_eq!(strengths, [7, 10, 7, 10]);
    assert_eq!(
        (battle.holding(), battle.losses(), battle.soviet_losses()),
        (38, 0, 0)
    );
    assert_eq!(battle.leader().role, Role::Leader);
    for fighter in battle.fighters() {
        assert!((27.0..=33.0).contains(&fighter.spot.z));
    }
    for (squad, x) in [(0, -40.5), (1, -13.5), (2, 13.5), (3, 40.5)] {
        assert!((middle(&war, squad).x - x).abs() < 0.01);
        let men = standing(battle, |role| role == Role::Finn(squad));
        let wide = (men.len() - 1) as f32 * 2.6;
        assert!((men[men.len() - 1].spot.x - men[0].spot.x - wide).abs() < 0.01);
        // Every other man stands a little further back from the field.
        assert!((men[1].spot.z - men[0].spot.z - 1.5).abs() < 0.01);
    }
}

#[test]
fn the_leader_runs_where_told_and_stops_at_the_edge() {
    let mut war = leader_war(1);
    let start = war.battle().leader().spot;
    war.command(Command::Walk(Spot::new(3.0, 0.0)));
    play(&mut war, 40);
    let leader = *war.battle().leader();
    // They need a moment to get going.
    let ran = leader.spot.x - start.x;
    assert!(
        (5.0..7.0).contains(&ran) && leader.spot.z == start.z,
        "{ran}"
    );
    let halfway = leader.drawn_at(0.5);
    assert!((leader.spot.x - halfway.x - 0.0875).abs() < 0.001);
    war.command(Command::Walk(Spot::new(0.0, 0.0)));
    play(&mut war, 40);
    let stands = war.battle().leader().spot;
    assert!(stands.distance(leader.spot) < 1.0);
    play(&mut war, 40);
    assert_eq!(war.battle().leader().spot, stands);
    war.command(Command::Walk(Spot::new(0.0, 1.0)));
    play(&mut war, MINUTE);
    assert_eq!(war.battle().leader().spot.z, 97.0);
}

/// Which way someone with this heading faces.
fn facing(heading: f32) -> Spot {
    Spot::new(-heading.sin(), -heading.cos())
}

#[test]
fn everyone_faces_where_they_go_and_what_they_shoot_at() {
    let mut war = leader_war(1);
    for (x, z) in [
        (1.0, 0.0),
        (0.0, 1.0),
        (-0.6, -0.8),
        (-1.0, 0.0),
        (0.8, -0.6),
    ] {
        let way = Spot::new(x, z);
        war.command(Command::Walk(way));
        // Long enough to climb out of the trench.
        play(&mut war, 60);
        assert!(facing(war.battle().leader().heading).distance(way) < 0.001);
    }
    war.command(Command::Walk(Spot::new(0.0, 0.0)));
    let leader = war.battle().leader().spot;
    war.command(Command::Shoot(Spot::new(leader.x + 3.0, leader.z + 4.0)));
    assert!(facing(war.battle().leader().heading).distance(Spot::new(0.6, 0.8)) < 0.001);

    play_until(&mut war, Alert::AttackBegan);
    let mut checked = 0;
    for _ in 0..90 * 20 {
        let before = war.battle().shots().len();
        war.step();
        let shots = war.battle().shots();
        for shot in &shots[before.min(shots.len())..] {
            let length = shot.from.distance(shot.to);
            let way = Spot::new(
                (shot.to.x - shot.from.x) / length,
                (shot.to.z - shot.from.z) / length,
            );
            // Someone may have fallen right where he stands.
            let men = war.battle().fighters().iter();
            let there: Vec<_> = men.filter(|man| man.spot == shot.from).collect();
            if !there.is_empty() {
                let faces = |man: &&Fighter| facing(man.heading).distance(way) < 0.001;
                assert!(there.iter().any(faces), "{there:?} {shot:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 20, "{checked}");
}

#[test]
fn squads_go_where_they_are_sent_and_come_when_called() {
    let mut war = leader_war(1);
    war.command(Command::SendSquad(0, Spot::new(-30.0, 50.0)));
    play(&mut war, MINUTE);
    let sent = middle(&war, 0);
    assert!((sent.x + 30.0).abs() < 0.1 && (50.0..52.0).contains(&sent.z));
    assert!((middle(&war, 1).z - 27.7).abs() < 0.1);

    war.command(Command::Walk(Spot::new(0.0, 1.0)));
    war.command(Command::CallSquad(2));
    play(&mut war, 10 * 20);
    war.command(Command::Walk(Spot::new(0.0, 0.0)));
    play(&mut war, 2 * MINUTE);
    let leader = war.battle().leader().spot;
    let called = middle(&war, 2);
    assert!((called.x - leader.x).abs() < 0.1);
    assert!((leader.z + 2.0..leader.z + 5.0).contains(&called.z));

    // There is no fifth squad until the reserve comes.
    war.command(Command::SendSquad(4, Spot::new(0.0, 0.0)));
    war.command(Command::CallSquad(4));
    assert_eq!(war.battle().squads(), 4);
}

#[test]
fn the_leader_fires_where_told_and_must_reload() {
    proptest!(ProptestConfig { cases: 16, ..Default::default() }, |(
        seed in 0..1_000_u64,
        heading in 0.0..std::f32::consts::TAU,
        metres in 5.0..60.0_f32,
    )| {
        let mut war = leader_war(seed);
        let leader = war.battle().leader().spot;
        let way = facing(heading);
        let aim = Spot::new(leader.x + way.x * metres, leader.z + way.z * metres);
        war.command(Command::Shoot(aim));
        prop_assert_eq!(war.battle().bullets_in_the_air(), 1);
        prop_assert_eq!(war.battle().shots().last().unwrap().to, aim);
        // Still reloading.
        war.command(Command::Shoot(leader));
        prop_assert_eq!(war.battle().bullets_in_the_air(), 1);
        prop_assert_eq!(war.battle().shots().last().unwrap().to, aim);
    });
}

#[test]
fn the_leader_hits_the_soviet_he_aims_at_and_nobody_when_he_aims_beside_him() {
    // Further than any aim goes astray, and closer than the next squad.
    const BESIDE: f32 = 15.0;
    let (mut at_him, mut beside, mut shots) = (0, 0, 0);
    for seed in 0..30 {
        let mut war = leader_war(seed);
        play_until(&mut war, Alert::AttackBegan);
        play(&mut war, 75 * 20);
        if war.battle().leader().fallen {
            continue;
        }
        let leader = war.battle().leader().spot;
        let soviets = standing(war.battle(), is_soviet);
        let away = |man: &Fighter| man.spot.distance(leader);
        let nearest = soviets
            .iter()
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .unwrap();
        let is_there = |spot: Spot| soviets.iter().any(|man| man.spot.distance(spot) < 3.0);
        let free = [-BESIDE, BESIDE].map(|aside| Spot::new(nearest.spot.x + aside, nearest.spot.z));
        let Some(free) = free.into_iter().find(|spot| !is_there(*spot)) else {
            continue;
        };
        // Who is hit in the first moment after the shot, which is too short for much else to happen.
        let hurt = |aim: Option<Spot>| {
            let mut war = war.clone();
            if let Some(aim) = aim {
                war.command(Command::Shoot(aim));
            }
            play(&mut war, 8);
            let now = war.battle().fighters().iter();
            let hurt = now.filter(|man| {
                is_soviet(man.role) && (man.fallen || man.wounds.leg || man.wounds.arm)
            });
            hurt.count() as i32
        };
        let without = hurt(None);
        at_him += hurt(Some(nearest.spot)) - without;
        beside += hurt(Some(free)) - without;
        shots += 1;
    }
    assert!(shots >= 15, "{shots}");
    assert!(
        at_him > 0 && at_him > beside,
        "{at_him} {beside} of {shots}"
    );
}

#[test]
fn a_fallen_leader_no_longer_acts() {
    let mut fell = 0;
    for seed in 0..12 {
        let mut war = leader_war(seed);
        war.command(Command::Walk(Spot::new(0.0, -1.0)));
        let mut alerts = Vec::new();
        for _ in 0..120 * MINUTE {
            alerts.extend(war.step());
            if war.battle().leader().fallen {
                break;
            }
        }
        if alerts.contains(&Alert::LeaderFell) {
            fell += 1;
            let before = war.clone();
            war.command(Command::Walk(Spot::new(1.0, 0.0)));
            war.command(Command::SendSquad(0, Spot::new(0.0, 0.0)));
            assert_eq!(war, before);
            let place = war.battle().leader().spot;
            play(&mut war, MINUTE);
            assert_eq!(war.battle().leader().spot, place);
        }
        assert_eq!(
            war.battle().leader().fallen,
            alerts.contains(&Alert::LeaderFell)
        );
    }
    assert!(fell >= 6, "{fell}");
}

#[test]
fn an_undefended_line_is_given_up_and_an_absent_platoon_is_unhurt() {
    let mut war = leader_war(3);
    war.command(Command::Walk(Spot::new(0.0, 1.0)));
    for squad in 0..4 {
        war.command(Command::SendSquad(squad, Spot::new(0.0, 95.0)));
    }
    let alerts = play(&mut war, 6 * 60 * MINUTE);
    assert_eq!(war.ending(), Some(Ending::GivenUp));
    let (ended, last) = alerts
        .iter()
        .rev()
        .find(|(_, alert)| *alert == Alert::BattleOver)
        .unwrap();
    assert_eq!(*last, Alert::BattleOver);
    assert!(*ended < 3 * 60 * MINUTE);
    // Those who got past are gone from the Battlefield. The rest of the only attack is still there.
    let begun = alerts
        .iter()
        .filter(|(_, alert)| *alert == Alert::AttackBegan);
    assert_eq!(begun.count(), 1);
    let soviets = war
        .battle()
        .fighters()
        .iter()
        .filter(|man| is_soviet(man.role));
    let past = 50 - soviets.count();
    assert!((15..=25).contains(&past), "{past}");
}

#[test]
fn a_shell_can_kill_the_leader_which_is_told_once() {
    let mut killed = 0;
    for seed in 0..30 {
        let mut war = leader_war(seed);
        let mut told = 0;
        for _ in 0..20 * MINUTE {
            told += usize::from(war.step().contains(&Alert::LeaderFell));
            // The leader runs to wherever the last shell fell, because the next ones fall there too.
            if let Some(crater) = war.craters().last() {
                let at = war.battle().leader().spot;
                let way = Spot::new(crater.x - at.x, crater.z - at.z);
                war.command(Command::Walk(way));
            }
        }
        assert_eq!(told, usize::from(war.battle().leader().fallen));
        killed += told;
    }
    assert!(killed > 0);
}

#[test]
fn every_shot_shows_for_four_steps() {
    let mut war = leader_war(1);
    play(&mut war, 10);
    war.command(Command::Shoot(Spot::new(0.0, 0.0)));
    for _ in 0..3 {
        war.step();
        assert_eq!(war.battle().shots().len(), 1);
    }
    war.step();
    assert!(war.battle().shots().is_empty());
}

#[test]
fn attackers_take_turns_running_and_shooting() {
    let mut war = leader_war(1);
    play_until(&mut war, Alert::AttackBegan);
    let (mut checked, mut shares) = (0, 0.0);
    for _ in 0..3 * MINUTE {
        war.step();
        let close: Vec<_> = standing(war.battle(), is_soviet)
            .into_iter()
            .filter(|soviet| soviet.spot.z > -40.0)
            .collect();
        if close.len() >= 35 {
            let running = close.iter().filter(|man| man.spot != man.was).count();
            let share = running as f32 / close.len() as f32;
            shares += share;
            checked += 1;
        }
    }
    assert!(checked > 100, "{checked}");
    let share = shares / checked as f32;
    assert!((0.3..=0.7).contains(&share), "{share}");
}

#[test]
fn a_line_left_after_the_last_attack_is_given_up_at_dark() {
    let mut war = (0..30)
        .find_map(|seed| {
            let mut war = leader_war(seed);
            let mut beaten = 0;
            while war.ending().is_none() && beaten < 3 {
                beaten += usize::from(war.step().contains(&Alert::AttackBeaten));
            }
            (beaten == 3 && !war.battle().leader().fallen).then_some(war)
        })
        .unwrap();
    war.command(Command::Walk(Spot::new(0.0, 1.0)));
    for squad in 0..war.battle().squads() {
        war.command(Command::SendSquad(squad, Spot::new(0.0, 95.0)));
    }
    let left = 6 * 60 * MINUTE - war.steps();
    play(&mut war, left);
    assert_eq!(war.battle().holding(), 0);
    assert_eq!(war.ending(), Some(Ending::GivenUp));
}

#[test]
fn a_lost_line_was_left_only_if_the_living_had_gone() {
    let (mut all_fell, mut still_there, mut gone) = (0, 0, 0);
    let days = (0..45).map(|seed| (seed, seed % 3));
    for (seed, kind) in days {
        let mut war = leader_war(seed);
        // Squads in the open are wiped out.
        if kind > 0 {
            for squad in 0..4 {
                let x = (squad as f32 - 1.5) * 15.0;
                war.command(Command::SendSquad(squad, Spot::new(x, -20.0)));
            }
        }
        // A leader who stands far to the side is not in anyone's way.
        if kind == 2 {
            war.command(Command::Walk(Spot::new(1.0, 0.0)));
        }
        while war.ending().is_none() {
            war.step();
        }
        let battle = war.battle();
        if war.steps() == 6 * 60 * MINUTE {
            continue;
        }
        let nobody_left = !battle
            .fighters()
            .iter()
            .any(|man| man.can_fight() && !is_soviet(man.role));
        let expected = if nobody_left {
            all_fell += 1;
            Ending::Overrun
        } else if battle.holding() > 0 {
            still_there += 1;
            Ending::Overrun
        } else {
            gone += 1;
            Ending::GivenUp
        };
        assert_eq!(war.ending(), Some(expected));
    }
    assert!(
        all_fell > 0 && still_there > 0 && gone > 0,
        "{all_fell} {still_there} {gone}"
    );
}

/// How many of these battles end with the line held, and the Finnish losses in all of them.
fn held(seeds: std::ops::Range<u64>, prepare: impl Fn(&mut War) + Sync) -> (usize, usize) {
    let results = std::thread::scope(|scope| {
        let battles: Vec<_> = seeds
            .map(|seed| {
                let prepare = &prepare;
                scope.spawn(move || {
                    let mut war = leader_war(seed);
                    prepare(&mut war);
                    for _ in 0..=6 * 60 * MINUTE {
                        if war.ending().is_some() {
                            break;
                        }
                        war.step();
                    }
                    (war.ending() == Some(Ending::Held), war.battle().losses())
                })
            })
            .collect();
        battles
            .into_iter()
            .map(|battle| battle.join().unwrap())
            .collect::<Vec<_>>()
    });
    let won = results.iter().filter(|(held, _)| *held).count();
    (won, results.iter().map(|(_, losses)| losses).sum())
}

#[test]
fn the_line_can_be_held_or_lost_and_trees_protect_whoever_holds_it() {
    let (in_the_trees, losses) = held(0..30, |_| {});
    assert!((4..=24).contains(&in_the_trees), "{in_the_trees} of 30");
    assert!((450..=1_050).contains(&losses), "{losses}");
    let (in_the_open, _) = held(0..30, |war| {
        for squad in 0..4 {
            let x = (squad as f32 - 1.5) * 27.0;
            war.command(Command::SendSquad(squad, Spot::new(x, 18.0)));
        }
    });
    assert!(
        in_the_open + 2 < in_the_trees,
        "{in_the_open} and {in_the_trees}"
    );
}

/// Fifty Soviets appear at the far edge. On that step they already go a little, and someone may be hit.
fn check_new_wave(battle: &Battle, wave: usize) {
    let in_wave = |man: &&Fighter| man.role == Role::Soviet(wave);
    assert_eq!(battle.fighters().iter().filter(in_wave).count(), 50);
    for soviet in standing(battle, is_soviet) {
        // They have already taken a step from where they appeared.
        assert!(soviet.was.z < -70.0 && soviet.was.x.abs() <= 50.0);
    }
}

/// Everyone stays on the field, moves at a human pace, and stays down once fallen.
fn check_step(battle: &Battle, fallen_before: &[bool]) {
    for (index, man) in battle.fighters().iter().enumerate() {
        assert!(man.spot.x.abs() <= 97.0 && man.spot.z.abs() <= 97.0);
        // Finns keep their place in the list, so none of them gets up again.
        assert!(index >= 38 || man.fallen || !fallen_before[index]);
        let step = man.spot.distance(man.was);
        // Runners are the fastest. Men who go after a tank run, and so do Soviets who are close enough to storm the trench.
        let close = |finn: &Fighter| !is_soviet(finn.role) && finn.was.distance(man.was) <= 31.0;
        let fastest = if man.is_a_runner() {
            3.5
        } else if !is_soviet(man.role) {
            3.0
        } else if battle.fighters().iter().any(close) {
            2.5
        } else {
            // They come forward at 1.4, and are faster while they go a little to the side.
            1.4 * 1.35
        };
        assert!(step <= fastest / 20.0 + 0.001);
    }
    // Only someone who fell on this very step has moved. Attackers who go home leave the list, so
    // these are counted, not compared one by one.
    let men = battle.fighters().iter().filter(|man| man.fallen);
    let moved = men.clone().filter(|man| man.spot != man.was).count();
    let just_fell = men.count() - fallen_before.iter().filter(|fallen| **fallen).count();
    assert!(moved <= just_fell);
    for shot in battle.shots() {
        // A cannon reaches the whole battlefield, and a shell can fall past whoever it is meant for.
        let furthest = match shot.weapon {
            Weapon::Cannon => 300.0,
            // A poor soldier opens fire before a shot can hit.
            Weapon::Rifle => 149.0,
            _ => 112.0,
        };
        assert!(shot.from.distance(shot.to) <= furthest);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 6, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn the_battle_follows_its_rules(seed: u64) {
        let mut war = leader_war(seed);
        let mut attacks = Vec::new();
        let mut beaten = 0;
        for _ in 0..6 * 60 * MINUTE {
            let fallen: Vec<bool> = war.battle().fighters().iter().map(|man| man.fallen).collect();
            let alerts = war.step();
            let battle = war.battle();
            if alerts.contains(&Alert::AttackBegan) {
                attacks.push(war.steps());
                check_new_wave(battle, attacks.len() - 1);
            }
            if alerts.contains(&Alert::AttackBeaten) {
                beaten += 1;
                prop_assert!(standing(battle, is_soviet).is_empty());
            }
            check_step(battle, &fallen);
            if war.ending().is_some() {
                break;
            }
        }
        prop_assert!(war.ending().is_some());
        prop_assert!((20 * MINUTE..=40 * MINUTE).contains(&attacks[0]));
        for pair in attacks.windows(2) {
            prop_assert!((60 * MINUTE..=100 * MINUTE).contains(&(pair[1] - pair[0])));
        }
        if war.ending() == Some(Ending::Held) {
            prop_assert_eq!((attacks.len(), beaten), (3, 3));
            prop_assert_eq!(war.steps(), 6 * 60 * MINUTE);
            prop_assert!(war.battle().holding() > 0);
            prop_assert!(war.battle().soviet_losses() >= 90);
        }
        // Once it is over, nothing more happens to anyone.
        let over = war.battle().clone();
        for _ in 0..2 * MINUTE {
            war.step();
            war.command(Command::SendSquad(0, Spot::new(0.0, 0.0)));
        }
        prop_assert_eq!(war.battle(), &over);
    }
}
