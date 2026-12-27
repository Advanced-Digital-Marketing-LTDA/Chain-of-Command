use proptest::prelude::*;
use simulation::{Alert, Answer, Claim, Command, Ending, Post, Role, Spot, Task, War};

const MINUTE: u64 = 60 * War::STEPS_PER_SECOND as u64;
const DAY: u64 = 6 * 60 * MINUTE;

fn general(seed: u64) -> War {
    War::new(seed, Post::BranchGeneral)
}

fn leader(seed: u64) -> War {
    War::new(seed, Post::PlatoonLeader)
}

/// Plays on until this happens or the day ends. Returns whether it happened.
fn play_until(war: &mut War, wanted: Alert) -> bool {
    for _ in 0..=DAY {
        if war.step().contains(&wanted) {
            return true;
        }
        if war.ending().is_some() {
            break;
        }
    }
    false
}

/// Plays the whole day. Returns everything that needed the player.
fn play_out(war: &mut War) -> Vec<Alert> {
    let mut alerts = Vec::new();
    for _ in 0..=DAY {
        alerts.extend(war.step());
        if war.ending().is_some() {
            return alerts;
        }
    }
    panic!("the day never ended");
}

#[test]
fn the_day_starts_with_an_order_to_hold_until_dark() {
    let mut war = leader(1);
    let order = war.dispatches().order(0);
    assert_eq!((order.task, order.arrives_at), (Task::HoldUntilDark, 0));
    assert_eq!(war.dispatches().answer(), None);
    war.command(Command::Answer(Answer::Improvise));
    assert_eq!(war.dispatches().answer(), Some(Answer::Improvise));
}

#[test]
fn each_post_can_only_do_its_own_work() {
    let mut war = leader(1);
    let before = war.clone();
    war.command(Command::GiveOrder(Task::Withdraw));
    war.command(Command::SendReserve);
    assert_eq!(war, before);

    let mut war = general(1);
    let before = war.clone();
    war.command(Command::Answer(Answer::Refuse));
    war.command(Command::Report(Claim::NeedHelp));
    war.command(Command::CallSquad(0));
    assert_eq!(war, before);
}

#[test]
fn a_new_report_waits_for_the_runner() {
    let mut war = leader(1);
    war.command(Command::Report(Claim::Holding));
    assert!(war.dispatches().report_on_its_way(war.steps()));
    war.command(Command::Report(Claim::NeedHelp));
    assert_eq!(war.dispatches().reports().len(), 1);
    let arrives = war.dispatches().reports()[0].arrives_at;
    for _ in 0..arrives {
        war.step();
    }
    assert!(!war.dispatches().report_on_its_way(war.steps()));
    war.command(Command::Report(Claim::NeedHelp));
    assert_eq!(war.dispatches().reports().len(), 2);
}

#[test]
fn the_staff_sends_help_when_it_reads_a_plea_unless_the_order_was_refused() {
    let mut helped = 0;
    for seed in 0..12 {
        for answer in [Answer::Obey, Answer::Improvise, Answer::Refuse] {
            let mut war = leader(seed);
            war.command(Command::Answer(answer));
            war.command(Command::Report(Claim::NeedHelp));
            let report = war.dispatches().reports()[0];
            for _ in 0..report.arrives_at {
                assert!(war.dispatches().reserve().is_none());
                assert!(!war.step().contains(&Alert::ReportArrived));
            }
            let expected = report.read.claim == Claim::NeedHelp && answer != Answer::Refuse;
            assert_eq!(war.dispatches().reserve().is_some(), expected);
            if expected {
                helped += 1;
                assert!(play_until(&mut war, Alert::ReserveArrived));
                let took = war.steps() - report.arrives_at;
                assert!((20 * MINUTE..=35 * MINUTE).contains(&took));
                assert_eq!((war.battle().squads(), war.battle().strength(3)), (4, 12));
            }
        }
    }
    assert!(helped > 12);
}

#[test]
fn the_reserve_goes_only_once() {
    let mut war = general(1);
    war.command(Command::SendReserve);
    let sent = war.clone();
    war.command(Command::SendReserve);
    assert_eq!(war, sent);
    for _ in 0..36 * MINUTE {
        war.step();
    }
    assert_eq!(war.battle().squads(), 4);
}

