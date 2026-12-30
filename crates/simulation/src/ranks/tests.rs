use proptest::prelude::*;

use super::*;
use crate::day::NOON;
use crate::people::{Fault, Watch};
use crate::soviets::Doing;
use crate::war::steps_in;
use crate::{Answer, Command, Seat};

const PIECE: u64 = UnitBattle::PIECE;

/// The leader of a squad with only one group of so many Soviets, who wait this far south of the platoon.
fn with_soviets(metres: f32, men: usize) -> Front {
    let mut front = Front::of_a_squad_leader(1).without_soviets_at(NOON);
    let at = front.site.line();
    let group = &mut front.sector.army.groups[0];
    (group.men, group.doing, group.guards) = (men, Doing::Waiting(u64::MAX), false);
    group.at = Point {
        north: at.north - metres,
        ..at
    };
    front.ranks_go_on();
    front
}

/// The same with 20 of them, and 10 more in another group next to them.
fn with_two_groups() -> Front {
    let mut front = with_soviets(350.0, 20);
    let at = front.sector.army.groups[0].at;
    let other = &mut front.sector.army.groups[1];
    (other.men, other.doing) = (10, Doing::Waiting(u64::MAX));
    other.at = Point {
        east: at.east + 90.0,
        ..at
    };
    front.ranks_go_on();
    front
}

/// 30 of them who are on their way to another place.
fn on_their_way() -> Front {
    let mut front = with_soviets(350.0, 30);
    front.sector.army.groups[0].at.east += 50.0;
    front.ranks_go_on();
    front.sector.steps += PIECE;
    front
}

/// Whether each of these has one of those at his place to himself.
fn are_all_among(some: &[Point], all: &[Point]) -> bool {
    let mut free = all.to_vec();
    some.iter().all(|it| {
        let at = free.iter().position(|other| other.distance(*it) < 0.1);
        at.map(|at| free.swap_remove(at)).is_some()
    })
}

fn places(front: &Front, part: f32) -> Vec<Point> {
    let all = front.others(part);
    let soviets = all.iter().filter(|it| it.formation.side == Side::Soviets);
    soviets.flat_map(|it| it.formation.men_in_it()).collect()
}

fn sum_of_ways(before: &[Point], after: &[Point]) -> f32 {
    assert_eq!(before.len(), after.len());
    let ways = before.iter().zip(after).map(|(a, b)| a.distance(*b));
    ways.fold(0.0, f32::max)
}

#[test]
fn a_group_that_is_moved_far_goes_there_at_a_run() {
    let mut front = with_soviets(350.0, 30);
    front.sector.army.groups[0].at.east += 50.0;
    let before = places(&front, 0.0);
    assert_eq!(before.len(), 30);
    front.ranks_go_on();
    assert!(sum_of_ways(&before, &places(&front, 0.0)) < 0.1);
    // Halfway through a piece they have gone half of what they can run.
    front.sector.steps += PIECE / 2;
    let half = places(&front, 0.0);
    assert!((sum_of_ways(&before, &half) - 10.0).abs() < 0.1);
    assert!((sum_of_ways(&half, &places(&front, 1.0)) - 0.2).abs() < 0.01);
    let stride = &front.others(0.0)[0].strides[0];
    assert!((stride.0 - 4.0).abs() < 0.01, "{stride:?}");
    assert!((stride.1 - std::f32::consts::FRAC_PI_2).abs() < 0.01);
    for _ in 0..4 {
        front.sector.steps += PIECE;
        front.ranks_go_on();
    }
    let there: Vec<Point> = front.sector.formation_of_soviets(0).men_in_it().collect();
    front.sector.steps += PIECE;
    assert!(sum_of_ways(&there, &places(&front, 0.0)) < 0.1);
    assert!(front.others(0.0)[0].strides[0].0 < 0.01);
}

