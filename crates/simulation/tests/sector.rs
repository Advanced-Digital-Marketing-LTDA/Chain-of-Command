mod common;

use common::{DAY, HOUR, MINUTE, seeds};
use proptest::prelude::*;
use simulation::{
    Alert, Answer, Carrier, Claim, Ending, Place, Post, Punishment, Relations, Report, STRETCHES,
    Sector, SectorCommand, Session, Task, Unit, UnitBattle,
};

const EMPTY: usize = 0;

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

fn holders(sector: &Sector, stretch: usize) -> Vec<&Unit> {
    let units = sector.units().iter();
    units
        .filter(|unit| unit.place() == Place::Line(stretch))
        .collect()
}

/// A day on which the first unit is told at once to leave its stretch empty, and does.
fn with_a_gap(seed: u64) -> Option<Sector> {
    let mut sector = Sector::new(seed);
    order(&mut sector, 0, Task::Withdraw);
    let open = |sector: &Sector| sector.stretches()[EMPTY].open_since().is_some();
    play_until(&mut sector, open).then_some(sector)
}

#[test]
fn the_day_starts_with_four_units_in_the_line_and_two_in_reserve() {
    let sector = Sector::new(1);
    let places: Vec<Place> = sector.units().iter().map(Unit::place).collect();
    let line = (0..STRETCHES).map(Place::Line);
    let expected: Vec<Place> = line.chain([Place::Reserve; 2]).collect();
    assert_eq!(places, expected);
    for unit in 0..6 {
        assert_eq!(sector.believed_at(unit), (unit < STRETCHES).then_some(unit));
        assert_eq!(
            (sector.units()[unit].men(), sector.units()[unit].standing()),
            (120, 120)
        );
    }
    assert!(sector.stretches().iter().all(|it| it.standing() == 120));
}

#[test]
fn a_unit_from_the_reserve_relieves_the_one_in_the_line() {
    let mut relieved = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(2));
        play(&mut sector, 5 * MINUTE - 1);
        assert_eq!(sector.units()[4].place(), Place::Reserve);
        let marches =
            |sector: &Sector| matches!(sector.units()[4].place(), Place::Marching { to: 2, .. });
        assert!(play_until(&mut sector, marches));
        let left = sector.steps();
        assert!(left <= 15 * MINUTE);
        if !play_until(&mut sector, |sector| {
            sector.units()[4].place() == Place::Line(2)
        }) {
            continue;
        }
        assert!((20 * MINUTE..=35 * MINUTE).contains(&(sector.steps() - left)));
        assert_eq!(holders(&sector, 2).len(), 1);
        assert_eq!(sector.units()[2].place(), Place::Reserve);
        // The map changes only once the Report is in.
        let report = *sector.units()[4].dispatches().reports().last().unwrap();
        assert_eq!(report.written.claim, Claim::TookOver(2));
        assert_eq!(
            (sector.believed_at(4), sector.believed_at(2)),
            (None, Some(2))
        );
        let now = sector.steps();
        play(&mut sector, report.arrives_at - now);
        if report.is_lost() || sector.ending().is_some() {
            continue;
        }
        assert_eq!(sector.believed_at(4), Some(2));
        assert_eq!(sector.believed_at(2), None);
        relieved += 1;
    }
    assert!(relieved > 25, "{relieved}");
}

#[test]
fn a_unit_can_move_from_one_stretch_to_another() {
    let mut moved = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 0, Task::TakeOver(3));
        let there = |sector: &Sector| sector.units()[0].place() == Place::Line(3);
        if play_until(&mut sector, there) {
            assert!(holders(&sector, 0).is_empty());
            assert_eq!(sector.units()[3].place(), Place::Reserve);
            assert!(!sector.units()[0].disobeyed());
            moved += 1;
        }
    }
    assert!(moved > 20, "{moved}");
}

