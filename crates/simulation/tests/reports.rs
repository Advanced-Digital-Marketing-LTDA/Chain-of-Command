mod common;

use common::*;
use proptest::prelude::*;
use simulation::{
    Alert, Answer, Carrier, Claim, Command, Deed, Mistake, Report, Role, Temperament, War,
};

/// Everyone who reads a Report sees one of these when something went wrong with it.
fn check_mistake(report: &Report) {
    let (written, read) = (report.written, report.read);
    assert_eq!(report.mistake.is_some(), read != written);
    if read.losses > written.losses {
        // A platoon of 38 and a reserve squad of 12 can't lose more than that.
        assert_eq!(read.losses, (written.losses * 2 + 5).min(50));
    } else if read.losses < written.losses {
        assert_eq!(read.losses, written.losses / 3);
    }
    if read.claim != written.claim {
        assert_eq!(read.losses, written.losses);
        let swapped = match written.claim {
            Claim::Holding => Claim::NeedHelp,
            Claim::NeedHelp | Claim::Withdrawing => Claim::Holding,
            other => panic!("{other:?} was misread"),
        };
        assert_eq!(read.claim, swapped);
    }
}

#[test]
fn a_report_over_a_link_takes_only_as_long_as_the_staff() {
    for seed in 0..30 {
        let mut war = leader(seed);
        write(&mut war, Claim::Holding, 0);
        let report = last_report(&war);
        assert_eq!(report.carrier, Carrier::Telephone);
        assert!((5 * MINUTE..=15 * MINUTE).contains(&report.arrives_at));
        assert!(!report.has_arrived(report.arrives_at - 1));
        assert!(report.has_arrived(report.arrives_at) && !report.is_lost());
        assert_eq!(war.battle().runners_out(), 0);
    }
}

#[test]
fn every_kind_of_mistake_happens_where_it_should() {
    let mut seen = [0; 5];
    let (mut quiet_calls, mut human_errors) = (0, 0);
    for seed in 0..30 {
        let mut war = leader(seed);
        for minute in 0..300 {
            play(&mut war, MINUTE);
            if war.ending().is_some() || war.battle().leader().fallen {
                break;
            }
            // Every few minutes is enough, and leaves some men on the line.
            if minute % 8 != 0 {
                continue;
            }
            let attack = war
                .battle()
                .fighters()
                .iter()
                .any(|man| matches!(man.role, Role::Soviet(_)) && !man.fallen);
            let reports = war.dispatches().reports().len();
            let losses = war.battle().losses();
            write(&mut war, Claim::Holding, losses);
            if war.dispatches().reports().len() == reports {
                continue;
            }
            let report = last_report(&war);
            check_mistake(&report);
            // There is nothing to mishear about losses when there are none.
            if !attack && losses > 0 && report.carrier == Carrier::Telephone {
                quiet_calls += 1;
                human_errors += usize::from(report.mistake.is_some());
                assert!(matches!(report.mistake, None | Some(Mistake::HumanError)));
            }
            match report.mistake {
                None => {}
                Some(Mistake::Panic) => assert!(attack),
                Some(Mistake::BadSignal) => assert_eq!(report.carrier, Carrier::Radio),
                Some(Mistake::ShakenRunner) => assert_eq!(report.carrier, Carrier::Runner),
                Some(Mistake::HumanError) => {}
                Some(Mistake::CutWire) => panic!("the wire was whole when the call began"),
            }
            if let Some(mistake) = report.mistake {
                seen[mistake as usize] += 1;
            }
        }
    }
    let happened = [Mistake::Panic, Mistake::BadSignal, Mistake::HumanError];
    assert!(
        happened.iter().all(|mistake| seen[*mistake as usize] > 0),
        "{seen:?}"
    );
    let share = human_errors as f32 / quiet_calls as f32;
    assert!(
        (0.02..=0.3).contains(&share),
        "{human_errors} of {quiet_calls}"
    );
}

