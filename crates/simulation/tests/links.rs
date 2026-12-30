mod common;

use std::sync::LazyLock;

use common::*;
use simulation::{
    Alert, Carrier, Claim, Command, Location, Mistake, Post, RadioHelp, Role, Spot, Task, War, wire,
};

/// Nothing but runners from the first minute, and only once the radio man is dead.
const NO_WIRES: Location = Location {
    has_wires: false,
    metres_to_headquarters: 3_600,
};

/// The last links rarely fail this early. They do in these wars, and in the last three a Runner with an
/// Order to withdraw falls.
const ON_FOOT: [u64; 10] = [6, 7, 21, 25, 53, 83, 84, 117, 209, 248];

/// Wars in which messages go on foot, soon after the last link fails.
fn on_foot() -> impl Iterator<Item = War> {
    static WARS: LazyLock<Vec<War>> = LazyLock::new(|| {
        let usable = |seed| {
            let mut war = War::at(NO_WIRES, seed, Post::PlatoonLeader);
            while war.carrier() != Carrier::Runner
                && war.ending().is_none()
                && war.steps() < 2 * HOUR
            {
                fight_well(&mut war);
                war.step();
            }
            let usable = war.ending().is_none()
                && war.carrier() == Carrier::Runner
                && !war.battle().leader().fallen
                && war.battle().possible_runners() >= 15;
            usable.then_some(war)
        };
        let wars: Vec<_> = ON_FOOT.into_iter().filter_map(usable).collect();
        assert!(
            wars.len() > 5,
            "only {} are left, so look for others",
            wars.len()
        );
        wars
    });
    WARS.iter().cloned()
}

#[test]
fn a_platoon_uses_the_first_link_that_works() {
    let mut seen = [0; 3];
    for seed in 0..20 {
        let mut war = leader(seed);
        assert_eq!(war.carrier(), Carrier::Telephone);
        while war.ending().is_none() {
            let expected = if war.wire_cut_at().is_none() {
                Carrier::Telephone
            } else if war.radio_works() {
                Carrier::Radio
            } else {
                Carrier::Runner
            };
            assert_eq!(war.carrier(), expected);
            seen[expected as usize] += 1;
            war.step();
        }
    }
    assert!(seen.iter().all(|steps| *steps > 0), "{seen:?}");
}

#[test]
fn a_place_without_wires_starts_on_the_radio_and_never_loses_a_wire() {
    for seed in 0..8 {
        let mut war = War::at(NO_WIRES, seed, Post::PlatoonLeader);
        assert_eq!(war.carrier(), Carrier::Radio);
        let alerts = play_out(&mut war);
        assert!(!alerts.contains(&Alert::WireCut));
        assert_eq!(war.wire_cut_at(), None);
    }
}

#[test]
fn a_shell_near_the_wire_cuts_it() {
    let [front, rear] = wire();
    assert_eq!(
        (front.x, front.z, rear.x, rear.z),
        (-12.0, 33.0, -12.0, 97.0)
    );
    let (mut cuts, mut spared) = (0, 0);
    for seed in 0..20 {
        let mut war = leader(seed);
        while war.ending().is_none() {
            let (craters, was_whole) = (war.craters().len(), war.wire_cut_at().is_none());
            let alerts = war.step();
            let cut = alerts.contains(&Alert::WireCut);
            if war.craters().len() > craters && was_whole {
                let crater = war.craters()[craters];
                let hits = (crater.x + 12.0).abs() <= 6.0 && crater.z >= 33.0;
                assert_eq!(cut, hits);
                let cut_at = Spot::new(-12.0, crater.z.min(97.0));
                assert_eq!(war.wire_cut_at(), hits.then_some(cut_at));
                cuts += usize::from(hits);
                spared += usize::from(!hits);
            } else {
                assert!(!cut);
            }
        }
    }
    assert!(cuts >= 5 && spared > 100, "{cuts} and {spared}");
}

