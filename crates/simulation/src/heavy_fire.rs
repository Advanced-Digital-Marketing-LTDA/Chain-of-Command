//! Tanks and anti-tank guns fire at anyone they see within a kilometre, also in other fights.

use crate::battle::{Battle, Event, Shot, Weapon};
use crate::day::is_dark;
use crate::ground::hit_by_shells;
use crate::neighbours::Fight;
use crate::sector::{IN_THE_DARK, PART_OF_A_TRENCH, Sector};
use crate::tank::{CANNON_MISSES_BY, CANNON_RELOAD, Model, SMALL_SHELL};
use crate::terrain::Point;
use crate::trace::{EventId, Thing, Who};
use crate::unit::Unit;
use crate::unit_battle::UnitBattle;
use crate::{SeededRandom, Spot, TankGun};

/// How far they fire, in metres.
pub(crate) const FURTHEST_SHELL: f32 = 1_000.0;
/// A shell falls as close as it ever does to what it is aimed at up to here. At the furthest it falls
/// this many times further from it.
const EASY_WITHIN: f32 = 90.0;
const WIDER_AT_THE_FURTHEST: f32 = 3.0;
const SLOWER_AT_THE_FURTHEST: f32 = 3.0;
/// How far to each side and how far back a platoon is spread out from its middle, in metres.
const PLATOON_REACHES: (f32, f32) = (50.0, 15.0);

