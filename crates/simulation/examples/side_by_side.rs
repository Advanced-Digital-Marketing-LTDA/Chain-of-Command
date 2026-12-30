//! Measures many Sectors next to each other: `side_by_side <copies> <days> [seed]`.
//!
//! First the War runs as fast as it can without a player. Then a Branch General commands the Sector in
//! the middle at 960x for six hours of War, and how long they wait for each of 60 frames a second is
//! timed.

use std::thread;
use std::time::{Duration, Instant};

use simulation::{Post, Session, Speed, WholeFront};

const DAY: u64 = 24 * 60 * 60 * 20;

fn main() {
    let mut numbers = std::env::args()
        .skip(1)
        .map(|it| it.parse().expect("a number"));
    let copies = numbers.next().unwrap_or(61) as usize;
    let days: u64 = numbers.next().unwrap_or(1);
    let seed = numbers.next().unwrap_or(1);
    without_a_player(copies, days, seed);
    with_a_general(copies, seed);
}

fn without_a_player(copies: usize, days: u64, seed: u64) {
    let line = WholeFront::side_by_side(copies);
    let mut front = WholeFront::new(seed, &line, None);
    let all = Instant::now();
    for day in 1..=days {
        let began = Instant::now();
        front.go_on(day * DAY);
        let tally = front.tally();
        println!(
            "day {day}: {:.1} s, {tally:?}",
            began.elapsed().as_secs_f64()
        );
    }
    println!(
        "{copies} Sectors, {days} days: {:.1} s",
        all.elapsed().as_secs_f64()
    );
}

fn with_a_general(copies: usize, seed: u64) {
    const FRAME: Duration = Duration::from_micros(16_667);
    let mut session = Session::side_by_side(seed, Post::BranchGeneral, copies);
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
    waits.sort();
    let at = |part: f64| waits[((waits.len() - 1) as f64 * part) as usize];
    println!(
        "with a general: {} frames, half take {:.2?}, 99% up to {:.2?}, the longest {:.2?}",
        waits.len(),
        at(0.5),
        at(0.99),
        at(1.0)
    );
}
