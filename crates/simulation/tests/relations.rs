mod common;

use common::*;
use proptest::prelude::*;
use simulation::{
    Alert, Answer, Claim, Command, Deed, Ending, Harshness, Judgement, News, Post, Punishment,
    Relations, RollCall, Spot, Task, Temperament, Verdict, War,
};

/// The Relations a War starts with, changed like this.
fn relations(change: impl Fn(&mut Relations)) -> Relations {
    let mut relations = *leader(1).relations();
    change(&mut relations);
    relations
}

fn trusted(trust: i32) -> Relations {
    relations(|relations| relations.trust = trust)
}

fn feared(fear: i32) -> Relations {
    relations(|relations| relations.fear = fear)
}

/// A day as the Platoon Leader that starts like this and ends however `lead` has it.
fn day(seed: u64, relations: Relations, lead: impl Fn(&mut War)) -> War {
    let mut war = War::on(seed, Post::PlatoonLeader, relations);
    lead(&mut war);
    while war.ending().is_none() {
        fight_well(&mut war);
        war.step();
    }
    war
}

fn lie(war: &mut War) {
    let losses = 1;
    let news = News {
        claim: Claim::Holding,
        losses,
    };
    war.command(Command::Report { news, runners: 1 });
}

fn leave(war: &mut War) {
    war.command(Command::Walk(Spot::new(0.0, 1.0)));
    for squad in 0..4 {
        war.command(Command::SendSquad(squad, Spot::new(0.0, 90.0)));
    }
}

fn verdict(war: &War) -> Verdict {
    war.verdict().unwrap()
}

/// Days that the Platoon Leader saw the end of.
fn days(start: Relations, lead: impl Fn(&mut War) + Copy) -> impl Iterator<Item = War> {
    let days = (0..20).map(move |seed| day(seed, start, lead));
    days.filter(|war| !war.battle().leader().fallen)
}

#[test]
fn standing_follows_what_the_platoon_did() {
    let answer = |answer| {
        move |war: &mut War| {
            war.command(Command::Answer(answer));
            leave(war);
        }
    };
    let start = relations(|_| {});
    let mut kept = 0;
    for war in days(start, |_| {}).take(12) {
        let RollCall {
            deed,
            reason_served,
            ignored_demands,
            ..
        } = war.roll_call().unwrap();
        if deed != Deed::Obeyed {
            continue;
        }
        let ignored = 4 * ignored_demands.min(3) as i32;
        let expected = if reason_served { 6 } else { -6 };
        assert_eq!(verdict(&war).standing, expected - ignored);
        kept += usize::from(reason_served);
    }
    assert!(kept > 3, "{kept}");
    for (said, deed, failed) in [
        (Answer::Obey, Deed::DisobeyedInSecret, -22),
        (Answer::Refuse, Deed::RefusedOpenly, -12),
        (Answer::Improvise, Deed::Improvised, -16),
    ] {
        let war = days(start, answer(said)).next().unwrap();
        let roll_call = war.roll_call().unwrap();
        assert_eq!((roll_call.deed, roll_call.reason_served), (deed, false));
        let ignored = 4 * roll_call.ignored_demands.min(3) as i32;
        assert_eq!(verdict(&war).standing, failed - ignored);
    }
}

#[test]
fn an_improvisation_that_works_is_worth_more_than_obeying() {
    // The platoon leaves the line after the last attack is beaten.
    let improvise = |seed| {
        let mut war = War::on(seed, Post::PlatoonLeader, relations(|_| {}));
        war.command(Command::Answer(Answer::Improvise));
        while war.ending().is_none() {
            fight_well(&mut war);
            war.step();
            if war.steps() == DAY - 10 * MINUTE {
                leave(&mut war);
            }
        }
        war
    };
    let mut worked = 0;
    for war in (0..12).map(improvise) {
        let roll_call = war.roll_call().unwrap();
        if war.battle().leader().fallen || !roll_call.reason_served {
            continue;
        }
        assert_eq!(roll_call.deed, Deed::Improvised);
        let ignored = 4 * roll_call.ignored_demands.min(3) as i32;
        assert_eq!(verdict(&war).standing, 14 - ignored);
        worked += 1;
    }
    assert!(worked > 3, "{worked}");
}

