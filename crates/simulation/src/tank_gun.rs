//! The 37 mm Bofors guns of the regiment. They fire armor-piercing shells at tanks and, when there are
//! none, high-explosive ones at men.

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::battle::{Battle, Event, Fighter};
use crate::causes::who;
use crate::ground::LINE;
use crate::heavy_fire::{Blow, FURTHEST_SHELL, FarShell, Hard, takes_longer};
use crate::neighbours::Fight;
use crate::sector::{PART_OF_A_TRENCH, Sector};
use crate::tank::{Model, STAYS_ENGAGED};
use crate::terrain::Point;
use crate::trace::{What, Who};
use crate::war::steps_in;
use crate::{Place, SeededRandom, Side, Spot};

/// A 37 mm shell with its case and its part of the crate, in kg.
const ITS_SHELL_WEIGHS: f32 = 2.0;
/// Twelve aimed rounds a minute.
const RELOAD: u64 = steps_in(5);
/// Chance that a round stops a light tank right in front of the gun. It falls to nothing at the furthest
/// distance.
const STOPS: f32 = 0.15;
/// How much of that is left against a T-28, with armor twice as thick.
pub(crate) const AGAINST_A_MEDIUM_TANK: f32 = 0.6;
/// The same for tanks that the sector doesn't tell apart. Three of ten are medium ones.
pub(crate) const AGAINST_ANY_TANK: f32 = 0.7 + 0.3 * AGAINST_A_MEDIUM_TANK;
/// How far a high-explosive shell throws its splinters compared with one of 76 mm, and how far it falls
/// from what it is aimed at, at most.
pub(crate) const THROWS: f32 = 0.45;
const MISSES_BY: f32 = 5.0;
/// Nobody this close to the gun or to a Finn is shelled, in metres.
const TOO_CLOSE: f32 = 20.0;
/// Someone this close to the gun can work it.
const CREWED_WITHIN: f32 = 6.0;
/// Tanks shoot back. Each of them has this chance to hit right in front of the gun while it fires once,
/// and none at the furthest distance.
const IS_HIT: f32 = 0.04;
/// Soviets this close to a gun that nobody defends have taken it.
const TAKEN_WITHIN: f32 = 60.0;

/// A tank in front of the gun: the other fight that it is in, if it is in one, which tank it is there,
/// its model and where it is.
type Target = (Option<Fight>, usize, Model, Spot);

/// One of the guns.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TankGun {
    pub armor_piercing: u32,
    pub high_explosive: u32,
    /// Hit, or taken by the Soviets. There is no other gun to replace it.
    pub lost: bool,
    /// Whether the Branch General knows that, because it was missing at a midnight.
    is_missed: bool,
    ready_at: u64,
    /// Its fire gives it away to the tanks until then.
    seen_until: u64,
}

impl TankGun {
    /// What it keeps with it. Most of it is meant for tanks.
    pub const ARMOR_PIERCING: u32 = 80;
    pub const HIGH_EXPLOSIVE: u32 = 40;
    const KEEPS: u32 = Self::ARMOR_PIERCING + Self::HIGH_EXPLOSIVE;
    /// Where it stands in a strongpoint.
    pub const SPOT: Spot = Spot { x: 7.0, z: LINE };

    fn new() -> Self {
        Self {
            armor_piercing: Self::ARMOR_PIERCING,
            high_explosive: Self::HIGH_EXPLOSIVE,
            lost: false,
            is_missed: false,
            ready_at: 0,
            seen_until: 0,
        }
    }

    pub(crate) fn is_seen(&self, now: u64) -> bool {
        !self.lost && now < self.seen_until
    }

    fn lacks(&self) -> u32 {
        Self::KEEPS - self.armor_piercing - self.high_explosive
    }

    /// So many new shells, first those for tanks.
    fn takes(&mut self, shells: u32) {
        let piercing = shells.min(Self::ARMOR_PIERCING - self.armor_piercing);
        self.armor_piercing += piercing;
        self.high_explosive += shells - piercing;
    }

    fn can_fire(&self, now: u64) -> bool {
        !self.lost && self.ready_at <= now
    }

    pub(crate) fn fires(&mut self, now: u64) {
        self.ready_at = now + RELOAD;
        self.seen_until = now + STAYS_ENGAGED;
    }
}

/// Chance that a round stops a light tank this far away.
pub(crate) fn stops_at(metres: f32) -> f32 {
    STOPS * (1.0 - metres / FURTHEST_SHELL).max(0.0)
}

impl Battle {
    /// The gun fires at the nearest tank in front of it, or without one at the nearest men, while someone
    /// is there to work it.
    pub(crate) fn tank_gun_fires(&mut self, now: u64, random: &mut SeededRandom) {
        let Some(gun) = self.works().tank_gun.filter(|gun| gun.can_fire(now)) else {
            return;
        };
        let crew = |man: &Fighter| {
            man.holds() && !man.by_hand && man.spot.distance(TankGun::SPOT) <= CREWED_WITHIN
        };
        if self.count(crew) == 0 {
            return;
        }
        match self.tank_ahead_of_the_gun(self.sight(now).of(FURTHEST_SHELL)) {
            Some(target) if gun.armor_piercing > 0 => self.pierces_armor(target, now, random),
            None if gun.high_explosive > 0 => self.shells_men_with_the_gun(now, random),
            _ => {}
        }
    }