#[test]
fn whoever_rushes_waits_for_his_moment_runs_and_gets_down() {
    let at = |north| Point { east: 0.0, north };
    let man = Marcher {
        then: Stance::Kneels,
        ..Marcher::stands(0, at(0.0), 0)
    };
    let stride = Stride {
        to: at(12.0),
        sets_off: 0.2,
        arrives: 0.8,
        then: Stance::Lies,
    };
    let goes = man.takes(stride, MAN_GETS, PIECE);
    let then = |part: f32| {
        let step = PIECE + (part * PIECE as f32) as u64;
        (
            goes.now(step, 0.0).north,
            goes.speed(step, 0.0),
            goes.stance(step, 0.0),
        )
    };
    assert_eq!(then(0.1), (0.0, 0.0, Stance::Kneels));
    let (north, speed, stance) = then(0.5);
    assert!((north - 6.0).abs() < 0.01 && (speed - 4.0).abs() < 0.01);
    assert_eq!(stance, Stance::Up);
    let there = then(0.9);
    assert!((there.0 - 12.0).abs() < 0.01);
    assert_eq!((there.1, there.2), (0.0, Stance::Lies));
    // Nobody runs faster than he can, however little time he has left himself.
    let far = Stride {
        to: at(100.0),
        ..stride
    };
    let goes = man.takes(far, MAN_GETS, PIECE);
    assert!((goes.at.north - 12.0).abs() < 0.01);
    // Whoever stays where he is gets down at once.
    let stays = Stride {
        to: at(0.0),
        ..stride
    };
    assert_eq!(
        man.takes(stays, MAN_GETS, PIECE).stance(PIECE, 0.0),
        Stance::Lies
    );
}

#[test]
fn only_men_with_enemies_close_by_are_in_danger() {
    for (metres, is_close) in [(250.0, true), (320.0, false)] {
        let front = with_soviets(metres, 30);
        let group = front.formation((Side::Soviets, 0));
        assert_eq!(front.is_in_danger(&group), is_close, "{metres}");
    }
}

#[test]
fn whoever_joins_another_group_walks_over_to_it() {
    let mut front = with_two_groups();
    let before = places(&front, 0.0);
    front.sector.army.groups[0].men = 30;
    front.sector.army.groups[1].men = 0;
    front.ranks_go_on();
    let after = places(&front, 0.0);
    assert_eq!((before.len(), after.len()), (30, 30));
    assert_eq!(front.others(0.0).len(), front.ranks.len());
    assert!(are_all_among(&after, &before));
}

#[test]
fn tanks_that_leave_their_infantry_drive_on_from_where_they_are() {
    let mut front = on_their_way();
    front.sector.army.groups[0].tanks = 3;
    front.ranks_go_on();
    front.sector.army.groups[0].at.east += 200.0;
    front.ranks_go_on();
    front.sector.steps += PIECE / 2;
    let before = of_the_soviets(&front).tanks_stand;
    let tanks = front.sector.army.groups[0].sends_its_tanks_on().unwrap();
    front.sector.army.groups.push(tanks);
    front.ranks_go_on();
    let after = front.others(0.0).into_iter().map(|it| it.formation);
    let after: Vec<_> = after.flat_map(|it| it.tanks_stand).collect();
    let spots = |all: &[Standing]| all.iter().map(|it| it.at).collect::<Vec<_>>();
    assert_eq!((before.len(), after.len()), (3, 3));
    assert!(
        are_all_among(&spots(&after), &spots(&before)),
        "{before:?} {after:?}"
    );
}

#[test]
fn whoever_falls_while_he_joins_another_group_lies_where_he_was() {
    for (joins, falls) in [(10, 2), (4, 0)] {
        let mut front = with_two_groups();
        let before = places(&front, 0.0);
        front.sector.army.groups[1].men = 10 - joins;
        front.sector.army.groups[0].men = 20 + joins - falls;
        front.sector.soviets_fall(0, falls);
        front.ranks_go_on();
        let mut after = places(&front, 0.0);
        after.extend(front.others_dead().iter().map(|it| it.at));
        assert_eq!((before.len(), after.len()), (30, 30));
        assert!(are_all_among(&before, &after));
    }
}

#[test]
fn a_man_who_falls_on_his_way_lies_where_he_was() {
    let mut front = on_their_way();
    let last = places(&front, 0.0)[29];
    front.sector.army.groups[0].men = 29;
    front.sector.soviets_fall(0, 1);
    assert!(front.others_dead()[0].at.distance(last) > 20.0);
    front.ranks_go_on();
    assert_eq!(places(&front, 0.0).len(), 29);
    assert!(front.others_dead()[0].at.distance(last) < 0.1);
}

