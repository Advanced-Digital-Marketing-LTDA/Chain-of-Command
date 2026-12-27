use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::WAVES;
use crate::unit::runner_overdue;
use crate::war::{DARK, HOUR, unix_time};
use crate::{
    Alert, Answer, Carrier, Claim, Ending, Location, Officer, Order, Place, Punishment, Relations,
    Report, SeededRandom, Stretch, Task, Unit, UnitBattle, Verdict,
};

pub const STRETCHES: usize = 4;
const UNITS: usize = 6;
/// What each stretch finds where it is, from left to right. The platoon that a Platoon Leader
/// commands is in the second.
const LOCATIONS: [Location; STRETCHES] = [
    Location {
        has_wires: true,
        metres_to_headquarters: 2_400,
    },
    Location::SUMMA,
    Location {
        has_wires: true,
        metres_to_headquarters: 3_000,
    },
    Location {
        has_wires: false,
        metres_to_headquarters: 4_800,
    },
];
/// Platoons hit where the Soviets put their weight, and anywhere else.
const MAIN_ATTACK: usize = 3;
const SIDE_ATTACK: RangeInclusive<u64> = 1..=3;
/// Chance that an attack puts its weight somewhere else than most of the day's attacks do.
const FEINT: f32 = 0.3;
/// The sector is lost once a gap has been open for this long.
const GAP_LASTS: u64 = 2 * HOUR;

/// Everything a Branch General can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SectorCommand {
    Order { unit: usize, task: Task },
    AimGuns(usize),
    SendEngineers(usize),
    RemoveCommander(usize),
    ExecuteCommander(usize),
}

/// The sector's own artillery, which supports one stretch at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guns {
    /// The stretch they fire for.
    pub aimed_at: Option<usize>,
    /// The next one, and when the Staff has passed that on.
    pub next: Option<(usize, u64)>,
}

/// One day of a War as the Branch General commands it: six units, and the four stretches of front
/// that they hold. It moves forward only in fixed steps, like a `War`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sector {
    steps: u64,
    random: SeededRandom,
    stretches: Vec<Stretch>,
    units: Vec<Unit>,
    guns: Guns,
    relations: Relations,
    verdict: Option<Verdict>,
    ending: Option<Ending>,
}

