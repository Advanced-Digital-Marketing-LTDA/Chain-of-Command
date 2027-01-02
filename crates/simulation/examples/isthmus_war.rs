//! Measures and shows the War on the whole border: `isthmus_war <days> [seed]`.
//!
//! `isthmus_war watch <days> [seed]` plays as many days at 480x with nobody at the controls, as on screen, and
//! times every frame.
//!
//! The War runs as fast as it can without a player, and every Strategic Point that is taken is
//! printed. After no more than one day, a Branch General commands the 5th Division at 480x for six hours of War, and how
//! long they wait for each of 60 frames a second is timed.

use std::collections::BTreeMap;
use std::thread;
use std::time::{Duration, Instant};

use simulation::{
    Good, Land, Post, Rung, Sector, Session, Side, Speed, Tally, Transport, What, Who, WholeFront,
    Whom,
};

const MINUTE: u64 = 60 * 20;
const DAY: u64 = 24 * 60 * MINUTE;

const HOUR: u64 = DAY / 24;
/// The 5th Division.
const PLAYED: usize = 1;

fn main() {
    let (watches, numbers): (Vec<String>, Vec<String>) =
        std::env::args().skip(1).partition(|it| it == "watch");
    let mut numbers = numbers.iter().map(|it| it.parse().expect("a number"));
    let days: u64 = numbers.next().unwrap_or(1);
    let seed = numbers.next().unwrap_or(1);
    if !watches.is_empty() {
        with_nobody_at_the_controls(seed, days);
        return;
    }
    without_a_player(days, seed);
    if days <= 1 {
        with_a_general(seed);
    }
}

fn without_a_player(days: u64, seed: u64) {
    let began = Instant::now();
    let mut front = WholeFront::new(seed, Land::on_the_first_day(), None);
    println!("ready after {:.1} s", began.elapsed().as_secs_f64());
    for day in 1..=days {
        let began = Instant::now();
        for minute in (day - 1) * DAY / MINUTE..day * DAY / MINUTE {
            front.go_on((minute + 1) * MINUTE);
            for taken in front.taken() {
                let land = front.lands()[taken.sector];
                let (hour, point) = (
                    minute * MINUTE % DAY / HOUR,
                    &land.setting().points[taken.point].name,
                );
                println!("  {hour:02} h {}: {point}, {:?}", land.division(), taken.by);
            }
        }
        println!("day {day}: {:.1} s", began.elapsed().as_secs_f64());
        for sector in 0..front.sectors() {
            println!("  {}", front.look_at(sector, tells).expect("nobody plays"));
            println!(
                "    {}",
                front.look_at(sector, in_the_air).expect("nobody plays")
            );
            println!(
                "    {}",
                front
                    .look_at(sector, tells_of_supply)
                    .expect("nobody plays")
            );
        }
        for side in [Side::Finns, Side::Soviets] {
            println!("  {}", tells_of_the_railways(&front, side));
        }
        println!("  aircraft lost: {:?}", front.aircraft_lost());
    }
}

fn tells_of_supply(sector: &Sector) -> String {
    let Some(report) = sector.supply_report() else {
        return "no Supply Report yet".into();
    };
    let (rail, tons) = (&report.rail, |kg: f32| kg / 1_000.0);
    let sleds = sector.trucks().iter();
    let sleds = sleds.filter(|it| (it.side(), it.by()) == (Side::Finns, Transport::Sleds));
    let cut = rail
        .cut
        .map(|it| (it.by, (report.written_at - it.since) / HOUR));
    format!(
        "{} trains came, {} lost, {} wait, full {}, cut {cut:?}; depots {:.0} t, {} companies short, {} trucks, {} columns of sleds of which {} are on their way, comes to {:?}",
        rail.came,
        rail.lost,
        rail.waiting,
        rail.is_full,
        tons(report.depots.weight()),
        report
            .short
            .iter()
            .map(|(unit, _)| unit)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        report.trucks,
        report.sleds,
        sleds.filter(|it| it.goes_to().is_some()).count(),
        sector.supplies_come_to(),
    )
}

fn tells_of_the_railways(front: &WholeFront, side: Side) -> String {
    let (rails, books) = (front.railways(), front.books(side));
    let all =
        |tally: Tally| -> f64 { Good::ALL.iter().map(|good| tally[*good]).sum::<f64>() / 1_000.0 };
    let (came, there, used, lost) = (
        all(books.came),
        all(books.there),
        all(books.used),
        all(books.lost),
    );
    format!(
        "{side:?}: {} trains, {} cuts {:?}; {came:.1} t came, {there:.1} t there, {used:.1} t used, {lost:.1} t lost, {:.4} t missing",
        rails.trains(side).count(),
        rails.cuts(side).count(),
        rails.cuts(side).map(|(_, by)| by).collect::<Vec<_>>(),
        came - there - used - lost,
    )
}

