//! The fights around the player's own. Within about 1 km everyone in them is real, and whoever is in
//! reach of another fight shoots into it.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::battle::{
    AIMED, BURST, Battle, Event, FINDS_HIDDEN_WITHIN, FINNISH_AIM, FLASHES, FURTHEST_SHOT, Fighter,
    MACHINE_GUN_RELOAD, NEXT_ROUND, REAR, SOVIET_AIM, SPRAYED, SWEPT, Shot, Weapon, along_the_line,
    closeness, nearest_where,
};
use crate::bullet::{Body, Muzzle};
use crate::ground::{Bunker, LINE};
use crate::heavy_fire::{Blow, FURTHEST_SHELL, Hard};
use crate::nerves::Nerves;
use crate::platoon::{ATTACK_BREAKS_AT, Outcome, Underway, Watched};
use crate::ranks::Placed;
use crate::ranks::left_in;
use crate::scene::Wreck;
use crate::sight::{Eyes, Shown};
use crate::skill::{FINNS_SHOOT, SOVIETS_SHOOT};
use crate::suppression::Scare;
use crate::tank::{Tank, TankState};
use crate::terrain::Point;
use crate::trace::{EventId, Thing, Who};
use crate::unit_battle::ATTACKS_START_AT;
use crate::war::steps_in;
use crate::weather::Sight;
use crate::wounds::{HitBy, Part};
use crate::{Front, SeededRandom, Side, Site, Spot, UnitBattle, War, Works};

/// Fights begin to be real this close to the player, and stop being it this far away, in metres.
pub(crate) const REAL_WITHIN: f32 = 1_000.0;
pub(crate) const REAL_UNTIL: f32 = 1_200.0;
/// An attack that has got nowhere after this long is called off.
const GIVES_UP_AFTER: u64 = steps_in(30 * 60);
/// A platoon that attacks shoots from this far away, until this many Soviets for each of its men are
/// left or it has shot for this long. Then it goes in.
const SHOOTS_FROM: f32 = 55.0;
/// At night they have to come closer to see anyone.
const SHOOTS_FROM_AT_NIGHT: f32 = 45.0;
const STORMS_AGAINST: f32 = 0.3;
const SHOOTS_FOR: u64 = steps_in(5 * 60);
/// The leader of a platoon that attacks stays this far behind the place it goes for.
const LEADS_FROM: f32 = 20.0;

/// Someone in another fight, measured from this one's ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stranger {
    /// Which fight and who in it.
    who: (Fight, usize),
    pub spot: Spot,
    /// How far he gets in a step.
    pub moves: Spot,
    pub is_soviet: bool,
    /// Whether he can hardly be seen.
    pub keeps_down: bool,
    /// How far off anyone sees him, if he doesn't keep down.
    pub seen_within: f32,
    /// How much of the chance to be hit his cover leaves.
    pub exposed: f32,
    /// How far above the ground his feet and his head are.
    pub reaches: (f32, f32),
    /// How much higher he stands than the ground was before anyone dug there.
    pub floor: f32,
    /// Whether he is in a trench or a bunker.
    pub is_dug_in: bool,
    /// How good he is hand to hand.
    pub wrestles: f32,
}

impl Stranger {
    /// What others can see of him.
    pub(crate) fn shows(&self) -> Shown {
        Shown {
            spot: self.spot,
            tall: self.reaches.1 - self.reaches.0,
            stands_at: Some(self.floor),
        }
    }
}

#[cfg(test)]
impl Stranger {
    pub(crate) fn in_the_open(spot: Spot, is_soviet: bool) -> Self {
        Self {
            who: (Fight::Neighbour(0), 0),
            spot,
            moves: Spot::new(0.0, 0.0),
            is_soviet,
            keeps_down: false,
            seen_within: f32::INFINITY,
            exposed: 1.0,
            reaches: (0.0, 1.75),
            floor: 0.0,
            is_dug_in: false,
            wrestles: 1.0,
        }
    }
}

/// One of the fights that are fought man by man.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fight {
    OfThePlayer,
    Neighbour(usize),
    /// Men who belong to no platoon's fight.
    Band(usize),
}

/// What a shot does to whoever it was meant for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Harm {
    There(Part),
    /// He has lost hand to hand.
    Falls,
}

/// Everyone in reach who belongs to other fights, and what is on its way to them and from them. It is
/// only filled while they shoot.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Crossfire {
    pub strangers: Vec<Stranger>,
    /// Shots at them, by their place in that list.
    pub away: Vec<(usize, Harm)>,
    /// Those of them whom bullets have only just missed.
    pub scares: Vec<(usize, Scare)>,
    /// Shots from there at this fight's own men, until its next step.
    pub comes: Vec<(usize, Harm)>,
    /// Tanks and guns in other fights, for whoever can harm them.
    pub hard: Vec<(Fight, Hard, Spot)>,
    /// What tanks and guns here fire so far. Without a fight that it is meant for, it bursts wherever it
    /// falls.
    pub heavy: Vec<(Option<Fight>, Blow)>,
    /// The same from other fights at this one, until its next step.
    pub strikes: Vec<Blow>,
}

/// The ground that the men and tanks of a fight are on, wherever they have gone.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    from: Spot,
    to: Spot,
}

impl Bounds {
    fn around(battle: &Battle) -> Self {
        let (men, tanks) = (battle.men_left(), battle.tanks_left());
        let mut all = Self {
            from: Spot::new(0.0, 0.0),
            to: Spot::new(0.0, 0.0),
        };
        for spot in men.map(|man| man.spot).chain(tanks.map(|tank| tank.spot)) {
            all.from = Spot::new(all.from.x.min(spot.x), all.from.z.min(spot.z));
            all.to = Spot::new(all.to.x.max(spot.x), all.to.z.max(spot.z));
        }
        all
    }

    fn wider_by(self, metres: f32) -> Self {
        Self {
            from: Spot::new(self.from.x - metres, self.from.z - metres),
            to: Spot::new(self.to.x + metres, self.to.z + metres),
        }
    }

    fn contain(self, spot: Spot) -> bool {
        (self.from.x..=self.to.x).contains(&spot.x) && (self.from.z..=self.to.z).contains(&spot.z)
    }

    /// How far its furthest corner is from the middle of the line there.
    fn furthest(self) -> f32 {
        let middle = Spot::new(0.0, LINE);
        let corners = [
            self.from,
            self.to,
            Spot::new(self.from.x, self.to.z),
            Spot::new(self.to.x, self.from.z),
        ];
        let away = corners.map(|corner| corner.distance(middle));
        away.into_iter().fold(0.0, f32::max)
    }
}

/// A fight close to the player's, man by man.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Neighbour {
    /// The company of its platoon, and which one that is.
    platoon: (usize, usize),
    /// Whom it fights.
    group: usize,
    site: Site,
    battle: Battle,
    attacks: bool,
    /// Whether its men go in, instead of shooting from close by.
    storms: bool,
    began_at: u64,
    withdraws: bool,
    outcome: Option<Outcome>,
}

impl Battle {
    /// The nearest enemy in another fight who can be seen from here.
    pub(crate) fn nearest_stranger(
        &self,
        for_a_soviet: bool,
        from: impl Into<Eyes>,
        in_reach: impl Fn(Spot) -> bool,
    ) -> Option<(usize, f32)> {
        let eyes = from.into();
        let strangers = &self.crossfire.strangers;
        let away = |index: usize| strangers[index].spot.distance(eyes.spot);
        let close = (0..strangers.len()).filter(|index| {
            let (it, away) = (&strangers[*index], away(*index));
            let is_near = away <= it.seen_within && (!it.keeps_down || away <= FINDS_HIDDEN_WITHIN);
            it.is_soviet != for_a_soviet && is_near && away < FURTHEST_SHOT
        });
        let is_seen = |index: &usize| {
            let it = &strangers[*index];
            in_reach(it.spot) && self.sees(eyes, it.shows())
        };
        nearest_where(close, away, is_seen).map(|index| (index, away(index)))
    }