#[test]
fn a_whole_group_that_falls_lies_where_it_was_and_nobody_joins_another() {
    let mut front = on_their_way();
    let last = places(&front, 0.0);
    front.sector.army.groups[0].men = 0;
    front.sector.soviets_fall(0, 30);
    front.ranks_go_on();
    assert!(places(&front, 0.0).is_empty());
    let dead: Vec<Point> = front.others_dead().iter().map(|it| it.at).collect();
    assert_eq!(dead.len(), 30);
    assert!(sum_of_ways(&last, &dead) < 0.1);
}

#[test]
fn whoever_falls_as_a_fight_begins_lies_where_he_was() {
    let mut front = with_soviets(100.0, 50);
    let soviets = front.sector.soviets()[0].as_attackers();
    let battle = &mut front.war.battle;
    battle.will_be_attacked(NOON, soviets);
    battle.step(NOON, &mut front.random);
    let its = battle.fighters.iter_mut();
    let first = its.into_iter().find(|man| man.role.is_soviet());
    first.expect("they attack").fallen = true;
    let was: Vec<Spot> = (0..50).map(|man| Spot::new(man as f32, -90.0)).collect();
    let there: Vec<_> = was.iter().map(|at| (Person::default(), *at)).collect();
    battle.begins_from(Side::Soviets, (&there, &[]));
    let men = battle.fighters.iter().filter(|man| man.role.is_soviet());
    assert!(men.map(|man| man.spot).eq(was));
}

#[test]
fn a_platoon_that_the_player_takes_over_begins_where_it_is_and_is_there_once() {
    let mut front = with_soviets(350.0, 30);
    let is_near = |it: &&Rank| it.formation.side == Side::Finns && it.men.len() > 20;
    let near = front.ranks.iter().find(is_near).expect("others are near");
    let (_, number) = near.who();
    let mut men = near.clone().places(front.sector.steps()).0;
    for man in &mut men {
        man.1.north -= 30.0;
    }
    front.takes_from_the_ranks((Side::Finns, number));
    front.go_back_to_the_ranks((Side::Finns, number), (men.clone(), Vec::new()));
    front.take(Seat::Platoon(number / PLATOONS, number % PLATOONS));
    let leader = front.site.point(front.war.battle().leader().spot);
    assert!(leader.distance(men[0].1) < 0.1);
    let is_drawn = |front: &Front, number: usize| {
        let all = front.others(0.0);
        let mut finns = all.iter().filter(|it| it.formation.side == Side::Finns);
        finns.any(|it| it.formation.number == number)
    };
    assert!(!is_drawn(&front, number));
    // Leading the whole sector for a while changes nothing about that.
    let platoon = front.seat();
    front.take(Seat::BranchGeneral);
    assert!(front.others(0.0).is_empty());
    front.take(platoon);
    assert!(!is_drawn(&front, number) && !front.others(0.0).is_empty());
}

#[test]
fn whoever_the_player_hits_is_gone_from_the_ranks() {
    let mut front = with_soviets(350.0, 30);
    let group = &front.others(0.0)[0].formation;
    let hit = group.hit(4);
    front.others_lose(hit);
    assert_eq!(
        (places(&front, 0.0).len(), front.sector.soviets()[0].men),
        (29, 29)
    );
    assert!(
        places(&front, 0.0)
            .iter()
            .all(|it| it.distance(hit.at) > 1.0)
    );
    front.ranks_go_on();
    assert_eq!(places(&front, 0.0).len(), 29);
}

