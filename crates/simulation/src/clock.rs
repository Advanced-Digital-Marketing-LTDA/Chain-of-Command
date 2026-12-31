use crate::War;

/// Turns real time into steps of the War. It is not part of the War, so speed never changes what
/// happens.
#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    speed: Speed,
    paused: bool,
    /// Part of a step carried over to the next frame.
    leftover: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    Normal,
    Fast,
    Faster,
    VeryFast,
    /// Gets through a quiet day in a minute and a half.
    Fastest,
}

impl Speed {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Fast,
        Self::Faster,
        Self::VeryFast,
        Self::Fastest,
    ];

    /// Seconds in the War for each real second.
    pub fn multiplier(self) -> u32 {
        match self {
            Self::Normal => 1,
            Self::Fast => 10,
            Self::Faster => 60,
            Self::VeryFast => 240,
            Self::Fastest => 960,
        }
    }
}

impl Clock {
    /// A longer frame, such as when the window is dragged, counts as this many seconds, so the War
    /// never jumps ahead unseen.
    pub const LONGEST_FRAME: f64 = 0.25;

    pub fn new(paused: bool) -> Self {
        Self {
            speed: Speed::Normal,
            paused,
            leftover: 0.0,
        }
    }

    /// A paused clock that is this far into the next step.
    pub(crate) fn stopped_at(part_of_step: f64) -> Self {
        Self {
            leftover: part_of_step,
            ..Self::new(true)
        }
    }

    pub fn speed(&self) -> Speed {
        self.speed
    }

    pub fn set_speed(&mut self, speed: Speed) {
        self.speed = speed;
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// The whole steps that fit in this much real time.
    pub(crate) fn steps_for(&mut self, real_seconds: f64) -> u64 {
        if self.paused {
            return 0;
        }
        let steps_per_second = f64::from(self.speed.multiplier() * War::STEPS_PER_SECOND);
        self.leftover += real_seconds.min(Self::LONGEST_FRAME) * steps_per_second;
        let whole = self.leftover.floor();
        self.leftover -= whole;
        whole as u64
    }

    /// How far the War is into its next step, from 0 up to 1.
    pub(crate) fn part_of_step(&self) -> f64 {
        self.leftover
    }

    /// Drops to normal speed and forgets time that hasn't been played yet.
    pub(crate) fn slow_down(&mut self) {
        self.speed = Speed::Normal;
        self.leftover = 0.0;
    }
}