#[test]
fn lies_cost_standing_and_bring_the_next_punishment() {
    let mut punished = [0; 4];
    for harshness in [Harshness::Patient, Harshness::Strict, Harshness::Harsh] {
        for (before, next) in [
            (None, Punishment::Warning),
            (Some(Punishment::Warning), Punishment::WorseSupport),
            (Some(Punishment::WorseSupport), Punishment::Removal),
        ] {
            let start = relations(|relations| {
                relations.harshness = harshness;
                relations.punishment = before;
            });
            let last = next == Punishment::Removal;
            let next = if last && harshness == Harshness::Harsh {
                Punishment::Execution
            } else {
                next
            };
            let thrice = |war: &mut War| (0..3).for_each(|_| lie(war));
            for war in days(start, thrice).take(3) {
                assert_eq!(war.roll_call().unwrap().lies, 3);
                assert!(verdict(&war).standing <= 6 - 24);
                assert_eq!(verdict(&war).punishment, Some(next));
                punished[next as usize] += 1;
            }
        }
    }
    assert!(punished.iter().all(|times| *times > 0), "{punished:?}");
}

#[test]
fn one_lie_is_sometimes_forgiven() {
    let start = relations(|relations| relations.standing = 90);
    let wars: Vec<War> = days(start, lie).take(30).collect();
    let lied_only = |war: &&War| war.roll_call().unwrap().deed == Deed::Obeyed;
    let punished = |war: &&War| verdict(war).punishment.is_some();
    let all = wars.iter().filter(lied_only).count();
    let times = wars.iter().filter(lied_only).filter(punished).count();
    assert!(times * 5 >= all && times * 5 <= all * 3, "{times} of {all}");
}

#[test]
fn low_standing_alone_can_lead_to_removal_but_not_execution() {
    let start = relations(|relations| {
        relations.standing = 5;
        relations.harshness = Harshness::Harsh;
        relations.punishment = Some(Punishment::WorseSupport);
    });
    let mut removed = 0;
    for war in days(start, |_| {}).take(12) {
        let roll_call = war.roll_call().unwrap();
        if roll_call.deed == Deed::Obeyed && roll_call.lies == 0 {
            let punishment = verdict(&war).punishment;
            assert!(punishment.is_none_or(|it| it == Punishment::Removal));
            removed += usize::from(punishment.is_some());
        }
    }
    assert!(removed > 2, "{removed}");
    let fine = relations(|relations| relations.standing = 60);
    for war in days(fine, |_| {}).take(8) {
        let roll_call = war.roll_call().unwrap();
        if roll_call.deed == Deed::Obeyed {
            assert_eq!(verdict(&war).punishment, None);
        }
    }
}

/// Whether the reserve and the engineers come to someone who asks for both with these losses.
fn help(standing: i32, punishment: Option<Punishment>, losses: usize) -> (bool, bool) {
    let start = relations(|relations| {
        relations.standing = standing;
        relations.punishment = punishment;
    });
    // Nothing garbles this day's first Reports.
    for seed in seeds() {
        let mut war = War::on(seed, Post::PlatoonLeader, start);
        for claim in [Claim::NeedHelp, Claim::NeedEngineers] {
            let news = News { claim, losses };
            war.command(Command::Report { news, runners: 1 });
        }
        if war
            .dispatches()
            .reports()
            .iter()
            .any(|report| report.mistake.is_some())
        {
            continue;
        }
        play(&mut war, 16 * MINUTE);
        let sent = war.dispatches();
        return (sent.reserve().is_some(), sent.engineers().is_some());
    }
    unreachable!()
}

#[test]
fn support_depends_on_standing_and_punishment() {
    for (standing, enough) in [(100, 5), (65, 5), (64, 8), (40, 8), (39, 12), (0, 12)] {
        assert_eq!(help(standing, None, enough), (true, true), "{standing}");
        assert_eq!(
            help(standing, None, enough - 1),
            (false, true),
            "{standing}"
        );
    }
    assert_eq!(help(50, Some(Punishment::Warning), 8), (true, true));
    assert_eq!(
        help(100, Some(Punishment::WorseSupport), 30),
        (false, false)
    );
}

/// Steps until the first squad does what it is told, or nothing if it won't.
fn obeys_after(seed: u64, trust: i32) -> Option<u64> {
    let mut war = War::on(seed, Post::PlatoonLeader, trusted(trust));
    war.command(Command::KeepDown(0, true));
    assert_eq!(war.hesitates(0), trust < 39);
    assert!(!war.hesitates(1));
    let mut refused = false;
    while war.hesitates(0) {
        refused |= war.step().contains(&Alert::SquadDisobeyed);
    }
    assert_ne!(war.battle().is_down(0), refused);
    (!refused).then_some(war.steps())
}