#[test]
fn the_radio_fails_with_its_man_or_by_itself_and_the_reserve_can_pick_it_up() {
    let (mut with_its_man, mut by_itself, mut recovered) = (0, 0, 0);
    // A radio rarely breaks by itself, but it does in these days.
    for seed in 120..150 {
        let mut war = general(seed);
        let mut worked = war.radio_works();
        assert!(worked);
        let man = |war: &War| {
            let fighters = war.battle().fighters();
            fighters
                .iter()
                .filter(|man| man.radio_man && !man.fallen)
                .count()
        };
        let mut broken = false;
        while war.ending().is_none() {
            let men = man(&war);
            war.step();
            let works = war.radio_works();
            if worked && !works {
                war.command(Command::SendReserve);
                if man(&war) == 0 {
                    with_its_man += 1;
                } else {
                    by_itself += 1;
                    broken = true;
                }
            } else if works && !worked {
                assert!(men == 0 && man(&war) == 1 && !broken);
                recovered += 1;
            }
            worked = works;
        }
    }
    assert!(with_its_man > 0 && recovered > 0);
    // About one in four would break in a whole day, but these are shorter.
    assert!((1..=8).contains(&by_itself), "{by_itself}");
}

#[test]
fn the_player_hears_when_a_link_is_lost_or_found() {
    let (mut lost, mut found) = (0, 0);
    for seed in 0..30 {
        let mut war = leader(seed);
        write(&mut war, Claim::NeedHelp, 12);
        while war.ending().is_none() {
            let before = war.radio_works();
            let alerts = war.step();
            let after = war.radio_works();
            assert_eq!(alerts.contains(&Alert::RadioLost), before && !after);
            assert_eq!(alerts.contains(&Alert::RadioRecovered), !before && after);
            lost += usize::from(before && !after);
            found += usize::from(!before && after);
        }
    }
    assert!(lost > 0 && found > 0, "{lost} and {found}");
}

#[test]
fn engineers_come_when_asked_mend_the_wire_and_go_back() {
    let (mut mended, mut went) = (0, 0);
    for seed in 0..30 {
        let mut war = leader(seed);
        if !play_until(&mut war, Alert::WireCut) || war.battle().leader().fallen {
            continue;
        }
        let losses = war.battle().losses();
        write(&mut war, Claim::NeedEngineers, losses);
        assert!(!last_report(&war).is_lie);
        if !play_until(&mut war, Alert::EngineersArrived) {
            continue;
        }
        let sent = war.dispatches().engineers().unwrap();
        assert!(sent.due().contains(&sent.arrives_at));
        assert_eq!(
            sent.due(),
            sent.sent_at + 20 * MINUTE..=sent.sent_at + 35 * MINUTE
        );
        let engineers = |war: &War| {
            let fighters = war.battle().fighters().iter();
            fighters
                .filter(|man| man.role == Role::Engineer)
                .copied()
                .collect::<Vec<_>>()
        };
        assert_eq!(engineers(&war).len(), 2);
        let places = engineers(&war)
            .iter()
            .map(|man| man.spot)
            .collect::<Vec<_>>();
        assert_eq!(places, [Spot::new(-12.0, 97.0), Spot::new(-10.5, 97.0)]);
        let cut = war.wire_cut_at().unwrap();
        let arrived = war.steps();
        if play_until(&mut war, Alert::WireRepaired) {
            mended += 1;
            assert_eq!(war.wire_cut_at(), None);
            assert_eq!(war.carrier(), Carrier::Telephone);
            // They walk 1.6 metres a second, then work for five minutes.
            let walk = ((97.0 - cut.z) / 1.6 * 20.0) as u64;
            let took = war.steps() - arrived;
            assert!(
                (walk + 5 * MINUTE..=walk + 5 * MINUTE + 5).contains(&took),
                "{took}"
            );
            // They walk back the same way, and go on to Headquarters. Others can be asked for after that.
            let stand = |war: &War| engineers(war).iter().any(|man| !man.fallen);
            let was_there = stand(&war);
            let gone_at = war.steps() + walk + 5;
            if play_while(&mut war, |war| {
                war.wire_cut_at().is_none() && war.steps() < gone_at
            }) && war.wire_cut_at().is_none()
                && was_there
            {
                went += 1;
                assert!(!stand(&war));
                assert_eq!(war.dispatches().engineers(), None);
            }
        }
    }
    assert!(mended >= 3 && went >= 2, "{mended} and {went}");
}

