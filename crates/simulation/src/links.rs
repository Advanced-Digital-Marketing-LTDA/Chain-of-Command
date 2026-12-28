use serde::{Deserialize, Serialize};

use crate::war::steps_in;
use crate::{Battlefield, SeededRandom, Spot, War};

/// How fast a runner gets through snowy woods, in metres each second.
const RUNNER_PACE: u32 = 2;
/// The telephone wire runs from the platoon to the rear along this line.
const WIRE_X: f32 = -12.0;
const WIRE_STARTS: f32 = 33.0;
/// A shell this close to the wire cuts it.
const SHELL_CUTS_WITHIN: f32 = 6.0;
const REPAIR_TAKES: u64 = steps_in(5 * 60);
/// A radio breaks by itself at some point in this time, so about one in four fails during the day.
pub(crate) const RADIO_LASTS_UP_TO: u64 = steps_in(24 * 60 * 60);

/// What carries a message between the platoon and Headquarters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Carrier {
    Telephone,
    Radio,
    Runner,
}

/// What a platoon finds where it is stationed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub has_wires: bool,
    pub metres_to_headquarters: u32,
}

impl Location {
    pub const SUMMA: Self = Self {
        has_wires: true,
        metres_to_headquarters: 3_600,
    };

    /// How long a runner takes to reach Headquarters, in steps.
    pub fn trip(&self) -> u64 {
        u64::from(self.metres_to_headquarters / RUNNER_PACE * War::STEPS_PER_SECOND)
    }

    /// When a runner who hasn't come back is presumed dead, in steps after he left.
    pub fn runner_overdue(&self) -> u64 {
        2 * self.trip()
    }
}

/// The telephone wire and the radio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Links {
    pub location: Location,
    pub cut_at: Option<Spot>,
    repaired_for: u64,
    radio_breaks_at: u64,
}

impl Links {
    pub fn new(location: Location, random: &mut SeededRandom) -> Self {
        Self {
            location,
            cut_at: None,
            repaired_for: 0,
            radio_breaks_at: random.pick(1..=RADIO_LASTS_UP_TO),
        }
    }

    pub fn carrier(&self, now: u64, radio_man_stands: bool) -> Carrier {
        if self.location.has_wires && self.cut_at.is_none() {
            Carrier::Telephone
        } else if self.radio_works(now, radio_man_stands) {
            Carrier::Radio
        } else {
            Carrier::Runner
        }
    }

    /// Supplies bring another radio if this one is broken.
    pub fn new_day(&mut self, now: u64, random: &mut SeededRandom) {
        if now >= self.radio_breaks_at {
            self.radio_breaks_at = now + random.pick(1..=RADIO_LASTS_UP_TO);
        }
    }

    pub fn radio_works(&self, now: u64, radio_man_stands: bool) -> bool {
        radio_man_stands && now < self.radio_breaks_at
    }

    /// Returns whether this shell cut a wire that was whole.
    pub fn shell_lands(&mut self, spot: Spot) -> bool {
        let hits = (spot.x - WIRE_X).abs() <= SHELL_CUTS_WITHIN && spot.z >= WIRE_STARTS;
        if !hits || !self.location.has_wires || self.cut_at.is_some() {
            return false;
        }
        self.cut_at = Some(Spot::new(WIRE_X, spot.z.min(wire_ends())));
        self.repaired_for = 0;
        true
    }

    /// One more step of work on the cut. Returns whether the wire is whole again.
    pub fn repair(&mut self) -> bool {
        self.repaired_for += 1;
        let done = self.repaired_for == REPAIR_TAKES;
        if done {
            self.cut_at = None;
        }
        done
    }
}

/// Where the wire runs, from the platoon to the edge of the Battlefield.
pub fn wire() -> [Spot; 2] {
    [
        Spot::new(WIRE_X, WIRE_STARTS),
        Spot::new(WIRE_X, wire_ends()),
    ]
}

/// As far back as anyone on the Battlefield can walk.
fn wire_ends() -> f32 {
    Battlefield::SIDE / 2.0 - 3.0
}