#[test]
fn squads_hesitate_and_disobey_when_trust_is_low() {
    for seed in 0..20 {
        for trust in [100, 50, 40] {
            assert_eq!(obeys_after(seed, trust), Some(0));
        }
    }
    let times: Vec<_> = (0..200).map(|seed| obeys_after(seed, 30)).collect();
    assert!(times.iter().all(|time| (20..=100).contains(&time.unwrap())));
    assert!(times.contains(&Some(20)) && times.contains(&Some(100)));
    let times: Vec<_> = (0..200).map(|seed| obeys_after(seed, 0)).collect();
    let refused = times.iter().filter(|time| time.is_none()).count();
    assert!((75..=125).contains(&refused), "{refused}");
    assert_eq!(times.iter().flatten().max(), Some(&400));
}

#[test]
fn a_hesitating_squad_follows_only_the_last_command_about_something() {
    for seed in 0..30 {
        let mut war = War::on(seed, Post::PlatoonLeader, trusted(32));
        war.command(Command::SendSquad(0, Spot::new(-40.0, 80.0)));
        war.command(Command::CallSquad(0));
        war.command(Command::SendSquad(0, Spot::new(-36.0, 60.0)));
        war.command(Command::KeepDown(0, true));
        war.command(Command::KeepDown(1, true));
        play(&mut war, MINUTE);
        assert!(war.battle().is_down(0) && war.battle().is_down(1));
        assert!(!war.hesitates(0));
        let fighters = war.battle().fighters().iter();
        let squad = fighters.filter(|man| man.role == simulation::Role::Finn(0) && !man.fallen);
        for man in squad {
            assert!((59.0..=62.0).contains(&man.spot.z), "{}", man.spot.z);
        }
    }
}

#[test]
fn trust_follows_the_losses() {
    let mut seen = [0; 4];
    let careless = (0..30).map(leader).map(|mut war| {
        play_out(&mut war);
        war
    });
    for war in days(relations(|_| {}), |_| {}).take(20).chain(careless) {
        if war.battle().leader().fallen {
            assert_eq!(
                verdict(&war),
                Verdict {
                    standing: 0,
                    trust: 0,
                    punishment: None
                }
            );
            continue;
        }
        let quarters = war.battle().losses() * 4 / war.battle().finns();
        let band = quarters.min(3);
        assert_eq!(verdict(&war).trust, [10, 0, -12, -24][band]);
        seen[band] += 1;
    }
    assert!(seen[0] + seen[1] > 0 && seen[2] + seen[3] > 0, "{seen:?}");
}

#[test]
fn the_next_day_remembers_the_last_one() {
    let mut war = leader(2);
    assert_eq!(war.next_day(), None);
    let mut lasted = 0;
    for day in 0..6 {
        while war.ending().is_none() {
            fight_well(&mut war);
            war.step();
        }
        let (before, verdict) = (*war.relations(), verdict(&war));
        assert_eq!(before.day, day);
        let next = war.next_day().unwrap();
        assert_eq!(
            next.unix_time() - (war.unix_time() - (war.steps() / 20) as i64),
            86_400
        );
        assert_eq!((next.steps(), next.ending()), (0, None));
        let after = *next.relations();
        if war.battle().leader().fallen || verdict.punishment >= Some(Punishment::Removal) {
            assert_eq!(
                (after.standing, after.trust, after.punishment),
                (50, 50, None)
            );
        } else {
            assert_eq!(
                after.standing,
                (before.standing + verdict.standing).clamp(0, 100)
            );
            assert_eq!(after.trust, (before.trust + verdict.trust).clamp(0, 100));
            assert_eq!(after.punishment, before.punishment.max(verdict.punishment));
            lasted += 1;
        }
        assert_eq!(after.harshness, before.harshness);
        war = next;
    }
    assert!(lasted > 0);
}

/// A day as the Branch General over a platoon that feels like this.
fn commanded(seed: u64, relations: Relations) -> War {
    War::on(seed, Post::BranchGeneral, relations)
}

