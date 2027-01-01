//! Tanks and anti-tank guns fire at anyone they see within a kilometre, also in other fights.

use crate::battle::{Battle, Event, Shot, Weapon};
use crate::ground::hit_by_shells;
use crate::neighbours::Fight;
use crate::sector::{PART_OF_A_TRENCH, Sector};
use crate::tank::{CANNON_MISSES_BY, CANNON_RELOAD, Model, SMALL_SHELL};
use crate::terrain::Point;
use crate::trace::{EventId, Thing, Who};
use crate::unit::Unit;
use crate::unit_battle::UnitBattle;
use crate::{SeededRandom, Spot, TankGun};

/// How far they fire, and see on a clear day, in metres.
pub(crate) const FURTHEST_SHELL: f32 = 1_000.0;
/// A shell falls as close as it ever does to what it is aimed at up to here. At the furthest it falls
/// this many times further from it.
const EASY_WITHIN: f32 = 90.0;
const WIDER_AT_THE_FURTHEST: f32 = 3.0;
const SLOWER_AT_THE_FURTHEST: f32 = 3.0;
/// How far to each side and how far back a platoon is spread out from its middle, in metres.
const PLATOON_REACHES: (f32, f32) = (50.0, 15.0);

/// How far to each side a shell can fall from what it is aimed at, this far away.
fn strays(misses_by: f32, metres: f32) -> f32 {
    misses_by * harder(WIDER_AT_THE_FURTHEST, metres)
}

/// How many times longer the crew takes for a shell at something this far away, because it watches where
/// the last one fell.
pub(crate) fn takes_longer(metres: f32) -> f32 {
    harder(SLOWER_AT_THE_FURTHEST, metres)
}

/// From 1 close by to this much at the furthest distance.
fn harder(at_the_furthest: f32, metres: f32) -> f32 {
    let further = ((metres - EASY_WITHIN) / (FURTHEST_SHELL - EASY_WITHIN)).clamp(0.0, 1.0);
    1.0 + (at_the_furthest - 1.0) * further
}

/// How far to each side and how far back shells fall that are meant for a whole platoon.
fn lands_within(misses_by: f32, metres: f32) -> (f32, f32) {
    let strays = strays(misses_by, metres);
    (PLATOON_REACHES.0 + strays, PLATOON_REACHES.1 + strays)
}

/// The ground on which they fall, in square metres.
fn falls_over(misses_by: f32, metres: f32) -> f32 {
    let (wide, deep) = lands_within(misses_by, metres);
    4.0 * wide * deep
}

/// Something in another fight that takes more than a rifle, measured from this one's ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hard {
    /// Which tank of that fight it is.
    Tank(usize, Model),
    /// A gun that has just fired.
    Gun,
}

/// Something heavy that strikes a fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Blow {
    /// A shell bursts there, and throws its splinters so far compared with one of 76 mm.
    Bursts(Spot, f32),
    /// A hand grenade does.
    Grenade(Spot),
    StopsATank(usize),
    /// A shell that was fired at a tank does nothing to it.
    MissesATank,
    HitsTheGun,
}

/// A shell fired by someone whom the sector moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FarShell {
    pub from: Point,
    pub to: Point,
    /// How far it throws its splinters, if it bursts among men who fight one by one.
    pub bursts: Option<f32>,
    /// The event in which it was fired.
    pub fired: EventId,
}

impl Battle {
    /// The nearest tank of another fight in front of the gun, or for a tank the nearest gun.
    pub(crate) fn nearest_hard_target(
        &self,
        from: Spot,
        is_meant: impl Fn(Hard, Spot) -> bool,
    ) -> Option<(Fight, Hard, Spot)> {
        let all = self.crossfire.hard.iter().copied();
        let all = all.filter(|(_, what, spot)| is_meant(*what, *spot));
        all.min_by(|a, b| a.2.distance(from).total_cmp(&b.2.distance(from)))
    }

