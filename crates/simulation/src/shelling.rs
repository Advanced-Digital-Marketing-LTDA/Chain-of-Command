use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::ground::LINE;
use crate::war::steps_in;
use crate::{Battlefield, SeededRandom, Site, Spot};

const FIRST_BARRAGE: RangeInclusive<u64> = steps_in(5 * 60)..=steps_in(15 * 60);
const BETWEEN_BARRAGES: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(6 * 60 * 60);
const BETWEEN_SHELLS: RangeInclusive<u64> = steps_in(1)..=steps_in(8);
const SHELLS_IN_A_BARRAGE: RangeInclusive<u64> = 12..=30;
/// An attack is prepared with this many shells on and around the platoon's line.
pub(crate) const SHELLS_BEFORE_AN_ATTACK: u64 = 40;
/// Those fall this far to each side of the middle, and this far before and behind the line.
const TO_EACH_SIDE: f32 = 60.0;
const BEFORE_THE_LINE: f32 = 20.0;
const BEHIND_THE_LINE: f32 = 30.0;
/// How far from the middle of the line they fall at most.
pub(crate) const SHELLED_WITHIN: f32 = TO_EACH_SIDE;
/// In square metres.
pub(crate) const SHELLED_AREA: f32 = 2.0 * TO_EACH_SIDE * (BEFORE_THE_LINE + BEHIND_THE_LINE);

/// A shell hole, which stays for good. Distances are in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crater {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    made_at: u64,
}

impl Crater {
    fn new(now: u64, spot: Spot, random: &mut SeededRandom) -> Self {
        Self {
            x: spot.x,
            z: spot.z,
            radius: random.between(1.0, 2.5),
            made_at: now,
        }
    }

    /// How many steps ago the shell landed.
    pub fn age(&self, now: u64) -> u64 {
        now - self.made_at
    }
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
    /// Whether this barrage falls on the line instead of anywhere.
    on_the_line: bool,
    craters: Vec<Crater>,
}

impl Shelling {
    pub fn new(random: &mut SeededRandom) -> Self {
        Self::from(0, random)
    }

    /// Quiet at first, from this step on.
    pub fn from(now: u64, random: &mut SeededRandom) -> Self {
        Self {
            next_shell_at: now + random.pick(FIRST_BARRAGE),
            shells_left: 0,
            on_the_line: false,
            craters: Vec::new(),
        }
    }

    pub fn step(&mut self, now: u64, random: &mut SeededRandom) -> Option<Landed> {
        if now < self.next_shell_at {
            return None;
        }
        let begins = self.shells_left == 0;
        if begins {
            self.shells_left = random.pick(SHELLS_IN_A_BARRAGE);
        }
        let crater = land_shell(now, self.on_the_line, random);
        let spot = Spot::new(crater.x, crater.z);
        self.leaves(crater);
        self.shells_left -= 1;
        self.on_the_line &= self.shells_left > 0;
        let wait = if self.shells_left == 0 {
            BETWEEN_BARRAGES
        } else {
            BETWEEN_SHELLS
        };
        self.next_shell_at = now + random.pick(wait);
        Some(Landed { spot, begins })
    }

    /// Nobody shells a platoon on the move, because nobody knows where it is.
    pub fn is_lost_from_sight(&mut self, now: u64, random: &mut SeededRandom) {
        self.shells_left = 0;
        self.on_the_line = false;
        if self.next_shell_at <= now {
            self.next_shell_at = now + random.pick(BETWEEN_BARRAGES);
        }
    }

    /// It takes the place of the older ones whose middle lies in it, so there is never more than one per
    /// few square metres.
    fn leaves(&mut self, crater: Crater) {
        let middle = Spot::new(crater.x, crater.z);
        let is_gone = |it: &Crater| Spot::new(it.x, it.z).distance(middle) < crater.radius;
        self.craters.retain(|it| !is_gone(it));
        self.craters.push(crater);
    }

    /// Another platoon's fight begins on the same ground, where these have been left already.
    pub fn has_craters(&mut self, craters: Vec<Crater>) {
        self.craters = craters;
    }

    /// A shell of the Finnish guns leaves a crater too.
    pub fn is_joined_by(&mut self, now: u64, spot: Spot, random: &mut SeededRandom) {
        self.leaves(Crater::new(now, spot, random));
    }

    /// Whether a shell falls on this step, unless the guns can't reach.
    pub fn falls_at(&self, now: u64) -> bool {
        now >= self.next_shell_at
    }

    /// The craters stay where they are, measured from another piece of ground.
    pub fn is_measured_from(&mut self, from: &Site, to: &Site) {
        for crater in &mut self.craters {
            let spot = from.moved(Spot::new(crater.x, crater.z), to);
            (crater.x, crater.z) = (spot.x, spot.z);
        }
    }

    /// Starts a barrage on the platoon's line now, in place of any other. Returns whether none was
    /// falling.
    pub fn prepare_attack(&mut self, now: u64) -> bool {
        let quiet = !self.underway();
        self.next_shell_at = now;
        self.shells_left = SHELLS_BEFORE_AN_ATTACK;
        self.on_the_line = true;
        quiet
    }

    /// Whether a barrage is falling.
    pub fn underway(&self) -> bool {
        self.shells_left > 0
    }

    pub fn craters(&self) -> &[Crater] {
        &self.craters
    }
}

fn land_shell(now: u64, on_the_line: bool, random: &mut SeededRandom) -> Crater {
    let edge = Battlefield::SIDE / 2.0;
    let (width, depth) = if on_the_line {
        (
            -TO_EACH_SIDE..TO_EACH_SIDE,
            LINE - BEFORE_THE_LINE..LINE + BEHIND_THE_LINE,
        )
    } else {
        (-edge..edge, -edge..edge)
    };
    let spot = Spot::new(
        random.between(width.start, width.end),
        random.between(depth.start, depth.end),
    );
    Crater::new(now, spot, random)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// However long the guns fire at the same place, there is no room for more craters than these.
        #[test]
        fn a_place_holds_only_so_many_craters(
            side in 2.0..15.0_f32, shells in 500..1_500_u64, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut shelling = Shelling::new(random);
            for now in 0..shells {
                let spot = Spot::new(random.between(0.0, side), random.between(0.0, side));
                shelling.is_joined_by(now, spot, random);
            }
            // None of them lies within a metre of another.
            let room = (side + 2.0).powi(2);
            prop_assert!(!shelling.craters.is_empty());
            prop_assert!(shelling.craters.len() as f32 <= room, "{} in {room}", shelling.craters.len());
        }
    }
}
