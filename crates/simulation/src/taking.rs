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
    use proptest::prelude::*;

    use super::*;
    use crate::arms::Rounds;
    use crate::{SeededRandom, Spot};

    const NOW: u64 = 1_000;

    /// Quarters of a metre, so that some things are exactly as far away as someone reaches.
    fn offset(metres: i32) -> impl Strategy<Value = Spot> {
        let quarters = move || (-4 * metres..=4 * metres).prop_map(|it| it as f32 / 4.0);
        prop_oneof![
            (quarters(), quarters()).prop_map(|(x, z)| Spot::new(x, z)),
            quarters().prop_map(|x| Spot::new(x, 0.0)),
        ]
    }

    fn arm() -> impl Strategy<Value = Arm> {
        prop::sample::select(vec![
            Arm::M27,
            Arm::Mosin,
            Arm::Svt38,
            Arm::Suomi,
            Arm::LahtiSaloranta,
            Arm::Degtyarev,
        ])
    }

    /// A weapon that is full, partly empty or being loaded, and often nothing else.
    fn kit() -> impl Strategy<Value = Kit> {
        let some = || prop_oneof![Just(0), 0..200_u32];
        (arm(), 0..=5_u32, some(), some(), some(), 1..8_u32).prop_map(
            |(arm, left, rifle, pistol, grenades, sight)| {
                let mut kit = Kit::with(arm);
                kit.loads(left);
                kit.carries = Rounds { rifle, pistol };
                (kit.grenades, kit.sight) = (grenades, sight * 100);
                kit
            },
        )
    }

    /// Where a body lies from the player, what he has, and whether he is dead and an engineer.
    fn body() -> impl Strategy<Value = (Spot, Kit, u32, bool, bool)> {
        let is_dead = prop::bool::weighted(0.8);
        (
            offset(3),
            kit(),
            0..3_u32,
            is_dead,
            prop::bool::weighted(0.2),
        )
    }

    prop_compose! {
        /// The player among bodies and bunkers.
        fn among_the_dead()(
            here in offset(20), has in kit(), charges in 0..3_u32,
            bodies in prop::collection::vec(body(), 0..4),
            bunkers in prop::collection::vec((offset(5), kit(), 0..3_u32, prop::bool::weighted(0.7)), 2),
        ) -> Battle {
            let mut battle = Battle::new(&mut SeededRandom::new(1));
            battle.fighters.truncate(1);
            let player = &mut battle.fighters[0];
            (player.spot, player.kit, player.charges) = (here, has, charges);
            let there = |away: Spot| Spot::new(here.x + away.x, here.z + away.z);
            for (away, kit, charges, fallen, is_an_engineer) in bodies {
                let role = if is_an_engineer { Role::Engineer } else { Role::Soviet(0) };
                let mut body = Fighter::new(role, there(away), 0);
                (body.kit, body.charges, body.fallen) = (kit, charges, fallen);
                battle.fighters.push(body);
            }
            for (bunker, (away, cache, charges, destroyed)) in battle.works.bunkers_mut().iter_mut().zip(bunkers) {
                (bunker.spot, bunker.cache) = (there(away), cache);
                (bunker.charges, bunker.destroyed) = (charges, destroyed);
            }
            battle
        }
    }

    /// What the player should find: any cache within reach, or else the nearest body.
    fn should_find(battle: &Battle) -> Vec<Lies> {
        let away = |spot: Spot| spot.distance(battle.fighters[0].spot);
        let bunkers = battle.works.bunkers().iter().enumerate();
        let caches = bunkers.filter(|(_, it)| !it.destroyed && away(it.spot) <= WITHIN_REACH);
        let caches: Vec<_> = caches.map(|(which, _)| Lies::In(which)).collect();
        if !caches.is_empty() {
            return caches;
        }
        let bodies = battle.fighters.iter().enumerate().skip(1);
        let bodies = bodies.filter(|(_, it)| it.fallen && it.role != Role::Engineer);
        let bodies: Vec<_> = bodies.map(|(which, it)| (which, away(it.spot))).collect();
        let nearest = bodies.iter().map(|it| it.1).fold(WITHIN_REACH, f32::min);
        let bodies = bodies.into_iter().filter(|it| it.1 <= nearest);
        bodies.map(|(which, _)| Lies::With(which)).collect()
    }

    /// Everything he has, but for his weapon and what is in it.
    fn loose((kit, charges): (Kit, u32)) -> [u32; 4] {
        [kit.carries.rifle, kit.carries.pistol, kit.grenades, charges]
    }

    fn sum(mine: [u32; 4], theirs: [u32; 4]) -> [u32; 4] {
        std::array::from_fn(|which| mine[which] + theirs[which])
    }

    fn weapon(kit: Kit) -> (Arm, u32, u32) {
        (kit.arm, kit.rounds_left(0, 0), kit.sight)
    }

    proptest! {
        #[test]
        fn every_bunker_starts_with_a_cache_worth_taking(seed: u64) {
            let battle = Battle::new(&mut SeededRandom::new(seed));
            prop_assert!(!battle.works.bunkers().is_empty());
            for bunker in battle.works.bunkers() {
                prop_assert!(!bunker.destroyed && bunker.cache.arm.is_automatic());
                prop_assert!(bunker.cache.carries.pistol > 0 && bunker.cache.grenades > 0 && bunker.charges > 0);
            }
        }

        #[test]
        fn the_player_takes_everything_within_reach_and_nothing_is_lost(
            mut battle in among_the_dead(), the_weapon_too: bool,
            fallen in prop::bool::weighted(0.1), ready_in in prop_oneof![Just(0), Just(1), 0..100_u64],
        ) {
            let lies = battle.lies_within_reach();
            let should_find = should_find(&battle);
            prop_assert_eq!(lies.is_some(), !should_find.is_empty());
            prop_assert!(lies.is_none_or(|it| should_find.contains(&it)));
            (battle.fighters[0].fallen, battle.fighters[0].ready_at) = (fallen, NOW + ready_in);
            let before = battle.clone();
            battle.player_takes(the_weapon_too, NOW);
            let Some(lies) = lies.filter(|_| !fallen) else {
                prop_assert_eq!(before.found(), None);
                prop_assert!(battle == before);
                return Ok(());
            };
            let has = |battle: &Battle| (battle.fighters[0].kit, battle.fighters[0].charges);
            let (mine, theirs) = (has(&before), before.what_lies(lies));
            let has_more = loose(theirs) != [0; 4];
            let found = Found { arm: theirs.0.arm, has_more, is_a_cache: matches!(lies, Lies::In(_)) };
            prop_assert_eq!(before.found(), Some(found));
            if ready_in > 0 || !has_more && !the_weapon_too {
                prop_assert!(battle == before);
                return Ok(());
            }
            let (got, left) = (has(&battle), battle.what_lies(lies));
            prop_assert_eq!(loose(got), sum(loose(mine), loose(theirs)));
            prop_assert!(left.0.has_nothing_to_take() && left.1 == 0);
            let weapons = if the_weapon_too { (theirs, mine) } else { (mine, theirs) };
            prop_assert_eq!((weapon(got.0), weapon(left.0)), (weapon(weapons.0.0), weapon(weapons.1.0)));
            prop_assert_eq!(battle.fighters[0].ready_at, NOW + TAKES);
            // Nobody else has anything less or more.
            let mut rest = before.clone();
            rest.fighters[0] = battle.fighters[0];
            match lies {
                Lies::With(body) => rest.fighters[body] = battle.fighters[body],
                Lies::In(bunker) => rest.works.bunkers_mut()[bunker] = battle.works.bunkers()[bunker],
            }
            prop_assert!(battle == rest);
        }
    }

    /// How things stand with a man of a squad.
    #[derive(Clone, Copy, Debug)]
    struct State {
        fallen: bool,
        flees: bool,
        radio_man: bool,
        assists: bool,
        is_a_gunner: bool,
        at: Spot,
    }

    fn state() -> impl Strategy<Value = State> {
        let states = [0.5, 0.2, 0.1, 0.2, 0.15].map(prop::bool::weighted);
        (states, offset(8)).prop_map(|([fallen, flees, radio_man, assists, is_a_gunner], at)| {
            State {
                fallen,
                flees,
                radio_man,
                assists,
                is_a_gunner,
                at,
            }
        })
    }

    prop_compose! {
        /// A platoon in any state, one of whom may be the player.
        fn platoon()(states in prop::collection::vec(state(), 60), player in 1..60_usize) -> Battle {
            let mut battle = Battle::new(&mut SeededRandom::new(1));
            for (number, (man, state)) in battle.fighters.iter_mut().zip(states).enumerate() {
                if man.role.squad().is_none() {
                    continue;
                }
                (man.fallen, man.flees, man.radio_man) = (state.fallen, state.flees, state.radio_man);
                (man.assists, man.spot, man.craft) = (state.assists, state.at, Craft::TRAINED);
                man.by_hand = number == player;
                man.kit = Kit::with(if state.is_a_gunner { Arm::Suomi } else { Arm::M27 });
            }
            battle
        }
    }

    fn of_squad(battle: &Battle, squad: usize) -> Vec<Fighter> {
        let men = battle.fighters.iter();
        men.filter(|man| man.role == Role::Finn(squad))
            .copied()
            .collect()
    }

    /// Those who could take over from this gunner: his assistants if any is near enough, or else the others.
    fn next_to(gunner: &Fighter, men: &[Fighter]) -> Vec<usize> {
        let away = |man: &Fighter| man.spot.distance(gunner.spot);
        let can = |man: &Fighter| {
            man.can_fight() && !man.by_hand && !man.radio_man && away(man) <= TAKES_OVER_WITHIN
        };
        let has_an_assistant = men.iter().any(|man| can(man) && man.assists);
        let can: Vec<_> = (0..men.len())
            .filter(|it| can(&men[*it]) && men[*it].assists == has_an_assistant)
            .collect();
        let nearest = can
            .iter()
            .map(|it| away(&men[*it]))
            .fold(f32::INFINITY, f32::min);
        can.into_iter()
            .filter(|it| away(&men[*it]) <= nearest)
            .collect()
    }

    proptest! {
        #[test]
        fn the_nearest_man_takes_over_the_gun_and_the_assistant_before_anyone_else(mut battle in platoon()) {
            let before = battle.clone();
            battle.guns_are_taken_over();
            for squad in 0..battle.squads() {
                let [was, is] = [&before, &battle].map(|it| of_squad(it, squad));
                let has_a_gun = was.iter().any(|man| man.can_fight() && man.kit.arm.is_automatic());
                let left = (0..was.len()).filter(|it| was[*it].fallen && was[*it].kit.arm.is_automatic());
                let mut left = left.map(|it| (it, next_to(&was[it], &was)));
                let taken = left.find(|(_, next)| !has_a_gun && !next.is_empty());
                let changed: Vec<_> = (0..was.len()).filter(|it| was[*it] != is[*it]).collect();
                let Some((gunner, next)) = taken else {
                    prop_assert!(changed.is_empty());
                    continue;
                };
                prop_assert_eq!(changed.len(), 2);
                prop_assert!(changed.contains(&gunner));
                let taker = changed[usize::from(changed[0] == gunner)];
                prop_assert!(next.contains(&taker));
                let (mine, theirs) = ((was[taker].kit, 0), (was[gunner].kit, 0));
                let (got, left) = ((is[taker].kit, 0), (is[gunner].kit, 0));
                prop_assert_eq!((weapon(got.0), weapon(left.0)), (weapon(theirs.0), weapon(mine.0)));
                prop_assert_eq!(loose(got), sum(loose(mine), loose(theirs)));
                prop_assert!(left.0.has_nothing_to_take());
                // Only an assistant knows the gun.
                let mut expected = was[taker];
                expected.craft = if expected.assists { Craft::TRAINED } else { Craft::NEW };
                (expected.kit, expected.assists) = (got.0, false);
                prop_assert_eq!(is[taker], expected);
            }
        }

        #[test]
        fn a_squad_that_is_equipped_has_a_leader_with_grenades_and_a_gunner(mut battle in platoon()) {
            let before = battle.clone();
            battle.is_equipped();
            for squad in 0..battle.squads() {
                let [was, is] = [&before, &battle].map(|it| of_squad(it, squad));
                let guns = |men: &[Fighter]| {
                    let men = men.iter().enumerate();
                    let up = men.filter(|(_, man)| !man.fallen && man.kit.arm.is_automatic());
                    up.map(|(which, _)| which).collect::<Vec<_>>()
                };
                let mut up = (0..was.len()).filter(|it| !was[*it].fallen);
                let Some(leader) = up.next() else {
                    prop_assert!(guns(&is).is_empty());
                    continue;
                };
                prop_assert_eq!(is[leader].kit, was[leader].kit.of_a_leader());
                let mut trained = was[leader].leads;
                trained.is_made_leader(false);
                prop_assert_eq!(is[leader].leads, trained);
                let could: Vec<_> = up.filter(|it| !was[*it].radio_man).collect();
                let (had, has) = (guns(&was), guns(&is));
                if !had.is_empty() || could.is_empty() {
                    prop_assert_eq!(had, has);
                    continue;
                }
                prop_assert_eq!(has.len(), 1);
                let gunner = has[0];
                let has_an_assistant = could.iter().any(|it| was[*it].assists);
                prop_assert!(could.contains(&gunner) && was[gunner].assists == has_an_assistant);
                prop_assert_eq!(is[gunner].kit, Kit::of_a_finn(squad, 1));
                prop_assert!(!is[gunner].assists);
            }
        }
    }
}
