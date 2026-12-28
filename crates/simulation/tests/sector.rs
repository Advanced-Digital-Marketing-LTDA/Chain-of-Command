mod common;

use common::{HOUR, MINUTE, seeds};
use proptest::prelude::*;
use simulation::{
    Alert, Answer, Carrier, Claim, Ending, General, Ground, Mission, Place, Post, Punishment,
    Relations, Report, Sector, SectorCommand, Session, Side, Sighting, Task, Terrain, Unit,
    UnitBattle, Victory,
};

/// Woods far behind the line, where nobody fights.
const QUIET: Place = at(6_500, 5_300);
const DAY: u64 = 24 * HOUR;
/// Where the companies start.
const RIGHT: usize = 3;
const RESERVE: usize = 5;

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

fn metres(a: Place, b: Place) -> f32 {
    let (east, north) = ((a.east - b.east) as f32, (a.north - b.north) as f32);
    east.hypot(north)
}

fn relations(change: impl Fn(&mut Relations)) -> Relations {
    let mut relations = *Sector::new(1).relations();
    change(&mut relations);
    relations
}

fn order(sector: &mut Sector, unit: usize, task: Task) {
    sector.command(SectorCommand::Order { unit, task });
}

fn play(sector: &mut Sector, steps: u64) {
    for _ in 0..steps {
        sector.step();
    }
}

/// The first Soviets have set out by now, but nobody has been attacked yet.
fn at_dawn(mut sector: Sector) -> Sector {
    play(&mut sector, 7 * HOUR + 15 * MINUTE);
    sector
}

fn morning(seed: u64) -> Sector {
    at_dawn(Sector::new(seed))
}

/// Plays on until this holds or the day ends. Returns whether it held.
fn play_until(sector: &mut Sector, done: impl Fn(&Sector) -> bool) -> bool {
    while !done(sector) {
        if sector.ending().is_some() {
            return false;
        }
        sector.step();
    }
    true
}

fn play_out(sector: &mut Sector) -> Ending {
    play_until(sector, |_| false);
    sector.ending().unwrap()
}

fn all_reports(sector: &Sector) -> impl Iterator<Item = &Report> {
    let units = sector.units().iter();
    units.flat_map(|unit| unit.dispatches().reports())
}

/// Where the Soviets closest to the right company are.
fn nearest_to_the_right(sector: &Sector) -> Place {
    let line = sector.units()[RIGHT].platoons()[1].place();
    let places = sector.soviets().iter().map(|group| group.place());
    places
        .min_by(|&a, &b| metres(a, line).total_cmp(&metres(b, line)))
        .unwrap()
}

/// The Soviets lost while the guns fire here, and in the same time when they don't.
fn losses_with_and_without_shells(sector: Sector, target: Place) -> (usize, usize) {
    let losses = |mut sector: Sector| {
        let before = soviets_standing(&sector);
        play(&mut sector, 21 * MINUTE);
        before - soviets_standing(&sector)
    };
    let mut shelled = sector.clone();
    shelled.command(SectorCommand::Shell(target));
    (losses(shelled), losses(sector))
}

#[test]
fn afraid_commanders_lie_and_calm_ones_do_not() {
    let lies = |fear: i32| -> usize {
        let days = (0..20).map(|seed| {
            let mut sector = Sector::on(seed, relations(|relations| relations.fear = fear));
            play_out(&mut sector);
            sector.units().iter().map(Unit::lies).sum::<usize>()
        });
        days.sum()
    };
    assert_eq!(lies(20), 0);
    assert!(lies(100) > 100);
}

#[test]
fn a_punished_commander_is_replaced_and_the_others_are_not() {
    for (command, fear, trust) in [
        (SectorCommand::RemoveCommander(2), 15, 40),
        (SectorCommand::ExecuteCommander(2), 35, 20),
    ] {
        let mut sector = Sector::new(5);
        let before: Vec<_> = sector.units().iter().map(Unit::officer).collect();
        sector.command(command);
        let relations = *sector.relations();
        assert_eq!((relations.fear, relations.trust), (fear, trust));
        assert!(sector.units()[2].awaits_a_replacement());
        sector.command(SectorCommand::ExecuteCommander(2));
        assert_eq!(*sector.relations(), relations);
        play(&mut sector, 35 * MINUTE);
        assert!(!sector.units()[2].awaits_a_replacement());
        for (unit, before) in before.into_iter().enumerate() {
            assert_eq!(sector.units()[unit].officer() == before, unit != 2);
        }
    }
}

#[test]
fn a_general_out_of_favour_gets_no_new_men() {
    let men = |standing: i32| -> usize {
        let days = (0..12).map(|seed| {
            let mut sector = Sector::on(seed, relations(|relations| relations.standing = standing));
            play_out(&mut sector);
            sector.next_day();
            // A Replacement for a general who was removed is not out of favour.
            let is_the_same = (sector.relations().standing < 35) == (standing < 35);
            let arrived = sector.arrived().filter(|_| is_the_same);
            arrived.map_or(0, |arrived| arrived.men)
        });
        days.sum()
    };
    assert_eq!(men(20), 0);
    assert!(men(60) > 200);
}

#[test]
fn holding_fewer_roads_and_supply_points_brings_fewer_shells_and_men() {
    // The men who came, and the most that could have.
    let (mut came, mut most) = (0.0, 0.0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        assert_eq!((sector.supply(), sector.arrived()), (1.0, None));
        let mut lost = Vec::new();
        for _ in 0..4 {
            play_out(&mut sector);
            let (supply, shells) = (sector.supply(), sector.guns().shells());
            lost.push(sector.losses_today());
            if !sector.next_day() {
                break;
            }
            let arrived = sector.arrived().unwrap();
            assert_eq!(arrived.shells, (1_200.0 * supply) as usize);
            assert_eq!(sector.guns().shells(), shells + arrived.shells);
            came += arrived.men as f32;
            most += lost.iter().sum::<usize>() as f32 / 4.0 * supply;
        }
    }
    assert!((0.9 * most..1.05 * most).contains(&came), "{came} {most}");
}

