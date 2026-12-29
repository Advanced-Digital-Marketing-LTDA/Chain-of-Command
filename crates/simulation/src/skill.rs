use serde::{Deserialize, Serialize};

use crate::SeededRandom;

/// How much better a veteran is than someone new.
const A_VETERAN_IS_BETTER_BY: f32 = 0.5;
/// How much of a Skill someone has who starts from zero, and the least nerve that anyone has.
const UNTRAINED: f32 = 0.5;
pub(crate) const LEAST_NERVE: f32 = 1.0 - DIFFER;
/// How far people differ from each other to begin with.
const DIFFER: f32 = 0.2;
/// The Finns know the woods and the cold.
pub(crate) const FINNS_ARE_BETTER_BY: f32 = 0.1;
/// How well a new man shoots on average, where 1 is the average of both sides. Most Finns were reservists
/// who had shot a lot, and the Red Army's own orders say that many of its men hadn't shot at all.
pub(crate) const FINNS_SHOOT: f32 = 1.2;
pub(crate) const SOVIETS_SHOOT: f32 = 0.8;
/// What a day at the front teaches a new man. It makes him 1% better.
pub(crate) const A_DAY_TEACHES: f32 = 0.02;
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
    /// Whether he has only half of that so far, and learns the rest with his experience.
    pub is_untrained: bool,
}

/// How good the player's character is, from 0 for someone who starts from zero to 1 for a veteran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerSkills {
    pub aim: f32,
    pub hiding: f32,
    pub stamina: f32,
}

/// How much someone has been through, in a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seasoning {
    Green,
    Seasoned,
    Veteran,
}

impl Skills {
    /// What the player's Platoon Leader brings.
    pub const OF_A_NEW_FINN: Self = Self {
        shooting: FINNS_SHOOT,
        fieldcraft: 1.0,
        is_untrained: false,
    };

    /// What someone brings who has taken a fallen player's place.
    pub const NONE: Self = Self {
        is_untrained: true,
        ..Self::OF_A_NEW_FINN
    };

    pub const AVERAGE: Self = Self {
        shooting: 1.0,
        fieldcraft: 1.0,
        is_untrained: false,
    };

    /// Some Finn's.
    pub fn of_a_finn(random: &mut SeededRandom) -> Self {
        Self {
            shooting: FINNS_SHOOT * any(random),
            fieldcraft: any(random) + FINNS_ARE_BETTER_BY,
            is_untrained: false,
        }
    }

    /// Some Soviet's.
    pub fn of_a_soviet(random: &mut SeededRandom) -> Self {
        Self {
            shooting: SOVIETS_SHOOT * any(random),
            fieldcraft: 1.0,
            is_untrained: false,
        }
    }

    /// How much of a Skill he has with this experience, from 0 to 1, where 1 is new and trained.
    pub fn with(self, experience: f32) -> f32 {
        let trained = if self.is_untrained {
            UNTRAINED + (1.0 - UNTRAINED) * experience
        } else {
            1.0
        };
        trained * grown(experience)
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

impl PlayerSkills {
    /// Counted from someone without any Skill to a veteran who was an average Finn when he was new.
    pub(crate) fn of(skills: Skills, experience: f32) -> Self {
        let share = |skill: f32| {
            let least = UNTRAINED;
            ((skill * skills.with(experience) - least) / (grown(1.0) - least)).clamp(0.0, 1.0)
        };
        let new = Skills::OF_A_NEW_FINN;
        Self {
            aim: share(skills.shooting / new.shooting),
            hiding: share(skills.fieldcraft / new.fieldcraft),
            stamina: share(1.0),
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
    fn whoever_starts_from_zero_has_half_of_every_skill_and_catches_up() {
        let (none, new) = (Skills::NONE, Skills::OF_A_NEW_FINN);
        assert_eq!((none.with(0.0), new.with(0.0)), (0.5, 1.0));
        assert_eq!((none.with(1.0), new.with(1.0)), (1.5, 1.5));
        let all = |of: PlayerSkills| [of.aim, of.hiding, of.stamina];
        assert_eq!(all(PlayerSkills::of(none, 0.0)), [0.0; 3]);
        assert_eq!(all(PlayerSkills::of(new, 0.0)), [0.5; 3]);
        assert_eq!(all(PlayerSkills::of(none, 1.0)), [1.0; 3]);
    }

    #[test]
    fn finns_hide_and_shoot_better_than_soviets() {
        let random = &mut SeededRandom::new(1);
        let finns: Vec<_> = (0..2_000).map(|_| Skills::of_a_finn(random)).collect();
        let mean = |of: fn(&Skills) -> f32| finns.iter().map(of).sum::<f32>() / 2_000.0;
        assert!((mean(|it| it.shooting) - FINNS_SHOOT).abs() < 0.02);
        let soviets = (0..2_000).map(|_| Skills::of_a_soviet(random).shooting);
        assert!((soviets.sum::<f32>() / 2_000.0 - SOVIETS_SHOOT).abs() < 0.02);
        assert!((mean(|it| it.fieldcraft) - 1.1).abs() < 0.02);
    }
}
