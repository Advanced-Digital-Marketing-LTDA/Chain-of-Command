mod common;

use common::*;
use simulation::{
    Alert, Battle, Claim, Command, Cover, Ending, Fighter, Role, Spot, Tank, TankState, War, Works,
};

fn men_of(war: &War, squad: usize) -> Vec<Fighter> {
    let fighters = war.battle().fighters().iter().copied();
    fighters
        .filter(|man| man.role == Role::Finn(squad) && man.can_fight())
        .collect()
}

/// The first attack of some days, on the step it begins and with the Platoon Leader standing.
fn first_attacks(wars: usize) -> impl Iterator<Item = War> {
    let first = |seed| {
        let mut war = leader(seed);
        into_the_bunker(&mut war);
        let began = play_until(&mut war, Alert::AttackBegan);
        (began && !war.battle().leader().fallen).then_some(war)
    };
    seeds().filter_map(first).take(wars)
}

#[test]
fn cover_depends_on_what_stands_there() {
    let war = leader(1);
    let works = war.battle().works();
    let cover = |x, z| works.cover_at(Spot::new(x, z));
    assert_eq!(cover(0.0, 0.0), Cover::None);
    assert_eq!(cover(0.0, 25.0), Cover::Trees);
    for z in [26.0, 29.5] {
        assert_eq!(cover(0.0, z), Cover::Trench);
        assert_eq!(cover(58.0, z), Cover::Trench);
        assert_eq!(cover(-59.0, z), Cover::Trees);
    }
    assert_eq!(cover(0.0, 30.0), Cover::Trees);
    for x in [-36.0, 36.0] {
        assert_eq!(cover(x + 2.0, 27.0), Cover::Bunker);
        assert_eq!(cover(x + 3.0, 27.0), Cover::Trench);
    }
    let [front, rear] = Works::trench();
    assert_eq!(
        (front, rear),
        (Spot::new(-58.0, 26.0), Spot::new(58.0, 29.5))
    );
    let [front, rear] = Works::barbed_wire();
    assert_eq!((front, rear), (Spot::new(-58.0, 6.0), Spot::new(58.0, 8.0)));
}

#[test]
fn each_attack_brings_its_tanks() {
    let mut checked = 0;
    for seed in 0..8 {
        let mut war = leader(seed);
        for tanks in [1, 3, 5] {
            if !play_until(&mut war, Alert::AttackBegan) {
                break;
            }
            assert_eq!(war.battle().tanks().len(), tanks);
            let new = war.battle().tanks().last().unwrap();
            assert!(new.spot.z < -96.0 && new.spot.x.abs() <= 45.0);
            assert!((new.heading - std::f32::consts::PI).abs() < 0.001);
            checked += 1;
        }
    }
    assert!(checked >= 12, "{checked}");
}

/// Steps until the first tank crosses the line, or nothing if it doesn't within ten minutes.
fn crosses_after(mut war: War) -> Option<u64> {
    let began = war.steps();
    let crossed = play_while(&mut war, |war| {
        let tank = &war.battle().tanks()[0];
        tank.spot.z < 27.0 && tank.runs() && war.steps() < began + 10 * MINUTE
    });
    let tank = war.battle().tanks()[0];
    (crossed && tank.spot.z >= 27.0).then(|| war.steps() - began)
}

#[test]
fn tanks_drive_past_a_silent_line_and_wait_for_their_infantry_under_fire() {
    let (mut past, mut waited, mut never_waited) = (0, 0, 0);
    for war in first_attacks(30) {
        let mut silent = war.clone();
        keep_down(&mut silent, true);
        if let Some(steps) = crosses_after(silent) {
            // 124 metres at 3 metres a second.
            assert!((820..=835).contains(&steps), "{steps}");
            past += 1;
        }
        let firing = crosses_after(war);
        if firing.is_none_or(|steps| steps > 1_000) {
            waited += 1;
        } else {
            never_waited += 1;
        }
    }
    assert!(past > never_waited, "{past} {never_waited}");
    assert!(waited >= 3 * never_waited, "{waited} {never_waited}");
}

