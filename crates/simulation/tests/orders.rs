mod common;

use common::*;
use simulation::{
    Alert, Answer, Carrier, Claim, Command, Deed, Ending, Post, Role, Spot, Task, Temperament, War,
};

#[test]
fn the_day_starts_with_an_order_to_hold_until_dark() {
    let mut war = leader(1);
    let order = war.dispatches().order(0);
    assert_eq!(
        (order.task, order.arrives_at),
        (Task::HoldUntilDark, Some(0))
    );
    assert_eq!(war.dispatches().answer(), None);
    war.command(Command::Answer(Answer::Improvise));
    assert_eq!(war.dispatches().answer(), Some(Answer::Improvise));
}

#[test]
fn an_answer_confirms_the_order_once() {
    let mut war = leader(1);
    war.command(Command::Answer(Answer::Obey));
    war.command(Command::Answer(Answer::Obey));
    assert_eq!(war.dispatches().reports().len(), 1);
    assert_eq!(
        last_report(&war).written.claim,
        Claim::Received(Answer::Obey)
    );
    war.command(Command::Answer(Answer::Refuse));
    assert_eq!(
        last_report(&war).written.claim,
        Claim::Received(Answer::Refuse)
    );
}

#[test]
fn each_post_can_only_do_its_own_work() {
    let mut war = leader(1);
    let before = war.clone();
    war.command(Command::GiveOrder(Task::Withdraw));
    war.command(Command::SendReserve);
    war.command(Command::SendEngineers);
    assert_eq!(war, before);

    let mut war = general(1);
    let before = war.clone();
    war.command(Command::Answer(Answer::Refuse));
    write(&mut war, Claim::NeedHelp, 3);
    war.command(Command::CallSquad(0));
    assert_eq!(war, before);
}

#[test]
fn an_order_waits_for_the_staff_and_then_goes_by_the_best_link() {
    let (mut by_link, mut on_foot, mut lost) = (0, 0, 0);
    for seed in 0..60 {
        let mut war = general(seed);
        play(&mut war, seed % 5 * HOUR);
        // Several Orders in each battle, because most Runners get through.
        for _ in 0..4 {
            if war.ending().is_some() {
                break;
            }
            war.command(Command::GiveOrder(Task::HoldUntilDark));
            let index = war.dispatches().orders().len() - 1;
            let sent = last_order(&war);
            assert_eq!(
                (sent.written_at, sent.carrier, sent.arrives_at),
                (war.steps(), None, None)
            );
            let staff = sent.leaves_at - sent.written_at;
            assert!((5 * MINUTE..=15 * MINUTE).contains(&staff));
            if !play_while(&mut war, |war| war.steps() < sent.leaves_at) {
                break;
            }
            let order = war.dispatches().orders()[index];
            match order.carrier.unwrap() {
                Carrier::Runner => {
                    on_foot += 1;
                    lost += usize::from(order.arrives_at.is_none());
                    if let Some(at) = order.arrives_at {
                        assert_eq!(at, order.leaves_at + 30 * MINUTE);
                    }
                }
                _ => {
                    by_link += 1;
                    assert_eq!(order.arrives_at, Some(order.leaves_at));
                }
            }
        }
    }
    assert!(
        by_link >= 3 && on_foot >= 2 && lost > 0,
        "{by_link} {on_foot} {lost}"
    );
}

#[test]
fn the_platoon_confirms_every_order_it_receives() {
    let mut confirmed = 0;
    for seed in 0..20 {
        let mut war = general(seed);
        if order_arrives(&mut war, Task::HoldUntilNoon) {
            let received = war.dispatches().reports().iter().any(|report| {
                report.written.claim == Claim::Received(Answer::Obey)
                    && report.written_at == war.steps()
            });
            assert!(received);
            assert_eq!(
                war.dispatches().order(war.steps()).task,
                Task::HoldUntilNoon
            );
            confirmed += 1;
        }
    }
    assert!(confirmed >= 15);
}

