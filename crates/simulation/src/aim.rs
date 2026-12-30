//! What the player's rifle hits in first person: whatever is in the way first.

use crate::SeededRandom;
use crate::battle::{Battle, Shot, Spot, Weapon};
use crate::bullet::Line;
use crate::tank::THROWS_WITHIN;
use serde::{Deserialize, Serialize};

/// Where the player's eyes are above the ground, in metres.
const STANDS: f32 = 1.6;
const CROUCHES: f32 = 1.0;
/// How far the shots of someone average go astray on their feet, in radians, and what crouching, moving
/// and not using the sights do to that.
const ASTRAY: f32 = 0.008;
const STEADIER: f32 = 0.6;
const ON_THE_MOVE: f32 = 3.0;
const FROM_THE_HIP: f32 = 4.0;
/// A charge can be thrown at a tank this far from where the player looks, in radians.
const AHEAD: f32 = 0.5;

/// Where someone looks, in radians to the left of -z and up from the level, and whether over the sights.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub heading: f32,
    pub pitch: f32,
    pub sights: bool,
}

impl Battle {
    /// How high the player's eyes are above the snow.
    pub fn player_eyes(&self) -> f32 {
        let above = if self.crouches() { CROUCHES } else { STANDS };
        above + self.floor(self.player().spot)
    }

    /// The player fires where they look, or throws a charge at a tank there that is close enough. The bullet
    /// flies from now on.
    pub(crate) fn player_fires(&mut self, look: Look, now: u64, random: &mut SeededRandom) {
        let Look { heading, pitch, .. } = look;
        let index = self.player_index();
        let player = self.fighters[index];
        if player.fallen || player.ready_at > now {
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
        let astray = self.goes_astray(look.sights);
        let ways = (
            heading + random.between(-astray, astray),
            pitch + random.between(-astray, astray),
        );
        let eye = self.height_of(player.spot) + self.player_eyes();
        let sight = player.kit.sight as f32;
        let line = Line::new(player.spot, eye, ways, player.kit.arm.load()).raised_for(sight);
        let there = line.at(sight);
        self.shots.push(Shot {
            from: player.spot,
            to: there,
            weapon: Weapon::Rifle,
            at: now,
            ends_above: (line.height(sight) - self.height_of(there)).max(0.0),
        });
        let by = self.muzzle_of(index).by;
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

    /// How far the player's next shot may go astray to any side, in radians. Better shots with steady
    /// nerves keep closer to where they aim.
    pub fn goes_astray(&self, sights: bool) -> f32 {
        let player = self.player();
        let stance = if self.crouches() { STEADIER } else { 1.0 };
        let moves = if player.spot == player.was {
            1.0
        } else {
            ON_THE_MOVE
        };
        let aims = if sights { 1.0 } else { FROM_THE_HIP };
        ASTRAY * player.kit.arm.kicks() * stance * moves * aims
            / (player.shoots() * player.morale.steadiness())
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

    fn looks(heading: f32, pitch: f32) -> Look {
        Look {
            heading,
            pitch,
            sights: true,
        }
    }

    proptest! {
        #[test]
        fn whatever_steadies_the_player_keeps_their_shots_closer(
            shooting in 0.5..1.5_f32,
            better in 1.05..1.5_f32,
            crouches in any::<bool>(),
            runs in any::<bool>(),
            sights in any::<bool>(),
            arm in any_arm(),
        ) {
            let astray = |shooting: f32, crouches: bool, runs: bool, sights: bool| {
                let mut battle = alone();
                battle.crouch(crouches);
                let player = &mut battle.fighters[0];
                player.kit = Kit::with(arm);
                player.skills = Skills { shooting, ..Skills::AVERAGE };
                player.was.x += if runs { 0.1 } else { 0.0 };
                battle.goes_astray(sights)
            };
            let usual = astray(shooting, crouches, runs, sights);
            prop_assert!(astray(shooting * better, crouches, runs, sights) < usual);
            prop_assert!(astray(shooting, true, runs, sights) <= usual);
            prop_assert!(astray(shooting, true, runs, sights) < astray(shooting, false, runs, sights));
            prop_assert!(astray(shooting, crouches, false, sights) < astray(shooting, crouches, true, sights));
            prop_assert!(astray(shooting, crouches, runs, true) < astray(shooting, crouches, runs, false));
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
                prop_assert!(off.sin().abs() <= battle.goes_astray(true) + 0.001);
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