    fn tank_ahead_of_the_gun(&self, sight: f32) -> Option<Target> {
        let away = |spot: Spot| spot.distance(TankGun::SPOT);
        let is_ahead = |spot: Spot| spot.z < TankGun::SPOT.z && away(spot) <= sight;
        let own = self.tanks.iter().enumerate();
        let own = own.filter(|(_, tank)| tank.runs() && tank.is_soviet());
        let own = own.map(|(index, tank)| (None, index, tank.model, tank.spot));
        let far = self.crossfire.hard.iter();
        let far = far.filter_map(|(fight, what, spot)| match what {
            Hard::Tank(index, model) if model.side() == Side::Soviets => {
                Some((Some(*fight), *index, *model, *spot))
            }
            Hard::Tank(..) | Hard::Gun => None,
        });
        own.chain(far)
            .filter(|it| is_ahead(it.3))
            .min_by(|a, b| away(a.3).total_cmp(&away(b.3)))
    }

    fn pierces_armor(&mut self, target: Target, now: u64, random: &mut SeededRandom) {
        let (fight, index, model, spot) = target;
        if let Some(gun) = &mut self.works.tank_gun {
            gun.armor_piercing -= 1;
            gun.fires(now);
        }
        self.is_seen_shelling(TankGun::SPOT, spot, now);
        if !random.chance(stops_at(spot.distance(TankGun::SPOT)) * model.lets_through()) {
            return;
        }
        if fight.is_some() {
            let blow = (fight, Blow::StopsATank(index));
            self.crossfire.heavy.push(blow);
        } else {
            self.tanks[index].is_stopped();
        }
    }

    fn shells_men_with_the_gun(&mut self, now: u64, random: &mut SeededRandom) {
        let within = TOO_CLOSE..=self.sight(now).of(FURTHEST_SHELL);
        let Some(at) = self.nearest_soft_target(TankGun::SPOT, false, within) else {
            return;
        };
        let finns = |man: &Fighter| {
            let is_there = man.is_here() && !man.fallen && !man.role.is_soviet();
            is_there && man.spot.distance(at) < TOO_CLOSE
        };
        if at.z >= TankGun::SPOT.z || self.count(finns) > 0 {
            return;
        }
        if let Some(gun) = &mut self.works.tank_gun {
            gun.high_explosive -= 1;
            gun.fires(now);
        }
        self.fires_a_shell((TankGun::SPOT, at), (MISSES_BY, THROWS), now, random);
    }

    /// A shell from a tank has hit the gun.
    pub(crate) fn loses_the_tank_gun(&mut self, events: &mut Vec<Event>) {
        if let Some(gun) = &mut self.works.tank_gun {
            gun.lost = true;
            events.push(Event::TankGunLost);
        }
    }
}

/// Where the regiment has its two guns: in the strongpoints of the main line by the two main roads.
pub(crate) fn at_first(land: Land) -> Vec<(Point, TankGun)> {
    land.ground
        .by_the_main_roads()
        .into_iter()
        .map(|at| (at, TankGun::new()))
        .collect()
}

impl Sector {
    /// The gun in this strongpoint, if there is one.
    pub(crate) fn tank_gun_at(&self, line: Point) -> Option<TankGun> {
        let its = self
            .tank_guns
            .iter()
            .find(|(at, _)| at.distance(line) < 1.0);
        its.map(|(_, gun)| *gun)
    }

    /// What has become of it in the player's own fight.
    pub(crate) fn tank_gun_goes_by_hand(&mut self, line: Point, gun: TankGun) {
        let mut guns = self.tank_guns.iter_mut();
        if let Some((_, its)) = guns.find(|(at, _)| at.distance(line) < 1.0) {
            *its = gun;
        }
    }

    /// Where the guns are that weren't missing at the last midnight.
    pub fn known_tank_guns(&self) -> impl Iterator<Item = Place> {
        let known = self.tank_guns.iter().filter(|(_, gun)| !gun.is_missed);
        known.map(|(at, _)| (*at).into())
    }

    /// Where the guns are that stand among the platoons of this company.
    pub fn tank_guns_of(&self, unit: usize) -> impl Iterator<Item = Place> {
        let guns = self.tank_guns.iter().filter(move |(at, gun)| {
            let mut platoons = self.units[unit].platoons().iter();
            !gun.lost && platoons.any(|it| it.men > 0 && it.at.distance(*at) < PART_OF_A_TRENCH)
        });
        guns.map(|(at, _)| (*at).into())
    }

    /// Everyone hears at midnight which guns are lost.
    pub(crate) fn tank_guns_are_counted(&mut self) {
        for (_, gun) in &mut self.tank_guns {
            gun.is_missed = gun.lost;
        }
    }

    /// What the guns among the platoons of this company lack and what they keep, in kg of shells.
    pub(crate) fn tank_guns_lack(&self, unit: usize) -> (f32, f32) {
        let its: Vec<Place> = self.tank_guns_of(unit).collect();
        let guns = self
            .tank_guns
            .iter()
            .filter(|(at, _)| its.contains(&(*at).into()));
        let lacks: u32 = guns.map(|(_, gun)| gun.lacks()).sum();
        let kept = its.len() as u32 * TankGun::KEEPS;
        (
            lacks as f32 * ITS_SHELL_WEIGHS,
            kept as f32 * ITS_SHELL_WEIGHS,
        )
    }