    /// The Soviet of another fight who is nearest to this spot, whether he is seen or not.
    pub(crate) fn nearest_soviet_stranger(&self, spot: Spot) -> Option<(usize, f32)> {
        let all = self.crossfire.strangers.iter().enumerate();
        let away = all.filter(|(_, it)| it.is_soviet);
        let away = away.map(|(index, it)| (index, it.spot.distance(spot)));
        away.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whoever this man sees in another fight, if he is closer than the enemy in his own.
    pub(crate) fn stranger_before(
        &self,
        man: &Fighter,
        own: Option<usize>,
        muzzle: &Muzzle,
    ) -> Option<(usize, f32)> {
        let own = own.map(|it| self.fighters[it].spot.distance(man.spot));
        let is_closer = |(_, away): &(usize, f32)| own.is_none_or(|own| *away < own);
        let is_clear = |spot| self.has_a_clear_shot(muzzle, spot);
        let is_soviet = man.role.is_soviet();
        let nearest = self.nearest_stranger(is_soviet, self.eyes_of(man), |_| true);
        let nearest = nearest.filter(is_closer)?;
        if is_clear(self.crossfire.strangers[nearest.0].spot) {
            return Some(nearest);
        }
        self.nearest_stranger(is_soviet, self.eyes_of(man), is_clear)
            .filter(is_closer)
    }

    /// He shoots at someone in another fight, as he would at anyone in his own.
    pub(crate) fn fires_at_a_stranger(
        &mut self,
        index: usize,
        at: usize,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let man = self.fighters[index];
        let muzzle = self.muzzle_of(index);
        let there = self.crossfire.strangers[at].spot;
        self.fighters[index].heading = man.spot.heading_to(there);
        if man.kit.arm.is_automatic() && there.distance(man.spot) <= man.drill.bursts_reach() {
            if !self.has_a_burst(index) {
                return;
            }
            self.fighters[index].ready_at = now + random.pick(MACHINE_GUN_RELOAD);
            self.fighters[index].flashes_until = now + FLASHES;
            let aim = FINNISH_AIM / FINNS_SHOOT * man.fires_bursts();
            self.gunner_learns(index);
            self.fires_a_burst_at_strangers(&muzzle, at, aim, now, random);
            return;
        }
        if !self.has_a_round(index, now) {
            return;
        }
        let next = random.pick(NEXT_ROUND) as f32 * man.kit.arm.takes();
        self.fires(index, now, Some(next as u64));
        let aim = if man.role.is_soviet() {
            SOVIET_AIM / SOVIETS_SHOOT
        } else {
            FINNISH_AIM / FINNS_SHOOT * AIMED
        };
        self.shoots_at_a_stranger(&muzzle, at, aim * man.shoots(), now, random);
    }

    /// A machine gun sweeps someone in another fight and whoever is close to him there.
    pub(crate) fn fires_a_burst_at_strangers(
        &mut self,
        from: &Muzzle,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let target = self.crossfire.strangers[at];
        self.is_seen_firing_at(from.spot, target.spot, Weapon::MachineGun, now);
        let all = self.crossfire.strangers.iter().enumerate();
        let swept = all.filter(|(_, it)| {
            it.is_soviet == target.is_soviet
                && it.spot.distance(target.spot) <= SWEPT
                && (it.spot == target.spot || self.has_a_clear_shot(from, it.spot))
        });
        let swept: Vec<usize> = swept.map(|(index, _)| index).collect();
        for _ in 0..BURST {
            let man = swept[random.pick(0..=swept.len() as u64 - 1) as usize];
            self.may_hit_a_stranger(from, man, aim * SPRAYED, now, random);
        }
    }

    /// One aimed shot at someone in another fight.
    pub(crate) fn shoots_at_a_stranger(
        &mut self,
        from: &Muzzle,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let there = self.crossfire.strangers[at].spot;
        self.is_seen_firing_at(from.spot, there, Weapon::Rifle, now);
        self.may_hit_a_stranger(from, at, aim, now, random);
    }

    fn is_seen_firing_at(&mut self, from: Spot, to: Spot, weapon: Weapon, at: u64) {
        self.shots.push(Shot {
            from,
            to,
            weapon,
            at,
            ends_above: Shot::AT_THE_BELT,
        });
    }

    fn may_hit_a_stranger(
        &mut self,
        from: &Muzzle,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let target = self.crossfire.strangers[at];
        let falls = aim * closeness(from.spot.distance(target.spot)) * target.exposed;
        let body = Body {
            spot: target.spot,
            moves: target.moves,
            reaches: target.reaches,
        };
        self.lets_fly(from, &body, falls, now, random);
    }

    /// Whoever was shot at from other fights may be hit.
    pub(crate) fn is_hit_from_other_fights(&mut self, random: &mut SeededRandom) {
        for (man, harm) in std::mem::take(&mut self.crossfire.comes) {
            let man = &mut self.fighters[man];
            match harm {
                _ if man.fallen => {}
                Harm::There(part) => man.is_hit(part, HitBy::Bullet, random),
                Harm::Falls => man.loses_hand_to_hand(),
            }
        }
    }

    /// Those here who someone in a fight on `to` could see and shoot at.
    fn strangers_for<'a>(
        &'a self,
        fight: Fight,
        (from, to): (&'a Site, &'a Site),
        now: u64,
        near: Bounds,
    ) -> impl Iterator<Item = Stranger> + 'a {
        let men = self.fighters().iter().enumerate();
        men.filter_map(move |(index, man)| {
            let is_soviet = man.role.is_soviet();
            if man.fallen || !man.is_here() {
                return None;
            }
            let spot = from.moved(man.spot, to);
            let was = from.moved(man.was, to);
            near.contain(spot).then(|| Stranger {
                who: (fight, index),
                spot,
                moves: Spot::new(spot.x - was.x, spot.z - was.z),
                is_soviet,
                keeps_down: self.keeps_down(man),
                seen_within: self.is_seen_within(man),
                exposed: self.exposed(man, now),
                reaches: self.reaches_from_to(man),
                floor: self.floor(man.spot),
                is_dug_in: self.works.is_dug_in(man.spot),
                wrestles: man.wrestles(),
            })
        })
    }
}

impl Battle {
    /// Every squad goes for its part of the line there, side by side.
    fn squads_attack(&mut self, z: f32) {
        const CLOSER: f32 = 2.0 / 3.0;
        for squad in 0..self.squads() {
            let x = along_the_line(squad, self.squads()) * CLOSER;
            self.attack(squad, Spot::new(x, z));
        }
    }
}

fn shoots_from(sight: Sight) -> f32 {
    let far = if sight.dark {
        SHOOTS_FROM_AT_NIGHT
    } else {
        SHOOTS_FROM
    };
    far.min(sight.visibility)
}

impl Neighbour {
    pub fn site(&self) -> &Site {
        &self.site
    }

    pub fn battle(&self) -> &Battle {
        &self.battle
    }

    pub(crate) fn battle_mut(&mut self) -> &mut Battle {
        &mut self.battle
    }

    /// Both sides of it, by their numbers in the sector.
    pub(crate) fn who(&self) -> [(Side, usize); 2] {
        let (unit, index) = self.platoon;
        let platoon = unit * crate::PLATOONS + index;
        [(Side::Soviets, self.group), (Side::Finns, platoon)]
    }

    fn begins(
        (platoon, group, site): ((usize, usize), usize, Site),
        works: Works,
        (mut battle, underway): (Battle, Underway),
        now: u64,
        random: &mut SeededRandom,
    ) -> Self {
        battle.works = works;
        battle.forms_up();
        let attacks = underway.attacks;
        if attacks {
            let there = Spot::new(0.0, LINE - underway.distance);
            battle.will_meet(now, underway.soviets, there);
            let closes_in = (there.z + shoots_from(battle.sight(now))).min(LINE);
            battle.squads_attack(closes_in);
        } else {
            battle.has_dug(underway.dug);
            battle.will_be_attacked(now, underway.soviets);
        }
        battle.step(now, random);
        let closer = if attacks {
            0.0
        } else {
            (ATTACKS_START_AT - underway.distance).max(0.0)
        };
        battle.has_gone_on(underway.left, closer);
        Self {
            platoon,
            group,
            site,
            battle,
            attacks,
            storms: false,
            began_at: now,
            withdraws: false,
            outcome: None,
        }
    }

    /// Everything there goes on by one step.
    fn step(&mut self, now: u64, random: &mut SeededRandom) {
        if self.attacks {
            let stops = if self.storms {
                LEADS_FROM
            } else {
                shoots_from(self.battle.sight(now))
            };
            let is_there = self.battle.leader().spot.z < self.goes_for() + stops;
            let ahead = if is_there { 0.0 } else { -1.0 };
            self.battle.leader_walks(Spot::new(0.0, ahead));
        }
        if self.attacks && !self.storms && self.is_time_to_storm(now) {
            self.storms = true;
            self.battle.squads_attack(self.goes_for());
        }
        if self.attacks && !self.storms && now.is_multiple_of(u64::from(War::STEPS_PER_SECOND)) {
            self.battle.squads_close_in(self.goes_for());
        }
        if !self.attacks && now.is_multiple_of(u64::from(War::STEPS_PER_SECOND)) {
            self.battle.squads_decide();
        }
        let events = self.battle.step(now, random);
        let lost = self.battle.losses() as f32 / self.battle.finns() as f32;
        let outcome = if self.battle.is_broken_through() || self.battle.alive() == 0 {
            Outcome::Overrun
        } else if events.contains(&Event::AttackBeaten) {
            Outcome::Won
        } else if self.attacks && (lost >= ATTACK_BREAKS_AT || self.takes_too_long(now))
            || self.withdraws && self.is_away()
        {
            Outcome::LetGo
        } else {
            return;
        };
        self.outcome.get_or_insert(outcome);
    }