/// Everyone goes for the Soviet guns, and then for the road that supplies them. Our own guns fire there
/// until the first of them are close.
fn counterattack(sector: &mut Sector) {
    while sector.ending().is_none() {
        if sector.steps().is_multiple_of(2 * HOUR) {
            let next = sector.holders().find(|(point, holder)| {
                point.is_major && (point.belongs_to, *holder) == (Side::Soviets, Side::Soviets)
            });
            let target = next.unwrap().0.place;
            let mut platoons = sector.units().iter().flat_map(Unit::platoons);
            let is_close = |at: Place| metres(at, target) < 1_200.0;
            if !platoons.any(|it| it.men() > 0 && is_close(it.place())) {
                for _ in 0..4 {
                    sector.command(SectorCommand::Shell(target));
                }
            }
            for unit in 0..6 {
                order(sector, unit, Task::Attack(target));
            }
        }
        sector.step();
    }
}

#[test]
fn the_finns_win_once_they_hold_the_soviet_guns_and_road() {
    let mut won = 0;
    for seed in 0..40 {
        let mut sector = commanded_well(seed, 2);
        for _ in 0..3 {
            counterattack(&mut sector);
            if !sector.next_day() {
                break;
            }
        }
        if sector.winner() == Some(Side::Finns) {
            let mut majors = sector.holders().filter(|(point, _)| point.is_major);
            let of_theirs = majors
                .all(|(point, holder)| point.belongs_to == Side::Finns || holder == Side::Finns);
            match sector.victory().unwrap() {
                Victory::Points => assert!(of_theirs),
                Victory::WipedOut => assert_eq!(soviets_standing(&sector), 0),
                Victory::CalledOff => assert_eq!(sector.nights_held(), 5),
                Victory::Surrender => assert!((1..200).contains(&soviets_standing(&sector))),
            }
            won += 1;
        }
    }
    // It can be done, but not by just running at them.
    assert!((2..20).contains(&won), "{won}");
}

#[test]
fn men_see_less_far_at_night() {
    // The farthest that anyone has seen enemies without tanks, by day and by night.
    let mut farthest = [0.0_f32; 2];
    for seed in 0..16 {
        let mut sector = Sector::on(seed, relations(|relations| relations.fear = 0));
        for _ in 0..3 {
            while sector.ending().is_none() {
                sector.step();
                let now = sector.steps();
                let Some(night) = is_night(now) else {
                    continue;
                };
                for unit in sector.units() {
                    let new = unit.dispatches().reports().iter();
                    for report in new.filter(|report| report.written_at == now) {
                        if let Claim::Spotted(seen) = report.written.claim
                            && seen.tanks == 0
                        {
                            let platoons = unit.platoons().iter().filter(|it| it.men() > 0);
                            let near = platoons.map(|it| metres(it.place(), seen.at));
                            let far = &mut farthest[usize::from(night)];
                            *far = far.max(near.fold(f32::MAX, f32::min));
                        }
                    }
                }
            }
            if !sector.next_day() {
                break;
            }
        }
    }
    let [day, night] = farthest;
    assert!(day > 1.5 * night && night > 0.0, "{farthest:?}");
}

/// Nothing around sunrise and sunset.
fn is_night(steps: u64) -> Option<bool> {
    match steps % DAY / HOUR {
        9..=15 => Some(false),
        0..=7 | 17..=23 => Some(true),
        _ => None,
    }
}

/// How many platoons have started to run in the first two days, and how many came back.
fn runs_and_returns(trust: i32) -> (usize, usize) {
    let (mut ran, mut back) = (0, 0);
    for seed in 0..24 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = trust));
        let mut fled = [false; 18];
        for _ in 0..2 {
            while sector.ending().is_none() {
                sector.step();
                let platoons = sector.units().iter().flat_map(Unit::platoons);
                for (platoon, fled) in platoons.zip(&mut fled) {
                    if platoon.flees() && !*fled {
                        assert!(!platoon.is_fighting());
                        ran += 1;
                    } else if *fled && !platoon.flees() && platoon.men() > 0 {
                        assert!(platoon.morale() >= 45.0, "{}", platoon.morale());
                        back += 1;
                    }
                    *fled = platoon.flees();
                }
            }
            sector.next_day();
            // New men who fill a platoon up at midnight haven't run.
            let platoons = sector.units().iter().flat_map(Unit::platoons);
            for (platoon, fled) in platoons.zip(&mut fled) {
                *fled = platoon.flees();
            }
        }
    }
    (ran, back)
}

#[test]
fn platoons_run_when_their_morale_breaks_and_come_back_once_they_are_calm() {
    let (ran, back) = runs_and_returns(50);
    assert!(ran > 20 && back > 5 && back <= ran, "{ran} {back}");
    // Those who trust whoever leads them run less.
    let (without_trust, _) = runs_and_returns(0);
    assert!(without_trust > ran, "{without_trust} {ran}");
}

#[test]
fn a_company_whose_men_ran_says_so_and_its_commander_is_not_guilty() {
    let (mut told, mut innocent) = (0, 0);
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        play_out(&mut sector);
        for unit in 0..6 {
            if has_written(&sector, unit, Claim::MenRan) {
                told += 1;
                let gave_up = has_written(&sector, unit, Claim::Withdrawing);
                assert!(gave_up || !sector.units()[unit].disobeyed());
                innocent += usize::from(!gave_up);
            }
        }
    }
    assert!(told > 10 && innocent > 5, "{told} {innocent}");
}

