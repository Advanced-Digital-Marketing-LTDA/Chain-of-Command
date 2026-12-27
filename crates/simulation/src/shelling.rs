use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::war::steps_in;
use crate::{Battlefield, SeededRandom, Spot};

const FIRST_BARRAGE: RangeInclusive<u64> = steps_in(5 * 60)..=steps_in(15 * 60);
const BETWEEN_BARRAGES: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(6 * 60 * 60);
const BETWEEN_SHELLS: RangeInclusive<u64> = steps_in(1)..=steps_in(8);
const SHELLS_IN_A_BARRAGE: RangeInclusive<u64> = 12..=30;
/// Fresh snow hides a crater after a day.
const CRATER_LASTS: u64 = steps_in(24 * 60 * 60);

/// A shell hole. Distances are in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crater {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    made_at: u64,
}

/// A shell that has just landed.
pub(crate) struct Landed {
    pub spot: Spot,
    /// Whether it is the first of its barrage.
    pub begins: bool,
}

/// Soviet artillery fire on the Battlefield, which comes in barrages with quiet hours between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Shelling {
    next_shell_at: u64,
    /// Shells still to fall in this barrage, or none between barrages.
    shells_left: u64,
    craters: Vec<Crater>,
}

impl Shelling {
    pub fn new(random: &mut SeededRandom) -> Self {
        Self {
            next_shell_at: random.pick(FIRST_BARRAGE),
            shells_left: 0,
            craters: Vec::new(),
        }
    }

    pub fn step(&mut self, now: u64, random: &mut SeededRandom) -> Option<Landed> {
        // Shells land at least a second apart, so no two craters fill in on the same step.
        let oldest = self.craters.first();
        if oldest.is_some_and(|crater| now - crater.made_at == CRATER_LASTS) {
            self.craters.remove(0);
        }
        if now < self.next_shell_at {
            return None;
        }
        let begins = self.shells_left == 0;
        if begins {
            self.shells_left = random.pick(SHELLS_IN_A_BARRAGE);
        }
        let crater = land_shell(now, random);
        let spot = Spot::new(crater.x, crater.z);
        self.craters.push(crater);
        self.shells_left -= 1;
        let wait = if self.shells_left == 0 {
            BETWEEN_BARRAGES
        } else {
            BETWEEN_SHELLS
        };
        self.next_shell_at = now + random.pick(wait);
        Some(Landed { spot, begins })
    }

    /// Whether a barrage is falling.
    pub fn underway(&self) -> bool {
        self.shells_left > 0
    }

    pub fn craters(&self) -> &[Crater] {
        &self.craters
    }
}

fn land_shell(now: u64, random: &mut SeededRandom) -> Crater {
    let edge = Battlefield::SIDE / 2.0;
    Crater {
        x: random.between(-edge, edge),
        z: random.between(-edge, edge),
        radius: random.between(1.0, 2.5),
        made_at: now,
    }
}
