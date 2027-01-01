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
        self.old_craters_fill_in(now);
        if now < self.next_shell_at {
            return None;
        }
        let begins = self.shells_left == 0;
        if begins {
            self.shells_left = random.pick(SHELLS_IN_A_BARRAGE);
        }
        let crater = land_shell(now, self.on_the_line, random);
        let spot = Spot::new(crater.x, crater.z);
        self.craters.push(crater);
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
        self.old_craters_fill_in(now);
    }

    fn old_craters_fill_in(&mut self, now: u64) {
        let is_old = |crater: &Crater| now >= crater.made_at + CRATER_LASTS;
        let old = self.craters.iter().take_while(|it| is_old(it)).count();
        self.craters.drain(..old);
    }

    /// A shell of the Finnish guns leaves a crater too.
    pub fn is_joined_by(&mut self, now: u64, spot: Spot, random: &mut SeededRandom) {
        self.craters.push(Crater::new(now, spot, random));
    }

    /// Whether the first shell of a barrage falls on this step, unless the guns can't reach.
    pub fn begins_at(&self, now: u64) -> bool {
        !self.underway() && now >= self.next_shell_at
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
