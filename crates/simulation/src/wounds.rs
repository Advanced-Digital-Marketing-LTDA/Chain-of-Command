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

/// How long someone lies where a hit to the leg, a shell or a grenade has thrown him.
const STAYS_DOWN: u64 = steps_in(3);
/// How much of their nerve a wound takes at least.
const HURTS: f32 = 0.5;

/// Where a man is hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// The head or the chest.
    Vital,
    Arm,
    Leg,
}

/// What has hit someone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitBy {
    Bullet,
    /// Its splinters.
    Shell,
    Grenade,
    /// An enemy, hand to hand.
    Hand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wounds {
    /// How many times he has been hit.
    pub hits: u32,
    /// What hit him last.
    pub hit_by: Option<HitBy>,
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
            hit_by: self.hit_by,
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
    /// He has lost hand to hand.
    pub(crate) fn loses_hand_to_hand(&mut self) {
        self.wounds.hit_by = Some(HitBy::Hand);
        self.fallen = true;
    }

    /// A bullet or a splinter hits him there.
    pub(crate) fn is_hit(&mut self, part: Part, by: HitBy, random: &mut SeededRandom) {
        self.wounds.hit_by = Some(by);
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
        self.startled = self.startled.max(HURTS);
        if part == Part::Leg || by != HitBy::Bullet {
            self.down_for = STAYS_DOWN;
        }
    }

    /// Whether a hit has knocked him down, and he hasn't got up yet.
    pub fn is_down(&self) -> bool {
        self.down_for > 0
    }

    /// He falls with this chance, and is wounded with one that belongs to it.
    pub(crate) fn may_fall(&mut self, chance: f32, by: HitBy, random: &mut SeededRandom) {
        if chance <= 0.0 {
            return;
        }
        if random.chance(chance) {
            self.wounds.hit_by = Some(by);
            self.fallen = true;
        } else if random.chance((chance * FOR_EACH_WHO_FALLS).min(1.0)) {
            let part = if random.chance(0.5) {
                Part::Leg
            } else {
                Part::Arm
            };
            self.is_hit(part, by, random);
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
    use proptest::prelude::*;

    use super::*;
    use crate::neighbours::Stranger;
    use crate::{Role, Spot};

    const TRIES: u32 = 2_000;
    /// How far a share of that many tries can be from its chance, six times what is usual.
    const LUCK: f32 = 0.07;
    const SECOND: u64 = steps_in(1);

    fn man_at(role: Role, spot: Spot) -> Fighter {
        Fighter::new(role, spot, 0)
    }

    fn man() -> Fighter {
        man_at(Role::Finn(0), Spot::new(0.0, 0.0))
    }

    fn with(wounds: Wounds) -> Fighter {
        let mut man = man();
        man.wounds = wounds;
        man
    }

    fn wounds(hits: std::ops::RangeInclusive<u32>) -> impl Strategy<Value = Wounds> {
        let bandaged_at = prop::option::of(0..1_000_u64);
        (hits, any::<bool>(), any::<bool>(), bandaged_at).prop_map(
            |(hits, leg, arm, bandaged_at)| Wounds {
                hits,
                hit_by: None,
                leg,
                arm,
                bandaged_at,
            },
        )
    }

    fn hit_by() -> impl Strategy<Value = HitBy> {
        prop::sample::select(vec![
            HitBy::Bullet,
            HitBy::Shell,
            HitBy::Grenade,
            HitBy::Hand,
        ])
    }

    fn limb() -> impl Strategy<Value = Part> {
        prop::sample::select(vec![Part::Arm, Part::Leg])
    }

    proptest! {
        #[test]
        fn a_hit_to_a_limb_wounds_it_and_the_last_one_is_too_many(
            before in wounds(0..=TOO_MANY - 1), part in limb(), by in hit_by(), seed: u64,
        ) {
            let mut man = with(before);
            man.is_hit(part, by, &mut SeededRandom::new(seed));
            let expected = Wounds {
                hits: before.hits + 1,
                hit_by: Some(by),
                leg: before.leg || part == Part::Leg,
                arm: before.arm || part == Part::Arm,
                // Whoever is hit has to begin again.
                bandaged_at: None,
            };
            prop_assert_eq!(man.wounds, expected);
            prop_assert_eq!(man.fallen, expected.hits == TOO_MANY);
        }

        /// Until he has got up, he goes nowhere, lies and doesn't shoot. The player can go on at once after that.
        #[test]
        fn a_hit_to_the_leg_a_shell_or_a_grenade_knocks_a_man_down_for_a_while(
            part in limb(), by in hit_by(), by_hand: bool, goes_on in 0..2 * STAYS_DOWN, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = crate::aim::tests::alone();
            battle.next_wave_at = u64::MAX;
            let other = man_at(Role::Finn(0), Spot::new(20.0, -10.0));
            battle.fighters.push(other);
            battle.tasks[0] = crate::battle::Task::Attack(Spot::new(20.0, -90.0));
            let index = usize::from(!by_hand);
            battle.fighters[index].is_hit(part, by, random);
            let is_bad = part == Part::Leg || by != HitBy::Bullet;
            for now in 0..goes_on {
                battle.walk(Spot::new(0.0, -1.0));
                battle.step(now, random);
            }
            let is_down = is_bad && goes_on < STAYS_DOWN;
            let man = battle.fighters[index];
            prop_assert_eq!(man.is_down(), is_down);
            if is_down {
                prop_assert_eq!(man.spot.z, -10.0);
                prop_assert_eq!(battle.stance(&man), crate::Stance::Lies);
            } else if by_hand && goes_on > if is_bad { STAYS_DOWN + 1 } else { 1 } {
                prop_assert!(man.spot.z < -10.0);
            }
            if by_hand {
                let (eyes, shots) = (battle.player_eyes(), battle.shots.len());
                let looks = crate::Look { heading: 0.0, pitch: 0.0 };
                battle.player_fires(looks, goes_on, random);
                prop_assert_eq!(battle.shots.len() > shots, !is_down);
                battle.fighters[index].down_for = 0;
                prop_assert_eq!(battle.player_eyes() > eyes, is_down);
            }
        }

        #[test]
        fn a_hit_to_the_chest_usually_kills_and_is_one_to_the_arm_otherwise(
            before in wounds(0..=TOO_MANY - 1), by in hit_by(), seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut arm = with(before);
            arm.is_hit(Part::Arm, by, random);
            let mut killed = 0;
            for _ in 0..TRIES {
                let mut man = with(before);
                man.is_hit(Part::Vital, by, random);
                if man.wounds == (Wounds { hit_by: Some(by), ..before }) {
                    prop_assert!(man.fallen);
                    killed += 1;
                } else {
                    prop_assert_eq!(man, arm);
                }
            }
            let part = killed as f32 / TRIES as f32;
            prop_assert!((part - KILLS).abs() < LUCK, "{part}");
        }

        #[test]
        fn a_leg_slows_a_man_down_and_an_arm_spoils_his_aim_until_bandaged(wounds in wounds(0..=5)) {
            prop_assert_eq!(wounds.bleed(), wounds.leg || wounds.arm);
            for (is_hit, left) in [(wounds.leg, wounds.pace_left()), (wounds.arm, wounds.aim_left())] {
                prop_assert!(0.0 < left && left <= 1.0);
                prop_assert_eq!(left < 1.0, is_hit);
            }
            let shoots = with(wounds).shoots();
            prop_assert!((shoots - man().shoots() * wounds.aim_left()).abs() < 1e-5);

            let bandaged = wounds.bandaged();
            prop_assert_eq!(bandaged, Wounds { hits: wounds.hits, ..Wounds::default() });
        }

        #[test]
        fn men_fall_and_are_wounded_as_often_as_the_danger_says(
            chance in (1..=100_u8).prop_map(|it| f32::from(it) / 100.0), by in hit_by(), seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let [mut fell, mut legs, mut arms] = [0.0_f32; 3];
            for _ in 0..TRIES {
                let mut man = man();
                man.may_fall(chance, by, random);
                let is_hit = man.fallen || man.wounds.hits > 0;
                prop_assert_eq!(man.wounds.hit_by, is_hit.then_some(by));
                prop_assert!(!(man.fallen && man.wounds.bleed()) && man.wounds.hits <= 1);
                fell += f32::from(u8::from(man.fallen));
                legs += f32::from(u8::from(man.wounds.leg));
                arms += f32::from(u8::from(man.wounds.arm));
            }
            let part = |of: f32| of / TRIES as f32;
            prop_assert!((part(fell) - chance).abs() < LUCK, "{fell}");
            let wounded = (1.0 - chance) * chance * FOR_EACH_WHO_FALLS;
            prop_assert!((part(legs + arms) - wounded).abs() < LUCK / 1.5, "{legs} {arms}");
            prop_assert!((part(legs) - part(arms)).abs() < LUCK, "{legs} {arms}");
        }

        #[test]
        fn more_danger_never_saves_anyone(
            chance in 0.0..1.0_f32, more in 0.0..1.0_f32, wounds in wounds(0..=TOO_MANY - 1), seed: u64,
        ) {
            let after = |chance| {
                let mut man = with(wounds);
                man.may_fall(chance, HitBy::Shell, &mut SeededRandom::new(seed));
                man
            };
            prop_assert!(after(chance + more).fallen || !after(chance).fallen || after(chance).wounds != wounds);
            prop_assert!(after(1.0).fallen);
            prop_assert_eq!(after(-more), with(wounds));
            prop_assert_eq!(after(0.0), with(wounds));
        }
    }

    /// Someone near the one who bleeds.
    #[derive(Clone, Copy, Debug)]
    struct Other {
        is_soviet: bool,
        spot: Spot,
        fallen: bool,
        is_away: bool,
        /// Whether he belongs to another fight.
        is_stranger: bool,
    }

    fn other() -> impl Strategy<Value = Other> {
        // Quarters of a metre along one line, so that who stands exactly at the limit does.
        let quarters = 4 * IN_PEACE as i32;
        let metres = prop_oneof![
            4 => (1..=2 * quarters).boxed(),
            1 => Just(quarters).boxed(),
            1 => Just(quarters + 1).boxed(),
        ];
        let (fallen, is_away) = (prop::bool::weighted(0.2), prop::bool::weighted(0.2));
        (
            any::<bool>(),
            metres,
            0..4_u8,
            fallen,
            is_away,
            any::<bool>(),
        )
            .prop_map(|(is_soviet, quarters, way, fallen, is_away, is_stranger)| {
                let metres = quarters as f32 / 4.0;
                let spot = match way {
                    0 => Spot::new(metres, 0.0),
                    1 => Spot::new(-metres, 0.0),
                    2 => Spot::new(0.0, metres),
                    _ => Spot::new(0.0, -metres),
                };
                Other {
                    is_soviet,
                    spot,
                    fallen,
                    is_away,
                    is_stranger,
                }
            })
    }

    const PLAYER: usize = 0;
    const PATIENT: usize = 1;

    /// The player far away, someone who bleeds, and the others around him.
    fn scene(is_soviet: bool, wounds: Wounds, others: &[Other]) -> Battle {
        let role = |is_soviet| {
            if is_soviet {
                Role::Soviet(0)
            } else {
                Role::Finn(0)
            }
        };
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        let player = man_at(Role::Leader, Spot::new(10.0 * IN_PEACE, 0.0));
        let mut patient = man_at(role(is_soviet), Spot::new(0.0, 0.0));
        patient.wounds = wounds;
        battle.fighters = vec![player, patient];
        for it in others {
            if it.is_stranger {
                let stranger = Stranger::in_the_open(it.spot, it.is_soviet);
                battle.crossfire.strangers.push(stranger);
            } else {
                let mut man = man_at(role(it.is_soviet), it.spot);
                if it.is_away {
                    man.is_nobody();
                }
                man.fallen = it.fallen;
                battle.fighters.push(man);
            }
        }
        battle
    }

    fn bleeding() -> impl Strategy<Value = Wounds> {
        (1..TOO_MANY, limb()).prop_map(|(hits, part)| Wounds {
            hit_by: None,
            hits,
            leg: part == Part::Leg,
            arm: part == Part::Arm,
            bandaged_at: None,
        })
    }

    proptest! {
        #[test]
        fn men_bandage_themselves_once_no_enemy_is_near(
            is_soviet: bool, wounds in bleeding(), start in 0..10_000_u64,
            others in prop::collection::vec(other(), 0..5),
        ) {
            let is_near = |it: &Other| {
                let is_there = it.is_stranger || !it.fallen && !it.is_away;
                let metres = it.spot.distance(Spot::new(0.0, 0.0));
                is_there && it.is_soviet != is_soviet && metres <= IN_PEACE
            };
            let in_peace = !others.iter().any(is_near);
            let mut battle = scene(is_soviet, wounds, &others);
            for now in start..start + BANDAGING {
                battle.tend_the_wounded(now);
                prop_assert!(battle.fighters[PATIENT].wounds.bleed());
            }
            for now in start + BANDAGING..=start + BANDAGING + SECOND {
                battle.tend_the_wounded(now);
            }
            let after = battle.fighters[PATIENT].wounds;
            prop_assert_eq!(after, if in_peace { wounds.bandaged() } else { wounds });
        }

        #[test]
        fn a_bandage_takes_its_time_and_only_goes_on_while_he_stands_still(
            who in prop::sample::select(vec![PLAYER, PATIENT]), wounds in bleeding(),
            start in 0..10_000_u64, moves_after in prop::option::of(0..BANDAGING), metres in 0.1..5.0_f32,
        ) {
            // An enemy keeps the AI from beginning again by itself.
            let enemy = Other {
                is_soviet: true, spot: Spot::new(1.0, 0.0), fallen: false, is_away: false, is_stranger: true,
            };
            let mut battle = scene(false, wounds, &[enemy]);
            battle.fighters[PLAYER].wounds = wounds;
            battle.fighters[who].begins_to_bandage(start);
            for passed in 0..=BANDAGING {
                prop_assert!(battle.fighters[who].wounds.bleed());
                let man = &mut battle.fighters[who];
                man.was = man.spot;
                if moves_after == Some(passed) {
                    man.was.x += metres;
                }
                battle.tend_the_wounded(start + passed);
            }
            let expected = if moves_after.is_some() { wounds } else { wounds.bandaged() };
            prop_assert_eq!(battle.fighters[who].wounds, expected);
            let other = PLAYER + PATIENT - who;
            prop_assert_eq!(battle.fighters[other].wounds, wounds);
        }

        #[test]
        fn whoever_fell_or_is_away_is_not_bandaged(
            wounds in bleeding(), begun: bool, falls: bool, now in 0..100_u64,
        ) {
            let mut battle = scene(false, wounds, &[]);
            let man = &mut battle.fighters[PATIENT];
            if falls {
                man.fallen = true;
            } else {
                man.is_nobody();
                man.fallen = false;
            }
            man.wounds.bandaged_at = begun.then_some(0);
            let before = man.wounds;
            battle.tend_the_wounded(now * SECOND);
            prop_assert_eq!(battle.fighters[PATIENT].wounds, before);
        }

        #[test]
        fn the_player_bandages_only_when_they_say_so(
            wounds in wounds(0..=TOO_MANY - 1), falls: bool, start in 0..10_000_u64, later in 0..2 * BANDAGING,
        ) {
            let wounds = Wounds { bandaged_at: None, ..wounds };
            let mut battle = scene(false, Wounds::default(), &[]);
            battle.fighters[PLAYER].wounds = wounds;
            battle.fighters[PLAYER].fallen = falls;
            for now in start..start + SECOND {
                battle.tend_the_wounded(now);
                prop_assert_eq!(battle.bandaging_takes(now), None);
            }
            let now = start + SECOND;
            battle.player_bandages(now);
            let can = wounds.bleed() && !falls;
            prop_assert_eq!(battle.bandaging_takes(now), can.then_some(BANDAGING));
            // Asking again doesn't make it take longer.
            battle.player_bandages(now + later);
            let left = BANDAGING.saturating_sub(later);
            prop_assert_eq!(battle.bandaging_takes(now + later), can.then_some(left));
        }
    }
}