#[test]
fn some_reports_are_wrong_and_most_are_late() {
    let (mut wrong_claim, mut too_many, mut too_few, mut total) = (0, 0, 0, 0);
    for seed in 0..16 {
        let mut war = general(seed);
        play_out(&mut war);
        for report in war.dispatches().reports() {
            total += 1;
            wrong_claim += usize::from(report.read.claim != report.written.claim);
            too_many += usize::from(report.read.losses > report.written.losses);
            too_few += usize::from(report.read.losses < report.written.losses);
            if report.read.losses > report.written.losses {
                assert_eq!(report.read.losses, report.written.losses * 2 + 5);
            } else if report.read.losses < report.written.losses {
                assert_eq!(report.read.losses, report.written.losses / 3);
            }
        }
    }
    assert!(total >= 25, "{total}");
    let wrong = wrong_claim + too_many + too_few;
    assert!(wrong_claim > 0 && too_many > 0 && too_few > 0);
    assert!(
        (total / 5..=total * 3 / 5).contains(&wrong),
        "{wrong} of {total}"
    );
}

#[test]
fn a_wrong_claim_swaps_good_news_and_bad() {
    let (mut worse, mut better) = (0, 0);
    for seed in 0..40 {
        let mut war = general(seed);
        play_out(&mut war);
        for report in war.dispatches().reports() {
            let (written, read) = (report.written.claim, report.read.claim);
            if written != read {
                assert_eq!(report.written.losses, report.read.losses);
                if written == Claim::Holding {
                    assert_eq!(read, Claim::NeedHelp);
                    worse += 1;
                } else {
                    assert_eq!(read, Claim::Holding);
                    better += 1;
                }
            }
        }
    }
    assert!(worse > 0 && better > 0, "{worse} and {better}");
}

#[test]
fn reports_without_losses_are_wrong_as_often_as_others() {
    let (mut wrong, mut total) = (0, 0);
    for seed in 0..300 {
        let mut war = general(seed);
        war.command(Command::GiveOrder(Task::Withdraw));
        for _ in 0..war.dispatches().last_order().arrives_at {
            war.step();
        }
        let report = war.dispatches().reports()[0];
        if report.written.losses == 0 {
            total += 1;
            wrong += usize::from(report.read != report.written);
        }
    }
    assert!(total >= 200, "{total}");
    assert!(
        (total * 34 / 100..=total * 46 / 100).contains(&wrong),
        "{wrong} of {total}"
    );
}

#[test]
fn the_platoon_obeys_the_newest_order_it_has_received() {
    let mut war = general(2);
    war.command(Command::GiveOrder(Task::Withdraw));
    let order = war.dispatches().last_order();
    assert_eq!(order.written_at, 0);
    assert!((5 * MINUTE..=20 * MINUTE).contains(&order.arrives_at));
    for _ in 1..order.arrives_at {
        war.step();
        assert_eq!(
            war.dispatches().order(war.steps()).task,
            Task::HoldUntilDark
        );
    }
    assert!(war.dispatches().reports().is_empty());
    war.step();
    assert_eq!(war.dispatches().order(war.steps()).task, Task::Withdraw);
    assert_eq!(
        war.dispatches().reports()[0].written.claim,
        Claim::Withdrawing
    );
    for _ in 0..2 * MINUTE {
        war.step();
    }
    assert_eq!(war.battle().holding(), 0);
}

#[test]
fn an_order_never_overtakes_an_earlier_one() {
    for seed in 0..30 {
        let mut war = general(seed);
        war.command(Command::GiveOrder(Task::Withdraw));
        let first = war.dispatches().last_order();
        war.command(Command::GiveOrder(Task::HoldUntilNoon));
        assert!(war.dispatches().last_order().arrives_at >= first.arrives_at);
        assert_eq!(war.dispatches().last_order().task, Task::HoldUntilNoon);
    }
}

#[test]
fn a_platoon_told_to_hold_until_noon_leaves_at_noon() {
    let mut left_at_noon = 0;
    for seed in 0..10 {
        let mut war = general(seed);
        war.command(Command::GiveOrder(Task::HoldUntilNoon));
        play_out(&mut war);
        let left = war
            .dispatches()
            .reports()
            .iter()
            .find(|report| report.written.claim == Claim::Withdrawing);
        left_at_noon += usize::from(left.is_some_and(|report| report.written_at == 120 * MINUTE));
        assert!(left.is_none_or(|report| report.written_at <= 120 * MINUTE));
    }
    assert!(left_at_noon >= 5, "{left_at_noon}");
}