#[test]
fn headquarters_sends_help_to_whoever_claims_enough_losses() {
    let (mut helped, mut refused, mut too_few) = (0, 0, 0);
    for seed in 0..12 {
        for answer in [Answer::Obey, Answer::Improvise, Answer::Refuse] {
            for losses in [7, 8] {
                let mut war = leader(seed);
                war.command(Command::Answer(answer));
                play(&mut war, 12 * MINUTE);
                if war.battle().leader().fallen {
                    continue;
                }
                write(&mut war, Claim::NeedHelp, losses);
                let report = last_report(&war);
                while war.steps() < report.arrives_at {
                    assert!(war.dispatches().reserve().is_none());
                    war.step();
                }
                // A wire that was cut meanwhile may have garbled it.
                let report = last_report(&war);
                let enough = war.relations().losses_worth_a_reserve();
                let worth_it = report.read.claim == Claim::NeedHelp
                    && enough.is_some_and(|enough| report.read.losses >= enough);
                let expected = worth_it && answer != Answer::Refuse;
                assert_eq!(war.dispatches().reserve().is_some(), expected);
                helped += usize::from(expected);
                refused += usize::from(worth_it && !expected);
                too_few += usize::from(!worth_it);
            }
        }
    }
    assert!(
        helped > 8 && refused > 5 && too_few > 8,
        "{helped} {refused} {too_few}"
    );
}

#[test]
fn a_refusal_that_is_taken_back_brings_help_again() {
    let mut helped = 0;
    for seed in 0..10 {
        let mut war = leader(seed);
        war.command(Command::Answer(Answer::Refuse));
        play(&mut war, 16 * MINUTE);
        war.command(Command::Answer(Answer::Obey));
        play(&mut war, 16 * MINUTE);
        if war.battle().leader().fallen {
            continue;
        }
        write(&mut war, Claim::NeedHelp, 10);
        let sent = war.dispatches().reports().len() - 1;
        let alerts = play(&mut war, 50 * MINUTE);
        // Losses that were misread as higher can make the ten look like a lie.
        let believed = !alerts.contains(&Alert::CaughtLying);
        let report = war.dispatches().reports()[sent];
        let arrived = report.has_arrived(war.steps());
        if arrived && believed && report.read.claim == Claim::NeedHelp && report.read.losses >= 8 {
            assert!(war.dispatches().reserve().is_some());
            helped += 1;
        }
    }
    assert!(helped > 3, "{helped}");
}

#[test]
fn false_losses_and_false_claims_are_lies() {
    let mut war = leader(1);
    for (claim, losses, lie) in [
        (Claim::Holding, 0, false),
        (Claim::Holding, 1, true),
        (Claim::NeedHelp, 0, false),
        (Claim::NeedEngineers, 0, true),
        (Claim::Withdrawing, 0, false),
    ] {
        write(&mut war, claim, losses);
        assert_eq!(last_report(&war).is_lie, lie, "{claim:?} {losses}");
    }
    war.command(Command::Walk(simulation::Spot::new(0.0, 1.0)));
    for squad in 0..4 {
        war.command(Command::SendSquad(squad, simulation::Spot::new(0.0, 95.0)));
    }
    play(&mut war, MINUTE);
    write(&mut war, Claim::Holding, 0);
    assert!(last_report(&war).is_lie);
}

/// Writes two Reports a quarter of an hour apart, both read as written, and lets both arrive.
fn write_twice(first: usize, second: usize) -> (War, Vec<Alert>) {
    seeds()
        .find_map(|seed| {
            let mut war = leader(seed);
            write(&mut war, Claim::Holding, first);
            let clean = last_report(&war).mistake.is_none();
            play(&mut war, 15 * MINUTE);
            write(&mut war, Claim::Holding, second);
            let clean = clean && last_report(&war).mistake.is_none() && war.battle().losses() == 0;
            let alerts = play(&mut war, 15 * MINUTE);
            let arrived = last_report(&war).has_arrived(war.steps());
            (clean && arrived && war.battle().losses() == 0).then_some((war, alerts))
        })
        .unwrap()
}

#[test]
fn losses_that_shrink_give_a_lie_away() {
    let (war, alerts) = write_twice(6, 0);
    assert_eq!(
        alerts
            .iter()
            .filter(|alert| **alert == Alert::CaughtLying)
            .count(),
        1
    );
    let [first, second] = *war.dispatches().reports() else {
        panic!("there are two Reports");
    };
    let now = war.steps();
    assert!(war.dispatches().contradicts_an_earlier(&second, now));
    assert!(!war.dispatches().contradicts_an_earlier(&first, now));
    assert!(!war.dispatches().contradicts_an_earlier(&second, 0));

    for (first, second) in [(0, 6), (6, 6), (0, 0)] {
        let (war, alerts) = write_twice(first, second);
        assert!(!alerts.contains(&Alert::CaughtLying));
        assert!(
            !war.dispatches()
                .contradicts_an_earlier(&last_report(&war), war.steps())
        );
    }
}