impl Sector {
    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let relations = Relations::new(random.next_u64());
        Self::with(random, relations, &[])
    }

    /// A day that starts with these Relations.
    pub fn on(seed: u64, relations: Relations) -> Self {
        Self::with(SeededRandom::new(seed), relations, &[])
    }

    /// These commanders lead the first units, and strangers lead the others.
    fn with(mut random: SeededRandom, relations: Relations, officers: &[Officer]) -> Self {
        let mut weights = [[0; WAVES]; STRETCHES];
        let any = |random: &mut SeededRandom| random.pick(0..=STRETCHES as u64 - 1) as usize;
        let main_today = any(&mut random);
        for wave in 0..WAVES {
            let elsewhere = random.chance(FEINT);
            let main = if elsewhere {
                any(&mut random)
            } else {
                main_today
            };
            for (stretch, weights) in weights.iter_mut().enumerate() {
                weights[wave] = if stretch == main {
                    MAIN_ATTACK
                } else {
                    random.pick(SIDE_ATTACK) as usize
                };
            }
        }
        let mut stretches = LOCATIONS
            .into_iter()
            .zip(weights)
            .map(|(location, weights)| Stretch::new(location, weights, &mut random))
            .collect::<Vec<_>>();
        // Out of favour, one of the two in reserve goes to others.
        let units = if relations.has_a_reserve() {
            UNITS
        } else {
            UNITS - 1
        };
        let units: Vec<Unit> = (0..units)
            .map(|unit| {
                let officer = officers.get(unit).copied();
                let officer = officer.unwrap_or_else(|| Officer::any(&mut random));
                Unit::new(starts_at(unit), officer, &relations, &mut random)
            })
            .collect();
        for unit in &units {
            if let Place::Line(stretch) = unit.place {
                stretches[stretch].man(unit.standing());
            }
        }
        Self {
            steps: 0,
            random,
            stretches,
            units,
            guns: Guns::default(),
            relations,
            verdict: None,
            ending: None,
        }
    }

    /// The next day of the same War, or nothing if this one isn't over or was the last. A player who
    /// was removed carries on as a Replacement.
    pub fn next_day(&self) -> Option<Self> {
        let verdict = self.verdict?;
        if self.relations.is_last_day() {
            return None;
        }
        let mut random = self.random.clone();
        let mut relations = self.relations.after(verdict);
        if verdict.punishment >= Some(Punishment::Removal) {
            relations = relations.of_a_replacement();
        }
        let officers: Vec<Officer> = self
            .units
            .iter()
            .map(|unit| unit.officer_tomorrow(&mut random))
            .collect();
        Some(Self::with(random, relations, &officers))
    }

    pub fn command(&mut self, command: SectorCommand) {
        let now = self.steps;
        match command {
            // Punishing can wait until the day is over.
            SectorCommand::RemoveCommander(unit) => self.punish(unit, Punishment::Removal),
            SectorCommand::ExecuteCommander(unit) => self.punish(unit, Punishment::Execution),
            _ if self.ending.is_some() => {}
            SectorCommand::Order { unit, task } => self.units[unit].give(task, now),
            SectorCommand::AimGuns(stretch) => {
                let aimed_at = now + self.random.pick(crate::dispatches::STAFF_TAKES);
                self.guns.next = Some((stretch, aimed_at));
            }
            SectorCommand::SendEngineers(unit) => self.units[unit].send_engineers(now),
        }
    }

    /// Nobody is punished twice.
    fn punish(&mut self, unit: usize, punishment: Punishment) {
        let unit = &mut self.units[unit];
        if unit.awaits_a_replacement() {
            return;
        }
        self.relations.punish_officer(punishment, unit.is_guilty());
        unit.punish_commander(self.steps);
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        if self.ending.is_some() {
            return Vec::new();
        }
        self.steps += 1;
        let now = self.steps;
        if let Some((stretch, _)) = self.guns.next.take_if(|(_, at)| *at == now) {
            self.guns.aimed_at = Some(stretch);
        }
        for unit in &mut self.units {
            unit.receive(now, &self.stretches, &self.relations, &mut self.random);
        }
        self.finish_marches();
        if now.is_multiple_of(UnitBattle::PIECE) {
            for stretch in 0..STRETCHES {
                self.fight(stretch);
            }
        }
        let mut alerts = Vec::new();
        let arriving = self.units.iter().flat_map(|unit| {
            let reports = unit.dispatches().arriving(now);
            reports.into_iter().filter(needs_attention)
        });
        alerts.extend(arriving.map(|_| Alert::ReportArrived));
        self.ending = self.ends();
        if let Some(ending) = self.ending {
            let men: usize = self.units.iter().map(Unit::men).sum();
            let losses = self.losses() as f32 / men as f32;
            let verdict = self
                .relations
                .judge_general(ending, losses, &mut self.random);
            self.verdict = Some(verdict);
            alerts.push(Alert::BattleOver);
        }
        alerts
    }

    fn who_holds(&self, stretch: usize) -> Option<usize> {
        let mut units = self.units.iter();
        units.position(|unit| unit.place == Place::Line(stretch))
    }

    /// Units that arrive take over the line, and whoever was there goes into reserve.
    fn finish_marches(&mut self) {
        let now = self.steps;
        for index in 0..self.units.len() {
            let Place::Marching { to, arrives_at } = self.units[index].place else {
                continue;
            };
            if arrives_at != now {
                continue;
            }
            if let Some(relieved) = self.who_holds(to) {
                self.units[relieved].is_relieved(now);
            }
            let unit = &mut self.units[index];
            unit.takes_over(to);
            self.stretches[to].man(unit.standing());
            unit.report(Claim::TookOver(to), now, &self.stretches);
        }
    }

    /// One piece of the battle for a stretch, and what its unit does about it.
    fn fight(&mut self, index: usize) {
        let now = self.steps;
        let holder = self.who_holds(index);
        let leaving = holder.is_some_and(|unit| self.units[unit].is_leaving());
        let stretch = &mut self.stretches[index];
        let guns = self.guns.aimed_at == Some(index);
        let changes = stretch.advance(now, guns, leaving, &mut self.random);
        let Some(holder) = holder else {
            return;
        };
        let unit = &mut self.units[holder];
        unit.count(stretch.standing(), &mut self.random);
        if unit.has_engineers() {
            stretch.repair();
        }
        if changes.wire_cut {
            unit.wire_is_cut(now);
            if !unit.has_engineers() {
                unit.report(Claim::NeedEngineers, now, &self.stretches);
            }
        }
        if changes.broken_through {
            if !unit.is_leaving() {
                unit.report(Claim::Withdrawing, now, &self.stretches);
            }
            self.stretches[index].leave();
            unit.is_out_of_the_line(now);
        } else if unit.is_leaving() {
            if self.stretches[index].is_away(now) {
                self.stretches[index].leave();
                unit.is_out_of_the_line(now);
            }
        } else if unit.begins_to_leave(index, now) {
            self.stretches[index].withdraw(now);
            unit.report(Claim::Withdrawing, now, &self.stretches);
        } else if changes.attack_beaten {
            unit.report(unit.claim_after_an_attack(), now, &self.stretches);
        }
    }

    fn ends(&self) -> Option<Ending> {
        let now = self.steps;
        let open = || self.stretches.iter().filter_map(Stretch::open_since);
        let lost = open().count() >= 2 || open().any(|since| now >= since + GAP_LASTS);
        if lost {
            Some(Ending::Overrun)
        } else if now < DARK {
            None
        } else if open().count() > 0 {
            Some(Ending::Overrun)
        } else if (0..STRETCHES).all(|stretch| self.stretches[stretch].standing() > 0) {
            Some(Ending::Held)
        } else {
            Some(Ending::GivenUp)
        }
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        self.unix_time_at(self.steps)
    }

    /// Local time after this many steps of this day.
    pub fn unix_time_at(&self, steps: u64) -> i64 {
        unix_time(self.relations.day, steps)
    }

    /// The truth about the front, which the Branch General sees only once the day is over.
    pub fn stretches(&self) -> &[Stretch] {
        &self.stretches
    }

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    pub fn guns(&self) -> Guns {
        self.guns
    }

    pub fn relations(&self) -> &Relations {
        &self.relations
    }

    pub fn verdict(&self) -> Option<Verdict> {
        self.verdict
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    pub fn losses(&self) -> usize {
        self.units.iter().map(Unit::losses).sum()
    }

    /// What would carry a message to or from this unit right now.
    pub fn carrier(&self, unit: usize) -> Carrier {
        self.units[unit].carrier(self.steps, &self.stretches)
    }

    /// Whether the runner with this Order should have been back by now.
    pub fn presumed_lost(&self, order: &Order) -> bool {
        let overdue_at = order.leaves_at + runner_overdue(&self.stretches);
        order.arrives_at.is_none() && self.steps >= overdue_at
    }

    /// The stretch where the Reports put this unit, or nothing if they put it in reserve. Until it
    /// writes otherwise, it is where it started the day.
    pub fn believed_at(&self, unit: usize) -> Option<usize> {
        let (since, stretch) = self.last_heard_at(unit);
        // Whoever took over there later has relieved it, wherever they went after that. Of two units
        // that arrive together, the last one stays.
        let relieved = (0..self.units.len()).any(|other| {
            let mut takeovers = self.heard_takeovers(other);
            other != unit
                && takeovers
                    .any(|(at, there)| Some(there) == stretch && (at, other) > (since, unit))
        });
        stretch.filter(|_| !relieved)
    }

    /// The stretch this unit was sent to and hasn't reported from. After two hours nobody expects
    /// that any more.
    pub fn expected_at(&self, unit: usize) -> Option<usize> {
        let orders = self.units[unit].dispatches().orders().iter();
        let last = orders.rev().find(|order| order.task != Task::SendReport)?;
        let Task::TakeOver(to) = last.task else {
            return None;
        };
        let mut takeovers = self.heard_takeovers(unit);
        let got_there = takeovers.any(|(at, there)| there == to && at > last.written_at);
        let overdue = self.steps >= last.written_at + 2 * HOUR;
        (!got_there && !overdue).then_some(to)
    }

    /// Every stretch this unit has reported taking over, and when it wrote that.
    fn heard_takeovers(&self, unit: usize) -> impl Iterator<Item = (u64, usize)> {
        let heard = self.heard_moves(unit);
        heard.filter_map(|(at, stretch)| Some((at, stretch?)))
    }

    /// Every time this unit has reported taking over a stretch or leaving the line.
    fn heard_moves(&self, unit: usize) -> impl Iterator<Item = (u64, Option<usize>)> {
        let reports = self.units[unit].dispatches().reports().iter();
        reports
            .filter(|report| report.has_arrived(self.steps))
            .filter_map(|report| match report.read.claim {
                Claim::TookOver(stretch) => Some((report.written_at, Some(stretch))),
                Claim::Withdrawing => Some((report.written_at, None)),
                _ => None,
            })
    }

    fn last_heard_at(&self, unit: usize) -> (u64, Option<usize>) {
        let start = match starts_at(unit) {
            Place::Line(stretch) => Some(stretch),
            Place::Reserve | Place::Marching { .. } => None,
        };
        self.heard_moves(unit)
            .max_by_key(|(written_at, _)| *written_at)
            .unwrap_or((0, start))
    }
}

/// Four units hold the line at the start of a day, and the others are in reserve.
fn starts_at(unit: usize) -> Place {
    if unit < STRETCHES {
        Place::Line(unit)
    } else {
        Place::Reserve
    }
}

/// A unit that will do as it was told doesn't have to interrupt the Branch General.
fn needs_attention(report: &Report) -> bool {
    report.read.claim != Claim::Received(Answer::Obey)
}