#[test]
fn squads_that_keep_down_hold_their_fire() {
    let mut quiet = 0;
    for mut war in first_attacks(24) {
        keep_down(&mut war, true);
        assert!((0..war.battle().squads()).all(|squad| war.battle().is_down(squad)));
        let before = war.battle().soviet_losses();
        // Whoever comes closer than this has found them, and they defend themselves.
        let mut are_found = false;
        for _ in 0..MINUTE {
            war.step();
            let men = war.battle().fighters();
            let standing = |man: &&Fighter| !man.fallen;
            let ours = men
                .iter()
                .filter(standing)
                .filter(|man| !man.role.is_soviet());
            let theirs = men
                .iter()
                .filter(standing)
                .filter(|man| man.role.is_soviet());
            are_found |= theirs.clone().any(|soviet| {
                let mut ours = ours.clone();
                ours.any(|man| man.spot.distance(soviet.spot) <= 25.0)
            });
        }
        // A shell can kill the leader, and then the squads decide for themselves.
        if war.battle().leader().fallen || are_found {
            continue;
        }
        quiet += 1;
        assert_eq!(war.battle().soviet_losses(), before);
        keep_down(&mut war, false);
        play(&mut war, 2 * MINUTE);
        assert!(war.battle().soviet_losses() > before);
        // There is no squad 9.
        let same = war.clone();
        war.command(Command::KeepDown(9, true));
        assert_eq!(war, same);
    }
    assert!(quiet >= 6, "{quiet}");
}

/// Whether the Platoon Leader gets through the first minutes of these attacks on open ground.
fn leader_survives(squads_down: usize, shoots: bool) -> usize {
    let through = |mut war: War| {
        for squad in 0..squads_down {
            war.command(Command::KeepDown(squad, true));
        }
        for _ in 0..90 {
            if shoots {
                war.command(Command::Shoot(Spot::new(0.0, -20.0)));
            }
            play(&mut war, 20);
        }
        !war.battle().leader().fallen
    };
    first_attacks(30)
        .map(through)
        .filter(|through| *through)
        .count()
}

#[test]
fn the_leader_keeps_down_with_the_squads_unless_they_shoot() {
    let hidden = leader_survives(4, false);
    assert!(hidden >= 27, "{hidden}");
    for (squads_down, shoots) in [(3, false), (4, true)] {
        let seen = leader_survives(squads_down, shoots);
        assert!(seen + 4 <= hidden, "{seen} {hidden} {squads_down}");
    }
}

#[test]
fn attackers_only_go_through_gaps_in_the_barbed_wire() {
    let mut through_gaps = 0;
    for mut war in first_attacks(36) {
        for _ in 0..6 * MINUTE {
            war.step();
            let gaps = war.battle().works().gaps();
            for man in soviets(&war) {
                let step = man.spot.distance(man.was);
                let inside = (6.0..=8.0).contains(&man.was.z) && man.was.x.abs() <= 58.0;
                if !inside || step == 0.0 || man.spot.z < man.was.z {
                    continue;
                }
                let gap = gaps
                    .iter()
                    .any(|gap| (gap - man.was.x).abs() <= Works::GAP_WIDTH / 2.0 + 0.1);
                let limps = if man.wounds.leg { 0.5 } else { 1.0 };
                assert!(gap && step > 0.069 * limps, "{step} {man:?} {gaps:?}");
                through_gaps += 1;
            }
        }
        let crossed = war.battle().tanks().iter().any(|tank| tank.spot.z > 8.0);
        assert!(!crossed || !war.battle().works().gaps().is_empty());
    }
    assert!(through_gaps > 100, "{through_gaps}");
}

#[test]
fn attackers_near_a_gap_head_for_it() {
    let (mut steered, mut elsewhere) = (0, 0);
    for mut war in first_attacks(36) {
        keep_down(&mut war, true);
        for _ in 0..3 * MINUTE {
            war.step();
            let [gap] = *war.battle().works().gaps() else {
                continue;
            };
            for man in soviets(&war) {
                let sideways = (gap - man.was.x).abs();
                if man.spot.z <= man.was.z || !(-24.0..=5.0).contains(&man.was.z) {
                    continue;
                }
                if sideways > 3.0 {
                    let is_closer = (gap - man.spot.x).abs() < sideways;
                    steered += usize::from(is_closer);
                    // A few go to cut the wire in another place.
                    elsewhere += usize::from(!is_closer);
                }
            }
        }
    }
    assert!(
        steered > 500 && elsewhere * 4 < steered,
        "{steered} {elsewhere}"
    );
}

/// First attacks in which a tank is behind the line, with the platoon keeping down.
fn tanks_behind_the_line(wars: usize) -> impl Iterator<Item = War> {
    first_attacks(200)
        .filter_map(|mut war| {
            keep_down(&mut war, true);
            let arrived = play_while(&mut war, |war| {
                war.battle().tanks()[0].runs() && war.battle().tanks()[0].spot.z < 35.0
            });
            let usable = arrived && war.battle().tanks()[0].runs() && !war.battle().leader().fallen;
            usable.then_some(war)
        })
        .take(wars)
}

