use std::collections::BTreeSet;

use proptest::prelude::*;

use super::*;
use crate::day::NOON;
use crate::footwork::free_place;
use crate::people::{Fault, Watch};
use crate::soviets::Doing;
use crate::war::{Parted, steps_in};
use crate::{Fighter, Seat, TankState, Terrain};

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

fn at_bearing(from: Point, bearing: f32, metres: f32) -> Point {
    Point {
        north: from.north + metres * bearing.cos(),
        east: from.east + metres * bearing.sin(),
    }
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

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

    #[test]
    fn soviets_walk_until_they_attack_or_someone_shoots_at_them(
        metres in 50.0..600.0_f32, fights: bool, chance in 0.0..0.5_f32, seed: u64,
        shelled: bool, later in 0..steps_in(600),
    ) {
        let mut front = with_soviets(metres, 30);
        let now = front.sector.steps;
        let is_in_danger = |front: &Front| front.is_in_danger(&front.formation((Side::Soviets, 0)));
        proptest::prop_assert!(!is_in_danger(&front));
        let group = &mut front.sector.army.groups[0];
        group.fights = fights;
        if shelled {
            group.is_shelled(chance, now, &mut crate::SeededRandom::new(seed));
            proptest::prop_assert!(is_in_danger(&front));
        }
        front.sector.steps = now + later;
        let still = is_in_danger(&front);
        // They don't get up at once, and nobody lies in the snow for ever.
        proptest::prop_assert!(still || !fights && (!shelled || later > steps_in(30)));
        proptest::prop_assert!(!still || fights || shelled && later < steps_in(300));
    }

    #[test]
    fn finns_keep_down_once_soviets_are_close(metres in 50.0..600.0_f32) {
        let mut front = with_soviets(metres, 30);
        let platoon = front.sector.formation_of(front.platoon);
        front.sector.army.groups[0].at = Point { north: platoon.at.north - metres, ..platoon.at };
        proptest::prop_assert_eq!(front.is_in_danger(&platoon), metres <= RUSHES_WITHIN);
    }

    #[test]
    fn a_man_who_is_shot_makes_his_group_take_cover(man in 0..30_usize) {
        let mut front = with_soviets(350.0, 30);
        let formation = front.formation((Side::Soviets, 0));
        let hit = formation.hit(man);
        front.sector.is_shot(hit, Default::default(), &[]);
        proptest::prop_assert!(front.is_in_danger(&front.formation((Side::Soviets, 0))));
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
    let tanks = front.sector.army.groups[0].sends_its_tanks_on(0).unwrap();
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
    #![proptest_config(ProptestConfig { cases: 96, ..Default::default() })]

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
            let mut faults = look(&mut watch, front, step);
            faults.retain(|it| !matches!(it, Fault::Jumped(..)));
            faults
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

/// The same with tanks.
fn with_tanks(metres: f32, men: usize, tanks: usize) -> Front {
    let mut front = with_soviets(metres, men);
    front.sector.army.groups[0].tanks = tanks;
    front.ranks_go_on();
    front
}

/// What nobody can do, of all that has happened since the last look.
fn look(watch: &mut Watch, front: &mut Front, step: u64) -> Vec<Fault> {
    front.names_everyone();
    let events = front.take_events();
    watch.look(step, &front.everyone(), &events)
}

fn watched(front: &mut Front) -> Watch {
    front.names_everyone();
    front.watch();
    let mut watch = Watch::default();
    look(&mut watch, front, 0);
    watch
}

/// What nobody can do, of all that happens while the ranks march on for so many pieces.
fn march(watch: &mut Watch, front: &mut Front, pieces: u64) -> Vec<Fault> {
    let mut faults = Vec::new();
    for step in 1..=pieces * PIECE {
        if step % PIECE == 1 {
            front.ranks_go_on();
        }
        front.sector.steps += 1;
        faults.extend(look(watch, front, step));
    }
    faults
}

fn wrecks(front: &Front) -> Vec<Person> {
    let mut all: Vec<Person> = front.wrecks().iter().map(|it| it.person).collect();
    all.sort();
    all
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

    #[test]
    fn nobody_in_the_ranks_is_faster_than_he_can_go(
        metres in 200.0..600.0f32,
        men in 1usize..30,
        tanks in 1usize..6,
        east in -300.0..300.0f32,
        north in -300.0..300.0f32,
    ) {
        let mut front = with_tanks(metres, men, tanks);
        let mut watch = watched(&mut front);
        front.sector.army.groups[0].at.east += east;
        front.sector.army.groups[0].at.north += north;
        prop_assert_eq!(march(&mut watch, &mut front, 2), vec![]);
    }

    /// Whoever is fought man by man from one step to the next doesn't move twice in it.
    #[test]
    fn nobody_moves_twice_when_a_fight_takes_him_from_the_ranks(
        metres in 60.0..200.0f32,
        men in 5usize..30,
        way in 60.0..150.0f32,
    ) {
        let mut front = with_soviets(metres, men);
        let mut watch = watched(&mut front);
        front.sector.army.groups[0].at.east += way;
        front.ranks_go_on();
        let mut is_fought = false;
        for step in 1..=2 * PIECE {
            front.step();
            is_fought |= !front.bands.is_empty();
            let faults = look(&mut watch, &mut front, step);
            let jumps = faults.iter().filter(|it| matches!(it, Fault::Jumped(..)));
            prop_assert_eq!(jumps.count(), 0, "{:?}", faults);
        }
        prop_assert!(is_fought);
    }

    #[test]
    fn whatever_is_destroyed_in_a_band_stays_on_the_ground(
        metres in 60.0..200.0f32,
        men in 1usize..30,
        destroyed in prop::collection::vec(any::<bool>(), 1..6),
    ) {
        let mut front = with_tanks(metres, men, destroyed.len());
        front.looks_for_bands();
        front.names_everyone();
        let mut lost = Vec::new();
        for (tank, is_destroyed) in front.bands[0].battle_mut().tanks.iter_mut().zip(&destroyed) {
            if *is_destroyed {
                tank.state = TankState::Destroyed;
                lost.push(tank.person);
            }
        }
        lost.sort();
        let mut watch = watched(&mut front);
        front.leaves_the_bands();
        let faults = look(&mut watch, &mut front, 1);
        let vanished = faults.iter().filter(|it| matches!(it, Fault::Vanished(_)));
        prop_assert_eq!(vanished.count(), 0, "{:?}", faults);
        prop_assert_eq!(wrecks(&front), lost);
    }

    #[test]
    fn a_tank_that_its_group_has_lost_stays_on_the_ground(
        metres in 200.0..600.0f32,
        men in 1usize..30,
        tanks in 1usize..6,
        lost in 1usize..6,
    ) {
        let mut front = with_tanks(metres, men, tanks);
        let mut watch = watched(&mut front);
        let left = tanks - lost.min(tanks);
        front.sector.army.groups[0].tanks = left;
        front.ranks_go_on();
        prop_assert_eq!(look(&mut watch, &mut front, 1), vec![]);
        prop_assert_eq!(wrecks(&front).len(), tanks - left);
    }

    #[test]
    fn whoever_runs_from_his_platoon_goes_to_the_rear_and_is_never_simply_gone(
        metres in 200.0..600.0f32,
        men in 1usize..30,
        which in any::<prop::sample::Index>(),
        ran in 1usize..40,
        pieces in 1u64..6,
    ) {
        let mut front = with_soviets(metres, men);
        let real = front.real_ones();
        let theirs: Vec<Who> = front
            .ranks
            .iter()
            .filter(|it| it.formation.side == Side::Finns && !real.contains(&it.who()))
            .map(Rank::who)
            .collect();
        prop_assume!(!theirs.is_empty());
        let (_, number) = theirs[which.index(theirs.len())];
        let mut watch = watched(&mut front);
        front.sector.units[number / PLATOONS].platoons[number % PLATOONS].men_run(ran);
        let mut before = front.everyone();
        prop_assert_eq!(march(&mut watch, &mut front, pieces), vec![]);
        let ran: BTreeSet<Person> = front
            .runaways
            .iter()
            .flat_map(|rank| rank.men.iter().map(|it| it.person))
            .collect();
        before.retain(|old| ran.contains(&old.person));
        prop_assert_eq!(before.is_empty(), front.runaways.is_empty());
        for old in before {
            let now = front.everyone().into_iter().find(|it| it.person == old.person);
            prop_assert!(now.expect("he is on his way").at.north > old.at.north);
        }
    }

    /// Whoever falls while his group waits to attack stays fallen, also if the platoon is gone before they come.
    #[test]
    fn whoever_falls_before_an_attack_is_not_there_after_it(
        men in 1usize..50,
        shots in prop::collection::vec(any::<prop::sample::Index>(), 0..8),
        gets_away: bool,
    ) {
        let mut front = with_soviets(350.0, men);
        let (unit, index) = front.platoon;
        let soviets = front.sector.soviets()[0].as_attackers();
        front.sector.army.groups[0].fights = true;
        front.sector.units[unit].platoons[index].meets_by_hand(0, soviets);
        front.met = Some(0);
        front.war.is_attacked_by(soviets, false);
        prop_assert!(front.awaits_a_wave());
        // Nobody has to get away from a group of which nobody is left.
        let shots = &shots[..shots.len().min(men - usize::from(gets_away))];
        for shot in shots {
            let its = of_the_soviets(&front);
            front.others_lose(its.hit(shot.index(its.men)));
        }
        let parted = if gets_away {
            for man in &mut front.war.battle.fighters {
                man.spot = Spot::new(2.0 * WITHIN, 0.0);
            }
            front.platoon_fights_on();
            front.war.parted()
        } else {
            Some(Parted::Overrun)
        };
        prop_assert_eq!(parted.is_some_and(|it| it == Parted::GotAway), gets_away);
        front.parts_from_them(parted.expect("they part"), &mut Vec::new());
        prop_assert_eq!(front.sector.soviets()[0].men, men - shots.len());
    }

    /// Whoever has run from his group and is shot falls there himself, and nobody else is gone.
    #[test]
    fn a_shot_at_a_runaway_takes_him_and_nobody_from_his_group(
        men in 2usize..30,
        first in 1usize..30,
        second in 1usize..30,
        shots in prop::collection::vec(any::<prop::sample::Index>(), 1..6),
    ) {
        let mut front = with_soviets(350.0, men);
        let mut watch = watched(&mut front);
        for ran in [first, second] {
            let group = &mut front.sector.army.groups[0];
            group.men -= ran.min(group.men);
            prop_assert_eq!(march(&mut watch, &mut front, 1), vec![]);
        }
        let runaways = |front: &Front| {
            let all = front.others(0.0).into_iter().map(|it| it.formation);
            all.into_iter().find(|it| it.have_run)
        };
        let left = front.sector.soviets()[0].men;
        for shot in shots {
            let Some(theirs) = runaways(&front) else { break };
            prop_assert_eq!(theirs.men, men - left - front.others_dead().len());
            let hit = theirs.hit(shot.index(theirs.men));
            let at_him = |it: &&Sample| it.at.distance(hit.at) < 0.01 && !it.fallen;
            let him = front.everyone().iter().find(at_him).expect("he is there").person;
            let dead = front.others_dead().len();
            front.others_lose(hit);
            let fallen = &front.others_dead()[dead..];
            prop_assert_eq!(fallen.len(), 1);
            prop_assert_eq!((fallen[0].person, fallen[0].at), (him, hit.at));
            prop_assert_eq!(fallen[0].side, Side::Soviets);
            prop_assert_eq!(front.sector.soviets()[0].men, left);
            prop_assert_eq!(runaways(&front).map_or(0, |it| it.men), theirs.men - 1);
        }
        prop_assert_eq!(march(&mut watch, &mut front, 1), vec![]);
    }

    /// Whoever has run is on his feet in the open and goes to the rear, whatever his group was doing.
    #[test]
    fn runaways_do_not_go_on_with_what_their_group_did(
        men in 2usize..30,
        ran in 1usize..30,
        in_a_trench: bool,
        lies_down: bool,
        shoots: bool,
        bunkers in 0usize..3,
        faces in 0.0..std::f32::consts::TAU,
        is_finnish: bool,
    ) {
        let mut front = with_soviets(350.0, men);
        let side = if is_finnish { Side::Finns } else { Side::Soviets };
        let real = front.real_ones();
        let theirs = |it: &&mut Rank| it.formation.side == side && !real.contains(&it.who());
        let here = front.player_at();
        let far = |it: &&mut Rank| it.formation.at.distance(here);
        let theirs = front.ranks.iter_mut().filter(theirs);
        // Whoever runs too far off is told apart no more.
        let rank = theirs.min_by(|a, b| far(a).total_cmp(&far(b))).expect("there is a group");
        let (_, number) = rank.who();
        rank.formation = Formation {
            in_a_trench, lies_down, shoots, bunkers, faces, fights: Some(0), ..rank.formation.clone()
        };
        if is_finnish {
            front.sector.units[number / PLATOONS].platoons[number % PLATOONS].men_run(ran);
        } else {
            let group = &mut front.sector.army.groups[number];
            group.men -= ran.min(group.men);
        }
        front.ranks_go_on();
        prop_assert!(!front.runaways.is_empty());
        let to_the_rear = if is_finnish { 1.0 } else { -1.0 };
        for rank in &front.runaways {
            let it = rank.at(front.sector.steps(), 0.0).formation;
            prop_assert!(it.men > 0 && !it.in_a_trench && it.bunkers == 0);
            prop_assert!((0..it.men).all(|man| it.stance_of(man) == Stance::Up));
            prop_assert!(it.faces.cos() * to_the_rear > 0.99);
            prop_assert!(rank.men.iter().all(|man| (man.at.north - man.was.north) * to_the_rear > 0.0));
            prop_assert!(it.fights.is_none() && !it.shoots);
        }
    }

    /// Nobody saw them run, but whoever comes close to them does.
    #[test]
    fn runaways_come_into_sight_when_they_are_close(
        far in 900.0..1_200.0f32,
        near in 30.0..150.0f32,
        men in 1usize..30,
        ran in 1usize..30,
    ) {
        let mut front = with_soviets(far, men);
        let are_drawn = |front: &Front| front.others(0.0).iter().any(|it| it.formation.have_run);
        let group = &mut front.sector.army.groups[0];
        group.men -= ran.min(men);
        front.ranks_go_on();
        prop_assert!(!front.runaways.is_empty() && !are_drawn(&front));
        let line = front.site.line();
        let now = front.sector.steps();
        for man in &mut front.runaways[0].men {
            let close = Point { north: line.north - near, ..line };
            *man = Marcher { person: man.person, ..Marcher::stands(man.place, close, now) };
        }
        front.ranks_go_on();
        prop_assert!(are_drawn(&front));
    }
}

proptest! {
    /// Everyone stands until he sets off, goes evenly to his place and stays there. Whoever sets off at once
    /// is on his way from the first moment.
    #[test]
    fn a_man_goes_evenly_from_where_he_was_to_his_place(
        sets_off in prop_oneof![Just(0), 1..8_u64],
        takes in 4..12_u64,
        east in -900..900_i32,
        north in 1..900_i32,
        since in 0..1_000_u64,
        (steps, part) in prop_oneof![1 => Just((0, 0)), 9 => (0..2 * PIECE, 0..100_u8)],
    ) {
        let was = Point { east: 2_000.0, north: 2_000.0 };
        let at = Point { east: 2_000.0 + east as f32 / 100.0, north: 2_000.0 + north as f32 / 100.0 };
        let (sets_off, arrives) = (sets_off as f32 / 20.0, (sets_off + takes) as f32 / 20.0);
        let man = Marcher {
            at,
            sets_off,
            arrives,
            before: Stance::Kneels,
            then: Stance::Lies,
            ..Marcher::stands(0, was, since)
        };
        let (step, part) = (since + steps, f32::from(part) / 100.0);
        let passed = (steps as f32 + part) / PIECE as f32;
        prop_assume!((passed - arrives).abs() > 0.001);
        prop_assume!((passed - sets_off).abs() > 0.001 || sets_off == 0.0);
        let (here, speed, stance) = (man.now(step, part), man.speed(step, part), man.stance(step, part));
        if passed < sets_off {
            prop_assert_eq!((here, speed, stance), (was, 0.0, Stance::Kneels));
        } else if passed > arrives {
            prop_assert!(here.distance(at) < 0.01);
            prop_assert_eq!((speed, stance), (0.0, Stance::Lies));
        } else {
            let seconds = (passed - sets_off) * UnitBattle::SECONDS as f32;
            prop_assert!(speed > 0.0 && stance == Stance::Up);
            prop_assert!((was.distance(here) - speed * seconds).abs() < 0.01);
            let left = (arrives - passed) * UnitBattle::SECONDS as f32;
            prop_assert!((here.distance(at) - speed * left).abs() < 0.01);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..Default::default() })]

    /// When the player goes from one platoon to another, the men on both sides of the fight that they leave
    /// stay who and where they are, and so do Soviets who haven't set out against it yet.
    #[test]
    fn a_fight_goes_on_with_the_same_men_when_the_player_leaves_it(
        metres in 60.0..150.0f32,
        men in 1usize..60,
        has_begun: bool,
        which in any::<prop::sample::Index>(),
        to in any::<prop::sample::Index>(),
    ) {
        let mut front = with_soviets(metres, men);
        let takes = |front: &mut Front, which: prop::sample::Index| {
            let platoons = front.sector.every_platoon();
            let seats = platoons.map(|(unit, index)| Seat::Platoon(unit, index));
            let seats: Vec<_> = seats.filter(|seat| front.can_take(*seat)).collect();
            front.take(seats[which.index(seats.len())]);
        };
        // Whichever platoon it is that the player leaves.
        takes(&mut front, which);
        let line = front.site.line();
        front.sector.army.groups[0].at = Point { north: line.north - metres, ..line };
        front.ranks_go_on();
        front.met = Some(0);
        let soviets = front.sector.soviets()[0].as_attackers();
        front.war.is_attacked_by(soviets, false);
        if has_begun {
            front.wave_sets_out();
            front.war.step();
        }
        prop_assert_eq!(front.awaits_a_wave(), !has_begun);
        let mut watch = watched(&mut front);
        let count = |front: &Front| {
            let everyone = front.everyone();
            everyone.iter().filter(|it| it.at.distance(front.player_at()) < WITHIN / 2.0).count()
        };
        prop_assert!(count(&front) > men);
        let fights = |it: &&Fighter| !it.role.is_soviet() && !it.fallen;
        let fighters = front.war.battle().fighters().iter().filter(fights);
        let theirs: Vec<Person> = fighters.map(|it| it.person).collect();
        let left = (Side::Finns, front.platoon.0 * PLATOONS + front.platoon.1);
        takes(&mut front, to);
        // They are in the same platoon, near the player or too far off to be told apart.
        let near = front.ranks.iter().filter(|it| it.who() == left);
        let near = near.flat_map(|it| &it.men).map(|it| it.person);
        let far = front.held.iter().filter(|it| it.who == left);
        let stay: Vec<Person> = near.chain(far.flat_map(Held::everyone)).collect();
        prop_assert!(!stay.is_empty() && stay.iter().all(|it| theirs.contains(it)));
        prop_assert_eq!(look(&mut watch, &mut front, 1), vec![]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..Default::default() })]

    /// The men and the tanks of a group that goes far away get as far as they can, and everyone knows where
    /// it was before.
    #[test]
    fn a_group_that_goes_far_gets_as_far_as_it_can_and_is_known_to_come_from_where_it_was(
        metres in 200.0..400.0f32,
        (men, tanks) in (1usize..30, 1usize..5),
        ways in prop::collection::vec(100.0..200.0f32, 1..4),
    ) {
        let mut front = with_tanks(metres, men, tanks);
        for east in ways {
            let from = front.sector.soviets()[0].at;
            front.sector.army.groups[0].at.east += east;
            front.ranks_go_on();
            prop_assert_eq!(front.was_at((Side::Soviets, 0)), Some(from));
            let rank = front.ranks.iter().find(|it| it.who() == (Side::Soviets, 0));
            let rank = rank.expect("it is near the player");
            let seen = rank.at(front.sector.steps(), 0.0).formation;
            prop_assert_eq!((seen.men, seen.stand.len()), (men, men));
            prop_assert_eq!((seen.tanks, seen.tanks_stand.len()), (tanks, tanks));
            // It is further than any of them gets.
            for (all, fastest) in [(&rank.men, pace(FASTEST)), (&rank.tanks, DRIVE)] {
                for it in all {
                    let went = it.was.distance(it.at);
                    prop_assert!((went - fastest * PIECE as f32).abs() < 0.01);
                }
            }
            front.sector.steps += PIECE;
        }
    }

    /// Close to the player nobody stands in a tree or a house. Further away nobody can tell, so everyone is
    /// exactly at his place.
    #[test]
    fn men_close_to_the_player_keep_out_of_trees_and_others_need_not(
        metres in prop_oneof![320.0..LOOKS_WITHIN - 10.0, LOOKS_WITHIN + 10.0..1_000.0],
        men in 1usize..60,
    ) {
        let front = with_soviets(metres, men);
        let rank = front.ranks.iter().find(|it| it.who() == (Side::Soviets, 0));
        let rank = rank.expect("it is near the player");
        let is_close = rank.formation.at.distance(front.player_at()) <= LOOKS_WITHIN;
        let ground = &front.sector.land.ground;
        for (man, place) in rank.men.iter().zip(rank.formation.ranks()) {
            let goes = if is_close { free_place(ground, place.at) } else { place.at };
            prop_assert!(man.at.distance(goes) < 0.01);
        }
    }

    /// Whoever falls without a name gets one, and nobody gets the name of someone else.
    #[test]
    fn all_the_dead_and_all_wrecks_get_names(men in 1usize..30, tanks in 1usize..5) {
        let mut front = with_soviets(300.0, 10);
        let at = front.player_at();
        let dead = front.sector.dead_mut();
        dead.lie_at(Side::Soviets, (0..men).map(|_| (Person::default(), at)));
        for _ in 0..tanks {
            let model = Model::T28;
            dead.is_wrecked(Wreck { person: Person::default(), at, faces: 0.0, model });
        }
        front.names_everyone();
        let bodies = front.others_dead().iter().map(|it| it.person);
        let all: Vec<Person> = bodies.chain(wrecks(&front)).collect();
        let different: BTreeSet<Person> = all.iter().copied().collect();
        prop_assert!(all.len() >= men + tanks && different.len() == all.len());
        prop_assert!(!different.contains(&Person::default()));
    }

    /// Someone on his way can be one of those who have just fallen in his new group, but only until the
    /// sector goes on.
    #[test]
    fn whoever_is_on_his_way_can_only_be_among_those_who_have_just_fallen(
        (men, fallen) in (1usize..30, 0usize..10),
        goes_on: bool,
    ) {
        let mut front = with_soviets(300.0, men);
        let formation = front.sector.formation_of_soviets(0);
        let there = Point { east: formation.at.east + 30.0, ..formation.at };
        let dead = front.sector.dead_mut();
        dead.fell(&formation, fallen);
        if goes_on {
            dead.go_on();
        }
        let person = Person::of(7);
        let is_one = dead.fell_on_his_way(Side::Soviets, person, there);
        prop_assert_eq!(is_one, fallen > 0 && !goes_on);
        prop_assert_eq!(front.others_dead().iter().any(|it| it.person == person && it.at == there), is_one);
    }

    /// Whoever is left behind goes on the same way as far as he had meant to go, evenly and upright, and
    /// from where he is.
    #[test]
    fn a_man_goes_on_from_where_he_is_the_way_he_went(
        (east, north) in (-9.0..9.0f32, 1.0..9.0f32),
        (sets_off, takes) in (0.0..0.4f32, 0.2..0.6f32),
        (steps, later) in (0..PIECE, 0..PIECE),
    ) {
        let was = Point { east: 2_000.0, north: 2_000.0 };
        let at = Point { east: was.east + east, north: was.north + north };
        let man = Marcher {
            at,
            sets_off,
            arrives: sets_off + takes,
            before: Stance::Kneels,
            then: Stance::Lies,
            ..Marcher::stands(0, was, 0)
        };
        let here = man.now(steps, 0.0);
        let on = man.goes_on(steps);
        let now = on.now(steps + later, 0.0);
        let part = later as f32 / PIECE as f32;
        prop_assert!((now.east - here.east - part * east).abs() < 0.01);
        prop_assert!((now.north - here.north - part * north).abs() < 0.01);
        prop_assert_eq!(on.stance(steps + later, 0.0), Stance::Up);
        prop_assert_eq!(on.stance(steps + PIECE, 0.0), Stance::Up);
    }

    /// Whoever goes over to another group is who he was, and so is everyone who was there already.
    #[test]
    fn whoever_goes_over_to_another_group_keeps_his_name(goes in 1usize..=10) {
        let mut front = with_two_groups();
        let mut watch = watched(&mut front);
        let names = |front: &Front| -> Vec<Person> {
            names_of_the_soviets(front).into_iter().map(|it| it.0).collect()
        };
        let before = names(&front);
        front.sector.army.groups[1].men -= goes;
        front.sector.army.groups[0].men += goes;
        front.ranks_go_on();
        prop_assert_eq!(look(&mut watch, &mut front, 1), vec![]);
        prop_assert_eq!(names(&front), before);
    }

    /// Everyone who joins a group gets a place that nobody has, and never that of someone who has fallen.
    #[test]
    fn whoever_joins_a_group_gets_a_free_place(
        men in 0usize..20,
        gaps in prop::collection::btree_set(0usize..60, 10..20),
        new in 1usize..10,
    ) {
        let front = with_soviets(300.0, 1);
        let at = front.player_at();
        let mut rank = front.ranks[0].clone();
        rank.formation.gaps = gaps.iter().copied().collect();
        let free = (0..).filter(|place| !gaps.contains(place));
        rank.men = free.take(men).map(|place| Marcher::stands(place, at, 0)).collect();
        rank.is_joined_by(((0..new).map(|it| (Person::of(it as u64 + 1), at)).collect(), vec![]), 0);
        let places: BTreeSet<usize> = rank.men.iter().map(|it| it.place).collect();
        prop_assert_eq!(places.len(), men + new);
        prop_assert!(places.is_disjoint(&gaps));
    }

    /// Those who have left a fight that goes on belong to their group wherever it is now.
    #[test]
    fn whoever_has_left_a_fight_goes_with_his_group(east in 1.0..200.0f32) {
        let mut front = with_departed();
        front.sector.army.groups[0].at.east += east;
        front.ranks_go_on();
        let rank = front.ranks.iter().find(|it| it.who() == (Side::Soviets, 0));
        let rank = rank.expect("they are in the ranks");
        prop_assert_eq!(rank.formation.at, front.sector.soviets()[0].at);
    }

    /// Soviets who are going to attack set out for the place where their attack begins as late as they can to
    /// be there in time, and look at the platoon. Everyone else is where the sector has him.
    #[test]
    fn those_who_attack_next_come_to_where_they_set_out_in_time(
        (metres, right) in (20.0..400.0f32, -100.0..100.0f32),
        (barrage, stays) in (any::<bool>(), prop::bool::weighted(0.1)),
        // They have about the time that they need in most of the cases.
        spare in prop_oneof![3 => -3.0..3.0f32, 1 => -20.0..20.0f32],
        (attacks, follows) in (prop::bool::weighted(0.9), any::<bool>()),
    ) {
        let mut front = with_soviets(metres, 50);
        let at = front.site.point(Spot::new(right, front.site.spot(front.site.line()).z - metres));
        front.sector.army.groups[0].at = at;
        // Another group may be the one that attacks.
        front.met = Some(usize::from(!attacks));
        let mut soviets = front.sector.soviets()[0].as_attackers();
        soviets.drill.follows_the_barrage = follows;
        front.war.is_attacked_by(soviets, barrage);
        if stays {
            let next = front.war.battle().next_wave_at();
            let there = front.site.spot(at);
            front.war.battle.will_meet(next, soviets, there);
        }
        let next = front.war.battle().next_wave_at();
        let here = front.site.spot(at);
        let begins = NEAREST_START + front.war.battle().wave_starts_ahead();
        let there = Spot::new(here.x.clamp(-SIDE, SIDE), begins);
        let steps = (here.distance(there) + spare * SLACK) / ATTACK;
        front.war.goes_on_at(next.saturating_sub(steps.max(1.0) as u64));
        prop_assume!(front.awaits_a_wave());
        let known = front.sector.formation_of_soviets(0);
        let goes = front.formation((Side::Soviets, 0));
        let left = (next - front.war.steps()) as f32 * ATTACK;
        let has_time = left > here.distance(there) + SLACK;
        if !attacks || stays || here.z >= begins || has_time {
            prop_assert_eq!(goes, known);
        } else {
            prop_assert!(front.site.spot(goes.at).distance(there) < 0.01);
            let ahead = front.site.point(Spot::new(there.x, there.z + 10.0));
            prop_assert!((goes.faces - Site::bearing(goes.at, ahead)).cos() > 0.999);
            prop_assert_eq!((goes.men, goes.tanks), (known.men, known.tanks));
        }
        let finns = (Side::Finns, 0);
        prop_assert_eq!(front.formation(finns), front.sector.formation_by_name(finns));
    }

    /// Whoever has run goes on to his rear, until he is at the edge of the map or too far from the player.
    #[test]
    fn runaways_go_on_until_the_edge_of_the_map_or_too_far_away(
        from_the_edge in 0.0..WITHIN,
        in_the_north: bool,
        away in 0.0..2.0 * WITHIN,
        bearing in 0.0..std::f32::consts::TAU,
        is_finnish: bool,
    ) {
        let mut front = with_soviets(350.0, 30);
        let land = front.sector.land;
        let edge = if in_the_north { Terrain::DEPTH as f32 - from_the_edge } else { from_the_edge };
        let line = Point { north: edge, ..front.site.line() };
        front.site = Site::in_the_country(land, line, front.site.facing());
        let here = front.player_at();
        let at = land.ground.within(at_bearing(here, bearing, away));
        let mut rank = front.ranks[0].clone();
        rank.formation.side = if is_finnish { Side::Finns } else { Side::Soviets };
        rank.men = vec![Marcher::stands(0, at, front.sector.steps())];
        front.runaways = vec![rank];
        front.runaways_run_on();
        let to_the_rear = if is_finnish { 1.0 } else { -1.0 };
        let ahead = Point { north: at.north + to_the_rear, ..at };
        let has_ground = land.ground.within(ahead) != at;
        prop_assert_eq!(front.runaways.is_empty(), !has_ground || at.distance(here) > WITHIN);
        for man in front.runaways.iter().flat_map(|it| &it.men) {
            prop_assert!((man.at.north - at.north) * to_the_rear > 0.0);
            prop_assert_eq!(man.at.east, at.east);
        }
    }

    /// Soviets stay in sight as long as one of them is close to the player, but only if they were in sight.
    #[test]
    fn whoever_was_in_sight_stays_in_sight_while_he_is_close(
        aways in prop::collection::vec(0.0..2.0 * STAYS_IN_SIGHT, 1..6),
        bearing in 0.0..std::f32::consts::TAU,
        was_seen: bool,
    ) {
        let front = with_soviets(1_000.0, 30);
        let here = front.player_at();
        let mut rank = front.ranks[0].clone();
        // No Finn sees anything there.
        let nowhere = Point { north: -1_000_000.0, east: -1_000_000.0 };
        prop_assert!(!front.sector.any_finn_sees(nowhere));
        (rank.formation.side, rank.formation.at, rank.is_seen) = (Side::Soviets, nowhere, was_seen);
        let stands = |away: &f32| Marcher::stands(0, at_bearing(here, bearing, *away), 0);
        rank.men = aways.iter().map(stands).collect();
        let is_close = rank.men.iter().any(|it| it.was.distance(here) <= STAYS_IN_SIGHT);
        prop_assert_eq!(front.is_in_sight(&rank), was_seen && is_close);
        rank.formation.side = Side::Finns;
        prop_assert!(front.is_in_sight(&rank));
    }

    /// A shot at someone in the ranks takes him from his own platoon and from no other.
    #[test]
    fn a_shot_at_a_finn_takes_him_from_his_own_platoon(
        which in any::<prop::sample::Index>(),
        man in any::<prop::sample::Index>(),
    ) {
        let mut front = with_soviets(1_000.0, 30);
        let finns = |it: &Others| it.formation.side == Side::Finns && it.formation.men > 0;
        let theirs: Vec<_> = front.others(0.0).into_iter().filter(finns).collect();
        let theirs = &theirs[which.index(theirs.len())].formation;
        let left = |front: &Front| {
            let platoons = front.sector.every_platoon();
            platoons.map(|it| front.sector.platoon(it).men).collect::<Vec<_>>()
        };
        let mut expected = left(&front);
        let its = (theirs.number / PLATOONS, theirs.number % PLATOONS);
        let of_all = front.sector.every_platoon().position(|it| it == its);
        expected[of_all.expect("it is one of them")] -= 1;
        front.others_lose(theirs.hit(man.index(theirs.men)));
        prop_assert_eq!(left(&front), expected);
    }

    /// Whoever sees a group counts those who are there, whatever the sector knows by now.
    #[test]
    fn a_group_is_as_large_as_those_who_are_in_it(
        men in 0usize..30,
        tanks in 0usize..5,
        known in (0usize..30, 0usize..5),
    ) {
        let mut rank = with_soviets(350.0, 30).ranks[0].clone();
        let at = rank.formation.at;
        let stand = |all: usize| (0..all).map(|place| Marcher::stands(place, at, 0)).collect();
        (rank.men, rank.tanks) = (stand(men), stand(tanks));
        (rank.formation.men, rank.formation.tanks) = known;
        let seen = rank.at(0, 0.0).formation;
        prop_assert_eq!((seen.men, seen.tanks), (men, tanks));
        prop_assert_eq!((seen.stand.len(), seen.tanks_stand.len()), (men, tanks));
    }

    /// Not even if the second had the place in his group that the first had before him.
    #[test]
    fn two_who_ran_from_one_group_never_have_the_same_place(
        place in 0usize..50,
        further in 0usize..10,
    ) {
        let mut front = with_soviets(350.0, 30);
        let mut before = front.ranks[..1].to_vec();
        let at = before[0].formation.at;
        for (number, place) in [(1, place + further), (2, place)] {
            let person = Person::of(number);
            before[0].men = vec![Marcher { person, ..Marcher::stands(place, at, 0) }];
            front.runs_off(&before, person, at);
        }
        let ran = front.runaways.iter().flat_map(|it| &it.men);
        let ran: BTreeSet<(Person, usize)> = ran.map(|it| (it.person, it.place)).collect();
        let places: BTreeSet<usize> = ran.iter().map(|it| it.1).collect();
        prop_assert_eq!((ran.len(), places.len()), (2, 2));
    }
}