#[test]
fn a_lie_is_caught_even_if_the_truth_arrives_first() {
    let mut overtaken = 0;
    for seed in 0..30 {
        let mut war = leader(seed);
        write(&mut war, Claim::Holding, 6);
        let lie = last_report(&war);
        play(&mut war, MINUTE);
        write(&mut war, Claim::Holding, 0);
        let truth = last_report(&war);
        let clean = lie.mistake.is_none() && truth.mistake.is_none();
        if clean && truth.arrives_at < lie.arrives_at {
            let wait = lie.arrives_at - war.steps() - 1;
            let before = play(&mut war, wait);
            assert!(!before.contains(&Alert::CaughtLying));
            assert!(war.step().contains(&Alert::CaughtLying));
            overtaken += 1;
        }
    }
    assert!(overtaken > 5, "{overtaken}");
}

#[test]
fn a_caught_liar_gets_no_help() {
    let (mut war, _) = write_twice(7, 0);
    write(&mut war, Claim::NeedHelp, 25);
    write(&mut war, Claim::NeedEngineers, 25);
    play(&mut war, 60 * MINUTE);
    assert_eq!(war.dispatches().reserve(), None);
    assert_eq!(war.dispatches().engineers(), None);
    let mut orders = war.dispatches().orders().iter();
    assert!(!orders.any(|order| order.task == simulation::Task::Withdraw));
}

#[test]
fn an_honest_writer_is_not_blamed_for_a_misread_report() {
    let mut misread = 0;
    for seed in 0..30 {
        let mut war = leader(seed);
        while war.battle().losses() == 0 && war.ending().is_none() {
            war.step();
        }
        for _ in 0..2 {
            let losses = war.battle().losses();
            write(&mut war, Claim::Holding, losses);
            play(&mut war, 5 * MINUTE);
        }
        let mut alerts = Vec::new();
        let honest = war
            .dispatches()
            .reports()
            .iter()
            .all(|report| !report.is_lie);
        for _ in 0..20 * MINUTE {
            alerts.extend(war.step());
        }
        let Some(&second) = war.dispatches().reports().get(1) else {
            continue;
        };
        if honest
            && war
                .dispatches()
                .contradicts_an_earlier(&second, war.steps())
        {
            misread += 1;
            assert!(!alerts.contains(&Alert::CaughtLying));
        }
    }
    assert!(misread > 1, "{misread}");
}

#[test]
fn the_platoon_reports_when_the_reserve_arrives() {
    let mut heard = 0;
    for seed in 0..10 {
        let mut war = general(seed);
        play(&mut war, MINUTE);
        war.command(Command::SendReserve);
        let reserve = war.dispatches().reserve().unwrap();
        assert_eq!(reserve.sent_at, MINUTE);
        assert_eq!(reserve.due(), 21 * MINUTE..=36 * MINUTE);
        assert!(reserve.due().contains(&reserve.arrives_at));
        play_out(&mut war);
        let reports = war.dispatches().reports().iter();
        let told: Vec<_> = reports
            .filter(|report| report.written.claim == Claim::ReserveArrived)
            .collect();
        if war.steps() > reserve.arrives_at {
            assert_eq!(told.len(), 1);
            assert_eq!(told[0].written_at, reserve.arrives_at);
            assert_eq!(told[0].read.claim, Claim::ReserveArrived);
            heard += 1;
        }
    }
    assert!(heard >= 5, "{heard}");
}

