//! What the player's rifle hits in first person: whatever is in the way first.

use crate::SeededRandom;
use crate::battle::{Battle, Shot, Spot, Weapon};
use crate::bullet::Line;
use crate::footwork::Stance;
use crate::tank::THROWS_WITHIN;
use serde::{Deserialize, Serialize};

/// Where the player's eyes are above the ground, in metres.
const STANDS: f32 = 1.6;
const CROUCHES: f32 = 1.0;
const LIES: f32 = 0.35;
/// How far the barrel of someone average sways on their feet, in radians, and what crouching, resting it on
/// something, moving, having no breath left and not using the sights do to that.
const SWAYS: f32 = 0.008;
const STEADIER: f32 = 0.6;
const STEADIEST: f32 = 0.4;
const RESTED: f32 = 0.3;
const ON_THE_MOVE: f32 = 3.0;
const WINDED: f32 = 2.0;
const FROM_THE_HIP: f32 = 2.0;
/// How far off a bullet is at most from where the barrel points, in radians. No rifle is exact.
const SPREAD: f32 = 0.0005;
/// How close a trunk has to be to rest a weapon on it, in metres.
const TRUNK_WITHIN: f32 = 1.2;
/// How much of a kick is left for someone who crouches or lies, and with the weapon on something.
const KICKS_LESS: f32 = 0.8;
const KICKS_LYING: f32 = 0.65;
const KICKS_LEAST: f32 = 0.55;
/// A charge can be thrown at a tank this far from where the player looks, in radians.
const AHEAD: f32 = 0.5;

/// Where someone looks or their barrel points, in radians to the left of -z and up from the level.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub heading: f32,
    pub pitch: f32,
}

/// How the player holds their weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hold {
    pub sights: bool,
    /// Whether it lies on something. That only helps where there is something.
    pub rests: bool,
}

impl Battle {
    /// How high the player's eyes are above the snow.
    pub fn player_eyes(&self) -> f32 {
        let above = match () {
            () if self.player().is_down() || self.lies() => LIES,
            () if self.crouches() => CROUCHES,
            () => STANDS,
        };
        // Whoever climbs out gets higher on the way.
        let floor = self.floor(self.player().spot) * (1.0 - self.climbed());
        above + floor + self.jumps_by()
    }

    /// The player fires where their barrel points, or throws a charge at a tank there that is close enough. The bullet
    /// flies from now on.
    pub(crate) fn player_fires(&mut self, look: Look, now: u64, random: &mut SeededRandom) {
        let Look { heading, pitch } = look;
        let index = self.player_index();
        let player = self.fighters[index];
        if player.fallen || player.is_down() || player.ready_at > now {
            return;
        }
        self.fighters[index].heading = heading;
        if let Some(tank) = self.tank_to_throw_at(index, heading, now) {
            self.throw(index, tank, now, random);
            return;
        }
        if player.rounds_left(now) == 0 {
            return;
        }
        self.fires(index, now, None);
        let ways = (
            heading + random.between(-SPREAD, SPREAD),
            pitch + random.between(-SPREAD, SPREAD),
        );
        let from = self.leans_to(heading);
        let eye = self.height_of(player.spot) + self.player_eyes();
        let sight = player.kit.sight as f32;
        let line = Line::new(from, eye, ways, player.kit.arm.load()).raised_for(sight);
        let there = line.at(sight);
        self.shots.push(Shot {
            from,
            to: there,
            weapon: Weapon::Rifle,
            at: now,
            ends_above: (line.height(sight) - self.height_of(there)).max(0.0),
            by_hand: false,
        });
        let by = self.players_muzzle().by;
        self.flies_along(line, by, now);
    }

    /// The player sets the rear sight of their weapon a notch further, or back.
    pub(crate) fn player_sets_the_sight(&mut self, further: bool) {
        let index = self.player_index();
        self.fighters[index].kit.sets_the_sight(further);
    }

    /// The tank ahead that this man can throw a charge at.
    fn tank_to_throw_at(&self, index: usize, heading: f32, now: u64) -> Option<usize> {
        let from = self.fighters[index].spot;
        let is_ahead = |spot: Spot| {
            let off = Spot::new(0.0, 0.0).heading_to(Spot::new(spot.x - from.x, spot.z - from.z))
                - heading;
            off.cos() >= AHEAD.cos() && spot.distance(from) <= THROWS_WITHIN
        };
        let mut tanks = 0..self.tanks.len();
        tanks.find(|it| is_ahead(self.tanks[*it].spot) && self.can_throw(index, *it, now))
    }

    /// Whether the player has something to rest their weapon on: the edge of a trench, the loophole of a
    /// bunker or a trunk. Nobody does that on the move.
    pub fn can_rest(&self) -> bool {
        let player = self.player();
        player.spot == player.was
            && (self.works.is_dug_in(player.spot) || self.is_by_a_trunk(player.spot, TRUNK_WITHIN))
    }