#[test]
fn a_withdrawal_leaves_nobody_on_the_line_not_even_a_late_reserve() {
    let mut joined = 0;
    for seed in 0..10 {
        let mut war = general(seed);
        war.command(Command::GiveOrder(Task::Withdraw));
        war.command(Command::SendReserve);
        let mut arrived_for = 0;
        while war.ending().is_none() && arrived_for < 5 * MINUTE {
            war.step();
            arrived_for += u64::from(war.battle().squads() == 4);
        }
        if war.ending().is_none() {
            assert_eq!(war.battle().holding(), 0, "seed {seed}");
            joined += 1;
            play_out(&mut war);
            assert_ne!(war.ending(), Some(Ending::Held), "seed {seed}");
        }
    }
    assert!(joined >= 5, "{joined}");
}

#[test]
fn squads_withdraw_side_by_side_and_the_reserve_joins_the_line() {
    let place = |war: &War, squad: usize| {
        let men = war.battle().fighters().iter();
        let men: Vec<_> = men.filter(|man| man.role == Role::Finn(squad)).collect();
        men[men.len() / 2].spot
    };
    let mut war = general(1);
    war.command(Command::GiveOrder(Task::Withdraw));
    for _ in 0..war.dispatches().last_order().arrives_at + 2 * MINUTE {
        war.step();
    }
    for (squad, x) in [(0, -36.0), (1, 0.0), (2, 36.0)] {
        assert!(place(&war, squad).distance(Spot::new(x, 85.0)) < 0.01);
    }

    let mut war = general(1);
    let start = place(&war, 1);
    war.command(Command::SendReserve);
    let arrives_at = war.dispatches().reserve().unwrap().arrives_at;
    for _ in 0..arrives_at + 2 * MINUTE {
        war.step();
    }
    assert!(place(&war, 3).distance(Spot::new(start.x, start.z + 4.0)) < 0.01);
}

#[test]
fn the_platoon_reports_when_the_reserve_arrives() {
    let mut heard = 0;
    for seed in 0..10 {
        let mut war = general(seed);
        for _ in 0..MINUTE {
            war.step();
        }
        war.command(Command::SendReserve);
        let reserve = war.dispatches().reserve().unwrap();
        assert_eq!(reserve.sent_at, MINUTE);
        assert_eq!(reserve.due(), 21 * MINUTE..=36 * MINUTE);
        assert!(reserve.due().contains(&reserve.arrives_at));
        play_out(&mut war);
        let told: Vec<_> = war
            .dispatches()
            .reports()
            .iter()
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
        war.command(Command::Report(Claim::NeedHelp));
        if play_until(&mut war, Alert::ReserveArrived) && !war.battle().leader().fallen {
            assert_eq!(war.dispatches().reports().len(), 1);
            seen += 1;
        }
    }
    assert!(seen > 0);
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
    let now = war.steps();
    let reports = war.dispatches().reports();
    assert!(arrived > 0);
    assert_eq!(
        arrived,
        reports
            .iter()
            .filter(|report| report.arrives_at <= now)
            .count()
    );
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 6, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn a_platoon_on_its_own_reports_every_beaten_attack_honestly(seed: u64) {
        let mut war = general(seed);
        let mut withdrew = false;
        for _ in 0..=DAY {
            if war.ending().is_some() {
                break;
            }
            let before = war.dispatches().reports().len();
            war.step();
            let reports = war.dispatches().reports();
            prop_assert!(reports.len() <= before + 1);
            if reports.len() > before {
                let report = reports[before];
                let losses = war.battle().losses();
                prop_assert_eq!(report.written.losses, losses);
                prop_assert_eq!(report.written_at, war.steps());
                let took = report.arrives_at - report.written_at;
                prop_assert!((5 * MINUTE..=40 * MINUTE).contains(&took));
                prop_assert!(!withdrew);
                let expected = if losses >= 24 {
                    Claim::Withdrawing
                } else if losses >= 10 {
                    Claim::NeedHelp
                } else {
                    Claim::Holding
                };
                prop_assert_eq!(report.written.claim, expected);
                withdrew = expected == Claim::Withdrawing;
            }
        }
        if war.ending() == Some(Ending::Held) && !withdrew {
            prop_assert_eq!(war.dispatches().reports().len(), 3);
        }
    }
}