/// How far they see now.
pub(crate) fn sight(now: u64) -> f32 {
    FURTHEST_SHELL * if is_dark(now) { IN_THE_DARK } else { 1.0 }
}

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
    /// Tanks that don't fight anyone yet shell the nearest platoon that does, because its fire gives it
    /// away.
    pub(crate) fn tanks_fire_from_afar(&mut self) {
        let all = self.every_platoon();
        let fighting: Vec<(usize, usize)> =
            all.filter(|it| self.platoon(*it).is_fighting()).collect();
        if fighting.is_empty() {
            return;
        }
        let sight = sight(self.steps());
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
        let sight = sight(self.steps());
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
    use proptest::prelude::*;

    use super::*;
    use crate::battle::Fighter;
    use crate::day::NOON;
    use crate::neighbours::Stranger;
    use crate::platoon::Attackers;
    use crate::soviets::{Doing, Group};
    use crate::tactics::FinnishDrill;
    use crate::tank::{Tank, TankState};
    use crate::trace::What;
    use crate::{Land, Role, Seat};

    const HERE: Spot = Spot::new(0.0, 0.0);
    const FAR: Spot = Spot::new(0.0, 5_000.0);
    const NIGHT: u64 = crate::war::steps_in(60 * 60);
    /// Two platoons of one company. Nobody else is there.
    const FIRST: (usize, usize) = (1, 2);
    const SECOND: (usize, usize) = (1, 0);

    /// Every distance is a quarter of a metre, so that it is exact along an axis.
    fn quarters(from: i32, to: i32) -> impl Strategy<Value = f32> {
        (4 * from..=4 * to).prop_map(|it| it as f32 / 4.0)
    }

    /// Just within this, just beyond it, or anywhere up to twice as far.
    fn about(limit: f32) -> impl Strategy<Value = f32> {
        prop_oneof![
            Just(limit - 0.25),
            Just(limit + 0.25),
            quarters(0, 2 * limit as i32)
        ]
    }

    fn rarely() -> impl Strategy<Value = bool> {
        prop::bool::weighted(0.15)
    }

    fn spot() -> impl Strategy<Value = Spot> {
        (quarters(-60, 60), quarters(-60, 60)).prop_map(|(x, z)| Spot::new(x, z))
    }

    /// Whether so many of all of them are about this share, further off than chance would ever have it.
    fn is_about(many: usize, all: usize, share: f32) -> bool {
        let all = all as f32;
        let by_chance = 6.0 * (all * share * (1.0 - share)).sqrt();
        (many as f32 - all * share).abs() <= by_chance + 1.0
    }

    /// A leader who is nowhere near, then these.
    fn battle_of(men: impl IntoIterator<Item = Fighter>, tanks: Vec<Tank>) -> Battle {
        let mut battle = crate::aim::tests::alone();
        battle.fighters[0].spot = FAR;
        battle.fighters.extend(men);
        battle.tanks = tanks;
        battle
    }

    fn tank(state: TankState, model: Model, spot: Spot) -> Tank {
        let mut tank = Tank::that_stays(spot, 0);
        (tank.state, tank.model) = (state, model);
        tank
    }

    fn tanks() -> impl Strategy<Value = Vec<Tank>> {
        let states = vec![
            TankState::Attacking,
            TankState::Returning,
            TankState::Destroyed,
            TankState::Gone,
        ];
        let models = vec![Model::T26, Model::T28, Model::Vickers];
        let one = (
            prop::sample::select(states),
            prop::sample::select(models),
            spot(),
        );
        prop::collection::vec(
            one.prop_map(|(state, model, spot)| tank(state, model, spot)),
            0..4,
        )
    }

    /// Two platoons so far south of the first gun, which is lost like the other. Each has these men and
    /// may fight a group of its own. The first group has nothing but tanks and stands by the gun.
    fn sector(platoons: [(usize, f32, bool); 2], tanks: usize) -> Sector {
        let mut sector = Sector::new(1);
        sector.steps = NOON;
        for gun in &mut sector.tank_guns {
            gun.1.lost = true;
        }
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.men = 0;
        }
        let at = sector.tank_guns[0].0;
        let mut groups = vec![Group::arriving(Land::summa(), 0, tanks, at)];
        for (index, (which, (men, away, fights))) in
            [FIRST, SECOND].into_iter().zip(platoons).enumerate()
        {
            let place = Point {
                north: at.north - away,
                ..at
            };
            let platoon = &mut sector.units[which.0].platoons[which.1];
            (platoon.men, platoon.at) = (men, place);
            let mut soviets = Group::arriving(Land::summa(), 50, 0, place);
            if fights {
                let (attackers, drill) = (Attackers::new(50, 0), FinnishDrill::default());
                platoon.is_attacked_by(
                    index + 1,
                    attackers,
                    2,
                    false,
                    drill,
                    &mut SeededRandom::new(1),
                );
                soviets.fights = true;
            }
            groups.push(soviets);
        }
        sector.army.groups = groups;
        sector
    }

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

    proptest! {
        #[test]
        fn nobody_sees_as_far_in_the_dark(now in 0..2 * NOON) {
            prop_assert!(sight(now) > 0.0 && sight(now) <= FURTHEST_SHELL);
            prop_assert_eq!(sight(now) < FURTHEST_SHELL, is_dark(now));
        }

        /// Up to some distance it makes no difference, and beyond the furthest shot it gets no worse.
        #[test]
        fn further_away_shells_stray_more_and_take_longer(near in quarters(0, 1_200), further in quarters(1, 300), misses_by in quarters(1, 20)) {
            let (close, away) = (near, near + further);
            for (of_close, of_away, at_the_furthest) in [
                (takes_longer(close), takes_longer(away), SLOWER_AT_THE_FURTHEST),
                (strays(1.0, close), strays(1.0, away), WIDER_AT_THE_FURTHEST),
            ] {
                prop_assert!((1.0..=at_the_furthest).contains(&of_close));
                prop_assert_eq!(of_close == 1.0, close <= EASY_WITHIN);
                prop_assert_eq!(of_close == at_the_furthest, close >= FURTHEST_SHELL);
                let is_level = away <= EASY_WITHIN || close >= FURTHEST_SHELL;
                prop_assert_eq!(of_away > of_close, !is_level);
            }
            // Twice as wide a miss strays twice as far, and a platoon is spread out besides.
            let once = strays(misses_by, close);
            prop_assert!((strays(2.0 * misses_by, close) - 2.0 * once).abs() < 0.01);
            let (wide, deep) = lands_within(misses_by, close);
            prop_assert_eq!((wide, deep), (PLATOON_REACHES.0 + once, PLATOON_REACHES.1 + once));
            prop_assert!((falls_over(misses_by, close) - 2.0 * wide * 2.0 * deep).abs() < 0.1);
        }

        #[test]
        fn a_shell_falls_around_what_it_is_aimed_at(from in spot(), away in quarters(0, 1_200), misses_by in quarters(1, 20), throws in 1..30_i32, seed: u64) {
            let (at, throws) = (Spot::new(from.x + away, from.z), throws as f32 / 10.0);
            let mut battle = battle_of([], Vec::new());
            let random = &mut SeededRandom::new(seed);
            (0..80).for_each(|_| battle.fires_a_shell((from, at), (misses_by, throws), NOON, random));
            let within = strays(misses_by, away);
            prop_assert!(battle.shots.iter().all(|shot| (shot.from, shot.weapon, shot.at) == (from, Weapon::Cannon, NOON)));
            let bursts = battle.shots.iter().map(|shot| (None, Blow::Bursts(shot.to, throws)));
            prop_assert_eq!(&battle.crossfire.heavy, &bursts.collect::<Vec<_>>());
            for off in [
                battle.shots.iter().map(|shot| shot.to.x - at.x).collect::<Vec<f32>>(),
                battle.shots.iter().map(|shot| shot.to.z - at.z).collect(),
            ] {
                let least = off.iter().copied().fold(f32::INFINITY, f32::min);
                let most = off.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                prop_assert!(-within - 0.01 <= least && most <= within + 0.01);
                // They fall on every side, some of them far off.
                prop_assert!(least < -within / 2.0 && most > within / 2.0, "{} {}", least, most);
            }
        }

        /// Whichever fight he is in, as long as someone can see him there.
        #[test]
        fn the_nearest_enemy_in_sight_is_shelled(
            men in prop::collection::vec((quarters(0, 150), any::<bool>(), any::<bool>(), (rarely(), rarely(), any::<bool>(), any::<bool>())), 0..8),
            for_a_soviet: bool, is_night: bool, (least, most) in (quarters(0, 60), quarters(60, 150)),
        ) {
            let now = if is_night { 0 } else { NOON };
            let mut battle = battle_of([], Vec::new());
            battle.sees_the_clock(now);
            battle.down[1] = true;
            for (away, is_soviet, is_here, (fallen, is_gone, keeps_down, flashes)) in &men {
                let place = Spot::new(*away, 0.0);
                if *is_here {
                    let role = if *is_soviet { Role::Soviet(0) } else { Role::Finn(usize::from(*keeps_down)) };
                    let mut man = Fighter::new(role, place, 0);
                    if *is_gone {
                        man.is_nobody();
                    }
                    man.fallen = *fallen;
                    man.flashes_until = now + u64::from(*flashes);
                    battle.fighters.push(man);
                } else {
                    let mut man = Stranger::in_the_open(place, *is_soviet);
                    man.keeps_down = *keeps_down;
                    man.seen_within = if *flashes { f32::INFINITY } else { 40.0 };
                    battle.crossfire.strangers.push(man);
                }
            }
            let at_night = FURTHEST_SHELL.min(crate::battle::FURTHEST_SHOT * IN_THE_DARK);
            let is_seen = |man: &&(f32, bool, bool, (bool, bool, bool, bool))| {
                let (away, is_soviet, is_here, (fallen, is_gone, keeps_down, flashes)) = **man;
                let sees_within = match (is_here, flashes) {
                    (_, true) => f32::INFINITY,
                    (true, false) if is_night => at_night,
                    (true, false) => f32::INFINITY,
                    (false, false) => 40.0,
                };
                let is_there = !is_here || !fallen && !is_gone;
                let hides = keeps_down && !(is_here && is_soviet);
                is_there && !hides && is_soviet != for_a_soviet && away <= sees_within && (least..=most).contains(&away)
            };
            let nearest = men.iter().filter(is_seen).map(|man| man.0).min_by(f32::total_cmp);
            let found = battle.nearest_soft_target(HERE, for_a_soviet, least..=most);
            prop_assert_eq!(found, nearest.map(|away| Spot::new(away, 0.0)));
        }

        #[test]
        fn the_nearest_hard_target_that_is_meant_is_found(
            all in prop::collection::vec((0..3_usize, any::<bool>(), quarters(0, 1_200)), 0..6), guns: bool, within in quarters(0, 1_200),
        ) {
            let mut battle = battle_of([], Vec::new());
            let hard = all.iter().enumerate().map(|(index, (fight, is_gun, away))| {
                let what = if *is_gun { Hard::Gun } else { Hard::Tank(index, Model::T26) };
                (Fight::Neighbour(*fight), what, Spot::new(0.0, *away))
            });
            battle.crossfire.hard = hard.collect();
            let is_meant = |what: Hard, spot: Spot| (what == Hard::Gun) == guns && spot.z <= within;
            let found = battle.nearest_hard_target(HERE, is_meant);
            let nearest = all.iter().filter(|(_, is_gun, away)| *is_gun == guns && *away <= within);
            prop_assert_eq!(found.map(|(_, _, spot)| spot.z), nearest.map(|it| it.2).min_by(f32::total_cmp));
            prop_assert!(found.is_none_or(|it| battle.crossfire.hard.contains(&it)));
        }

        /// Each does here what it did where it was fired, and only once.
        #[test]
        fn what_other_fights_fire_strikes_this_one(
            men in prop::collection::vec((spot(), any::<bool>()), 0..8), at in spot(), throws in 1..30_i32, tanks in tanks(),
            kind in 0..5, which in 0..4_usize, has_a_gun: bool, seed: u64,
        ) {
            let men = men.iter().map(|(spot, is_soviet)| {
                Fighter::new(if *is_soviet { Role::Soviet(0) } else { Role::Finn(0) }, *spot, 0)
            });
            let mut battle = battle_of(men, tanks.clone());
            battle.works.tank_gun = has_a_gun.then(|| crate::tank_gun::at_first(Land::summa())[0].1);
            let throws = throws as f32 / 10.0;
            let (mut expected, mut events) = (battle.clone(), Vec::new());
            let random = &mut SeededRandom::new(seed);
            let blow = match kind {
                0 => {
                    expected.splinters_fly(at, throws, random);
                    Blow::Bursts(at, throws)
                }
                1 => {
                    expected.grenade_bursts(at, random);
                    Blow::Grenade(at)
                }
                2 if which < tanks.len() => {
                    expected.tanks[which].is_stopped();
                    Blow::StopsATank(which)
                }
                3 => {
                    expected.loses_the_tank_gun(&mut events);
                    Blow::HitsTheGun
                }
                _ => Blow::MissesATank,
            };
            battle.crossfire.strikes = vec![blow];
            let mut heard = Vec::new();
            battle.is_struck(&mut SeededRandom::new(seed), &mut heard);
            prop_assert_eq!(&battle, &expected);
            prop_assert_eq!(heard, events);
        }

        #[test]
        fn others_see_tanks_that_run_and_a_gun_that_has_fired(
            tanks in tanks(), gun in prop::option::of((any::<bool>(), any::<bool>())),
        ) {
            let mut battle = battle_of([], tanks.clone());
            battle.works.tank_gun = gun.map(|(has_fired, lost)| {
                let mut gun = crate::tank_gun::at_first(Land::summa())[0].1;
                if has_fired {
                    gun.fires(NOON);
                }
                gun.lost = lost;
                gun
            });
            let running = tanks.iter().enumerate().filter(|(_, tank)| tank.runs());
            let mut seen: Vec<_> = running.map(|(index, tank)| (Hard::Tank(index, tank.model), tank.spot)).collect();
            let has_a_gun = gun.is_some_and(|(_, lost)| !lost);
            prop_assert_eq!(battle.fires_far(), !seen.is_empty() || has_a_gun);
            seen.extend((gun == Some((true, false))).then_some((Hard::Gun, TankGun::SPOT)));
            prop_assert_eq!(battle.hard_targets(NOON), seen);
        }

        #[test]
        fn a_shot_belongs_to_whoever_stands_where_it_was_fired(
            tanks in tanks(), men in prop::collection::vec((spot(), any::<bool>()), 0..5), which in 0..10_usize, nobody in spot(),
            off in prop::sample::select(vec![0.0, 0.25, 0.5]),
        ) {
            let men = men.iter().map(|(spot, is_soviet)| {
                Fighter::new(if *is_soviet { Role::Soviet(0) } else { Role::Finn(0) }, *spot, 0)
            });
            let battle = battle_of(men, tanks);
            let all = battle.fighters.iter().map(|man| (man.spot, man.role.is_soviet()));
            let all: Vec<_> = all.chain(battle.tanks.iter().map(|tank| (tank.spot, tank.is_soviet()))).collect();
            let from = all.get(which).map_or(nobody, |(spot, _)| Spot::new(spot.x + off, spot.z));
            let shot = Shot { from, to: FAR, weapon: Weapon::Cannon, at: NOON, ends_above: Shot::AT_THE_BELT };
            let is_soviet = all.iter().any(|(spot, is_soviet)| *is_soviet && spot.distance(from) < 0.5);
            prop_assert_eq!(battle.is_from_a_soviet(&shot), is_soviet);
        }

        /// The fire of a platoon gives it away. Only tanks that have nobody to fight shell it, while they see no
        /// enemy tank.
        #[test]
        fn waiting_tanks_shell_the_nearest_platoon_that_fights(
            seed: u64, is_night: bool, tanks in prop_oneof![1 => Just(0), 5 => 1..12_usize],
            platoons in prop::array::uniform2((prop_oneof![1 => Just(0), 5 => 1..40_usize], prop_oneof![about(400.0), about(1_000.0)], prop::bool::weighted(0.8))),
            flees in prop::array::uniform2(rarely()), (fights, retreats, sees_a_tank) in (rarely(), rarely(), rarely()),
        ) {
            const PIECES: usize = 120;
            let mut sector = sector(platoons, tanks);
            sector.steps = if is_night { 0 } else { NOON };
            sector.random = SeededRandom::new(seed);
            let from = sector.army.groups[0].at;
            sector.army.groups[0].fights = fights;
            if retreats {
                sector.army.groups[0].doing = Doing::Retreating;
            }
            if sees_a_tank {
                sector.is_lent_tanks(1, from.into());
                sector.tank_companies[0].at = from;
            }
            // Fought man by man, so that every shell is still to be seen and nobody falls here.
            for (which, flees) in [FIRST, SECOND].into_iter().zip(flees) {
                let platoon = &mut sector.units[which.0].platoons[which.1];
                (platoon.by_hand, platoon.flees) = (true, flees);
            }
            (0..PIECES).for_each(|_| sector.tanks_fire_from_afar());
            let is_target = |index: &usize| {
                let (men, away, is_fighting) = platoons[*index];
                men > 0 && is_fighting && !flees[*index] && away <= sight(sector.steps)
            };
            let nearest = [0, 1].into_iter().filter(is_target).map(|index| platoons[index].1).min_by(f32::total_cmp);
            let Some(away) = nearest.filter(|_| tanks > 0 && !fights && !retreats && !sees_a_tank) else {
                prop_assert_eq!(sector.far_shells.len(), 0);
                return Ok(());
            };
            let share = shells_in_a_piece() / takes_longer(away);
            prop_assert!(share > 0.0 && share < 1.0);
            // Close by it takes as long as where men fight one by one.
            let takes = (UnitBattle::PIECE as f32 / shells_in_a_piece()) as u64;
            prop_assert!(CANNON_RELOAD.contains(&takes));
            let shells = sector.far_shells.len();
            prop_assert!(is_about(shells, PIECES * tanks, share), "{} {}", shells, share);
            let (wide, deep) = lands_within(CANNON_MISSES_BY, away);
            for shell in &sector.far_shells {
                let (east, north) = (shell.to.east - from.east, shell.to.north - (from.north - away));
                prop_assert!(east.abs() <= wide + 0.01 && north.abs() <= deep + 0.01);
                prop_assert_eq!((shell.from, shell.bursts), (from, Some(SMALL_SHELL)));
                prop_assert!(matches!(sector.trace.get(shell.fired).what, What::TanksShell(_)));
            }
            // They fall on every side of it.
            if shells >= 60 {
                let off: Vec<f32> = sector.far_shells.iter().map(|shell| shell.to.north - (from.north - away)).collect();
                prop_assert!(off.iter().any(|it| *it > deep / 3.0) && off.iter().any(|it| *it < -deep / 3.0));
                let off: Vec<f32> = sector.far_shells.iter().map(|shell| shell.to.east - from.east).collect();
                prop_assert!(off.iter().any(|it| *it > wide / 3.0) && off.iter().any(|it| *it < -wide / 3.0));
            }
        }

        /// It doesn't matter how many come. A gun by the platoon takes the fear away.
        #[test]
        fn tanks_frighten_a_platoon_without_a_gun_once(
            gun in prop::option::weighted(0.8, (prop_oneof![1 => Just(PART_OF_A_TRENCH), 3 => about(PART_OF_A_TRENCH)], rarely())), by_hand in rarely(), times in 1..4_usize,
        ) {
            let mut sector = sector([(40, 0.0, true), (0, 0.0, false)], 3);
            let at = sector.units[FIRST.0].platoons[FIRST.1].at;
            if let Some((away, lost)) = gun {
                sector.tank_guns[1] = (Point { east: at.east + away, ..at }, sector.tank_guns[1].1);
                sector.tank_guns[1].1.lost = lost;
            }
            let platoon = &mut sector.units[FIRST.0].platoons[FIRST.1];
            platoon.by_hand = by_hand;
            let calm = platoon.morale;
            (0..times).for_each(|_| sector.tanks_frighten(FIRST, 0));
            let mut frightened = calm;
            frightened.meets_tanks();
            prop_assert!(frightened.left() < calm.left());
            let has_a_gun = gun.is_some_and(|(away, lost)| !lost && away < PART_OF_A_TRENCH);
            let morale = sector.units[FIRST.0].platoons[FIRST.1].morale;
            prop_assert_eq!(morale, if by_hand || has_a_gun { calm } else { frightened });
        }

        /// The shells of tanks kill men of a platoon that the sector fights, and wear down those who are left.
        #[test]
        fn more_shells_of_tanks_cost_a_platoon_more(seed: u64, away in 50..900_i32, fights: bool) {
            const TIMES: usize = 60;
            let (mut few, mut many) = (0, 0);
            let whole = sector([(40, away as f32, fights), (30, 0.0, false)], 5);
            for (shells, lost) in [(4, &mut few), (400, &mut many)] {
                let mut sector = whole.clone();
                sector.random = SeededRandom::new(seed);
                let from = sector.army.groups[0].at;
                let fresh = sector.units[FIRST.0].platoons[FIRST.1].clone();
                for _ in 0..TIMES {
                    sector.units[FIRST.0].platoons[FIRST.1] = fresh.clone();
                    let fired = sector.tanks_shell(0, FIRST);
                    sector.is_shelled_by_tanks(FIRST, from, (shells, fired), 0);
                    let after = &sector.units[FIRST.0].platoons[FIRST.1];
                    let killed = fresh.men - after.men;
                    let mut morale = fresh.morale;
                    morale.loses(killed, fresh.men);
                    morale.is_shelled();
                    prop_assert_eq!(after.morale, morale);
                    *lost += killed;
                }
                prop_assert_eq!(sector.dead().len(), *lost);
                prop_assert_eq!(sector.units[SECOND.0].platoons[SECOND.1].men, 30);
                prop_assert!(sector.far_shells.is_empty());
            }
            prop_assert!(many > few, "{} {}", many, few);
        }

        /// It hits the nearest Soviets on foot whom someone sees, in a fight or not. Where men fight one by one,
        /// the sector doesn't shoot.
        #[test]
        fn a_gun_shells_the_nearest_men_it_sees(
            seed: u64, fights: bool, by_hand: bool, other in prop::option::of(1..200_i32), misses_by in quarters(5, 20), by_a_platoon: bool,
        ) {
            const TIMES: usize = 40;
            let mut sector = sector([(40, 100.0, fights), (0, 0.0, false)], 2);
            sector.random = SeededRandom::new(seed);
            let from = sector.army.groups[0].at;
            sector.army.groups.truncate(2);
            if let Some(away) = other {
                let at = Point { north: from.north - away as f32, ..from };
                sector.army.groups.push(Group::arriving(Land::summa(), 50, 0, at));
            }
            sector.units[FIRST.0].platoons[FIRST.1].by_hand = by_hand;
            // Nobody is left of a platoon that fought them before.
            let fight = sector.units[FIRST.0].platoons[FIRST.1].fight.clone();
            sector.units[SECOND.0].platoons[SECOND.1].fight = fight;
            let is_busy = fights && by_hand;
            let seen = [(1, 100.0)].into_iter().filter(|_| !is_busy).chain(other.map(|away| (2, away as f32)));
            let target = seen.min_by(|a, b| a.1.total_cmp(&b.1));
            let by = if by_a_platoon { Who::Platoon(FIRST.0, FIRST.1) } else { Who::Tanks(0) };
            let whole = sector.army.groups.clone();
            let fight = sector.units[FIRST.0].platoons[FIRST.1].fight.clone();
            let mut fallen = 0;
            for _ in 0..TIMES {
                sector.army.groups.clone_from(&whole);
                sector.units[FIRST.0].platoons[FIRST.1].fight.clone_from(&fight);
                prop_assert_eq!(sector.gun_shells_infantry(from, (misses_by, 3.0), by), target.is_some());
                let left = sector.army.groups.iter().map(|group| group.men).collect::<Vec<_>>();
                let in_the_fight = sector.units[FIRST.0].platoons[FIRST.1].fight.as_ref().map(|it| it.soviets_left().0);
                let is_met = target.is_some_and(|(group, _)| group == 1) && fights;
                for (group, men) in left.iter().enumerate() {
                    let is_hit = target.is_some_and(|it| it.0 == group) && !is_met;
                    prop_assert!(*men == whole[group].men || is_hit && *men < whole[group].men);
                    fallen += whole[group].men - men;
                }
                if let Some(men) = in_the_fight {
                    prop_assert!(men == 50 || is_met);
                    fallen += 50 - men;
                }
            }
            prop_assert_eq!(sector.far_shells.len(), if target.is_some() { TIMES } else { 0 });
            if let Some((group, away)) = target {
                let shell = sector.far_shells[0];
                prop_assert_eq!((shell.from, shell.to, shell.bursts), (from, whole[group].at, None));
                let what = sector.trace.get(shell.fired).what;
                prop_assert_eq!(what, if by_a_platoon { What::TankGunFires } else { What::TanksShell(Who::Soviets(group)) });
                if !(fights && group == 1) {
                    let share = hit_by_shells(whole[group].footing().shells, 9.0, falls_over(misses_by, away));
                    prop_assert!(is_about(fallen, TIMES * 50, share), "{} {}", fallen, share);
                    // Each of them lies there.
                    prop_assert_eq!(sector.dead().len(), fallen);
                }
                prop_assert!(fallen > 0);
            }
        }

        /// It comes some time before the sector goes on, and whoever is close is under fire because of it.
        #[test]
        fn a_shell_fired_in_one_fight_bursts_in_the_next(seed: u64, off in spot(), away in 0..3, throws in 5..30_i32, bursts: bool) {
            let mut front = crate::Front::new(1);
            front.take(Seat::Platoon(1, 2));
            front.random = SeededRandom::new(seed);
            let site = *front.site();
            let leader = front.war().battle().leader().spot;
            let to = Spot::new(leader.x + off.x + 1_000.0 * away as f32, leader.z + off.z);
            let throws = throws as f32 / 10.0;
            let fired = front.sector.tanks_shell(0, (1, 2));
            let shell = FarShell { from: site.point(FAR), to: site.point(to), bursts: bursts.then_some(throws), fired };
            front.sector.far_shells = vec![shell];
            for _ in front.sector.steps % UnitBattle::PIECE..UnitBattle::PIECE {
                front.far_shells_arrive();
                front.sector.steps += 1;
            }
            prop_assert!(front.sector.far_shells.is_empty());
            let battle = front.war().battle();
            prop_assert_eq!(battle.shots().len(), 1);
            prop_assert!(battle.shots()[0].to.distance(to) < 0.1);
            prop_assert_eq!(battle.crossfire.strikes.len(), usize::from(bursts));
            for strike in &battle.crossfire.strikes {
                prop_assert!(matches!(strike, Blow::Bursts(at, far) if at.distance(to) < 0.1 && *far == throws));
            }
            let is_close = bursts && battle.splinters_reach(battle.shots()[0].to, throws);
            prop_assert_eq!(front.sector.trace.why(Thing::UnderFire), if is_close { vec![fired] } else { vec![] });
        }

        /// Everything that shells of another fight do to the player's platoon is traced back to them.
        #[test]
        fn whoever_a_shell_from_another_fight_hits_falls_because_of_it(seed: u64, throws in 20..40_i32) {
            let mut front = crate::Front::new(1);
            front.take(Seat::Platoon(1, 2));
            front.random = SeededRandom::new(seed);
            let site = *front.site();
            let fired = front.sector.tanks_shell(0, (1, 2));
            let to = site.point(front.war().battle().leader().spot);
            let shell = FarShell { from: site.point(FAR), to, bursts: Some(throws as f32 / 10.0), fired };
            for _ in 0..600 {
                if front.war().battle().leader().fallen {
                    break;
                }
                front.sector.far_shells = vec![shell; 5];
                front.step();
            }
            let trace = &front.sector.trace;
            let hit: Vec<What> = trace.effects(fired).map(|id| trace.get(id).what).collect();
            prop_assert!(hit.contains(&What::LeaderFalls), "{:?}", hit);
        }

        /// A bunker that fires gives away everyone in it.
        #[test]
        fn whoever_fires_from_a_bunker_is_seen_at_night(away in prop::option::of(5..40_i32), inside: bool, which in 0..2_usize, seed: u64) {
            let bunker = crate::ground::Works::new().bunkers()[which].spot;
            let place = if inside { bunker } else { Spot::new(bunker.x + 10.0, bunker.z) };
            let mut battle = battle_of([Fighter::new(Role::Finn(0), place, 0), Fighter::new(Role::Finn(0), bunker, 0)], Vec::new());
            battle.sees_the_clock(1);
            let soviet = |away: i32| Stranger::in_the_open(Spot::new(bunker.x, bunker.z - away as f32), true);
            battle.crossfire.strangers = away.map(soviet).into_iter().collect();
            battle.bunkers_shoot(1, &mut SeededRandom::new(seed));
            let is_given_away = battle.is_seen_within(&battle.fighters[1]) == f32::INFINITY;
            prop_assert_eq!(is_given_away, inside && away.is_some());
        }

        #[test]
        fn a_platoon_counts_the_shells_that_hit_it_once(losses in prop::collection::vec((0..4_usize, any::<bool>()), 1..8)) {
            let mut sector = sector([(40, 900.0, true), (0, 0.0, false)], 3);
            sector.platoon_fares(FIRST, &[]);
            let mut shells = Vec::new();
            for (killed, is_shelled) in losses {
                if is_shelled {
                    let fired = sector.tanks_shell(0, FIRST);
                    sector.trace.is_also_because(Thing::Shelled(Who::Platoon(FIRST.0, FIRST.1)), fired);
                    shells.push(fired);
                }
                sector.units[FIRST.0].platoons[FIRST.1].men -= killed;
                let lost = sector.platoon_fares(FIRST, &[]);
                prop_assert_eq!(lost.is_some(), killed > 0);
                if let Some(lost) = lost {
                    let causes = &sector.trace.get(lost).causes;
                    prop_assert!(shells.iter().rev().take(causes.len()).all(|it| causes.contains(it)));
                    prop_assert_eq!(causes.is_empty(), shells.is_empty());
                    shells.clear();
                }
            }
        }
    }
}