#[test]
fn an_order_that_was_overtaken_by_a_newer_one_does_not_count() {
    let mut overtaken = 0;
    for seed in 0..30 {
        let mut war = general(seed);
        war.command(Command::GiveOrder(Task::Withdraw));
        war.command(Command::GiveOrder(Task::HoldUntilDark));
        let [_, old, new] = *war.dispatches().orders() else {
            panic!("there are three Orders");
        };
        if old.leaves_at > new.leaves_at {
            overtaken += 1;
            assert!(play_while(&mut war, |war| war.steps() <= old.leaves_at));
            assert_eq!(
                war.dispatches().order(war.steps()).written_at,
                new.written_at
            );
            assert_eq!(
                war.dispatches().order(war.steps()).task,
                Task::HoldUntilDark
            );
            let withdrawing =
                |report: &simulation::Report| report.written.claim == Claim::Withdrawing;
            assert!(!war.dispatches().reports().iter().any(withdrawing));
        }
    }
    assert!(overtaken >= 6, "{overtaken}");
}

#[test]
fn a_demand_brings_a_report_and_changes_no_orders() {
    let mut answered = 0;
    for seed in 0..20 {
        let mut war = general(seed);
        if order_arrives(&mut war, Task::SendReport) {
            assert_eq!(last_report(&war).written_at, war.steps());
            assert_eq!(
                war.dispatches().order(war.steps()).task,
                Task::HoldUntilDark
            );
            answered += 1;
        }
    }
    assert!(answered >= 15);
}

#[test]
fn headquarters_demands_a_report_from_a_silent_player() {
    let mut war = seeds()
        .find_map(|seed| {
            let mut war = leader(seed);
            play(&mut war, 90 * MINUTE - 1);
            let quiet = !war.battle().leader().fallen && war.ending().is_none();
            quiet.then_some(war)
        })
        .unwrap();
    assert_eq!(war.dispatches().orders().len(), 1);
    war.step();
    assert_eq!(last_order(&war).task, Task::SendReport);
    assert_eq!(last_order(&war).written_at, 90 * MINUTE);
    play(&mut war, 5 * MINUTE);
    assert_eq!(war.dispatches().orders().len(), 2, "it asks once at a time");
}

#[test]
fn a_report_that_arrives_keeps_headquarters_patient() {
    for seed in 0..10 {
        let mut war = leader(seed);
        play(&mut war, 10 * MINUTE);
        write(&mut war, Claim::Holding, 0);
        let read_at = last_report(&war).arrives_at;
        while war.dispatches().orders().len() == 1 && war.ending().is_none() {
            war.step();
        }
        // Someone else writes once the leader has fallen.
        if war.ending().is_none() && war.dispatches().reports().len() == 1 {
            assert_eq!(last_order(&war).written_at, read_at + 90 * MINUTE);
            return;
        }
    }
    panic!("nobody was silent for long enough");
}

#[test]
fn the_player_is_asked_to_answer_a_new_order() {
    let mut asked = 0;
    for seed in 0..12 {
        let mut war = leader(seed);
        war.command(Command::Answer(Answer::Obey));
        // Heavy losses make Headquarters call the platoon back.
        write(&mut war, Claim::Holding, 25);
        if play_until(&mut war, Alert::OrderArrived) && !war.battle().leader().fallen {
            assert_eq!(war.dispatches().order(war.steps()).task, Task::Withdraw);
            assert_eq!(war.dispatches().answer(), None);
            asked += 1;
        }
    }
    assert!(asked >= 5, "{asked}");
}

#[test]
fn headquarters_calls_back_only_a_platoon_that_has_lost_half() {
    for (losses, called) in [(18, false), (19, true)] {
        let mut war = seeds()
            .find_map(|seed| {
                let mut war = leader(seed);
                write(&mut war, Claim::Holding, losses);
                (last_report(&war).mistake.is_none()).then_some(war)
            })
            .unwrap();
        let read_at = last_report(&war).arrives_at;
        play(&mut war, read_at);
        assert_eq!(last_order(&war).task == Task::Withdraw, called);
        // Asked again, it doesn't repeat itself.
        write(&mut war, Claim::Holding, 38);
        play(&mut war, 16 * MINUTE);
        let orders = war.dispatches().orders().iter();
        assert!(orders.filter(|order| order.task == Task::Withdraw).count() <= 1);
    }
}

#[test]
fn a_steady_platoon_told_to_withdraw_leaves_at_once() {
    let mut war = led_by(Temperament::Steady).next().unwrap();
    assert!(order_arrives(&mut war, Task::Withdraw));
    assert_eq!(
        last_report(&war).written.claim,
        Claim::Received(Answer::Obey)
    );
    war.step();
    assert_eq!(last_report(&war).written.claim, Claim::Withdrawing);
    play(&mut war, 2 * MINUTE);
    assert_eq!(war.battle().holding(), 0);
}