#[test]
fn two_men_of_a_squad_go_after_a_tank_when_told() {
    let (mut destroyed, mut tried) = (0, 0);
    for mut war in tanks_behind_the_line(60) {
        let carried = |war: &War| men_of(war, 1).iter().map(|man| man.charges).sum::<u32>();
        let before = carried(&war);
        for _ in 0..3 {
            war.command(Command::HuntTank(1));
        }
        war.command(Command::HuntTank(9));
        play(&mut war, 20);
        let fast = men_of(&war, 1)
            .iter()
            .filter(|man| man.spot.distance(man.was) > 0.1)
            .count();
        let tank = war.battle().tanks()[0];
        let close = |man: &Fighter| man.spot.distance(tank.spot) < 7.5;
        // They wait with their squad for a tank further away than this.
        let far = |man: &Fighter| man.spot.distance(tank.spot) > 43.0;
        let limps = men_of(&war, 1).iter().any(|man| man.wounds.leg);
        if !men_of(&war, 1).iter().any(close) && men_of(&war, 1).len() == 10 && !limps {
            let near = men_of(&war, 1).iter().filter(|man| !far(man)).count();
            assert!(fast <= 2 && (fast == 2 || near < 2), "{fast} {near}");
        }
        play(&mut war, MINUTE);
        tried += 1;
        if war.battle().tanks_destroyed() > 0 {
            destroyed += 1;
            assert!(carried(&war) < before);
        }
    }
    assert!(
        tried >= 15 && destroyed * 5 >= tried,
        "{destroyed} of {tried}"
    );
}

#[test]
fn nobody_hunts_when_there_is_no_tank() {
    let mut war = leader(1);
    let before = war.clone();
    war.command(Command::HuntTank(0));
    assert_eq!(war, before);
}

#[test]
fn the_leader_throws_charges_by_hand_and_runs_out() {
    let (mut destroyed, mut thrown) = (0, 0);
    for mut war in first_attacks(120) {
        keep_down(&mut war, true);
        assert_eq!(war.battle().leader().charges, 3);
        // Too far away to throw anything, so this is an ordinary shot.
        let far = war.battle().tanks()[0].spot;
        war.command(Command::Shoot(far));
        assert_eq!(war.battle().leader().charges, 3);
        for _ in 0..3 * MINUTE {
            let (leader, tank) = (*war.battle().leader(), war.battle().tanks()[0]);
            if leader.fallen || !tank.runs() {
                break;
            }
            let way = Spot::new(tank.spot.x - leader.spot.x, 0.0);
            war.command(Command::Walk(way));
            if leader.spot.distance(tank.spot) <= 6.0 {
                let before = leader.charges;
                war.command(Command::Shoot(tank.spot));
                let after = war.battle().leader().charges;
                assert!(after == before || after + 1 == before);
                thrown += before - after;
                destroyed += usize::from(before > after && war.battle().tanks_destroyed() == 1);
            }
            war.step();
        }
    }
    assert!(thrown >= 40, "{thrown}");
    let share = destroyed as f32 / thrown as f32;
    assert!((0.25..=0.6).contains(&share), "{destroyed} of {thrown}");
}

#[test]
fn a_destroyed_tank_stays_where_it_is_and_is_told_once() {
    let mut seen = 0;
    for seed in 0..12 {
        let mut war = general(seed);
        let mut wrecks: Vec<Tank> = Vec::new();
        let mut player = leader(seed);
        let mut told = 0;
        while player.ending().is_none() {
            let alerts = player.step();
            told += alerts
                .iter()
                .filter(|alert| **alert == Alert::TankDestroyed)
                .count();
            assert_eq!(told, player.battle().tanks_destroyed());
        }
        while war.ending().is_none() {
            war.step();
            let destroyed = |tank: &&Tank| tank.state == TankState::Destroyed;
            let now: Vec<Tank> = war
                .battle()
                .tanks()
                .iter()
                .filter(destroyed)
                .copied()
                .collect();
            for wreck in &wrecks {
                assert!(
                    now.iter()
                        .any(|tank| tank.spot == wreck.spot && !tank.runs())
                );
            }
            wrecks = now;
        }
        assert_eq!(wrecks.len(), war.battle().tanks_destroyed());
        seen += wrecks.len();
    }
    assert!(seen > 10, "{seen}");
}

