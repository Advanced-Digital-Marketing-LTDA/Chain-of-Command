//! What the Branch General sees and commands.

use godot::prelude::*;
use simulation::{Order, Place, SectorCommand, Stretch, Task, Temperament, Unit};

use crate::{WarSession, by_name, carrier_name, count, task_name, whole};

/// In place of a stretch, for a unit in reserve.
const NOWHERE: i32 = -1;

#[godot_api(secondary)]
impl WarSession {
    /// Every unit as the Branch General knows it. `believed_at` is the stretch its Reports put it in,
    /// and `expected_at` the one it was sent to, or -1.
    #[func]
    fn units(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let describe = |(index, unit): (usize, &Unit)| {
            let engineers = unit.dispatches().engineers();
            vdict! {
                "believed_at" => stretch(sector.believed_at(index)),
                "expected_at" => stretch(sector.expected_at(index)),
                "men" => count(unit.men()),
                "awaits_a_replacement" => unit.awaits_a_replacement(),
                "engineers_sent" => engineers.is_some(),
            }
        };
        sector.units().iter().enumerate().map(describe).collect()
    }

    /// Every Report from this unit so far, oldest first, with how far it has come.
    #[func]
    fn unit_reports(&self, unit: i32) -> Array<VarDictionary> {
        self.describe_reports(self.unit(unit).dispatches())
    }

    /// Every Order to this unit so far, oldest first. The carrier is empty until it leaves
    /// Headquarters. A runner who doesn't come back in time is overdue.
    #[func]
    fn unit_orders(&self, unit: i32) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let describe = |order: &Order| {
            let to = match order.task {
                Task::TakeOver(to) => Some(to),
                _ => None,
            };
            vdict! {
                "task" => task_name(order.task),
                "stretch" => stretch(to),
                "written_at" => self.time_at(order.written_at),
                "leaves_at" => self.time_at(order.leaves_at),
                "carrier" => order.carrier.map(carrier_name).unwrap_or_default(),
                "is_overdue" => sector.presumed_lost(order),
            }
        };
        let orders = self.unit(unit).dispatches().orders().iter();
        orders.map(describe).collect()
    }

    /// The Temperament of this unit's commander: cautious, steady or stubborn.
    #[func]
    fn unit_temperament(&self, unit: i32) -> GString {
        let name = match self.unit(unit).officer().temperament {
            Temperament::Cautious => "cautious",
            Temperament::Steady => "steady",
            Temperament::Stubborn => "stubborn",
        };
        name.into()
    }

    /// Picks one of this many lines for the service record of this unit's commander.
    #[func]
    fn unit_service_record(&self, unit: i32, lines: i32) -> i32 {
        let record = self.unit(unit).officer().service_record;
        let lines = u64::try_from(lines).expect("there are lines to pick from");
        i32::try_from(record % lines).expect("it is less than lines")
    }

    /// Sends this unit an Order: hold_until_dark, hold_until_noon, withdraw or send_report.
    #[func]
    fn order_unit(&mut self, unit: i32, task: GString) {
        let tasks = [
            Task::HoldUntilDark,
            Task::HoldUntilNoon,
            Task::Withdraw,
            Task::SendReport,
        ];
        let task = by_name(&task, &tasks, task_name);
        self.give(unit, task);
    }

    /// Orders this unit to take over a stretch.
    #[func]
    fn send_unit(&mut self, unit: i32, stretch: i32) {
        self.give(unit, Task::TakeOver(whole(stretch)));
    }

    #[func]
    fn aim_guns(&mut self, stretch: i32) {
        let command = SectorCommand::AimGuns(whole(stretch));
        self.session.command_sector(command);
    }

    /// The stretch the guns fire for, and the one they are about to turn to, or -1.
    #[func]
    fn guns(&self) -> VarDictionary {
        let guns = self.session.sector().guns();
        vdict! {
            "aimed_at" => stretch(guns.aimed_at),
            "next" => stretch(guns.next.map(|(next, _)| next)),
        }
    }

    #[func]
    fn send_unit_engineers(&mut self, unit: i32) {
        let command = SectorCommand::SendEngineers(whole(unit));
        self.session.command_sector(command);
    }

    #[func]
    fn remove_commander(&mut self, unit: i32) {
        let command = SectorCommand::RemoveCommander(whole(unit));
        self.session.command_sector(command);
    }

    #[func]
    fn execute_commander(&mut self, unit: i32) {
        let command = SectorCommand::ExecuteCommander(whole(unit));
        self.session.command_sector(command);
    }

    /// The truth about each unit, or nothing until the day is over.
    #[func]
    fn unit_truths(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        if sector.ending().is_none() {
            return Array::new();
        }
        let describe = |unit: &Unit| {
            let at = match unit.place() {
                Place::Line(at) => Some(at),
                Place::Reserve | Place::Marching { .. } => None,
            };
            vdict! {
                "at" => stretch(at),
                "losses" => count(unit.losses()),
                "lies" => count(unit.lies()),
                "disobeyed" => unit.disobeyed(),
            }
        };
        sector.units().iter().map(describe).collect()
    }

    /// The truth about each stretch, or nothing until the day is over: when a gap that is still open
    /// was made, or 0, and what the Soviets lost there.
    #[func]
    fn stretch_truths(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        if sector.ending().is_none() {
            return Array::new();
        }
        let describe = |stretch: &Stretch| {
            let open_since = stretch.open_since().map(|at| self.time_at(at));
            vdict! {
                "open_since" => open_since.unwrap_or_default(),
                "standing" => count(stretch.standing()),
                "soviet_losses" => count(stretch.soviet_losses()),
                "tanks_destroyed" => count(stretch.tanks_destroyed()),
            }
        };
        sector.stretches().iter().map(describe).collect()
    }
}

impl WarSession {
    fn unit(&self, unit: i32) -> &Unit {
        &self.session.sector().units()[whole(unit)]
    }

    fn give(&mut self, unit: i32, task: Task) {
        let unit = whole(unit);
        self.session
            .command_sector(SectorCommand::Order { unit, task });
    }
}

fn stretch(stretch: Option<usize>) -> i32 {
    stretch.map_or(NOWHERE, count)
}