fn tells(sector: &Sector) -> String {
    let covering = sector.units().iter().filter(|unit| unit.is_covering());
    let men: usize = sector.soviets().iter().map(|group| group.men()).sum();
    let finns: usize = sector.units().iter().map(|unit| unit.standing()).sum();
    format!(
        "{} ({}, {:.0} %) at {}, told {:?}, Standing {}, Soviets {:?}: {finns} Finns left, {} lost, {} Soviets lost, {} tanks lost, {} companies cover, {} Soviets on the map, {} surrounded, {:?}",
        sector.roll().name,
        sector.roll().general.name,
        sector.strength() * 100.0,
        sector.land().line_name(),
        sector.goal(),
        sector.relations().standing,
        sector.soviet_effort(),
        sector.losses(),
        sector.soviet_losses(),
        sector.tanks_destroyed(),
        covering.count(),
        men,
        sector.surrounded(),
        sector.supply_report().map(|it| (
            it.trucks,
            it.men_waiting,
            it.short.len(),
            it.cut_off.len()
        )),
    )
}

const FRAME: Duration = Duration::from_micros(16_667);

/// How long the slowest frames of this day took.
fn tells_the_waits(who: &str, waits: &mut [Duration]) {
    waits.sort();
    let at = |part: f64| waits[((waits.len() - 1) as f64 * part) as usize];
    println!(
        "{who}: {} frames, half take {:.2?}, 99% up to {:.2?}, the longest {:.2?}",
        waits.len(),
        at(0.5),
        at(0.99),
        at(1.0)
    );
}

fn with_nobody_at_the_controls(seed: u64, days: u64) {
    let mut session = Session::on_the_isthmus(seed, Post::BranchGeneral, PLAYED);
    session.automates(Whom::All(Rung::Division), true);
    session.clock.set_paused(false);
    session.clock.set_speed(Speed::Fastest);
    for day in 0..days {
        let mut waits = Vec::new();
        while session.sector().steps() < (day + 1) * DAY && session.sector().winner().is_none() {
            let began = Instant::now();
            session.advance(FRAME.as_secs_f64());
            let waited = began.elapsed();
            waits.push(waited);
            thread::sleep(FRAME.saturating_sub(waited));
        }
        tells_the_waits(&format!("day {day}"), &mut waits);
        if let Some(side) = session.sector().winner() {
            println!("{side:?} win on day {day}");
            return;
        }
    }
}

/// What aircraft have done since the last midnight, and how many men their bombs have cost both sides.
fn in_the_air(sector: &Sector) -> String {
    let trace = sector.trace();
    let today = sector.steps().saturating_sub(DAY);
    let mut counts: BTreeMap<String, i32> = BTreeMap::new();
    for (_, event) in trace.all().filter(|(_, it)| it.at >= today) {
        let kind = match event.what {
            What::AsksForAircraft(mission, _) => format!("asks for {mission:?}"),
            What::AircraftAreSent(mission, _) => format!("gets {mission:?}"),
            What::AircraftAreRefused(mission, why) => format!("no {mission:?}: {why:?}"),
            What::AircraftBomb(side, _) => format!("bombs of {side:?}"),
            What::AircraftDropSupplies(side, _) => format!("drops of {side:?}"),
            What::FallForAFalseMark(side, _) => format!("false marks for {side:?}"),
            What::AircraftSpot(..) => "sightings".into(),
            What::ShootsDownAircraft(side) => format!("shot down, {side:?}"),
            What::Fares { men, .. } if men < 0 => {
                let causes = event.causes.iter().filter_map(|id| trace.known(*id));
                let bombs = causes.filter(|it| matches!(it.what, What::AircraftBomb(..)));
                if bombs.count() == 0 {
                    continue;
                }
                let who = matches!(event.who, Who::Soviets(_));
                let side = if who { "Soviets" } else { "Finns" };
                *counts.entry(format!("{side} hit by bombs")).or_default() += -men;
                continue;
            }
            _ => continue,
        };
        *counts.entry(kind).or_default() += 1;
    }
    format!("{counts:?}")
}

fn with_a_general(seed: u64) {
    let mut session = Session::on_the_isthmus(seed, Post::BranchGeneral, PLAYED);
    let mut waits = Vec::new();
    while session.sector().steps() < DAY / 4 {
        session.clock.set_paused(false);
        session.clock.set_speed(Speed::Fastest);
        let began = Instant::now();
        session.advance(FRAME.as_secs_f64());
        let waited = began.elapsed();
        waits.push(waited);
        thread::sleep(FRAME.saturating_sub(waited));
    }
    let began = Instant::now();
    let save = session.save();
    let megabytes = save.len() as f64 / 1e6;
    println!("a save: {megabytes:.1} MB in {:.0?}", began.elapsed());
    tells_the_waits("with a general", &mut waits);
}