#[test]
fn a_steady_platoon_told_to_hold_until_noon_leaves_at_noon() {
    let mut left_at_noon = 0;
    for mut war in led_by(Temperament::Steady).take(10) {
        war.command(Command::GiveOrder(Task::HoldUntilNoon));
        play_out(&mut war);
        let mut reports = war.dispatches().reports().iter();
        let left = reports.find(|report| report.written.claim == Claim::Withdrawing);
        left_at_noon += usize::from(left.is_some_and(|report| report.written_at == 2 * HOUR));
        assert!(left.is_none_or(|report| report.written_at <= 2 * HOUR));
    }
    assert!(left_at_noon >= 5, "{left_at_noon}");
}

#[test]
fn a_withdrawal_leaves_nobody_on_the_line_not_even_a_late_reserve() {
    let mut joined = 0;
    for mut war in led_by(Temperament::Steady).take(10) {
        war.command(Command::GiveOrder(Task::Withdraw));
        war.command(Command::SendReserve);
        let mut arrived_for = 0;
        while war.ending().is_none() && arrived_for < 5 * MINUTE {
            war.step();
            arrived_for += u64::from(war.battle().squads() == 5);
        }
        if war.ending().is_none() {
            assert_eq!(war.battle().holding(), 0);
            joined += 1;
            play_out(&mut war);
            assert_ne!(war.ending(), Some(Ending::Held));
        }
    }
    assert!(joined >= 5, "{joined}");
}

#[test]
fn squads_withdraw_side_by_side_and_the_reserve_joins_the_line() {
    // Whoever helps the machine gunner stands beside him instead of at his own place. The places of a squad
    // lie evenly around its middle, so everyone else shows where that is together with his opposite. The
    // first man, who never helps, shows how far forward it is.
    let middles = |war: &War, squad: usize| -> Vec<Spot> {
        let men = war.battle().fighters().iter();
        let men: Vec<_> = men.filter(|man| man.role == Role::Finn(squad)).collect();
        assert!(men.iter().filter(|man| man.assists).count() <= 1);
        let pairs = men.iter().zip(men.iter().rev());
        let at_their_places = pairs.filter(|(one, other)| !one.assists && !other.assists);
        let middles: Vec<_> = at_their_places
            .map(|(one, other)| Spot::new(f32::midpoint(one.spot.x, other.spot.x), men[0].spot.z))
            .collect();
        assert!(middles.len() + 2 >= men.len());
        middles
    };
    let is_at = |war: &War, squad: usize, place: Spot| {
        let middles = middles(war, squad);
        middles.iter().all(|middle| middle.distance(place) < 0.01)
    };
    let mut war = led_by(Temperament::Steady).next().unwrap();
    assert!(order_arrives(&mut war, Task::Withdraw));
    play(&mut war, 2 * MINUTE);
    for (squad, x) in [(0, -40.5), (1, -13.5), (2, 13.5), (3, 40.5)] {
        assert!(is_at(&war, squad, Spot::new(x, 85.0)));
    }

    let mut war = general(1);
    let start = middles(&war, 1)[0];
    war.command(Command::SendReserve);
    let arrives_at = war.dispatches().reserve().unwrap().arrives_at;
    play(&mut war, arrives_at + 2 * MINUTE);
    assert!(is_at(&war, 4, Spot::new(0.0, start.z + 4.0)));
}

#[test]
fn a_reserve_goes_only_once_and_engineers_go_back_without_work() {
    let mut war = general(1);
    war.command(Command::SendReserve);
    war.command(Command::SendEngineers);
    let sent = war.clone();
    war.command(Command::SendReserve);
    war.command(Command::SendEngineers);
    assert_eq!(war, sent);
    play(&mut war, 36 * MINUTE);
    assert_eq!(war.battle().squads(), 5);
    // The wire is whole, so the engineers have gone back, and can be sent again.
    let mut men = war.battle().fighters().iter();
    assert!(men.all(|man| man.role != Role::Engineer));
    assert_eq!(war.dispatches().engineers(), None);
    assert!(war.dispatches().reserve().is_some());
}

/// Sends the whole platoon to the rear, or back to its line.
fn move_all(war: &mut War, z: f32) {
    let way = if z > 60.0 { 1.0 } else { -1.0 };
    war.command(Command::Walk(Spot::new(0.0, way)));
    for squad in 0..war.battle().squads() {
        let x = (squad as f32 - 1.5) * 27.0;
        war.command(Command::SendSquad(squad, Spot::new(x, z)));
    }
}