#[test]
fn the_next_day_goes_on_exactly_where_the_last_one_ended() {
    let mut gone_on = 0;
    for seed in 0..20 {
        let mut sector = Sector::new(seed);
        assert!(!sector.next_day());
        sector.command(SectorCommand::RemoveCommander(5));
        play_out(&mut sector);
        if sector.winner().is_some() {
            assert!(!sector.next_day());
            continue;
        }
        assert_eq!(sector.steps(), DAY);
        let evening = sector.clone();
        let verdict = sector.verdict().unwrap();
        assert!(sector.next_day());
        assert_eq!(sector.steps(), DAY);
        assert_eq!(sector.ending(), None);
        // New men raise platoons again that were gone.
        let standing = evening.units().iter().flat_map(Unit::platoons);
        for (platoon, now) in standing.zip(places_of(&sector)) {
            assert!(platoon.men() == 0 || platoon.place() == now);
        }
        assert!(sector.holders().eq(evening.holders()));
        assert!(sector.known_holders().eq(evening.holders()));
        assert_eq!(sector.losses(), evening.losses());
        assert_eq!(sector.losses_today(), 0);
        assert_eq!(sector.soviet_losses(), evening.soviet_losses());
        assert_eq!(sector.soviet_losses_today(), 0);
        let men = sector.arrived().unwrap().men;
        assert_eq!(sector.standing(), evening.standing() + men);
        assert_eq!(sector.relations().fear, 15);
        if verdict.punishment != Some(Punishment::Removal) {
            let before = evening.relations().standing;
            assert_eq!(sector.relations().standing, before + verdict.standing);
        }
        for (before, after) in evening.units().iter().zip(sector.units()) {
            let record = |unit: &Unit| unit.officer().service_record;
            assert_eq!(record(before), record(after));
        }
        gone_on += 1;
    }
    assert!(gone_on > 10, "{gone_on}");
}

/// The major Strategic Points of the Finns that the Soviets hold.
fn majors_lost(sector: &Sector) -> usize {
    let of_the_finns = sector
        .holders()
        .filter(|(point, _)| point.is_major && point.belongs_to == Side::Finns);
    of_the_finns
        .filter(|(_, holder)| *holder == Side::Soviets)
        .count()
}

/// Plays whole days until a side wins, for at most this many. Returns the winner.
fn play_days(sector: &mut Sector, days: usize) -> Option<Side> {
    for _ in 0..days {
        play_out(sector);
        if !sector.next_day() {
            break;
        }
    }
    sector.winner()
}

/// Whoever is left without a major Strategic Point or without men has lost.
#[test]
fn the_battle_lasts_for_days_until_a_side_has_lost_everything() {
    let mut steps = 0;
    for seed in 0..12 {
        let mut sector = Sector::new(seed);
        let winner = play_days(&mut sector, 20);
        assert_eq!(winner, Some(Side::Soviets), "nobody commanded the Finns");
        steps += sector.steps();
        assert!(sector.standing() == 0 || majors_lost(&sector) == 2);
        // Nothing goes on after that.
        let over = sector.clone();
        sector.step();
        assert_eq!(sector.ending(), over.ending());
        assert!(!sector.next_day());
    }
    assert!(steps > 12 * 2 * DAY, "{steps}");
}

fn places_of(sector: &Sector) -> Vec<Place> {
    let platoons = sector.units().iter().flat_map(Unit::platoons);
    platoons.map(|platoon| platoon.place()).collect()
}

/// How far the middle platoon of this company is from a place.
fn distance(sector: &Sector, unit: usize, from: Place) -> f32 {
    metres(sector.units()[unit].platoons()[1].place(), from)
}

fn has_written(sector: &Sector, unit: usize, claim: Claim) -> bool {
    let mut reports = sector.units()[unit].dispatches().reports().iter();
    reports.any(|report| report.written.claim == claim)
}

fn soviets_standing(sector: &Sector) -> usize {
    sector.soviets().iter().map(|group| group.men()).sum()
}

#[test]
fn the_map_has_the_real_ground_of_summa() {
    let terrain = Terrain::summa();
    for (place, ground) in [
        (Terrain::SUMMA_VILLAGE, Ground::Village),
        (at(4_500, 2_700), Ground::Ice),
        (at(6_800, 2_500), Ground::Swamp),
        (at(2_600, 2_000), Ground::Open),
        (at(3_920, 50), Ground::Road),
        (at(1_800, 5_000), Ground::Woods),
        // Roads run over swamps and fields.
        (at(5_730, 1_650), Ground::Road),
    ] {
        assert_eq!(terrain.ground_at(place), ground, "{place:?}");
    }
}

#[test]
fn the_day_starts_with_eighteen_platoons_where_headquarters_thinks_they_are() {
    let sector = Sector::new(1);
    assert_eq!(sector.units().len(), 6);
    for unit in sector.units() {
        assert_eq!((unit.men(), unit.standing()), (120, 120));
        let real = unit.platoons().iter().map(|it| Some(it.place()));
        let believed = unit.believed_at(0);
        assert_eq!(believed.written_at, 0);
        assert!(real.eq(believed.platoons));
        // A company stands side by side, in one of the prepared lines.
        let [a, b, c] = believed.platoons.map(Option::unwrap);
        assert!((metres(a, b) - 350.0).abs() < 5.0 && (metres(b, c) - 350.0).abs() < 5.0);
    }
}

