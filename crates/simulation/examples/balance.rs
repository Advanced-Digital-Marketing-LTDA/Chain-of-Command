//! Plays the War on the whole border with nobody at the controls, and compares it with the real one. Only for
//! this machine, and never for GitHub. docs/balance.md says how to use it.
//!
//! `balance war <seed> <folder>` plays a whole War up to 31 March 1940 at most, and saves it at four points.
//! `balance check <folder>` plays five days from each of these points.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::Instant;

use simulation::{Land, Place, Point, Sector, Side, Unit, WholeFront};

const MINUTE: u64 = 60 * 20;
const DAY: u64 = 24 * 60 * MINUTE;
/// 31 March 1940, counted from 30 November 1939.
const LAST_DAY: u64 = 122;
const CHECKED_DAYS: u64 = 5;
/// The day before the great attack of 11 February 1940.
const BEFORE_THE_BREAKTHROUGH: u64 = 72;
const VIIPURI: Place = Place {
    east: 23_800,
    north: 73_300,
};
const SUMMA: Place = Place {
    east: 38_300,
    north: 50_950,
};
const CLOSE_TO_SUMMA: f32 = 3_000.0;
const CLOSE_TO_VIIPURI: f32 = 12_000.0;

/// What is counted at the end of every day, over the whole front.
#[derive(Clone, Copy, Debug, Default)]
struct Count {
    finns: usize,
    finns_lost: usize,
    soviets_lost: usize,
    tanks_lost: usize,
    points: usize,
    morale: f32,
}

fn each<T>(front: &WholeFront, look: impl Fn(&Sector) -> T) -> Vec<T> {
    let all = 0..front.sectors();
    all.map(|it| front.look_at(it, &look).expect("nobody plays"))
        .collect()
}

fn count(front: &WholeFront) -> Count {
    let mut all = Count::default();
    let mut platoons = 0;
    let morale: Vec<(f32, usize)> = each(front, |sector| {
        let platoons = sector.units().iter().flat_map(Unit::platoons);
        let there: Vec<f32> = platoons
            .filter(|it| it.men() > 0)
            .map(|it| it.morale())
            .collect();
        (there.iter().sum(), there.len())
    });
    for (sum, count) in morale {
        all.morale += sum;
        platoons += count;
    }
    all.morale /= platoons.max(1) as f32;
    for (finns, finns_lost, soviets_lost, tanks_lost, points) in each(front, |it| {
        let held = it.holders().filter(|(_, side)| *side == Side::Finns);
        (
            it.standing(),
            it.losses(),
            it.soviet_losses(),
            it.tanks_destroyed(),
            held.count(),
        )
    }) {
        all.finns += finns;
        all.finns_lost += finns_lost;
        all.soviets_lost += soviets_lost;
        all.tanks_lost += tanks_lost;
        all.points += points;
    }
    all
}

fn plays_a_day(front: &mut WholeFront, day: u64, name: &str) {
    let began = Instant::now();
    for minute in 1..=24 * 60 {
        front.go_on(day * DAY + minute * MINUTE);
        for taken in front.taken() {
            let land = front.lands()[taken.sector];
            let point = &land.setting().points[taken.point].name;
            let hour = minute / 60;
            println!("{name} day {day} {hour:02} h: {:?} take {point}", taken.by);
        }
        if front.won().is_some() {
            break;
        }
    }
    let all = count(front);
    println!(
        "{name} day {day}: {} Finns, {} lost, {} Soviets lost, {} tanks lost, {} points, morale {:.2}, {:.0} s",
        all.finns,
        all.finns_lost,
        all.soviets_lost,
        all.tanks_lost,
        all.points,
        all.morale,
        began.elapsed().as_secs_f64(),
    );
    for told in each(front, |it| {
        let groups = it.soviets().iter().map(|group| group.men());
        let line = it.land().line_name();
        let (name, effort) = (&it.roll().name, it.soviet_effort());
        let left = 100.0 * it.strength();
        let soviets: usize = groups.sum();
        format!("    {name}, {line}: {left:.0}%, {soviets} Soviets, {effort:?}")
    }) {
        println!("{told}");
    }
}

/// The names of the points that the War has just reached.
fn reaches(front: &WholeFront, day: u64) -> Vec<&'static str> {
    let is_close = |to: Place, within: f32| {
        let there = each(front, |sector| {
            let there = sector.soviets().iter().filter(|it| it.men() > 0);
            let mut away = there.map(|it| Point::from(it.place()).distance(to.into()));
            away.any(|it| it <= within)
        });
        there.contains(&true)
    };
    let reached = [
        ("1-border", day == 0),
        ("2-main-line", is_close(SUMMA, CLOSE_TO_SUMMA)),
        ("3-breakthrough", day == BEFORE_THE_BREAKTHROUGH),
        ("4-viipuri", is_close(VIIPURI, CLOSE_TO_VIIPURI)),
    ];
    let reached = reached.into_iter().filter(|(_, is_there)| *is_there);
    reached.map(|(name, _)| name).collect()
}

fn war(seed: u64, folder: &Path) {
    fs::create_dir_all(folder).expect("the folder can be made");
    let mut front = WholeFront::new(seed, Land::on_the_first_day(), None);
    let mut saved: Vec<&str> = Vec::new();
    for day in 0..=LAST_DAY {
        for point in reaches(&front, day) {
            if !saved.contains(&point) {
                saved.push(point);
                println!("war {seed} reaches {point} on day {day}");
                let text = serde_json::to_string(&(day, &front)).expect("it can be saved");
                fs::write(folder.join(format!("{point}.json")), text).expect("it is saved");
            }
        }
        plays_a_day(&mut front, day, &format!("war {seed}"));
        if let Some((side, victory)) = front.won() {
            println!("war {seed} is over on day {day}: {side:?} win, {victory:?}");
            return;
        }
    }
    println!("war {seed} goes on after 31 March 1940");
}

fn check(folder: &Path) {
    let mut saves: Vec<_> = fs::read_dir(folder)
        .expect("a War was saved there")
        .map(|it| it.expect("it can be read").path())
        .filter(|it| it.extension().is_some_and(|it| it == "json"))
        .collect();
    saves.sort();
    thread::scope(|all| {
        for save in saves {
            all.spawn(move || {
                let text = fs::read_to_string(&save).expect("it can be read");
                let (first, mut front): (u64, WholeFront) =
                    serde_json::from_str(&text).expect("this version has saved it");
                let name = save.file_stem().unwrap_or_default().to_string_lossy();
                let before = count(&front);
                for day in first..first + CHECKED_DAYS {
                    plays_a_day(&mut front, day, &name);
                }
                let after = count(&front);
                println!(
                    "RESULT {name}: Finns lose {}, Soviets {} and {} tanks, points {} to {}, morale {:.2} to {:.2}, won {:?}",
                    after.finns_lost - before.finns_lost,
                    after.soviets_lost - before.soviets_lost,
                    after.tanks_lost - before.tanks_lost,
                    before.points,
                    after.points,
                    before.morale,
                    after.morale,
                    front.won(),
                );
            });
        }
    });
}

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    match given[..] {
        ["war", seed, folder] => war(
            seed.parse().expect("the seed is a number"),
            Path::new(folder),
        ),
        ["check", folder] => check(Path::new(folder)),
        _ => panic!("balance war <seed> <folder>, or balance check <folder>"),
    }
}
