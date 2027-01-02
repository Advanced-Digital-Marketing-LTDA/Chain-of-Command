//! How well a soldier fights on their own. Both sides choose from the same good and poor tactics: when to
//! open fire, whether to use cover, whether to change place after firing, and how to go for a tank.

use crate::battle::{Battle, FURTHEST_SHOT, Fighter, Spot};
use crate::ground::Cover;
use crate::skill::{FINNS_SHOOT, SOVIETS_SHOOT};
use crate::tank::{THROWS_WITHIN, Tank};
use crate::war::steps_in;

/// Below this a soldier's tactics are poor, and from this they are very good, where 1 is an average new one.
const POOR_BELOW: f32 = 0.95;
const VERY_GOOD_FROM: f32 = 1.25;
/// How far a poor soldier opens fire with a rifle, and how close a very good one waits for, of how far it
/// shoots.
const TOO_EARLY: f32 = 1.35;
const SURE: f32 = 0.7;
/// How far to each side of their place a very good soldier keeps changing, how long that takes, and how much
/// of the chance to hit them is left meanwhile.
const ASIDE: f32 = 1.5;
pub(crate) const MOVES_FOR: u64 = steps_in(3);
pub(crate) const HARD_TO_FIND: f32 = 0.6;
/// A tank's crew sees nothing this far around from where its gun points: the cosine of the angle.
const BLIND_FROM: f32 = -0.5;
/// How far behind and beside a tank a very good hunter goes before they come up behind it.
const PAST_ITS_SIDE: (f32, f32) = (6.0, 10.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SoldierTactics {
    Poor,
    Usual,
    VeryGood,
}

impl SoldierTactics {
    /// Those of someone this good at their trade, where 1 is average and new.
    pub(crate) fn of(craft: f32) -> Self {
        if craft < POOR_BELOW {
            Self::Poor
        } else if craft < VERY_GOOD_FROM {
            Self::Usual
        } else {
            Self::VeryGood
        }
    }

    /// How far away they open fire with a rifle, in metres.
    pub(crate) fn opens_fire_within(self) -> f32 {
        let of_its_reach = match self {
            Self::Poor => TOO_EARLY,
            Self::Usual => 1.0,
            Self::VeryGood => SURE,
        };
        FURTHEST_SHOT * of_its_reach
    }
}

impl Fighter {
    pub(crate) fn tactics(&self) -> SoldierTactics {
        let side = if self.role.is_soviet() {
            SOVIETS_SHOOT
        } else {
            FINNS_SHOOT
        };
        let skill = (self.skills.shooting / side + self.skills.fieldcraft) / 2.0;
        SoldierTactics::of(skill * self.skills.with(self.morale.experience()))
    }
}

impl Tank {
    /// Whether its crew can't see this place from where its gun points.
    pub(crate) fn is_blind_to(&self, spot: Spot) -> bool {
        (self.spot.heading_to(spot) - self.turret).cos() < BLIND_FROM
    }
}

impl Battle {
    /// Once a very good soldier has fired, they go a few steps to one side or the other, unless they are
    /// in a bunker.
    pub(crate) fn changes_place(&mut self, index: usize, now: u64) {
        let man = self.fighters[index];
        if man.tactics() != SoldierTactics::VeryGood
            || man.cover.is_some()
            || self.works.dug_in_at(man.spot) == Some(Cover::Bunker)
        {
            return;
        }
        let man = &mut self.fighters[index];
        man.aside = if man.aside > 0.0 { -ASIDE } else { ASIDE };
        man.moves_until = now + MOVES_FOR;
    }

    /// Where someone goes who is after this tank. A very good one goes past its side and comes up behind it.
    pub(crate) fn goes_after(&self, tank: usize, man: &Fighter) -> Spot {
        if man.tactics() != SoldierTactics::VeryGood {
            return self.beside(tank, man.spot);
        }
        let tank = &self.tanks[tank];
        let (sin, cos) = tank.turret.sin_cos();
        let at = |back: f32, side: f32| {
            Spot::new(
                tank.spot.x + sin * back + cos * side,
                tank.spot.z + cos * back - sin * side,
            )
        };
        if tank.is_blind_to(man.spot) {
            at(THROWS_WITHIN - 2.0, 0.0)
        } else {
            let side = (man.spot.x - tank.spot.x) * cos - (man.spot.z - tank.spot.z) * sin;
            at(PAST_ITS_SIDE.0, PAST_ITS_SIDE.1.copysign(side))
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Hole;
    use crate::battle::{FURTHEST_SHOT, PLATOON, Role};
    use crate::ground::{BARBED_WIRE, Works};
    use crate::morale::Morale;
    use crate::nerves::Nerves;
    use crate::skill::{FINNS_SHOOT, SOVIETS_SHOOT, Skills};
    use crate::{Land, Point, SeededRandom, Site};

    const SQUAD: usize = 1;
    const NUMBER: usize = 2;
    /// Out of the works, so that nothing but the man's own tactics protects him.
    const HERE: Spot = Spot { x: 0.0, z: -60.0 };

    /// A man whose tactics come from a craft of this much, where 1 is an average new one.
    fn has_craft(man: &mut Fighter, craft: f32) {
        let side = if man.role.is_soviet() {
            SOVIETS_SHOOT
        } else {
            FINNS_SHOOT
        };
        man.skills = Skills {
            shooting: side * craft,
            fieldcraft: craft,
            is_untrained: false,
        };
        man.morale = man.morale.with_experience(0.0);
    }

    fn crafts() -> impl Strategy<Value = f32> {
        0.6..1.6_f32
    }

    /// Well inside one grade or another.
    fn poor() -> impl Strategy<Value = f32> {
        0.6..0.9_f32
    }

    fn usual() -> impl Strategy<Value = f32> {
        1.0..1.2_f32
    }

    fn very_good() -> impl Strategy<Value = f32> {
        1.3..1.6_f32
    }

    /// A man of one side at `HERE` and a man of the other side this far to his front, with nobody else left.
    /// The other one never shoots back.
    fn duel(seed: u64, is_soviet: bool, craft: f32, metres: f32) -> (Battle, usize, usize) {
        let usual = Morale::usual(100, 1.0);
        let random = &mut SeededRandom::new(seed);
        let mut battle = Battle::in_the_sector(PLATOON, usual, Nerves::new(usual, 0), random);
        battle.wave_fighting = true;
        for man in &mut battle.fighters {
            man.fallen = true;
        }
        let finn = battle.men_of(SQUAD).nth(NUMBER).unwrap();
        battle.fighters[finn].fallen = false;
        battle.fighters.push(Fighter::new(Role::Soviet(0), HERE, 0));
        let soviet = battle.fighters.len() - 1;
        let (man, enemy) = if is_soviet {
            (soviet, finn)
        } else {
            (finn, soviet)
        };
        let ahead = if is_soviet { metres } else { -metres };
        for (index, spot) in [(man, HERE), (enemy, Spot::new(HERE.x, HERE.z + ahead))] {
            (battle.fighters[index].spot, battle.fighters[index].was) = (spot, spot);
            battle.fighters[index].ready_at = 0;
        }
        battle.fighters[enemy].ready_at = u64::MAX;
        has_craft(&mut battle.fighters[man], craft);
        (battle, man, enemy)
    }

    fn fires(mut battle: Battle, man: usize, seed: u64) -> bool {
        let from = battle.fighters[man].spot;
        battle.everyone_shoots(0, &mut SeededRandom::new(seed));
        battle.shots.iter().any(|shot| shot.from == from)
    }

    proptest! {
        #[test]
        fn a_better_soldier_never_has_poorer_tactics(
            first in crafts(),
            second in crafts(),
            experience in 0.0..1.0_f32,
            is_soviet in any::<bool>(),
        ) {
            let (mut battle, man, _) = duel(0, is_soviet, first.min(second), 50.0);
            let poorer = battle.fighters[man].tactics();
            has_craft(&mut battle.fighters[man], first.max(second));
            let better = battle.fighters[man].tactics();
            prop_assert!(poorer <= better);
            battle.fighters[man].morale = battle.fighters[man].morale.with_experience(experience);
            prop_assert!(better <= battle.fighters[man].tactics());
        }

        #[test]
        fn a_poor_soldier_opens_fire_before_a_shot_can_hit(
            seed in any::<u64>(),
            is_soviet in any::<bool>(),
            poor in poor(),
            better in usual(),
            metres in FURTHEST_SHOT + 2.0..FURTHEST_SHOT * 1.3,
        ) {
            let (battle, man, _) = duel(seed, is_soviet, poor, metres);
            prop_assert!(fires(battle, man, seed));
            let (battle, man, _) = duel(seed, is_soviet, better, metres);
            prop_assert!(!fires(battle, man, seed));
        }

        #[test]
        fn only_a_very_good_soldier_waits_for_a_sure_shot(
            seed in any::<u64>(),
            is_soviet in any::<bool>(),
            usual in usual(),
            very_good in very_good(),
            far in FURTHEST_SHOT * 0.75..FURTHEST_SHOT - 1.0,
            near in 5.0..FURTHEST_SHOT * 0.65,
        ) {
            for (craft, metres, shoots) in [
                (usual, far, true),
                (very_good, far, false),
                (usual, near, true),
                (very_good, near, true),
            ] {
                let (battle, man, _) = duel(seed, is_soviet, craft, metres);
                prop_assert_eq!(fires(battle, man, seed), shoots, "{} {}", craft, metres);
            }
        }

        #[test]
        fn nobody_shoots_past_an_enemy_at_a_runaway(
            seed in any::<u64>(),
            craft in prop_oneof![poor(), usual(), very_good()],
            enemy_at in 5.0..FURTHEST_SHOT - 1.0,
            runaway_at in 25.0..FURTHEST_SHOT - 1.0,
        ) {
            prop_assume!((enemy_at - runaway_at).abs() > 1.0);
            let (mut battle, man, _) = duel(seed, false, craft, enemy_at);
            let runaway = battle.men_of(SQUAD).last().unwrap();
            let behind = Spot::new(HERE.x, HERE.z + runaway_at);
            battle.fighters[runaway].fallen = false;
            battle.fighters[runaway].by_hand = true;
            battle.fighters[runaway].halted_at = Some(0);
            (battle.fighters[runaway].spot, battle.fighters[runaway].was) = (behind, behind);
            battle.serves = Some(SQUAD);
            let later = 10 * crate::deserters::TIME_TO_TURN_BACK;
            battle.everyone_shoots(later, &mut SeededRandom::new(seed));
            let back = battle.shots.iter().any(|shot| shot.from == battle.fighters[man].spot && shot.to.z > HERE.z);
            prop_assert_eq!(back, runaway_at < enemy_at);
        }

        #[test]
        fn only_a_very_good_soldier_changes_place_after_firing_and_is_harder_to_hit_meanwhile(
            seed in any::<u64>(),
            (changes, craft) in prop_oneof![
                (Just(false), poor()),
                (Just(false), usual()),
                (Just(true), very_good()),
            ],
            metres in 5.0..FURTHEST_SHOT * 0.65,
        ) {
            let (mut battle, man, enemy) = duel(seed, false, craft, metres);
            let post = battle.post_of(SQUAD, NUMBER);
            (battle.fighters[man].spot, battle.fighters[man].was) = (post, post);
            let ahead = Spot::new(post.x, post.z - metres);
            (battle.fighters[enemy].spot, battle.fighters[enemy].was) = (ahead, ahead);
            let exposed = |battle: &Battle, now| battle.exposed(&battle.fighters[man], now);
            let before = exposed(&battle, 1);
            battle.everyone_shoots(0, &mut SeededRandom::new(seed));
            for now in 1..=MOVES_FOR {
                battle.move_everyone(now);
            }
            prop_assert_eq!(battle.fighters[man].spot != post, changes);
            prop_assert_eq!(exposed(&battle, 1) < before, changes);
            prop_assert_eq!(exposed(&battle, MOVES_FOR + 1), before);
        }

        #[test]
        fn only_a_poor_soldier_stays_in_the_open_at_the_wire(
            seed in any::<u64>(),
            (poor, craft) in prop_oneof![
                (Just(true), poor()),
                (Just(false), usual()),
                (Just(false), very_good()),
            ],
            x in -20.0..20.0_f32,
        ) {
            let (mut battle, man, _) = duel(seed, true, craft, 50.0);
            let at_the_wire = Spot::new(x, *BARBED_WIRE.start() - 1.0);
            (battle.fighters[man].spot, battle.fighters[man].was) = (at_the_wire, at_the_wire);
            // On his way into the trench, past it.
            battle.fighters[man].goal = Spot::new(x, 100.0);
            prop_assert_eq!(battle.lies_down(&battle.fighters[man]), !poor);
        }

        #[test]
        fn only_a_poor_soldier_runs_past_a_shell_hole(
            seed in any::<u64>(),
            poor in poor(),
            better in prop_oneof![usual(), very_good()],
            x in -30.0..30.0_f32,
            aside in 2.0..2.8_f32,
            side in prop_oneof![Just(-1.0), Just(1.0_f32)],
        ) {
            let from = Spot::new(x, -200.0);
            let goes_to = |craft, hole: Option<Spot>| {
                let (mut battle, man, _) = duel(seed, true, craft, 50.0);
                let land = Land::summa();
                // Open ground, so that only the hole can draw him.
                let line = Point {
                    east: -2800.0,
                    north: -2800.0,
                };
                battle.works = Works::on(Site::in_the_country(land, line, 0.0));
                if let Some(hole) = hole {
                    let site = battle.works.site().unwrap();
                    let hole = Hole { at: site.point(hole), radius: 1.0 };
                    battle.holes = [hole].into_iter().collect();
                }
                let mut fighter = battle.fighters[man];
                (fighter.spot, fighter.picks_at) = (from, 0);
                battle.finds_a_way(&mut fighter, Spot::new(x, 0.0), 1.0, 0).0
            };
            let open = goes_to(poor, None);
            let hole = Spot::new(open.x + aside * side, open.z);
            prop_assert_eq!(goes_to(poor, Some(hole)), open);
            let went = goes_to(better, Some(hole));
            prop_assert!(went.distance(hole) < 1.0, "{open:?} {hole:?} {went:?}");
        }

        #[test]
        fn a_very_good_hunter_comes_at_a_tank_from_its_blind_side(
            seed in any::<u64>(),
            (goes_around, craft) in prop_oneof![(Just(false), usual()), (Just(true), very_good())],
            turret in 0.0..std::f32::consts::TAU,
            from in 0.0..std::f32::consts::TAU,
            metres in 15.0..40.0_f32,
        ) {
            let (mut battle, man, _) = duel(seed, false, craft, 50.0);
            let at = Spot::new(0.0, -100.0);
            let mut tank = Tank::new(0.0, 0);
            (tank.spot, tank.turret) = (at, turret);
            battle.tanks = vec![tank];
            let start = Spot::new(at.x + metres * from.sin(), at.z + metres * from.cos());
            (battle.fighters[man].spot, battle.fighters[man].was) = (start, start);
            battle.fighters[man].hunts = Some(0);
            for now in 1..=crate::war::steps_in(60) {
                battle.move_everyone(now);
            }
            let there = battle.fighters[man].spot;
            prop_assert!(there.distance(at) <= THROWS_WITHIN);
            if goes_around {
                prop_assert!(tank.is_blind_to(there));
            } else {
                prop_assert!((at.heading_to(there) - at.heading_to(start)).cos() > 0.99);
            }
        }

        #[test]
        fn a_tank_does_not_see_a_hunter_on_its_blind_side(
            seed in any::<u64>(),
            turret in 0.0..std::f32::consts::TAU,
            from in 0.0..std::f32::consts::TAU,
            metres in 12.0..24.0_f32,
        ) {
            let (mut battle, man, _) = duel(seed, false, 1.0, 50.0);
            let at = Spot::new(0.0, -100.0);
            let mut tank = Tank::new(0.0, 0);
            (tank.spot, tank.turret) = (at, turret);
            let there = Spot::new(at.x + metres * from.sin(), at.z + metres * from.cos());
            (battle.fighters[man].spot, battle.fighters[man].was) = (there, there);
            prop_assert_eq!(battle.seen_from(&tank, 100.0), Some(man));
            battle.fighters[man].hunts = Some(0);
            let behind = (from - turret).cos() > 0.55;
            prop_assume!(behind || (from - turret).cos() < 0.45);
            prop_assert_eq!(battle.seen_from(&tank, 100.0).is_none(), behind);
        }

        #[test]
        fn a_very_good_hunter_goes_round_a_tank_on_the_side_where_he_is(
            seed in any::<u64>(),
            turret in -3.0..3.0_f32,
            (x, z) in (-60.0..60.0_f32, -60.0..60.0_f32),
        ) {
            let (mut battle, man, _) = duel(seed, false, VERY_GOOD_FROM * 1.2, 50.0);
            let mut tank = Tank::new(x, 0);
            (tank.spot, tank.turret) = (Spot::new(x, z), turret);
            let hunter = battle.fighters[man];
            prop_assume!(!tank.is_blind_to(hunter.spot));
            let side = |spot: Spot| (tank.spot.heading_to(spot) - turret).sin();
            prop_assume!(side(hunter.spot).abs() > 0.01);
            battle.tanks = vec![tank];
            let goal = battle.goes_after(0, &hunter);
            prop_assert!(side(goal) * side(hunter.spot) > 0.0);
        }
    }
}