#[test]
fn a_company_goes_where_it_is_sent_and_the_map_changes_once_its_report_is_in() {
    let mut arrived = 0;
    for seed in 0..30 {
        let mut sector = Sector::new(seed);
        let start = sector.units()[RESERVE].platoons()[1].place();
        order(&mut sector, RESERVE, Task::Defend(QUIET));
        play(&mut sector, 4 * MINUTE - 1);
        assert!(distance(&sector, RESERVE, start) < 1.0);
        let there = |sector: &Sector| has_written(sector, RESERVE, Claim::InPosition);
        assert!(play_until(&mut sector, there));
        assert!(distance(&sector, RESERVE, QUIET) < 300.0);
        let report = *sector.units()[RESERVE]
            .dispatches()
            .reports()
            .last()
            .unwrap();
        let now = sector.steps();
        assert_eq!(report.written_at, now);
        // About 2.4 km through the woods on skis, after the Staff has passed the Order on.
        assert!((20 * MINUTE..HOUR).contains(&now), "{}", now / MINUTE);
        let believed = |sector: &Sector| {
            let at = sector.units()[RESERVE].believed_at(sector.steps());
            at.platoons[1].unwrap()
        };
        assert!(metres(believed(&sector), QUIET) > 1_000.0);
        play(&mut sector, report.arrives_at.min(DAY) - now);
        if !report.is_lost() && report.mistake.is_none() {
            assert_eq!(
                believed(&sector),
                sector.units()[RESERVE].platoons()[1].place()
            );
            arrived += 1;
        }
    }
    assert!(arrived > 15, "{arrived}");
}

#[test]
fn companies_move_faster_on_a_road() {
    let takes = |to: Place| -> u64 {
        let days = (0..10).map(|seed| {
            let mut sector = Sector::new(seed);
            order(&mut sector, RESERVE, Task::Defend(Terrain::LAHDE));
            let near = |sector: &Sector| has_written(sector, RESERVE, Claim::InPosition);
            assert!(play_until(&mut sector, near));
            order(&mut sector, RESERVE, Task::Defend(to));
            let from = sector.units()[RESERVE].platoons()[1].place();
            let left = |sector: &Sector| distance(sector, RESERVE, from) > 1.0;
            assert!(play_until(&mut sector, left));
            let began = sector.steps();
            let there = |sector: &Sector| distance(sector, RESERVE, to) < 300.0;
            assert!(play_until(&mut sector, there));
            sector.steps() - began
        });
        days.sum()
    };
    // Both are 1.9 km from Lähde: one along the road to the north, and one through the woods.
    let (road, woods) = (takes(at(5_090, 5_950)), takes(at(6_580, 4_250)));
    assert!(road * 5 < woods * 4, "{road} {woods}");
}

#[test]
fn a_company_told_to_withdraw_leaves_the_line_and_is_not_guilty() {
    let mut left = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, RIGHT, Task::WithdrawTo(QUIET));
        let away = |sector: &Sector| distance(sector, RIGHT, QUIET) < 300.0;
        if play_until(&mut sector, away) && !sector.units()[RIGHT].disobeyed() {
            left += 1;
        }
    }
    assert!(left > 25, "{left}");
}

#[test]
fn a_company_that_is_withdrawing_goes_where_the_newest_order_sends_it() {
    let (mut redirected, elsewhere) = (0, at(5_000, 5_300));
    for seed in 0..30 {
        let mut sector = Sector::new(seed);
        order(&mut sector, RIGHT, Task::WithdrawTo(QUIET));
        let start = sector.units()[RIGHT].platoons()[1].place();
        let leaves = |sector: &Sector| distance(sector, RIGHT, start) > 100.0;
        assert!(play_until(&mut sector, leaves));
        order(&mut sector, RIGHT, Task::WithdrawTo(elsewhere));
        let settles = |sector: &Sector| {
            distance(sector, RIGHT, QUIET) < 300.0 || distance(sector, RIGHT, elsewhere) < 300.0
        };
        assert!(play_until(&mut sector, settles));
        redirected += usize::from(distance(&sector, RIGHT, elsewhere) < 300.0);
    }
    assert!(redirected > 20, "{redirected}");
}

#[test]
fn a_company_that_attacks_kills_soviets_who_gather_in_the_woods() {
    let killed = |task: fn(Place) -> Task| -> usize {
        let days = (0..40).map(|seed| {
            let mut sector = morning(seed);
            play(&mut sector, 45 * MINUTE);
            let nearest = nearest_to_the_right(&sector);
            let before = soviets_standing(&sector);
            order(&mut sector, RIGHT, task(nearest));
            play(&mut sector, 25 * MINUTE);
            before - soviets_standing(&sector)
        });
        days.sum()
    };
    let (attack, stay) = (killed(Task::Attack), killed(|_| Task::SendReport));
    assert!(attack > stay + 100, "{attack} {stay}");
}

#[test]
fn a_company_that_is_beaten_back_says_so_and_is_not_in_position() {
    let (mut beaten, mut arrived) = (0, 0);
    for seed in 0..40 {
        let mut sector = at_dawn(Sector::on(seed, relations(|relations| relations.fear = 0)));
        play(&mut sector, 60 * MINUTE);
        let target = at(5_400, 1_700);
        order(&mut sector, RESERVE, Task::Attack(target));
        while sector.ending().is_none() {
            sector.step();
            let now = sector.steps();
            let unit = &sector.units()[RESERVE];
            let Some(report) = unit.dispatches().reports().last() else {
                continue;
            };
            if report.written_at != now {
                continue;
            }
            match report.written.claim {
                Claim::AttackFailed => beaten += 1,
                Claim::InPosition if !unit.disobeyed() => {
                    let mut platoons = unit.platoons().iter();
                    assert!(platoons.all(|it| it.men() == 0 || metres(it.place(), target) < 700.0));
                    arrived += 1;
                }
                _ => {}
            }
        }
    }
    assert!(beaten > 5 && arrived > 5, "{beaten} {arrived}");
}