    /// Whether enough of the Soviets have fallen to go in, or nothing more comes of waiting.
    fn is_time_to_storm(&self, now: u64) -> bool {
        let (left, _) = self.battle.wave_left();
        let finns = self.battle.alive() as f32;
        (left as f32) < finns * STORMS_AGAINST || now >= self.began_at + SHOOTS_FOR
    }

    fn goes_for(&self) -> f32 {
        self.battle.waits_at().map_or(LINE, |there| there.z)
    }

    fn takes_too_long(&self, now: u64) -> bool {
        now >= self.began_at + GIVES_UP_AFTER
    }

    fn is_away(&self) -> bool {
        self.attacks || self.battle.middle().z >= REAR - LEADS_FROM
    }

    /// It breaks off, once.
    fn goes_back(&mut self) {
        if !self.withdraws {
            self.withdraws = true;
            self.battle.withdraw();
        }
    }

    /// What the sector has to know of it.
    fn goes(&self) -> Watched {
        let (men, tanks) = self.battle.wave_left();
        let bunkers = self.battle.works().bunkers().iter();
        let (lost, standing): (Vec<&Bunker>, Vec<&Bunker>) = bunkers.partition(|it| it.destroyed);
        Watched {
            attacks: self.attacks,
            finns: self.battle.alive(),
            soviets: men,
            tanks,
            bunkers: standing.len(),
            blown_up: lost.iter().filter(|it| it.is_blown_up).count(),
            outcome: self.outcome,
            flees: self.battle.has_run(),
            withdraws: self.withdraws,
        }
    }
}

impl Front {
    /// Fights close to the player's own, where everyone is real.
    pub fn neighbours(&self) -> &[Neighbour] {
        &self.neighbours
    }

    pub(crate) fn player_at(&self) -> Point {
        self.site().point(self.war().battle().player().spot)
    }

    /// Fights that are over or far away aren't fought man by man anymore.
    pub(crate) fn leaves_old_neighbours(&mut self) {
        let here = self.player_at();
        for index in (0..self.neighbours.len()).rev() {
            let it = &self.neighbours[index];
            if !self.sector.is_watched(it.platoon) {
                self.neighbour_is_over(index);
            } else if it.site.line().distance(here) > REAL_UNTIL {
                self.sector.stops_watching(it.platoon);
                self.neighbour_is_over(index);
            } else if self.sector.is_told_to_leave(it.platoon) {
                self.neighbours[index].goes_back();
            }
        }
    }

    /// Fights that have come close are fought man by man from now on.
    pub(crate) fn looks_for_neighbours(&mut self) {
        let here = self.player_at();
        for platoon in self.sector.fights_within(REAL_WITHIN, here) {
            self.neighbour_begins(platoon);
        }
    }

    fn neighbour_begins(&mut self, platoon: (usize, usize)) {
        let (line, faces) = self.sector.where_it_fights(platoon);
        let group = self.sector.whom_it_fights(platoon);
        let underway = self.sector.watches(platoon);
        let site = if underway.attacks {
            Site::in_the_country(self.sector.land, line, faces)
        } else {
            self.ground_facing(line, faces)
        };
        let mut works = self.works_on(site);
        works.has_bunkers(underway.bunkers);
        works.tank_gun = self.sector.tank_gun_at(line).filter(|_| site.is_built);
        let its = self.sector.platoon(platoon);
        let nerves = Nerves::new(
            self.sector.usual_morale_of(platoon.0),
            self.sector.units()[platoon.0].regard.fear,
        );
        let mut battle = Battle::in_the_sector(its.men(), its.morale, nerves, &mut self.random);
        battle.has_only(self.sector.fire_of(platoon));
        battle.knows_its_jobs(its.gunners.craft, its.on_the_radio);
        battle.rations = self.sector.rounds_for(platoon);
        let now = self.sector.steps();
        let mut new = Neighbour::begins(
            (platoon, group, site),
            works,
            (battle, underway),
            now,
            &mut self.random,
        );
        for who in new.who() {
            if let Some((men, tanks)) = self.takes_from_the_ranks(who) {
                let spots =
                    |all: Vec<Placed>| all.into_iter().map(|(person, at)| (person, site.spot(at)));
                let (men, tanks): (Vec<_>, Vec<_>) = (spots(men).collect(), spots(tanks).collect());
                new.battle.begins_from(who.0, (&men, &tanks));
            }
        }
        if self.sector.is_told_to_leave(platoon) {
            new.goes_back();
        }
        self.neighbours.push(new);
    }

    /// What is left of it stays where it is.
    fn neighbour_is_over(&mut self, index: usize) {
        let its = self.neighbours.remove(index);
        let (unit, platoon) = its.platoon;
        for who in [Who::Platoon(unit, platoon), Who::Soviets(its.group)] {
            self.sector.gunners_know(who, &its.battle);
        }
        let number = unit * crate::PLATOONS + platoon;
        self.leave_the_fight(Some(its.group), number, left_in(&its.battle, &its.site));
        self.leaves_the_fallen(&its.battle, its.site);
        self.keeps_works(its.site, its.battle.works());
    }

    /// Whoever and whatever has fallen stays where it is when its fight is over.
    pub(crate) fn leaves_the_fallen(&mut self, battle: &Battle, site: Site) {
        self.leaves_its_dead(battle, site);
        self.leaves_wrecks(battle.tanks(), site);
    }

    pub(crate) fn leaves_its_dead(&mut self, battle: &Battle, site: Site) {
        let fallen = battle.fighters().iter().filter(|man| man.fallen);
        let fallen = fallen.map(|man| {
            let at = site.point(man.spot);
            (man.role.is_soviet(), man.person, at)
        });
        self.sector.lie_where_they_fell(fallen);
    }

    /// Whatever is destroyed stays where it is when its fight is over.
    pub(crate) fn leaves_wrecks(&mut self, tanks: &[Tank], site: Site) {
        let destroyed = tanks.iter().filter(|it| it.state == TankState::Destroyed);
        for tank in destroyed {
            self.sector.dead_mut().is_wrecked(Wreck {
                person: tank.person,
                at: site.point(tank.spot),
                faces: PI - (tank.heading + site.turn()),
                model: tank.model,
            });
        }
    }

    /// The player goes somewhere else, or doesn't lead anyone, and the sector works these out again.
    pub(crate) fn leaves_the_neighbours(&mut self) {
        self.leaves_the_bands();
        for index in (0..self.neighbours.len()).rev() {
            self.sector.stops_watching(self.neighbours[index].platoon);
            self.neighbour_is_over(index);
        }
    }

    /// The sector hears how the neighbours do before it goes on.
    pub(crate) fn neighbours_tell_the_sector(&mut self) {
        if !(self.sector.steps() + 1).is_multiple_of(UnitBattle::PIECE) {
            return;
        }
        for it in &mut self.neighbours {
            self.sector
                .takes_rounds(it.platoon, it.battle.takes_stock());
            it.battle.rations = self.sector.rounds_for(it.platoon);
            let morale = it.battle.morale().filter(|_| it.outcome.is_none());
            self.sector.goes_man_by_man(it.platoon, it.goes(), morale);
            for who in [
                Who::Platoon(it.platoon.0, it.platoon.1),
                Who::Soviets(it.group),
            ] {
                self.sector.gunners_know(who, &it.battle);
            }
        }
    }

    /// Everyone in the fights close by goes on by one step.
    pub(crate) fn neighbours_go_on(&mut self) {
        let now = self.sector.steps();
        for index in 0..self.neighbours.len() {
            self.sees_strangers(Fight::Neighbour(index));
            let it = &mut self.neighbours[index];
            // A truck may have brought shells for it.
            if it.battle.works().tank_gun.is_some() {
                it.battle.works.tank_gun = self.sector.tank_gun_at(it.site.line());
            }
            it.step(now, &mut self.random);
            let departed = std::mem::take(&mut it.battle.departed);
            let (group, site) = (it.group, it.site);
            if let Some(gun) = it.battle.works().tank_gun {
                self.sector.tank_gun_goes_by_hand(it.site.line(), gun);
            }
            self.departed_walk_on(group, departed, site);
            self.shots_arrive(Fight::Neighbour(index));
        }
    }

    /// Whoever leads the player's platoon can now shoot into the fights close by.
    pub(crate) fn player_sees_strangers(&mut self) {
        self.sees_strangers(Fight::OfThePlayer);
    }

    pub(crate) fn player_shots_arrive(&mut self) {
        self.shots_arrive(Fight::OfThePlayer);
    }

