use serde::{Deserialize, Serialize};

use crate::SeededRandom;

/// What a day of battle teaches a commander.
const A_DAY_TEACHES: f32 = 0.01;
/// How far the Morale under the best and the worst commander is apart.
const INSPIRES: f32 = 10.0;

/// How much more often a leader whose men have been through everything uses good tactics.
const EXPERIENCE_HELPS: f32 = 0.3;

/// How well a commander knows their trade, from 0 to 1. A general uses every good tactic with this
/// chance each day, and a Platoon Leader in each fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Mastery(f32);

impl From<f32> for Mastery {
    fn from(from_0_to_1: f32) -> Self {
        Self(from_0_to_1)
    }
}

/// What the Soviet commander does well today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SovietTactics {
    /// Tanks stay with their infantry instead of rolling on alone.
    pub keeps_tanks_with_infantry: bool,
    /// Everyone goes for the main target at the same time.
    pub masses: bool,
    /// The guns prepare every attack, and not only the first of each group.
    pub prepares_every_attack: bool,
    /// One detachment attacks somewhere else first, to draw the Finns away from the main target.
    pub feints: bool,
    /// Groups that were beaten back are made up to full strength before they attack again.
    pub renews_with_full_groups: bool,
}

/// What a Finnish general does well today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FinnishTactics {
    /// Companies stand behind the line too, in Summa and Lähde.
    pub defends_in_depth: bool,
    /// Shells are saved for a crowd outside a trench.
    pub saves_shells: bool,
    /// Lost supply points are taken back, and those in danger are guarded.
    pub guards_supplies: bool,
    /// Whoever can be there first is sent to help.
    pub sends_the_nearest: bool,
    /// What was lost by day is taken back as soon as it is dark, when the tanks have gone.
    pub strikes_back_at_night: bool,
    /// Men on skis go for the Soviets who rest at night.
    pub raids_at_night: bool,
}

/// What a Finnish Platoon Leader does well in one fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FinnishDrill {
    /// Nobody shoots before the Soviets are close.
    pub holds_fire: bool,
    /// Tanks are let past, and the men behind them are shot at.
    pub lets_tanks_pass: bool,
    /// Some keep the enemy down while the others go around on skis.
    pub goes_around: bool,
    /// Whoever is thrown out of a position goes back in at once, before the Soviets have settled.
    pub strikes_back: bool,
}

/// What the leader of a Soviet group does well in one fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SovietDrill {
    /// Some lie down and shoot while the others run, instead of all coming on upright.
    pub rushes: bool,
    /// They come on right behind their own shells.
    pub follows_the_barrage: bool,
    /// Assault groups carry charges for the bunkers.
    pub blows_up_bunkers: bool,
}

impl Mastery {
    const AVERAGE: f32 = 0.5;

    #[cfg(test)]
    pub(crate) fn of(skill: f32) -> Self {
        Self(skill)
    }

    /// How much longer than usual the Staff needs to pass an Order on.
    pub fn slows_the_staff(self) -> f32 {
        1.0 + Self::AVERAGE - self.0
    }

    /// How much more Morale than usual this commander gives to everyone below them.
    pub fn inspires(self) -> f32 {
        INSPIRES * (self.0 - Self::AVERAGE)
    }

    /// This much under the worst, and so much more under the best.
    pub fn at_best(self, least: f32, more: f32) -> f32 {
        least + more * self.0
    }

    pub fn percent(self) -> u32 {
        (100.0 * self.0).round() as u32
    }

    /// How far off their judgement is, where 1 is average.
    pub fn misjudges(self) -> f32 {
        1.5 - self.0
    }

    pub fn learns_from_a_day(&mut self) {
        self.0 = (self.0 + A_DAY_TEACHES).min(1.0);
    }

    /// How well men with this experience, from 0 to 1, are led in a fight.
    fn with(self, experience: f32) -> f32 {
        (self.0 + EXPERIENCE_HELPS * experience).min(1.0)
    }

    pub fn finnish_drill(self, experience: f32, random: &mut SeededRandom) -> FinnishDrill {
        let skill = self.with(experience);
        FinnishDrill {
            holds_fire: random.chance(skill),
            lets_tanks_pass: random.chance(skill),
            goes_around: random.chance(skill),
            strikes_back: random.chance(skill),
        }
    }

    pub fn soviet_drill(self, experience: f32, random: &mut SeededRandom) -> SovietDrill {
        let skill = self.with(experience);
        SovietDrill {
            rushes: random.chance(skill),
            follows_the_barrage: random.chance(skill),
            blows_up_bunkers: random.chance(skill),
        }
    }

    pub fn soviet_tactics(self, random: &mut SeededRandom) -> SovietTactics {
        SovietTactics {
            keeps_tanks_with_infantry: random.chance(self.0),
            masses: random.chance(self.0),
            prepares_every_attack: random.chance(self.0),
            feints: random.chance(self.0),
            renews_with_full_groups: random.chance(self.0),
        }
    }