#[test]
fn soviets_behind_a_barrage_come_closer_in_time_and_nobody_jumps() {
    let mut front = with_soviets(200.0, 50);
    front.looks_for_bands();
    front.met = Some(0);
    let soviets = front.sector.soviets()[0].as_attackers();
    front.war.is_attacked_by(soviets, true);
    let away = |front: &Front| {
        let at = front.formation((Side::Soviets, 0)).at;
        front.site.line().distance(at)
    };
    assert!((away(&front) - 200.0).abs() < 0.1 && front.awaits_a_wave());
    front
        .war
        .goes_on_at(front.war.battle().next_wave_at() - steps_in(30));
    let close = away(&front);
    assert!((70.0..120.0).contains(&close), "{close}");
    // Two of them fall before they set out.
    front.bands[0].battle_mut().fighters[1].fallen = true;
    front.bands[0].battle_mut().fighters[2].fallen = true;
    let band = &front.bands[0];
    let men = band.battle().fighters()[3..].iter();
    let before: Vec<Point> = men.map(|man| band.site().point(man.spot)).collect();
    front.bands_lose_their_fallen();
    front.war.goes_on_at(front.war.battle().next_wave_at() - 1);
    front.wave_sets_out();
    assert!(front.bands.is_empty());
    front.war.step();
    assert!(!front.awaits_a_wave());
    let men = front.war.battle().fighters().iter();
    let men = men.filter(|man| man.role.is_soviet());
    let after: Vec<Point> = men.map(|man| front.site.point(man.spot)).collect();
    assert_eq!(after.len(), 48);
    assert!(sum_of_ways(&before, &after) < 1.0);
}

/// Two men and two tanks have left the fight against the platoon. One of each goes home from 90 metres
/// away, and the other has got past it.
fn with_departed() -> Front {
    let mut front = with_soviets(100.0, 50);
    front.met = Some(0);
    let soviets = front.sector.soviets()[0].as_attackers();
    front.war.is_attacked_by(soviets, false);
    front.wave_sets_out();
    front.war.step();
    assert!(places(&front, 0.0).is_empty());
    let gone = vec![
        (Person::default(), Spot::new(3.0, -90.0), true),
        (Person::default(), Spot::new(-3.0, 50.0), false),
    ];
    let departed = Departed {
        men: gone.clone(),
        tanks: gone,
    };
    front.departed_walk_on(0, departed, front.site);
    front
}

fn of_the_soviets(front: &Front) -> Formation {
    let mut all = front.others(0.0).into_iter().map(|it| it.formation);
    all.find(|it| it.side == Side::Soviets)
        .expect("they are there")
}

#[test]
fn soviets_who_have_left_a_fight_go_on() {
    let mut front = with_departed();
    for _ in 0..2 {
        front.sector.steps += PIECE;
        front.ranks_go_on();
    }
    let its = of_the_soviets(&front);
    let men: Vec<Point> = its.men_in_it().collect();
    let tanks: Vec<Point> = its.tanks_in_it().collect();
    for (all, pace) in [(men, ATTACK), (tanks, DRIVE)] {
        let went = 2.0 * pace * PIECE as f32;
        let there = [-90.0 - went, 50.0 + went];
        for (at, z) in all.into_iter().zip(there) {
            assert!((front.site.spot(at).z - z).abs() < 0.1, "{at:?} {z}");
        }
    }
}

#[test]
fn soviets_who_have_left_a_fight_can_still_be_hit() {
    let mut front = with_departed();
    let left = front.war.battle().wave_left().0;
    let hit = of_the_soviets(&front).hit(0);
    front.others_lose(hit);
    assert_eq!(front.war.battle().wave_left().0, left - 1);
    assert_eq!(places(&front, 0.0).len(), 1);
    assert_eq!(front.others_dead().len(), 1);
    // The sector counts them once the fight is over.
    assert_eq!(front.sector.soviets()[0].men, 50);
}

/// Everyone near the player who still stands, wherever the game keeps him, and everyone who fell.
fn soviets_near(front: &Front) -> (Vec<Point>, Vec<Point>) {
    let mut alive = places(front, 0.0);
    let mut fallen: Vec<Point> = front.others_dead().iter().map(|it| it.at).collect();
    let bands = front.bands().iter().map(|it| (it.battle(), it.site()));
    let fights = front.neighbours().iter().map(|it| (it.battle(), it.site()));
    let own = (front.war().battle(), front.site());
    for (battle, site) in fights.chain(bands).chain([own]) {
        alive.extend(left_in(battle, site)[0].0.iter().map(|it| it.1));
        let men = battle.fighters().iter().filter(|man| man.fallen);
        fallen.extend(men.map(|man| site.point(man.spot)));
    }
    (alive, fallen)
}

