//! The 37 mm Bofors guns of the regiment, which stop tanks from far away.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Event, Fighter, Shot, Weapon};
use crate::day::is_dark;
use crate::ground::LINE;
use crate::sector::{IN_THE_DARK, PART_OF_A_TRENCH, Sector};
use crate::tank::{Model, STAYS_ENGAGED, Tank, TankState};
use crate::terrain::Point;
use crate::unit::Unit;
use crate::war::steps_in;
use crate::{Platoon, SeededRandom, Spot, Terrain};

/// Twelve aimed rounds a minute.
const RELOAD: u64 = steps_in(5);
/// Chance that a round stops a light tank right in front of the gun. It falls to nothing at the furthest
/// distance, in metres.
const STOPS: f32 = 0.15;
const FURTHEST: f32 = 800.0;
/// How much of that is left against a T-28, with armor twice as thick.
const AGAINST_A_MEDIUM_TANK: f32 = 0.6;
/// The same for tanks that the sector doesn't tell apart. Three of ten are medium ones.
const AGAINST_ANY_TANK: f32 = 0.7 + 0.3 * AGAINST_A_MEDIUM_TANK;
/// The crew waits for tanks to come this close, because its fire gives it away.
const FIRES_WITHIN: f32 = 300.0;
/// Someone this close to the gun can work it.
const CREWED_WITHIN: f32 = 6.0;
/// Tanks this close shoot back, and each of them has this chance to hit while the gun fires once.
const TANKS_ANSWER_WITHIN: f32 = 400.0;
const IS_HIT: f32 = 0.04;
/// Soviets this close to a gun that nobody defends have taken it.
const TAKEN_WITHIN: f32 = 60.0;

/// One of the guns.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TankGun {
    pub shells: u32,
    /// Hit, or taken by the Soviets. There is no other gun to replace it.
    pub lost: bool,
    ready_at: u64,
    /// Its fire gives it away to the tanks until then.
    seen_until: u64,
}

impl TankGun {
    /// What the army counted as enough for a while.
    pub const SHELLS: u32 = 120;
    /// Where it stands in a strongpoint.
    pub const SPOT: Spot = Spot { x: 7.0, z: LINE };

    fn new() -> Self {
        Self {
            shells: Self::SHELLS,
            lost: false,
            ready_at: 0,
            seen_until: 0,
        }
    }

    pub(crate) fn is_seen(&self, now: u64) -> bool {
        !self.lost && now < self.seen_until
    }

    fn can_fire(&self, now: u64) -> bool {
        !self.lost && self.shells > 0 && self.ready_at <= now
    }

    fn fires(&mut self, now: u64) {
        self.shells -= 1;
        self.ready_at = now + RELOAD;
        self.seen_until = now + STAYS_ENGAGED;
    }
}

/// Chance that a round stops a light tank this far away.
fn stops_at(metres: f32) -> f32 {
    STOPS * (1.0 - metres / FURTHEST).max(0.0)
}

