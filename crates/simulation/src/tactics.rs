use serde::{Deserialize, Serialize};

use crate::SeededRandom;

/// What a day of battle teaches a commander.
const A_DAY_TEACHES: f32 = 0.01;
/// How far the Morale under the best and the worst commander is apart.
const INSPIRES: f32 = 10.0;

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
    /// Filipp Gorelenko, whose 50th Rifle Corps attacked Summa. He had fought in two wars and led a
    /// division for two years, but a corps only since August 1939, and its tanks, guns and infantry
    /// hardly worked together.
    pub const SOVIETS_AT_SUMMA: Self = Self(0.4);
    /// Selim Isakson, who held Summa with the 5th Division. He had led regiments and districts since
    /// 1926 and taught other commanders, and his men knew the ground.
    pub const FINNS_AT_SUMMA: Self = Self(0.7);
    /// Whoever takes over from a general who was removed.
    pub const OF_A_REPLACEMENT: Self = Self(0.4);
    const AVERAGE: f32 = 0.5;

    /// How much longer than usual the Staff needs to pass an Order on.
    pub fn slows_the_staff(self) -> f32 {
        1.0 + Self::AVERAGE - self.0
    }

    /// How much more Morale than usual this commander gives to everyone below them.
    pub fn inspires(self) -> f32 {
        INSPIRES * (self.0 - Self::AVERAGE)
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
    fn commanders_learn_one_percent_a_day_until_they_know_it_all() {
        let mut mastery = Mastery(0.25);
        for _ in 0..5 {
            mastery.learns_from_a_day();
        }
        assert_eq!(mastery.percent(), 30);
        let mut master = Mastery(0.995);
        master.learns_from_a_day();
        assert_eq!(master, Mastery(1.0));
    }

    #[test]
    fn a_better_commander_has_a_faster_staff_steadier_men_and_better_judgement() {
        let (poor, good) = (Mastery(0.25), Mastery(0.75));
        assert_eq!(
            (poor.slows_the_staff(), good.slows_the_staff()),
            (1.25, 0.75)
        );
        assert_eq!((poor.inspires(), good.inspires()), (-2.5, 2.5));
        assert_eq!((poor.misjudges(), good.misjudges()), (1.25, 0.75));
    }
}