    pub(crate) fn fight(&self, which: Fight) -> (&Battle, &Site, u64) {
        match which {
            Fight::OfThePlayer => (self.war().battle(), self.site(), self.war().steps()),
            Fight::Neighbour(index) => {
                let it = &self.neighbours[index];
                (&it.battle, &it.site, self.sector.steps())
            }
            Fight::Band(index) => {
                let it = &self.bands[index];
                (it.battle(), it.site(), self.sector.steps())
            }
        }
    }

    fn fight_mut(&mut self, which: Fight) -> &mut Battle {
        match which {
            Fight::OfThePlayer => &mut self.war.battle,
            Fight::Neighbour(index) => &mut self.neighbours[index].battle,
            Fight::Band(index) => self.bands[index].battle_mut(),
        }
    }

    pub(crate) fn sees_strangers(&mut self, here: Fight) {
        let (battle, site, _) = self.fight(here);
        let within = if battle.fires_far() || battle.player_has_fired() {
            FURTHEST_SHELL
        } else {
            FURTHEST_SHOT
        };
        let reach = Bounds::around(battle).wider_by(within);
        let (mut strangers, mut hard) = (Vec::new(), Vec::new());
        for there in self.all_fights().into_iter().filter(|it| *it != here) {
            let (other, its, now) = self.fight(there);
            let away = its.line().distance(site.line());
            if away <= reach.furthest() + Bounds::around(other).furthest() {
                strangers.extend(other.strangers_for(there, (its, site), now, reach));
                let its_hard = other.hard_targets(now).into_iter();
                hard.extend(its_hard.map(|(what, spot)| (there, what, its.moved(spot, site))));
            }
        }
        let crossfire = &mut self.fight_mut(here).crossfire;
        (crossfire.strangers, crossfire.hard) = (strangers, hard);
    }

    pub(crate) fn shots_arrive(&mut self, from: Fight) {
        let crossfire = &mut self.fight_mut(from).crossfire;
        let strangers = std::mem::take(&mut crossfire.strangers);
        for (at, scare) in std::mem::take(&mut crossfire.scares) {
            let (there, man) = strangers[at].who;
            let (here, its) = (*self.fight(from).1, *self.fight(there).1);
            let from = here.moved(scare.from, &its);
            let battle = self.fight_mut(there);
            battle.is_startled(man, Scare { from, ..scare });
        }
        let crossfire = &mut self.fight_mut(from).crossfire;
        for (at, harm) in std::mem::take(&mut crossfire.away) {
            let (there, man) = strangers[at].who;
            self.fight_mut(there).crossfire.comes.push((man, harm));
            match there {
                // The player's own fight goes on right after this.
                Fight::OfThePlayer => {}
                Fight::Neighbour(index) => {
                    let its = &mut self.neighbours[index].battle;
                    its.is_hit_from_other_fights(&mut self.random);
                }
                Fight::Band(index) => {
                    let its = self.bands[index].battle_mut();
                    its.is_hit_from_other_fights(&mut self.random);
                }
            }
        }
        self.heavy_shots_arrive(from);
    }

    /// Shells burst wherever they fall, and may stop a tank or a gun that they were aimed at.
    fn heavy_shots_arrive(&mut self, from: Fight) {
        let site = *self.fight(from).1;
        for (meant_for, blow) in std::mem::take(&mut self.fight_mut(from).crossfire.heavy) {
            for there in self.all_fights().into_iter().filter(|it| *it != from) {
                let its = *self.fight(there).1;
                let blow = match blow {
                    Blow::Bursts(at, throws) => Blow::Bursts(site.moved(at, &its), throws),
                    Blow::Grenade(at) => Blow::Grenade(site.moved(at, &its)),
                    aimed if meant_for == Some(there) => aimed,
                    _ => continue,
                };
                if matches!(blow, Blow::StopsATank(_) | Blow::MissesATank) {
                    let is_stopped = blow != Blow::MissesATank;
                    self.a_tank_is_fired_at(from, there, is_stopped);
                }
                self.strikes(there, blow);
            }
        }
    }

    /// Whose tanks are in this fight, if there can be any.
    fn tanks_in(&self, fight: Fight) -> Option<Who> {
        match fight {
            Fight::OfThePlayer => self.met.map(Who::Soviets),
            Fight::Neighbour(index) => Some(Who::Soviets(self.neighbours[index].group)),
            Fight::Band(index) => Some(self.bands[index].who()),
        }
    }

    /// Tanks of one side have fired at one of the other, man by man, and may have stopped it.
    fn a_tank_is_fired_at(&mut self, from: Fight, there: Fight, is_stopped: bool) {
        let (Some(by), Some(whom)) = (self.tanks_in(from), self.tanks_in(there)) else {
            return;
        };
        if ![by, whom].iter().any(|who| matches!(who, Who::Tanks(_))) {
            return;
        }
        let id = self.sector.tanks_fire(by, whom);
        if !is_stopped {
            return;
        }
        match whom {
            Who::Soviets(group) if !matches!(there, Fight::Band(_)) => {
                self.sector.is_shelled_in_its_fight(group, id);
            }
            _ => self.sector.trace.is_also_because(Thing::Shelled(whom), id),
        }
    }

    fn all_fights(&self) -> Vec<Fight> {
        let neighbours = (0..self.neighbours.len()).map(Fight::Neighbour);
        let bands = (0..self.bands.len()).map(Fight::Band);
        neighbours
            .chain(bands)
            .chain([Fight::OfThePlayer])
            .collect()
    }

    fn strikes(&mut self, there: Fight, blow: Blow) {
        self.fight_mut(there).crossfire.strikes.push(blow);
        let its = match there {
            Fight::OfThePlayer => return,
            Fight::Neighbour(index) => &mut self.neighbours[index].battle,
            Fight::Band(index) => self.bands[index].battle_mut(),
        };
        its.is_struck(&mut self.random, &mut Vec::new());
    }

    /// Shells that tanks and guns outside the fights here have fired burst among whoever is there, one
    /// after the other until the sector goes on. Returns where in the country they burst.
    pub(crate) fn far_shells_arrive(&mut self) -> Vec<Point> {
        let mut bursts = Vec::new();
        let now = self.war().steps();
        let left = UnitBattle::PIECE - self.sector.steps() % UnitBattle::PIECE;
        for shell in std::mem::take(&mut self.sector.far_shells) {
            if !self.random.chance(1.0 / left as f32) {
                self.sector.far_shells.push(shell);
                continue;
            }
            let site = *self.site();
            let (from, to) = (site.spot(shell.from), site.spot(shell.to));
            self.war.battle.is_seen_shelling(from, to, now);
            let Some(throws) = shell.bursts else { continue };
            bursts.push(shell.to);
            for there in self.all_fights() {
                let (battle, its, _) = self.fight(there);
                let at = its.spot(shell.to);
                // The player's fight sees only in its next step whom the shell hits.
                let is_close = battle.splinters_reach(at, throws);
                let before = battle.standing();
                self.strikes(there, Blow::Bursts(at, throws));
                let falls = self.fight(there).0.standing() < before;
                let (whom, is_hit) = match there {
                    Fight::OfThePlayer => (Thing::UnderFire, is_close),
                    Fight::Neighbour(index) => {
                        let (unit, platoon) = self.neighbours[index].platoon;
                        (Thing::Shelled(Who::Platoon(unit, platoon)), falls)
                    }
                    Fight::Band(index) => (Thing::Shelled(self.bands[index].who()), falls),
                };
                if is_hit {
                    self.sector.trace.is_also_because(whom, shell.fired);
                }
            }
        }
        bursts
    }

    /// A shell of the Finnish guns or a bomb lands here, among the neighbours too.
    pub(crate) fn a_shell_lands_among_the_neighbours(
        &mut self,
        at: Point,
        is_ours: bool,
        fires: EventId,
    ) -> [usize; 2] {
        let mut hit = [0; 2];
        for it in &mut self.neighbours {
            let (before, soviets) = (it.battle.alive(), it.battle.soviet_losses());
            it.battle.shell_lands(it.site.spot(at), &mut self.random);
            let fallen = before - it.battle.alive();
            hit[0] += fallen;
            hit[1] += it.battle.soviet_losses() - soviets;
            if is_ours {
                self.sector.hits_by_hand(it.platoon, fallen);
            }
            if fallen > 0 {
                let shelled = Thing::Shelled(Who::Platoon(it.platoon.0, it.platoon.1));
                self.sector.trace.is_also_because(shelled, fires);
            }
        }
        hit
    }