#[test]
fn shells_fall_on_whoever_is_there() {
    let line = at(3_100, 2_310);
    let mut hit_our_own = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        sector.command(SectorCommand::Shell(line));
        let mission = sector.guns().missions()[0];
        assert_eq!(mission.at, line);
        assert!((4 * MINUTE..=12 * MINUTE).contains(&mission.begins_at));
        play(&mut sector, mission.begins_at - 1);
        assert_eq!(sector.hit_by_our_guns(), 0);
        play(&mut sector, 6 * MINUTE);
        assert!(sector.guns().missions().is_empty());
        assert_eq!(sector.losses(), sector.hit_by_our_guns());
        hit_our_own += usize::from(sector.hit_by_our_guns() > 0);

        // The same shells on empty woods hurt nobody.
        let mut elsewhere = Sector::new(seed);
        elsewhere.command(SectorCommand::Shell(QUIET));
        play(&mut elsewhere, mission.begins_at + 6 * MINUTE);
        assert_eq!(elsewhere.losses(), 0);
    }
    assert!(hit_our_own > 3, "{hit_our_own}");
}

#[test]
fn shells_run_out_and_missions_wait_for_each_other() {
    let mut sector = Sector::new(2);
    let missions = sector.guns().shells() / Mission::SHELLS;
    for _ in 0..missions + 3 {
        sector.command(SectorCommand::Shell(QUIET));
    }
    assert_eq!(sector.guns().shells(), 0);
    let begins: Vec<u64> = sector
        .guns()
        .missions()
        .iter()
        .map(|it| it.begins_at)
        .collect();
    assert_eq!(begins.len(), missions);
    assert!(begins.windows(2).all(|two| two[1] >= two[0] + 5 * MINUTE));
    play(&mut sector, begins[0]);
    let firing = |sector: &Sector| {
        let missions = sector.guns().missions().iter();
        missions.filter(|it| it.is_firing(sector.steps())).count()
    };
    assert_eq!(firing(&sector), 1);
    play_out(&mut sector);
    assert!(sector.next_day());
    assert!(sector.guns().shells() > 0);
}

#[test]
fn shells_on_soviets_who_gather_kill_and_delay_them() {
    let (mut killed, mut spared) = (0, 0);
    for seed in 0..60 {
        let mut sector = morning(seed);
        play(&mut sector, 40 * MINUTE);
        let target = nearest_to_the_right(&sector);
        let losses = losses_with_and_without_shells(sector, target);
        killed += losses.0;
        spared += losses.1;
    }
    assert!(killed > spared + 400, "{killed} {spared}");
}

#[test]
fn a_cut_wire_leaves_the_radio_until_engineers_mend_it() {
    let (mut asked, mut mended) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        assert!((0..6).all(|unit| sector.carrier(unit) == Carrier::Telephone));
        let cut = |sector: &Sector| {
            has_written(sector, RIGHT, Claim::NeedEngineers)
                && sector.carrier(RIGHT) != Carrier::Telephone
        };
        if !play_until(&mut sector, cut) {
            continue;
        }
        asked += 1;
        sector.command(SectorCommand::SendEngineers(RIGHT));
        let sent = sector.steps();
        let mended_again = |sector: &Sector| sector.carrier(RIGHT) == Carrier::Telephone;
        // Without its middle platoon, the commander goes to another one, near another telephone.
        let is_there = |sector: &Sector| sector.units()[RIGHT].platoons()[1].men() > 0;
        if play_until(&mut sector, mended_again) && is_there(&sector) {
            let took = sector.steps() - sent;
            assert!(took >= 25 * MINUTE, "{took}");
            mended += 1;
        }
    }
    assert!(asked > 10 && mended > 5, "{asked} {mended}");
}

#[test]
fn a_company_away_from_its_wire_uses_the_radio() {
    let mut sector = Sector::new(1);
    order(&mut sector, RESERVE, Task::Defend(QUIET));
    let away = |sector: &Sector| distance(sector, RESERVE, QUIET) < 300.0;
    assert!(play_until(&mut sector, away));
    assert_ne!(sector.carrier(RESERVE), Carrier::Telephone);
}

#[test]
fn sightings_are_near_real_soviets_but_not_exact() {
    let (mut seen, mut exact) = (0, 0);
    for seed in 0..12 {
        let mut sector = Sector::on(seed, relations(|relations| relations.fear = 0));
        while sector.ending().is_none() {
            sector.step();
            let now = sector.steps();
            let new = all_reports(&sector).filter(|report| report.written_at == now);
            for report in new {
                let Claim::Spotted(Sighting { at, men, .. }) = report.written.claim else {
                    continue;
                };
                let near = sector.soviets().iter();
                let near: Vec<_> = near.filter(|it| metres(it.place(), at) < 700.0).collect();
                let there: usize = near.iter().map(|group| group.men()).sum();
                // A bad reporter guesses up to 62.5% too high, and an average one 50%.
                assert!(men <= there * 13 / 8 + 5, "{men} {there}");
                seen += 1;
                exact += usize::from(near.iter().any(|group| group.place() == at));
            }
        }
    }
    assert!(seen > 200 && exact * 20 < seen, "{seen} {exact}");
}

#[test]
fn the_map_shows_enemies_from_reports_of_the_last_hour() {
    // Tanks that have left their infantry are never the same enemies as infantry.
    let are_the_same = |one: &Sighting, other: &Sighting| {
        (one.men == 0) == (other.men == 0) && metres(one.at, other.at) <= 400.0
    };
    let (mut shown, mut superseded) = (0, 0);
    let mut sector = Sector::new(6);
    assert!(sector.known_enemies().is_empty());
    while sector.ending().is_none() {
        play(&mut sector, 5 * MINUTE);
        let now = sector.steps();
        let known = sector.known_enemies();
        let reported: Vec<Sighting> = all_reports(&sector)
            .filter(|report| report.has_arrived(now) && now < report.written_at + HOUR)
            .filter_map(|report| report.read.claim.sighting())
            .collect();
        assert!(known.iter().all(|enemy| reported.contains(enemy)));
        for (index, one) in known.iter().enumerate() {
            let mut others = known[index + 1..].iter();
            assert!(others.all(|other| !are_the_same(one, other)));
        }
        // Whatever isn't shown has a newer sighting close by.
        for seen in &reported {
            let mut newer = known.iter().filter(|it| it.seen_at >= seen.seen_at);
            assert!(newer.any(|other| are_the_same(seen, other)));
        }
        shown += known.len();
        superseded += reported.len() - known.len();
    }
    assert!(shown > 50 && superseded > 10, "{shown} {superseded}");
}