#[test]
fn a_unit_told_to_hold_until_noon_leaves_then() {
    let mut left = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 1, Task::HoldUntilNoon);
        let gone = |sector: &Sector| sector.units()[1].place() == Place::Reserve;
        if !play_until(&mut sector, gone) || sector.units()[1].disobeyed() {
            continue;
        }
        // A broken line can throw it out earlier.
        if sector.stretches()[1].open_since().is_none() {
            assert!(sector.steps() >= 2 * HOUR);
            left += 1;
        }
    }
    assert!(left > 15, "{left}");
}

#[test]
fn an_empty_stretch_is_broken_through_and_a_fresh_unit_closes_the_gap() {
    let (mut opened, mut closed) = (0, 0);
    for seed in 0..40 {
        let Some(mut sector) = with_a_gap(seed) else {
            continue;
        };
        opened += 1;
        assert_eq!(sector.stretches()[EMPTY].standing(), 0);
        order(&mut sector, 5, Task::TakeOver(EMPTY));
        let there = |sector: &Sector| sector.units()[5].place() == Place::Line(EMPTY);
        if play_until(&mut sector, there) {
            assert_eq!(sector.stretches()[EMPTY].open_since(), None);
            assert_eq!(sector.stretches()[EMPTY].standing(), 120);
            closed += 1;
        }
    }
    assert!(opened > 25 && closed > 15, "{opened} {closed}");
}

#[test]
fn a_gap_that_stays_open_loses_the_sector() {
    let (mut after_two_hours, mut second_gap) = (0, 0);
    for seed in 0..120 {
        let mut sector = Sector::new(seed);
        if seed % 2 == 0 {
            // The last attacks come through too late to have two hours left.
            play(&mut sector, 3 * HOUR);
        }
        order(&mut sector, 0, Task::Withdraw);
        if play_out(&mut sector) != Ending::Overrun {
            let whole = sector.stretches().iter();
            assert_eq!(whole.filter_map(|it| it.open_since()).count(), 0);
            continue;
        }
        let open: Vec<u64> = sector
            .stretches()
            .iter()
            .filter_map(|it| it.open_since())
            .collect();
        match open[..] {
            [since] if sector.steps() == DAY => assert!(DAY - since <= 2 * HOUR),
            [since] => {
                assert_eq!(sector.steps(), since + 2 * HOUR);
                after_two_hours += 1;
            }
            [first, second] => {
                assert_eq!(sector.steps(), first.max(second));
                second_gap += 1;
            }
            _ => panic!("{open:?}"),
        }
    }
    assert!(
        after_two_hours > 0 && second_gap > 0,
        "{after_two_hours} {second_gap}"
    );
}

#[test]
fn a_line_that_was_left_empty_is_not_held() {
    let mut given_up = 0;
    for seed in 0..120 {
        let mut sector = Sector::new(seed);
        play(&mut sector, DAY - 30 * MINUTE);
        order(&mut sector, 3, Task::Withdraw);
        let ending = play_out(&mut sector);
        if holders(&sector, 3).is_empty() {
            assert_ne!(ending, Ending::Held);
            given_up += usize::from(ending == Ending::GivenUp);
        }
    }
    assert!(given_up > 5, "{given_up}");
}

#[test]
fn guns_save_the_unit_they_fire_for() {
    let losses = |guns: Option<usize>| -> usize {
        let days = (0..80).map(|seed| {
            let mut sector = Sector::new(seed);
            if let Some(stretch) = guns {
                sector.command(SectorCommand::AimGuns(stretch));
                assert_eq!(sector.guns().aimed_at, None);
                play(&mut sector, 15 * MINUTE);
                assert_eq!(sector.guns().aimed_at, guns);
                assert_eq!(sector.guns().next, None);
            }
            play_out(&mut sector);
            sector.units()[0].losses()
        });
        days.sum()
    };
    let (without, with, elsewhere) = (losses(None), losses(Some(0)), losses(Some(1)));
    assert!(with * 10 < without * 9, "{with} {without}");
    assert!(with < elsewhere, "{with} {elsewhere}");
}