    /// The nearest ground with a fight on it.
    pub(crate) fn fights_close_to(&self, at: Point, within: f32) -> bool {
        let neighbours = self.neighbours.iter().map(Neighbour::site);
        let mut all = neighbours.chain([self.site()]);
        all.any(|site| site.line().distance(at) <= within)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::Holes;
    use crate::Land;
    use crate::Role;
    use crate::battle::{CLOSES_IN_TO, PLATOON};
    use crate::day::NOON;
    use crate::jobs::Craft;
    use crate::morale::Morale;
    use crate::platoon::Attackers;
    use crate::site::SOUTH;
    use crate::tactics::FinnishDrill;
    use crate::trace::{What, Who};
    use crate::unit_battle::{ATTACKS_START_AT, Odds};
    use crate::{Ground, Mission, Platoon, Seat, Side};

    const IN_THE_WOODS: Point = Point {
        east: 3_000.0,
        north: 5_000.0,
    };

    /// Somewhere in the woods with more of them to the south.
    fn in_the_woods(random: &mut SeededRandom) -> Point {
        let ground = &Land::summa().ground;
        let from =
            |middle: f32, random: &mut SeededRandom| middle + (random.unit() - 0.5) * 3_000.0;
        let is_wooded = |at: Point| {
            let steps = (0..=10_u8).map(|step| Point {
                north: at.north - 15.0 * f32::from(step),
                ..at
            });
            steps
                .into_iter()
                .all(|at| ground.ground(at) == Ground::Woods && !ground.is_entrenched(at))
        };
        loop {
            let at = Point {
                east: from(3_500.0, random),
                north: from(3_500.0, random),
            };
            if is_wooded(at) {
                return at;
            }
        }
    }

    /// A platoon by the main road that these Soviets attack, or one in the woods that attacks them.
    fn fights(attacks: bool, soviets: Attackers, random: &mut SeededRandom) -> Platoon {
        let at = if attacks {
            in_the_woods(random)
        } else {
            Land::summa().ground.by_the_main_roads()[0]
        };
        let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(20, 1.0));
        let drill = FinnishDrill::default();
        if attacks {
            let there = Point {
                north: at.north - 80.0,
                ..at
            };
            platoon.attacks(0, soviets, there, FURTHEST_SHOT, drill);
        } else {
            platoon.is_attacked_by(0, soviets, 2, false, drill, random);
        }
        platoon
    }

    type Result = (Outcome, usize, usize);

    fn calculated(mut platoon: Platoon, begins: u64, random: &mut SeededRandom) -> Result {
        let mut now = begins;
        loop {
            now += UnitBattle::PIECE;
            if let Some(outcome) = platoon.fights_on(now, Odds::EVEN, random) {
                let left = platoon.fight.as_ref().unwrap().soviets_left().0;
                return (outcome, PLATOON - platoon.men(), left);
            }
        }
    }

    /// The fight of this platoon from now on, man by man.
    fn watched(
        platoon: &mut Platoon,
        site: Site,
        begins: u64,
        random: &mut SeededRandom,
    ) -> Neighbour {
        let men = platoon.men();
        let dug = platoon.digging.foxholes(Land::summa(), platoon.at);
        let underway = platoon.fight.as_mut().unwrap().is_watched(men, dug);
        let nerves = Nerves::new(platoon.morale, 0);
        let battle = Battle::in_the_sector(men, platoon.morale, nerves, random);
        let its = ((0, 0), 0, site);
        Neighbour::begins(its, Works::on(site), (battle, underway), begins, random)
    }

    fn man_by_man(mut platoon: Platoon, begins: u64, random: &mut SeededRandom) -> Result {
        let site = if platoon.is_entrenched() {
            Site::strongpoint(Land::summa(), platoon.at)
        } else {
            Site::in_the_country(Land::summa(), platoon.at, SOUTH)
        };
        let mut it = watched(&mut platoon, site, begins + 1, random);
        for now in begins + 2.. {
            it.step(now, random);
            let now = it.goes();
            let outcome = if now.flees {
                Some(Outcome::Overrun)
            } else {
                now.outcome
            };
            if let Some(outcome) = outcome {
                return (outcome, PLATOON - now.finns, now.soviets);
            }
        }
        unreachable!()
    }

    /// How many of so many fights the Finns win, and what each costs both sides on average.
    fn on_average(
        fights_on: fn(Platoon, u64, &mut SeededRandom) -> Result,
        begins: u64,
        (attacks, soviets): (bool, Attackers),
    ) -> (f32, f32, f32) {
        const FIGHTS: u64 = 40;
        let (mut won, mut finns, mut fallen) = (0, 0, 0);
        for seed in 0..FIGHTS {
            let mut random = SeededRandom::new(seed);
            let platoon = fights(attacks, soviets, &mut random);
            let (outcome, lost, left) = fights_on(platoon, begins, &mut random);
            won += usize::from(outcome == Outcome::Won);
            finns += lost;
            fallen += soviets.men - left;
        }
        let part = |sum: usize| sum as f32 / FIGHTS as f32;
        (
            part(won),
            part(finns) / PLATOON as f32,
            part(fallen) / soviets.men as f32,
        )
    }

    #[test]
    fn a_fight_ends_about_the_same_whether_someone_watches_or_not() {
        let all = [
            (false, 50, 1),
            (false, 100, 0),
            (false, 150, 3),
            (true, 30, 0),
            (true, 50, 0),
            (true, 50, 1),
        ];
        let compare = |(attacks, men, tanks), begins| {
            let soviets = Attackers::new(men, tanks);
            let one = on_average(calculated, begins, (attacks, soviets));
            let other = on_average(man_by_man, begins, (attacks, soviets));
            let what = format!("{begins} {attacks} {men}/{tanks}: {one:?} {other:?}");
            assert!((one.0 - other.0).abs() < 0.2, "{what}");
            assert!((one.1 - other.1).abs() < 0.25, "{what}");
            assert!((one.2 - other.2).abs() < 0.25, "{what}");
        };
        std::thread::scope(|scope| {
            for (it, begins) in all.into_iter().flat_map(|it| [(it, NOON), (it, 0)]) {
                scope.spawn(move || compare(it, begins));
            }
        });
    }

    /// Two platoons side by side in the open, this far apart, with these Soviets in front of the other
    /// one. Both have the same ground.
    fn beside(metres: f32) -> (Battle, Battle, Site, Site) {
        let mut random = SeededRandom::new(1);
        let morale = Morale::usual(20, 1.0);
        let here = Site::in_the_country(Land::summa(), IN_THE_WOODS, SOUTH);
        let there = Point {
            east: IN_THE_WOODS.east + metres,
            ..IN_THE_WOODS
        };
        let there = Site::in_the_country(Land::summa(), there, SOUTH);
        let mut platoon = |site| {
            let nerves = Nerves::new(morale, 0);
            let mut battle = Battle::in_the_sector(PLATOON, morale, nerves, &mut random);
            battle.works = Works::on(site);
            battle
        };
        let (one, mut other) = (platoon(here), platoon(there));
        other.will_be_attacked(NOON, Attackers::new(50, 0));
        other.step(NOON, &mut SeededRandom::new(2));
        (one, other, here, there)
    }

    #[test]
    fn whoever_is_in_reach_of_another_fight_shoots_into_it() {
        let (mut one, mut other, here, there) = beside(60.0);
        let mut random = SeededRandom::new(3);
        // Nobody shoots at anyone without an enemy in reach.
        one.step(NOON + 2, &mut random);
        assert!(one.shots().is_empty());
        for now in NOON + 2..NOON + 900 {
            other.step(now, &mut random);
        }
        let fight = Fight::Neighbour(0);
        let near = Bounds::around(&one).wider_by(FURTHEST_SHOT);
        let all: Vec<_> = other
            .strangers_for(fight, (&there, &here), NOON + 2, near)
            .collect();
        assert!(all.iter().any(|it| it.is_soviet) && all.iter().any(|it| !it.is_soviet));
        let soviets = all.iter().filter(|it| it.is_soviet);
        let soviets: Vec<_> = soviets.copied().collect();
        let at = |stranger: &Stranger| there.point(other.fighters()[stranger.who.1].spot);
        assert!(
            all.iter()
                .all(|it| here.point(it.spot).distance(at(it)) < 0.1)
        );
        one.crossfire.strangers = soviets.clone();
        let mut shots = 0;
        for now in NOON + 900..NOON + 1_100 {
            one.step(now, &mut random);
            for shot in one.shots().iter().filter(|shot| shot.age(now) == 0) {
                let is_hit = |it: &Stranger| it.is_soviet && it.spot == shot.to;
                assert!(soviets.iter().any(is_hit) && shot.from.distance(shot.to) < FURTHEST_SHOT);
                shots += 1;
            }
        }
        assert!(shots > 0);
    }