#[test]
fn punishing_a_leader_raises_fear_and_brings_another() {
    let order = [Command::RemoveLeader, Command::ExecuteLeader];
    for (command, fear, trust, standing) in [(order[0], 15, 40, 50), (order[1], 35, 20, 30)] {
        for seed in 0..10 {
            let mut war = commanded(seed, relations(|_| {}));
            let before = war.officer();
            war.command(command);
            let changed = *war.relations();
            assert_eq!(
                (changed.fear, changed.trust, changed.standing),
                (fear, trust, standing)
            );
            assert!(!war.leader_can_be_punished());
            war.command(Command::ExecuteLeader);
            assert_eq!(*war.relations(), changed);
            play(&mut war, 20 * MINUTE - 1);
            assert_eq!(war.officer(), before);
            play(&mut war, 15 * MINUTE + 1);
            assert_ne!(war.officer(), before);
            assert!(war.leader_can_be_punished() || war.battle().leader().fallen);
        }
    }
    let mut war = leader(1);
    let before = war.clone();
    war.command(Command::ExecuteLeader);
    assert_eq!(war, before);
}

#[test]
fn the_guilty_can_be_executed_at_a_lower_price() {
    let mut checked = 0;
    for seed in 0..30 {
        let mut war = commanded(seed, trusted(30));
        play_out(&mut war);
        if war.battle().leader().fallen {
            continue;
        }
        let guilty = war.roll_call().unwrap().deed != Deed::Obeyed;
        let mut next = war.clone();
        war.command(Command::ExecuteLeader);
        let changed = war.relations();
        let expected = if guilty { (25, 50) } else { (0, 30) };
        assert_eq!((changed.trust, changed.standing), expected);
        assert_ne!(war.next_day().unwrap().officer(), war.officer());
        // Left in place, they are still guilty the day after.
        next = next.next_day().unwrap();
        assert_eq!(next.officer().temperament, war.officer().temperament);
        let standing = next.relations().standing;
        next.command(Command::ExecuteLeader);
        assert_eq!(next.relations().standing == standing, guilty);
        checked += usize::from(guilty);
    }
    assert!(checked > 2, "{checked}");
}

#[test]
fn a_replacement_isnt_blamed_for_what_happened_before() {
    let mut blameless = 0;
    for seed in 0..30 {
        let mut war = commanded(seed, relations(|relations| relations.fear = 100));
        let lied = |war: &War| {
            war.dispatches()
                .reports()
                .iter()
                .any(|report| report.is_lie)
        };
        if !play_while(&mut war, |war| !lied(war)) || !war.leader_can_be_punished() {
            continue;
        }
        war.command(Command::ExecuteLeader);
        let standing = war.relations().standing;
        assert_eq!(standing, 50);
        let written = war.dispatches().reports().len();
        play_while(&mut war, |war| {
            !war.leader_can_be_punished() && !war.battle().leader().fallen
        });
        let new_lies = war.dispatches().reports()[written..]
            .iter()
            .any(|report| report.is_lie);
        let is_over = war.ending().is_some() || war.battle().leader().fallen;
        if is_over || new_lies || war.battle().holding() == 0 {
            continue;
        }
        war.command(Command::ExecuteLeader);
        assert_eq!(war.relations().standing, 30);
        blameless += 1;
    }
    assert!(blameless > 0, "{blameless}");
}

#[test]
fn afraid_leaders_hide_trouble() {
    let mut lying_days = [0; 3];
    for (index, fear) in [20, 50, 80].into_iter().enumerate() {
        for seed in 0..10 {
            let mut war = commanded(seed, feared(fear));
            play_out(&mut war);
            let lies = war.roll_call().unwrap().lies;
            lying_days[index] += usize::from(lies > 0);
            let temperament = war.temperament();
            for report in war
                .dispatches()
                .reports()
                .iter()
                .filter(|report| report.is_lie)
            {
                assert!(report.true_losses > 0);
                assert!(!matches!(
                    report.written.claim,
                    Claim::NeedHelp | Claim::Withdrawing
                ));
                let honest = match temperament {
                    simulation::Temperament::Cautious => report.true_losses * 3 / 2 + 2,
                    simulation::Temperament::Steady => report.true_losses,
                    simulation::Temperament::Stubborn => report.true_losses / 2,
                };
                assert_eq!(report.written.losses, honest / 3);
            }
        }
    }
    assert_eq!(lying_days[0], 0);
    assert!(
        (1..=9).contains(&lying_days[1]) && lying_days[2] >= 9,
        "{lying_days:?}"
    );
}