    fn is_rested(&self, hold: Hold) -> bool {
        hold.rests && self.can_rest()
    }

    /// How far the player's barrel sways to any side, in radians. Better shots with steady nerves hold it
    /// closer to where they aim.
    pub fn sways(&self, hold: Hold) -> f32 {
        let player = self.player();
        let stance = match self.players_stance() {
            Stance::Lies => STEADIEST,
            Stance::Kneels => STEADIER,
            Stance::Up => 1.0,
        };
        let rests = if self.is_rested(hold) { RESTED } else { 1.0 };
        let moves = if player.spot == player.was {
            1.0
        } else {
            ON_THE_MOVE
        };
        let winded = 1.0 + (WINDED - 1.0) * (1.0 - player.breath);
        let aims = if hold.sights { 1.0 } else { FROM_THE_HIP };
        SWAYS * stance * rests * moves * winded * aims
            / (player.shoots() * player.morale.steadiness())
    }

    /// How much of a kick the player's stance lets through.
    pub fn lets_a_kick_through(&self, hold: Hold) -> f32 {
        if self.is_rested(hold) {
            KICKS_LEAST
        } else {
            match self.players_stance() {
                Stance::Lies => KICKS_LYING,
                Stance::Kneels => KICKS_LESS,
                Stance::Up => 1.0,
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::arms::Kit;
    use crate::battle::Role;
    use crate::skill::Skills;
    use crate::tank::Tank;
    use crate::war::steps_in;
    use crate::{Arm, Fighter};

    /// The player alone in the open, looking towards -z.
    pub(crate) fn alone() -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.truncate(1);
        let player = &mut battle.fighters[0];
        (player.spot, player.was) = (Spot::new(0.0, -10.0), Spot::new(0.0, -10.0));
        battle
    }

    pub(crate) fn any_arm() -> impl Strategy<Value = Arm> {
        prop::sample::select(vec![
            Arm::M27,
            Arm::Mosin,
            Arm::Svt38,
            Arm::Suomi,
            Arm::LahtiSaloranta,
            Arm::Degtyarev,
        ])
    }

    /// Two places by `z`, one in the trench and one in front of it with nothing around.
    const IN_THE_TRENCH: f32 = 29.0;
    const OUT_OF_IT: f32 = -10.0;

    fn looks(heading: f32, pitch: f32) -> Look {
        Look { heading, pitch }
    }

    proptest! {
        #[test]
        fn whatever_steadies_the_player_makes_their_barrel_sway_less(
            shooting in 0.5..1.5_f32,
            better in 1.05..1.5_f32,
            breath in 0.0..0.9_f32,
            (crouches, runs, sights, rests) in any::<(bool, bool, bool, bool)>(),
            in_a_trench in any::<bool>(),
        ) {
            let sways = |shooting: f32, breath: f32, crouches: bool, runs: bool, hold: Hold| {
                let mut battle = alone();
                battle.crouch(crouches);
                let player = &mut battle.fighters[0];
                player.spot.z = if in_a_trench { IN_THE_TRENCH } else { OUT_OF_IT };
                player.skills = Skills { shooting, ..Skills::AVERAGE };
                player.breath = breath;
                player.was = player.spot;
                player.was.x += if runs { 0.1 } else { 0.0 };
                battle.sways(hold)
            };
            let hold = Hold { sights, rests };
            let usual = sways(shooting, breath, crouches, runs, hold);
            prop_assert!(usual > 0.0);
            prop_assert!(sways(shooting * better, breath, crouches, runs, hold) < usual);
            prop_assert!(sways(shooting, 1.0, crouches, runs, hold) < usual);
            prop_assert!(sways(shooting, breath, true, runs, hold) < sways(shooting, breath, false, runs, hold));
            prop_assert!(sways(shooting, breath, crouches, false, hold) < sways(shooting, breath, crouches, true, hold));
            let with = |sights: bool, rests: bool| sways(shooting, breath, crouches, runs, Hold { sights, rests });
            prop_assert!(with(true, rests) < with(false, rests));
            // Resting it helps where there is something to rest it on, and nobody rests it on the run.
            prop_assert_eq!(with(sights, true) < with(sights, false), in_a_trench && !runs);
        }

        #[test]
        fn a_steadier_stance_lets_less_of_a_kick_through(in_a_trench in any::<bool>()) {
            let kicks = |crouches: bool, rests: bool| {
                let mut battle = alone();
                battle.crouch(crouches);
                let player = &mut battle.fighters[0];
                player.spot.z = if in_a_trench { IN_THE_TRENCH } else { OUT_OF_IT };
                player.was = player.spot;
                battle.lets_a_kick_through(Hold { sights: true, rests })
            };
            prop_assert!(kicks(true, false) < kicks(false, false));
            for crouches in [false, true] {
                prop_assert_eq!(kicks(crouches, true) < kicks(crouches, false), in_a_trench);
                prop_assert!(kicks(crouches, true) > 0.0);
            }
        }

        #[test]
        fn each_pull_of_the_trigger_sends_one_round_where_the_player_looks(
            seed in any::<u64>(),
            arm in any_arm(),
            heading in -3.0..3.0_f32,
            pulls in 1..60_usize,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = alone();
            battle.fighters[0].kit = Kit::with(arm);
            let had = battle.player().rounds_left(0) + battle.player().kit.spare();
            let mut fired = 0;
            for now in (0..).take(pulls) {
                let was_ready = !battle.is_reloading(now) && battle.player().rounds_left(now) > 0;
                battle.player_fires(looks(heading, 0.0), now, random);
                fired += u32::from(was_ready);
                prop_assert_eq!(battle.shots.len() as u32, fired);
                prop_assert_eq!(battle.is_reloading(now), battle.player().ready_at > now);
            }
            // What is being pushed in counts too.
            let ready = battle.player().ready_at;
            let left = battle.player().rounds_left(ready) + battle.player().kit.spare();
            prop_assert_eq!(had - left, fired);
            for shot in &battle.shots {
                let off = shot.from.heading_to(shot.to) - heading;
                prop_assert!(off.sin().abs() <= SPREAD + 0.001);
                prop_assert!(off.cos() > 0.0);
            }
        }

        #[test]
        fn a_charge_goes_to_a_tank_only_if_it_is_close_and_ahead(
            metres in 1.0..12.0_f32,
            off in -3.1..3.1_f32,
        ) {
            prop_assume!((metres - THROWS_WITHIN).abs() > 0.01 && (off.abs() - AHEAD).abs() > 0.01);
            let mut battle = alone();
            battle.tanks.push(Tank::that_stays(Spot::new(0.0, -10.0 - metres), 0));
            let before = battle.player().charges;
            battle.player_fires(looks(off, 0.0), 1, &mut SeededRandom::new(1));
            let is_thrown = metres < THROWS_WITHIN && off.abs() < AHEAD;
            prop_assert_eq!(before - battle.player().charges, u32::from(is_thrown));
            prop_assert_eq!(battle.bullets_in_the_air(), usize::from(!is_thrown));
        }

        #[test]
        fn crouching_hides_the_player_until_they_fire(seconds in 11..100_u64, fires in any::<bool>()) {
            let random = &mut SeededRandom::new(1);
            let mut battle = alone();
            let high = battle.player_eyes();
            battle.crouch(true);
            prop_assert!(battle.player_eyes() < high);
            let now = steps_in(seconds);
            battle.step(now, random);
            prop_assert!(battle.keeps_down(battle.player()));
            if fires {
                battle.player_fires(looks(0.0, 0.0), now, random);
            }
            battle.step(now + 1, random);
            prop_assert_eq!(battle.keeps_down(battle.player()), !fires);
        }

        #[test]
        fn the_sight_goes_up_and_down_by_notches_as_far_as_the_weapon_allows(
            arm in any_arm(),
            moves in prop::collection::vec(any::<bool>(), 1..30),
        ) {
            let mut battle = alone();
            battle.fighters[0].kit = Kit::with(arm);
            for further in moves {
                let before = battle.player().kit.sight;
                battle.player_sets_the_sight(further);
                let after = battle.player().kit.sight;
                prop_assert!((crate::flight::NOTCH..=arm.sights_up_to()).contains(&after));
                let end = if further { arm.sights_up_to() } else { crate::flight::NOTCH };
                if before == end {
                    prop_assert_eq!(after, before);
                } else {
                    prop_assert_eq!(after.abs_diff(before), crate::flight::NOTCH);
                    prop_assert_eq!(after > before, further);
                }
            }
        }

        #[test]
        fn from_above_the_player_shoots_at_whoever_is_close_to_where_they_click(
            metres in 10.0..90.0_f32,
            off in 0.0..8.0_f32,
        ) {
            prop_assume!((off - 4.0).abs() > 0.01);
            let mut battle = alone();
            let there = Spot::new(0.0, -10.0 - metres);
            battle.fighters.push(Fighter::new(Role::Soviet(0), there, 0));
            let aim = Spot::new(off, there.z);
            battle.player_shoots(aim, &[], 1, &mut SeededRandom::new(1));
            prop_assert_eq!(battle.shots[0].to == there, off < 4.0);
            prop_assert!(battle.bullets_in_the_air() > 0);
        }
    }
}
