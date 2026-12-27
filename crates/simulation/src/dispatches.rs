use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::SeededRandom;
use crate::war::steps_in;

/// Runners and cut telephone lines make every message late.
const ORDER_TAKES: RangeInclusive<u64> = steps_in(5 * 60)..=steps_in(20 * 60);
const REPORT_TAKES: RangeInclusive<u64> = steps_in(5 * 60)..=steps_in(40 * 60);
const RESERVE_TAKES: RangeInclusive<u64> = steps_in(20 * 60)..=steps_in(35 * 60);
/// Chance that a Report is wrong by the time it is read.
const GARBLED: f32 = 0.4;

/// An Order from the Branch General, as the Staff passes it to the platoon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    HoldUntilDark,
    HoldUntilNoon,
    Withdraw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub task: Task,
    pub written_at: u64,
    pub arrives_at: u64,
}

/// What the Platoon Leader tells their superior about an Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Obey,
    Improvise,
    Refuse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Claim {
    Holding,
    NeedHelp,
    Withdrawing,
}

/// The contents of a Report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct News {
    pub claim: Claim,
    pub losses: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub written: News,
    /// What the Branch General reads, which can differ from what was written.
    pub read: News,
    pub written_at: u64,
    pub arrives_at: u64,
}

/// Every Order, Report and request between the Branch General and the platoon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dispatches {
    orders: Vec<Order>,
    reports: Vec<Report>,
    pub(crate) answer: Option<Answer>,
    reserve_arrives_at: Option<u64>,
}

impl Dispatches {
    /// The day starts with the Order already in the platoon's hands.
    pub(crate) fn new() -> Self {
        let order = Order {
            task: Task::HoldUntilDark,
            written_at: 0,
            arrives_at: 0,
        };
        Self {
            orders: vec![order],
            reports: Vec::new(),
            answer: None,
            reserve_arrives_at: None,
        }
    }

    /// The newest Order that has reached the platoon.
    pub fn order(&self, now: u64) -> Order {
        let mut newest_first = self.orders.iter().rev();
        *newest_first
            .find(|order| order.arrives_at <= now)
            .expect("the first Order arrives at once")
    }

    /// The newest Order that was sent.
    pub fn last_order(&self) -> Order {
        self.orders[self.orders.len() - 1]
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    /// Every Report so far, including those still on their way.
    pub fn reports(&self) -> &[Report] {
        &self.reports
    }

    /// Whether a runner is still out with a Report.
    pub fn report_on_its_way(&self, now: u64) -> bool {
        self.reports.iter().any(|report| report.arrives_at > now)
    }

    pub fn reserve_sent(&self) -> bool {
        self.reserve_arrives_at.is_some()
    }

    pub(crate) fn reserve_arrives(&self, now: u64) -> bool {
        self.reserve_arrives_at == Some(now)
    }

    pub(crate) fn give(&mut self, task: Task, now: u64, random: &mut SeededRandom) {
        // A later Order never overtakes an earlier one.
        let earliest = self.last_order().arrives_at;
        self.orders.push(Order {
            task,
            written_at: now,
            arrives_at: (now + random.pick(ORDER_TAKES)).max(earliest),
        });
    }

    pub(crate) fn report(&mut self, written: News, now: u64, random: &mut SeededRandom) {
        self.reports.push(Report {
            written,
            read: garble(written, random),
            written_at: now,
            arrives_at: now + random.pick(REPORT_TAKES),
        });
    }

    pub(crate) fn send_reserve(&mut self, now: u64, random: &mut SeededRandom) {
        if !self.reserve_sent() {
            self.reserve_arrives_at = Some(now + random.pick(RESERVE_TAKES));
        }
    }

    pub(crate) fn arriving(&self, now: u64) -> Option<Report> {
        let mut reports = self.reports.iter();
        reports.find(|report| report.arrives_at == now).copied()
    }
}

/// What a Report says once it has passed through many hands.
fn garble(written: News, random: &mut SeededRandom) -> News {
    if random.unit() >= GARBLED {
        return written;
    }
    match random.pick(0..=2) {
        0 => News {
            losses: written.losses * 2 + 5,
            ..written
        },
        1 => News {
            losses: written.losses / 3,
            ..written
        },
        _ => News {
            claim: match written.claim {
                Claim::Holding => Claim::NeedHelp,
                Claim::NeedHelp | Claim::Withdrawing => Claim::Holding,
            },
            ..written
        },
    }
}