    #[cfg(test)]
    pub(crate) fn tank_guns_are_empty(&mut self) {
        for (_, gun) in &mut self.tank_guns {
            (gun.armor_piercing, gun.high_explosive) = (0, 0);
        }
    }

    /// They take what they lack from these shells, in kg.
    pub(crate) fn tank_guns_take(&mut self, unit: usize, shells: &mut f32) {
        let its: Vec<Place> = self.tank_guns_of(unit).collect();
        for (at, gun) in &mut self.tank_guns {
            if its.contains(&(*at).into()) {
                let takes = gun.lacks().min((*shells / ITS_SHELL_WEIGHS) as u32);
                gun.takes(takes);
                *shells -= takes as f32 * ITS_SHELL_WEIGHS;
            }
        }
    }

    /// Each gun fires once at the nearest tank that it sees, or without one at the nearest men, if a
    /// platoon is there to work it. Where that platoon fights man by man, the gun does so there.
    pub(crate) fn tank_guns_fire(&mut self) {
        let now = self.steps();
        for index in 0..self.tank_guns.len() {
            let (at, gun) = self.tank_guns[index];
            if gun.lost {
                continue;
            }
            let crew = self.every_platoon().find(|which| {
                let platoon = self.platoon(*which);
                platoon.men > 0 && !platoon.flees && platoon.at.distance(at) < PART_OF_A_TRENCH
            });
            let Some(crew) = crew else {
                self.tank_guns[index].1.lost = self.soviets_within(TAKEN_WITHIN, at);
                if self.tank_guns[index].1.lost {
                    let nearest = self.nearest_group(at).expect("they are close");
                    let because = self.soviets_there(at);
                    self.happens(Who::Soviets(nearest), What::TankGunIsLost, because);
                }
                continue;
            };
            let platoon = self.platoon(crew);
            let is_busy = platoon.fight.is_some() && (platoon.by_hand || platoon.is_watched());
            if is_busy || !gun.can_fire(now) {
                continue;
            }
            match self.tanks_for_a_gun(at, self.shells_see()) {
                Some(target) if gun.armor_piercing > 0 => {
                    self.tank_guns[index].1.armor_piercing -= 1;
                    self.tank_guns[index].1.fires(now);
                    self.duels(index, target, crew);
                }
                None if gun.high_explosive > 0
                    && self.gun_shells_infantry(at, (MISSES_BY, THROWS), who(crew)) =>
                {
                    self.tank_guns[index].1.high_explosive -= 1;
                    self.tank_guns[index].1.fires(now);
                }
                _ => {}
            }
        }
    }

    /// The gun fires at this group's tanks once, and they shoot back.
    fn duels(&mut self, gun: usize, target: usize, crew: (usize, usize)) {
        let shot = self.tank_gun_shoots(crew, target);
        let from = self.tank_guns[gun].0;
        let group = &self.army.groups[target];
        let (to, away) = (group.at, group.at.distance(from));
        let fires = group.tanks as f32 / takes_longer(away);
        let answer = fires * IS_HIT * (1.0 - away / FURTHEST_SHELL).max(0.0);
        self.far_shells.push(FarShell {
            from,
            to,
            bursts: None,
            fired: shot,
        });
        if self.random.chance(stops_at(away) * AGAINST_ANY_TANK) {
            self.loses_a_tank(target);
            self.group_fares(target, &[shot]);
        }
        self.tank_guns[gun].1.lost = self.random.chance(answer.min(1.0));
        if self.tank_guns[gun].1.lost {
            self.happens(who(crew), What::TankGunIsLost, [shot]);
        }
    }

