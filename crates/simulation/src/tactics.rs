use serde::{Deserialize, Serialize};

use crate::SeededRandom;

/// What a day teaches a commander of all there is left to learn, and how much more it teaches one who
/// loses everyone.
const A_DAY_TEACHES: f32 = 0.03;
const LOSSES_TEACH: f32 = 0.1;

/// How well a commander knows their trade, from 0 to 1. Each day they use every good tactic with this
/// chance.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Mastery(f32);

/// What the Soviet commander does well today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SovietTactics {
    /// Tanks stay with their infantry instead of rolling on alone.
    pub keeps_tanks_with_infantry: bool,
    /// Everyone goes for the main target at the same time.
    pub masses: bool,
    /// The guns prepare every attack, and not only the first of each group.
    pub prepares_every_attack: bool,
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
}

impl Mastery {
    /// The Red Army fought badly together in December 1939.
    pub fn of_a_soviet(random: &mut SeededRandom) -> Self {
        Self(random.between(0.1, 0.7))
    }

    pub fn of_a_finn(random: &mut SeededRandom) -> Self {
        Self(random.between(0.4, 0.95))
    }

    /// How far off their judgement is, where 1 is average.
    pub fn misjudges(self) -> f32 {
        1.5 - self.0
    }

    /// `lost` is the part of their men that the day cost, from 0 to 1.
    pub fn learns(&mut self, lost: f32) {
        self.0 += (1.0 - self.0) * (A_DAY_TEACHES + LOSSES_TEACH * lost);
    }

    pub fn soviet_tactics(self, random: &mut SeededRandom) -> SovietTactics {
        SovietTactics {
            keeps_tanks_with_infantry: random.chance(self.0),
            masses: random.chance(self.0),
            prepares_every_attack: random.chance(self.0),
        }
    }

    pub fn finnish_tactics(self, random: &mut SeededRandom) -> FinnishTactics {
        FinnishTactics {
            defends_in_depth: random.chance(self.0),
            saves_shells: random.chance(self.0),
            guards_supplies: random.chance(self.0),
            sends_the_nearest: random.chance(self.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_better_commander_uses_good_tactics_more_often() {
        let random = &mut SeededRandom::new(1);
        for skill in [0.0, 0.3, 0.8, 1.0] {
            let mut used = [0; 7];
            for _ in 0..1_000 {
                let theirs = Mastery(skill).soviet_tactics(random);
                let ours = Mastery(skill).finnish_tactics(random);
                let all = [
                    theirs.keeps_tanks_with_infantry,
                    theirs.masses,
                    theirs.prepares_every_attack,
                    ours.defends_in_depth,
                    ours.saves_shells,
                    ours.guards_supplies,
                    ours.sends_the_nearest,
                ];
                for (used, uses) in used.iter_mut().zip(all) {
                    *used += usize::from(uses);
                }
            }
            for used in used {
                assert!((used as f32 / 1_000.0 - skill).abs() < 0.06, "{used}");
            }
        }
    }

    #[test]
    fn commanders_learn_from_every_day_and_more_from_losses() {
        let after = |lost: f32| {
            let mut mastery = Mastery(0.5);
            mastery.learns(lost);
            mastery.0
        };
        assert!((after(0.0) - 0.515).abs() < 1e-5);
        assert!((after(1.0) - 0.565).abs() < 1e-5);
        let mut master = Mastery(1.0);
        master.learns(1.0);
        assert_eq!(master, Mastery(1.0));
        assert!(Mastery(0.7).misjudges() < Mastery(0.2).misjudges());
    }
}