    #[test]
    fn the_nearest_enemy_comes_first_wherever_he_belongs() {
        let (mut one, ..) = beside(100.0);
        // Nothing stands between them.
        one.works = Works::new();
        let from = Spot::new(0.0, LINE);
        let stranger = |z, is_soviet, keeps_down| Stranger {
            who: (Fight::Neighbour(0), 0),
            spot: Spot::new(0.0, z),
            moves: Spot::new(0.0, 0.0),
            is_soviet,
            keeps_down,
            seen_within: f32::INFINITY,
            exposed: 1.0,
            reaches: (0.0, 1.75),
            floor: 0.0,
            is_dug_in: false,
            wrestles: 1.0,
        };
        one.crossfire.strangers = vec![
            stranger(LINE - 1.0, false, false),
            stranger(LINE - 30.0, true, true),
            stranger(LINE - 60.0, true, false),
            stranger(LINE - 50.0, true, false),
            stranger(LINE - FURTHEST_SHOT, true, false),
        ];
        let nearest = |battle: &Battle| battle.nearest_stranger(false, from, |_| true);
        assert_eq!(nearest(&one), Some((3, 50.0)));
        assert_eq!(one.nearest_stranger(true, from, |_| true), Some((0, 1.0)));
        assert_eq!(
            one.nearest_stranger(false, from, |spot| spot.z < LINE - 55.0),
            Some((2, 60.0))
        );
        one.crossfire.strangers[1].spot.z = LINE - 24.0;
        assert_eq!(nearest(&one), Some((1, 24.0)));
        let mut man = *one.leader();
        man.spot = from;
        // Nobody of his own side is in the way.
        one.crossfire.strangers[0].spot.x = 5.0;
        let muzzle = Muzzle {
            spot: from,
            ..one.muzzle_of(0)
        };
        let own = one
            .fighters()
            .iter()
            .position(|it| it.spot.distance(from) > 30.0);
        assert_eq!(one.stranger_before(&man, own, &muzzle), Some((1, 24.0)));
        let own = one
            .fighters()
            .iter()
            .position(|it| it.spot.distance(from) < 10.0);
        assert_eq!(one.stranger_before(&man, own, &muzzle), None);
    }

    #[test]
    fn whoever_has_his_own_side_in_front_of_his_enemy_shoots_at_someone_else_in_the_open() {
        proptest!(|(
            seed in any::<u64>(),
            is_soviet in any::<bool>(),
            metres in 20.0..60.0_f32,
            friend in 0.2..0.8_f32,
            (away, aside) in (20.0..60.0_f32, 0.5..3.0_f32),
            is_right_behind in any::<bool>(),
        )| {
            let mut battle = crate::aim::tests::alone();
            battle.fighters[0].is_nobody();
            let (own, others) = if is_soviet {
                (Role::Soviet(0), Role::Finn(0))
            } else {
                (Role::Finn(0), Role::Soviet(0))
            };
            let here = Spot::new(0.0, 0.0);
            let man = Fighter::new(own, here, 0);
            let friend = Fighter::new(own, Spot::new(0.0, metres * friend), 0);
            let enemy = Fighter::new(others, Spot::new(0.0, metres), 0);
            battle.fighters.extend([man, friend, enemy]);
            for other in &mut battle.fighters[2..] {
                other.ready_at = u64::MAX;
            }
            let there = if is_right_behind {
                Spot::new(0.0, metres + away)
            } else {
                Spot::new(away * aside.sin(), away * aside.cos())
            };
            battle.crossfire.strangers = vec![Stranger::in_the_open(there, !is_soviet)];
            let muzzle = battle.muzzle_of(1);
            prop_assume!(!battle.has_a_clear_shot(&muzzle, battle.fighters[3].spot));
            let is_clear = battle.has_a_clear_shot(&muzzle, there);
            battle.everyone_shoots(0, &mut SeededRandom::new(seed));
            prop_assert_eq!(!battle.shots().is_empty(), is_clear);
        });
    }

    #[test]
    fn whoever_shoots_better_hits_more_enemies_in_other_fights() {
        proptest!(ProptestConfig::with_cases(32), |(
            seed in any::<u64>(),
            is_soviet in any::<bool>(),
            metres in 20.0..60.0_f32,
        )| {
            let hits = |shooting: f32| {
                let mut battle = crate::aim::tests::alone();
                battle.fighters[0].is_nobody();
                let role = if is_soviet { Role::Soviet(0) } else { Role::Finn(0) };
                let mut man = Fighter::new(role, Spot::new(0.0, 0.0), 0);
                man.skills.shooting = shooting;
                battle.fighters.push(man);
                let there = Spot::new(0.0, metres);
                battle.crossfire.strangers = vec![Stranger::in_the_open(there, !is_soviet)];
                let random = &mut SeededRandom::new(seed);
                for shot in 0..800 {
                    let now = shot * steps_in(10);
                    battle.fighters[1].kit.is_supplied();
                    battle.fires_at_a_stranger(1, 0, now, random);
                    (1..10).for_each(|step| battle.bullets_fly(now + step, random));
                }
                battle.crossfire.away.len()
            };
            let (badly, well) = (hits(0.3), hits(1.5));
            prop_assert!(well > badly, "{well} {badly}");
        });
    }

    #[test]
    fn a_burst_sweeps_only_enemies_close_to_the_target() {
        proptest!(|(
            seed in any::<u64>(),
            metres in 20.0..100.0_f32,
            others in prop::collection::vec((prop_oneof![-8.0..-1.5_f32, 1.5..8.0_f32], any::<bool>()), 0..6),
        )| {
            let mut one = crate::aim::tests::alone();
            let muzzle = one.muzzle_of(0);
            one.fighters[0].is_nobody();
            let z = muzzle.spot.z - metres;
            let target = Stranger::in_the_open(Spot::new(0.0, z), true);
            let all = others.iter().map(|(x, is_soviet)| {
                Stranger::in_the_open(Spot::new(*x, z), *is_soviet)
            });
            one.crossfire.strangers = std::iter::once(target).chain(all).collect();
            let random = &mut SeededRandom::new(seed);
            // Whoever it is meant for is hit for certain.
            let aim = 1.0 / (SPRAYED * closeness(metres));
            one.fires_a_burst_at_strangers(&muzzle, 0, aim, 1, random);
            prop_assert_eq!(one.bullets.len(), BURST);
            prop_assert_eq!(one.shots().last().map(|it| it.weapon), Some(Weapon::MachineGun));
            for now in 2..10 {
                one.bullets_fly(now, random);
            }
            prop_assert_eq!(one.crossfire.away.len(), BURST);
            for (at, _) in &one.crossfire.away {
                let it = one.crossfire.strangers[*at];
                prop_assert!(it.is_soviet && it.spot.x.abs() <= SWEPT + 0.6);
            }
        });
    }

    #[test]
    fn shots_from_other_fights_wound_and_kill() {
        let (mut one, ..) = beside(100.0);
        one.crossfire.comes = vec![
            (0, Harm::Falls),
            (0, Harm::Falls),
            (1, Harm::There(Part::Leg)),
        ];
        let events = one.step(2, &mut SeededRandom::new(1));
        assert!(events.contains(&Event::LeaderFell));
        assert!(one.leader().fallen && one.crossfire.comes.is_empty());
        let [hit, whole] = [1, 2].map(|man| one.fighters()[man].wounds.hits);
        assert_eq!((hit, whole), (1, 0));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// Whoever attacks has left his behind.
        #[test]
        fn a_platoon_has_the_foxholes_it_dug_when_someone_comes_to_watch(dug in 0.1..1.0_f32, attacks: bool, seed: u64) {
            let mut random = SeededRandom::new(seed);
            let mut platoon = fights(attacks, Attackers::new(30, 0), &mut random);
            let men = platoon.men();
            let underway = platoon.fight.as_mut().unwrap().is_watched(men, dug);
            let battle = Battle::in_the_sector(men, platoon.morale, Nerves::new(platoon.morale, 0), &mut random);
            let site = Site::in_the_country(Land::summa(), platoon.at, SOUTH);
            let it = Neighbour::begins(((0, 0), 0, site), Works::on(site), (battle, underway), NOON, &mut random);
            let holes = it.battle.works().foxholes();
            prop_assert_eq!(holes.len(), if attacks { 0 } else { men });
            prop_assert!(holes.iter().all(|hole| hole.dug == dug));
        }
    }

    #[test]
    fn a_fight_goes_on_from_where_it_was_when_someone_comes_to_watch() {
        let mut random = SeededRandom::new(5);
        let mut platoon = fights(false, Attackers::new(50, 1), &mut random);
        for piece in 1..=6 {
            platoon.fights_on(piece * UnitBattle::PIECE, Odds::EVEN, &mut random);
        }
        let men = platoon.men();
        let dug = platoon.digging.foxholes(Land::summa(), platoon.at);
        let underway = platoon.fight.as_mut().unwrap().is_watched(men, dug);
        assert!(underway.distance < ATTACKS_START_AT - 10.0);
        let morale = platoon.morale;
        let battle = Battle::in_the_sector(men, morale, Nerves::new(morale, 0), &mut random);
        let site = Site::strongpoint(Land::summa(), platoon.at);
        let underway = Underway {
            left: (45, 0),
            ..underway
        };
        let its = ((0, 0), 0, site);
        let it = Neighbour::begins(its, Works::on(site), (battle, underway), 1, &mut random);
        assert_eq!(it.battle.wave_left(), (45, 0));
        let soviets = it
            .battle
            .fighters()
            .iter()
            .filter(|man| man.role.is_soviet());
        let first = soviets
            .clone()
            .map(|man| man.spot.z)
            .fold(f32::MIN, f32::max);
        assert_eq!(soviets.count(), 45);
        assert!((LINE - first - underway.distance).abs() < 8.0, "{first}");
        assert_eq!(it.battle.alive(), men);
        assert!(!it.battle.tanks_run());
    }

