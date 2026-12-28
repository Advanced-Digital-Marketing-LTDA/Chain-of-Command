use serde::{Deserialize, Serialize};

use crate::SeededRandom;
use crate::battle::MEN_IN_A_SQUAD;
use crate::day::HOUR;
use crate::skill::{an_attack_teaches, grown, learned};

const MOST: f32 = 100.0;
/// Below this, men begin to run. The most Fear lowers it by this much.
const AFRAID_BELOW: f32 = 40.0;
const FEAR_HOLDS_THEM: f32 = 15.0;
/// Men who ran come back from here on.
const CALM_FROM: f32 = 45.0;
/// What it costs to lose everyone at once.
const ALL_LOST: f32 = 100.0;
const EVERY_PIECE_UNDER_SHELLS: f32 = 0.3;
const OVERRUN: f32 = 25.0;
const OTHERS_RUN: f32 = 12.0;
const WON: f32 = 10.0;
const TOOK_A_POINT: f32 = 8.0;
const TOOK_A_MAJOR_POINT: f32 = 20.0;
/// What an hour without a fight gives back. The most Fear halves it.
const RESTS: f32 = 10.0;
/// What five seconds under shells teach.
const SHELLS_TEACH: f32 = 0.001;

/// In the platoon that the player leads, only those close by see it: a man who falls or runs, a shell
/// that lands, and a tank, for every second.
pub(crate) const SEES_WITHIN: f32 = 10.0;
const A_MAN_FALLS: f32 = 12.0;
const A_MAN_IS_GONE: f32 = 6.0;
pub(crate) const FEELS_SHELLS_WITHIN: f32 = 20.0;
const A_SHELL: f32 = 2.0;
pub(crate) const FEARS_TANKS_WITHIN: f32 = 20.0;
const A_TANK: f32 = 0.2;
/// What every second next to their leader gives back, and what it does to men who have run.
const STEADIES: f32 = 0.2;
const RALLIES: f32 = 4.0;
/// A man who isn't calm yet but doesn't think of running is shaken below this.
const STEADY_FROM: f32 = 55.0;

/// The most that the chance of each can be, for every five seconds of a fight.
const A_MAN_RUNS: f32 = 0.12;
/// The same for every second and each man in the platoon that the player leads.
const ONE_OF_THEM_RUNS: f32 = 0.02;
/// How far men in a platoon differ from each other.
const DIFFER: f32 = 10.0;
const A_SQUAD_RUNS: f32 = 0.03;
const A_PLATOON_RUNS: f32 = 0.02;

/// How willing a man or a group is to keep fighting. When it breaks, they run, whatever their Orders
/// are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Morale {
    /// From 0 to 100.
    left: f32,
    /// From 0 to 1.
    experience: f32,
    /// The Skill that keeps it from falling, where 1 is average.
    nerve: f32,
}

/// How a squad looks to its leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Steady,
    Shaken,
    Breaking,
}

/// Who runs at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Runs {
    Men(usize),
    Everyone,
}

impl Morale {
    /// Men who trust whoever leads them have more of it, and so do men who get what they need.
    pub fn usual(trust: i32, supply: f32) -> Self {
        let trusting = 50.0 + 0.4 * trust as f32;
        Self {
            left: trusting * (0.7 + 0.3 * supply.min(1.0)),
            experience: 0.0,
            nerve: 1.0,
        }
    }

    /// The same, for people with this much nerve.
    pub fn with_nerve(self, nerve: f32) -> Self {
        Self { nerve, ..self }
    }

    /// The same, for people who have been through this much, from 0 to 1.
    pub fn with_experience(self, experience: f32) -> Self {
        Self { experience, ..self }
    }

    pub fn experience(self) -> f32 {
        self.experience
    }

    pub fn left(self) -> f32 {
        self.left
    }

    pub fn falls(&mut self, by: f32) {
        let holds = self.nerve * grown(self.experience);
        self.left = (self.left - by / holds).max(0.0);
    }

    pub fn rises(&mut self, by: f32) {
        self.left = (self.left + by).min(MOST);
    }

    /// Men around them fall.
    pub fn loses(&mut self, fallen: usize, before: usize) {
        if fallen > 0 {
            self.falls(ALL_LOST * fallen as f32 / before as f32);
        }
    }

    pub fn is_shelled(&mut self) {
        self.falls(EVERY_PIECE_UNDER_SHELLS);
        self.learns(SHELLS_TEACH);
    }

    /// The attack cost this part of them, from 0 to 1.
    pub fn is_overrun(&mut self, losses: f32) {
        self.falls(OVERRUN);
        self.learns(an_attack_teaches(losses));
    }

