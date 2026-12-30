//! Everything that happens can be followed back to what caused it.

use std::collections::BTreeMap;

use proptest::prelude::*;
use simulation::{
    Answer, Claim, Command, EventId, Front, Happening, Judgement, Place, Priority, Sector,
    SectorCommand, Side, Task, Trace, Unit, War, What, Who,
};

const HOUR: u64 = 60 * 60 * War::STEPS_PER_SECOND as u64;

/// A battle in which the player gives an Order every hour as the Branch General.
fn commanded(seed: u64, hours: u64, commands: &[SectorCommand]) -> Front {
    let mut front = Front::of_a_general(seed);
    for step in 0..=hours * HOUR {
        if step % HOUR == HOUR / 2 {
            let next = (step / HOUR) as usize;
            front.command_sector(commands[next % commands.len()]);
        }
        front.step();
    }
    front
}

fn busy() -> Vec<SectorCommand> {
    let place = Place {
        east: 3_100,
        north: 2_500,
    };
    vec![
        SectorCommand::Order {
            unit: 1,
            task: Task::Patrol(place),
        },
        SectorCommand::Prioritise(4, Priority::High),
        SectorCommand::Order {
            unit: 5,
            task: Task::Defend(place),
        },
        SectorCommand::SendEngineers(4),
        SectorCommand::Shell(place),
        SectorCommand::Order {
            unit: 4,
            task: Task::Attack(place),
        },
        SectorCommand::RemoveCommander(3),
    ]
}

/// Checks that everything but the beginning has causes, all of them earlier.
fn check_causes(trace: &Trace) {
    assert!(trace.len() > 100, "{}", trace.len());
    for (id, event) in trace.all() {
        let begins = event.what == What::Begins;
        let is_explained = !event.causes.is_empty() || event.by_the_player || begins;
        assert!(is_explained, "{event:?} has no cause");
        assert!(event.causes.iter().all(|cause| *cause < id), "{event:?}");
        let mut each_once = event.causes.clone();
        each_once.dedup();
        assert_eq!(each_once, event.causes);
        for cause in &event.causes {
            assert!(trace.get(*cause).at <= event.until, "{event:?}");
        }
    }
}

/// Men and tanks that everyone has got and lost so far, and what their Morale has come to.
fn sums(trace: &Trace) -> BTreeMap<Who, (i32, i32, f32)> {
    let mut sums = BTreeMap::<Who, (i32, i32, f32)>::new();
    for (_, event) in trace.all() {
        if let What::Fares {
            men, tanks, morale, ..
        } = event.what
        {
            let sum = sums.entry(event.who).or_default();
            *sum = (sum.0 + men, sum.1 + tanks, sum.2 + morale);
        }
    }
    sums
}