    /// A front at the moment when someone attacks a platoon close to the player.
    fn with_a_neighbour() -> Front {
        let mut front = Front::new(4);
        while front.neighbours.is_empty() {
            front.step();
            assert!(!front.sector.is_day_over());
        }
        front
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// They can take cover there, whichever platoon they belong to.
        #[test]
        fn everyone_who_fights_knows_the_holes_that_shells_leave(
            spots in prop::collection::vec((-90.0..90.0_f32, -90.0..90.0_f32), 1..5),
        ) {
            let mut front = A_NEIGHBOUR.clone();
            let mut before = front.holes();
            let mut fell = Vec::new();
            for (x, z) in spots {
                let spot = Spot::new(x, z);
                front.war.our_shell_lands(spot);
                front.war.fight(None, &mut Vec::new());
                // It takes the place of those whose middle lies in it.
                let (newest, at) = (front.war.craters().last().unwrap().radius, front.site.point(spot));
                fell.retain(|hole: &Point| hole.distance(at) >= newest);
                before = before.near(at, f32::INFINITY).filter(|it| it.at.distance(at) >= newest).copied().collect();
                fell.push(at);
                front.everyone_knows_the_holes();
                let holes = front.war.battle.holes.clone();
                prop_assert_eq!(&holes, &front.holes());
                prop_assert!(fell.iter().all(|at| holes.near(*at, 0.01).next().is_some() && holes.rise(*at) < 0.0));
                let everywhere = Point { east: 0.0, north: 0.0 };
                let count = |holes: &Holes| holes.near(everywhere, f32::INFINITY).count();
                prop_assert_eq!(count(&holes), count(&before) + fell.len());
                for it in &front.neighbours {
                    prop_assert_eq!(&it.battle.holes, &holes);
                }
            }
        }

        /// Otherwise nobody in that fight could hit them, nor they him.
        #[test]
        fn lent_tanks_are_real_wherever_they_can_reach_a_fight_close_to_the_player(
            metres in 0.0..3_000.0_f32,
        ) {
            let mut front = A_NEIGHBOUR.clone();
            let (there, player) = (front.neighbours[0].site.line(), front.player_at());
            let share = metres / there.distance(player);
            let at = Point {
                east: there.east + (there.east - player.east) * share,
                north: there.north + (there.north - player.north) * share,
            };
            front.sector.is_lent_tanks(5, at.into());
            front.looks_for_bands();
            let at = front.sector.tank_companies[0].at;
            let name = (Side::Finns, front.sector.number_of_tanks(0));
            let is_real = front.bands.iter().any(|band| band.name() == name);
            let reaches = front.fights_close_to(at, front.sector.shells_see());
            prop_assume!(front.player_at().distance(at) > REAL_WITHIN + 100.0);
            prop_assert_eq!(is_real, reaches);
        }

        #[test]
        fn once_the_player_commands_the_sector_it_works_out_everything_that_lent_tanks_do(
            tanks in 1..20_usize,
        ) {
            let mut front = A_NEIGHBOUR.clone();
            front.sector.is_lent_tanks(tanks, front.neighbours[0].site.line().into());
            front.looks_for_bands();
            front.step();
            let is_real = |front: &Front| {
                front.sector.real.contains(&(Side::Finns, front.sector.number_of_tanks(0)))
            };
            prop_assert!(is_real(&front));
            front.take(Seat::BranchGeneral);
            front.step();
            prop_assert!(!is_real(&front));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 16, ..Default::default() })]

        #[test]
        fn both_sides_know_what_their_gunners_have_learned_in_a_fight_close_to_the_player(
            did in 0..200_usize, bursts in 1..200_usize, goes_on: bool,
        ) {
            let learn = |bursts: usize| {
                let mut front = A_NEIGHBOUR.clone();
                let (unit, platoon) = front.neighbours[0].platoon;
                let group = front.neighbours[0].group;
                let battle = &mut front.neighbours[0].battle;
                for man in 0..battle.fighters.len() {
                    if battle.fighters[man].kit.arm.is_automatic() {
                        battle.fighters[man].craft = Craft::NEW;
                        (0..did + bursts).for_each(|_| battle.gunner_learns(man));
                    }
                }
                if goes_on {
                    front.sector.steps = front.sector.steps.next_multiple_of(UnitBattle::PIECE) - 1;
                    front.neighbours_tell_the_sector();
                } else {
                    front.leaves_the_neighbours();
                }
                let sector = &front.sector;
                let finns = &sector.units()[unit].platoons()[platoon];
                (finns.gunners.craft.does(), sector.soviets()[group].gunners.craft.does())
            };
            let (idle, busy) = (learn(0), learn(bursts));
            prop_assert!(busy.0 > idle.0 && busy.1 > idle.1, "{:?} {:?}", idle, busy);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        /// A fight is fought man by man until it is over or the player is far away, and breaks off only if
        /// it is told to. Whoever is left of it then goes on from where he is.
        #[test]
        fn a_fight_stays_real_as_long_as_it_goes_on_near_the_player(
            metres in 0.0..2.0 * REAL_UNTIL,
            is_over in prop::bool::weighted(0.2),
            is_told: bool,
        ) {
            let mut front = A_NEIGHBOUR.clone();
            front.names_everyone();
            let (its, there) = (front.neighbours[0].platoon, front.neighbours[0].site.line());
            let away = Point { east: there.east + metres, ..there };
            front.war.battle.fighters[0].spot = front.site.spot(away);
            if is_told {
                front.sector.breaks_off(its, front.sector.steps());
            }
            if is_over {
                front.sector.stops_watching(its);
            }
            let its_men = left_in(&front.neighbours[0].battle, &front.neighbours[0].site);
            let finns: Vec<_> = its_men[1].0.iter().map(|it| it.0).collect();
            front.leaves_old_neighbours();
            let stays = !is_over && metres < REAL_UNTIL;
            prop_assert_eq!(front.neighbours.len(), usize::from(stays));
            prop_assert_eq!(front.sector.is_watched(its), stays);
            if stays {
                prop_assert_eq!(front.neighbours[0].withdraws, is_told);
                return Ok(());
            }
            let everyone = front.everyone();
            for (person, at) in its_men.into_iter().flat_map(|(men, _)| men) {
                let same = everyone.iter().find(|it| it.person == person);
                prop_assert!(same.is_some_and(|it| it.at.distance(at) < 0.1));
            }
            // His men go on with their own platoon.
            let own = (Side::Finns, its.0 * crate::PLATOONS + its.1);
            let (men, _) = front.takes_from_the_ranks(own).expect("they are there");
            prop_assert!(finns.iter().all(|person| men.iter().any(|it| it.0 == *person)));
        }
    }

    static A_NEIGHBOUR: LazyLock<Front> = LazyLock::new(with_a_neighbour);

    #[test]
    fn everyone_in_a_fight_close_to_the_player_is_real() {
        let mut front = with_a_neighbour();
        let its = front.neighbours[0].platoon;
        let group = front.sector.platoon(its).fight.as_ref().unwrap().group;
        assert!(front.neighbours[0].site.line().distance(front.player_at()) <= REAL_WITHIN + 1.0);
        let number = its.0 * crate::PLATOONS + its.1;
        let drawn = |front: &Front| {
            let all = front.others_in_sight();
            all.iter().any(|it| match it.side {
                Side::Finns => it.number == number,
                Side::Soviets => it.number == group,
            })
        };
        let mut fallen = 0;
        let mut before = None;
        while front.neighbours.iter().any(|it| it.platoon == its) {
            assert!(!drawn(&front));
            front.step();
            let same = front.neighbours.iter().find(|it| it.platoon == its);
            if let Some(it) =
                same.filter(|_| front.sector.steps().is_multiple_of(UnitBattle::PIECE))
            {
                // The sector hears of whoever falls now in its next piece.
                let left = [it.battle.alive(), it.battle.wave_left().0];
                let known = [
                    front.sector.platoon(its).men(),
                    front.sector.soviets()[group].men,
                ];
                let most = before.replace(left).unwrap_or(known);
                assert!((0..2).all(|side| (left[side]..=most[side]).contains(&known[side])));
                fallen = it.battle.fighters().iter().filter(|man| man.fallen).count();
            }
        }
        assert!(fallen > 10 && front.others_dead().len() >= fallen);
        assert!(!front.sector.platoon(its).is_fighting() || !front.sector.is_watched(its));
    }

    #[test]
    fn the_sector_goes_on_with_a_fight_that_the_player_leaves() {
        let mut front = with_a_neighbour();
        for _ in 0..600 {
            front.step();
        }
        let its = front.neighbours[0].platoon;
        let men = front.sector.platoon(its).men();
        front.take(Seat::BranchGeneral);
        assert!(front.neighbours.is_empty() && !front.sector.platoon(its).is_fighting());
        assert_eq!(front.sector.platoon(its).men(), men);
        for _ in 0..UnitBattle::PIECE {
            front.step();
        }
        let platoon = front.sector.platoon(its);
        assert!(platoon.is_fighting() && !platoon.is_watched());
        assert!(front.neighbours.is_empty());
    }

    #[test]
    fn a_bunker_that_is_lost_in_a_fight_close_by_stays_lost() {
        let mut front = with_a_neighbour();
        let (its, site) = (front.neighbours[0].platoon, front.neighbours[0].site);
        let standing = |front: &Front| {
            let all = front.bunkers().into_iter();
            all.filter(|(at, _, stands)| **at == site && *stands)
                .count()
        };
        let line = site.line();
        let (before, lost) = (standing(&front), front.sector.bunkers_lost_at(line));
        assert!(before >= 2);
        let bunkers = front.neighbours[0].battle.works.bunkers_mut();
        bunkers
            .iter_mut()
            .rfind(|it| !it.destroyed)
            .unwrap()
            .destroyed = true;
        let now = steps_in(5) - 1 - front.sector.steps() % UnitBattle::PIECE;
        front.sector.steps += now;
        front.neighbours_tell_the_sector();
        assert_eq!(front.sector.bunkers_lost_at(line), lost + 1);
        assert_eq!(standing(&front), before - 1);
        let whose = Who::Platoon(its.0, its.1);
        let noted = |front: &Front| {
            let all = front.sector.trace.all();
            all.filter(|(_, it)| it.who == whose && it.what == What::BunkerIsLost)
                .count()
        };
        assert_eq!(noted(&front), 1);
        // It is only counted once, and nobody builds it again for free.
        front.neighbours_tell_the_sector();
        front.take(Seat::BranchGeneral);
        assert_eq!((noted(&front), standing(&front)), (1, before - 1));
    }

    #[test]
    fn a_neighbour_who_is_told_to_leave_goes_to_the_rear() {
        let mut front = with_a_neighbour();
        let its = front.neighbours[0].platoon;
        let now = front.sector.steps();
        front.sector.breaks_off(its, now);
        let began_at = front.neighbours[0].began_at;
        let mut furthest: f32 = LINE;
        while let Some(it) = front.neighbours.iter().find(|it| it.began_at == began_at) {
            furthest = furthest.max(it.battle.middle().z);
            front.step();
            assert!(front.sector.steps() < now + steps_in(60));
        }
        assert!(furthest > REAR - LEADS_FROM - 2.0, "{furthest}");
        assert!(front.sector.platoon(its).men() > 20);
    }

    #[test]
    fn our_shells_hit_the_neighbours_too() {
        let mut front = with_a_neighbour();
        let its = &front.neighbours[0];
        let (platoon, men) = (its.platoon, its.battle.alive());
        let before = front.sector.units()[platoon.0].hit_by_our_guns;
        let mission = Mission {
            at: its_man(&front, 0).into(),
            begins_at: front.sector.steps(),
            fort: None,
        };
        let fires = front.sector.guns_fire(mission);
        let mut told = 0;
        for man in 0..10 {
            let at = its_man(&front, man);
            told += front.a_shell_lands_among_the_neighbours(at, true, fires)[0];
        }
        let fallen = men - front.neighbours[0].battle.alive();
        assert_eq!(told, fallen);
        assert!(fallen > 0);
        let hit = front.sector.units()[platoon.0].hit_by_our_guns;
        assert_eq!(hit - before, fallen);
        // What becomes of the platoon is noted as the work of the guns.
        let who = Who::Platoon(platoon.0, platoon.1);
        while front.sector.trace.why(Thing::Shelled(who)) == [fires] {
            front.step();
        }
        let trace = front.sector.trace();
        let mut led_to = trace.all().filter(|(_, it)| it.causes.contains(&fires));
        assert!(led_to.any(|(_, it)| it.who == who && matches!(it.what, What::Fares { .. })));
    }

    fn its_man(front: &Front, man: usize) -> Point {
        let its = &front.neighbours[0];
        its.site.point(its.battle.fighters()[man].spot)
    }

    #[test]
    fn the_player_shoots_at_soviets_who_attack_others() {
        let mut front = with_a_neighbour();
        let its = &front.neighbours[0];
        let mut men = its.battle.fighters().iter();
        let target = men.position(|man| man.role.is_soviet()).unwrap();
        let there = its_man(&front, target);
        // The player stands right in front of him.
        let line = Point {
            north: there.north + 40.0,
            ..there
        };
        let site = Site::in_the_country(Land::summa(), line, SOUTH);
        front.site = site;
        let mut works = Works::on(site);
        std::mem::swap(&mut front.war.battle.works, &mut works);
        let hits = |front: &Front| {
            let all = front.neighbours[0].battle.fighters().iter();
            all.filter(|man| man.role.is_soviet() && (man.fallen || man.wounds.hits > 0))
                .count()
        };
        for _ in 1..200 {
            front.war.battle.fighters[0].ready_at = 0;
            front.war.battle.fighters[0].kit = crate::Kit::with(crate::Arm::M27);
            let there = its_man(&front, target);
            front.shoots(site.spot(there), &[]);
            for _ in 0..5 {
                front.step();
            }
            if hits(&front) > 0 {
                return;
            }
        }
        panic!("nobody was hit");
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 8, ..Default::default() })]

        #[test]
        fn a_platoon_that_attacks_shoots_before_it_goes_in(seed: u64, soviets in 10..50_usize) {
            let mut random = SeededRandom::new(seed);
            let mut platoon = fights(true, Attackers::new(soviets, 0), &mut random);
            let site = Site::in_the_country(Land::summa(), platoon.at, SOUTH);
            let mut it = watched(&mut platoon, site, NOON, &mut random);
            let there = it.goes_for();
            // How far apart the men of a squad stand.
            const DEEP: f32 = 2.0;
            let is_in = |it: &Neighbour| {
                let mut men = it.battle.fighters().iter().filter(|man| man.holds());
                men.any(|man| man.spot.z < there + CLOSES_IN_TO - DEEP)
            };
            let (mut goes_in, mut stormed_for) = (false, 0);
            for now in NOON + 1.. {
                let left = it.battle.wave_left().0;
                let men = it.battle.alive();
                let has_stormed = it.storms;
                it.step(now, &mut random);
                if it.outcome.is_some() {
                    break;
                }
                goes_in |= is_in(&it);
                stormed_for += u64::from(it.storms);
                prop_assert!(it.storms || !goes_in);
                if it.storms && !has_stormed {
                    prop_assert!(now >= NOON + SHOOTS_FOR || left < men);
                }
            }
            // They run there well within a minute.
            prop_assert!(goes_in || stormed_for < steps_in(60));
        }

        #[test]
        fn whatever_is_destroyed_next_door_stays_on_the_ground(
            destroyed in prop::collection::vec(any::<bool>(), 1..6),
            way in 0.0..std::f32::consts::TAU,
        ) {
            let mut front = A_NEIGHBOUR.clone();
            let spot = Spot::new(0.0, 0.0);
            let ahead = Spot::new(way.sin(), way.cos());
            let tanks = destroyed.iter().map(|_| Tank::that_stays(spot, 0));
            front.neighbours[0].battle_mut().tanks = tanks.collect();
            front.names_everyone();
            let mut lost = Vec::new();
            let tanks = front.neighbours[0].battle_mut().tanks.iter_mut();
            for (tank, is_destroyed) in tanks.zip(&destroyed) {
                tank.heading = spot.heading_to(ahead);
                if *is_destroyed {
                    tank.state = TankState::Destroyed;
                    lost.push(tank.person);
                }
            }
            let before = front.wrecks().len();
            let site = front.neighbours[0].site;
            front.neighbour_is_over(0);
            // It looks where it looked before.
            let faces = Site::bearing(site.point(spot), site.point(ahead));
            for wreck in &front.wrecks()[before..] {
                prop_assert!((wreck.faces - faces).cos() > 0.999);
            }
            let wrecks: Vec<_> = front.wrecks()[before..].iter().map(|it| it.person).collect();
            prop_assert_eq!(wrecks, lost);
        }
    }
}
