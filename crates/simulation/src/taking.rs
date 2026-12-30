//! Weapons, rounds, grenades and charges taken from the dead and from the caches in bunkers.

use crate::arms::{Arm, Kit};
use crate::battle::Battle;
use crate::jobs::Craft;
use crate::war::steps_in;
use crate::{Fighter, Role};

/// How close the player has to be to a body or a cache.
const WITHIN_REACH: f32 = 2.5;
/// How long it takes to search a body or to pick a weapon up.
const TAKES: u64 = steps_in(3);
/// How close the next man has to be to an automatic weapon whose gunner has fallen.
const TAKES_OVER_WITHIN: f32 = 6.0;

/// Where something lies that the player can take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lies {
    /// With this one of the dead.
    With(usize),
    /// In the cache of this bunker.
    In(usize),
}

/// What the player could take where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub arm: Arm,
    /// Whether there are rounds, grenades or charges too.
    pub has_more: bool,
    /// Whether it is the cache of a bunker.
    pub is_a_cache: bool,
}

impl Battle {
    /// The nearest thing within the player's reach: a cache first, because it holds the most.
    fn lies_within_reach(&self) -> Option<Lies> {
        let player = self.player().spot;
        let bunkers = self.works.bunkers();
        let cache = bunkers
            .iter()
            .position(|bunker| !bunker.destroyed && bunker.spot.distance(player) <= WITHIN_REACH);
        let body = self.nearest_of(player, |man| {
            man.fallen && man.is_here() && man.role != Role::Engineer
        });
        let body = body.filter(|it| self.fighters[*it].spot.distance(player) <= WITHIN_REACH);
        cache.map(Lies::In).or(body.map(Lies::With))
    }

    pub fn found(&self) -> Option<Found> {
        if self.player().fallen {
            return None;
        }
        let lies = self.lies_within_reach()?;
        let (kit, charges) = self.what_lies(lies);
        Some(Found {
            arm: kit.arm,
            has_more: charges > 0 || !kit.has_nothing_to_take(),
            is_a_cache: matches!(lies, Lies::In(_)),
        })
    }

    fn what_lies(&self, lies: Lies) -> (Kit, u32) {
        match lies {
            Lies::With(body) => (self.fighters[body].kit, self.fighters[body].charges),
            Lies::In(bunker) => {
                let bunker = &self.works.bunkers()[bunker];
                (bunker.cache, bunker.charges)
            }
        }
    }

    /// The player takes everything that lies here but the weapon, or the weapon as well and leaves theirs.
    pub(crate) fn player_takes(&mut self, the_weapon_too: bool, now: u64) {
        let index = self.player_index();
        let mut player = self.fighters[index];
        let Some(lies) = self.lies_within_reach() else {
            return;
        };
        if player.fallen || player.ready_at > now {
            return;
        }
        let (mut kit, charges) = self.what_lies(lies);
        if !the_weapon_too && charges == 0 && kit.has_nothing_to_take() {
            return;
        }
        player.kit.takes_rounds(&mut kit);
        if the_weapon_too {
            player.kit.swaps_arms(&mut kit);
        }
        player.charges += charges;
        player.ready_at = now + TAKES;
        self.fighters[index] = player;
        match lies {
            Lies::With(body) => {
                (self.fighters[body].kit, self.fighters[body].charges) = (kit, 0);
            }
            Lies::In(bunker) => {
                let bunker = &mut self.works.bunkers_mut()[bunker];
                (bunker.cache, bunker.charges) = (kit, 0);
            }
        }
    }

    /// The nearest man of the same squad picks up the automatic weapon of a gunner who has fallen.
    pub(crate) fn guns_are_taken_over(&mut self) {
        for index in 0..self.fighters.len() {
            let gunner = self.fighters[index];
            if !gunner.fallen || !gunner.kit.arm.is_automatic() || !gunner.is_here() {
                continue;
            }
            let of_his_squad = |man: &Fighter| man.is_with(&gunner) && man.can_fight();
            if self.count(|man| of_his_squad(man) && man.kit.arm.is_automatic()) > 0 {
                continue;
            }
            let is_close = |man: &Fighter| man.spot.distance(gunner.spot) <= TAKES_OVER_WITHIN;
            let can = |man: &Fighter| {
                of_his_squad(man) && is_close(man) && !man.by_hand && !man.radio_man
            };
            // His assistant knows the gun. Anyone else has to learn it.
            let assistant = self.nearest_of(gunner.spot, |man| can(man) && man.assists);
            let next = assistant.or_else(|| self.nearest_of(gunner.spot, can));
            if let Some(next) = next {
                if assistant.is_none() {
                    self.fighters[next].craft = Craft::NEW;
                }
                self.fighters[next].assists = false;
                let mut left = gunner.kit;
                self.fighters[next].kit.takes_rounds(&mut left);
                self.fighters[next].kit.swaps_arms(&mut left);
                self.fighters[index].kit = left;
            }
        }
    }

