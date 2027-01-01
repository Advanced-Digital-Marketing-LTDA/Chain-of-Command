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
    use crate::neighbours::Stranger;
    use crate::platoon::Attackers;
    use crate::soviets::Group;
    use crate::tactics::FinnishDrill;
    use crate::tank::{Tank, TankState};

    const MINUTE: u64 = steps_in(60);

    /// A strongpoint with a gun, and one tank of this model that stays there. Fires for a minute and
    /// returns how many rounds it took to stop it, if it did.
    fn duel(model: Model, spot: Spot, seed: u64) -> (Battle, Option<u32>) {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.works.tank_gun = Some(TankGun::new());
        let mut tank = Tank::that_stays(spot, 0);
        tank.model = model;
        battle.tanks = vec![tank];
        let random = &mut SeededRandom::new(seed);
        for now in NOON..NOON + MINUTE {
            battle.tank_gun_fires(now, random);
        }
        let fired = TankGun::ARMOR_PIERCING - battle.works.tank_gun.unwrap().armor_piercing;
        let stopped = battle.tanks[0].state == TankState::Destroyed;
        (battle, stopped.then_some(fired))
    }

    fn stopped(model: Model, spot: Spot) -> usize {
        let duels = (0..1_000).map(|seed| duel(model, spot, seed).1);
        // Only the first round counts here.
        duels.filter(|fired| *fired == Some(1)).count()
    }

    #[test]
    fn a_round_stops_a_near_light_tank_most_often() {
        let near = Spot::new(7.0, LINE - 20.0);
        let far = Spot::new(7.0, LINE - 420.0);
        let light = stopped(Model::T26, near);
        assert!((115..180).contains(&light), "{light}");
        let medium = stopped(Model::T28, near);
        assert!(medium > 60 && medium + 25 < light, "{medium}");
        let distant = stopped(Model::T26, far);
        assert!(distant > 40 && distant + 30 < light, "{distant}");
        assert_eq!(
            (stops_at(0.0), stops_at(FURTHEST_SHELL), stops_at(1_100.0)),
            (STOPS, 0.0, 0.0)
        );
    }

    #[test]
    fn it_fires_twelve_rounds_a_minute_while_someone_works_it() {
        let away = Spot::new(7.0, LINE - FURTHEST_SHELL + 0.1);
        let (battle, _) = duel(Model::T26, away, 1);
        let gun = battle.works.tank_gun.unwrap();
        assert_eq!(gun.armor_piercing, TankGun::ARMOR_PIERCING - 12);
        assert!(gun.is_seen(NOON + MINUTE) && !gun.is_seen(NOON + MINUTE + STAYS_ENGAGED));
        // Not at tanks that have gone past, not without shells, not without a crew, and not once it is lost.
        assert_eq!(duel(Model::T26, Spot::new(0.0, LINE + 5.0), 1).1, None);
        let silent = |change: fn(&mut Battle)| {
            let mut battle = duel(Model::T26, away, 1).0;
            battle.shots.clear();
            change(&mut battle);
            for now in NOON + MINUTE..NOON + 2 * MINUTE {
                battle.tank_gun_fires(now, &mut SeededRandom::new(1));
            }
            battle.shots.is_empty()
        };
        assert!(!silent(|_| {}));
        assert!(silent(|battle| battle
            .works
            .tank_gun
            .as_mut()
            .unwrap()
            .armor_piercing = 0));
        assert!(silent(|battle| battle.loses_the_tank_gun(&mut Vec::new())));
        assert!(silent(|battle| {
            for man in &mut battle.fighters {
                man.fallen |= man.spot.distance(TankGun::SPOT) <= CREWED_WITHIN;
            }
        }));
    }

    #[test]
    fn tanks_shoot_back_at_a_gun_that_has_fired() {
        let lost = |spot, seed| {
            let (mut battle, _) = duel(Model::T26, spot, 0);
            battle.tanks[0].state = TankState::Attacking;
            battle.fighters.retain(|man| man.role == Role::Leader);
            battle.works.tank_gun.as_mut().unwrap().fires(NOON);
            let mut events = Vec::new();
            let random = &mut SeededRandom::new(seed);
            for now in NOON..NOON + STAYS_ENGAGED {
                battle.tanks_shoot(now, random, &mut events);
            }
            let is_lost = battle.works.tank_gun.unwrap().lost;
            assert_eq!(events.contains(&Event::TankGunLost), is_lost);
            is_lost
        };
        let count = |spot| (0..100).filter(|seed| lost(spot, *seed)).count();
        let hit = count(Spot::new(7.0, LINE - 60.0));
        assert!((8..60).contains(&hit), "{hit}");
        let far = count(Spot::new(7.0, LINE - 600.0));
        assert!(far > 0 && 3 * far < 2 * hit, "{far} {hit}");
        assert_eq!(count(Spot::new(7.0, LINE - 1_010.0)), 0);
    }

    /// Only the platoon in the strongpoint with the first gun, and so many tanks this far south of it.
    fn sector(men: usize, tanks: usize, away: f32) -> Sector {
        let mut sector = Sector::new(1);
        let at = sector.tank_guns[0].0;
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.men = 0;
        }
        let platoon = &mut sector.units[1].platoons[2];
        (platoon.men, platoon.at) = (men, at);
        let north = at.north - away;
        sector.army.groups = vec![Group::arriving(
            Land::summa(),
            0,
            tanks,
            Point { north, ..at },
        )];
        sector
    }

    #[test]
    fn the_regiment_has_two_guns_by_its_main_roads() {
        let guns = Sector::new(1).tank_guns;
        assert_eq!(guns.len(), 2);
        let strongpoints: Vec<Point> = Land::summa()
            .ground
            .strongpoints()
            .map(|it| it.at)
            .collect();
        for ((at, _), road) in guns.iter().zip([3_375.0, 5_560.0]) {
            assert!(strongpoints.contains(at));
            assert!(
                (at.east - road).abs() < 150.0 && at.north < 2_700.0,
                "{at:?}"
            );
        }
        let front = crate::Front::new(1);
        assert!(front.war().battle().works().tank_gun.is_some());
    }

    #[test]
    fn a_gun_stops_tanks_that_the_sector_moves() {
        let stopped = |hour: u64, men, away| {
            let (mut stopped, mut fired) = (0, 0);
            for seed in 0..40 {
                let mut sector = sector(men, 5, away);
                sector.random = SeededRandom::new(seed);
                sector.steps = hour * 60 * MINUTE;
                sector.tank_guns_fire();
                stopped += 5 - sector.army.groups[0].tanks;
                fired += TankGun::ARMOR_PIERCING - sector.tank_guns[0].1.armor_piercing;
            }
            (stopped, fired)
        };
        let (near, fired) = stopped(12, 40, 100.0);
        assert!((4..20).contains(&near) && fired == 40, "{near} {fired}");
        assert_eq!(
            (stopped(12, 40, 999.0).1, stopped(12, 40, 1_001.0).1),
            (40, 0)
        );
        // It sees less at night, and needs a platoon.
        assert_eq!((stopped(0, 40, 399.0).1, stopped(0, 40, 401.0).1), (40, 0));
        assert_eq!(stopped(12, 0, 100.0).1, 0);
    }

    #[test]
    fn a_gun_that_nobody_defends_is_taken() {
        for (men, away, lost) in [(0, 50.0, true), (0, 90.0, false), (40, 600.0, false)] {
            let mut sector = sector(men, 5, away);
            sector.army.groups[0].men = 50;
            sector.tank_guns_fire();
            assert_eq!(sector.tank_guns[0].1.lost, lost, "{men} {away}");
        }
    }

    #[test]
    fn a_tank_stopped_in_a_fight_is_gone_from_it_too() {
        let left = |attacks: bool, stopped: usize| {
            let mut sector = sector(40, 3, 100.0);
            let soviets = Attackers::new(50, 3);
            let (at, _) = sector.tank_guns[0];
            let platoon = &mut sector.units[1].platoons[2];
            let drill = FinnishDrill::default();
            if attacks {
                platoon.attacks(stopped, soviets, at, 0.0, drill);
            } else {
                let random = &mut SeededRandom::new(1);
                platoon.is_attacked_by(stopped, soviets, 2, false, drill, random);
            }
            sector.loses_a_tank(0);
            assert_eq!(sector.army.groups[0].tanks, 2);
            let fight = sector.units[1].platoons[2].fight.as_ref().unwrap();
            fight.soviets_left()
        };
        for attacks in [false, true] {
            assert_eq!((left(attacks, 0), left(attacks, 1)), ((50, 2), (50, 3)));
        }
    }

    #[test]
    fn a_truck_brings_shells_for_the_guns_of_a_company_first_those_for_tanks() {
        let mut sector = sector(40, 5, 100.0);
        sector.tank_guns[0].1.armor_piercing = 3;
        sector.tank_guns[0].1.high_explosive = 2;
        sector.tank_guns[1].1.armor_piercing = 0;
        // The first gun stands with this company, and nobody is at the other one.
        assert_eq!(sector.tank_guns_lack(1), (230.0, 240.0));
        assert_eq!(sector.tank_guns_lack(2), (0.0, 0.0));
        let has = |sector: &Sector, gun: usize| {
            let gun = sector.tank_guns[gun].1;
            (gun.armor_piercing, gun.high_explosive)
        };
        let mut shells = 161.0;
        sector.tank_guns_take(1, &mut shells);
        assert_eq!((has(&sector, 0), shells), ((80, 5), 1.0));
        shells = 100.0;
        sector.tank_guns_take(1, &mut shells);
        assert_eq!((has(&sector, 0), shells), ((80, 40), 30.0));
        assert_eq!(has(&sector, 1), (0, 40));
        sector.tank_guns[0].1.high_explosive = 0;
        sector.tank_guns[0].1.lost = true;
        sector.tank_guns_take(1, &mut shells);
        assert_eq!((has(&sector, 0), shells), ((80, 0), 30.0));
    }

    #[test]
    fn the_general_hears_at_midnight_which_guns_are_lost() {
        let mut sector = Sector::new(1);
        let [first, second] = [0, 1].map(|gun| Place::from(sector.tank_guns[gun].0));
        sector.tank_guns[0].1.lost = true;
        let known = |sector: &Sector| sector.known_tank_guns().collect::<Vec<_>>();
        assert_eq!(known(&sector), [first, second]);
        sector.tank_guns_are_counted();
        assert_eq!(known(&sector), [second]);
    }

    #[test]
    fn a_company_knows_the_guns_next_to_its_platoons() {
        let mut sector = sector(40, 0, 100.0);
        let at = sector.tank_guns[0].0;
        let known = |sector: &Sector, unit| sector.tank_guns_of(unit).collect::<Vec<_>>();
        assert_eq!(known(&sector, 1), [Place::from(at)]);
        assert!(known(&sector, 2).is_empty());
        sector.units[1].platoons[2].men = 0;
        assert!(known(&sector, 1).is_empty());
        sector.units[1].platoons[2].men = 40;
        sector.tank_guns[0].1.lost = true;
        assert!(known(&sector, 1).is_empty());
    }

    /// A gun with its crew, and these Soviets in another fight.
    fn gun_sees(tanks: &[Spot], men: &[Spot]) -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.works.tank_gun = Some(TankGun::new());
        let fight = Fight::Neighbour(0);
        let hard = |(index, spot): (usize, &Spot)| (fight, Hard::Tank(index, Model::T26), *spot);
        battle.crossfire.hard = tanks.iter().enumerate().map(hard).collect();
        let men = men.iter().map(|spot| Stranger::in_the_open(*spot, true));
        battle.crossfire.strangers = men.collect();
        battle
    }

    fn left(battle: &Battle) -> (u32, u32) {
        let gun = battle.works.tank_gun.unwrap();
        (gun.armor_piercing, gun.high_explosive)
    }

    const NOON: u64 = steps_in(12 * 60 * 60);

    #[test]
    fn it_fires_at_the_nearest_tank_of_any_fight_before_it_shells_men() {
        const AP: u32 = TankGun::ARMOR_PIERCING;
        const HE: u32 = TankGun::HIGH_EXPLOSIVE;
        let ahead = |metres: f32| Spot::new(7.0, LINE - metres);
        let random = &mut SeededRandom::new(1);
        let mut both = gun_sees(&[ahead(900.0), ahead(700.0)], &[ahead(100.0)]);
        both.tank_gun_fires(NOON, random);
        assert_eq!(
            (left(&both), both.shots[0].to),
            ((AP - 1, HE), ahead(700.0))
        );
        // It keeps quiet about men while a tank is there that it has no shells for.
        let mut empty = gun_sees(&[ahead(900.0)], &[ahead(100.0)]);
        empty.works.tank_gun.as_mut().unwrap().armor_piercing = 0;
        empty.tank_gun_fires(NOON, random);
        assert!(empty.shots.is_empty());
        for (men, fires) in [
            (ahead(100.0), true),
            (ahead(999.0), true),
            (ahead(1_001.0), false),
            (ahead(-50.0), false),
            (ahead(15.0), false),
        ] {
            let mut battle = gun_sees(&[], &[men]);
            battle.tank_gun_fires(NOON, random);
            assert_eq!(left(&battle), (AP, HE - u32::from(fires)), "{men:?}");
            let bursts = |(_, blow): &(_, Blow)| matches!(blow, Blow::Bursts(at, THROWS) if at.distance(men) < 25.0);
            assert_eq!(
                battle
                    .crossfire
                    .heavy
                    .iter()
                    .filter(|it| bursts(it))
                    .count(),
                usize::from(fires)
            );
        }
    }

    #[test]
    fn it_doesnt_shell_soviets_next_to_finns() {
        let at = Spot::new(7.0, LINE - 60.0);
        let mut battle = gun_sees(&[], &[at]);
        let far_off = battle
            .fighters
            .iter()
            .position(|man| man.spot.distance(TankGun::SPOT) > 20.0);
        battle.fighters[far_off.unwrap()].spot = Spot::new(7.0, LINE - 45.0);
        battle.tank_gun_fires(NOON, &mut SeededRandom::new(1));
        assert!(battle.shots.is_empty());
    }

    #[test]
    fn it_stops_tanks_in_other_fights() {
        let there = Spot::new(7.0, LINE - 200.0);
        let stopped = |seed| {
            let mut battle = gun_sees(&[there], &[]);
            battle.tank_gun_fires(NOON, &mut SeededRandom::new(seed));
            assert_eq!(battle.shots[0].weapon, Weapon::Cannon);
            let blow = battle.crossfire.heavy.first().copied();
            assert!(blow.is_none_or(|it| it == (Some(Fight::Neighbour(0)), Blow::StopsATank(0))));
            blow.is_some()
        };
        // 12% from here.
        let count = (0..1_000).filter(|seed| stopped(*seed)).count();
        assert!((90..150).contains(&count), "{count}");
    }

    #[test]
    fn a_gun_that_the_sector_moves_shells_men_only_without_tanks() {
        for (tanks, fired) in [(5, (1, 0)), (0, (0, 1))] {
            let mut sector = sector(40, tanks, 200.0);
            sector.steps = NOON;
            sector.army.groups[0].men = 50;
            sector.tank_guns_fire();
            let gun = sector.tank_guns[0].1;
            let used = (
                TankGun::ARMOR_PIERCING - gun.armor_piercing,
                TankGun::HIGH_EXPLOSIVE - gun.high_explosive,
            );
            assert_eq!(used, fired);
            assert_eq!(sector.far_shells.len(), 1);
        }
        // One whose platoon fights man by man fires there.
        let mut sector = sector(40, 5, 200.0);
        let random = &mut SeededRandom::new(1);
        let platoon = &mut sector.units[1].platoons[2];
        let drill = FinnishDrill::default();
        platoon.is_attacked_by(0, Attackers::new(50, 1), 2, false, drill, random);
        platoon.by_hand = true;
        sector.tank_guns_fire();
        assert!(sector.far_shells.is_empty());
    }

    proptest! {
        #[test]
        fn a_gun_never_fires_at_finnish_tanks(x in -40.0..40.0_f32, ahead in 1.0..900.0_f32, seed: u64) {
            let fired = |model| {
                let gun = duel(model, Spot::new(x, LINE - ahead), seed).0.works.tank_gun;
                gun.unwrap().armor_piercing < TankGun::ARMOR_PIERCING
            };
            prop_assert!(!fired(Model::Vickers));
            prop_assert!(fired(Model::T26));
        }
    }
}