#[test]
fn no_soviet_near_the_player_ever_vanishes_or_jumps() {
    const FURTHEST: f32 = 5.0;
    let follows = |seed: u64| {
        let mut front = Front::of_a_general(seed);
        while front.sector.steps() < steps_in((8 * 60 + 15) * 60) {
            front.step();
        }
        front.take(Seat::Squad(4, 0, 1));
        front.command(Command::Answer(Answer::Obey));
        let (mut before, _) = soviets_near(&front);
        let mut fought = 0;
        for _ in 0..18 * 60 {
            for _ in 0..steps_in(1) {
                front.step();
            }
            if front.war().ending().is_some() {
                break;
            }
            let here = front.player_at();
            let (alive, fallen) = soviets_near(&front);
            for man in before.iter().filter(|it| it.distance(here) < 300.0) {
                let mut all = alive.iter().chain(&fallen);
                assert!(
                    all.any(|it| it.distance(*man) < FURTHEST),
                    "{seed} {}: {man:?} vanished {:.0} m away",
                    front.sector.steps(),
                    man.distance(here)
                );
            }
            fought += usize::from(front.war().battle().is_attacked());
            before = alive;
        }
        fought
    };
    let fought = std::thread::scope(|scope| {
        let all = [467_873_116, 21].map(|seed| scope.spawn(move || follows(seed)));
        all.map(|it| it.join().expect("nobody vanished"))
    });
    assert!(fought.iter().all(|seconds| *seconds > 60), "{fought:?}");
}

/// Every way in which the player can come to stand in front of a scene.
#[derive(Clone, Copy, Debug)]
enum Arrives {
    AsANewPlatoonLeader,
    AsANewSquadLeader,
    FromTheSector,
    /// So many leaders have fallen one after another, and the player is further off each time.
    InsteadOfTheFallen(usize),
    OnANewDay,
}

/// The player who has just arrived, unless nobody was left to be or the battle was over.
fn arrives(seed: u64, how: Arrives) -> Option<Front> {
    match how {
        Arrives::AsANewPlatoonLeader => Some(Front::new(seed)),
        Arrives::AsANewSquadLeader => Some(Front::of_a_squad_leader(seed)),
        Arrives::FromTheSector => {
            let mut front = Front::of_a_general(seed);
            front.step();
            front.take(Seat::Platoon(front.platoon.0, front.platoon.1));
            Some(front)
        }
        Arrives::InsteadOfTheFallen(leaders) => {
            let mut front = Front::new(seed);
            for _ in 0..leaders {
                front.war.battle.fighters[0].fallen = true;
                if !front.replaces_the_fallen() {
                    return None;
                }
            }
            Some(front)
        }
        Arrives::OnANewDay => {
            let mut front = Front::new(seed);
            while front.war.ending().is_none() {
                front.step();
            }
            let is_tomorrow = front.winner().is_none() && front.next_day();
            (is_tomorrow && front.winner().is_none()).then_some(front)
        }
    }
}

/// The groups that are drawn, and how many men each has.
fn drawn(front: &Front) -> Vec<(Who, usize)> {
    let all = front.others(0.0).into_iter().map(|it| it.formation);
    all.map(|it| ((it.side, it.number), it.men)).collect()
}

/// The groups that are close enough and can be seen, and so have a reason to be drawn.
fn in_view(front: &Front) -> Vec<Who> {
    let (here, real) = (front.player_at(), front.real_ones());
    let all = front.sector.everyone_there().into_iter();
    let all = all.filter(|who| !real.contains(who));
    all.filter(|who| {
        let at = front.formation(*who).at;
        let is_seen = who.0 == Side::Finns || front.sector.any_finn_sees(at);
        is_seen && at.distance(here) <= WITHIN
    })
    .collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, max_shrink_iters: 20, ..Default::default() })]

    /// Whoever is in view when the player arrives is drawn at once, and not when the sector goes on.
    #[test]
    fn nobody_appears_in_a_batch_after_the_player_has_arrived(
        seed: u64,
        how in prop_oneof![
            Just(Arrives::AsANewPlatoonLeader),
            Just(Arrives::AsANewSquadLeader),
            Just(Arrives::FromTheSector),
            (1..30_usize).prop_map(Arrives::InsteadOfTheFallen),
            Just(Arrives::OnANewDay),
        ],
    ) {
        let Some(mut front) = arrives(seed, how) else {
            return Ok(());
        };
        let (before, could_be_drawn) = (drawn(&front), in_view(&front));
        front.step();
        while !front.sector.steps().is_multiple_of(PIECE) {
            front.step();
        }
        for (who, men) in drawn(&front) {
            if could_be_drawn.contains(&who) {
                let was = before.iter().find(|it| it.0 == who).map_or(0, |it| it.1);
                prop_assert!(men <= was, "{how:?}: {who:?} had {was} men and has {men}");
            }
        }
    }
}

