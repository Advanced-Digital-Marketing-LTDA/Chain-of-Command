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

    /// Whether they pull back by themselves after these losses.
    pub(crate) fn gives_up(self, losses: usize, men: usize) -> bool {
        let fifths = match self {
            Self::Cautious => 2,
            Self::Steady => 3,
            Self::Stubborn => 4,
        };
        losses * 5 >= men * fifths
    }

    /// Whether they ask for help after an attack that cost this much.
    pub(crate) fn asks_for_help(self, losses: usize, men: usize) -> bool {
        let twentieths = match self {
            Self::Cautious => 2,
            Self::Steady => 5,
            Self::Stubborn => 10,
        };
        losses * 20 >= men * twentieths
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
