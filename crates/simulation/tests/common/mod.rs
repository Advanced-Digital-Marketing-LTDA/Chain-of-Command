#![allow(dead_code, reason = "each test file uses only some of these")]

use simulation::{Alert, Claim, Command, Post, Report, Task, Temperament, War};

pub const MINUTE: u64 = 60 * War::STEPS_PER_SECOND as u64;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 6 * HOUR;
/// Wars to look through for one that fits. There is an end to them, so a broken rule fails quickly.
pub fn seeds() -> std::ops::Range<u64> {
    0..400
}

pub fn general(seed: u64) -> War {
    War::new(seed, Post::BranchGeneral)
}

pub fn leader(seed: u64) -> War {
    War::new(seed, Post::PlatoonLeader)
}

/// Wars in which the platoon's leader has this Temperament, seen as the Branch General.
pub fn led_by(temperament: Temperament) -> impl Iterator<Item = War> {
    seeds()
        .map(general)
        .filter(move |war| war.temperament() == temperament)
}

pub fn play(war: &mut War, steps: u64) -> Vec<Alert> {
    (0..steps).flat_map(|_| war.step()).collect()
}

/// Plays on until this holds or the day ends. Returns whether it held.
pub fn play_while(war: &mut War, going: impl Fn(&War) -> bool) -> bool {
    while going(war) {
        if war.ending().is_some() {
            return false;
        }
        war.step();
    }
    true
}

pub fn play_until(war: &mut War, wanted: Alert) -> bool {
    while war.ending().is_none() {
        if war.step().contains(&wanted) {
            return true;
        }
    }
    false
}

/// Plays the whole day. Returns everything that needed the player.
pub fn play_out(war: &mut War) -> Vec<Alert> {
    let mut alerts = Vec::new();
    while war.ending().is_none() {
        assert!(war.steps() < DAY, "the day never ended");
        alerts.extend(war.step());
    }
    alerts
}

/// Sends a Report with these losses on one runner, if it goes on foot.
pub fn write(war: &mut War, claim: Claim, losses: usize) {
    let news = simulation::News { claim, losses };
    war.command(Command::Report { news, runners: 1 });
}

/// The last Order or demand that was written.
pub fn last_order(war: &War) -> simulation::Order {
    *war.dispatches().orders().last().unwrap()
}

pub fn last_report(war: &War) -> Report {
    *war.dispatches().reports().last().unwrap()
}

/// Gives an Order and plays until it arrives. Returns whether it did.
pub fn order_arrives(war: &mut War, task: Task) -> bool {
    war.command(Command::GiveOrder(task));
    let index = war.dispatches().orders().len() - 1;
    play_while(war, |war| {
        war.dispatches().orders()[index]
            .arrives_at
            .is_none_or(|at| at > war.steps())
    })
}