    pub fn sees_others_run(&mut self) {
        self.falls(OTHERS_RUN);
    }

    /// The attack cost this part of them, from 0 to 1.
    pub fn wins(&mut self, losses: f32) {
        self.rises(WON);
        self.learns(an_attack_teaches(losses));
    }

    pub fn takes_a_point(&mut self, is_major: bool) {
        self.rises(if is_major {
            TOOK_A_MAJOR_POINT
        } else {
            TOOK_A_POINT
        });
    }

    /// They have been through something that teaches a new man this much.
    pub fn learns(&mut self, teaches: f32) {
        self.experience = learned(self.experience, teaches);
    }

    /// A man without experience joins this many others.
    pub fn is_joined(&mut self, others: usize) {
        self.experience *= others as f32 / (others + 1) as f32;
    }

    /// Time without a fight brings back what is usual.
    pub fn rests(&mut self, steps: u64, usual: Self, fear: i32) {
        if self.left < usual.left {
            let hours = steps as f32 / HOUR as f32;
            let calms = RESTS * (1.0 - 0.5 * share(fear));
            self.left = (self.left + calms * hours).min(usual.left);
        } else {
            // Neither joy nor need lasts forever.
            let hours = steps as f32 / HOUR as f32;
            self.left = (self.left - hours).max(usual.left);
        }
    }

    pub fn is_calm(self) -> bool {
        self.left >= CALM_FROM
    }

    /// How close they are to running, from 0 to 1.
    pub fn fright(self, fear: i32) -> f32 {
        let below = AFRAID_BELOW - FEAR_HOLDS_THEM * share(fear);
        ((below - self.left) / below).clamp(0.0, 1.0)
    }

    /// Who of a platoon runs in these five seconds of a fight, if anyone does. Those whom Fear held
    /// for longer run together.
    pub fn breaks(self, fear: i32, random: &mut SeededRandom) -> Option<Runs> {
        let fright = self.fright(fear);
        let together = 1.0 + 2.0 * share(fear);
        if fright == 0.0 {
            None
        } else if random.chance(A_PLATOON_RUNS * fright * together) {
            Some(Runs::Everyone)
        } else if random.chance(A_SQUAD_RUNS * fright * together) {
            Some(Runs::Men(MEN_IN_A_SQUAD))
        } else {
            random.chance(A_MAN_RUNS * fright).then_some(Runs::Men(1))
        }
    }

    pub fn sees(&mut self, fallen: usize, gone: usize, shells: usize, tanks: usize) {
        let by = A_MAN_FALLS * fallen as f32
            + A_MAN_IS_GONE * gone as f32
            + A_SHELL * shells as f32
            + A_TANK * tanks as f32;
        self.falls(by);
    }

    /// A second next to a leader who stands, and leads this well.
    pub fn is_steadied(&mut self, usual: Self, leading: f32) {
        let more = self.left + STEADIES * leading;
        self.left = self.left.max(more.min(usual.left));
    }

    /// A second next to a leader who has come after him, and leads this well.
    pub fn is_rallied(&mut self, leading: f32) {
        self.rises(RALLIES * leading);
    }

    /// What a squad with this much of it looks like to its leader.
    pub fn mood(self, fear: i32) -> Mood {
        if self.fright(fear) > 0.0 {
            Mood::Breaking
        } else if self.left < STEADY_FROM {
            Mood::Shaken
        } else {
            Mood::Steady
        }
    }

    /// What several men have on average.
    pub fn of_all(men: impl Iterator<Item = Self>) -> Option<Self> {
        let men: Vec<Self> = men.collect();
        let mean = |of: fn(&Self) -> f32| men.iter().map(of).sum::<f32>() / men.len() as f32;
        (!men.is_empty()).then(|| Self {
            left: mean(|man| man.left),
            experience: mean(|man| man.experience),
            nerve: mean(|man| man.nerve),
        })
    }

    /// One man out of many who have this much on average.
    pub fn of_one(self, random: &mut SeededRandom) -> Self {
        Self {
            left: (self.left + random.between(-DIFFER, DIFFER)).clamp(0.0, MOST),
            ..self
        }
    }

    /// How well someone aims with these nerves, from a half to 1.
    pub fn steadiness(self) -> f32 {
        0.5 + 0.5 * (self.left / STEADY_FROM).min(1.0)
    }

    /// Whether a man runs in this second.
    pub fn a_man_runs(self, fear: i32, random: &mut SeededRandom) -> bool {
        let fright = self.fright(fear);
        fright > 0.0 && random.chance(ONE_OF_THEM_RUNS * fright)
    }
}

fn share(fear: i32) -> f32 {
    fear as f32 / MOST
}
