use serde::{Deserialize, Serialize};

use crate::SeededRandom;

/// How much better a veteran is than someone new.
const A_VETERAN_IS_BETTER_BY: f32 = 0.5;
/// How far people differ from each other to begin with.
const DIFFER: f32 = 0.2;
/// The Finns know the woods and the cold.
pub(crate) const FINNS_ARE_BETTER_BY: f32 = 0.1;
/// Below these, someone is green, or seasoned.
const SEASONED_FROM: f32 = 0.25;
const VETERAN_FROM: f32 = 0.6;
/// What an attack that costs nobody teaches someone new, and how much more one teaches that costs
/// everyone.
const AN_ATTACK_TEACHES: f32 = 0.12;
const LOSSES_TEACH: f32 = 0.3;

/// What a man brings with him, where 1 is average. Experience makes all of it better.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Skills {
    /// How often he hits.
    pub shooting: f32,
    /// How well he hides and uses cover.
    pub fieldcraft: f32,
}

/// How much someone has been through, in a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seasoning {
    Green,
    Seasoned,
    Veteran,
}

impl Skills {
    pub const AVERAGE: Self = Self {
        shooting: 1.0,
        fieldcraft: 1.0,
    };

    /// Some Finn's.
    pub fn of_a_finn(random: &mut SeededRandom) -> Self {
        Self {
            shooting: any(random),
            fieldcraft: any(random) + FINNS_ARE_BETTER_BY,
        }
    }
}

impl Seasoning {
    pub(crate) fn of(experience: f32) -> Self {
        if experience < SEASONED_FROM {
            Self::Green
        } else if experience < VETERAN_FROM {
            Self::Seasoned
        } else {
            Self::Veteran
        }
    }
}

/// Some number around 1.
pub(crate) fn any(random: &mut SeededRandom) -> f32 {
    random.between(1.0 - DIFFER, 1.0 + DIFFER)
}

/// How much better than new someone with this experience, from 0 to 1, is at everything.
pub(crate) fn grown(experience: f32) -> f32 {
    1.0 + A_VETERAN_IS_BETTER_BY * experience
}

/// The experience of someone who has been through something that teaches a new man this much. The
/// first few fights teach the most.
pub(crate) fn learned(experience: f32, teaches: f32) -> f32 {
    experience + (1.0 - experience) * teaches.min(1.0)
}

/// How much an attack teaches a new man that cost this part of his comrades.
pub(crate) fn an_attack_teaches(losses: f32) -> f32 {
    AN_ATTACK_TEACHES + LOSSES_TEACH * losses
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn the_first_fights_teach_the_most(losses in 0.0..1.0_f32, more in 0.01..1.0_f32) {
            let teaches = an_attack_teaches(losses);
            prop_assert!(an_attack_teaches(losses + more) > teaches);
            let (mut experience, mut last) = (0.0, f32::INFINITY);
            for _ in 0..12 {
                let next = learned(experience, teaches);
                prop_assert!(next > experience && next < 1.0 && next - experience < last);
                last = next - experience;
                experience = next;
            }
        }
    }

    #[test]
    fn a_veteran_is_half_again_as_good() {
        assert_eq!((grown(0.0), grown(1.0)), (1.0, 1.5));
        let words = [0.0, 0.24, 0.25, 0.59, 0.6, 1.0].map(Seasoning::of);
        let [green, seasoned, veteran] =
            [Seasoning::Green, Seasoning::Seasoned, Seasoning::Veteran];
        assert_eq!(words, [green, green, seasoned, seasoned, veteran, veteran]);
    }

    #[test]
    fn finns_hide_better_than_others_but_shoot_the_same() {
        let random = &mut SeededRandom::new(1);
        let finns: Vec<_> = (0..2_000).map(|_| Skills::of_a_finn(random)).collect();
        let mean = |of: fn(&Skills) -> f32| finns.iter().map(of).sum::<f32>() / 2_000.0;
        assert!((mean(|it| it.shooting) - 1.0).abs() < 0.02);
        assert!((mean(|it| it.fieldcraft) - 1.1).abs() < 0.02);
    }
}