#[test]
fn a_runner_leaves_the_line_and_comes_back_after_twice_the_trip() {
    let (mut back, mut dead) = (0, 0);
    for mut war in on_foot() {
        let before = war.battle().possible_runners();
        let losses = war.battle().losses();
        let left_at = war.steps();
        write(&mut war, Claim::Holding, losses);
        assert_eq!(war.battle().runners_out(), 1);
        assert_eq!(war.battle().possible_runners(), before - 1);
        let report = last_report(&war);
        assert_eq!(report.carrier, Carrier::Runner);
        let staff = report.arrives_at - left_at - 30 * MINUTE;
        assert!((5 * MINUTE..=15 * MINUTE).contains(&staff));

        let mut presumed_dead = false;
        while war.battle().runners_out() == 1 && war.ending().is_none() {
            assert!(war.steps() <= left_at + HOUR);
            presumed_dead |= war.step().contains(&Alert::RunnerPresumedDead);
        }
        if war.steps() == left_at + HOUR && war.ending().is_none() {
            assert_eq!(presumed_dead, last_report(&war).is_lost());
            back += usize::from(!presumed_dead);
            dead += usize::from(presumed_dead);
        }
    }
    assert!(back > dead && dead > 0, "{back} back, {dead} dead");
}

#[test]
fn a_runner_far_from_headquarters_is_waited_for_longer() {
    let far = Location {
        has_wires: false,
        metres_to_headquarters: 7_200,
    };
    assert_eq!(Location::SUMMA.trip(), 30 * MINUTE);
    assert_eq!(Location::SUMMA.runner_overdue(), HOUR);
    assert_eq!((far.trip(), far.runner_overdue()), (HOUR, 2 * HOUR));
    let mut war = seeds()
        .find_map(|seed| {
            let mut war = War::at(far, seed, Post::PlatoonLeader);
            play_while(&mut war, |war| war.carrier() != Carrier::Runner);
            (war.ending().is_none() && !war.battle().leader().fallen).then_some(war)
        })
        .unwrap();
    let left_at = war.steps();
    write(&mut war, Claim::Holding, 0);
    assert!(last_report(&war).arrives_at >= left_at + 65 * MINUTE);
}

#[test]
fn a_runner_who_falls_on_the_battlefield_loses_the_message() {
    let mut fell = 0;
    for mut war in on_foot() {
        // Shells fall all around while the next attack is prepared.
        if !play_until(&mut war, Alert::ShellingBegan) || war.battle().leader().fallen {
            continue;
        }
        let first = war.dispatches().reports().len();
        for _ in 0..10 {
            let news = war.truly(Claim::Holding);
            war.command(Command::Report { news, runners: 1 });
        }
        let lost = |war: &War| {
            let reports = war.dispatches().reports()[first..].iter();
            reports.filter(|report| report.is_lost()).count()
        };
        let before = lost(&war);
        let mut hit = 0;
        // They need less than a minute to reach the trees at the back, and longer to be missed.
        for _ in 0..MINUTE {
            let out = war.battle().runners_out();
            war.step();
            if war.battle().leader().fallen {
                break;
            }
            hit += out - war.battle().runners_out();
            assert!(lost(&war) - before <= hit);
        }
        assert!(lost(&war) >= before);
        fell += lost(&war) - before;
    }
    assert!(fell > 0);
}

#[test]
fn two_runners_get_through_more_often_than_one_and_cost_two_rifles() {
    let lost_with = |runners: usize| {
        let mut lost = 0;
        for mut war in on_foot() {
            for _ in 0..5 {
                let before = war.battle().possible_runners();
                let news = war.truly(Claim::Holding);
                war.command(Command::Report { news, runners });
                assert_eq!(war.battle().possible_runners(), before - runners);
                lost += usize::from(last_report(&war).is_lost());
            }
        }
        lost
    };
    let (one, two) = (lost_with(1), lost_with(2));
    assert!((8..=30).contains(&one), "{one} of 50");
    assert!(two * 3 <= one * 2 && two > 0, "{one} and {two}");
}