#[test]
fn a_cut_wire_leaves_the_radio_until_engineers_mend_it() {
    let (mut asked, mut mended) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        assert_eq!(sector.carrier(0), Carrier::Telephone);
        assert_eq!(sector.carrier(4), Carrier::Telephone);
        assert_ne!(sector.carrier(3), Carrier::Telephone);
        let cut = |sector: &Sector| !sector.stretches()[0].has_telephone();
        if !play_until(&mut sector, cut) {
            continue;
        }
        assert_ne!(sector.carrier(0), Carrier::Telephone);
        let reports = sector.units()[0].dispatches().reports().iter();
        let claims: Vec<Claim> = reports.map(|report| report.written.claim).collect();
        assert!(claims.contains(&Claim::NeedEngineers));
        asked += 1;
        sector.command(SectorCommand::SendEngineers(0));
        let sent = sector.steps();
        let mended_again = |sector: &Sector| sector.carrier(0) == Carrier::Telephone;
        if play_until(&mut sector, mended_again) && holders(&sector, 0).len() == 1 {
            let took = sector.steps() - sent;
            assert!((25 * MINUTE..=41 * MINUTE).contains(&took), "{took}");
            mended += 1;
        }
    }
    assert!(asked > 10 && mended > 5, "{asked} {mended}");
}

#[test]
fn the_general_hears_of_every_report_except_a_promise_to_obey() {
    let mut sector = Sector::new(3);
    order(&mut sector, 4, Task::HoldUntilDark);
    order(&mut sector, 5, Task::SendReport);
    let mut heard = 0;
    while sector.ending().is_none() {
        let alerts = sector.step();
        let now = sector.steps();
        let new = all_reports(&sector)
            .filter(|report| report.has_arrived(now) && report.arrives_at == now)
            .filter(|report| report.read.claim != Claim::Received(Answer::Obey))
            .count();
        let told = alerts
            .iter()
            .filter(|alert| **alert == Alert::ReportArrived)
            .count();
        assert_eq!(told, new);
        heard += new;
    }
    assert!(heard > 3, "{heard}");
    let confirms = |unit: usize| {
        let mut reports = sector.units()[unit].dispatches().reports().iter();
        reports.any(|report| report.written.claim == Claim::Received(Answer::Obey))
    };
    assert!(confirms(4) && !confirms(5));
}

#[test]
fn an_older_order_changes_nothing_once_a_newer_one_is_there() {
    let mut overtaken = 0;
    for seed in seeds() {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(0));
        order(&mut sector, 4, Task::TakeOver(1));
        play(&mut sector, 15 * MINUTE);
        let orders = sector.units()[4].dispatches().orders();
        overtaken += usize::from(orders[1].arrives_at > orders[2].arrives_at);
        assert!(matches!(
            sector.units()[4].place(),
            Place::Marching { to: 1, .. }
        ));
        if overtaken > 5 {
            return;
        }
    }
    panic!("{overtaken}");
}

/// Whether this unit's Report of taking over this stretch has come in.
fn told_it_took_over(sector: &Sector, unit: usize, stretch: usize) -> bool {
    arrived(sector, unit).any(|report| report.read.claim == Claim::TookOver(stretch))
}

fn arrived(sector: &Sector, unit: usize) -> impl Iterator<Item = &Report> {
    let reports = sector.units()[unit].dispatches().reports().iter();
    reports.filter(|report| report.has_arrived(sector.steps()))
}

#[test]
fn a_relieved_unit_stays_off_the_map_after_its_relief_has_left_too() {
    let mut left = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(2));
        if !play_until(&mut sector, |sector| told_it_took_over(sector, 4, 2)) {
            continue;
        }
        order(&mut sector, 4, Task::Withdraw);
        if play_until(&mut sector, |sector| sector.believed_at(4).is_none()) {
            assert_eq!(sector.believed_at(2), None, "{seed}");
            left += 1;
        }
    }
    assert!(left > 15, "{left}");
}