impl Battle {
    /// The gun fires at the nearest tank in front of it while someone is there to work it.
    pub(crate) fn tank_gun_fires(&mut self, now: u64, random: &mut SeededRandom) {
        let Some(mut gun) = self.works().tank_gun.filter(|gun| gun.can_fire(now)) else {
            return;
        };
        let crew = |man: &Fighter| {
            man.holds() && !man.by_hand && man.spot.distance(TankGun::SPOT) <= CREWED_WITHIN
        };
        if self.count(crew) == 0 {
            return;
        }
        let away = |tank: &Tank| tank.spot.distance(TankGun::SPOT);
        let tanks = self.tanks.iter_mut();
        let ahead = tanks.filter(|tank| tank.runs() && tank.spot.z < TankGun::SPOT.z);
        let Some(tank) = ahead.min_by(|a, b| away(a).total_cmp(&away(b))) else {
            return;
        };
        gun.fires(now);
        self.works.tank_gun = Some(gun);
        let medium = match tank.model {
            Model::T26 => 1.0,
            Model::T28 => AGAINST_A_MEDIUM_TANK,
        };
        self.shots.push(Shot {
            from: TankGun::SPOT,
            to: tank.spot,
            weapon: Weapon::Cannon,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        if random.chance(stops_at(away(tank)) * medium) {
            tank.state = TankState::Destroyed;
            tank.was = tank.spot;
        }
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
pub(crate) fn at_first() -> Vec<(Point, TankGun)> {
    Terrain::by_the_main_roads()
        .map(|at| (at, TankGun::new()))
        .to_vec()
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

    /// New shells for the guns that are left.
    pub(crate) fn tank_guns_get_shells(&mut self) {
        for (_, gun) in &mut self.tank_guns {
            gun.shells = TankGun::SHELLS;
        }
    }

    /// Each gun fires once at the nearest tank that it sees, if a platoon is there to work it. In the
    /// player's own fight that happens man by man.
    pub(crate) fn tank_guns_fire(&mut self) {
        let now = self.steps();
        let sees = if is_dark(now) { IN_THE_DARK } else { 1.0 };
        for index in 0..self.tank_guns.len() {
            let (at, gun) = self.tank_guns[index];
            if gun.lost {
                continue;
            }
            let near = |platoon: &&Platoon| {
                platoon.men > 0 && !platoon.flees && platoon.at.distance(at) < PART_OF_A_TRENCH
            };
            if !self
                .units
                .iter()
                .flat_map(Unit::platoons)
                .any(|it| near(&it))
            {
                self.tank_guns[index].1.lost = self.soviets_within(TAKEN_WITHIN, at);
                continue;
            }
            let target = self.tanks_for_a_gun(at, FIRES_WITHIN * sees);
            let Some(target) = target.filter(|_| gun.can_fire(now)) else {
                continue;
            };
            let away = self.army.groups[target].at.distance(at);
            self.tank_guns[index].1.fires(now);
            let answer = self.army.groups[target].tanks as f32 * IS_HIT;
            if self.random.chance(stops_at(away) * AGAINST_ANY_TANK) {
                self.loses_a_tank(target);
            }
            if away <= TANKS_ANSWER_WITHIN {
                self.tank_guns[index].1.lost = self.random.chance(answer.min(1.0));
            }
        }
    }

    /// The nearest Soviets with tanks this close, except in fights that are fought man by man.
    fn tanks_for_a_gun(&self, at: Point, within: f32) -> Option<usize> {
        let by_hand = self.units.iter().flat_map(Unit::platoons);
        let by_hand = by_hand.filter(|platoon| platoon.by_hand || platoon.is_watched());
        let met: Vec<usize> = by_hand
            .filter_map(|platoon| Some(platoon.fight.as_ref()?.group))
            .collect();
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
    fn loses_a_tank(&mut self, group: usize) {
        self.army.groups[group].tanks -= 1;
        for platoon in self.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.sees_a_tank_stopped(group);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Role;
    use crate::platoon::Attackers;
    use crate::soviets::Group;
    use crate::tactics::FinnishDrill;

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
        for now in 0..MINUTE {
            battle.tank_gun_fires(now, random);
        }
        let fired = TankGun::SHELLS - battle.works.tank_gun.unwrap().shells;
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
            (stops_at(0.0), stops_at(FURTHEST), stops_at(900.0)),
            (STOPS, 0.0, 0.0)
        );
    }

    #[test]
    fn it_fires_twelve_rounds_a_minute_while_someone_works_it() {
        let away = Spot::new(7.0, LINE - 2.0 * FURTHEST);
        let (battle, _) = duel(Model::T26, away, 1);
        let gun = battle.works.tank_gun.unwrap();
        assert_eq!(gun.shells, TankGun::SHELLS - 12);
        assert!(gun.is_seen(MINUTE) && !gun.is_seen(MINUTE + STAYS_ENGAGED));
        // Not at tanks that have gone past, not without shells, not without a crew, and not once it is lost.
        assert_eq!(duel(Model::T26, Spot::new(0.0, LINE + 5.0), 1).1, None);
        let silent = |change: fn(&mut Battle)| {
            let mut battle = duel(Model::T26, away, 1).0;
            battle.shots.clear();
            change(&mut battle);
            for now in MINUTE..2 * MINUTE {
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
            .shells = 0));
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
            battle.works.tank_gun.as_mut().unwrap().fires(MINUTE);
            let mut events = Vec::new();
            let random = &mut SeededRandom::new(seed);
            for now in MINUTE..MINUTE + STAYS_ENGAGED {
                battle.tanks_shoot(now, random, &mut events);
            }
            let is_lost = battle.works.tank_gun.unwrap().lost;
            assert_eq!(events.contains(&Event::TankGunLost), is_lost);
            is_lost
        };
        let count = |spot| (0..100).filter(|seed| lost(spot, *seed)).count();
        let hit = count(Spot::new(7.0, LINE - 60.0));
        assert!((8..60).contains(&hit), "{hit}");
        assert_eq!(count(Spot::new(7.0, LINE - 120.0)), 0);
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
        sector.army.groups = vec![Group::arriving(0, tanks, Point { north, ..at })];
        sector
    }

    #[test]
    fn the_regiment_has_two_guns_by_its_main_roads() {
        let guns = Sector::new(1).tank_guns;
        assert_eq!(guns.len(), 2);
        let strongpoints: Vec<Point> = Terrain::strongpoints().map(|it| it.at).collect();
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
                fired += TankGun::SHELLS - sector.tank_guns[0].1.shells;
            }
            (stopped, fired)
        };
        let (near, fired) = stopped(12, 40, 100.0);
        assert!((4..20).contains(&near) && fired == 40, "{near} {fired}");
        assert_eq!(
            (stopped(12, 40, 299.0).1, stopped(12, 40, 301.0).1),
            (40, 0)
        );
        // It sees less at night, and needs a platoon.
        assert_eq!((stopped(0, 40, 119.0).1, stopped(0, 40, 121.0).1), (40, 0));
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
    fn guns_get_new_shells_but_no_new_barrel() {
        let mut sector = sector(40, 5, 100.0);
        sector.tank_guns[0].1.shells = 3;
        sector.tank_guns[1].1 = TankGun {
            shells: 0,
            lost: true,
            ..TankGun::new()
        };
        sector.tank_guns_get_shells();
        let guns: Vec<_> = sector
            .tank_guns
            .iter()
            .map(|(_, gun)| (gun.shells, gun.lost))
            .collect();
        assert_eq!(guns, [(TankGun::SHELLS, false), (TankGun::SHELLS, true)]);
    }
}