#[test]
fn a_report_on_foot_needs_a_runner() {
    let mut war = on_foot().next().unwrap();
    let before = war.clone();
    let news = war.truly(Claim::Holding);
    war.command(Command::Report { news, runners: 0 });
    assert_eq!(war, before);
}

/// Sends twelve runners, and counts those killed and those too shaken to tell it right.
fn send_twelve(war: &War) -> (usize, usize) {
    let mut war = war.clone();
    let (mut killed, mut shaken) = (0, 0);
    for _ in 0..12 {
        let news = war.truly(Claim::Holding);
        war.command(Command::Report { news, runners: 1 });
        let report = last_report(&war);
        killed += usize::from(report.is_lost());
        shaken += usize::from(report.mistake == Some(Mistake::ShakenRunner));
    }
    (killed, shaken)
}

#[test]
fn runners_die_more_often_in_danger_and_can_be_shaken_by_it() {
    let attacked = |war: &War| {
        let mut fighters = war.battle().fighters().iter();
        fighters.any(|man| matches!(man.role, Role::Soviet(_)) && !man.fallen)
    };
    let (mut calm, mut danger) = ((0, 0, 0), (0, 0, 0));
    for mut war in on_foot() {
        if attacked(&war) {
            let (killed, shaken) = send_twelve(&war);
            danger = (danger.0 + killed, danger.1 + shaken, danger.2 + 12);
        }
        // No shell has landed for a minute, and nobody is attacking.
        let mut quiet_for = 0;
        while war.ending().is_none() && quiet_for < MINUTE {
            let craters = war.craters().len();
            war.step();
            let quiet = !attacked(&war) && war.craters().len() == craters;
            quiet_for = if quiet { quiet_for + 1 } else { 0 };
        }
        let sends = !war.battle().leader().fallen && war.battle().possible_runners() >= 12;
        if war.ending().is_none() && sends {
            let (killed, shaken) = send_twelve(&war);
            calm = (calm.0 + killed, calm.1 + shaken, calm.2 + 12);
        }
    }
    assert!(danger.2 >= 36 && calm.2 >= 36, "{calm:?} {danger:?}");
    let share = |part: usize, all: usize| part as f32 / all as f32;
    assert!(
        (0.3..=0.5).contains(&share(danger.0, danger.2)),
        "{danger:?}"
    );
    assert!((0.05..=0.25).contains(&share(calm.0, calm.2)), "{calm:?}");
    assert!(danger.1 > 0 && calm.1 == 0, "{calm:?} {danger:?}");
}

#[test]
fn a_call_is_cut_off_with_the_wire() {
    let mut cut_off = 0;
    for seed in 0..30 {
        // The telephone doesn't change the battle, so the wire is cut at the same moment again.
        let mut scout = leader(seed);
        if !play_until(&mut scout, Alert::WireCut) || scout.battle().leader().fallen {
            continue;
        }
        let cut = scout.steps();
        for (before, on_the_line) in [(MINUTE - 1, true), (MINUTE, false)] {
            let mut war = leader(seed);
            play(&mut war, cut - before);
            let losses = war.battle().losses();
            if losses == 0 {
                continue;
            }
            write(&mut war, Claim::Holding, losses);
            let sent = last_report(&war);
            play(&mut war, before);
            assert!(war.wire_cut_at().is_some());
            if sent.mistake.is_none() {
                let report = last_report(&war);
                assert_eq!(report.mistake, on_the_line.then_some(Mistake::CutWire));
                assert_eq!(report.read != report.written, on_the_line);
                cut_off += usize::from(on_the_line);
            }
        }
    }
    assert!(cut_off >= 3, "{cut_off}");
}

