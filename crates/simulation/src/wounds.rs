//! Hits that don't kill, and what they do to a man until he is bandaged.

use serde::{Deserialize, Serialize};

use crate::battle::Battle;
use crate::war::steps_in;
use crate::{Fighter, SeededRandom};

/// How long someone needs for a bandage, and stands still for it.
const BANDAGING: u64 = steps_in(10);
/// Health doesn't come back, so this many hits are too many for anyone.
const TOO_MANY: u32 = 3;
/// How much of their pace and of their aim is left with a leg or an arm that bleeds.
const LIMPS: f32 = 0.5;
const SHAKES: f32 = 0.6;
/// For each man who is hit so badly that he is out of the fight, so many are only wounded.
const FOR_EACH_WHO_FALLS: f32 = 0.5;
/// How often a hit to the head or chest kills.
const KILLS: f32 = 0.85;
/// The AI bandages itself when no enemy is this close.
const IN_PEACE: f32 = 60.0;

/// Where a man is hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// The head or the chest.
    Vital,
    Arm,
    Leg,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wounds {
    /// How many times he has been hit.
    pub hits: u32,
    /// Whether these still bleed.
    pub leg: bool,
    pub arm: bool,
    /// When his bandage is done, if he is busy with one.
    pub(crate) bandaged_at: Option<u64>,
}

impl Wounds {
    pub fn bleed(&self) -> bool {
        self.leg || self.arm
    }

    /// The same man with his bandages on.
    pub(crate) fn bandaged(self) -> Self {
        Self {
            hits: self.hits,
            ..Self::default()
        }
    }

    pub(crate) fn pace_left(&self) -> f32 {
        if self.leg { LIMPS } else { 1.0 }
    }

    pub(crate) fn aim_left(&self) -> f32 {
        if self.arm { SHAKES } else { 1.0 }
    }
}

impl Fighter {
    /// A bullet or a splinter hits him there.
    pub(crate) fn is_hit(&mut self, part: Part, random: &mut SeededRandom) {
        let part = match part {
            Part::Vital if random.chance(KILLS) => {
                self.fallen = true;
                return;
            }
            Part::Vital => Part::Arm,
            limb => limb,
        };
        self.wounds.hits += 1;
        self.wounds.leg |= part == Part::Leg;
        self.wounds.arm |= part == Part::Arm;
        self.wounds.bandaged_at = None;
        self.fallen = self.wounds.hits >= TOO_MANY;
    }

    /// He falls with this chance, and is wounded with one that belongs to it.
    pub(crate) fn may_fall(&mut self, chance: f32, random: &mut SeededRandom) {
        if chance <= 0.0 {
            return;
        }
        if random.chance(chance) {
            self.fallen = true;
        } else if random.chance((chance * FOR_EACH_WHO_FALLS).min(1.0)) {
            let part = if random.chance(0.5) {
                Part::Leg
            } else {
                Part::Arm
            };
            self.is_hit(part, random);
        }
    }

    pub(crate) fn begins_to_bandage(&mut self, now: u64) {
        if self.wounds.bleed() && self.wounds.bandaged_at.is_none() && !self.fallen {
            self.wounds.bandaged_at = Some(now + BANDAGING);
        }
    }
}

impl Battle {
    /// The player bandages themselves.
    pub(crate) fn player_bandages(&mut self, now: u64) {
        let player = self.player_index();
        self.fighters[player].begins_to_bandage(now);
    }

    /// How many steps the player's bandage still takes, if they are busy with one.
    pub fn bandaging_takes(&self, now: u64) -> Option<u64> {
        let done = self.player().wounds.bandaged_at?;
        Some(done.saturating_sub(now))
    }

    /// Bandages go on while a man stands still, and the AI begins one as soon as it is left in peace.
    pub(crate) fn tend_the_wounded(&mut self, now: u64) {
        let player = self.player_index();
        for index in 0..self.fighters.len() {
            let man = self.fighters[index];
            if man.fallen || !man.wounds.bleed() || !man.is_here() {
                continue;
            }
            let wounds = &mut self.fighters[index].wounds;
            if man.spot != man.was {
                wounds.bandaged_at = None;
            } else if wounds.bandaged_at.is_some_and(|done| now >= done) {
                *wounds = wounds.bandaged();
            } else if index != player && now.is_multiple_of(steps_in(1)) && self.is_in_peace(&man) {
                self.fighters[index].begins_to_bandage(now);
            }
        }
    }