#[test]
fn a_cannon_destroys_a_bunker_that_has_fired() {
    let mut lost = 0;
    for seed in 0..16 {
        let mut war = leader(seed);
        let mut told = 0;
        while war.ending().is_none() {
            let alerts = war.step();
            told += alerts
                .iter()
                .filter(|alert| **alert == Alert::BunkerLost)
                .count();
            let bunkers = war.battle().works().bunkers();
            let destroyed = bunkers.iter().filter(|bunker| bunker.destroyed);
            assert_eq!(told, destroyed.clone().count());
            for bunker in destroyed {
                assert_eq!(war.battle().works().cover_at(bunker.spot), Cover::Trench);
            }
        }
        lost += told;
    }
    assert!(lost >= 12, "{lost}");
    let mut kept = 0;
    for mut silent in first_attacks(12) {
        keep_down(&mut silent, true);
        let destroyed = |war: &War| {
            let bunkers = war.battle().works().bunkers().iter();
            bunkers.filter(|bunker| bunker.destroyed).count()
        };
        // The tanks still see one that fired as the attack began.
        play(&mut silent, MINUTE / 5);
        let before = destroyed(&silent);
        play(&mut silent, 2 * MINUTE);
        if !silent.battle().leader().fallen {
            assert_eq!(destroyed(&silent), before);
            kept += 2 - before;
        }
    }
    assert!(kept > 8, "{kept}");
    assert!(lost >= 12, "{lost}");
}

#[test]
fn tanks_go_home_when_their_attack_is_beaten() {
    let mut home = 0;
    for seed in 0..12 {
        let mut war = leader(seed);
        while war.ending().is_none() {
            war.step();
            for tank in war.battle().tanks() {
                assert!(tank.spot.distance(tank.was) <= 0.151);
                assert!(tank.spot.x.abs() <= 97.0 && tank.spot.z.abs() <= 97.0);
                assert!(tank.drawn_at(1.0).distance(tank.spot) < 0.001);
                if tank.state == TankState::Gone {
                    assert_eq!(tank.spot.z, -97.0);
                    home += 1;
                }
            }
        }
        if war.ending() == Some(Ending::Held) {
            assert!(war.battle().tanks().iter().all(|tank| !tank.runs()));
        }
    }
    assert!(home > 0);
}

/// Tanks destroyed and Finnish losses over many days fought like this.
fn fight(order: impl Fn(&mut War) + Sync) -> (usize, usize) {
    let results = std::thread::scope(|scope| {
        let days: Vec<_> = (0..30)
            .map(|seed| {
                let order = &order;
                scope.spawn(move || {
                    let mut war = leader(seed);
                    while war.ending().is_none() {
                        order(&mut war);
                        war.step();
                    }
                    (war.battle().tanks_destroyed(), war.battle().losses())
                })
            })
            .collect();
        days.into_iter()
            .map(|day| day.join().unwrap())
            .collect::<Vec<_>>()
    });
    results
        .iter()
        .fold((0, 0), |sum, day| (sum.0 + day.0, sum.1 + day.1))
}

#[test]
fn separating_tanks_from_their_infantry_destroys_tanks_and_saves_men() {
    let (tanks, losses) = fight(|_| {});
    let (more_tanks, fewer_losses) = fight(fight_well);
    let all = format!("{tanks} {losses} and {more_tanks} {fewer_losses}");
    assert!(more_tanks >= tanks * 5, "{all}");
    assert!(fewer_losses * 10 <= losses * 8, "{all}");
}

/// Whether someone here is on his feet and runs, or is close enough to use his charge.
fn hunts(man: &Fighter, tank: &Tank) -> bool {
    // Whoever limps is half as fast.
    man.can_fight() && (man.spot.distance(man.was) > 0.07 || man.spot.distance(tank.spot) < 6.5)
}