#[test]
fn headquarters_orders_a_withdrawal_again_once_its_runner_is_presumed_dead() {
    let mut again = 0;
    for mut war in on_foot() {
        while war.ending().is_none() && !war.battle().leader().fallen {
            if war.steps().is_multiple_of(10 * MINUTE) {
                write(&mut war, Claim::Holding, 25);
            }
            fight_well(&mut war);
            let written = war.dispatches().orders().len();
            war.step();
            let orders = war.dispatches().orders();
            if orders.len() == written || last_order(&war).task != Task::Withdraw {
                continue;
            }
            let earlier = orders[..written].iter();
            for lost in earlier.filter(|order| order.task == Task::Withdraw) {
                assert_eq!(lost.arrives_at, None);
                assert!(war.steps() >= lost.leaves_at + HOUR);
                again += 1;
            }
        }
    }
    assert!(again > 0, "{again}");
}

#[test]
fn a_runner_forgets_the_tank_he_was_after() {
    let mut chasing = 0;
    for mut war in on_foot() {
        let tank_is_close = |war: &War| {
            let mut tanks = war.battle().tanks().iter();
            tanks.any(|tank| tank.runs() && tank.spot.z > 10.0)
        };
        let close = play_while(&mut war, |war| {
            !tank_is_close(war) && !war.battle().leader().fallen
        });
        if !close || war.battle().leader().fallen {
            continue;
        }
        let squads = war.battle().squads();
        for squad in 0..squads {
            war.command(Command::HuntTank(squad));
        }
        for _ in 0..war.battle().possible_runners() {
            write(&mut war, Claim::Holding, 0);
        }
        // Even from the middle of the field the woods at the back are only a minute away.
        play(&mut war, 65 * 20);
        if war.ending().is_some() {
            continue;
        }
        let men = war.battle().fighters().iter();
        let gone = men.filter(|man| !man.fallen && !man.is_here()).count();
        // Only someone who was hit in the leg on the way needs longer.
        let mut late = war.battle().fighters().iter();
        assert!(
            late.all(|man| !man.is_a_runner() || !man.is_here() || man.wounds.leg || man.fallen)
        );
        chasing += usize::from(gone > 0);
    }
    assert!(chasing > 0, "{chasing}");
}

#[test]
fn headquarters_sends_a_radio_a_radio_man_or_both() {
    let mut sent = Vec::new();
    // Only a few radios are lost without their man. One is in these days.
    for seed in 90..120 {
        let mut war = leader(seed);
        assert_eq!(war.radio_help(), None);
        if !play_until(&mut war, Alert::RadioLost) || war.battle().leader().fallen {
            continue;
        }
        let help = war.radio_help().unwrap();
        assert_eq!(help.brings_a_man(), !war.battle().radio_man_stands());
        let losses = war.battle().losses();
        write(&mut war, Claim::NeedRadio(help), losses);
        assert!(!last_report(&war).is_lie);
        let helps =
            |war: &War| war.radio_help() == Some(help) && war.dispatches().radio().is_none();
        play_while(&mut war, helps);
        // It breaks further while the Report is on its way.
        let Some((trip, coming)) = war.dispatches().radio() else {
            continue;
        };
        assert_eq!(coming, help);
        assert!((20 * MINUTE..=35 * MINUTE).contains(&(trip.arrives_at - trip.sent_at)));
        let on_the_way = |war: &War| war.steps() < trip.arrives_at - 1;
        if !play_while(&mut war, on_the_way) || war.radio_help() != Some(help) {
            continue;
        }
        let alerts = war.step();
        assert_eq!(
            alerts.contains(&Alert::RadioManArrived),
            help.brings_a_man()
        );
        assert!(alerts.contains(&Alert::RadioRecovered) && war.radio_works());
        if !sent.contains(&help) {
            sent.push(help);
        }
    }
    assert_eq!(sent.len(), 3, "{sent:?}");
}

#[test]
fn a_leader_who_asks_for_a_radio_they_have_is_lying() {
    let mut war = leader(1);
    write(&mut war, Claim::NeedRadio(RadioHelp::Radio), 0);
    assert!(last_report(&war).is_lie);
}