/// Whether the platoon refuses its first Order of the day.
fn refuses(seed: u64, trust: i32, fear: i32) -> bool {
    let start = relations(|relations| (relations.trust, relations.fear) = (trust, fear));
    let mut war = commanded(seed, start);
    war.step();
    war.dispatches().answer() == Some(Answer::Refuse)
}

#[test]
fn leaders_refuse_without_trust_unless_they_are_afraid() {
    let times = |trust, fear| (0..200).filter(|seed| refuses(*seed, trust, fear)).count();
    assert_eq!((times(45, 0), times(0, 50), times(0, 100)), (0, 0, 0));
    let (never_trusted, afraid) = (times(0, 0), times(0, 25));
    assert!((130..=170).contains(&never_trusted), "{never_trusted}");
    assert!((55..=95).contains(&afraid), "{afraid}");
}

#[test]
fn a_leader_who_refuses_to_hold_goes_at_the_first_losses() {
    let mut left = 0;
    for seed in (0..30).filter(|seed| refuses(*seed, 0, 0)) {
        let mut war = commanded(seed, trusted(0));
        play_while(&mut war, |war| {
            let mut reports = war.dispatches().reports().iter();
            !reports.any(|report| report.written.claim == Claim::Withdrawing)
        });
        let answered = war.dispatches().reports()[0].written.claim;
        assert_eq!(answered, Claim::Received(Answer::Refuse));
        if war.ending().is_some() || war.battle().leader().fallen {
            continue;
        }
        let (losses, finns) = (war.battle().losses(), war.battle().finns());
        assert!(losses * 10 >= finns);
        play_out(&mut war);
        if war.dispatches().orders().len() == 1 && war.battle().holding() == 0 {
            left += usize::from(war.roll_call().unwrap().deed == Deed::RefusedOpenly);
        }
    }
    assert!(left > 5, "{left}");
}

#[test]
fn a_leader_who_refuses_to_leave_stays() {
    let mut stayed = 0;
    for seed in 0..30 {
        let mut war = commanded(seed, trusted(0));
        if !order_arrives(&mut war, Task::Withdraw) {
            continue;
        }
        let refused = war.dispatches().answer() == Some(Answer::Refuse);
        play(&mut war, HOUR / 4);
        if war.battle().losses() == 0 && war.ending().is_none() {
            assert!(!refused || war.battle().holding() == 38);
            stayed += usize::from(refused);
        }
    }
    assert!(stayed > 2, "{stayed}");
}

#[test]
fn a_general_out_of_favour_has_no_reserve_but_is_never_removed() {
    for (standing, comes) in [(35, true), (34, false)] {
        let start = relations(|relations| relations.standing = standing);
        let mut war = commanded(1, start);
        war.command(Command::SendReserve);
        assert_eq!(war.dispatches().reserve().is_some(), comes);
    }
    for seed in 0..10 {
        for standing in [60, 5] {
            let start =
                relations(|relations| (relations.standing, relations.fear) = (standing, 40));
            let mut war = commanded(seed, start);
            play_out(&mut war);
            let verdict = verdict(&war);
            let expected = match war.ending().unwrap() {
                Ending::Held => 6,
                Ending::GivenUp => -8,
                Ending::Overrun => -14,
            };
            assert_eq!((verdict.standing, verdict.punishment), (expected, None));
            let next = *war.next_day().unwrap().relations();
            assert_eq!(next.standing, (standing + expected).max(0));
            assert_eq!(next.fear, 40);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 8, max_shrink_iters: 0, ..Default::default() })]

    #[test]
    fn relations_stay_in_range(seed: u64, trust in 0..=100, standing in 0..=100, fear in 0..=100) {
        let start = relations(|relations| {
            (relations.trust, relations.standing, relations.fear) = (trust, standing, fear);
        });
        let mut war = commanded(seed, start);
        war.command(Command::ExecuteLeader);
        play_out(&mut war);
        war.command(Command::RemoveLeader);
        let after = *war.next_day().unwrap().relations();
        for value in [after.trust, after.standing, after.fear] {
            prop_assert!((0..=100).contains(&value));
        }
    }
}

/// The third day of Wars in which the Platoon Leader, who leads like this, came through both others.
fn after_two_days(lead: impl Fn(&mut War), fight: impl Fn(&mut War)) -> Vec<War> {
    let play = |seed| {
        let mut war = leader(seed);
        while war.relations().day < 2 {
            lead(&mut war);
            while war.ending().is_none() {
                fight(&mut war);
                war.step();
            }
            if war.battle().leader().fallen {
                return None;
            }
            war = war.next_day().unwrap();
        }
        Some(war)
    };
    (0..12).filter_map(play).collect()
}

