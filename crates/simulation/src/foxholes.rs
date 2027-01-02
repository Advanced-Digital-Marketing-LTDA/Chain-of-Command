//! Holes that men dig for themselves wherever they stay without a trench or a house, each his own. They take
//! as long to dig as in a unit that nobody watches, and only go on while it is quiet.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Spot};
use crate::footing::DIGS_FOR;
use crate::ground::Works;
use crate::terrain::Point;
use crate::{Ground, Land, Site, UnitBattle};

/// Whoever is this close to the middle of a hole is in it, in metres.
const IN_IT: f32 = 0.7;
/// From here on it hides someone, where 1 is as deep as it gets.
const HIDES_FROM: f32 = 0.5;
/// Nobody finds a hole again that had only been begun.
const IS_LEFT_FROM: f32 = 0.05;
/// How deep it gets, in metres.
pub const DEEP: f32 = 1.1;
/// Holes this far from the middle of the platoon's new ground are forgotten, in metres.
const FAR: f32 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foxhole {
    pub spot: Spot,
    /// How much of it has been dug, from 0 to 1.
    pub dug: f32,
}

impl Foxhole {
    fn hides(&self, spot: Spot) -> bool {
        self.dug >= HIDES_FROM && self.holds(spot)
    }

    fn holds(&self, spot: Spot) -> bool {
        self.spot.distance(spot) <= IN_IT
    }
}

/// Whether men who stay here dig holes. They have walls in a village, and nobody can dig into ice.
pub(crate) fn can_be_dug(land: Land, at: Point, is_burnt: bool) -> bool {
    match land.ground.fought_over(at) {
        Ground::Ice => false,
        Ground::Village => is_burnt,
        Ground::Open | Ground::Woods | Ground::Swamp | Ground::Road => true,
    }
}

impl Works {
    /// The holes that men have dug for themselves here, done or not.
    pub fn foxholes(&self) -> &[Foxhole] {
        &self.foxholes
    }

    pub(crate) fn is_in_a_foxhole(&self, spot: Spot) -> bool {
        self.foxholes.iter().any(|hole| hole.hides(spot))
    }

    /// How much lower the ground is here, in metres, because someone has dug.
    pub(crate) fn is_dug_up(&self, spot: Spot) -> f32 {
        let here = self.foxholes.iter().find(|hole| hole.holds(spot));
        here.map_or(0.0, |hole| DEEP * hole.dug)
    }

    /// The nearest hole this close to hide in.
    pub(crate) fn foxhole_near(&self, spot: Spot, within: f32) -> Option<Spot> {
        let done = self.foxholes.iter().filter(|hole| hole.dug >= HIDES_FROM);
        let near = done
            .map(|hole| hole.spot)
            .filter(|at| at.distance(spot) <= within);
        near.min_by(|a, b| a.distance(spot).total_cmp(&b.distance(spot)))
    }

    /// The platoon has moved on, and its old holes stay where they are.
    pub(crate) fn keeps_the_holes_of(&mut self, other: &Self, from: &Site, to: &Site) {
        let moved = other.foxholes.iter().map(|hole| Foxhole {
            spot: from.moved(hole.spot, to),
            ..*hole
        });
        self.foxholes = moved
            .filter(|hole| hole.spot.distance(Spot::new(0.0, 0.0)) <= FAR)
            .collect();
    }

    fn can_be_dug_at(&self, spot: Spot) -> bool {
        let Some(site) = self.site() else {
            return false;
        };
        let at = site.point(spot);
        !site.is_in_a_trench(spot)
            && !self.is_in_a_dug_trench(at)
            && can_be_dug(site.land(), at, self.is_burnt(at))
    }
}

impl Battle {
    /// These men have been here for a while, and have already dug so much.
    pub(crate) fn has_dug(&mut self, dug: f32) {
        let men = self
            .fighters
            .iter()
            .filter(|man| !man.fallen && man.is_here());
        let holes = men.map(|man| Foxhole {
            spot: man.spot,
            dug,
        });
        self.works.foxholes = holes.filter(|_| dug >= IS_LEFT_FROM).collect();
    }

    /// Whether nobody is near who could shoot at them, and nothing flies past them.
    pub fn is_quiet(&self) -> bool {
        !self.is_attacked()
            && self.crossfire.strangers.is_empty()
            && self.fighters.iter().all(|man| man.startled == 0.0)
    }