    /// The nearest enemy who can be seen from there, in this fight or in another.
    pub(crate) fn nearest_soft_target(
        &self,
        from: Spot,
        for_a_soviet: bool,
        within: std::ops::RangeInclusive<f32>,
    ) -> Option<Spot> {
        let own = self.fighters.iter().filter(|man| {
            !man.fallen
                && man.is_here()
                && man.role.is_soviet() != for_a_soviet
                && !self.keeps_down(man)
        });
        let own = own.map(|man| (man.spot, self.is_seen_within(man)));
        let others = self.crossfire.strangers.iter();
        let others = others.filter(|it| it.is_soviet != for_a_soviet && !it.keeps_down);
        let all = own.chain(others.map(|it| (it.spot, it.seen_within)));
        all.filter(|(spot, seen_within)| {
            let away = spot.distance(from);
            within.contains(&away) && away <= *seen_within
        })
        .map(|(spot, _)| spot)
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    /// A shell falls close to where it is aimed. It hits whoever is there, whichever side they are on.
    pub(crate) fn fires_a_shell(
        &mut self,
        (from, at): (Spot, Spot),
        (misses_by, throws): (f32, f32),
        now: u64,
        random: &mut SeededRandom,
    ) {
        let strays = strays(misses_by, from.distance(at));
        let mut off = || random.between(-strays, strays);
        let to = Spot::new(at.x + off(), at.z + off());
        self.is_seen_shelling(from, to, now);
        self.splinters_fly(to, throws, random);
        self.crossfire.heavy.push((None, Blow::Bursts(to, throws)));
    }

    pub(crate) fn is_seen_shelling(&mut self, from: Spot, to: Spot, now: u64) {
        self.shots.push(Shot {
            from,
            to,
            weapon: Weapon::Cannon,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
    }

    /// Whether a Soviet or one of their tanks here fired this.
    pub(crate) fn is_from_a_soviet(&self, shot: &Shot) -> bool {
        let is_there = |spot: Spot| spot.distance(shot.from) < 0.5;
        let mut men = self.fighters.iter().filter(|man| man.role.is_soviet());
        let mut tanks = self.tanks.iter().filter(|tank| tank.is_soviet());
        men.any(|man| is_there(man.spot)) || tanks.any(|tank| is_there(tank.spot))
    }

    /// What was fired from other fights arrives.
    pub(crate) fn is_struck(&mut self, random: &mut SeededRandom, events: &mut Vec<Event>) {
        for blow in std::mem::take(&mut self.crossfire.strikes) {
            match blow {
                Blow::Bursts(at, throws) => self.splinters_fly(at, throws, random),
                Blow::Grenade(at) => self.grenade_bursts(at, random),
                Blow::StopsATank(tank) => self.tanks[tank].is_stopped(),
                Blow::MissesATank => {}
                Blow::HitsTheGun => self.loses_the_tank_gun(events),
            }
        }
    }

    /// Its tanks and a gun that has just fired, for whoever could fire at them from another fight.
    pub(crate) fn hard_targets(&self, now: u64) -> Vec<(Hard, Spot)> {
        let tanks = self.tanks.iter().enumerate();
        let tanks = tanks.filter(|(_, tank)| tank.runs());
        let tanks = tanks.map(|(index, tank)| (Hard::Tank(index, tank.model), tank.spot));
        let gun = self.works.tank_gun.filter(|gun| gun.is_seen(now));
        tanks
            .chain(gun.map(|_| (Hard::Gun, TankGun::SPOT)))
            .collect()
    }

    /// Whether it has anything that fires so far.
    pub(crate) fn fires_far(&self) -> bool {
        self.tanks_run() || self.works.tank_gun.is_some_and(|gun| !gun.lost)
    }
}

impl Sector {
    /// How far tanks and anti-tank guns see now.
    pub(crate) fn shells_see(&self) -> f32 {
        self.land.sight(self.steps()).of(FURTHEST_SHELL)
    }

    /// Tanks that don't fight anyone yet shell the nearest platoon that does, because its fire gives it
    /// away.
    pub(crate) fn tanks_fire_from_afar(&mut self) {
        let all = self.every_platoon();
        let fighting: Vec<(usize, usize)> =
            all.filter(|it| self.platoon(*it).is_fighting()).collect();
        if fighting.is_empty() {
            return;
        }
        let sight = self.shells_see();
        for group in 0..self.army.groups.len() {
            let its = &self.army.groups[group];
            let is_ready = its.is_there() && !its.is_retreating() && !its.fights;
            // Enemy tanks come first.
            if !is_ready || its.tanks == 0 || self.finnish_tanks_before(group).is_some() {
                continue;
            }
            let (from, tanks) = (its.at, its.tanks);
            let Some(target) = self.nearest_that_fights(&fighting, from, sight) else {
                continue;
            };
            self.tanks_frighten(target, group);
            let away = self.platoon(target).at.distance(from);
            let fires = shells_in_a_piece() / takes_longer(away);
            let shells = (0..tanks).filter(|_| self.random.chance(fires)).count();
            if shells == 0 {
                continue;
            }
            let fired = self.tanks_shell(group, target);
            self.is_shelled_by_tanks(target, from, (shells, fired), group);
        }
    }

    /// Tanks frighten a platoon that has no anti-tank gun in its strongpoint. Where men fight one by
    /// one, each of them sees to it himself.
    pub(crate) fn tanks_frighten(&mut self, which: (usize, usize), group: usize) {
        let platoon = self.platoon(which);
        let (at, by_themselves) = (platoon.at, platoon.by_hand || platoon.is_watched());
        let mut guns = self.tank_guns.iter().filter(|(_, gun)| !gun.lost);
        if by_themselves || guns.any(|(gun, _)| gun.distance(at) < PART_OF_A_TRENCH) {
            return;
        }
        self.units[which.0].platoons[which.1].morale.meets_tanks();
        let because = self.trace.why(Thing::Post(Who::Soviets(group)));
        self.platoon_fares(which, &because);
    }

    /// Some of these platoons may have stopped fighting in the meantime.
    fn nearest_that_fights(
        &self,
        fighting: &[(usize, usize)],
        from: Point,
        within: f32,
    ) -> Option<(usize, usize)> {
        let away = |which: &(usize, usize)| self.platoon(*which).at.distance(from);
        let all = fighting.iter().copied().filter(|which| {
            let platoon = self.platoon(*which);
            let is_seen = platoon.fight.is_some() && !platoon.flees;
            platoon.men > 0 && is_seen && away(which) <= within
        });
        all.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    fn is_shelled_by_tanks(
        &mut self,
        which: (usize, usize),
        from: Point,
        (shells, fired): (usize, EventId),
        group: usize,
    ) {
        let (unit, index) = which;
        let platoon = &self.units[unit].platoons[index];
        if platoon.by_hand || platoon.is_watched() {
            for _ in 0..shells {
                let to = self.somewhere_in(which, from);
                self.far_shells.push(FarShell {
                    from,
                    to,
                    bursts: Some(SMALL_SHELL),
                    fired,
                });
            }
            return;
        }
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        let ground = falls_over(CANNON_MISSES_BY, platoon.at.distance(from));
        let before = platoon.men;
        let full = shells as f32 * SMALL_SHELL.powi(2);
        let killed = platoon.is_shelled(full, ground, &mut self.random);
        platoon.morale.loses(killed, before);
        platoon.morale.is_shelled();
        let had_the_radio = company.loses(index, (killed, before), &mut self.random);
        self.falls(which, killed);
        let because = self.shells_of_tanks(which, group);
        self.platoon_fares(which, &because);
        if had_the_radio {
            self.a_radio_man_falls(unit);
        }
    }

    /// Any place where a shell from there can fall that is meant for this platoon.
    fn somewhere_in(&mut self, which: (usize, usize), from: Point) -> Point {
        let at = self.platoon(which).at;
        let (wide, deep) = lands_within(CANNON_MISSES_BY, at.distance(from));
        Point {
            east: at.east + self.random.between(-wide, wide),
            north: at.north + self.random.between(-deep, deep),
        }
    }

    /// A gun or a tank fires a high-explosive shell at the nearest Soviets on foot whom someone sees.
    pub(crate) fn gun_shells_infantry(
        &mut self,
        from: Point,
        (misses_by, throws): (f32, f32),
        by: Who,
    ) -> bool {
        let sight = self.shells_see();
        let away = |group: &usize| self.army.groups[*group].at.distance(from);
        let met = self.fought_by_hand();
        let seen = (0..self.army.groups.len()).filter(|index| {
            let group = &self.army.groups[*index];
            let is_there = group.is_there() && group.men > 0 && !met.contains(index);
            is_there && away(index) <= sight && self.any_finn_sees(group.at)
        });
        let Some(target) = seen.min_by(|a, b| away(a).total_cmp(&away(b))) else {
            return false;
        };
        let group = &mut self.army.groups[target];
        let cover = group.footing().shells;
        let ground = falls_over(misses_by, group.at.distance(from));
        let chance = hit_by_shells(cover, throws.powi(2), ground);
        let to = group.at;
        let fires = match by {
            Who::Platoon(unit, index) => self.tank_gun_shoots((unit, index), target),
            _ => self.shells_soviets(by, target),
        };
        self.far_shells.push(FarShell {
            from,
            to,
            bursts: None,
            fired: fires,
        });
        if self.army.groups[target].fights {
            let platoons = self.units.iter_mut().flat_map(|unit| &mut unit.platoons);
            let mut platoons = platoons.filter(|it| it.men > 0);
            let its = platoons.find(|it| it.fight.as_ref().is_some_and(|it| it.group == target));
            if let Some(platoon) = its {
                platoon.shell_its_enemies(chance, &mut self.random);
            }
            self.is_shelled_in_its_fight(target, fires);
            return true;
        }
        let group = &mut self.army.groups[target];
        let before = group.men;
        let has_had_enough = group.is_shelled(chance, self.steps, &mut self.random);
        let fallen = before - group.men;
        self.soviets_fall(target, fallen);
        self.group_fares(target, &[fires]);
        if has_had_enough {
            self.goes_back_or_gives_up(target, &[fires]);
        }
        true
    }

    /// The groups in fights that are fought man by man, where the sector doesn't shoot.
    pub(crate) fn fought_by_hand(&self) -> Vec<usize> {
        let by_hand = self.units.iter().flat_map(Unit::platoons);
        let by_hand = by_hand.filter(|platoon| platoon.by_hand || platoon.is_watched());
        by_hand
            .filter_map(|platoon| Some(platoon.fight.as_ref()?.group))
            .collect()
    }
}

/// How many shells a tank fires on average while the sector takes one step.
pub(crate) fn shells_in_a_piece() -> f32 {
    let reload = (CANNON_RELOAD.start() + CANNON_RELOAD.end()) as f32 / 2.0;
    UnitBattle::PIECE as f32 / reload
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Land;
    use crate::neighbours::Stranger;
    use crate::platoon::Attackers;
    use crate::soviets::Group;
    use crate::tactics::FinnishDrill;
    use crate::tank::{Tank, TankState};
    use crate::war::steps_in;
    use crate::{Role, Seat};

    use crate::day::NOON;
    use crate::trace::What;
    const NIGHT: u64 = steps_in(60 * 60);
    const HERE: Spot = Spot { x: 0.0, z: 0.0 };

    fn away(metres: f32) -> Spot {
        Spot::new(metres, 0.0)
    }

    fn stranger(spot: Spot, is_soviet: bool) -> Stranger {
        Stranger::in_the_open(spot, is_soviet)
    }

    /// A tank with its infantry around it and no Finn in its own fight.
    fn a_tank() -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.tanks = vec![Tank::that_stays(HERE, 0).with_a_crew_on_guard()];
        battle.fighters.truncate(4);
        for man in &mut battle.fighters {
            (man.role, man.spot, man.was) = (Role::Soviet(0), away(3.0), away(3.0));
        }
        battle
    }

    fn cannon_shots(battle: &mut Battle, now: u64) -> Vec<Shot> {
        let mut random = SeededRandom::new(2);
        battle.tanks_shoot(now, &mut random, &mut Vec::new());
        let shots = battle.shots.drain(..);
        shots.filter(|shot| shot.weapon == Weapon::Cannon).collect()
    }

    #[test]
    fn a_tank_shells_men_in_other_fights_within_a_kilometre() {
        let fires = |metres, now, is_soviet| {
            let mut battle = a_tank();
            battle.crossfire.strangers = vec![stranger(away(metres), is_soviet)];
            let shots = cannon_shots(&mut battle, now);
            assert_eq!(shots.len(), battle.crossfire.heavy.len());
            !shots.is_empty()
        };
        assert!(fires(500.0, NOON, false) && fires(999.0, NOON, false));
        assert!(!fires(1_001.0, NOON, false) && !fires(500.0, NOON, true));
        assert!(fires(399.0, NIGHT, false) && !fires(401.0, NIGHT, false));
    }

    #[test]
    fn a_tank_alone_or_with_only_hidden_men_ahead_doesnt_fire_far() {
        let mut battle = a_tank();
        battle.crossfire.strangers = vec![stranger(away(500.0), false)];
        battle.crossfire.strangers[0].keeps_down = true;
        assert!(cannon_shots(&mut battle, NOON).is_empty());
        battle.crossfire.strangers[0].keeps_down = false;
        battle.fighters.clear();
        assert!(cannon_shots(&mut battle, NOON).is_empty());
    }

    #[test]
    fn a_tank_fires_at_a_gun_in_another_fight_before_anyone_else() {
        let (mut hits, gun) = (0, away(300.0));
        for seed in 0..400 {
            let mut battle = a_tank();
            let fight = Fight::Neighbour(3);
            battle.crossfire.strangers = vec![stranger(away(50.0), false)];
            battle.crossfire.hard = vec![
                (fight, Hard::Tank(0, Model::T26), away(10.0)),
                (fight, Hard::Gun, gun),
            ];
            let random = &mut SeededRandom::new(seed);
            battle.tanks_shoot(NOON, random, &mut Vec::new());
            assert!(battle.shots.iter().any(|shot| shot.to == gun));
            let blows = &battle.crossfire.heavy;
            assert!(
                blows
                    .iter()
                    .all(|it| *it == (Some(fight), Blow::HitsTheGun))
            );
            hits += blows.len();
        }
        // 20% right in front of it, and 70% of that from here.
        assert!((38..75).contains(&hits), "{hits}");
        let mut battle = a_tank();
        battle.crossfire.hard = vec![(Fight::OfThePlayer, Hard::Gun, away(1_001.0))];
        assert!(cannon_shots(&mut battle, NOON).is_empty());
    }

    #[test]
    fn shells_stray_further_from_a_target_that_is_further_off() {
        assert_eq!([0.0, 90.0].map(|metres| strays(7.0, metres)), [7.0, 7.0]);
        assert!((strays(7.0, 545.0) - 14.0).abs() < 0.01);
        assert_eq!([1_000.0, 2_000.0].map(|it| strays(7.0, it)), [21.0, 21.0]);
        assert_eq!(falls_over(7.0, 90.0), 114.0 * 44.0);
        assert_eq!(falls_over(7.0, 1_000.0), 142.0 * 72.0);
        let mut battle = a_tank();
        let random = &mut SeededRandom::new(1);
        for _ in 0..50 {
            battle.fires_a_shell((HERE, away(1_000.0)), (7.0, 1.0), 1, random);
        }
        let off = |shot: &Shot| (shot.to.x - 1_000.0).abs().max(shot.to.z.abs());
        let furthest = battle.shots.iter().map(off).fold(0.0, f32::max);
        assert!((18.0..=21.0).contains(&furthest), "{furthest}");
    }

    #[test]
    fn the_nearest_man_in_sight_is_the_target_in_whichever_fight_he_is() {
        let mut battle = a_tank();
        battle.crossfire.strangers = vec![
            stranger(away(80.0), false),
            stranger(away(60.0), false),
            stranger(away(40.0), true),
        ];
        let finn = |battle: &Battle, within| battle.nearest_soft_target(HERE, true, within);
        assert_eq!(finn(&battle, 6.0..=100.0), Some(away(60.0)));
        assert_eq!(finn(&battle, 70.0..=100.0), Some(away(80.0)));
        assert_eq!(finn(&battle, 6.0..=50.0), None);
        battle.fighters[0].role = Role::Finn(0);
        battle.fighters[0].spot = away(20.0);
        assert_eq!(finn(&battle, 6.0..=100.0), Some(away(20.0)));
        let soviet = battle.nearest_soft_target(HERE, false, 0.0..=100.0);
        assert_eq!(soviet, Some(away(3.0)));
    }

    #[test]
    fn at_night_shells_only_find_men_who_are_close_or_have_just_fired() {
        let mut battle = a_tank();
        battle.fighters[0].role = Role::Finn(0);
        battle.fighters[0].spot = away(60.0);
        let finn = |battle: &Battle| battle.nearest_soft_target(HERE, true, 6.0..=400.0);
        battle.sees_the_clock(NOON);
        assert_eq!(finn(&battle), Some(away(60.0)));
        battle.sees_the_clock(1);
        assert_eq!(finn(&battle), None);
        battle.fighters[0].flashes_until = 2;
        assert_eq!(finn(&battle), Some(away(60.0)));
        battle.fighters[0].spot = away(500.0);
        battle.crossfire.strangers = vec![stranger(away(50.0), false)];
        battle.crossfire.strangers[0].seen_within = 44.0;
        assert_eq!(finn(&battle), None);
        battle.crossfire.strangers[0].spot = away(40.0);
        assert_eq!(finn(&battle), Some(away(40.0)));
    }

    #[test]
    fn whoever_fires_from_a_bunker_is_seen_at_night() {
        let random = &mut SeededRandom::new(1);
        let mut battle = Battle::new(random);
        let bunker = battle.works.bunkers()[0].spot;
        let man = battle.fighters.iter().position(|man| man.role.is_led());
        let man = man.expect("there is a platoon");
        battle.fighters[man].spot = bunker;
        battle.sees_the_clock(1);
        battle.bunkers_shoot(1, random);
        let seen = |battle: &Battle| battle.is_seen_within(&battle.fighters[man]);
        assert_eq!(seen(&battle), 44.0);
        let ahead = Spot::new(bunker.x, bunker.z - 30.0);
        battle.crossfire.strangers = vec![stranger(ahead, true)];
        battle.bunkers_shoot(1, random);
        assert!(seen(&battle) > FURTHEST_SHELL);
    }

    #[test]
    fn what_other_fights_fire_strikes_this_one() {
        let mut battle = a_tank();
        battle.works.tank_gun = Some(crate::tank_gun::at_first(Land::summa())[0].1);
        battle.crossfire.strikes = vec![
            Blow::Bursts(away(3.0), 1.0),
            Blow::StopsATank(0),
            Blow::HitsTheGun,
        ];
        let mut events = Vec::new();
        battle.is_struck(&mut SeededRandom::new(1), &mut events);
        assert!(
            battle
                .fighters
                .iter()
                .any(|man| man.fallen || man.wounds.hits > 0)
        );
        assert_eq!(battle.tanks[0].state, TankState::Destroyed);
        assert_eq!(events, [Event::TankGunLost]);
        assert!(battle.crossfire.strikes.is_empty() && !battle.fires_far());
    }

    #[test]
    fn others_see_tanks_that_run_and_a_gun_that_has_fired() {
        let mut battle = a_tank();
        battle.works.tank_gun = Some(crate::tank_gun::at_first(Land::summa())[0].1);
        assert!(battle.fires_far());
        let tank = (Hard::Tank(0, Model::T26), HERE);
        assert_eq!(battle.hard_targets(NOON), [tank]);
        battle.works.tank_gun.as_mut().unwrap().fires(NOON);
        assert_eq!(
            battle.hard_targets(NOON),
            [tank, (Hard::Gun, TankGun::SPOT)]
        );
        battle.tanks[0].state = TankState::Destroyed;
        battle.works.tank_gun.as_mut().unwrap().lost = true;
        assert!(battle.hard_targets(NOON).is_empty() && !battle.fires_far());
    }

    /// A platoon in the strongpoint with the first gun that may fight Soviets in front of it, and others
    /// with ten tanks this far south of it.
    fn sector(fights: bool, metres: f32) -> Sector {
        let mut sector = Sector::new(1);
        sector.steps = NOON;
        let at = sector.tank_guns[0].0;
        for gun in &mut sector.tank_guns {
            gun.1.lost = true;
        }
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.men = 0;
        }
        let platoon = &mut sector.units[1].platoons[2];
        (platoon.men, platoon.at) = (40, at);
        if fights {
            let random = &mut SeededRandom::new(1);
            let soviets = Attackers::new(50, 0);
            platoon.is_attacked_by(1, soviets, 2, false, FinnishDrill::default(), random);
        }
        let south = |metres| Point {
            north: at.north - metres,
            ..at
        };
        let mut attackers = Group::arriving(Land::summa(), 50, 0, south(100.0));
        attackers.fights = fights;
        sector.army.groups = vec![
            Group::arriving(Land::summa(), 100, 10, south(metres)),
            attackers,
        ];
        sector
    }

    fn fallen_in_an_hour(sector: &mut Sector) -> usize {
        for _ in 0..720 {
            sector.tanks_fire_from_afar();
        }
        40 - sector.units[1].platoons[2].men
    }

    #[test]
    fn waiting_tanks_shell_a_platoon_that_fights_within_a_kilometre() {
        assert!(fallen_in_an_hour(&mut sector(true, 900.0)) > 0);
        for mut quiet in [sector(false, 900.0), sector(true, 1_010.0)] {
            assert_eq!(fallen_in_an_hour(&mut quiet), 0);
        }
        let mut busy = sector(true, 900.0);
        busy.army.groups[0].fights = true;
        assert_eq!(fallen_in_an_hour(&mut busy), 0);
    }

    #[test]
    fn waiting_tanks_frighten_a_platoon_once_and_then_only_their_shells_do() {
        let (mut fired, mut silent) = (0, 0);
        for seed in 0..40 {
            let mut sector = sector(true, 900.0);
            sector.army.groups[0].tanks = 1;
            sector.random = SeededRandom::new(seed);
            let calm = sector.units[1].platoons[2].morale;
            let mut frightened = calm;
            frightened.meets_tanks();
            assert!(frightened.left() < 0.91 * calm.left());
            assert!(frightened.left() > 0.79 * calm.left());
            sector.tanks_fire_from_afar();
            let shelled = |(_, event): (EventId, &crate::Happening)| {
                matches!(event.what, What::TanksShell(_))
            };
            let fires = sector.trace.all().any(shelled);
            let morale = sector.units[1].platoons[2].morale;
            assert_eq!(morale != frightened, fires);
            *(if fires { &mut fired } else { &mut silent }) += 1;
        }
        assert!(fired > 0 && silent > 0, "{fired} {silent}");
    }

    #[test]
    fn tanks_dont_frighten_a_platoon_with_a_gun_or_one_fought_man_by_man() {
        let left = |change: fn(&mut Sector)| {
            let mut sector = sector(true, 900.0);
            change(&mut sector);
            let before = sector.units[1].platoons[2].morale.left();
            sector.tanks_frighten((1, 2), 0);
            sector.units[1].platoons[2].morale.left() / before
        };
        assert!(left(|_| {}) < 0.91);
        assert_eq!(left(|sector| sector.tank_guns[0].1.lost = false), 1.0);
        assert_eq!(
            left(|sector| sector.units[1].platoons[2].by_hand = true),
            1.0
        );
    }

    #[test]
    fn their_shells_fall_among_men_who_fight_one_by_one() {
        let mut sector = sector(true, 900.0);
        let platoon = &mut sector.units[1].platoons[2];
        platoon.by_hand = true;
        let at = platoon.at;
        assert_eq!(fallen_in_an_hour(&mut sector), 0);
        let shells = std::mem::take(&mut sector.far_shells);
        // Each of ten tanks fires about every 11 seconds close by, and every 31 from here.
        assert!((1_050..1_300).contains(&shells.len()), "{}", shells.len());
        let is_there = |shell: &FarShell| shell.to.distance(at) < 80.0;
        assert!(shells.iter().all(|it| is_there(it) && it.bursts.is_some()));
    }

    #[test]
    fn a_gun_shells_men_it_sees_whether_they_fight_or_not() {
        for fights in [false, true] {
            let mut sector = sector(fights, 1_500.0);
            let from = sector.tank_guns[0].0;
            let left = |sector: &Sector| match &sector.units[1].platoons[2].fight {
                Some(fight) => fight.soviets_left().0,
                None => sector.army.groups[1].men,
            };
            for _ in 0..200 {
                assert!(
                    left(&sector) == 0
                        || sector.gun_shells_infantry(from, (5.0, 1.0), Who::Platoon(0, 0))
                );
            }
            assert!(left(&sector) < 50, "{fights}");
            assert_eq!(sector.army.groups[0].men, 100);
        }
        let mut sector = sector(true, 1_500.0);
        sector.units[1].platoons[2].by_hand = true;
        let from = sector.tank_guns[0].0;
        assert!(!sector.gun_shells_infantry(from, (5.0, 1.0), Who::Platoon(0, 0)));
    }

    #[test]
    fn a_shell_fired_in_one_fight_bursts_in_the_next() {
        let mut front = crate::Front::new(1);
        front.take(Seat::Platoon(1, 2));
        let site = *front.site();
        let player = front.war().battle().leader().spot;
        let fired = front.sector.tanks_shell(0, (1, 2));
        front.sector.far_shells = vec![FarShell {
            from: site.point(away(500.0)),
            to: site.point(player),
            bursts: Some(1.0),
            fired,
        }];
        // It comes some time before the sector goes on.
        for _ in 0..UnitBattle::PIECE {
            front.far_shells_arrive();
            front.sector.steps += 1;
        }
        let battle = front.war().battle();
        assert_eq!(battle.shots().len(), 1);
        let Blow::Bursts(at, throws) = battle.crossfire.strikes[0] else {
            panic!("it bursts");
        };
        assert!(at.distance(player) < 0.1 && throws == 1.0);
        assert_eq!(front.sector.trace.why(Thing::UnderFire), [fired]);
    }

    #[test]
    fn whoever_a_shell_from_another_fight_hits_falls_because_of_it() {
        let mut front = crate::Front::new(1);
        front.take(Seat::Platoon(1, 2));
        let site = *front.site();
        let fired = front.sector.tanks_shell(0, (1, 2));
        let shell = FarShell {
            from: site.point(away(500.0)),
            to: site.point(front.war().battle().leader().spot),
            bursts: Some(3.0),
            fired,
        };
        for _ in 0..200 {
            front.sector.far_shells = vec![shell; 5];
            front.step();
        }
        let trace = &front.sector.trace;
        let hit = trace.effects(fired).map(|id| trace.get(id).what);
        let hit: Vec<What> = hit.collect();
        assert!(hit.iter().any(|it| matches!(it, What::Fares { .. })));
        assert!(hit.contains(&What::LeaderFalls));
    }

    #[test]
    fn a_platoon_counts_the_shells_that_hit_it_once() {
        let mut sector = sector(true, 900.0);
        let us = Who::Platoon(1, 2);
        sector.platoon_fares((1, 2), &[]);
        let fired = sector.tanks_shell(0, (1, 2));
        sector.trace.is_also_because(Thing::Shelled(us), fired);
        assert_eq!(sector.platoon_fares((1, 2), &[]), None);
        for causes in [vec![fired], vec![]] {
            sector.units[1].platoons[2].men -= 1;
            let lost = sector.platoon_fares((1, 2), &[]).unwrap();
            assert_eq!(sector.trace.get(lost).causes, causes);
        }
    }
}