#[test]
fn the_roll_call_judges_deeds_and_not_promises() {
    let mut war = leader(3);
    assert_eq!(war.roll_call(), None);
    war.command(Command::Answer(Answer::Obey));
    for (answer, deed) in [
        (None, Deed::DisobeyedInSecret),
        (Some(Answer::Obey), Deed::DisobeyedInSecret),
        (Some(Answer::Improvise), Deed::Improvised),
        (Some(Answer::Refuse), Deed::RefusedOpenly),
    ] {
        let mut war = leader(3);
        if let Some(answer) = answer {
            war.command(Command::Answer(answer));
        }
        move_all(&mut war, 95.0);
        play_out(&mut war);
        let roll_call = war.roll_call().unwrap();
        assert_eq!((roll_call.deed, roll_call.reason_served), (deed, false));
    }
    let mut kept = 0;
    for seed in 0..12 {
        let mut war = leader(seed);
        war.command(Command::Answer(Answer::Refuse));
        play_out(&mut war);
        let roll_call = war.roll_call().unwrap();
        if war.dispatches().order(war.steps()).task == Task::HoldUntilDark {
            assert_eq!(roll_call.reason_served, war.steps() == DAY);
        }
        if war.ending() == Some(Ending::Held) {
            assert_eq!(roll_call.deed, Deed::Obeyed);
            kept += 1;
        }
    }
    assert!(kept > 0);
}

#[test]
fn an_answer_only_counts_if_it_was_sent_before_disobeying() {
    for (before, after, deed) in [
        (Answer::Obey, Answer::Refuse, Deed::DisobeyedInSecret),
        (Answer::Obey, Answer::Improvise, Deed::DisobeyedInSecret),
        (Answer::Refuse, Answer::Obey, Deed::RefusedOpenly),
    ] {
        let mut war = leader(3);
        war.command(Command::Answer(before));
        move_all(&mut war, 95.0);
        assert!(play_while(&mut war, |war| war.battle().holding() > 0));
        war.command(Command::Answer(after));
        play_out(&mut war);
        assert_eq!(war.roll_call().unwrap().deed, deed);
    }
}

#[test]
fn coming_back_to_the_line_in_time_is_not_leaving_it() {
    let mut kept = 0;
    for seed in 0..12 {
        let mut war = leader(seed);
        move_all(&mut war, 95.0);
        play(&mut war, MINUTE);
        assert_eq!(war.battle().holding(), 0);
        move_all(&mut war, 27.0);
        play(&mut war, 10 * 20);
        war.command(Command::Walk(Spot::new(0.0, 0.0)));
        play_out(&mut war);
        if war.ending() == Some(Ending::Held) {
            assert_eq!(war.roll_call().unwrap().deed, Deed::Obeyed);
            kept += 1;
        }
    }
    assert!(kept > 0);
}

#[test]
fn withdrawing_as_ordered_is_obeying_and_staying_on_is_not() {
    let (mut left, mut stayed) = (0, 0);
    for seed in 0..16 {
        for leaves in [true, false] {
            let mut war = leader(seed);
            write(&mut war, Claim::Holding, 25);
            if !play_until(&mut war, Alert::OrderArrived) || war.battle().leader().fallen {
                continue;
            }
            let arrived = war.steps();
            if leaves {
                move_all(&mut war, 95.0);
            }
            play_out(&mut war);
            let roll_call = war.roll_call().unwrap();
            let saved = war.battle().losses() * 2 < war.battle().finns();
            assert_eq!(roll_call.reason_served, saved);
            if leaves {
                assert_eq!(roll_call.deed, Deed::Obeyed);
                left += 1;
            } else if war.ending() == Some(Ending::Held)
                && !war.battle().leader().fallen
                && war.steps() > arrived + 15 * MINUTE
            {
                assert_eq!(roll_call.deed, Deed::DisobeyedInSecret);
                stayed += 1;
            }
        }
    }
    assert!(left >= 5 && stayed > 0, "{left} and {stayed}");
}