    /// Every squad has a gunner, and a trained leader who has his grenades.
    pub(crate) fn is_equipped(&mut self) {
        for squad in 0..self.squads() {
            let its = |man: &Fighter| man.role == Role::Finn(squad) && !man.fallen;
            let armed = self.count(|man| its(man) && man.kit.arm.is_automatic()) > 0;
            let mut men = self.fighters.iter_mut().filter(|man| its(man));
            if let Some(leader) = men.next() {
                leader.kit = leader.kit.of_a_leader();
                leader.leads.is_made_leader(false);
            }
            if armed {
                continue;
            }
            let mut men: Vec<_> = men.filter(|man| !man.radio_man).collect();
            men.sort_by_key(|man| !man.assists);
            if let Some(gunner) = men.into_iter().next() {
                gunner.kit = Kit::of_a_finn(squad, 1);
                gunner.assists = false;
            }
        }
        self.squads_are_led();
        self.gunners_get_assistants();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arms::Rounds;
    use crate::{SeededRandom, Spot};

    /// The player next to a dead Soviet with a machine gun, away from any bunker.
    fn next_to_a_gunner() -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.truncate(1);
        battle.fighters[0].spot = Spot::new(0.0, 0.0);
        let mut soviet = Fighter::new(Role::Soviet(0), Spot::new(2.0, 0.0), 0);
        soviet.kit = Kit::with(Arm::Degtyarev);
        (soviet.kit.grenades, soviet.charges) = (1, 2);
        soviet.fallen = true;
        battle.fighters.push(soviet);
        battle
    }

    #[test]
    fn the_player_takes_a_dead_mans_weapon_and_all_he_had() {
        let mut battle = next_to_a_gunner();
        let found = Found {
            arm: Arm::Degtyarev,
            has_more: true,
            is_a_cache: false,
        };
        assert_eq!(battle.found(), Some(found));
        let before = *battle.player();
        let there = battle.fighters[1].kit.carries.rifle;
        battle.player_takes(true, 1);
        let player = battle.player();
        assert_eq!(
            (player.kit.arm, player.rounds_left(1 + TAKES)),
            (Arm::Degtyarev, 47)
        );
        assert_eq!(player.kit.spare(), before.kit.spare() + there);
        assert_eq!(
            (player.kit.grenades, player.charges),
            (1, before.charges + 2)
        );
        assert_eq!(player.ready_at, 1 + TAKES);
        let body = battle.fighters[1];
        assert_eq!((body.kit.arm, body.charges), (Arm::M27, 0));
        let left = Found {
            arm: Arm::M27,
            has_more: false,
            is_a_cache: false,
        };
        assert_eq!(battle.found(), Some(left));
    }

    #[test]
    fn the_player_can_take_only_the_rounds_and_keep_their_rifle() {
        let mut battle = next_to_a_gunner();
        battle.player_takes(false, 1);
        assert_eq!(battle.player().kit.arm, Arm::M27);
        assert_eq!(battle.fighters[1].kit.carries, Rounds::default());
        // Nothing is left, so there is nothing to wait for.
        battle.player_takes(false, 500);
        assert_eq!(battle.player().ready_at, 1 + TAKES);
    }

    #[test]
    fn nothing_can_be_taken_from_afar_from_the_living_or_with_full_hands() {
        for change in [
            |battle: &mut Battle| battle.fighters[1].spot.x = 2.6,
            |battle: &mut Battle| battle.fighters[1].fallen = false,
            |battle: &mut Battle| battle.fighters[0].fallen = true,
        ] {
            let mut battle = next_to_a_gunner();
            change(&mut battle);
            assert_eq!(battle.found(), None);
            battle.player_takes(true, 1);
            assert_eq!(battle.player().kit.arm, Arm::M27);
        }
        let mut battle = next_to_a_gunner();
        battle.fighters[0].ready_at = 2;
        battle.player_takes(true, 1);
        assert_eq!(battle.player().kit.arm, Arm::M27);
    }

    #[test]
    fn a_bunker_has_a_cache_until_it_is_emptied_or_destroyed() {
        let mut battle = next_to_a_gunner();
        let bunker = battle.works.bunkers()[0];
        battle.fighters[0].spot = bunker.spot;
        let found = battle.found().expect("a cache");
        assert_eq!(
            (found.arm, found.has_more, found.is_a_cache),
            (Arm::Suomi, true, true)
        );
        let charges = battle.player().charges;
        battle.player_takes(true, 1);
        assert_eq!(battle.player().kit.arm, Arm::Suomi);
        assert!(battle.player().kit.grenades > 0 && battle.player().charges > charges);
        let found = battle.found().expect("the rifle they left");
        assert_eq!((found.arm, found.has_more), (Arm::M27, false));
        battle.works.bunkers_mut()[0].destroyed = true;
        assert_eq!(battle.found(), None);
    }

    fn gunners(battle: &Battle, squad: usize) -> Vec<usize> {
        let men = 0..battle.fighters.len();
        let its = |man: &usize| {
            let man = &battle.fighters[*man];
            man.role == Role::Finn(squad) && man.can_fight() && man.kit.arm.is_automatic()
        };
        men.filter(its).collect()
    }

    #[test]
    fn the_next_man_takes_over_from_a_gunner_who_falls_but_only_if_he_is_near() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        let [first] = gunners(&battle, 0)[..] else {
            panic!("one gunner");
        };
        let gun = battle.fighters[first].kit.arm;
        battle.fighters[first].fallen = true;
        battle.guns_are_taken_over();
        let [next] = gunners(&battle, 0)[..] else {
            panic!("one gunner");
        };
        assert_eq!(
            (
                battle.fighters[next].kit.arm,
                battle.fighters[first].kit.arm
            ),
            (gun, Arm::M27)
        );
        let apart = battle.fighters[next]
            .spot
            .distance(battle.fighters[first].spot);
        assert!(apart <= 3.5, "{apart}");
        battle.fighters[next].fallen = true;
        battle.fighters[next].spot.z += 10.0;
        battle.guns_are_taken_over();
        assert!(gunners(&battle, 0).is_empty());
        assert_eq!(gunners(&battle, 1).len(), 1);
        battle.is_equipped();
        assert_eq!(gunners(&battle, 0).len(), 1);
    }
}