/// The names of the Soviets near the player who still stand, and whether each is fought man by man.
fn names_of_the_soviets(front: &Front) -> Vec<(Person, bool)> {
    let fought: Vec<Person> = front
        .bands
        .iter()
        .flat_map(|it| it.battle().men_left().filter(|man| man.role.is_soviet()))
        .map(|man| man.person)
        .collect();
    let in_ranks = front.ranks.iter().filter(|it| it.who().0 == Side::Soviets);
    let in_ranks = in_ranks.flat_map(|it| it.men.iter().map(|man| (man.person, false)));
    let mut all: Vec<_> = in_ranks
        .chain(fought.into_iter().map(|person| (person, true)))
        .collect();
    all.sort();
    all
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

    /// Whoever becomes real and goes back again is the same man all along.
    #[test]
    fn men_keep_their_names_when_they_become_real_and_go_back(
        metres in 20.0..400.0f32,
        men in 1usize..60,
    ) {
        let mut front = with_soviets(metres, men);
        front.names_everyone();
        let names = |all: &[(Person, bool)]| all.iter().map(|it| it.0).collect::<Vec<_>>();
        let before = names_of_the_soviets(&front);
        front.looks_for_bands();
        let real = names_of_the_soviets(&front);
        prop_assume!(real.iter().any(|it| it.1));
        prop_assert_eq!(names(&real), names(&before));
        front.leaves_the_bands();
        prop_assert_eq!(names_of_the_soviets(&front), before);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

    /// Whoever is too far off to be told apart is who he was when he comes back, and whoever has no
    /// place any more has left.
    #[test]
    fn whoever_comes_back_from_far_off_is_who_he_was(
        metres in 20.0..400.0f32,
        men in 1usize..60,
        lost in 0usize..60,
        far in 2_000.0..3_000.0f32,
        is_noticed: bool,
    ) {
        let mut front = with_soviets(metres, men);
        front.names_everyone();
        front.watch();
        let mut watch = Watch::default();
        let mut look = |front: &mut Front, step| {
            front.names_everyone();
            let events = front.take_events();
            let faults = watch.look(step, &front.everyone(), &events);
            faults.into_iter().filter(|it| !matches!(it, Fault::Jumped(..))).collect::<Vec<_>>()
        };
        let soviets = |front: &Front| -> Vec<Person> {
            let all = front.everyone_in_the_ranks();
            let all = all.filter(|it| matches!(it.owner, Owner::Ranks(Side::Soviets, _)));
            all.map(|it| it.person).collect()
        };
        let before = soviets(&front);
        prop_assert_eq!(look(&mut front, 0), vec![]);
        front.sector.army.groups[0].at.east += far;
        front.ranks_go_on();
        prop_assert_eq!(look(&mut front, 1), vec![]);
        let left = men - lost.min(men);
        front.sector.army.groups[0].men = left;
        if is_noticed {
            front.ranks_go_on();
            prop_assert_eq!(look(&mut front, 2), vec![]);
            prop_assert_eq!(soviets(&front).len(), left);
        }
        front.sector.army.groups[0].at.east -= far;
        front.ranks_go_on();
        prop_assert_eq!(look(&mut front, 3), vec![]);
        let after = soviets(&front);
        prop_assert_eq!(after.len(), left);
        prop_assert!(after.iter().all(|it| before.contains(it)));
    }
}