#[test]
fn opposite_choices_lead_to_different_support_and_behaviour() {
    let loyal = after_two_days(|war| war.command(Command::Answer(Answer::Obey)), fight_well);
    // Leaves the squads to themselves, and lies about it.
    let abandon = |war: &mut War| {
        war.command(Command::Answer(Answer::Refuse));
        war.command(Command::Walk(Spot::new(0.0, 1.0)));
        (0..3).for_each(|_| lie(war));
    };
    let reckless = after_two_days(abandon, |_| {});
    let gets_help = |war: &War| matches!(war.relations().losses_worth_a_reserve(), Some(..=8));
    let at_once = |war: &War| {
        let mut war = war.clone();
        war.command(Command::KeepDown(1, true));
        !war.hesitates(1)
    };
    let part = |wars: &[War], is: &dyn Fn(&War) -> bool| {
        assert!(wars.len() > 3);
        wars.iter().filter(|war| is(war)).count() as f32 / wars.len() as f32
    };
    assert!(part(&loyal, &gets_help) > part(&reckless, &gets_help));
    assert!(part(&loyal, &at_once) > part(&reckless, &at_once));
}

#[test]
fn a_demand_for_a_report_doesnt_undo_a_refusal() {
    let mut checked = 0;
    for seed in (0..30).filter(|seed| refuses(*seed, 0, 0)) {
        let mut war = commanded(seed, trusted(0));
        if order_arrives(&mut war, Task::SendReport) {
            assert_eq!(war.dispatches().answer(), Some(Answer::Refuse));
            checked += 1;
        }
    }
    assert!(checked > 5, "{checked}");
}

#[test]
fn an_overtaken_order_does_not_hide_a_leaders_refusal() {
    let mut overtaken = 0;
    for seed in seeds() {
        let mut war = commanded(seed, trusted(10));
        war.command(Command::GiveOrder(Task::HoldUntilNoon));
        war.command(Command::GiveOrder(Task::HoldUntilDark));
        play(&mut war, 15 * MINUTE);
        let dispatches = war.dispatches();
        let orders = dispatches.orders();
        let is_overtaken = orders[1].arrives_at > orders[2].arrives_at;
        if is_overtaken && dispatches.answer() == Some(Answer::Refuse) {
            let reports = dispatches.reports().iter().rev();
            let mut answers = reports.filter(|it| matches!(it.written.claim, Claim::Received(_)));
            let last = answers.next().map(|it| it.written.claim);
            assert_eq!(last, Some(Claim::Received(Answer::Refuse)));
            overtaken += 1;
        }
        if overtaken > 5 {
            return;
        }
    }
    panic!("{overtaken}");
}

#[test]
fn officers_have_their_own_service_records() {
    let record = |seed| {
        let war = leader(seed);
        assert_eq!(war.service_record(), war.officer().service_record);
        war.service_record() % 3
    };
    let records: Vec<u64> = (0..40).map(record).collect();
    assert!((0..3).all(|line| records.contains(&line)));
}

/// Wars whose hesitating squads have a tank at their line.
fn with_a_tank_at_the_line() -> impl Iterator<Item = War> {
    (0..30).filter_map(|seed| {
        let mut war = War::on(seed, Post::PlatoonLeader, trusted(32));
        keep_down(&mut war, true);
        let arrived = play_while(&mut war, |war| {
            let mut tanks = war.battle().tanks().iter();
            !tanks.any(|tank| tank.runs() && tank.spot.z > 33.0)
        });
        (arrived && !war.battle().leader().fallen).then_some(war)
    })
}

/// Whether anyone in squad 1 runs, which only hunters do.
fn squad_runs(war: &War) -> bool {
    let squad = |man: &&simulation::Fighter| man.role == simulation::Role::Finn(1);
    let mut men = war.battle().fighters().iter().filter(squad);
    men.any(|man| !man.fallen && man.spot.distance(man.was) > 0.1)
}