#[test]
fn a_platoon_leader_sees_the_reserve_arrive_and_writes_their_own_reports() {
    let mut seen = 0;
    for seed in 0..10 {
        let mut war = leader(seed);
        write(&mut war, Claim::NeedHelp, 10);
        if play_until(&mut war, Alert::ReserveArrived) && !war.battle().leader().fallen {
            assert_eq!(war.dispatches().reports().len(), 1);
            assert_eq!((war.battle().squads(), war.battle().strength(4)), (5, 12));
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn a_platoon_on_its_own_asks_for_engineers_when_the_wire_is_cut() {
    let mut asked = 0;
    for seed in 0..24 {
        let mut war = general(seed);
        if !play_while(&mut war, |war| war.wire_cut_at().is_none()) {
            continue;
        }
        let report = last_report(&war);
        assert_eq!(
            (report.written.claim, report.written_at),
            (Claim::NeedEngineers, war.steps())
        );
        assert_ne!(report.carrier, Carrier::Telephone);
        war.command(Command::SendEngineers);
        let before = war.dispatches().reports().len();
        if play_while(&mut war, |war| war.wire_cut_at().is_some())
            && play_while(&mut war, |war| war.wire_cut_at().is_none())
        {
            // Whoever repaired it has gone back, so it asks again, unless they are still on the way there.
            let mut men = war.battle().fighters().iter();
            let still_here = men.any(|man| man.role == Role::Engineer && !man.fallen);
            let later = &war.dispatches().reports()[before..];
            let mut later = later
                .iter()
                .filter(|report| report.written_at == war.steps());
            let asks = later.any(|report| report.written.claim == Claim::NeedEngineers);
            assert_eq!(asks, !still_here);
            asked += usize::from(asks);
        }
    }
    assert!(asked > 0);
}

/// What each Temperament writes about these losses.
fn written(temperament: Temperament, losses: usize) -> usize {
    match temperament {
        // Nobody writes about losses when there are none.
        _ if losses == 0 => 0,
        Temperament::Cautious => losses + losses / 2 + 2,
        Temperament::Steady => losses,
        Temperament::Stubborn => losses / 2,
    }
}

#[test]
fn temperament_shapes_what_a_leader_writes_and_when_they_leave() {
    for (temperament, asks_at, leaves_at) in [
        (Temperament::Cautious, 0.10, 0.4),
        (Temperament::Steady, 0.25, 0.6),
        (Temperament::Stubborn, 0.5, 0.8),
    ] {
        let (mut left, mut asked, mut held) = (0, 0, 0);
        for mut war in led_by(temperament) {
            if left > 0 && asked > 0 && held > 0 {
                break;
            }
            while war.ending().is_none() {
                let before = war.dispatches().reports().len();
                war.step();
                let share = war.battle().losses() as f32 / war.battle().finns() as f32;
                for report in &war.dispatches().reports()[before..] {
                    assert_eq!(
                        report.written.losses,
                        written(temperament, war.battle().losses())
                    );
                    match report.written.claim {
                        Claim::Withdrawing => {
                            assert!(share >= leaves_at);
                            left += 1;
                        }
                        Claim::NeedHelp => {
                            assert!((asks_at..leaves_at).contains(&share));
                            asked += 1;
                        }
                        Claim::Holding => {
                            assert!(share < asks_at);
                            held += 1;
                        }
                        _ => {}
                    }
                }
            }
        }
        assert!(
            left > 0 && asked > 0 && held > 0,
            "{temperament:?} {left} {asked} {held}"
        );
    }
}

#[test]
fn a_stubborn_leader_leaves_forty_minutes_late() {
    let mut late = 0;
    for mut war in led_by(Temperament::Stubborn).take(10) {
        if !order_arrives(&mut war, simulation::Task::Withdraw) {
            continue;
        }
        let told = war.steps();
        play_out(&mut war);
        let mut reports = war.dispatches().reports().iter();
        let left = reports.find(|report| report.written.claim == Claim::Withdrawing);
        if let Some(left) = left {
            assert!(left.written_at <= told + 40 * MINUTE);
            if left.written_at == told + 40 * MINUTE {
                assert_eq!(war.roll_call().unwrap().deed, Deed::DisobeyedInSecret);
                late += 1;
            }
        }
    }
    assert!(late >= 5, "{late}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 6, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn a_platoon_on_its_own_sends_reports_that_make_sense(seed: u64) {
        let mut war = general(seed);
        let mut withdrew = false;
        while war.ending().is_none() {
            let before = war.dispatches().reports().len();
            war.step();
            for report in &war.dispatches().reports()[before..] {
                check_mistake(report);
                prop_assert_eq!(report.written_at, war.steps());
                prop_assert_eq!(report.true_losses, war.battle().losses());
                let on_the_way = if report.carrier == Carrier::Runner { 30 * MINUTE } else { 0 };
                let staff = report.arrives_at - report.written_at - on_the_way;
                prop_assert!((5 * MINUTE..=15 * MINUTE).contains(&staff));
                let leaves = report.written.claim == Claim::Withdrawing;
                prop_assert!(!(leaves && withdrew));
                withdrew |= leaves;
            }
        }
    }
}