#[test]
fn others_take_over_when_the_hunters_fall() {
    let (mut checked, mut fell) = (0, 0);
    for seed in 0..30 {
        let mut war = general(seed);
        let mut withdrew = false;
        // Squads decide once a second, so nobody hunts for the rest of the second in which the hunters
        // fall. In the next one, others have to.
        let mut nobody_hunted = false;
        while war.ending().is_none() && !withdrew {
            let mut nobody_hunts = false;
            let to_the_next_second = 20 - war.steps() % 20;
            play(&mut war, to_the_next_second + 1);
            let reports = war.dispatches().reports().iter();
            withdrew = reports
                .last()
                .is_some_and(|report| report.written.claim == Claim::Withdrawing);
            let battle = war.battle();
            for tank in battle
                .tanks()
                .iter()
                .filter(|tank| tank.runs() && battle.is_alone(tank))
            {
                for squad in 0..battle.squads() {
                    let men = men_of(&war, squad);
                    let charged = |man: &&Fighter| man.charges > 0 && !man.radio_man;
                    let near = men.iter().all(|man| man.spot.distance(tank.spot) < 28.0);
                    if withdrew || !near || men.iter().filter(charged).count() < 3 {
                        continue;
                    }
                    let fighters = battle.fighters().iter();
                    if !fighters.clone().any(|man| hunts(man, tank)) {
                        assert!(!nobody_hunted, "{seed} {}", war.steps());
                        nobody_hunts = true;
                    }
                    checked += 1;
                    fell += usize::from(battle.losses() > 0);
                }
            }
            nobody_hunted = nobody_hunts;
        }
    }
    assert!(checked > 100 && fell > 0, "{checked} {fell}");
}

#[test]
fn nobody_goes_forward_once_the_platoon_withdraws() {
    let mut hunting = 0;
    for seed in 0..60 {
        if hunting > 5 {
            break;
        }
        let mut war = general(seed);
        let withdrawing = |war: &War| {
            let mut reports = war.dispatches().reports().iter();
            reports.any(|report| report.written.claim == Claim::Withdrawing)
        };
        if !play_while(&mut war, |war| !withdrawing(war)) {
            continue;
        }
        hunting += usize::from(war.battle().tanks().iter().any(Tank::runs));
        for _ in 0..MINUTE {
            war.step();
            for man in war.battle().fighters() {
                // Men further back than this are coming from Headquarters.
                let on_the_way = matches!(man.role, Role::Finn(_)) && man.was.z < 84.0;
                assert!(!on_the_way || man.spot.z >= man.was.z, "{seed}");
            }
        }
    }
    assert!(hunting > 5, "{hunting}");
}

#[test]
fn hunters_come_along_when_their_squad_is_sent_or_called() {
    let mut hunting = 0;
    for mut war in tanks_behind_the_line(12) {
        war.command(Command::HuntTank(1));
        play(&mut war, 10);
        hunting += men_of(&war, 1)
            .iter()
            .filter(|man| man.spot.distance(man.was) > 0.1)
            .count();
        for command in [
            Command::SendSquad(1, Spot::new(0.0, 90.0)),
            Command::CallSquad(1),
        ] {
            let mut war = war.clone();
            war.command(command);
            play(&mut war, 10);
            // Only hunters run.
            let men = men_of(&war, 1);
            assert!(men.iter().all(|man| man.spot.distance(man.was) < 0.1));
        }
    }
    assert!(hunting > 6, "{hunting}");
}

#[test]
fn an_attacker_behind_a_bunker_doesnt_silence_it() {
    let mut moments = 0;
    let fired = |battle: &Battle, from: Spot| {
        let shots = battle.shots().iter();
        shots.filter(|shot| shot.from == from).count()
    };
    for seed in 0..60 {
        let mut war = general(seed);
        while war.ending().is_none() {
            let before = war.battle().clone();
            war.step();
            let battle = war.battle();
            for bunker in battle.works().bunkers() {
                let near = |man: &&Fighter| !man.fallen && man.spot.distance(bunker.spot) < 40.0;
                let nearest = battle
                    .fighters()
                    .iter()
                    .filter(|man| matches!(man.role, Role::Soviet(_)))
                    .filter(near)
                    .min_by(|a, b| {
                        let distance = |man: &Fighter| man.spot.distance(bunker.spot);
                        distance(a).total_cmp(&distance(b))
                    });
                // Far enough back that nobody crossed the bunker on this very step.
                if nearest.is_some_and(|man| man.spot.z > bunker.spot.z + 0.5) {
                    let people = battle.fighters().iter().filter(|man| !man.fallen);
                    let crewed = people.clone().any(|man| {
                        matches!(man.role, Role::Finn(_))
                            && !battle.keeps_down(man)
                            && man.spot.distance(bunker.spot) < 2.0
                    });
                    let ahead = people.clone().any(|man| {
                        matches!(man.role, Role::Soviet(_))
                            && man.spot.z < bunker.spot.z
                            && man.spot.distance(bunker.spot) < 80.0
                    });
                    if !crewed || !ahead {
                        continue;
                    }
                    moments += 1;
                    if fired(battle, bunker.spot) > fired(&before, bunker.spot) {
                        return;
                    }
                }
            }
        }
    }
    panic!("it never fired in {moments} steps");
}
