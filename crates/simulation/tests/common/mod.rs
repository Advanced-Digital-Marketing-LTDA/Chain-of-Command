#![allow(dead_code, reason = "each test file uses only some of these")]

use simulation::{
    Alert, Claim, Command, Fighter, Post, Report, Role, Spot, Tank, TankState, Task, Temperament,
    War,
};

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

/// Walks the Platoon Leader into a bunker, where shells can't reach them.
pub fn into_the_bunker(war: &mut War) {
    let bunker = war.battle().works().bunkers()[1].spot;
    let arrived = |war: &War| war.battle().leader().spot.distance(bunker) < 1.0;
    while !arrived(war) && !war.battle().leader().fallen && war.ending().is_none() {
        let from = war.battle().leader().spot;
        war.command(Command::Walk(Spot::new(
            bunker.x - from.x,
            bunker.z - from.z,
        )));
        war.step();
    }
    war.command(Command::Walk(Spot::new(0.0, 0.0)));
}

pub fn soviets(war: &War) -> impl Iterator<Item = &Fighter> {
    let fighters = war.battle().fighters().iter();
    fighters.filter(|man| matches!(man.role, Role::Soviet(_)) && !man.fallen)
}

pub fn keep_down(war: &mut War, down: bool) {
    for squad in 0..war.battle().squads() {
        war.command(Command::KeepDown(squad, down));
    }
}

/// Has the player let tanks pass, stop the infantry, and hunt tanks that are on their own.
pub fn fight_well(war: &mut War) {
    if !war.steps().is_multiple_of(20) {
        return;
    }
    let infantry_close = soviets(war).any(|man| man.spot.z > -18.0);
    let mut tanks = war.battle().tanks().iter();
    let coming = tanks.any(|tank| tank.state == TankState::Attacking && tank.spot.z < 27.0);
    keep_down(war, coming && !infantry_close);
    let alone = |tank: &Tank| tank.runs() && tank.spot.z > 20.0 && war.battle().is_alone(tank);
    if war.battle().tanks().iter().any(alone) {
        for squad in 0..war.battle().squads() {
            war.command(Command::HuntTank(squad));
        }
    }
}
