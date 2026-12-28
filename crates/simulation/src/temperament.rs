use serde::{Deserialize, Serialize};

use crate::SeededRandom;
use crate::war::steps_in;

/// The lasting trait of an AI Platoon Leader. It shapes what they do and what they write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Temperament {
    Cautious,
    Steady,
    Stubborn,
}

impl Temperament {
    pub const ALL: [Self; 3] = [Self::Cautious, Self::Steady, Self::Stubborn];

    pub(crate) fn any(random: &mut SeededRandom) -> Self {
        Self::ALL[random.pick(0..=2) as usize]
    }

    /// Whether they pull back by themselves after these losses, with average judgement.
    pub(crate) fn gives_up(self, losses: usize, men: usize) -> bool {
        self.gives_up_with(1.0, losses, men)
    }

    /// The better their judgement is, the closer everyone comes to what a steady one would do.
    pub(crate) fn gives_up_with(self, judgement: f32, losses: usize, men: usize) -> bool {
        let fifths = |temperament| match temperament {
            Self::Cautious => 2.0,
            Self::Steady => 3.0,
            Self::Stubborn => 4.0,
        };
        let enough = steadied(fifths(self), fifths(Self::Steady), judgement);
        losses as f32 * 5.0 >= men as f32 * enough
    }

    /// Whether they ask for help after an attack that cost this much.
    pub(crate) fn asks_for_help(self, judgement: f32, losses: usize, men: usize) -> bool {
        let twentieths = |temperament| match temperament {
            Self::Cautious => 2.0,
            Self::Steady => 5.0,
            Self::Stubborn => 10.0,
        };
        let enough = steadied(twentieths(self), twentieths(Self::Steady), judgement);
        losses as f32 * 20.0 >= men as f32 * enough
    }

    /// How long they stay after they should have left, in steps.
    pub(crate) fn lingers(self) -> u64 {
        match self {
            Self::Cautious | Self::Steady => 0,
            Self::Stubborn => steps_in(40 * 60),
        }
    }

    /// The losses they put in a Report.
    pub(crate) fn writes(self, losses: usize) -> usize {
        match self {
            Self::Cautious => losses + losses / 2 + 2,
            Self::Steady => losses,
            Self::Stubborn => losses / 2,
        }
    }
}

/// Average judgement, 1, leaves their own limit as it is. Half as much again makes it the steady one.
fn steadied(own: f32, steady: f32, judgement: f32) -> f32 {
    own + (steady - own) * ((judgement - 1.0) * 2.0).clamp(0.0, 1.0)
}