#[test]
fn only_one_of_two_units_that_arrive_together_is_on_the_map() {
    let mut together = 0;
    for seed in 0..40 {
        let marching_until = |sector: &Sector, unit: usize| match sector.units()[unit].place() {
            Place::Marching { arrives_at, .. } => Some(arrives_at),
            _ => None,
        };
        let arrival = |unit: usize| {
            let mut sector = Sector::new(seed);
            order(&mut sector, unit, Task::TakeOver(1));
            play(&mut sector, 15 * MINUTE);
            marching_until(&sector, unit)
        };
        let (Some(fourth), Some(fifth)) = (arrival(4), arrival(5)) else {
            continue;
        };
        // Whoever is faster gets its Order later.
        let (slow, fast) = if fourth > fifth { (4, 5) } else { (5, 4) };
        let mut sector = Sector::new(seed);
        order(&mut sector, slow, Task::TakeOver(1));
        play(&mut sector, fourth.abs_diff(fifth));
        order(&mut sector, fast, Task::TakeOver(1));
        let both = |sector: &Sector| (4..6).all(|unit| told_it_took_over(sector, unit, 1));
        if !play_until(&mut sector, both) {
            continue;
        }
        let written = |unit: usize| {
            let mut reports = arrived(&sector, unit);
            let report = reports.find(|report| report.read.claim == Claim::TookOver(1));
            report.unwrap().written_at
        };
        if written(4) != written(5) || holders(&sector, 1).is_empty() {
            continue;
        }
        assert_eq!(sector.units()[5].place(), Place::Line(1));
        assert_eq!(sector.believed_at(5), Some(1));
        assert_eq!(sector.believed_at(4), None);
        together += 1;
    }
    assert!(together > 5, "{together}");
}

#[test]
fn a_redirected_unit_is_expected_until_it_reports_from_its_new_stretch() {
    let (mut on_the_way, mut there) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(0));
        let nearly_there = |sector: &Sector| match sector.units()[4].place() {
            Place::Marching { arrives_at, .. } => arrives_at <= sector.steps() + MINUTE,
            _ => false,
        };
        if !play_until(&mut sector, nearly_there) {
            continue;
        }
        order(&mut sector, 4, Task::TakeOver(1));
        let redirected_at = sector.steps();
        while sector.ending().is_none() && sector.steps() < redirected_at + 2 * HOUR {
            let is_there = told_it_took_over(&sector, 4, 1);
            let expected = (!is_there).then_some(1);
            assert_eq!(sector.expected_at(4), expected, "{seed}");
            on_the_way += u32::from(!is_there && told_it_took_over(&sector, 4, 0));
            there += u32::from(is_there);
            play(&mut sector, MINUTE);
        }
    }
    assert!(on_the_way > 50 && there > 50, "{on_the_way} {there}");
}

#[test]
fn a_unit_that_took_over_and_was_relieved_is_not_expected_back() {
    let mut relieved = 0;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(0));
        play(&mut sector, 20 * MINUTE);
        order(&mut sector, 5, Task::TakeOver(0));
        let both = |sector: &Sector| (4..6).all(|unit| told_it_took_over(sector, unit, 0));
        if !play_until(&mut sector, both) {
            continue;
        }
        order(&mut sector, 4, Task::SendReport);
        let is_out = |report: &Report| report.read.claim == Claim::Withdrawing;
        if play_until(&mut sector, |sector| arrived(sector, 4).any(is_out))
            && sector.steps() < 2 * HOUR
        {
            assert_eq!(sector.expected_at(4), None, "{seed}");
            relieved += 1;
        }
    }
    assert!(relieved > 10, "{relieved}");
}