    fn is_in_peace(&self, man: &Fighter) -> bool {
        let is_enemy = |other: &Fighter| {
            !other.fallen && other.is_here() && other.role.is_soviet() != man.role.is_soviet()
        };
        let nearest = self.nearest_of(man.spot, is_enemy);
        let mut strangers = self.crossfire.strangers.iter();
        nearest.is_none_or(|enemy| self.fighters[enemy].spot.distance(man.spot) > IN_PEACE)
            && !strangers.any(|it| {
                it.is_soviet != man.role.is_soviet() && it.spot.distance(man.spot) <= IN_PEACE
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Role, Spot};

    fn man() -> Fighter {
        Fighter::new(Role::Finn(0), Spot::new(0.0, 0.0), 0)
    }

    #[test]
    fn a_hit_to_the_chest_usually_kills_and_one_to_a_limb_never_does() {
        let random = &mut SeededRandom::new(1);
        for (part, killed) in [
            (Part::Vital, 800..900),
            (Part::Arm, 0..1),
            (Part::Leg, 0..1),
        ] {
            let hit = (0..1_000).filter(|_| {
                let mut man = man();
                man.is_hit(part, random);
                assert!(man.fallen || man.wounds.hits == 1 && man.wounds.bleed());
                man.fallen
            });
            assert!(killed.contains(&hit.count()), "{part:?}");
        }
    }

    #[test]
    fn a_leg_slows_a_man_down_and_an_arm_spoils_his_aim() {
        let random = &mut SeededRandom::new(1);
        let (mut limps, mut shakes) = (man(), man());
        limps.is_hit(Part::Leg, random);
        shakes.is_hit(Part::Arm, random);
        assert_eq!(
            (limps.wounds.pace_left(), limps.wounds.aim_left()),
            (0.5, 1.0)
        );
        assert_eq!(
            (shakes.wounds.pace_left(), shakes.wounds.aim_left()),
            (1.0, 0.6)
        );
        assert!((shakes.shoots() / limps.shoots() - 0.6).abs() < 1e-5);
    }

    #[test]
    fn a_third_wound_is_too_many_even_with_bandages() {
        let random = &mut SeededRandom::new(1);
        let mut man = man();
        for hit in 1..=3 {
            assert!(!man.fallen);
            man.is_hit(Part::Leg, random);
            assert_eq!(man.wounds.hits, hit);
        }
        assert!(man.fallen);
    }

    #[test]
    fn half_as_many_are_wounded_as_fall() {
        let random = &mut SeededRandom::new(1);
        let (mut fell, mut wounded) = (0, 0);
        for _ in 0..20_000 {
            let mut man = man();
            man.may_fall(0.1, random);
            fell += u32::from(man.fallen);
            wounded += man.wounds.hits;
        }
        assert!((1_850..2_150).contains(&fell), "{fell}");
        assert!((800..1_000).contains(&wounded), "{wounded}");
        let mut lucky = man();
        lucky.may_fall(0.0, random);
        assert_eq!(lucky, man());
    }

    /// The player, one of their men and a Soviet this far from them, who all bleed.
    fn wounded(metres: f32) -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.truncate(2);
        let (player, man) = (Spot::new(0.0, 0.0), Spot::new(3.0, 0.0));
        battle.fighters[0] = Fighter::new(Role::Leader, player, 0);
        battle.fighters[1] = Fighter::new(Role::Finn(0), man, 0);
        let soviet = Fighter::new(Role::Soviet(0), Spot::new(3.0, -metres), 0);
        battle.fighters.push(soviet);
        for man in &mut battle.fighters {
            man.is_hit(Part::Leg, &mut SeededRandom::new(1));
        }
        battle
    }

    fn who_bleeds(battle: &Battle) -> Vec<bool> {
        battle.fighters.iter().map(|it| it.wounds.bleed()).collect()
    }

    #[test]
    fn men_bandage_themselves_in_ten_seconds_once_no_enemy_is_near() {
        for (metres, bleeds) in [(59.0, true), (61.0, false)] {
            let mut battle = wounded(metres);
            for now in 0..BANDAGING {
                battle.tend_the_wounded(now);
                assert_eq!(who_bleeds(&battle), [true; 3]);
            }
            battle.tend_the_wounded(BANDAGING);
            assert_eq!(who_bleeds(&battle), [true, bleeds, bleeds]);
            assert_eq!(battle.fighters[1].wounds.hits, 1);
        }
    }

    #[test]
    fn the_player_bandages_when_they_say_so_and_has_to_stand_still() {
        let mut battle = wounded(10.0);
        battle.player_bandages(0);
        assert_eq!(battle.bandaging_takes(5), Some(BANDAGING - 5));
        // Asking again doesn't make it take longer.
        battle.player_bandages(5);
        assert_eq!(battle.bandaging_takes(5), Some(BANDAGING - 5));
        battle.fighters[0].was.x += 1.0;
        battle.tend_the_wounded(6);
        assert_eq!(battle.bandaging_takes(6), None);
        battle.fighters[0].was = battle.fighters[0].spot;
        battle.player_bandages(7);
        for now in 7..=7 + BANDAGING {
            battle.tend_the_wounded(now);
        }
        assert_eq!(who_bleeds(&battle), [false, true, true]);
        battle.player_bandages(500);
        assert_eq!(battle.bandaging_takes(500), None);
    }
}