fn check_sums(sector: &Sector, skipped: Option<(usize, usize)>) {
    let sums = sums(sector.trace());
    for (unit, company) in sector.units().iter().enumerate() {
        for (index, platoon) in company.platoons().iter().enumerate() {
            if Some((unit, index)) != skipped {
                let sum = sums[&Who::Platoon(unit, index)];
                assert_eq!(sum.0, platoon.men() as i32, "{unit} {index}");
                // Of 100 Morale, only changes below 0.05 aren't noted at once.
                let missing = (sum.2 - platoon.morale()).abs();
                assert!(platoon.men() == 0 || missing < 0.051, "{unit} {index}");
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn everything_but_the_beginning_has_a_cause(seed in 0_u64..1000) {
        let front = commanded(seed, 14, &busy());
        let trace = front.sector().trace();
        check_causes(trace);
        check_sums(front.sector(), None);
        let mut orders = trace.all().filter(|(_, it)| matches!(it.what, What::Orders(..)));
        prop_assert!(orders.all(|(_, it)| it.by_the_player && it.who == Who::General));
    }
}

#[test]
fn the_platoon_that_is_fought_man_by_man_has_causes_too() {
    let mut front = Front::new(3);
    let mut step = 0;
    while step < 11 * HOUR && front.war().ending().is_none() {
        step += 1;
        if step % (HOUR / 4) == 0 {
            let squad = (step / (HOUR / 4) % 3) as usize;
            let spot = front.war().battle().player().spot;
            front.command(Command::SendSquad(squad, spot));
        }
        front.step();
    }
    let trace = front.sector().trace();
    check_causes(trace);
    check_sums(front.sector(), Some(front.platoon()));
    let sums = sums(trace);
    let (unit, index) = front.platoon();
    let battle = front.war().battle();
    for squad in 0..battle.squads() {
        let left = sums
            .get(&Who::Squad(unit, index, squad))
            .map_or(0, |it| it.0);
        assert!(left <= 0, "a squad only loses men on the first morning");
    }
}

/// Whether something like this led straight to something like that, in one of a few battles.
fn leads_to(
    commands: &[SectorCommand],
    cause: impl Fn(&Happening) -> bool,
    effect: impl Fn(&Happening) -> bool,
) -> bool {
    (0..8).any(|seed| {
        let mut front = commanded(seed, 24, commands);
        // Commanders think about the day once it is over.
        if front.sector().winner().is_none() {
            front.next_day();
        }
        let trace = front.sector().trace();
        trace.all().any(|(id, event)| {
            cause(event) && trace.effects(id).any(|later| effect(trace.get(later)))
        })
    })
}

fn is_a_loss(event: &Happening) -> bool {
    matches!(event.what, What::Fares { men: ..0, .. })
}

#[test]
fn an_attack_costs_a_platoon_men_and_its_commander_trust() {
    assert!(leads_to(
        &busy(),
        |it| matches!(it.what, What::IsAttacked { .. }),
        |it| is_a_loss(it) && matches!(it.who, Who::Platoon(..)),
    ));
    assert!(leads_to(
        &busy(),
        |it| is_a_loss(it) && matches!(it.who, Who::Platoon(..)),
        |it| matches!(it.what, What::Trusts(before, now) if now < before),
    ));
}

#[test]
fn an_order_is_followed_from_the_general_to_the_company_and_its_soviets() {
    let place = Place {
        east: 3_100,
        north: 2_500,
    };
    let task = Task::Attack(place);
    let commands = [SectorCommand::Order { unit: 4, task }];
    assert!(leads_to(
        &commands,
        |it| it.by_the_player || it.what == What::Orders(Who::Company(4), task),
        |it| it.who == Who::Company(4)
            && matches!(it.what, What::OrderArrives(_) | What::OrderGoesByRunner(_)),
    ));
    assert!(leads_to(
        &commands,
        |it| matches!(it.what, What::OrderArrives(_)),
        |it| matches!(
            it.what,
            What::Writes {
                claim: Claim::Received(Answer::Obey | Answer::Improvise),
                ..
            }
        ),
    ));
    assert!(leads_to(
        &commands,
        |it| matches!(it.what, What::OrderArrives(_)),
        |it| matches!(it.what, What::Attacks(_) | What::IsAttacked { .. }),
    ));
}

#[test]
fn shells_are_followed_from_the_call_to_those_they_hit() {
    let place = |sector: &Sector| {
        let soviets = sector.soviets().iter();
        soviets.map(|group| group.place()).next().unwrap()
    };
    let aim = place(commanded(1, 9, &busy()).sector());
    let commands = [SectorCommand::Shell(aim)];
    assert!(leads_to(
        &commands,
        |it| matches!(it.what, What::CallsShells(_)),
        |it| matches!(it.what, What::GunsFire(_)),
    ));
    assert!(leads_to(
        &commands,
        |it| matches!(it.what, What::GunsFire(_)),
        is_a_loss,
    ));
}

#[test]
fn supplies_are_followed_from_the_depot_to_the_company() {
    assert!(leads_to(
        &busy(),
        |it| matches!(
            it.what,
            What::TruckIsLoaded {
                side: Side::Finns,
                ..
            }
        ),
        |it| matches!(it.what, What::IsSupplied { .. }),
    ));
    assert!(leads_to(
        &busy(),
        |it| matches!(it.what, What::Prioritises(4, _)),
        |it| matches!(
            it.what,
            What::TruckIsLoaded {
                to: Some(Who::Company(4)),
                ..
            }
        ),
    ));
}

#[test]
fn a_cut_wire_is_why_a_runner_goes() {
    let task = Task::SendReport;
    let commands: Vec<_> = (0..5)
        .map(|unit| SectorCommand::Order { unit, task })
        .collect();
    assert!(leads_to(
        &commands,
        |it| matches!(it.what, What::WireIsCut | What::RadioIsLost),
        |it| matches!(it.what, What::OrderGoesByRunner(_)),
    ));
}

#[test]
fn a_report_is_followed_from_what_was_seen_to_the_general() {
    assert!(leads_to(
        &busy(),
        |it| matches!(it.what, What::Writes { .. }),
        |it| it.who == Who::General && matches!(it.what, What::ReportArrives(..)),
    ));
}

#[test]
fn the_ai_general_acts_on_reports() {
    let mut front = Front::new(1);
    while front.sector().steps() < 10 * HOUR && front.war().ending().is_none() {
        front.step();
    }
    let trace = front.sector().trace();
    let acts = trace.all().filter(|(_, it)| {
        it.who == Who::General && matches!(it.what, What::Orders(..) | What::CallsShells(_))
    });
    let read = |cause: &EventId| matches!(trace.get(*cause).what, What::ReportArrives(..));
    let mut acts = acts.peekable();
    assert!(acts.peek().is_some());
    assert!(acts.any(|(_, it)| it.causes.iter().any(read)));
}

#[test]
fn what_the_player_tells_a_squad_is_theirs_and_changes_trust() {
    let mut front = Front::new(1);
    let platoon = Who::Platoon(front.platoon().0, front.platoon().1);
    front.step();
    let blame = Command::Judge(0, Judgement::Blame);
    front.command(blame);
    let trace = front.sector().trace();
    let (id, event) = trace.all().last().unwrap();
    let (told, changed) = match event.what {
        What::Trusts(..) => (event.causes[0], Some(id)),
        _ => (id, None),
    };
    let told = trace.get(told);
    assert_eq!((told.who, told.what), (platoon, What::Commands(blame)));
    assert!(told.by_the_player);
    assert!(changed.is_none_or(|id| !trace.get(id).by_the_player));
}

#[test]
fn a_company_has_every_platoon_in_the_trace_from_the_start() {
    let sector = Sector::new(1);
    let platoons: usize = sector
        .units()
        .iter()
        .map(|it| Unit::platoons(it).len())
        .sum();
    let sums = sums(sector.trace());
    let known = sums.keys().filter(|who| matches!(who, Who::Platoon(..)));
    assert_eq!(known.count(), platoons);
    check_sums(&sector, None);
}