    pub fn finnish_tactics(self, random: &mut SeededRandom) -> FinnishTactics {
        FinnishTactics {
            defends_in_depth: random.chance(self.0),
            saves_shells: random.chance(self.0),
            guards_supplies: random.chance(self.0),
            sends_the_nearest: random.chance(self.0),
            strikes_back_at_night: random.chance(self.0),
            raids_at_night: random.chance(self.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const TIMES: usize = 4_000;

    fn part() -> impl Strategy<Value = f32> {
        (0..=100_u8).prop_map(|hundredths| f32::from(hundredths) / 100.0)
    }

    /// Two parts in hundredths, the second one greater.
    fn less_and_more() -> impl Strategy<Value = (f32, f32)> {
        (0..100_u8)
            .prop_flat_map(|less| (Just(less), less + 1..=100))
            .prop_map(|(less, more)| (f32::from(less) / 100.0, f32::from(more) / 100.0))
    }

    /// Each is used with this chance, and whether one is used says nothing about the others.
    fn are_used_with_chance<const N: usize>(
        chance: f32,
        mut uses: impl FnMut() -> [bool; N],
    ) -> Result<(), TestCaseError> {
        let mut used = [0; N];
        let mut only = [[0; N]; N];
        for _ in 0..TIMES {
            let now = uses();
            for one in (0..N).filter(|&one| now[one]) {
                used[one] += 1;
                for other in 0..N {
                    only[one][other] += usize::from(!now[other]);
                }
            }
        }
        for one in 0..N {
            let often = used[one] as f32 / TIMES as f32;
            prop_assert!(
                (often - chance).abs() < 0.05,
                "{one}: {often}, not {chance}"
            );
            prop_assert!(chance > 0.0 || used[one] == 0);
            prop_assert!(chance < 1.0 || used[one] == TIMES);
            for other in (0..N).filter(|&other| other != one) {
                let alone = only[one][other] as f32 / TIMES as f32;
                prop_assert!(
                    (alone - chance * (1.0 - chance)).abs() < 0.05,
                    "{one} without {other}: {alone}"
                );
            }
        }
        Ok(())
    }

    proptest! {
        #[test]
        fn a_general_uses_each_good_tactic_as_often_as_their_skill_says(skill in part(), seed: u64) {
            let random = &mut SeededRandom::new(seed);
            are_used_with_chance(skill, || {
                let SovietTactics {
                    keeps_tanks_with_infantry,
                    masses,
                    prepares_every_attack,
                    feints,
                    renews_with_full_groups,
                } = Mastery(skill).soviet_tactics(random);
                [keeps_tanks_with_infantry, masses, prepares_every_attack, feints, renews_with_full_groups]
            })?;
            are_used_with_chance(skill, || {
                let FinnishTactics {
                    defends_in_depth,
                    saves_shells,
                    guards_supplies,
                    sends_the_nearest,
                    strikes_back_at_night,
                    raids_at_night,
                } = Mastery(skill).finnish_tactics(random);
                [
                    defends_in_depth, saves_shells, guards_supplies, sends_the_nearest,
                    strikes_back_at_night, raids_at_night,
                ]
            })?;
        }

        #[test]
        fn a_leader_uses_each_good_tactic_as_often_as_they_and_their_men_are_good(
            skill in part(), experience in part(), seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let chance = Mastery(skill).with(experience);
            are_used_with_chance(chance, || {
                let FinnishDrill { holds_fire, lets_tanks_pass, goes_around, strikes_back } =
                    Mastery(skill).finnish_drill(experience, random);
                [holds_fire, lets_tanks_pass, goes_around, strikes_back]
            })?;
            are_used_with_chance(chance, || {
                let SovietDrill { rushes, follows_the_barrage, blows_up_bunkers } =
                    Mastery(skill).soviet_drill(experience, random);
                [rushes, follows_the_barrage, blows_up_bunkers]
            })?;
        }

        #[test]
        fn experienced_men_are_led_better_but_never_better_than_perfectly(
            skill in part(), (less, more) in less_and_more(), (poor, good) in less_and_more(),
        ) {
            let led = Mastery(skill);
            prop_assert_eq!(led.with(0.0), skill);
            prop_assert!(led.with(more) > led.with(less) || led.with(less) == 1.0);
            prop_assert!(led.with(more) <= 1.0);
            let (poor, good) = (Mastery(poor).with(more), Mastery(good).with(more));
            prop_assert!(good > poor || poor == 1.0);
        }

        #[test]
        fn a_commander_learns_the_same_every_day_until_they_know_it_all(
            (less, more) in less_and_more(),
        ) {
            let after_a_day = |skill| {
                let mut mastery = Mastery(skill);
                mastery.learns_from_a_day();
                mastery.0
            };
            prop_assert!(after_a_day(less) > less && after_a_day(more) <= 1.0);
            prop_assert_eq!(after_a_day(1.0), 1.0);
            let (first, later) = (after_a_day(less) - less, after_a_day(more) - more);
            prop_assert!((first - later).abs() < 1e-5 || after_a_day(more) == 1.0);
        }

        #[test]
        fn the_percentage_is_the_nearest_whole_one(hundredths in 0..=100_u8, off in -0.49..0.49_f32) {
            let whole = u32::from(hundredths);
            prop_assert_eq!(Mastery(f32::from(hundredths) / 100.0).percent(), whole);
            let close = (f32::from(hundredths) + off).clamp(0.0, 100.0);
            prop_assert_eq!(Mastery(close / 100.0).percent(), whole);
        }

        #[test]
        fn a_better_commander_has_a_faster_staff_steadier_men_and_better_judgement(
            (poor, good) in less_and_more(),
        ) {
            let (poor, good) = (Mastery(poor), Mastery(good));
            prop_assert!(good.slows_the_staff() < poor.slows_the_staff());
            prop_assert!(good.misjudges() < poor.misjudges());
            prop_assert!(good.inspires() > poor.inspires());
            prop_assert!(good.slows_the_staff() > 0.0 && good.misjudges() > 0.0);

            let average = Mastery(Mastery::AVERAGE);
            prop_assert_eq!((average.slows_the_staff(), average.misjudges()), (1.0, 1.0));
            prop_assert_eq!(average.inspires(), 0.0);
            prop_assert_eq!(Mastery(1.0).inspires() - Mastery(0.0).inspires(), INSPIRES);
        }
    }
}