/// A day on which the first unit is told to go to the last stretch, and then gets this Order while it
/// is leaving its own. It ends once the unit is out of the line.
fn redirected_while_leaving(seed: u64, task: Task) -> Option<Sector> {
    let mut sector = Sector::new(seed);
    order(&mut sector, 0, Task::TakeOver(3));
    // The Staff can pass the second Order on just after the first.
    play(&mut sector, MINUTE);
    order(&mut sector, 0, task);
    let mut came_while_leaving = false;
    while sector.units()[0].place() == Place::Line(0) {
        if sector.ending().is_some() {
            return None;
        }
        sector.step();
        let now = sector.steps();
        let unit = &sector.units()[0];
        let mut reports = unit.dispatches().reports().iter();
        let leaves =
            reports.any(|it| it.written.claim == Claim::Withdrawing && it.written_at < now);
        let order = unit.dispatches().orders()[2];
        came_while_leaving |= leaves && order.arrives_at == Some(now);
    }
    let accepted = sector.units()[0].dispatches().answer() == Some(Answer::Obey);
    (came_while_leaving && accepted).then_some(sector)
}

#[test]
fn a_unit_that_is_leaving_goes_where_the_newest_order_sends_it() {
    let (mut marched, mut stayed) = (0, 0);
    for seed in 0..300 {
        if let Some(sector) = redirected_while_leaving(seed, Task::TakeOver(2)) {
            let place = sector.units()[0].place();
            assert!(matches!(place, Place::Marching { to: 2, .. }), "{place:?}");
            marched += 1;
        }
        if let Some(sector) = redirected_while_leaving(seed, Task::Withdraw) {
            assert_eq!(sector.units()[0].place(), Place::Reserve);
            stayed += 1;
        }
    }
    assert!(marched > 5 && stayed > 5, "{marched} {stayed}");
}

#[test]
fn a_unit_relieved_before_it_has_left_still_goes_where_it_was_sent() {
    let (mut leaving, mut waiting) = (0, 0);
    for seed in 0..300 {
        let mut sector = Sector::new(seed);
        order(&mut sector, 4, Task::TakeOver(0));
        let nearly_there = |sector: &Sector| match sector.units()[4].place() {
            Place::Marching { arrives_at, .. } => arrives_at <= sector.steps() + 10 * MINUTE,
            _ => false,
        };
        if !play_until(&mut sector, nearly_there) {
            continue;
        }
        order(&mut sector, 0, Task::TakeOver(3));
        let mut before = sector.clone();
        while sector.ending().is_none() && sector.units()[4].place() != Place::Line(0) {
            before = sector.clone();
            sector.step();
        }
        let unit = &before.units()[0];
        let received = unit.dispatches().order(before.steps()).task == Task::TakeOver(3);
        let obeys = unit.dispatches().answer() == Some(Answer::Obey) && !unit.disobeyed();
        if sector.ending().is_some() || unit.place() != Place::Line(0) || !received || !obeys {
            continue;
        }
        let place = sector.units()[0].place();
        assert!(matches!(place, Place::Marching { to: 3, .. }), "{place:?}");
        let mut reports = unit.dispatches().reports().iter();
        if reports.any(|report| report.written.claim == Claim::Withdrawing) {
            leaving += 1;
        } else {
            waiting += 1;
        }
    }
    assert!(leaving > 5 && waiting > 5, "{leaving} {waiting}");
}

#[test]
fn a_refused_order_is_followed_once_the_commander_is_gone() {
    let mut followed = 0;
    for seed in 0..60 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 10));
        order(&mut sector, 4, Task::TakeOver(0));
        play(&mut sector, 15 * MINUTE);
        let refused = sector.units()[4].dispatches().answer() == Some(Answer::Refuse);
        if !refused {
            continue;
        }
        assert_eq!(sector.units()[4].place(), Place::Reserve);
        sector.command(SectorCommand::RemoveCommander(4));
        let place = sector.units()[4].place();
        let Place::Marching { to: 0, arrives_at } = place else {
            panic!("{place:?}");
        };
        let takes = arrives_at - sector.steps();
        assert!((20 * MINUTE..=35 * MINUTE).contains(&takes), "{takes}");
        followed += 1;
    }
    assert!(followed > 10, "{followed}");
}

