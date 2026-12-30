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

    const PEOPLE: usize = 2_000;

    /// Two experiences in hundredths, the second one greater.
    fn less_and_more() -> impl Strategy<Value = (f32, f32)> {
        (0..100_u8)
            .prop_flat_map(|less| (Just(less), less + 1..=100))
            .prop_map(|(less, more)| (f32::from(less) / 100.0, f32::from(more) / 100.0))
    }

    /// Someone who may shoot and hide better or worse than others, trained or not.
    fn someone() -> impl Strategy<Value = Skills> {
        (50..=150_u8, 50..=150_u8, proptest::bool::ANY).prop_map(
            |(shooting, fieldcraft, is_untrained)| Skills {
                shooting: f32::from(shooting) / 100.0,
                fieldcraft: f32::from(fieldcraft) / 100.0,
                is_untrained,
            },
        )
    }

    fn each(of: PlayerSkills) -> [f32; 3] {
        [of.aim, of.hiding, of.stamina]
    }

    /// Whether it is more, or was already at an end of the scale and stays there.
    fn grows(from: f32, to: f32) -> bool {
        to > from || (from == to && (from == 0.0 || from == 1.0))
    }

    proptest! {
        #[test]
        fn everything_teaches_less_the_more_someone_knows(
            (less, more) in less_and_more(), (easy, hard) in less_and_more(), beyond in 1.0..10.0_f32,
        ) {
            prop_assert_eq!(learned(less, 0.0), less);
            prop_assert!(learned(less, hard) > learned(less, easy));
            prop_assert!(learned(less, hard) - less > learned(more, hard) - more);
            prop_assert!(learned(more, easy) > learned(less, easy));
            prop_assert!(learned(less, easy) < 1.0);
            prop_assert_eq!(learned(less, beyond), 1.0, "nobody knows more than everything");
        }

        #[test]
        fn every_attack_teaches_and_the_hard_ones_more((few, many) in less_and_more()) {
            prop_assert!(an_attack_teaches(0.0) > 0.0);
            prop_assert!(an_attack_teaches(many) > an_attack_teaches(few));
            prop_assert!(an_attack_teaches(many) < 1.0, "one attack makes nobody a veteran");
        }

        #[test]
        fn the_word_for_someone_only_goes_up_and_changes_exactly_at_its_lines(
            (less, more) in less_and_more(), below in 0.01..0.99_f32,
        ) {
            prop_assert!(Seasoning::of(less) as u8 <= Seasoning::of(more) as u8);
            prop_assert_eq!(Seasoning::of(0.0), Seasoning::Green);
            prop_assert_eq!(Seasoning::of(1.0), Seasoning::Veteran);
            prop_assert_eq!(Seasoning::of(SEASONED_FROM), Seasoning::Seasoned);
            prop_assert_eq!(Seasoning::of(SEASONED_FROM * (1.0 - below)), Seasoning::Green);
            prop_assert_eq!(Seasoning::of(VETERAN_FROM), Seasoning::Veteran);
            let seasoned = VETERAN_FROM - below * (VETERAN_FROM - SEASONED_FROM);
            prop_assert_eq!(Seasoning::of(seasoned), Seasoning::Seasoned);
        }

        #[test]
        fn experience_makes_everyone_better_and_whoever_starts_from_zero_catches_up(
            who in someone(), (less, more) in less_and_more(),
        ) {
            let trained = Skills { is_untrained: false, ..who };
            let untrained = Skills { is_untrained: true, ..who };
            prop_assert_eq!((grown(0.0), trained.with(0.0)), (1.0, 1.0));
            prop_assert!(grown(more) > grown(less));
            prop_assert!(trained.with(more) > trained.with(less));
            let part = |experience| untrained.with(experience) / trained.with(experience);
            prop_assert!(0.0 < part(less) && part(less) < part(more) && part(more) <= 1.0);
            prop_assert_eq!(untrained.with(1.0), trained.with(1.0));
        }

        #[test]
        fn the_player_goes_from_nothing_to_a_veterans_skills(
            who in someone(), (less, more) in less_and_more(), better in 0.01..1.0_f32,
        ) {
            prop_assert_eq!(each(PlayerSkills::of(Skills::NONE, 0.0)), [0.0; 3]);
            prop_assert_eq!(each(PlayerSkills::of(Skills::NONE, 1.0)), [1.0; 3]);
            let new = each(PlayerSkills::of(Skills::OF_A_NEW_FINN, 0.0));
            prop_assert!(new.iter().all(|&skill| 0.0 < skill && skill < 1.0));

            let now = PlayerSkills::of(who, less);
            let later = PlayerSkills::of(who, more);
            for (now, later) in each(now).into_iter().zip(each(later)) {
                prop_assert!((0.0..=1.0).contains(&now) && grows(now, later));
            }
            let shoots = Skills { shooting: who.shooting + better, ..who };
            let shoots = PlayerSkills::of(shoots, less);
            prop_assert!(grows(now.aim, shoots.aim));
            prop_assert_eq!((shoots.hiding, shoots.stamina), (now.hiding, now.stamina));
            let hides = Skills { fieldcraft: who.fieldcraft + better, ..who };
            let hides = PlayerSkills::of(hides, less);
            prop_assert!(grows(now.hiding, hides.hiding));
            prop_assert_eq!((hides.aim, hides.stamina), (now.aim, now.stamina));
        }

        #[test]
        fn people_differ_around_the_average_of_their_side(seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let mut all = |of: &dyn Fn(&mut SeededRandom) -> f32| -> Vec<f32> {
                (0..PEOPLE).map(|_| of(random)).collect()
            };
            for (people, average, differ) in [
                (all(&super::any), 1.0, DIFFER),
                (all(&|it| Skills::of_a_finn(it).shooting), FINNS_SHOOT, FINNS_SHOOT * DIFFER),
                (all(&|it| Skills::of_a_soviet(it).shooting), SOVIETS_SHOOT, SOVIETS_SHOOT * DIFFER),
                (all(&|it| Skills::of_a_finn(it).fieldcraft), 1.0 + FINNS_ARE_BETTER_BY, DIFFER),
            ] {
                let mean = people.iter().sum::<f32>() / PEOPLE as f32;
                prop_assert!((mean - average).abs() < 0.02, "{mean} instead of {average}");
                let off = people.iter().map(|it| (it - average).abs()).fold(0.0, f32::max);
                prop_assert!(off <= differ + 1e-5 && off > 0.9 * differ, "{off} of {differ}");
            }
            prop_assert!(all(&super::any).iter().all(|&nerve| nerve >= LEAST_NERVE));
            for _ in 0..PEOPLE {
                prop_assert!(!Skills::of_a_finn(random).is_untrained);
                prop_assert!(!Skills::of_a_soviet(random).is_untrained);
            }
        }
    }
}
