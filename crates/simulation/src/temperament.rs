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

    /// How many enemies they write of for each one that they know of.
    pub(crate) fn counts_enemies(self) -> f32 {
        match self {
            Self::Cautious => 1.4,
            Self::Steady => 1.0,
            Self::Stubborn => 0.7,
        }
    }

    /// The losses they put in a Report.
    pub(crate) fn writes(self, losses: usize) -> usize {
        match self {
            // Nobody writes about the dead of a day without any.
            _ if losses == 0 => 0,
            Self::Cautious => losses + losses / 2 + 2,
            Self::Steady => losses,
            Self::Stubborn => losses / 2,
        }
    }
}

/// Average judgement, 1, leaves their own limit as it is. Half as much again makes it the steady one.
pub(crate) fn steadied(own: f32, steady: f32, judgement: f32) -> f32 {
    own + (steady - own) * ((judgement - 1.0) * 2.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const AVERAGE: f32 = 1.0;
    /// From here on, everyone judges as well as a steady leader.
    const EXCELLENT: f32 = 1.5;

    fn temperament() -> impl Strategy<Value = Temperament> {
        prop::sample::select(&Temperament::ALL[..])
    }

    fn hundredths(range: std::ops::RangeInclusive<u8>) -> impl Strategy<Value = f32> {
        range.prop_map(|it| f32::from(it) / 100.0)
    }

    type Limit = fn(Temperament, f32, usize, usize) -> bool;
    const LIMITS: [Limit; 2] = [Temperament::gives_up_with, Temperament::asks_for_help];

    /// The fewest losses that are too many for this leader.
    fn limit(of: Limit, who: Temperament, judgement: f32, men: usize) -> usize {
        let mut losses = 0..=men;
        losses
            .find(|losses| of(who, judgement, *losses, men))
            .expect("nobody stays or keeps silent once all are lost")
    }

    #[test]
    fn cautious_leaders_write_too_much_and_stubborn_ones_too_little() {
        let wrong_by = |who: Temperament, losses: usize| who.writes(losses).abs_diff(losses);
        for losses in 1..500 {
            assert!(Temperament::Cautious.writes(losses) > losses);
            assert_eq!(Temperament::Steady.writes(losses), losses);
            assert!(Temperament::Stubborn.writes(losses) < losses);
            for who in [Temperament::Cautious, Temperament::Stubborn] {
                assert!(who.writes(losses) < who.writes(losses + 2));
                // The more there is to write about, the further off they are, and evenly so.
                let further = wrong_by(who, losses + 2) - wrong_by(who, losses);
                assert!(further > 0);
                assert_eq!(
                    wrong_by(who, losses + 4) - wrong_by(who, losses + 2),
                    further
                );
            }
        }
        for who in Temperament::ALL {
            assert_eq!(who.writes(0), 0);
            assert_eq!(who.lingers() > 0, who == Temperament::Stubborn);
        }
    }

    proptest! {
        #[test]
        fn cautious_leaders_act_early_and_stubborn_ones_late(
            men in 40..300_usize, judgement in hundredths(50..=100), times in 2..5_usize,
        ) {
            for of in LIMITS {
                let [cautious, steady, stubborn] =
                    Temperament::ALL.map(|who| limit(of, who, judgement, men));
                prop_assert!(0 < cautious && cautious < steady && steady < stubborn);
                for (who, limit) in Temperament::ALL.into_iter().zip([cautious, steady, stubborn]) {
                    for losses in 0..=men {
                        let acts = of(who, judgement, losses, men);
                        prop_assert_eq!(acts, losses >= limit);
                        // Only the part of the men that is lost counts.
                        prop_assert_eq!(of(who, judgement, losses * times, men * times), acts);
                    }
                }
            }
        }

        #[test]
        fn good_judgement_brings_everyone_closer_to_a_steady_leader(
            who in temperament(), men in 100..300_usize,
            poor in hundredths(50..=100), good in hundredths(120..=140),
            better in hundredths(1..=60), excellent in hundredths(150..=250),
        ) {
            for of in LIMITS {
                let by = |judgement| limit(of, who, judgement, men);
                let steady = limit(of, Temperament::Steady, AVERAGE, men);
                let from_steady = |judgement| by(judgement).abs_diff(steady);
                prop_assert_eq!(by(poor), by(AVERAGE));
                prop_assert_eq!(by(excellent), steady);
                prop_assert_eq!(by(EXCELLENT), steady);
                prop_assert!(from_steady(good + better) <= from_steady(good));
                if who != Temperament::Steady {
                    prop_assert!(0 < from_steady(good) && from_steady(good) < from_steady(AVERAGE));
                }
            }
            let losses = 0..=men;
            for losses in losses {
                prop_assert_eq!(who.gives_up(losses, men), who.gives_up_with(AVERAGE, losses, men));
            }
        }

        #[test]
        fn every_temperament_is_as_likely(seed: u64) {
            const LEADERS: usize = 3_000;
            let random = &mut SeededRandom::new(seed);
            let all: Vec<_> = (0..LEADERS).map(|_| Temperament::any(random)).collect();
            for who in Temperament::ALL {
                let part = all.iter().filter(|it| **it == who).count() as f32 / LEADERS as f32;
                prop_assert!((part - 1.0 / 3.0).abs() < 0.06, "{who:?}: {part}");
            }
        }
    }
}