#[test]
fn holding_until_noon_ends_the_promise_at_noon() {
    let (mut early, mut on_time) = (0, 0);
    for mut war in led_by(Temperament::Cautious)
        .take(16)
        .chain(led_by(Temperament::Steady).take(12))
    {
        if !order_arrives(&mut war, Task::HoldUntilNoon) {
            continue;
        }
        play_out(&mut war);
        let mut reports = war.dispatches().reports().iter();
        let left = reports.find(|report| report.written.claim == Claim::Withdrawing);
        let Some(left) = left else { continue };
        let roll_call = war.roll_call().unwrap();
        assert_eq!(roll_call.reason_served, war.steps() >= 2 * HOUR);
        if left.written_at == 2 * HOUR {
            assert_eq!(roll_call.deed, Deed::Obeyed);
            on_time += 1;
        } else if left.written_at + 2 * MINUTE < 2 * HOUR {
            // Whoever is overrun while men still hold the line hasn't left it.
            let has_left = war.battle().holding() == 0;
            let deed = if has_left {
                Deed::DisobeyedInSecret
            } else {
                Deed::Obeyed
            };
            assert_eq!(roll_call.deed, deed);
            early += usize::from(has_left);
        }
    }
    assert!(early > 0 && on_time > 5, "{early} and {on_time}");
}

#[test]
fn staying_long_after_noon_is_disobeying() {
    let mut late = 0;
    for mut war in led_by(Temperament::Stubborn).take(8) {
        if !order_arrives(&mut war, Task::HoldUntilNoon) {
            continue;
        }
        play_out(&mut war);
        let mut reports = war.dispatches().reports().iter();
        let left = reports.find(|report| report.written.claim == Claim::Withdrawing);
        if left.is_some_and(|left| left.written_at == 2 * HOUR + 40 * MINUTE) {
            assert_eq!(war.roll_call().unwrap().deed, Deed::DisobeyedInSecret);
            late += 1;
        }
    }
    assert!(late >= 3, "{late}");
}

#[test]
fn the_roll_call_counts_lies_and_ignored_demands() {
    let (mut ignored, mut answered) = (0, 0);
    // Battles last long, so a few of each are enough.
    for seed in (0..30).rev() {
        if ignored > 2 && answered > 2 {
            break;
        }
        for answers in [false, true] {
            let mut war = leader(seed);
            write(&mut war, Claim::Holding, 3);
            assert!(last_report(&war).is_lie);
            if !play_until(&mut war, Alert::ReportDemanded) {
                continue;
            }
            let asked = war.steps();
            play_while(&mut war, |war| war.steps() < asked + 50 * MINUTE);
            if answers && war.ending().is_none() && !war.battle().leader().fallen {
                let news = war.truly(Claim::NeedHelp);
                war.command(Command::Report { news, runners: 1 });
            }
            play_while(&mut war, |war| war.steps() < asked + HOUR);
            if war.ending().is_some() || war.battle().leader().fallen {
                continue;
            }
            // Whatever is demanded later is answered at once, as long as there is someone to send.
            let mut answers_all = true;
            while war.ending().is_none() && answers_all {
                if war.step().contains(&Alert::ReportDemanded) {
                    let news = war.truly(Claim::NeedHelp);
                    let before = war.dispatches().reports().len();
                    war.command(Command::Report { news, runners: 1 });
                    answers_all = war.dispatches().reports().len() > before;
                }
            }
            if war.ending().is_some() {
                let roll_call = war.roll_call().unwrap();
                assert_eq!(roll_call.lies, 1);
                assert_eq!(roll_call.ignored_demands, usize::from(!answers));
                *(if answers { &mut answered } else { &mut ignored }) += 1;
            }
        }
    }
    assert!(ignored > 0 && answered > 0, "{ignored} and {answered}");
}

#[test]
fn the_general_hears_only_of_reports_and_the_end() {
    let mut war = general(4);
    let alerts = play_out(&mut war);
    let arrived = alerts
        .iter()
        .filter(|alert| **alert == Alert::ReportArrived)
        .count();
    assert_eq!(alerts.last(), Some(&Alert::BattleOver));
    assert_eq!(alerts.len(), arrived + 1);
    let reports = war.dispatches().reports().iter();
    assert!(arrived > 0);
    let now = war.steps();
    assert_eq!(
        arrived,
        reports.filter(|report| report.has_arrived(now)).count()
    );
}

#[test]
fn a_general_and_a_platoon_leader_see_different_things() {
    let alerts = play_out(&mut War::new(4, Post::PlatoonLeader));
    assert!(!alerts.contains(&Alert::ReportArrived));
    assert!(alerts.contains(&Alert::AttackBegan));
}