#[test]
fn a_new_destination_overtakes_a_hunt_that_the_squad_hesitates_about() {
    let (mut hunted, mut went) = (0, 0);
    for mut war in with_a_tank_at_the_line() {
        let runs = |mut war: War| {
            play(&mut war, 90);
            squad_runs(&war)
        };
        war.command(Command::HuntTank(1));
        hunted += usize::from(runs(war.clone()));
        for go in [
            Command::CallSquad(1),
            Command::SendSquad(1, Spot::new(0.0, 80.0)),
        ] {
            let mut war = war.clone();
            war.command(go);
            let hunts = runs(war.clone());
            play(&mut war, 90);
            // Without a leader the squads decide for themselves.
            if war.battle().leader().fallen {
                continue;
            }
            assert!(!hunts, "{go:?}");
            went += 1;
        }
    }
    assert!(hunted > 5 && went > 10, "{hunted} {went}");
}

#[test]
fn a_hesitating_squad_does_what_it_was_told_in_that_order() {
    let (mut hunts, mut called_first) = (0, 0);
    for war in with_a_tank_at_the_line() {
        // Going somewhere calls hunters back, so it must not come after the hunt.
        let still_hunts = |go: Option<Command>| {
            let mut war = war.clone();
            for command in go.into_iter().chain([Command::HuntTank(1)]) {
                war.command(command);
            }
            play_while(&mut war, |war| war.hesitates(1));
            play(&mut war, 2);
            squad_runs(&war)
        };
        if still_hunts(None) {
            hunts += 1;
            // Some squads lose the men with the charges while they come.
            called_first += usize::from(still_hunts(Some(Command::CallSquad(1))));
        }
    }
    assert!(
        hunts > 5 && called_first * 4 > hunts * 3,
        "{hunts} {called_first}"
    );
}

#[test]
fn a_punished_leader_no_longer_decides_anything() {
    let (mut lied, mut refused, mut answered) = (0, 0, 0);
    for seed in 0..30 {
        let start = relations(|relations| (relations.trust, relations.fear) = (0, 0));
        let mut war = commanded(seed, start);
        war.command(Command::RemoveLeader);
        war.command(Command::GiveOrder(Task::HoldUntilNoon));
        play(&mut war, 20 * MINUTE - 1);
        refused += usize::from(war.dispatches().answer() == Some(Answer::Refuse));
        answered += usize::from(!war.dispatches().reports().is_empty());
        let mut war = commanded(seed, feared(100));
        play_while(&mut war, |war| war.battle().losses() == 0);
        if !war.leader_can_be_punished() {
            continue;
        }
        let written = war.dispatches().reports().len();
        war.command(Command::RemoveLeader);
        war.command(Command::GiveOrder(Task::SendReport));
        play(&mut war, 20 * MINUTE - 1);
        let reports = war.dispatches().reports()[written..].iter();
        lied += reports.filter(|report| report.is_lie).count();
    }
    assert!(answered > 15, "{answered}");
    assert_eq!((lied, refused), (0, 0));
}

#[test]
fn a_platoon_without_a_leader_leaves_as_soon_as_a_steady_one_would() {
    let mut left = 0;
    for mut war in led_by(Temperament::Stubborn).take(10) {
        war.command(Command::GiveOrder(Task::Withdraw));
        play_while(&mut war, |war| war.dispatches().answer().is_none());
        war.command(Command::RemoveLeader);
        let arrived = war.steps();
        let going = |war: &War| {
            let mut reports = war.dispatches().reports().iter();
            !reports.any(|report| report.written.claim == Claim::Withdrawing)
        };
        if play_while(&mut war, going) {
            assert!(war.steps() <= arrived + 1, "{}", war.steps() - arrived);
            left += 1;
        }
    }
    assert!(left > 6, "{left}");
}

#[test]
fn a_platoon_leader_loses_trust_by_blaming_those_who_did_nothing_wrong() {
    let mut war = leader(1);
    let trust = war.relations().trust;
    for _ in 0..2 {
        war.command(Command::Judge(1, Judgement::Blame));
    }
    assert_eq!(war.relations().trust, trust - 4);
    assert_eq!(war.battle().squad_leaders_standing(1), Some(40));
    assert_eq!(war.battle().squad_leaders_standing(0), Some(50));
}

#[test]
fn nobody_but_the_platoon_leader_judges_squad_leaders() {
    let mut war = War::new(1, Post::BranchGeneral);
    war.command(Command::Judge(1, Judgement::Praise));
    assert_eq!(war.battle().squad_leaders_standing(1), Some(50));
    assert!(war.battle().can_be_judged(1));
}