#[test]
fn the_dead_and_destroyed_are_counted_for_the_end_of_the_day() {
    let mut sector = Sector::new(6);
    let total = |sector: &Sector| {
        let groups = sector.soviets().iter();
        groups.fold((0, 0), |(men, tanks), it| {
            (men + it.men(), tanks + it.tanks())
        })
    };
    let (men, tanks) = total(&sector);
    play_out(&mut sector);
    let (men_left, tanks_left) = total(&sector);
    let fallen: usize = sector.soviet_losses();
    let destroyed: usize = sector.tanks_destroyed();
    assert_eq!((fallen, destroyed), (men - men_left, tanks - tanks_left));
    assert!(fallen > 500 && destroyed > 0);
}

#[test]
fn only_news_interrupts_the_general() {
    let (mut interruptions, mut arrived) = (0, 0);
    let mut sector = Sector::new(3);
    order(&mut sector, 4, Task::Defend(Terrain::SUMMA_VILLAGE));
    order(&mut sector, RESERVE, Task::SendReport);
    while sector.ending().is_none() {
        let alerts = sector.step().into_iter();
        let told = alerts
            .filter(|alert| *alert == Alert::ReportArrived)
            .count();
        let now = sector.steps();
        let new: Vec<Claim> = all_reports(&sector)
            .filter(|report| report.arrives_at == now && !report.is_lost())
            .map(|report| report.read.claim)
            .collect();
        let quiet =
            |claim: &&Claim| matches!(claim, Claim::Received(Answer::Obey) | Claim::AllQuiet);
        let sightings = new.iter().filter(|it| matches!(it, Claim::Spotted(_)));
        let quiet = new.iter().filter(quiet).count();
        // Sightings interrupt only if Headquarters didn't know of these enemies.
        let least = new.len() - quiet - sightings.count();
        assert!((least..=new.len() - quiet).contains(&told));
        interruptions += told;
        arrived += new.len();
    }
    assert!(
        interruptions > 20 && interruptions * 5 < arrived * 4,
        "{interruptions} {arrived}"
    );
    assert!(has_written(&sector, 4, Claim::Received(Answer::Obey)));
    assert!(!has_written(
        &sector,
        RESERVE,
        Claim::Received(Answer::Obey)
    ));
}

#[test]
fn an_older_order_changes_nothing_once_a_newer_one_is_there() {
    let mut overtaken = 0;
    for seed in seeds() {
        let mut sector = Sector::new(seed);
        order(&mut sector, RESERVE, Task::Defend(at(500, 5_000)));
        order(&mut sector, RESERVE, Task::Defend(QUIET));
        play(&mut sector, 16 * MINUTE);
        let orders = sector.units()[RESERVE].dispatches().orders();
        if orders[1].arrives_at > orders[2].arrives_at {
            // Only the newer one is confirmed.
            let reports = sector.units()[RESERVE].dispatches().reports().iter();
            let confirmed =
                |report: &&Report| report.written.claim == Claim::Received(Answer::Obey);
            assert_eq!(reports.filter(confirmed).count(), 1);
            assert!(play_until(&mut sector, |sector| {
                has_written(sector, RESERVE, Claim::InPosition)
            }));
            assert!(distance(&sector, RESERVE, QUIET) < 300.0);
            overtaken += 1;
        }
        if overtaken > 5 {
            return;
        }
    }
    panic!("{overtaken}");
}

#[test]
fn commanders_refuse_without_trust_and_stay_where_they_are() {
    let (mut refused, mut went) = (0, 0);
    for seed in 0..100 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 10));
        order(&mut sector, 4, Task::Defend(QUIET));
        let start = sector.units()[4].platoons()[1].place();
        play(&mut sector, 17 * MINUTE);
        let unit = &sector.units()[4];
        let is_there = distance(&sector, 4, start) < 1.0;
        let refuses = unit.dispatches().answer() == Some(Answer::Refuse);
        assert_eq!((unit.disobeyed(), is_there), (refuses, refuses));
        if refuses {
            refused += 1;
        } else {
            went += 1;
        }
    }
    assert!(refused > 30 && went > 20, "{refused} {went}");
}

#[test]
fn a_commander_who_refuses_to_withdraw_stays_through_the_first_losses() {
    let mut stayed = 0;
    for seed in 0..60 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 0));
        order(&mut sector, RIGHT, Task::WithdrawTo(QUIET));
        play(&mut sector, 17 * MINUTE);
        let unit = &sector.units()[RIGHT];
        if unit.dispatches().answer() != Some(Answer::Refuse) {
            continue;
        }
        let start = unit.platoons()[1].place();
        // Falling back takes the whole company along.
        let leaves = |sector: &Sector| {
            let mut platoons = sector.units()[RIGHT].platoons().iter();
            platoons.all(|it| it.men() == 0 || it.place().north > start.north + 400)
        };
        play_until(&mut sector, leaves);
        let unit = &sector.units()[RIGHT];
        let ran = has_written(&sector, RIGHT, Claim::MenRan);
        assert!(
            !leaves(&sector) || ran || unit.losses() * 5 > unit.men(),
            "{seed}"
        );
        stayed += usize::from(unit.losses() * 10 >= unit.men());
    }
    assert!(stayed > 10, "{stayed}");
}