    /// For as long as nobody is near who could shoot at them, everyone who stands still digs, except for the
    /// player.
    pub(crate) fn everyone_digs(&mut self, now: u64) {
        if !now.is_multiple_of(UnitBattle::PIECE) {
            return;
        }
        let men = self
            .fighters
            .iter()
            .filter(|man| man.can_fight() && man.spot == man.was && !self.is_the_player(man));
        let stand: Vec<Spot> = men.map(|man| man.spot).collect();
        if self.is_quiet() {
            for spot in &stand {
                self.goes_on_digging(*spot);
            }
        }
        let is_manned = |hole: &Foxhole| stand.iter().any(|spot| hole.holds(*spot));
        self.works
            .foxholes
            .retain(|hole| hole.dug >= IS_LEFT_FROM || is_manned(hole));
    }

    fn goes_on_digging(&mut self, spot: Spot) {
        let more = UnitBattle::PIECE as f32 / DIGS_FOR as f32;
        if let Some(hole) = self.works.foxholes.iter_mut().find(|hole| hole.holds(spot)) {
            hole.dug = (hole.dug + more).min(1.0);
        } else if self.works.can_be_dug_at(spot) {
            self.works.foxholes.push(Foxhole { spot, dug: more });
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::{Fighter, Role};
    use crate::sight::Shown;
    use crate::{Cover, Hole};

    const MAN: usize = 1;

    /// A man and the player, each alone somewhere in the Sector.
    fn in_the_country(east: i32, north: i32) -> Battle {
        let mut battle = crate::aim::tests::alone();
        let at = Point {
            east: east as f32,
            north: north as f32,
        };
        battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
        battle.next_wave_at = u64::MAX;
        battle.fighters[0].spot = Spot::new(20.0, 20.0);
        battle.fighters[0].was = battle.fighters[0].spot;
        battle
            .fighters
            .push(Fighter::new(Role::Finn(0), Spot::new(0.0, 0.0), 0));
        battle
    }

    fn digs_for(battle: &mut Battle, steps: u64) {
        (1..=steps).for_each(|now| battle.everyone_digs(now));
    }

    fn dug(battle: &Battle) -> f32 {
        let here = Spot::new(0.0, 0.0);
        let hole = battle.works.foxholes().iter().find(|hole| hole.holds(here));
        hole.map_or(0.0, |hole| hole.dug)
    }

    fn ground() -> impl Strategy<Value = (i32, i32)> {
        (200..3_800_i32, 200..3_800_i32)
    }

    proptest! {
        #[test]
        fn a_man_who_stays_digs_deeper_while_it_is_quiet_wherever_the_ground_lets_him(
            (east, north) in ground(), minutes in 1..10_u64, moves: bool, startled: bool, is_attacked: bool,
        ) {
            let mut battle = in_the_country(east, north);
            let here = battle.works.site().unwrap().point(Spot::new(0.0, 0.0));
            let ground = &Land::summa().ground;
            let lets_him = can_be_dug(Land::summa(), here, false) && !ground.is_in_a_trench(here);
            let steps = minutes * crate::war::steps_in(60);
            digs_for(&mut battle, steps);
            let before = dug(&battle);
            prop_assert_eq!(before > 0.0, lets_him);
            // It takes as long as for a unit that nobody watches.
            let expected = if lets_him { steps as f32 / DIGS_FOR as f32 } else { 0.0 };
            prop_assert!((before - expected).abs() < 1e-3);
            prop_assert_eq!(battle.works.foxholes().len(), usize::from(lets_him));
            let man = &mut battle.fighters[MAN];
            man.startled = if startled { 0.5 } else { 0.0 };
            man.was.x += if moves { 1.0 } else { 0.0 };
            battle.wave_fighting = is_attacked;
            digs_for(&mut battle, steps);
            let goes_on = lets_him && !moves && !startled && !is_attacked;
            prop_assert_eq!(dug(&battle) > before, goes_on);
        }

        #[test]
        fn a_hole_hides_whoever_is_in_it_and_nobody_else(
            (east, north) in ground(), done in 0.0..1.0_f32, away in 0.0..3.0_f32,
        ) {
            let mut battle = in_the_country(east, north);
            battle.fighters[0].fallen = true;
            let beside = Spot::new(away, 0.0);
            let without = battle.works.cover_at(beside);
            battle.has_dug(done);
            let is_in_it = away <= IN_IT && done >= IS_LEFT_FROM;
            let hides = away <= IN_IT && done >= HIDES_FROM;
            prop_assert_eq!(battle.works.cover_at(beside), if hides { Cover::Trench } else { without });
            prop_assert_eq!(battle.works.is_dug_up(beside) > 0.0, is_in_it);
            prop_assert!(battle.works.is_dug_up(beside) <= DEEP);
            let found = battle.works.foxhole_near(beside, IN_IT);
            prop_assert_eq!(found.is_some(), hides);
        }

        /// Also in a shell hole. Whoever has looked at him before finds out how deep he is now.
        #[test]
        fn whoever_digs_stands_deeper_and_looks_out_and_is_seen_from_there(
            (east, north) in ground(), (done, more) in (0.0..1.0_f32, 0.0..1.0_f32),
            shell in prop::option::of((-4.0..4.0_f32, -4.0..4.0_f32, 1.0..=2.5_f32)),
            (x, z) in (-60.0..60.0_f32, -60.0..60.0_f32),
        ) {
            let mut battle = in_the_country(east, north);
            battle.fighters[0].fallen = true;
            let site = *battle.works.site().unwrap();
            let hole = shell.map(|(x, z, radius)| Hole { at: site.point(Spot::new(x, z)), radius });
            battle.holes = hole.into_iter().collect();
            let (here, other) = (Spot::new(0.0, 0.0), Spot::new(x, z));
            let level = battle.floor(here);
            for dug in [0.0, done, done + (1.0 - done) * more] {
                battle.has_dug(dug);
                let has_dug = dug >= IS_LEFT_FROM;
                let floor = battle.floor(here);
                prop_assert_eq!(floor, if has_dug { level.min(-DEEP * dug) } else { level });
                let man = battle.fighters[MAN];
                let (eyes, shown) = (battle.eyes_of(&man), battle.shows(&man));
                prop_assert_eq!((eyes.stands_at, shown.stands_at), (has_dug.then_some(floor), has_dug.then_some(floor)));
                let anew = battle.clone();
                prop_assert_eq!(battle.sees(other, shown), anew.sees(other, shown));
                let standing = Shown { spot: other, tall: 1.7, stands_at: None };
                prop_assert_eq!(battle.sees(eyes, standing), anew.sees(eyes, standing));
            }
        }

        #[test]
        fn men_of_both_sides_are_hit_less_in_it((east, north) in ground(), is_soviet: bool) {
            let mut battle = in_the_country(east, north);
            battle.fighters[MAN].role = if is_soviet { Role::Soviet(0) } else { Role::Finn(0) };
            let exposed = |battle: &Battle| battle.exposed(&battle.fighters[MAN], 0);
            let (is_dug_in, before) = (battle.works.is_dug_in(Spot::new(0.0, 0.0)), exposed(&battle));
            battle.has_dug(1.0);
            let after = exposed(&battle);
            prop_assert!(after < before || is_dug_in);
            battle.fighters[MAN].role = if is_soviet { Role::Finn(0) } else { Role::Soviet(0) };
            prop_assert_eq!(exposed(&battle), after);
        }

        /// A hole that has only been begun is gone once its man is, and any other stays.
        #[test]
        fn what_was_dug_stays_when_its_man_goes((east, north) in ground(), done in 0.0..1.0_f32, falls: bool) {
            let mut battle = in_the_country(east, north);
            battle.fighters[0].fallen = true;
            battle.works.foxholes.push(Foxhole { spot: Spot::new(0.0, 0.0), dug: done });
            if falls {
                battle.fighters[MAN].fallen = true;
            } else {
                battle.fighters[MAN].spot = Spot::new(5.0, 0.0);
            }
            battle.everyone_digs(0);
            prop_assert_eq!(dug(&battle), if done >= IS_LEFT_FROM { done } else { 0.0 });
        }

        /// The ground is measured from somewhere else, and the holes are where they were.
        #[test]
        fn holes_stay_on_the_map_when_the_platoon_moves_on(
            (east, north) in ground(), (x, z) in (-50.0..50.0_f32, -50.0..50.0_f32), further in 0.0..600.0_f32,
        ) {
            let battle = in_the_country(east, north);
            let mut works = battle.works.clone();
            let from = *works.site().unwrap();
            works.foxholes.push(Foxhole { spot: Spot::new(x, z), dug: 1.0 });
            let there = Point { east: east as f32 + further, north: north as f32 };
            let to = Site::in_the_country(Land::summa(), there, 1.0);
            let mut next = Works::on(to);
            next.keeps_the_holes_of(&works, &from, &to);
            let (at, middle) = (from.point(Spot::new(x, z)), to.point(Spot::new(0.0, 0.0)));
            match next.foxholes() {
                [hole] => prop_assert!(to.point(hole.spot).distance(at) < 0.1),
                holes => prop_assert!(holes.is_empty() && at.distance(middle) > FAR - 1.0),
            }
        }
    }
}