    /// The nearest Soviets with tanks this close, except in fights that are fought man by man.
    fn tanks_for_a_gun(&self, at: Point, within: f32) -> Option<usize> {
        let met = self.fought_by_hand();
        let away = |group: &usize| self.army.groups[*group].at.distance(at);
        (0..self.army.groups.len())
            .filter(|index| {
                let group = &self.army.groups[*index];
                group.is_there() && group.tanks > 0 && !met.contains(index)
            })
            .filter(|group| away(group) <= within)
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// One tank of this group is stopped, wherever it is.
    pub(crate) fn loses_a_tank(&mut self, group: usize) {
        self.army.groups[group].tanks -= 1;
        for platoon in self.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.sees_a_tank_stopped(group);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Role;
    use crate::battle::Weapon;
    use crate::day::NOON;
    use crate::drawn::{about, is_about, quarters, rarely, sector_without_men, sight};
    use crate::neighbours::Stranger;
    use crate::platoon::Attackers;
    use crate::soviets::Group;
    use crate::tactics::FinnishDrill;
    use crate::tank::{CANNON_AIM, Tank, TankState};

    const FAR: Spot = Spot::new(0.0, 5_000.0);
    /// The company and the platoon of it that stands by the first gun.
    const CREW: (usize, usize) = (1, 2);

    fn model() -> impl Strategy<Value = Model> {
        prop::sample::select(vec![Model::T26, Model::T28, Model::Vickers])
    }

    /// Often one kind of shell is gone.
    fn shells(most: u32) -> impl Strategy<Value = u32> {
        prop_oneof![1 => Just(0), 1 => Just(most), 2 => 0..=most]
    }

    fn gun() -> impl Strategy<Value = TankGun> {
        let times = (NOON - 1..=NOON + 1, NOON - 1..=NOON + 1);
        let kept = (
            shells(TankGun::ARMOR_PIERCING),
            shells(TankGun::HIGH_EXPLOSIVE),
        );
        (kept, rarely(), any::<bool>(), times).prop_map(|(kept, lost, is_missed, times)| TankGun {
            armor_piercing: kept.0,
            high_explosive: kept.1,
            lost,
            is_missed,
            ready_at: times.0,
            seen_until: times.1,
        })
    }

    /// A strongpoint with this gun, a leader who is nowhere near, and these men.
    fn strongpoint(gun: TankGun, men: impl IntoIterator<Item = Fighter>) -> Battle {
        let mut battle = crate::aim::tests::alone();
        battle.fighters[0].spot = FAR;
        battle.fighters.extend(men);
        battle.works.tank_gun = Some(gun);
        battle
    }

    fn tank(spot: Spot, model: Model, state: TankState) -> Tank {
        let mut tank = Tank::that_stays(spot, 0);
        (tank.model, tank.state) = (model, state);
        tank
    }

    fn at_the_gun() -> Fighter {
        Fighter::new(Role::Finn(0), TankGun::SPOT, 0)
    }

    /// Only one platoon, by the first gun, with these Soviets each so far south of it.
    fn sector(men: usize, groups: &[(usize, usize, f32)], now: u64) -> Sector {
        let mut sector = sector_without_men(1, now);
        let at = sector.tank_guns[0].0;
        let platoon = &mut sector.units[CREW.0].platoons[CREW.1];
        (platoon.men, platoon.at) = (men, at);
        let group = |(men, tanks, away): &(usize, usize, f32)| {
            Group::arriving(
                Land::summa(),
                *men,
                *tanks,
                Point {
                    north: at.north - away,
                    ..at
                },
            )
        };
        sector.army.groups = groups.iter().map(group).collect();
        sector
    }

    /// The time, and this gun as ready then as it was at noon.
    fn by_day_or_night(gun: TankGun, is_night: bool) -> (u64, TankGun) {
        let now = if is_night { 2 } else { NOON };
        let ready_at = now + gun.ready_at - NOON;
        (now, TankGun { ready_at, ..gun })
    }

    /// Whether it has used just one shell of each kind. More than one is a mistake.
    fn has_used(before: &TankGun, after: &TankGun) -> (bool, bool) {
        let [shot, shelled] = [
            before.armor_piercing - after.armor_piercing,
            before.high_explosive - after.high_explosive,
        ];
        assert!(shot <= 1 && shelled <= 1, "{shot} {shelled}");
        (shot == 1, shelled == 1)
    }

    /// Nobody is at the guns.
    fn left_alone() -> (Sector, [Point; 2]) {
        let sector = sector(0, &[], NOON);
        let places = [0, 1].map(|gun| sector.tank_guns[gun].0);
        (sector, places)
    }

    fn stock(gun: &TankGun) -> (u32, u32) {
        (gun.armor_piercing, gun.high_explosive)
    }

    proptest! {
        #[test]
        fn a_gun_that_has_fired_loads_and_is_seen_for_a_while(before in gun(), later in 0..2 * RELOAD.max(STAYS_ENGAGED)) {
            prop_assert_eq!(before.can_fire(NOON), !before.lost && before.ready_at <= NOON);
            prop_assert_eq!(before.is_seen(NOON), !before.lost && before.seen_until > NOON);
            let mut after = before;
            after.fires(NOON);
            prop_assert_eq!(after.can_fire(NOON + later), !before.lost && later >= RELOAD);
            prop_assert_eq!(after.is_seen(NOON + later), !before.lost && later < STAYS_ENGAGED);
            prop_assert_eq!((stock(&after), after.lost), (stock(&before), before.lost));
        }

        /// Shells for tanks come first.
        #[test]
        fn a_gun_takes_shells_until_it_has_all_that_it_keeps(before in gun(), part in 0..=100_u32) {
            let full = (TankGun::ARMOR_PIERCING, TankGun::HIGH_EXPLOSIVE);
            prop_assert_eq!(before.lacks(), full.0 + full.1 - before.armor_piercing - before.high_explosive);
            let shells = before.lacks() * part / 100;
            let mut after = before;
            after.takes(shells);
            prop_assert_eq!(after.lacks(), before.lacks() - shells);
            prop_assert!(after.armor_piercing >= before.armor_piercing && after.high_explosive >= before.high_explosive);
            prop_assert!(after.armor_piercing <= full.0 && after.high_explosive <= full.1);
            prop_assert!(after.armor_piercing == full.0 || after.high_explosive == before.high_explosive);
        }

        #[test]
        fn a_round_stops_a_tank_less_often_the_further_it_is(near in prop_oneof![1 => Just(0.0), 4 => quarters(0, 1_200)], further in quarters(1, 300)) {
            let (close, away) = (stops_at(near), stops_at(near + further));
            prop_assert!((0.0..=STOPS).contains(&close) && away >= 0.0);
            let falls = if near < FURTHEST_SHELL { away < close } else { away == 0.0 && close == 0.0 };
            prop_assert!(falls);
            prop_assert!(0.0 < AGAINST_A_MEDIUM_TANK && AGAINST_A_MEDIUM_TANK < AGAINST_ANY_TANK && AGAINST_ANY_TANK < 1.0);
        }

        /// The nearest Soviet tank ahead comes first, in this fight or in another. While one is there, it keeps
        /// its other shells, and it never shells men who are close to a Finn.
        #[test]
        fn a_crewed_gun_fires_at_the_nearest_tank_ahead_or_else_at_men(
            gun in gun(), is_night: bool, seed: u64,
            tanks in prop::collection::vec((model(), any::<bool>(), prop_oneof![1 => Just(0.0), 2 => about(500.0), 5 => quarters(-60, 900)], prop::sample::select(vec![
                TankState::Attacking, TankState::Attacking, TankState::Returning, TankState::Destroyed,
            ])), 0..4),
            men in prop::option::weighted(0.8, prop_oneof![1 => about(500.0), 2 => about(TOO_CLOSE), 1 => quarters(-60, 60)]),
            (crew_away, fallen, by_hand) in (about(CREWED_WITHIN), rarely(), rarely()),
            finn in prop::option::of((about(TOO_CLOSE), rarely())),
        ) {
            let (now, gun) = by_day_or_night(gun, is_night);
            let ahead = |metres: f32| Spot::new(TankGun::SPOT.x, TankGun::SPOT.z - metres);
            let mut crew = Fighter::new(Role::Finn(0), Spot::new(TankGun::SPOT.x - crew_away, TankGun::SPOT.z), 0);
            (crew.fallen, crew.by_hand) = (fallen, by_hand);
            // Someone else, next to those men and too far from the gun to work it.
            let finn = finn.zip(men).map(|((away, fallen), men)| {
                let mut finn = Fighter::new(Role::Sergeant, Spot::new(TankGun::SPOT.x + away, ahead(men).z), 0);
                finn.fallen = fallen;
                finn
            });
            let mut battle = strongpoint(gun, [crew].into_iter().chain(finn));
            let fight = Fight::Neighbour(1);
            for (index, (model, is_here, away, state)) in tanks.iter().enumerate() {
                if *is_here {
                    battle.tanks.push(tank(ahead(*away), *model, *state));
                } else {
                    battle.crossfire.hard.push((fight, Hard::Tank(index, *model), ahead(*away)));
                }
            }
            battle.crossfire.strangers = men.iter().map(|away| Stranger::in_the_open(ahead(*away), true)).collect();
            let before = battle.clone();
            battle.tank_gun_fires(now, &mut SeededRandom::new(seed));
            let works = |man: &Fighter| {
                !man.fallen && !man.by_hand && man.spot.distance(TankGun::SPOT) <= CREWED_WITHIN
            };
            let can_fire = !gun.lost && gun.ready_at <= now && before.fighters.iter().any(works);
            let sees = before.sight(now).of(FURTHEST_SHELL);
            let is_target = |(model, is_here, away, state): &&(Model, bool, f32, TankState)| {
                let runs = !is_here || *state != TankState::Destroyed;
                *model != Model::Vickers && runs && (0.25..=sees).contains(away)
            };
            let nearest = tanks.iter().filter(is_target).map(|it| it.2).min_by(f32::total_cmp);
            let is_clear = |men: &f32| {
                let is_close = |man: &Fighter| !man.fallen && man.spot.distance(ahead(*men)) < TOO_CLOSE;
                (TOO_CLOSE..=sees).contains(men) && !before.fighters.iter().any(is_close)
            };
            let shelled = men.filter(|men| nearest.is_none() && is_clear(men));
            let after = battle.works.tank_gun.unwrap();
            let shoots = can_fire && nearest.is_some() && gun.armor_piercing > 0;
            let shells = can_fire && shelled.is_some() && gun.high_explosive > 0;
            prop_assert_eq!(has_used(&gun, &after), (shoots, shells));
            prop_assert_eq!(battle.shots.len(), usize::from(shoots || shells));
            if !shoots && !shells {
                prop_assert_eq!(battle, before);
                return Ok(());
            }
            prop_assert!(!after.can_fire(now) && after.is_seen(now));
            let shot = battle.shots[0];
            prop_assert_eq!((shot.from, shot.weapon, shot.at), (TankGun::SPOT, Weapon::Cannon, now));
            let stopped = battle.tanks.iter().zip(&before.tanks).filter(|(now, before)| now.state != before.state);
            let stopped: Vec<Tank> = stopped.map(|(tank, _)| *tank).collect();
            prop_assert!(stopped.iter().all(|tank| tank.state == TankState::Destroyed && tank.spot == shot.to));
            if let Some(nearest) = nearest {
                prop_assert_eq!(shot.to, ahead(nearest));
                match battle.crossfire.heavy[..] {
                    [] => prop_assert!(stopped.len() <= 1),
                    [(at, Blow::StopsATank(index))] => {
                        prop_assert_eq!((at, tanks[index].2, stopped.len()), (Some(fight), nearest, 0));
                    }
                    _ => prop_assert!(false, "{:?}", battle.crossfire.heavy),
                }
            } else {
                prop_assert_eq!(&battle.crossfire.heavy, &vec![(None, Blow::Bursts(shot.to, THROWS))]);
                // Further away it can fall further off.
                let off = shot.to.distance(ahead(shelled.unwrap()));
                prop_assert!(off <= 1.5 * MISSES_BY * crate::heavy_fire::takes_longer(shelled.unwrap()), "{}", off);
            }
        }

        /// Only a Finn who is there and lives keeps it from shelling whoever is close to him.
        #[test]
        fn a_gun_holds_its_fire_near_its_own_side(
            men in 30..200_i32, seed: u64, others in prop::collection::vec((prop_oneof![1 => Just(TOO_CLOSE), 2 => about(TOO_CLOSE)], rarely(), rarely(), rarely()), 0..3),
        ) {
            let men = Spot::new(TankGun::SPOT.x.round(), (TankGun::SPOT.z - men as f32).round());
            let others = others.iter().map(|(away, fallen, is_away, is_soviet)| {
                let role = if *is_soviet { Role::Soviet(0) } else { Role::Sergeant };
                let mut man = Fighter::new(role, Spot::new(men.x + away, men.z), 0);
                if *is_away {
                    man.is_nobody();
                }
                man.fallen = *fallen;
                man
            });
            let mut battle = strongpoint(TankGun::new(), [at_the_gun()].into_iter().chain(others));
            battle.crossfire.strangers = vec![Stranger::in_the_open(men, true)];
            let is_close = |man: &Fighter| {
                !man.role.is_soviet() && !man.fallen && man.is_here() && man.spot.distance(men) < TOO_CLOSE
            };
            let holds_fire = battle.fighters.iter().any(is_close);
            battle.tank_gun_fires(NOON, &mut SeededRandom::new(seed));
            prop_assert_eq!(battle.shots.len(), usize::from(!holds_fire));
        }

        #[test]
        fn a_round_stops_as_many_tanks_as_its_chance_allows(
            seed: u64, model in prop::sample::select(vec![Model::T26, Model::T28]), away in 1..900_i32, is_here: bool,
        ) {
            const ROUNDS: usize = 2_000;
            let there = Spot::new(TankGun::SPOT.x, TankGun::SPOT.z - away as f32);
            let mut battle = strongpoint(TankGun::new(), [at_the_gun()]);
            let random = &mut SeededRandom::new(seed);
            let stops = (0..ROUNDS).filter(|_| {
                battle.works.tank_gun = Some(TankGun::new());
                battle.crossfire.heavy.clear();
                if is_here {
                    battle.tanks = vec![tank(there, model, TankState::Attacking)];
                } else {
                    battle.crossfire.hard = vec![(Fight::Neighbour(0), Hard::Tank(0, model), there)];
                }
                battle.tank_gun_fires(NOON, random);
                battle.tanks.iter().any(|tank| !tank.runs()) || !battle.crossfire.heavy.is_empty()
            });
            let (stops, share) = (stops.count(), stops_at(away as f32) * model.lets_through());
            prop_assert!(is_about(stops, ROUNDS, share), "{} {}", stops, share);
        }

        /// Once it has fired they shoot back, and hit it less often the further they are.
        #[test]
        fn tanks_hit_a_gun_that_has_fired(seed: u64, has_fired in prop::bool::weighted(0.8), away in 20..1_200_i32) {
            const SHELLS: usize = 400;
            let random = &mut SeededRandom::new(seed);
            let there = Spot::new(TankGun::SPOT.x, TankGun::SPOT.z - away as f32);
            let crew_on_guard = tank(there, Model::T26, TankState::Attacking).with_a_crew_on_guard();
            let mut gun = TankGun::new();
            if has_fired {
                gun.fires(NOON);
            }
            let mut battle = strongpoint(gun, []);
            let mut hits = 0;
            for _ in 0..SHELLS {
                battle.tanks = vec![crew_on_guard];
                battle.works.tank_gun = Some(gun);
                let mut events = Vec::new();
                battle.tanks_shoot(NOON, random, &mut events);
                let is_lost = battle.works.tank_gun.unwrap().lost;
                prop_assert_eq!(events.contains(&Event::TankGunLost), is_lost);
                hits += usize::from(is_lost);
            }
            let share = CANNON_AIM * (1.0 - away as f32 / FURTHEST_SHELL).max(0.0);
            prop_assert!(hits == 0 || has_fired && share > 0.0);
            prop_assert!(!has_fired || is_about(hits, SHELLS, share), "{} {}", hits, share);
        }

        #[test]
        fn whoever_has_a_gun_hears_when_it_is_lost(before in prop::option::of(gun())) {
            let mut battle = strongpoint(TankGun::new(), []);
            battle.works.tank_gun = before;
            let mut events = Vec::new();
            battle.loses_the_tank_gun(&mut events);
            prop_assert_eq!(battle.works.tank_gun, before.map(|gun| TankGun { lost: true, ..gun }));
            prop_assert_eq!(events, if before.is_some() { vec![Event::TankGunLost] } else { vec![] });
        }

        /// Where the sector fights, the same rules hold: tanks first, only with a crew, and only as far as it sees.
        #[test]
        fn a_gun_that_the_sector_fires_needs_a_crew_and_shells(
            gun in gun(), is_night: bool, seed: u64, men in prop_oneof![1 => Just(0), 4 => 1..40_usize], flees in rarely(),
            crew_away in prop_oneof![4 => Just(0.0), 1 => Just(PART_OF_A_TRENCH), 1 => about(PART_OF_A_TRENCH)],
            fights in prop::option::weighted(0.4, 0..3_usize), by_hand: bool, is_watched: bool,
            groups in prop::collection::vec((prop_oneof![1 => Just(0), 2 => 1..60_usize], prop_oneof![2 => Just(0), 1 => 1..6_usize],
                prop_oneof![2 => about(TAKEN_WITHIN), 1 => about(200.0), 1 => about(500.0)]), 0..4),
        ) {
            let (now, gun) = by_day_or_night(gun, is_night);
            let mut sector = sector(men, &groups, now);
            let at = sector.tank_guns[0].0;
            sector.tank_guns.truncate(1);
            sector.tank_guns[0].1 = gun;
            sector.random = SeededRandom::new(seed);
            let platoon = &mut sector.units[CREW.0].platoons[CREW.1];
            platoon.at = Point { east: at.east + crew_away, ..at };
            (platoon.flees, platoon.by_hand) = (flees, by_hand);
            // Where the player fights or watches, the platoon fights man by man, and the gun does so there.
            let fights = fights.filter(|group| men > 0 && *group < groups.len());
            if let Some(group) = fights {
                platoon.is_attacked_by(group, Attackers::new(50, 1), 2, false, FinnishDrill::default(), &mut SeededRandom::new(1));
                if is_watched && !by_hand {
                    platoon.fight.as_mut().unwrap().is_watched(men);
                }
            }
            let has_a_crew = men > 0 && !flees && crew_away < PART_OF_A_TRENCH;
            let fires = has_a_crew && !gun.lost && gun.ready_at <= now && !((by_hand || is_watched) && fights.is_some());
            let left = |sector: &Sector| sector.army.groups.iter().map(|group| (group.men, group.tanks)).collect::<Vec<_>>();
            let sees = sector.shells_see();
            let is_in_sight = |away: f32| away <= sees;
            let is_met = |group: &usize| (by_hand || is_watched) && fights == Some(*group);
            let nearest = |wanted: &dyn Fn(usize) -> bool| {
                let all = (0..groups.len()).filter(|group| wanted(*group) && is_in_sight(groups[*group].2) && !is_met(group));
                all.map(|group| groups[group].2).min_by(f32::total_cmp)
            };
            let tank = nearest(&|group| groups[group].1 > 0);
            let on_foot = nearest(&|group| groups[group].0 > 0 && sector.any_finn_sees(sector.army.groups[group].at));
            let is_close = groups.iter().any(|(men, tanks, away)| men + tanks > 0 && *away <= TAKEN_WITHIN);
            let before = left(&sector);
            sector.tank_guns_fire();
            let after = sector.tank_guns[0].1;
            let shoots = fires && tank.is_some() && gun.armor_piercing > 0;
            let shells = fires && tank.is_none() && on_foot.is_some() && gun.high_explosive > 0;
            prop_assert_eq!(has_used(&gun, &after), (shoots, shells));
            prop_assert_eq!(sector.far_shells.len(), usize::from(shoots || shells));
            if shoots || shells {
                prop_assert_eq!(after.ready_at, now + RELOAD);
                let shell = sector.far_shells[0];
                let away = if shoots { tank } else { on_foot };
                prop_assert_eq!(shell.from, at);
                prop_assert!((shell.to.distance(at) - away.unwrap()).abs() < 0.01);
            }
            // A round stops one tank at most, and a shell for men stops none.
            for ((is, was), (_, _, away)) in left(&sector).iter().zip(&before).zip(&groups) {
                let is_target = shoots && Some(*away) == tank;
                prop_assert!(is.1 == was.1 || is_target && is.1 + 1 == was.1);
                prop_assert!(is.0 == was.0 || shells && Some(*away) == on_foot && is.0 < was.0);
            }
            // Without a crew it is taken by whoever is close, and with one only a tank can hit it.
            let is_taken = !has_a_crew && is_close;
            prop_assert!(!gun.lost || after.lost);
            prop_assert!(gun.lost || after.lost == is_taken || shoots && after.lost);
        }

        #[test]
        fn tanks_and_a_gun_hit_each_other_as_often_as_their_distance_allows(
            seed: u64, tanks in 1..12_usize, away in 1..900_i32,
        ) {
            const DUELS: usize = 2_000;
            let mut sector = sector(40, &[(0, tanks, away as f32)], NOON);
            sector.random = SeededRandom::new(seed);
            let (mut stopped, mut lost) = (0, 0);
            for _ in 0..DUELS {
                sector.army.groups[0].tanks = tanks;
                sector.tank_guns[0].1 = TankGun::new();
                sector.tank_guns_fire();
                stopped += tanks - sector.army.groups[0].tanks;
                lost += usize::from(sector.tank_guns[0].1.lost);
            }
            let away = away as f32;
            let nearer = 1.0 - away / FURTHEST_SHELL;
            prop_assert!(is_about(stopped, DUELS, stops_at(away) * AGAINST_ANY_TANK), "{}", stopped);
            // The further they are, the longer they take for a shell and the less often it hits.
            let share = (tanks as f32 * IS_HIT * nearer / takes_longer(away)).min(1.0);
            prop_assert!(is_about(lost, DUELS, share), "{} {}", lost, share);
        }

        #[test]
        fn a_stopped_tank_is_gone_from_the_fight_of_its_group_too(
            attacks: bool, its_own: bool, men in 1..80_usize, tanks in 1..6_usize, seed: u64,
        ) {
            let mut sector = sector(40, &[(men, tanks, 100.0), (men, tanks, 200.0)], NOON);
            let at = sector.tank_guns[0].0;
            let platoon = &mut sector.units[CREW.0].platoons[CREW.1];
            let (soviets, drill) = (Attackers::new(men, tanks), FinnishDrill::default());
            let group = usize::from(!its_own);
            if attacks {
                platoon.attacks(group, soviets, at, 0.0, drill);
            } else {
                platoon.is_attacked_by(group, soviets, 2, false, drill, &mut SeededRandom::new(seed));
            }
            sector.loses_a_tank(0);
            let left = [0, 1].map(|group| (sector.army.groups[group].men, sector.army.groups[group].tanks));
            prop_assert_eq!(left, [(men, tanks - 1), (men, tanks)]);
            let fight = sector.units[CREW.0].platoons[CREW.1].fight.as_ref().unwrap();
            prop_assert_eq!(fight.soviets_left(), (men, tanks - usize::from(its_own)));
        }

        /// Only guns that aren't lost and that stand among men of the company get anything, and no shell is lost
        /// on the way.
        #[test]
        fn a_truck_fills_the_guns_of_its_company(
            guns in prop::array::uniform2(gun()), unit in prop_oneof![2 => Just(CREW.0), 1 => 0..3_usize], men in prop_oneof![1 => Just(0), 4 => 1..40_usize],
            by in 0..2_usize, away in prop_oneof![2 => Just(0.0), 1 => Just(PART_OF_A_TRENCH), 1 => about(PART_OF_A_TRENCH)], shells in quarters(0, 300),
        ) {
            let (mut sector, places) = left_alone();
            for (place, gun) in sector.tank_guns.iter_mut().zip(guns) {
                place.1 = gun;
            }
            let platoon = &mut sector.units[CREW.0].platoons[CREW.1];
            (platoon.men, platoon.at) = (men, Point { east: places[by].east + away, ..places[by] });
            let is_its = |gun: usize| {
                let is_there = unit == CREW.0 && men > 0 && away < PART_OF_A_TRENCH;
                is_there && gun == by && !guns[gun].lost
            };
            let its: Vec<Place> = (0..2).filter(|gun| is_its(*gun)).map(|gun| places[gun].into()).collect();
            prop_assert_eq!(sector.tank_guns_of(unit).collect::<Vec<_>>(), its.clone());
            let lacks: u32 = (0..2).filter(|gun| is_its(*gun)).map(|gun| guns[gun].lacks()).sum();
            let full = TankGun::ARMOR_PIERCING + TankGun::HIGH_EXPLOSIVE;
            let kept = (lacks as f32 * ITS_SHELL_WEIGHS, (its.len() as u32 * full) as f32 * ITS_SHELL_WEIGHS);
            prop_assert_eq!(sector.tank_guns_lack(unit), kept);
            let mut left = shells;
            sector.tank_guns_take(unit, &mut left);
            let gained = (0..2).map(|gun| guns[gun].lacks() - sector.tank_guns[gun].1.lacks()).sum::<u32>();
            prop_assert!((shells - left - gained as f32 * ITS_SHELL_WEIGHS).abs() < 1e-3 && left >= 0.0);
            for gun in 0..2 {
                let after = sector.tank_guns[gun].1;
                if is_its(gun) {
                    // Either it is full, or there wasn't another shell on the truck.
                    prop_assert!(after.lacks() == 0 || left < ITS_SHELL_WEIGHS);
                } else {
                    prop_assert_eq!(after, guns[gun]);
                }
            }
        }

        #[test]
        fn everyone_hears_only_at_midnight_which_guns_are_lost(
            days in prop::collection::vec((0..2_usize, any::<bool>(), any::<bool>()), 0..8),
        ) {
            let (mut sector, places) = left_alone();
            let places = places.map(Place::from);
            let (mut is_lost, mut is_known) = ([false; 2], [false; 2]);
            for (gun, falls, is_midnight) in days {
                is_lost[gun] |= falls;
                sector.tank_guns[gun].1.lost |= falls;
                if is_midnight {
                    sector.tank_guns_are_counted();
                    is_known = is_lost;
                }
                let on_the_map = (0..2).filter(|gun| !is_known[*gun]).map(|gun| places[gun]);
                prop_assert!(sector.known_tank_guns().eq(on_the_map));
            }
        }

        #[test]
        fn a_gun_keeps_what_the_players_own_fight_did_to_it(after in gun(), which in 0..2_usize, off in prop_oneof![Just(0.0), Just(0.5), Just(1.0), Just(1.5)]) {
            let mut sector = sector(0, &[], NOON);
            let before: Vec<_> = sector.tank_guns.clone();
            let at = Point { east: before[which].0.east + off, ..before[which].0 };
            prop_assert_eq!(sector.tank_gun_at(at), (off < 1.0).then_some(before[which].1));
            sector.tank_gun_goes_by_hand(at, after);
            for (index, (is, was)) in sector.tank_guns.iter().zip(&before).enumerate() {
                let changes = index == which && off < 1.0;
                prop_assert_eq!(is.1, if changes { after } else { was.1 });
            }
        }

        /// They stand in strongpoints, where someone can work them, also in the player's fight.
        #[test]
        fn a_war_begins_with_full_guns_in_strongpoints(seed: u64) {
            let sector = Sector::new(seed);
            let front = crate::Front::new(seed);
            let works = front.war().battle().works();
            let here = works.site().and_then(|site| sector.tank_gun_at(site.line()));
            prop_assert_eq!(works.tank_gun, here);
            let guns = sector.tank_guns;
            prop_assert!(!guns.is_empty());
            for (at, gun) in &guns {
                prop_assert!(Land::summa().ground.strongpoints().any(|it| it.at == *at));
                prop_assert!(gun.lacks() == 0 && gun.can_fire(0) && !gun.is_seen(0));
                prop_assert_eq!(guns.iter().filter(|(other, _)| other == at).count(), 1);
            }
        }
    }
}