#[test]
fn a_refused_order_is_followed_once_the_commander_is_gone() {
    let mut followed = 0;
    for seed in 0..40 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 10));
        order(&mut sector, RESERVE, Task::Defend(QUIET));
        play(&mut sector, 17 * MINUTE);
        if sector.units()[RESERVE].dispatches().answer() != Some(Answer::Refuse) {
            continue;
        }
        sector.command(SectorCommand::RemoveCommander(RESERVE));
        let there = |sector: &Sector| distance(sector, RESERVE, QUIET) < 300.0;
        assert!(play_until(&mut sector, there));
        followed += 1;
    }
    assert!(followed > 10, "{followed}");
}

#[test]
fn whoever_left_the_line_against_orders_is_guilty() {
    let (mut guilty, mut innocent) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        play_out(&mut sector);
        for unit in 0..4 {
            let mut sector = sector.clone();
            let disobeyed = sector.units()[unit].disobeyed();
            assert!(!disobeyed || has_written(&sector, unit, Claim::Withdrawing));
            let before = sector.relations().standing;
            sector.command(SectorCommand::ExecuteCommander(unit));
            let lost = before - sector.relations().standing;
            assert_eq!(lost, if disobeyed { 0 } else { 20 });
            if disobeyed {
                guilty += 1;
            } else {
                innocent += 1;
            }
        }
    }
    assert!(guilty > 5 && innocent > 100, "{guilty} {innocent}");
}

#[test]
fn a_day_is_lost_when_a_major_point_is() {
    let (mut held, mut lost) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        let ending = play_out(&mut sector);
        let taken = majors_lost(&sector) > 0;
        assert_eq!(ending, if taken { Ending::Overrun } else { Ending::Held });
        if taken {
            lost += 1;
        } else {
            held += 1;
        }
    }
    assert!(held > 5 && lost > 5, "{held} {lost}");
}

