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
    /// Filipp Gorelenko, whose 50th Rifle Corps attacked Summa. He had fought in two wars and led a
    /// division for two years, but a corps only since August 1939, and its tanks, guns and infantry
    /// hardly worked together.
    pub const SOVIETS_AT_SUMMA: Self = Self(0.4);
    /// Selim Isakson, who held Summa with the 5th Division. He had led regiments and districts since
    /// 1926 and taught other commanders, and his men knew the ground.
    pub const FINNS_AT_SUMMA: Self = Self(0.7);
    /// Whoever takes over from a general who was removed.
    pub const OF_A_REPLACEMENT: Self = Self(0.4);
    /// Finnish Platoon Leaders were reservists who had trained in these woods in winter.
    pub const FINNISH_PLATOONS: Self = Self(0.6);
    /// Many Soviet officers had been given their command only after the purges, and were told to keep
    /// to the plan.
    pub const SOVIET_GROUPS: Self = Self(0.3);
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
    use super::*;

    #[test]
    fn a_better_commander_uses_good_tactics_more_often() {
        let random = &mut SeededRandom::new(1);
        for skill in [0.0, 0.3, 0.8, 1.0] {
            let mut used = [0; 11];
            for _ in 0..1_000 {
                let theirs = Mastery(skill).soviet_tactics(random);
                let ours = Mastery(skill).finnish_tactics(random);
                let all = [
                    theirs.keeps_tanks_with_infantry,
                    theirs.masses,
                    theirs.prepares_every_attack,
                    theirs.feints,
                    theirs.renews_with_full_groups,
                    ours.defends_in_depth,
                    ours.saves_shells,
                    ours.guards_supplies,
                    ours.sends_the_nearest,
                    ours.strikes_back_at_night,
                    ours.raids_at_night,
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
    fn better_led_and_more_experienced_platoons_use_good_tactics_more_often() {
        let random = &mut SeededRandom::new(2);
        for (skill, experience, chance) in [
            (0.0, 0.0, 0.0),
            (0.3, 0.0, 0.3),
            (0.3, 1.0, 0.6),
            (0.9, 1.0, 1.0),
        ] {
            let mut used = [0; 7];
            for _ in 0..1_000 {
                let ours = Mastery(skill).finnish_drill(experience, random);
                let theirs = Mastery(skill).soviet_drill(experience, random);
                let all = [
                    ours.holds_fire,
                    ours.lets_tanks_pass,
                    ours.goes_around,
                    ours.strikes_back,
                    theirs.rushes,
                    theirs.follows_the_barrage,
                    theirs.blows_up_bunkers,
                ];
                for (used, uses) in used.iter_mut().zip(all) {
                    *used += usize::from(uses);
                }
            }
            for used in used {
                assert!((used as f32 / 1_000.0 - chance).abs() < 0.06, "{used}");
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