#[test]
fn an_overtaken_order_does_not_hide_a_refusal() {
    let mut overtaken = 0;
    for seed in 0..100 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 10));
        order(&mut sector, 4, Task::TakeOver(0));
        order(&mut sector, 4, Task::TakeOver(1));
        play(&mut sector, 15 * MINUTE);
        let dispatches = sector.units()[4].dispatches();
        let orders = dispatches.orders();
        if orders[1].arrives_at <= orders[2].arrives_at
            || dispatches.answer() != Some(Answer::Refuse)
        {
            continue;
        }
        let claims = dispatches.reports().iter().map(|it| it.written.claim);
        let refusals = [Claim::Received(Answer::Refuse); 2];
        assert_eq!(claims.collect::<Vec<_>>(), refusals, "{seed}");
        overtaken += 1;
    }
    assert!(overtaken > 10, "{overtaken}");
}

#[test]
fn commanders_refuse_without_trust_and_stay_where_they_are() {
    let (mut refused, mut went) = (0, 0);
    for seed in 0..100 {
        let mut sector = Sector::on(seed, relations(|relations| relations.trust = 10));
        order(&mut sector, 4, Task::TakeOver(0));
        play(&mut sector, 16 * MINUTE);
        let unit = &sector.units()[4];
        if unit.dispatches().answer() == Some(Answer::Refuse) {
            assert!(unit.disobeyed() && unit.place() == Place::Reserve);
            refused += 1;
        } else {
            assert!(!unit.disobeyed() && unit.place() != Place::Reserve);
            went += 1;
        }
    }
    assert!(refused > 30 && went > 20, "{refused} {went}");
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
fn whoever_left_the_line_against_orders_is_guilty() {
    let (mut guilty, mut innocent) = (0, 0);
    for seed in 0..60 {
        let mut sector = Sector::new(seed);
        play_out(&mut sector);
        for unit in 0..STRETCHES {
            let mut sector = sector.clone();
            let disobeyed = sector.units()[unit].disobeyed();
            sector.command(SectorCommand::ExecuteCommander(unit));
            let standing = sector.relations().standing;
            assert_eq!(standing, if disobeyed { 50 } else { 30 });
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
fn a_general_out_of_favour_has_one_unit_less() {
    for (standing, units) in [(35, 6), (34, 5)] {
        let sector = Sector::on(1, relations(|relations| relations.standing = standing));
        assert_eq!(sector.units().len(), units);
    }
}

#[test]
fn the_next_day_starts_afresh_with_the_same_commanders() {
    let mut sector = Sector::new(4);
    assert_eq!(sector.next_day(), None);
    sector.command(SectorCommand::RemoveCommander(1));
    play(&mut sector, HOUR);
    play_out(&mut sector);
    sector.command(SectorCommand::RemoveCommander(5));
    let verdict = sector.verdict().unwrap();
    let next = sector.next_day().unwrap();
    assert_eq!(next.unix_time() - Sector::new(4).unix_time(), 24 * 60 * 60);
    assert_eq!(next.losses(), 0);
    assert_eq!(next.relations().fear, 30);
    if verdict.punishment != Some(Punishment::Removal) {
        let before = sector.relations().standing;
        assert_eq!(next.relations().standing, before + verdict.standing);
    }
    for (unit, (before, after)) in sector.units().iter().zip(next.units()).enumerate() {
        let same = before.officer().service_record == after.officer().service_record;
        assert_eq!(same, unit != 5);
    }
    let mut last = next;
    for _ in 2..6 {
        play_out(&mut last);
        last = last.next_day().unwrap();
    }
    play_out(&mut last);
    assert_eq!(last.next_day(), None);
}

/// Sends a unit in reserve, and the guns, wherever a Report asks for help or says the line was left.
/// `believes` turns each Report into what this Branch General makes of it.
fn command_by_reports(seed: u64, believes: impl Fn(&Report) -> Claim) -> Sector {
    let mut sector = Sector::new(seed);
    let mut help_sent = [None; STRETCHES];
    let mut free = vec![4, 5];
    let mut holds: Vec<Option<usize>> = (0..6).map(|it| (it < STRETCHES).then_some(it)).collect();
    while sector.ending().is_none() {
        if !sector.step().contains(&Alert::ReportArrived) {
            continue;
        }
        let now = sector.steps();
        for (unit, holds) in holds.iter_mut().enumerate() {
            let reports = sector.units()[unit].dispatches().reports().iter();
            let new: Vec<Report> = reports
                .filter(|report| report.arrives_at == now && !report.is_lost())
                .copied()
                .collect();
            for report in new {
                let claim = believes(&report);
                if let Claim::TookOver(stretch) = claim {
                    *holds = Some(stretch);
                }
                let Some(stretch) = *holds else {
                    continue;
                };
                let recently = help_sent[stretch].is_some_and(|at| now < at + HOUR);
                if !matches!(claim, Claim::NeedHelp | Claim::Withdrawing) || recently {
                    continue;
                }
                if let Some(fresh) = free.pop() {
                    order(&mut sector, fresh, Task::TakeOver(stretch));
                    sector.command(SectorCommand::AimGuns(stretch));
                    help_sent[stretch] = Some(now);
                }
            }
        }
    }
    sector
}

#[test]
fn a_wrong_report_can_cause_a_wrong_decision() {
    let (mut fooled, mut lost_for_it) = (0, 0);
    for seed in 0..160 {
        let by_reports = command_by_reports(seed, |report| report.read.claim);
        let with_the_truth = command_by_reports(seed, |report| report.written.claim);
        let sent = |sector: &Sector| -> Vec<_> {
            let units = sector.units()[4..].iter();
            units
                .map(|unit| unit.dispatches().orders().get(1).map(|order| order.task))
                .collect()
        };
        if sent(&by_reports) == sent(&with_the_truth) {
            continue;
        }
        let misread =
            |report: &Report| report.mistake.is_some() && report.read.claim != report.written.claim;
        assert!(all_reports(&by_reports).any(misread), "{seed}");
        fooled += 1;
        lost_for_it += usize::from(
            by_reports.ending() != Some(Ending::Held)
                && with_the_truth.ending() == Some(Ending::Held),
        );
    }
    assert!(fooled > 20 && lost_for_it > 2, "{fooled} {lost_for_it}");
}

#[test]
fn a_general_who_reads_reports_holds_more_often_than_one_who_does_nothing() {
    let held = |play: fn(u64) -> Sector| {
        let days = (0..120).map(play);
        days.filter(|sector| sector.ending() == Some(Ending::Held))
            .count()
    };
    let idle = held(|seed| {
        let mut sector = Sector::new(seed);
        play_out(&mut sector);
        sector
    });
    let active = held(|seed| command_by_reports(seed, |report| report.read.claim));
    assert!(idle > 5 && active > idle + 30, "{idle} {active}");
}

fn commands() -> impl Strategy<Value = SectorCommand> {
    let task = prop_oneof![
        Just(Task::HoldUntilDark),
        Just(Task::HoldUntilNoon),
        Just(Task::Withdraw),
        Just(Task::SendReport),
        (0..STRETCHES).prop_map(Task::TakeOver),
    ];
    prop_oneof![
        8 => (0..6usize, task).prop_map(|(unit, task)| SectorCommand::Order { unit, task }),
        1 => (0..STRETCHES).prop_map(SectorCommand::AimGuns),
        1 => (0..6usize).prop_map(SectorCommand::SendEngineers),
        1 => (0..6usize).prop_map(SectorCommand::RemoveCommander),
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
        while sector.ending().is_none() {
            let now = sector.steps();
            for (_, command) in commands.iter().filter(|(at, _)| *at == now) {
                sector.command(*command);
            }
            sector.step();
            if !now.is_multiple_of(UnitBattle::PIECE) {
                continue;
            }
            for stretch in 0..STRETCHES {
                let holders = holders(&sector, stretch);
                prop_assert!(holders.len() <= 1);
                let standing = holders.first().map_or(0, |unit| unit.standing());
                prop_assert_eq!(sector.stretches()[stretch].standing(), standing);
            }
            prop_assert!(sector.losses() >= losses);
            losses = sector.losses();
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