/// Shells reported enemies and sends the companies behind the line wherever a Report asks for help.
/// `reads` picks what this Branch General knows of each Report.
fn command_by_reports(seed: u64, reads: impl Fn(&Report) -> Claim) -> Sector {
    let mut sector = Sector::new(seed);
    let mut free = vec![RESERVE];
    // Into the trenches in front of Summa.
    order(&mut sector, 4, Task::Defend(at(3_100, 2_310)));
    while sector.ending().is_none() {
        if !sector.step().contains(&Alert::ReportArrived) {
            continue;
        }
        let now = sector.steps();
        for unit in 0..sector.units().len() {
            let reports = sector.units()[unit].dispatches().reports().iter();
            let claims: Vec<Claim> = reports
                .filter(|report| report.arrives_at == now && !report.is_lost())
                .map(&reads)
                .collect();
            for claim in claims {
                match claim {
                    Claim::Spotted(seen) if seen.men >= 60 && seen.at.north > 1_550 => {
                        let mut believed = sector
                            .units()
                            .iter()
                            .flat_map(|unit| unit.believed_at(now).platoons.into_iter().flatten());
                        if believed.all(|own| metres(own, seen.at) > 350.0) {
                            sector.command(SectorCommand::Shell(seen.at));
                        }
                    }
                    Claim::NeedHelp | Claim::BrokenThrough => {
                        let believed = sector.units()[unit].believed_at(now).platoons;
                        let place = believed.into_iter().flatten().next().unwrap();
                        if let Some(fresh) = free.pop() {
                            order(&mut sector, fresh, Task::Defend(place));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    sector
}

#[test]
fn a_wrong_report_can_cause_a_wrong_decision() {
    let (mut fooled, mut lost_for_it) = (0, 0);
    for seed in 0..120 {
        let by_reports = command_by_reports(seed, |report| report.read.claim);
        let with_the_truth = command_by_reports(seed, |report| report.written.claim);
        let sent = |sector: &Sector| -> Vec<Task> {
            let orders = sector.units()[RESERVE].dispatches().orders().iter();
            orders.map(|order| order.task).collect()
        };
        if sent(&by_reports) == sent(&with_the_truth) {
            continue;
        }
        fooled += 1;
        lost_for_it += usize::from(by_reports.losses() > with_the_truth.losses() + 20);
    }
    assert!(fooled > 20 && lost_for_it > 2, "{fooled} {lost_for_it}");
}

/// The Branch General that Platoon Leaders have above them.
fn commanded_well(seed: u64, days: usize) -> Sector {
    let mut sector = Sector::new(seed);
    let mut general = General::new(&mut sector);
    for _ in 0..days {
        while sector.ending().is_none() {
            if sector.step().contains(&Alert::ReportArrived) {
                general.reads(&mut sector);
            }
        }
        if !sector.next_day() {
            break;
        }
        general.plan_the_day(&mut sector);
    }
    sector
}

#[test]
fn either_side_can_win_against_a_general_who_acts_but_not_against_one_who_does_nothing() {
    let wins = |sector: &Sector, side| usize::from(sector.winner() == Some(side));
    let (mut idle, mut active, mut lost) = (0, 0, 0);
    for seed in 0..24 {
        let mut sector = Sector::new(seed);
        play_days(&mut sector, 12);
        idle += wins(&sector, Side::Finns);
        let sector = commanded_well(seed, 12);
        active += wins(&sector, Side::Finns);
        lost += wins(&sector, Side::Soviets);
    }
    assert!(idle <= 3, "{idle}");
    assert!(active >= 8 && lost >= 3, "{active} {lost}");
}

fn places() -> impl Strategy<Value = Place> {
    (0..=Terrain::WIDTH, 0..=Terrain::DEPTH).prop_map(|(east, north)| at(east, north))
}

fn commands() -> impl Strategy<Value = SectorCommand> {
    let task = prop_oneof![
        Just(Task::SendReport),
        places().prop_map(Task::Defend),
        places().prop_map(Task::Attack),
        places().prop_map(Task::WithdrawTo),
        places().prop_map(Task::Patrol),
    ];
    prop_oneof![
        40 => (0..6usize, task).prop_map(|(unit, task)| SectorCommand::Order { unit, task }),
        15 => places().prop_map(SectorCommand::Shell),
        5 => (0..6usize).prop_map(SectorCommand::SendEngineers),
        5 => (0..6usize).prop_map(SectorCommand::RemoveCommander),
        1 => Just(SectorCommand::Surrender),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

    #[test]
    fn a_sector_follows_the_rules(
        seed: u64,
        commands in prop::collection::vec((0..DAY, commands()), 0..20),
    ) {
        let mut sector = Sector::new(seed);
        let mut losses = 0;
        let mut at = places_of(&sector);
        while sector.ending().is_none() {
            let now = sector.steps();
            for (_, command) in commands.iter().filter(|(at, _)| *at == now) {
                sector.command(*command);
            }
            sector.step();
            if !now.is_multiple_of(UnitBattle::PIECE) {
                continue;
            }
            let now_at = places_of(&sector);
            for (before, after) in at.iter().zip(&now_at) {
                prop_assert!((0..=Terrain::WIDTH).contains(&after.east));
                prop_assert!((0..=Terrain::DEPTH).contains(&after.north));
                // Nobody skis faster than 5 m/s.
                prop_assert!(metres(*before, *after) < 27.0);
            }
            at = now_at;
            prop_assert!(sector.losses() >= losses);
            losses = sector.losses();
        }
        for report in all_reports(&sector) {
            prop_assert!(report.written.losses <= 120 && report.read.losses <= 120);
        }
        prop_assert!(sector.steps() <= DAY && sector.verdict().is_some());
    }

    #[test]
    fn a_loaded_sector_carries_on_exactly_as_the_original(
        seed: u64,
        command in commands(),
        saved_after in 0..DAY,
    ) {
        let mut session = Session::new(seed, Post::BranchGeneral);
        session.command_sector(command);
        let play = |session: &mut Session, steps: u64| {
            for _ in 0..steps / 1_200 {
                session.clock.set_speed(simulation::Speed::Fastest);
                session.clock.set_paused(false);
                session.advance(0.25);
            }
        };
        play(&mut session, saved_after);
        let mut loaded = Session::load(&session.save()).unwrap();
        prop_assert_eq!(loaded.post(), Post::BranchGeneral);
        session.clock = loaded.clock.clone();
        play(&mut session, DAY);
        play(&mut loaded, DAY);
        prop_assert_eq!(session, loaded);
    }
}

#[test]
fn shells_on_soviets_in_a_fight_hit_them_and_not_the_finns_out_of_reach() {
    let (mut killed, mut spared, mut fights) = (0, 0, 0);
    for seed in 0..60 {
        let mut sector = morning(seed);
        play(&mut sector, 45 * MINUTE);
        let nearest = nearest_to_the_right(&sector);
        order(&mut sector, RIGHT, Task::Attack(nearest));
        let fighting = |sector: &Sector| {
            let mut platoons = sector.units()[RIGHT].platoons().iter();
            platoons.any(|platoon| platoon.is_fighting())
        };
        if !play_until(&mut sector, fighting) {
            continue;
        }
        fights += 1;
        // South of the Soviets, so that only they are within reach.
        let target = at(nearest.east, nearest.north - 100);
        let losses = losses_with_and_without_shells(sector, target);
        killed += losses.0;
        spared += losses.1;
    }
    assert!(fights > 20 && killed > spared, "{fights} {killed} {spared}");
}

#[test]
fn platoons_that_are_attacked_in_the_open_lose_more_than_in_the_woods() {
    let ground = |place| Terrain::summa().ground_at(place);
    // Attacks and losses, in the open and in the woods.
    let mut attacks = [(0, 0); 2];
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, RESERVE, Task::Defend(at(5_700, 1_900)));
        let mut men_before = [None; 3];
        while sector.ending().is_none() {
            sector.step();
            let platoons = sector.units()[RESERVE].platoons();
            for (platoon, before) in platoons.iter().zip(&mut men_before) {
                // Whoever ran is still alive.
                let men = platoon.men() + platoon.away();
                if platoon.is_fighting() {
                    before.get_or_insert((men, ground(platoon.place())));
                } else if let Some((had, ground)) = before.take()
                    && had >= 15
                    && matches!(ground, Ground::Open | Ground::Woods)
                {
                    let (count, lost) = &mut attacks[usize::from(ground == Ground::Woods)];
                    *count += 1;
                    *lost += had - men;
                }
            }
        }
    }
    let [open, woods] = attacks.map(|(count, lost)| f64::from(lost as u32) / f64::from(count));
    assert!(open > 1.4 * woods, "{attacks:?}");
}

#[test]
fn a_platoon_that_is_beaten_back_does_not_attack_again_by_itself() {
    let mut most = 0;
    for seed in 0..60 {
        let mut sector = at_dawn(Sector::on(seed, relations(|relations| relations.fear = 0)));
        play(&mut sector, 60 * MINUTE);
        order(&mut sector, RESERVE, Task::Attack(at(5_400, 1_700)));
        play_out(&mut sector);
        let reports = sector.units()[RESERVE].dispatches().reports().iter();
        let beaten = reports.filter(|report| report.written.claim == Claim::AttackFailed);
        most = most.max(beaten.count());
    }
    // One Order, and three platoons to follow it.
    assert!((2..=3).contains(&most), "{most}");
}
