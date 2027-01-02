use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::{
    BLINDLY, Battle, EDGE, Event, Fighter, Role, SQUADS_OPEN_FIRE_WITHIN, Shot, Weapon,
    nearest_where, pace,
};
use crate::bullet::TURRET;
use crate::ground::LINE;
use crate::heavy_fire::{Blow, FURTHEST_SHELL, Hard, takes_longer};
use crate::neighbours::Fight;
use crate::people::Person;
use crate::sight::Eyes;
use crate::tank_gun::{AGAINST_A_MEDIUM_TANK, THROWS, stops_at};
use crate::war::steps_in;
use crate::{SeededRandom, Side, Site, Spot, TankGun};

/// Tanks in each of the attacks.
pub(crate) const TANKS: [usize; 3] = [1, 2, 2];
pub(crate) const DRIVE: f32 = pace(3.0);
/// Tanks stop here, behind the platoon's line.
pub(crate) const PAST_THE_LINE: f32 = LINE + 25.0;
/// Tanks under fire wait for any of their infantry that is further back than this.
const LEAD: f32 = 12.0;
/// Infantry this close protects a tank from anyone who comes near.
const ESCORTS_WITHIN: f32 = 20.0;
/// Without this many men around it, a tank is on its own.
const ESCORT: usize = 3;
/// How long the platoon's fire keeps the tanks back.
pub(crate) const STAYS_ENGAGED: u64 = steps_in(10);
/// Tanks don't wait before they are this close to the platoon's side of the field.
const SUPPORTS_FROM: f32 = -15.0;

/// How far the machine guns reach, and how far the crew shoots at a trench where it sees nobody.
const SEES_WITHIN: f32 = 90.0;
/// Without infantry to point out targets, the crew sees less.
pub(crate) const SEES_ALONE_WITHIN: f32 = 25.0;
/// The crew can't see men who keep down until they are this close.
const FINDS_HIDDEN_WITHIN: f32 = 10.0;
/// Nor can it aim at anyone this close.
const BLIND_WITHIN: f32 = 6.0;
pub(crate) const GUN_AIM: f32 = 0.13;
pub(crate) const GUN_RELOAD: RangeInclusive<u64> = steps_in(1)..=steps_in(3);
/// How long the crew takes to see where the enemy is and to turn its guns on him, once it hasn't seen
/// anyone for this long.
const REACTS_IN: RangeInclusive<u64> = steps_in(2)..=steps_in(8);
const ON_GUARD_FOR: u64 = steps_in(60);
pub(crate) const CANNON_AIM: f32 = 0.2;
pub(crate) const CANNON_RELOAD: RangeInclusive<u64> = steps_in(8)..=steps_in(14);
/// Its shells fall this far from the man they are aimed at, at most.
pub(crate) const CANNON_MISSES_BY: f32 = 7.0;
/// The first shell falls so many times further away. Then the crew has the range of everyone who is this
/// close to where it aimed, in metres.
const WITHOUT_THE_RANGE: f32 = 3.0;
const HAS_THE_RANGE_WITHIN: f32 = 30.0;
/// How far a 45 mm shell throws its splinters, compared with one of 76 mm.
pub(crate) const SMALL_SHELL: f32 = 0.6;
/// Every so many tanks one is a T-28 of the heavy brigade.
const MEDIUM: f32 = 0.3;
/// The machine guns in the hull of a T-28 aim worse, and only reach this far to each side of straight
/// ahead, in radians.
const HULL_GUN_AIM: f32 = 0.07;
const HULL_GUN_TURNS: f32 = 0.9;
/// Chance that someone inside falls with their bunker.
const DIES_WITH_THE_BUNKER: f32 = 0.5;

pub(crate) const THROWS_WITHIN: f32 = 6.0;
/// Chance that a charge thrown from the trench destroys a tank, and one placed by a hunter.
const THROWN: f32 = 0.12;
const PLACED: f32 = 0.4;
const NEXT_THROW: u64 = steps_in(4);
const HUNTERS: usize = 2;
const HUNTS_WITHIN: f32 = 30.0;
/// Hunters wait until a tank is this close, because nobody gets much further across open ground.
const RUNS_WITHIN: f32 = 45.0;

/// A tank. Rifles and machine guns can't harm it, but a charge thrown from close by can.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tank {
    pub(crate) person: Person,
    pub spot: Spot,
    /// Where it was a step ago, so that it can be drawn between steps.
    pub was: Spot,
    /// Radians turned left from -z.
    pub heading: f32,
    pub state: TankState,
    goal: Spot,
    /// Whether it stands where it is and waits for the Finns.
    stays: bool,
    pub model: Model,
    /// Where its turret points, in the same way as its heading.
    pub turret: f32,
    gun_ready_at: u64,
    hull_gun_ready_at: u64,
    cannon_ready_at: u64,
    /// So long its crew is ready for whoever turns up.
    on_guard_until: u64,
    /// Where it aimed its last shell at men.
    has_the_range_of: Option<Spot>,
}

/// The tanks of both sides. Each has a cannon with a machine gun beside it in the
/// turret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Model {
    /// A light tank with a 45 mm gun.
    T26,
    /// A medium tank with a 76 mm gun, and two more machine guns in small turrets on its hull.
    T28,
    /// The Finnish Vickers 6-ton with a 37 mm gun, the model that the T-26 was built from.
    Vickers,
}

impl Model {
    pub fn side(self) -> Side {
        match self {
            Self::T26 | Self::T28 => Side::Soviets,
            Self::Vickers => Side::Finns,
        }
    }

    /// How much of the chance to stop a light tank its armor leaves to a shell.
    pub(crate) fn lets_through(self) -> f32 {
        match self {
            Self::T26 | Self::Vickers => 1.0,
            Self::T28 => AGAINST_A_MEDIUM_TANK,
        }
    }

    /// How far its shells throw their splinters, compared with one of 76 mm.
    pub(crate) fn throws(self) -> f32 {
        match self {
            Self::T26 => SMALL_SHELL,
            Self::T28 => 1.0,
            Self::Vickers => THROWS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TankState {
    Attacking,
    /// Its attack was beaten, so it drives back.
    Returning,
    Destroyed,
    /// Back in the Soviet woods.
    Gone,
}

impl Tank {
    /// Whether this man is after a tank and is where its crew can't see him.
    fn is_crept_up_on_by(&self, man: &Fighter) -> bool {
        man.hunts.is_some() && self.is_blind_to(man.spot)
    }

    pub(crate) fn new(x: f32, now: u64) -> Self {
        let spot = Spot::new(x, -EDGE);
        Self {
            person: Person::default(),
            spot,
            was: spot,
            // It comes from -z, so it faces the other way.
            heading: std::f32::consts::PI,
            state: TankState::Attacking,
            goal: Spot::new(x, PAST_THE_LINE),
            stays: false,
            model: Model::T26,
            turret: std::f32::consts::PI,
            gun_ready_at: now,
            hull_gun_ready_at: now,
            cannon_ready_at: now,
            on_guard_until: 0,
            has_the_range_of: None,
        }
    }

    /// One that stands here until its side is beaten.
    pub(crate) fn that_stays(spot: Spot, now: u64) -> Self {
        Self {
            person: Person::default(),
            spot,
            was: spot,
            stays: true,
            ..Self::new(spot.x, now)
        }
    }

    /// One of the Finns, who came from the other side.
    pub(crate) fn is_finnish(self) -> Self {
        Self {
            model: Model::Vickers,
            heading: 0.0,
            turret: 0.0,
            ..self
        }
    }

    /// Its crew has just seen enemies.
    #[cfg(test)]
    pub(crate) fn with_a_crew_on_guard(self) -> Self {
        Self {
            on_guard_until: u64::MAX,
            ..self
        }
    }

    /// Its cannon isn't ready the moment it gets here.
    pub(crate) fn still_loads(mut self, now: u64, random: &mut SeededRandom) -> Self {
        self.cannon_ready_at = now + random.pick(0..=*CANNON_RELOAD.end());
        self
    }

    /// The crew has someone to shoot at. Returns whether it is ready for that, because nobody shoots the
    /// moment enemies turn up.
    fn is_on_guard(&mut self, now: u64, random: &mut SeededRandom) -> bool {
        let is_ready = now < self.on_guard_until;
        self.on_guard_until = now + ON_GUARD_FOR;
        if !is_ready {
            let reacts_at = now + random.pick(REACTS_IN);
            for ready_at in [
                &mut self.gun_ready_at,
                &mut self.hull_gun_ready_at,
                &mut self.cannon_ready_at,
            ] {
                *ready_at = reacts_at.max(*ready_at);
            }
        }
        is_ready
    }

    /// How far to each side its next shell can fall from men who are there.
    fn misses_by(&self, at: Spot) -> f32 {
        let has_the_range = |last: Spot| last.distance(at) <= HAS_THE_RANGE_WITHIN;
        if self.has_the_range_of.is_some_and(has_the_range) {
            CANNON_MISSES_BY
        } else {
            CANNON_MISSES_BY * WITHOUT_THE_RANGE
        }
    }

    /// Goes on from the same place on another piece of ground.
    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        self.was = from.moved(self.was, to);
        self.spot = from.moved(self.spot, to);
        self.goal = from.moved(self.goal, to);
        self.has_the_range_of = self.has_the_range_of.map(|spot| from.moved(spot, to));
        self.heading += from.turn() - to.turn();
        self.turret += from.turn() - to.turn();
    }

    /// It stands or drives here with a group that isn't in a fight.
    pub(crate) fn goes_with_its_men(&mut self, spot: Spot) {
        self.goal = spot;
    }

    /// One more step towards its place in its group, which moves once in so many steps.
    pub(crate) fn keeps_up(&mut self, steps: f32) {
        self.was = self.spot;
        let away = self.spot.distance(self.goal);
        if away > 0.1 {
            let gets = (away / steps).clamp(DRIVE / 2.0, DRIVE);
            self.heading = self.spot.heading_to(self.goal);
            self.spot = self.spot.between(self.goal, (gets / away).min(1.0));
        }
    }

    pub(crate) fn is_soviet(&self) -> bool {
        self.model.side() == Side::Soviets
    }

    /// Whether it is on its way back.
    pub(crate) fn returns(&self) -> bool {
        self.state == TankState::Returning
    }

    /// Drives on out of the platoon's sight.
    pub(crate) fn leaves(&mut self) {
        if self.runs() {
            self.state = TankState::Gone;
        }
    }

    /// It may have been somewhere before the fight began.
    pub(crate) fn from(mut self, here: Option<&Spot>) -> Self {
        if let Some(here) = here {
            (self.spot, self.was, self.goal.x) = (*here, *here, here.x);
        }
        self
    }

    /// One that stood still drives at the platoon.
    pub(crate) fn sets_off(&mut self) {
        self.stays = false;
    }

    pub(crate) fn is_any_model(self, random: &mut SeededRandom) -> Self {
        let model = if random.chance(MEDIUM) {
            Model::T28
        } else {
            Model::T26
        };
        Self { model, ..self }
    }

    /// Whether the machine guns in its hull can be turned on someone there.
    fn hull_guns_reach(&self, spot: Spot) -> bool {
        let turn = self.spot.heading_to(spot) - self.heading;
        self.model == Model::T28 && turn.cos() >= HULL_GUN_TURNS.cos()
    }

    pub(crate) fn is_stopped(&mut self) {
        self.state = TankState::Destroyed;
        self.was = self.spot;
    }

    pub(crate) fn turn_back(&mut self) {
        if self.state == TankState::Attacking {
            self.state = TankState::Returning;
            self.stays = false;
            self.goal = Spot::new(self.spot.x, -EDGE);
        }
    }

    /// Whether it can still drive and shoot here.
    pub fn runs(&self) -> bool {
        matches!(self.state, TankState::Attacking | TankState::Returning)
    }

    /// Where it is this far into the next step.
    pub fn drawn_at(&self, part_of_step: f32) -> Spot {
        self.was.between(self.spot, part_of_step)
    }
}

/// Why nobody in a squad can go after a tank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CantHunt {
    /// None is in the platoon's fight.
    NoTank,
    NoCharge,
}

/// What a tank turns its cannon on.
enum CannonTarget {
    /// One of the other side, in another fight.
    Tank(Fight, usize, Model),
    Gun,
    /// One in another fight.
    FarGun(Fight),
    Bunker(usize),
    Men,
}

/// Chance that a shell hits a gun or a bunker this far away.
fn hits_a_small_target(metres: f32) -> f32 {
    CANNON_AIM * (1.0 - metres / FURTHEST_SHELL).max(0.0)
}

impl Battle {
    pub fn tanks(&self) -> &[Tank] {
        &self.tanks
    }

    /// Destroyed today.
    pub fn tanks_destroyed(&self) -> usize {
        self.wrecks() - self.old_wrecks
    }

    pub(crate) fn wrecks(&self) -> usize {
        let destroyed = |tank: &&Tank| tank.state == TankState::Destroyed;
        self.tanks.iter().filter(destroyed).count()
    }

    pub(crate) fn tanks_run(&self) -> bool {
        self.tanks.iter().any(Tank::runs)
    }

    /// Whether so few attackers are around this tank that men can get close to it.
    pub fn is_alone(&self, tank: &Tank) -> bool {
        let escorts = |soviet: &&Fighter| {
            soviet.role.is_soviet()
                && !soviet.fallen
                && soviet.spot.distance(tank.spot) <= ESCORTS_WITHIN
        };
        self.fighters.iter().filter(escorts).count() < ESCORT
    }

    /// Whether anyone on foot points out targets to its crew, also from another fight.
    fn has_eyes(&self, tank: &Tank) -> bool {
        let escorts = self.crossfire.strangers.iter().filter(|it| {
            it.is_soviet == tank.is_soviet() && it.spot.distance(tank.spot) <= ESCORTS_WITHIN
        });
        !self.is_alone(tank) || escorts.count() >= ESCORT
    }

    pub(crate) fn drive_tanks(&mut self, now: u64, random: &mut SeededRandom) {
        let engaged = now < self.last_fire_at + STAYS_ENGAGED;
        for index in 0..self.tanks.len() {
            let mut tank = self.tanks[index];
            tank.was = tank.spot;
            if tank.runs() && !tank.stays && !(engaged && self.waits_for_infantry(&tank)) {
                let distance = tank.spot.distance(tank.goal);
                if distance > 0.0 {
                    let ahead = tank.spot.heading_to(tank.goal);
                    tank.turret += ahead - tank.heading;
                    tank.heading = ahead;
                    tank.spot = tank.spot.between(tank.goal, (DRIVE / distance).min(1.0));
                    self.works.flatten(tank.spot);
                } else if tank.state == TankState::Returning {
                    tank.state = TankState::Gone;
                    if self.in_the_sector {
                        self.departed.tanks.push((tank.person, tank.spot, true));
                    }
                } else {
                    // Behind the line it drives about without a plan.
                    tank.goal = Spot::new(
                        random.between(-50.0, 50.0),
                        random.between(LINE + 8.0, LINE + 40.0),
                    );
                }
            }
            self.tanks[index] = tank;
        }
    }

    fn waits_for_infantry(&self, tank: &Tank) -> bool {
        let behind = |soviet: &Fighter| {
            soviet.role.is_soviet() && !soviet.fallen && soviet.spot.z < tank.spot.z - LEAD
        };
        // It rolls over the barbed wire first, because the men need the gap.
        tank.state == TankState::Attacking
            && !self.works.needs_a_gap(tank.spot)
            && (SUPPORTS_FROM..LINE).contains(&tank.spot.z)
            && self.fighters.iter().any(behind)
    }

    pub(crate) fn tanks_shoot(
        &mut self,
        now: u64,
        random: &mut SeededRandom,
        events: &mut Vec<Event>,
    ) {
        for index in 0..self.tanks.len() {
            let tank = self.tanks[index];
            if !tank.runs() {
                continue;
            }
            let muzzle = self.muzzle_of_a_tank(&tank);
            let seen = self.seen_from(&tank, SEES_WITHIN);
            let seen = seen.map(|target| (target, 1.0));
            let target = seen.or_else(|| Some((self.hidden_from(&tank)?, BLINDLY)));
            let is_soviet = tank.is_soviet();
            let furthest = if !self.has_eyes(&tank) {
                SEES_ALONE_WITHIN
            } else {
                SEES_WITHIN
            };
            let in_reach = |spot: Spot| {
                (BLIND_WITHIN..=furthest).contains(&spot.distance(tank.spot))
                    && self.has_a_clear_shot(&muzzle, spot)
            };
            let stranger = self.nearest_stranger(is_soviet, tank.spot, in_reach);
            let close = target.map(|(target, _)| self.fighters[target].spot);
            let is_calm = now >= tank.on_guard_until;
            let is_anyone_there = target.is_some()
                || stranger.is_some()
                || is_calm && self.cannon_target(&tank, None, now).is_some();
            if is_anyone_there && !self.tanks[index].is_on_guard(now, random) {
                continue;
            }
            if let Some((stranger, _)) = stranger.filter(|_| target.is_none())
                && tank.gun_ready_at <= now
            {
                let there = self.crossfire.strangers[stranger].spot;
                self.tanks[index].gun_ready_at = now + random.pick(GUN_RELOAD);
                self.tanks[index].turret = tank.spot.heading_to(there);
                self.fires_a_burst_at_strangers(&muzzle, stranger, GUN_AIM, now, random);
            }
            if let Some((target, sees)) = target {
                let spot = self.fighters[target].spot;
                let hull_gun_fires = tank.hull_gun_ready_at <= now && tank.hull_guns_reach(spot);
                let is_ready = tank.gun_ready_at <= now || hull_gun_fires;
                let is_clear = is_ready && self.has_a_clear_shot(&muzzle, spot);
                if is_clear && tank.gun_ready_at <= now {
                    self.tanks[index].gun_ready_at = now + random.pick(GUN_RELOAD);
                    self.tanks[index].turret = tank.spot.heading_to(spot);
                    self.fire_a_burst(&muzzle, target, GUN_AIM * sees, now, random);
                }
                if is_clear && hull_gun_fires {
                    self.tanks[index].hull_gun_ready_at = now + random.pick(GUN_RELOAD);
                    self.fire_a_burst(&muzzle, target, HULL_GUN_AIM * sees, now, random);
                }
            }
            if tank.cannon_ready_at > now {
                continue;
            }
            let Some((at, what)) = self.cannon_target(&tank, close, now) else {
                continue;
            };
            self.tanks[index].on_guard_until = now + ON_GUARD_FOR;
            let takes = takes_longer(tank.spot.distance(at)) * random.pick(CANNON_RELOAD) as f32;
            self.tanks[index].cannon_ready_at = now + takes as u64;
            self.tanks[index].turret = tank.spot.heading_to(at);
            match what {
                CannonTarget::Tank(fight, which, model) => {
                    self.is_seen_shelling(tank.spot, at, now);
                    let stops = stops_at(tank.spot.distance(at)) * model.lets_through();
                    let blow = if random.chance(stops) {
                        Blow::StopsATank(which)
                    } else {
                        Blow::MissesATank
                    };
                    self.crossfire.heavy.push((Some(fight), blow));
                }
                CannonTarget::Gun => self.shell_the_tank_gun(tank.spot, now, random, events),
                CannonTarget::FarGun(fight) => {
                    self.is_seen_shelling(tank.spot, at, now);
                    if random.chance(hits_a_small_target(tank.spot.distance(at))) {
                        self.crossfire.heavy.push((Some(fight), Blow::HitsTheGun));
                    }
                }
                CannonTarget::Bunker(bunker) => {
                    self.shell_bunker(tank.spot, bunker, now, random, events);
                }
                CannonTarget::Men => {
                    self.shell_men(&tank, at, now, random);
                    self.tanks[index].has_the_range_of = Some(at);
                }
            }
        }
    }

    /// Enemy tanks come first, then guns that can stop it, then bunkers, then men. Whoever is close comes before anyone
    /// far away.
    fn cannon_target(
        &self,
        tank: &Tank,
        close: Option<Spot>,
        now: u64,
    ) -> Option<(Spot, CannonTarget)> {
        let sight = self.sight(now).of(FURTHEST_SHELL);
        let enemy = |what: Hard, spot: Spot| {
            matches!(what, Hard::Tank(_, model) if model.side() != tank.model.side())
                && spot.distance(tank.spot) <= sight
        };
        if let Some((fight, Hard::Tank(which, model), spot)) =
            self.nearest_hard_target(tank.spot, enemy)
        {
            return Some((spot, CannonTarget::Tank(fight, which, model)));
        }
        let is_soviet = tank.is_soviet();
        if is_soviet && self.sees_the_tank_gun(tank, now) {
            return Some((TankGun::SPOT, CannonTarget::Gun));
        }
        let is_gun = |what: Hard, spot: Spot| {
            is_soviet && what == Hard::Gun && spot.distance(tank.spot) <= sight
        };
        if let Some((fight, _, spot)) = self.nearest_hard_target(tank.spot, is_gun) {
            return Some((spot, CannonTarget::FarGun(fight)));
        }
        if let Some(bunker) = self.bunker_ahead_of(tank, now).filter(|_| is_soviet) {
            let spot = self.works.bunkers()[bunker].spot;
            return Some((spot, CannonTarget::Bunker(bunker)));
        }
        let far = || {
            // Without infantry to point out targets, it sees nobody so far away.
            let within = BLIND_WITHIN..=sight;
            self.has_eyes(tank)
                .then(|| self.nearest_soft_target(tank.spot, is_soviet, within))
                .flatten()
        };
        close.or_else(far).map(|spot| (spot, CannonTarget::Men))
    }

    /// The tank that this man runs at. Until it is close, a hunter waits for it with his squad.
    pub(crate) fn runs_at(&self, man: &Fighter) -> Option<usize> {
        let is_close = |tank: &usize| self.tanks[*tank].spot.distance(man.spot) <= RUNS_WITHIN;
        man.hunts.filter(is_close)
    }

    /// Whether someone in this squad could go after a tank, or what is missing for that.
    pub fn can_hunt(&self, squad: usize) -> Result<(), CantHunt> {
        let could = |man: &&Fighter| {
            let is_told = man.role == Role::Finn(squad) && !man.by_hand;
            is_told && man.can_run() && man.charges > 0
        };
        if !self.tanks_run() {
            Err(CantHunt::NoTank)
        } else if !self.fighters.iter().any(|man| could(&man)) {
            Err(CantHunt::NoCharge)
        } else {
            Ok(())
        }
    }

    /// How many men of a squad are after a tank.
    pub fn hunters(&self, squad: usize) -> usize {
        self.count(|man| man.role == Role::Finn(squad) && man.hunts.is_some())
    }

    /// The nearest man in the trench, whom the crew can't see. It shoots at the trench all the same.
    fn hidden_from(&self, tank: &Tank) -> Option<usize> {
        if self.works.are_missing() || self.is_alone(tank) {
            return None;
        }
        let in_reach = BLIND_WITHIN..=SEES_WITHIN;
        self.nearest_of(tank.spot, |man| {
            let away = man.spot.distance(tank.spot);
            man.holds()
                && !tank.is_crept_up_on_by(man)
                && in_reach.contains(&away)
                && away <= self.is_seen_within(man)
        })
    }

    /// A shell from its cannon lands close to where it was aimed. Like any other shell, it hits whoever
    /// is there, also its own side.
    fn shell_men(&mut self, tank: &Tank, at: Spot, now: u64, random: &mut SeededRandom) {
        let falls = (tank.misses_by(at), tank.model.throws());
        self.fires_a_shell((tank.spot, at), falls, now, random);
    }

    /// The nearest enemy the crew can see and aim at.
    pub(crate) fn seen_from(&self, tank: &Tank, within: f32) -> Option<usize> {
        let furthest = if self.is_alone(tank) {
            SEES_ALONE_WITHIN
        } else {
            within
        };
        let away = |index: usize| self.fighters[index].spot.distance(tank.spot);
        let close = (0..self.fighters.len()).filter(|index| {
            let man = &self.fighters[*index];
            let is_an_enemy = man.role.is_soviet() != tank.is_soviet();
            if !is_an_enemy || man.fallen || !man.is_here() || tank.is_crept_up_on_by(man) {
                return false;
            }
            let sees_within = if self.keeps_down(man) {
                FINDS_HIDDEN_WITHIN
            } else {
                furthest.min(self.is_seen_within(man))
            };
            (BLIND_WITHIN..=sees_within).contains(&away(*index))
        });
        let turret = Eyes {
            spot: tank.spot,
            high: TURRET,
            stands_at: None,
        };
        nearest_where(close, away, |index| {
            let man = &self.fighters[*index];
            self.sees(turret, self.shows(man))
        })
    }

    /// The nearest bunker that has fired in front of a tank that hasn't reached the line.
    fn bunker_ahead_of(&self, tank: &Tank, now: u64) -> Option<usize> {
        let bunkers = self.works.bunkers().iter().enumerate();
        bunkers
            .filter(|(_, bunker)| {
                !bunker.destroyed
                    && now < bunker.seen_until
                    && bunker.spot.z > tank.spot.z
                    && bunker.spot.distance(tank.spot) <= self.sight(now).of(FURTHEST_SHELL)
            })
            .min_by(|(_, a), (_, b)| {
                let distance = |spot: Spot| spot.distance(tank.spot);
                distance(a.spot).total_cmp(&distance(b.spot))
            })
            .map(|(index, _)| index)
    }

    /// A gun that can stop it matters more to a tank than anything else.
    fn sees_the_tank_gun(&self, tank: &Tank, now: u64) -> bool {
        let is_seen = self.works.tank_gun.is_some_and(|gun| gun.is_seen(now));
        let is_ahead = TankGun::SPOT.z > tank.spot.z;
        is_seen
            && is_ahead
            && TankGun::SPOT.distance(tank.spot) <= self.sight(now).of(FURTHEST_SHELL)
    }

    fn shell_the_tank_gun(
        &mut self,
        from: Spot,
        now: u64,
        random: &mut SeededRandom,
        events: &mut Vec<Event>,
    ) {
        self.shots.push(Shot {
            from,
            to: TankGun::SPOT,
            weapon: Weapon::Cannon,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        if random.chance(hits_a_small_target(from.distance(TankGun::SPOT))) {
            self.loses_the_tank_gun(events);
        }
    }

    fn shell_bunker(
        &mut self,
        from: Spot,
        index: usize,
        now: u64,
        random: &mut SeededRandom,
        events: &mut Vec<Event>,
    ) {
        let bunker = self.works.bunkers()[index];
        self.shots.push(Shot {
            from,
            to: bunker.spot,
            weapon: Weapon::Cannon,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        if random.chance(hits_a_small_target(from.distance(bunker.spot))) {
            self.lose_a_bunker(index, random, events);
        }
    }

    /// A bunker is destroyed, and those inside may fall with it.
    pub(crate) fn lose_a_bunker(
        &mut self,
        index: usize,
        random: &mut SeededRandom,
        events: &mut Vec<Event>,
    ) {
        let bunker = self.works.bunkers()[index];
        for fighter in &mut self.fighters {
            if fighter.is_here() && bunker.holds(fighter.spot) {
                fighter.fallen |= random.chance(DIES_WITH_THE_BUNKER);
            }
        }
        self.works.bunkers_mut()[index].destroyed = true;
        events.push(Event::BunkerLost);
    }

    /// Anyone close enough to a tank throws a charge at it. The Platoon Leader and the player do it by hand.
    pub(crate) fn throw_charges(&mut self, now: u64, random: &mut SeededRandom) {
        for tank in 0..self.tanks.len() {
            for man in 1..self.fighters.len() {
                if !self.fighters[man].by_hand && self.can_throw(man, tank, now) {
                    self.throw(man, tank, now, random);
                }
            }
        }
        for fighter in &mut self.fighters {
            let done = |tank: usize| fighter.charges == 0 || !self.tanks[tank].runs();
            if fighter.hunts.is_some_and(done) {
                fighter.hunts = None;
            }
        }
    }

    pub(crate) fn can_throw(&self, man: usize, tank: usize, now: u64) -> bool {
        let (fighter, tank) = (&self.fighters[man], &self.tanks[tank]);
        tank.runs()
            && fighter.can_fight()
            && fighter.charges > 0
            && fighter.next_throw_at <= now
            && fighter.spot.distance(tank.spot) <= THROWS_WITHIN
    }

    pub(crate) fn throw(&mut self, man: usize, tank: usize, now: u64, random: &mut SeededRandom) {
        let to = self.tanks[tank].spot;
        let fighter = &mut self.fighters[man];
        fighter.charges -= 1;
        fighter.next_throw_at = now + NEXT_THROW;
        fighter.heading = fighter.spot.heading_to(to);
        let placed = fighter.hunts.is_some() || fighter.role == Role::Leader || fighter.by_hand;
        self.shots.push(Shot {
            from: fighter.spot,
            to,
            weapon: Weapon::Charge,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        if random.chance(if placed { PLACED } else { THROWN }) {
            self.tanks[tank].is_stopped();
        }
    }

    /// Sends two men of a squad after the nearest tank.
    pub(crate) fn hunt(&mut self, squad: usize) {
        let Some(middle) = self.middle_of(squad) else {
            return;
        };
        let tanks = self.tanks.iter().enumerate();
        let nearest = tanks
            .filter(|(_, tank)| tank.runs())
            .min_by(|(_, a), (_, b)| {
                let distance = |tank: &Tank| tank.spot.distance(middle);
                distance(a).total_cmp(&distance(b))
            });
        if let Some((tank, _)) = nearest {
            self.hunt_down(squad, tank);
        }
    }

    /// Sends two men of a squad after this tank.
    fn hunt_down(&mut self, squad: usize, tank: usize) {
        let target = self.tanks[tank].spot;
        let mut men: Vec<usize> = (0..self.fighters.len())
            .filter(|man| {
                let fighter = &self.fighters[*man];
                fighter.role == Role::Finn(squad)
                    && !fighter.by_hand
                    && fighter.can_run()
                    && fighter.charges > 0
                    && fighter.hunts.is_none()
            })
            .collect();
        men.sort_by(|a, b| {
            let distance = |man: usize| self.fighters[man].spot.distance(target);
            distance(*a).total_cmp(&distance(*b))
        });
        let already = |man: &&Fighter| {
            man.role == Role::Finn(squad) && man.hunts == Some(tank) && !man.fallen
        };
        let missing = HUNTERS.saturating_sub(self.fighters.iter().filter(already).count());
        for man in men.into_iter().take(missing) {
            self.fighters[man].hunts = Some(tank);
        }
    }

    /// Without the player, a squad keeps down while tanks come ahead of their infantry, and goes
    /// after a tank that is on its own.
    pub(crate) fn squads_decide(&mut self) {
        for squad in (0..self.squads())
            .filter(|squad| self.led != Some(*squad))
            .collect::<Vec<_>>()
        {
            let Some(middle) = self.middle_of(squad) else {
                continue;
            };
            let coming = |tank: &Tank| tank.state == TankState::Attacking && tank.spot.z < LINE;
            let infantry_close = self.fighters.iter().any(|soviet| {
                soviet.role.is_soviet()
                    && !soviet.fallen
                    && soviet.spot.z > LINE - SQUADS_OPEN_FIRE_WITHIN
            });
            self.holds_fire[squad] = false;
            self.down[squad] = self.tanks.iter().any(coming) && !infantry_close;
            let hunted = |tank: usize| {
                let mut men = self.fighters.iter();
                men.any(|man| man.hunts == Some(tank) && !man.fallen)
            };
            let mut tanks = self.tanks.iter().enumerate();
            let target = tanks.position(|(index, tank)| {
                tank.runs()
                    && tank.spot.distance(middle) <= HUNTS_WITHIN
                    && self.is_alone(tank)
                    && !hunted(index)
            });
            if let Some(tank) = target {
                self.hunt_down(squad, tank);
            }
        }
    }

    /// The middle of a squad's men, if any are left.
    pub(crate) fn middle_of(&self, squad: usize) -> Option<Spot> {
        let (mut x, mut z, mut men) = (0.0, 0.0, 0);
        for fighter in &self.fighters {
            if fighter.role == Role::Finn(squad) && fighter.can_fight() {
                x += fighter.spot.x;
                z += fighter.spot.z;
                men += 1;
            }
        }
        (men > 0).then(|| Spot::new(x / men as f32, z / men as f32))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::NOON;
    use crate::drawn::{is_about, quarters, rarely, sight};

    /// Whatever a tank can do, and whether it already is where it wants to be.
    fn any_tank() -> impl Strategy<Value = (Tank, bool)> {
        let state = prop::sample::select(vec![
            TankState::Attacking,
            TankState::Attacking,
            TankState::Returning,
            TankState::Destroyed,
            TankState::Gone,
        ]);
        let z = prop_oneof![-EDGE..LINE + 40.0, SUPPORTS_FROM..LINE];
        let place = (-50.0..50.0_f32, z).prop_map(|(x, z)| Spot::new(x, z));
        let stays = prop::bool::weighted(0.2);
        let turns = (-3.0..3.0_f32, -3.0..3.0_f32);
        let all = (state, place.clone(), place, any::<bool>(), stays, turns);
        all.prop_map(|(state, spot, goal, is_there, stays, (heading, turret))| {
            let goal = if is_there { spot } else { goal };
            let tank = Tank {
                state,
                spot,
                goal,
                stays,
                heading,
                turret,
                ..Tank::new(0.0, 0)
            };
            (tank, is_there)
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 1024, ..Default::default() })]

        /// A tank drives straight to where it wants to be, with its turret turned as it was. It stays
        /// where it is if it can't drive or was told to stay, and under fire while it waits for its
        /// infantry. Whoever is back in the woods is gone, and whoever is past the line drives about there.
        #[test]
        fn a_tank_drives_straight_to_its_goal_unless_it_has_to_wait(
            seed in any::<u64>(),
            (before, is_there) in any_tank(),
            ago in prop_oneof![Just(STAYS_ENGAGED - 1), Just(STAYS_ENGAGED), 0..2 * STAYS_ENGAGED],
            is_followed in any::<bool>(),
        ) {
            let mut battle = crate::aim::tests::alone();
            (battle.in_the_sector, battle.tanks) = (true, vec![before]);
            if is_followed {
                battle.fighters.push(Fighter::new(Role::Soviet(0), Spot::new(0.0, -EDGE), 0));
            }
            battle.last_fire_at = NOON - ago;
            let has_to_wait = ago < STAYS_ENGAGED && battle.waits_for_infantry(&before);
            battle.drive_tanks(NOON, &mut SeededRandom::new(seed));
            let tank = battle.tanks[0];
            let away = before.spot.distance(before.goal);
            prop_assert_eq!(tank.was, before.spot);
            if !before.runs() || before.stays || has_to_wait {
                prop_assert_eq!(tank, Tank { was: before.spot, ..before });
            } else if !is_there {
                let metres = tank.spot.distance(before.spot);
                prop_assert!((metres - DRIVE.min(away)).abs() < 1e-3, "{metres} {away}");
                prop_assert!((metres + tank.spot.distance(tank.goal) - away).abs() < 1e-3);
                prop_assert_eq!(tank.heading, before.spot.heading_to(before.goal));
                let turned = (tank.turret - tank.heading) - (before.turret - before.heading);
                prop_assert!(turned.abs() < 1e-3);
                prop_assert_eq!((tank.state, tank.goal), (before.state, before.goal));
            } else if before.returns() {
                prop_assert_eq!((tank.state, tank.spot), (TankState::Gone, before.spot));
            } else {
                prop_assert_eq!((tank.state, tank.spot), (before.state, before.spot));
                prop_assert!(tank.goal.x.abs() < EDGE && (LINE..EDGE).contains(&tank.goal.z));
            }
            let has_gone = before.runs() && tank.state == TankState::Gone;
            let departed = has_gone.then_some((tank.person, tank.spot, true));
            prop_assert_eq!(&battle.departed.tanks, &Vec::from_iter(departed));
        }

        /// Tanks past the line drive about on both sides of it.
        #[test]
        fn tanks_past_the_line_drive_to_both_sides(seed in any::<u64>(), x in -50.0..50.0_f32) {
            let mut battle = crate::aim::tests::alone();
            let there = Spot::new(x, PAST_THE_LINE);
            battle.tanks = vec![Tank { spot: there, goal: there, ..Tank::new(x, 0) }; 40];
            battle.drive_tanks(NOON, &mut SeededRandom::new(seed));
            let goes_right = battle.tanks.iter().filter(|it| it.goal.x > 0.0).count();
            prop_assert!(0 < goes_right && goes_right < 40, "{goes_right}");
        }
    }

    fn model() -> impl Strategy<Value = Model> {
        prop::sample::select(vec![Model::T26, Model::T28, Model::Vickers])
    }

    fn around() -> impl Strategy<Value = Spot> {
        (-1_200.0..1_200.0_f32, -1_200.0..1_200.0_f32).prop_map(|(x, z)| Spot::new(x, z))
    }

    const FAR: Spot = Spot::new(0.0, 5_000.0);

    proptest! {
        /// The nearest enemy tank in sight comes before any gun, man or bunker, for both sides.
        #[test]
        fn a_tank_fires_at_the_nearest_enemy_tank_before_anything_else(
            ours in model(),
            tanks in prop::collection::vec((model(), around()), 0..6),
            gun in around(),
            man in around(),
            now in prop::sample::select(vec![0, NOON]),
        ) {
            let mut battle = Battle::new(&mut SeededRandom::new(1));
            let mut tank = Tank::that_stays(Spot::new(0.0, 0.0), 0);
            tank.model = ours;
            let fight = Fight::Neighbour(1);
            battle.crossfire.hard = vec![(fight, Hard::Gun, gun)];
            let hard = tanks.iter().enumerate();
            let hard = hard.map(|(which, (model, spot))| (fight, Hard::Tank(which, *model), *spot));
            battle.crossfire.hard.extend(hard);
            let enemies = tanks.iter().filter(|(model, spot)| {
                model.side() != ours.side() && spot.distance(tank.spot) <= battle.sight(now).of(FURTHEST_SHELL)
            });
            let away = |spot: &Spot| spot.distance(tank.spot);
            let nearest = enemies.map(|(_, spot)| away(spot)).min_by(f32::total_cmp);
            let target = battle.cannon_target(&tank, Some(man), now);
            match (&target, nearest) {
                (Some((spot, CannonTarget::Tank(_, which, model))), Some(nearest)) => {
                    prop_assert!((away(spot) - nearest).abs() < 0.01);
                    prop_assert_eq!(tanks[*which], (*model, *spot));
                    prop_assert!(model.side() != ours.side());
                }
                (Some((_, CannonTarget::Tank(..))), None) => prop_assert!(false, "nobody is there"),
                (_, nearest) => prop_assert_eq!(nearest, None),
            }
            // The only anti-tank guns are Finnish.
            if let Some((_, CannonTarget::Gun | CannonTarget::FarGun(_))) = target {
                prop_assert!(ours.side() == Side::Soviets);
            }
        }

        #[test]
        fn nobody_in_a_tank_shoots_the_moment_an_enemy_turns_up(
            model in model(), away in 10.0..80.0_f32, calm in 0..2 * ON_GUARD_FOR, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = Battle::new(random);
            battle.fighters.truncate(1);
            let man = Spot::new(0.0, 0.0);
            let side = if model.side() == Side::Soviets { Role::Finn(0) } else { Role::Soviet(0) };
            battle.fighters[0] = Fighter::new(side, man, 0);
            let mut tank = Tank::that_stays(Spot::new(0.0, -away), 0);
            tank.model = model;
            // Without men around it, the crew sees less.
            tank.spot.z = tank.spot.z.max(1.0 - SEES_ALONE_WITHIN);
            battle.tanks = vec![tank];
            let first_shot = |battle: &mut Battle, from: u64, random: &mut SeededRandom| {
                battle.shots.clear();
                (from..from + ON_GUARD_FOR).find(|now| {
                    battle.fighters[0] = Fighter::new(side, man, 0);
                    battle.tanks_shoot(*now, random, &mut Vec::new());
                    !battle.shots.is_empty() || battle.bullets_in_the_air() > 0
                })
            };
            let begins = first_shot(&mut battle, NOON, random).expect("it shoots in the end");
            prop_assert!(REACTS_IN.contains(&(begins - NOON)), "{}", begins - NOON);
            // Whoever comes back soon finds the crew ready for him.
            let again = begins + calm;
            battle.tanks[0].on_guard_until = begins + ON_GUARD_FOR;
            (battle.tanks[0].gun_ready_at, battle.tanks[0].cannon_ready_at) = (0, 0);
            battle.bullets.clear();
            let next = first_shot(&mut battle, again, random).expect("it shoots again");
            prop_assert_eq!(next == again, calm < ON_GUARD_FOR);
        }

        #[test]
        fn a_crew_has_the_range_of_whoever_it_has_shelled(
            model in model(), away in 8.0..24.0_f32, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = Battle::new(random);
            battle.fighters.truncate(1);
            let man = Spot::new(0.0, 0.0);
            let side = if model.side() == Side::Soviets { Role::Finn(0) } else { Role::Soviet(0) };
            let mut tank = Tank::that_stays(Spot::new(0.0, -away), 0);
            tank.model = model;
            battle.tanks = vec![tank];
            let mut has_shelled = false;
            for now in NOON..NOON + 2 * ON_GUARD_FOR {
                battle.shots.clear();
                battle.fighters[0] = Fighter::new(side, man, 0);
                battle.tanks_shoot(now, random, &mut Vec::new());
                has_shelled |= battle.shots.iter().any(|shot| shot.weapon == Weapon::Cannon);
                let has_the_range = battle.tanks[0].misses_by(man) < battle.tanks[0].misses_by(FAR);
                prop_assert_eq!(has_the_range, has_shelled);
            }
            prop_assert!(has_shelled);
        }

        #[test]
        fn the_first_shell_at_someone_falls_further_away_than_the_next(
            model in model(), away in 100.0..900.0_f32, moves in 0.0..100.0_f32, seed: u64,
        ) {
            let furthest = |tank: &Tank, at: Spot| {
                let random = &mut SeededRandom::new(seed);
                let mut battle = Battle::new(random);
                for _ in 0..40 {
                    battle.shell_men(tank, at, NOON, random);
                }
                let off = battle.shots.iter().map(|shot| (shot.to.x - at.x).abs().max((shot.to.z - at.z).abs()));
                off.fold(0.0, f32::max)
            };
            let mut tank = Tank::that_stays(Spot::new(0.0, -away), 0);
            tank.model = model;
            let there = Spot::new(0.0, 0.0);
            let first = furthest(&tank, there);
            tank.has_the_range_of = Some(there);
            let next = furthest(&tank, there);
            prop_assert!(first > 2.0 * next, "{} {}", first, next);
            // Someone who goes a bit further is still in range.
            let moved = Spot::new(moves, 0.0);
            let is_in_range = moves <= HAS_THE_RANGE_WITHIN;
            prop_assert_eq!(tank.misses_by(moved) < tank.misses_by(Spot::new(0.0, 5_000.0)), is_in_range);
        }
    }

    fn spot(within: i32) -> impl Strategy<Value = Spot> {
        (quarters(-within, within), quarters(-within, within)).prop_map(|(x, z)| Spot::new(x, z))
    }

    /// Exactly this far, a little further, or anywhere up to twice as far.
    fn about(limit: f32) -> impl Strategy<Value = f32> {
        prop_oneof![
            Just(limit),
            Just(limit + 0.25),
            quarters(0, 2 * limit as i32)
        ]
    }

    /// Whoever is this far from here, looking this many radians to the left of -z.
    fn ahead(from: Spot, heading: f32, metres: f32) -> Spot {
        Spot::new(
            from.x - heading.sin() * metres,
            from.z - heading.cos() * metres,
        )
    }

    fn state() -> impl Strategy<Value = TankState> {
        prop_oneof![
            3 => Just(TankState::Attacking),
            1 => Just(TankState::Returning),
            1 => Just(TankState::Destroyed),
            1 => Just(TankState::Gone),
        ]
    }

    fn at(spot: Spot) -> Tank {
        Tank::that_stays(spot, 0)
    }

    /// A leader who is nowhere near, then these.
    fn battle_of(men: impl IntoIterator<Item = Fighter>, tanks: Vec<Tank>) -> Battle {
        let mut battle = crate::aim::tests::alone();
        battle.fighters[0].spot = FAR;
        battle.fighters.extend(men);
        battle.tanks = tanks;
        battle
    }

    const VOLLEYS: u64 = 1_000;

    /// A man of the first two squads, or a sergeant.
    #[derive(Clone, Copy, Debug)]
    struct Man {
        role: Role,
        spot: Spot,
        charges: u32,
        /// Fallen, the player, the Radio Man, or hit in the leg.
        fallen: bool,
        by_hand: bool,
        radio_man: bool,
        limps: bool,
        hunts: Option<usize>,
    }

    impl Man {
        fn joins(&self, tanks: usize) -> Fighter {
            let mut man = Fighter::new(self.role, self.spot, 0);
            (man.charges, man.fallen, man.by_hand) = (self.charges, self.fallen, self.by_hand);
            (man.radio_man, man.wounds.leg) = (self.radio_man, self.limps);
            man.hunts = self.hunts.filter(|tank| *tank < tanks);
            man
        }
    }

    fn man() -> impl Strategy<Value = Man> {
        let role = prop_oneof![
            3 => Just(Role::Finn(0)), 1 => Just(Role::Finn(1)), 1 => Just(Role::Sergeant),
        ];
        let hunts = prop::option::weighted(0.4, prop_oneof![2 => Just(0), 1 => 1..3_usize]);
        let all = (role, spot(60), prop_oneof![1 => Just(0), 3 => 1..3_u32]);
        let falls = prop::bool::weighted(0.3);
        let flaws = (falls, rarely(), rarely(), rarely(), hunts);
        (all, flaws).prop_map(|((role, spot, charges), flaws)| {
            let (fallen, by_hand, radio_man, limps, hunts) = flaws;
            Man {
                role,
                spot,
                charges,
                fallen,
                by_hand,
                radio_man,
                limps,
                hunts,
            }
        })
    }

    /// The gun in the strongpoint, which has or hasn't just fired.
    fn gun(is_seen: bool, lost: bool) -> TankGun {
        let (_, gun) = crate::tank_gun::at_first(crate::Land::summa())[0];
        let mut gun = serde_json::to_value(gun).unwrap();
        gun["seen_until"] = (NOON + u64::from(is_seen)).into();
        gun["lost"] = lost.into();
        serde_json::from_value(gun).unwrap()
    }

    /// Someone near a tank, how far from it and whether he has fallen.
    fn near(limit: f32) -> impl Strategy<Value = (f32, bool)> {
        (
            prop_oneof![3 => quarters(0, limit as i32), 2 => about(limit)],
            rarely(),
        )
    }

    proptest! {
        #[test]
        fn the_guns_in_a_hull_only_reach_ahead(
            model in model(), spot in spot(90), heading in -314..=314_i32, off in -314..=314_i32, away in 1..90_i32,
        ) {
            let heading = heading as f32 / 100.0;
            // Never exactly on the limit, where rounding would decide.
            let off = (off as f32 + 0.5) / 100.0;
            let tank = Tank { model, heading, ..at(spot) };
            let reaches = tank.hull_guns_reach(ahead(spot, heading + off, away as f32));
            prop_assert_eq!(reaches, model == Model::T28 && off.abs() <= HULL_GUN_TURNS);
        }

        /// What happens to a tank only happens to one that can still drive.
        #[test]
        fn only_a_tank_that_runs_turns_back_or_leaves((before, _) in any_tank(), loads: u64, x in quarters(-50, 50)) {
            let after = |change: fn(&mut Tank)| {
                let mut tank = before;
                change(&mut tank);
                tank
            };
            let runs = [TankState::Attacking, TankState::Returning].contains(&before.state);
            prop_assert_eq!(before.runs(), runs);
            prop_assert_eq!(before.returns(), before.state == TankState::Returning);
            let state = if runs { TankState::Gone } else { before.state };
            prop_assert_eq!(after(Tank::leaves), Tank { state, ..before });
            let goal = Spot::new(before.spot.x, -EDGE);
            let turned = Tank { state: TankState::Returning, stays: false, goal, ..before };
            let attacks = before.state == TankState::Attacking;
            prop_assert_eq!(after(Tank::turn_back), if attacks { turned } else { before });
            let wreck = Tank { state: TankState::Destroyed, was: before.spot, ..before };
            prop_assert_eq!(after(Tank::is_stopped), wreck);
            prop_assert_eq!(after(Tank::sets_off), Tank { stays: false, ..before });
            // One that comes from somewhere keeps its way ahead.
            let here = Spot::new(x, before.spot.z);
            let goal = Spot::new(x, before.goal.z);
            prop_assert_eq!(before.from(Some(&here)), Tank { spot: here, was: here, goal, ..before });
            prop_assert_eq!(before.from(None), before);
            let loaded = before.still_loads(NOON, &mut SeededRandom::new(loads));
            prop_assert!((NOON..=NOON + CANNON_RELOAD.end()).contains(&loaded.cannon_ready_at));
            prop_assert_eq!(Tank { cannon_ready_at: before.cannon_ready_at, ..loaded }, before);
        }

        #[test]
        fn a_new_tank_faces_the_other_side_and_drives_there(x in quarters(-50, 50), spot in spot(90), now in 0..NOON) {
            let (comes, stays) = (Tank::new(x, now), Tank::that_stays(spot, now));
            prop_assert!(comes.runs() && comes.is_soviet() && comes.spot.z < 0.0 && (LINE..EDGE).contains(&comes.goal.z));
            let faces = comes.spot.heading_to(comes.goal);
            prop_assert!((faces - comes.heading).cos() > 0.999 && (faces - comes.turret).cos() > 0.999);
            prop_assert_eq!((stays.spot, stays.was, stays.stays, comes.stays), (spot, spot, true, false));
            let finnish = stays.is_finnish();
            prop_assert!(!finnish.is_soviet() && finnish.spot == spot);
            prop_assert!(finnish.heading.cos() > 0.999 && finnish.turret.cos() > 0.999);
        }

        #[test]
        fn some_soviet_tanks_are_medium_ones(seed: u64, spot in spot(90)) {
            let random = &mut SeededRandom::new(seed);
            let all: Vec<Tank> = (0..400).map(|_| at(spot).is_any_model(random)).collect();
            let medium = all.iter().filter(|tank| tank.model == Model::T28).count();
            prop_assert!(all.iter().all(Tank::is_soviet) && is_about(medium, all.len(), MEDIUM), "{}", medium);
        }

        #[test]
        fn wrecks_of_today_are_those_that_werent_there_before(
            states in prop::collection::vec(state(), 0..6), old in 0..3_usize,
        ) {
            let tanks = states.iter().map(|state| Tank { state: *state, ..at(FAR) });
            let mut battle = battle_of([], tanks.collect());
            let wrecks = states.iter().filter(|it| **it == TankState::Destroyed).count();
            battle.old_wrecks = old.min(wrecks);
            prop_assert_eq!((battle.wrecks(), battle.tanks_destroyed()), (wrecks, wrecks - old.min(wrecks)));
            prop_assert_eq!(battle.tanks_run(), battle.tanks().iter().any(Tank::runs));
        }

        /// It stays at the same place on the map, and looks the same way there.
        #[test]
        fn a_tank_measured_from_elsewhere_hasnt_moved(
            (tank, _) in any_tank(), aimed_at in prop::option::of(spot(90)), was in spot(90),
            (first, second) in (spot(400), spot(400)), (faces, turns) in (-300..=300_i32, -300..=300_i32),
        ) {
            let tank = Tank { was, has_the_range_of: aimed_at, ..tank };
            let land = crate::Land::summa();
            let middle = Site::in_the_country(land, land.ground.by_the_main_roads()[0], 0.0);
            let site = |spot: Spot, faces: i32| {
                Site::in_the_country(land, middle.point(spot), faces as f32 / 100.0)
            };
            let (from, to) = (site(first, faces), site(second, turns));
            let mut moved = tank;
            moved.is_measured_from(&from, &to);
            let is_same = |before: Spot, after: Spot| from.point(before).distance(to.point(after)) < 0.1;
            prop_assert!(is_same(tank.spot, moved.spot) && is_same(tank.was, moved.was));
            prop_assert!(is_same(tank.goal, moved.goal));
            prop_assert_eq!(aimed_at.is_some(), moved.has_the_range_of.is_some());
            if let (Some(before), Some(after)) = (aimed_at, moved.has_the_range_of) {
                prop_assert!(is_same(before, after));
            }
            // Someone in front of the tank is still in front of it, and in front of its turret.
            for (before, after) in [(tank.heading, moved.heading), (tank.turret, moved.turret)] {
                let there = from.moved(ahead(tank.spot, before, 50.0), &to);
                prop_assert!((moved.spot.heading_to(there) - after).cos() > 0.999);
            }
        }

        /// It spreads its way over the steps it has, within what it can drive, and stops where it wants to be.
        #[test]
        fn a_tank_keeps_up_with_its_group_as_fast_as_it_can(
            spot in spot(400), heading in -314..=314_i32, steps in 1..200_i32, percent in prop_oneof![0..=120_i32, 0..=10_000],
        ) {
            // From standing still to far more than it can drive in those steps.
            let metres = steps as f32 * DRIVE * percent as f32 / 100.0;
            let goal = ahead(spot, heading as f32 / 100.0, metres);
            let mut tank = Tank { was: FAR, ..at(spot) };
            tank.goes_with_its_men(goal);
            tank.keeps_up(steps as f32);
            let away = spot.distance(goal);
            let gets = (away / steps as f32).clamp(DRIVE / 2.0, DRIVE).min(away);
            prop_assert_eq!(tank.was, spot);
            if away > 0.2 {
                prop_assert!((tank.spot.distance(spot) - gets).abs() < 1e-3);
                prop_assert!((tank.spot.distance(goal) - (away - gets)).abs() < 1e-3);
                prop_assert_eq!(tank.heading, spot.heading_to(goal));
            }
            prop_assert_eq!((tank.drawn_at(0.0), tank.goal), (tank.was, goal));
            let half = tank.drawn_at(0.5);
            prop_assert!((half.distance(tank.was) - half.distance(tank.spot)).abs() < 1e-3);
        }

        /// While the platoon shoots, a tank in the field doesn't get ahead of its infantry, unless they need it
        /// to open the wire.
        #[test]
        fn a_tank_under_fire_waits_for_its_infantry(
            state in state(), z in prop_oneof![Just(SUPPORTS_FROM), Just(LINE), quarters(-30, 40)],
            behind in prop::collection::vec((prop_oneof![Just(LEAD), Just(LEAD + 0.25), quarters(-20, 40)], rarely()), 0..3),
            is_open: bool, is_soviet in prop::bool::weighted(0.8), ago in prop_oneof![Just(STAYS_ENGAGED - 1), Just(STAYS_ENGAGED)],
        ) {
            let role = if is_soviet { Role::Soviet(0) } else { Role::Finn(0) };
            let men = behind.iter().map(|(behind, fallen)| {
                let mut man = Fighter::new(role, Spot::new(20.0, z - behind), 0);
                man.fallen = *fallen;
                man
            });
            let tank = Tank { state, goal: Spot::new(0.0, 90.0), stays: false, ..at(Spot::new(0.0, z)) };
            let mut battle = battle_of(men, vec![tank]);
            if is_open {
                battle.works.opens_at(0.0);
            }
            battle.last_fire_at = NOON - ago;
            let opens_the_wire = !is_open && z <= *crate::ground::BARBED_WIRE.end();
            let waits = state == TankState::Attacking
                && ago < STAYS_ENGAGED
                && (SUPPORTS_FROM..LINE).contains(&z)
                && !opens_the_wire
                && is_soviet
                && behind.iter().any(|(behind, fallen)| *behind > LEAD && !fallen);
            battle.drive_tanks(NOON, &mut SeededRandom::new(1));
            prop_assert_eq!(battle.tanks[0].spot != tank.spot, tank.runs() && !waits);
        }

        #[test]
        fn a_tank_is_alone_without_enough_men_around_it(
            spot in spot(60), model in model(), soviets in prop::collection::vec(near(ESCORTS_WITHIN), 0..5),
            strangers in prop::collection::vec((near(ESCORTS_WITHIN), any::<bool>()), 0..6), finns in 0..4_usize,
        ) {
            let man = |role, away: f32| Fighter::new(role, Spot::new(spot.x + away, spot.z), 0);
            let men = soviets.iter().map(|(away, fallen)| {
                let mut man = man(Role::Soviet(0), *away);
                man.fallen = *fallen;
                man
            });
            let tank = Tank { model, ..at(spot) };
            let mut battle = battle_of(men.chain((0..finns).map(|_| man(Role::Finn(0), 1.0))), vec![tank]);
            battle.crossfire.strangers = strangers.iter().map(|((away, _), is_soviet)| {
                crate::neighbours::Stranger::in_the_open(Spot::new(spot.x, spot.z + away), *is_soviet)
            }).collect();
            let escorts = soviets.iter().filter(|(away, fallen)| *away <= ESCORTS_WITHIN && !fallen).count();
            let own = strangers.iter().filter(|((away, _), is_soviet)| {
                *away <= ESCORTS_WITHIN && *is_soviet == tank.is_soviet()
            });
            prop_assert_eq!(battle.is_alone(&tank), escorts < ESCORT);
            prop_assert_eq!(battle.has_eyes(&tank), escorts >= ESCORT || own.count() >= ESCORT);
        }

        /// It sees less without infantry around it, and hardly any men who keep down. At night it sees only
        /// those who are close or have just fired.
        #[test]
        fn a_crew_sees_the_nearest_enemy_who_isnt_hidden(
            model in model(), escorts in prop_oneof![Just(0), Just(ESCORT)], is_night: bool,
            men in prop::collection::vec((
                prop_oneof![
                    2 => Just(BLIND_WITHIN), 2 => Just(FINDS_HIDDEN_WITHIN), 2 => Just(SEES_ALONE_WITHIN),
                    1 => Just(SEES_WITHIN), 6 => quarters(0, 100),
                ],
                (rarely(), rarely(), any::<bool>(), any::<bool>(), rarely(), any::<bool>()),
            ), 0..6),
        ) {
            let now = if is_night { 0 } else { NOON };
            let tank = Tank { model, turret: 0.0, ..at(Spot::new(0.0, 0.0)) };
            let is_enemy = |man: &Fighter| man.role.is_soviet() != tank.is_soviet();
            let all = men.iter().map(|(away, (is_own, fallen, is_down, flashes, is_away, is_behind))| {
                let role = match (is_own == &tank.is_soviet(), is_down) {
                    (true, _) => Role::Soviet(0),
                    (false, down) => Role::Finn(usize::from(*down)),
                };
                // Ahead of the turret or behind it, where only a hunter is out of sight.
                let z = if *is_behind { *away } else { -away };
                let mut man = Fighter::new(role, Spot::new(0.0, z), 0);
                if *is_away {
                    man.is_nobody();
                }
                man.fallen = *fallen;
                man.flashes_until = if *flashes { now + 1 } else { now };
                man.hunts = is_down.then_some(0);
                man
            });
            let guards = (0..escorts).map(|_| Fighter::new(Role::Soviet(0), Spot::new(1.0, 0.0), 0));
            let mut battle = battle_of(all.chain(guards), vec![tank]);
            battle.sees_the_clock(now);
            battle.down[1] = true;
            // Hunters run at a tank this close, so those who only keep down hunt nothing.
            for man in &mut battle.fighters {
                if man.spot.z < 0.0 {
                    man.hunts = None;
                }
            }
            let furthest = if battle.is_alone(&tank) { SEES_ALONE_WITHIN } else { SEES_WITHIN };
            let is_seen = |man: &Fighter| {
                let is_there = is_enemy(man) && !man.fallen && man.is_here();
                let within = if battle.keeps_down(man) {
                    FINDS_HIDDEN_WITHIN
                } else {
                    furthest.min(battle.is_seen_within(man))
                };
                let creeps_up = man.hunts.is_some() && man.spot.z > 0.0;
                let away = man.spot.distance(tank.spot);
                is_there && !creeps_up && away >= BLIND_WITHIN && away <= within
            };
            let seen = battle.fighters.iter().filter(|man| is_seen(man));
            let nearest = seen.map(|man| man.spot.distance(tank.spot)).min_by(f32::total_cmp);
            let found = battle.seen_from(&tank, SEES_WITHIN).map(|index| &battle.fighters[index]);
            prop_assert!(found.is_none_or(is_seen));
            prop_assert_eq!(found.map(|man| man.spot.distance(tank.spot)), nearest);
            // Whoever holds the trench is shot at blindly, but not by a tank on its own.
            let is_shot_at = |man: &Fighter| {
                let creeps_up = man.hunts.is_some() && man.spot.z > 0.0;
                let away = man.spot.distance(tank.spot);
                let within = SEES_WITHIN.min(battle.is_seen_within(man));
                !battle.is_alone(&tank) && man.holds() && !creeps_up && away >= BLIND_WITHIN && away <= within
            };
            let hidden = battle.fighters.iter().filter(|man| is_shot_at(man));
            let nearest = hidden.map(|man| man.spot.distance(tank.spot)).min_by(f32::total_cmp);
            let found = battle.hidden_from(&tank).map(|index| battle.fighters[index].spot);
            prop_assert_eq!(found.map(|spot| spot.distance(tank.spot)), nearest);
            // Without a trench there is nothing to shoot at.
            let land = crate::Land::summa();
            let site = Site::in_the_country(land, land.ground.by_the_main_roads()[0], 0.0);
            battle.works = crate::ground::Works::on(site);
            prop_assert_eq!(battle.hidden_from(&tank), None);
        }

        /// Without an enemy tank in sight: the platoon's gun, guns elsewhere, bunkers, and then men.
        #[test]
        fn a_cannon_is_turned_on_whatever_harms_a_tank_the_most(
            model in model(), z in prop_oneof![
                Just(LINE), Just(-900.0), Just(-1_000.0), quarters(-90, 60), Just(crate::ground::Works::new().bunkers()[0].spot.z),
            ],
            is_night in prop::bool::weighted(0.3),
            (has_gun, gun_is_seen, gun_is_lost) in (prop::bool::weighted(0.3), any::<bool>(), rarely()),
            far_gun in prop::option::weighted(0.25, about(500.0)), bunkers in prop::collection::vec((any::<bool>(), rarely()), 2),
            close in prop::option::of(spot(90)), stranger in prop::option::of(about(500.0)), escorts in prop_oneof![Just(0), Just(ESCORT)],
        ) {
            let now = if is_night { 0 } else { NOON };
            let tank = Tank { model, ..at(Spot::new(2.0, z)) };
            let guards = (0..escorts).map(|_| Fighter::new(Role::Soviet(0), Spot::new(1.0, z), 0));
            let mut battle = battle_of(guards, vec![tank]);
            // The guns were seen until noon, or a step longer.
            let is_after = |until: u64| now < until;
            battle.works.tank_gun = has_gun.then(|| gun(gun_is_seen, gun_is_lost));
            let far_gun = far_gun.map(|away| Spot::new(2.0, z - away));
            battle.crossfire.hard = far_gun.iter().map(|spot| (Fight::Neighbour(0), Hard::Gun, *spot)).collect();
            for (bunker, (is_seen, destroyed)) in battle.works.bunkers_mut().iter_mut().zip(&bunkers) {
                (bunker.seen_until, bunker.destroyed) = (NOON + u64::from(*is_seen), *destroyed);
            }
            let stranger = stranger.map(|away| Spot::new(2.0, z - away));
            battle.crossfire.strangers = stranger.iter().map(|spot| {
                crate::neighbours::Stranger::in_the_open(*spot, !tank.is_soviet())
            }).collect();
            let sees = |spot: Spot| spot.distance(tank.spot) <= sight(now);
            let is_soviet = tank.is_soviet();
            let sees_gun = is_soviet && has_gun && !gun_is_lost && is_after(NOON + u64::from(gun_is_seen))
                && z < TankGun::SPOT.z && sees(TankGun::SPOT);
            let sees_far_gun = is_soviet && far_gun.is_some_and(sees);
            let away = |spot: Spot| spot.distance(tank.spot);
            let fired = battle.works.bunkers().iter().filter(|bunker| {
                is_soviet && !bunker.destroyed && is_after(bunker.seen_until) && z < bunker.spot.z && sees(bunker.spot)
            });
            let bunker = fired.map(|bunker| away(bunker.spot)).min_by(f32::total_cmp);
            // A Finnish tank also sees the Soviets around it who are far enough away.
            let sees_men = battle.has_eyes(&tank);
            let far = stranger.filter(|spot| sees_men && sees(*spot) && away(*spot) >= BLIND_WITHIN);
            let target = battle.cannon_target(&tank, close, now);
            match target {
                Some((_, CannonTarget::Tank(..))) => prop_assert!(false, "no tank is there"),
                Some((spot, CannonTarget::Gun)) => prop_assert!(sees_gun && spot == TankGun::SPOT),
                Some((spot, CannonTarget::FarGun(_))) => {
                    prop_assert!(!sees_gun && sees_far_gun && Some(spot) == far_gun);
                }
                Some((spot, CannonTarget::Bunker(index))) => {
                    prop_assert!(!sees_gun && !sees_far_gun && Some(away(spot)) == bunker);
                    prop_assert_eq!(battle.works.bunkers()[index].spot, spot);
                }
                Some((spot, CannonTarget::Men)) => {
                    prop_assert!(!sees_gun && !sees_far_gun && bunker.is_none());
                    prop_assert_eq!(Some(spot), close.or(far));
                }
                None => {
                    prop_assert!(!sees_gun && !sees_far_gun && bunker.is_none());
                    prop_assert_eq!(close.or(far), None);
                }
            }
        }

        /// Whatever it is that the crew sees, only a crew on guard fires at once. Its machine guns don't fire past
        /// its own men, and without infantry around it, it only fires at men who are close.
        #[test]
        fn only_a_crew_on_guard_fires_at_once(
            model in prop::sample::select(vec![Model::T26, Model::T28]), kind in 0..3, is_calm in prop::bool::weighted(0.3), seed: u64,
            away in prop_oneof![
                1 => Just(BLIND_WITHIN), 1 => Just(BLIND_WITHIN - 0.25), 1 => about(SEES_ALONE_WITHIN), 1 => about(SEES_WITHIN),
                1 => about(FURTHEST_SHELL), 3 => quarters(SEES_ALONE_WITHIN as i32, SEES_WITHIN as i32),
            ],
            has_eyes: bool, is_blocked in prop::bool::weighted(0.25),
        ) {
            let (here, there) = (Spot::new(0.0, 0.0), Spot::new(away, 0.0));
            let mut tank = Tank { model, ..at(here) };
            tank.on_guard_until = NOON + u64::from(!is_calm);
            let soviet = |x: f32| Fighter::new(Role::Soviet(0), Spot::new(x, 0.0), 0);
            let escorts = vec![soviet(-5.0); if has_eyes { ESCORT } else { 0 }];
            let in_the_way = is_blocked.then(|| soviet(away / 2.0));
            let mut battle = battle_of(escorts.into_iter().chain(in_the_way), vec![tank]);
            match kind {
                0 => battle.fighters.push(Fighter::new(Role::Finn(0), there, 0)),
                1 => battle.crossfire.strangers = vec![crate::neighbours::Stranger::in_the_open(there, false)],
                _ => battle.crossfire.hard = vec![(Fight::Neighbour(0), Hard::Tank(0, Model::Vickers), there)],
            }
            let furthest = if has_eyes { SEES_WITHIN } else { SEES_ALONE_WITHIN };
            let is_near = kind < 2 && (BLIND_WITHIN..=furthest).contains(&away);
            let is_far = has_eyes && (BLIND_WITHIN..=FURTHEST_SHELL).contains(&away);
            let cannon = match kind {
                0 => is_near || is_far,
                1 => is_far,
                _ => away <= FURTHEST_SHELL,
            };
            let guns = is_near && !is_blocked;
            battle.tanks_shoot(NOON, &mut SeededRandom::new(seed), &mut Vec::new());
            let has_fired = |weapon| battle.shots.iter().any(|shot| shot.weapon == weapon);
            prop_assert_eq!(has_fired(Weapon::MachineGun), guns && !is_calm);
            prop_assert_eq!(has_fired(Weapon::Cannon), cannon && !is_calm);
            // From now on it is on guard for a while, if there is anyone.
            let until = if guns || cannon { NOON + ON_GUARD_FOR } else { tank.on_guard_until };
            prop_assert_eq!(battle.tanks[0].on_guard_until, until);
        }

        /// A crew that hasn't seen anyone for a while needs some time, and then stays on guard.
        #[test]
        fn a_calm_crew_needs_time_before_any_gun_fires(
            seed: u64, until in prop_oneof![NOON - 1..=NOON + 1, 0..2 * NOON], ready in prop::array::uniform3(NOON - 100..NOON + 100),
        ) {
            let [gun_ready_at, hull_gun_ready_at, cannon_ready_at] = ready;
            let before = Tank { on_guard_until: until, gun_ready_at, hull_gun_ready_at, cannon_ready_at, ..at(FAR) };
            let mut tank = before;
            prop_assert_eq!(tank.is_on_guard(NOON, &mut SeededRandom::new(seed)), NOON < until);
            let after = [tank.gun_ready_at, tank.hull_gun_ready_at, tank.cannon_ready_at];
            if NOON < until {
                prop_assert_eq!(after, ready);
            }
            for (after, ready) in after.into_iter().zip(ready) {
                let reacts_in = after.saturating_sub(NOON);
                prop_assert!(after == ready || after > ready && REACTS_IN.contains(&reacts_in));
                prop_assert!(NOON < until || reacts_in >= *REACTS_IN.start());
            }
            let still = |now| Tank { ..tank }.is_on_guard(now, &mut SeededRandom::new(seed));
            prop_assert!(still(NOON + ON_GUARD_FOR - 1) && !still(NOON + ON_GUARD_FOR));
        }

        /// Each gun fires as soon as it is ready, at whoever its crew sees, and then has to be loaded again.
        #[test]
        fn every_gun_that_is_ready_fires_where_the_turret_points(
            (model, state) in (model(), state()), heading in -300..=300_i32,
            off in prop_oneof![-314..=314_i32, -60..=60_i32], away in 8..24_i32,
            ready in prop::array::uniform3(prop_oneof![Just(NOON), Just(NOON + 1), Just(0)]),
            is_far: bool, seed: u64,
        ) {
            let heading = heading as f32 / 100.0;
            let there = ahead(Spot::new(0.0, 0.0), heading + (off as f32 + 0.5) / 100.0, away as f32);
            let [gun_ready_at, hull_gun_ready_at, cannon_ready_at] = ready;
            let turret = heading + 1.0;
            let on_guard = at(Spot::new(0.0, 0.0)).with_a_crew_on_guard();
            let tank = Tank { model, state, heading, turret, gun_ready_at, hull_gun_ready_at, cannon_ready_at, ..on_guard };
            let role = if tank.is_soviet() { Role::Finn(0) } else { Role::Soviet(0) };
            let mut battle = battle_of([Fighter::new(role, there, 0)], vec![tank]);
            if is_far {
                // The same man in another fight, and enough others who point him out.
                battle.fighters.truncate(1);
                let stranger = |spot, is_soviet| crate::neighbours::Stranger::in_the_open(spot, is_soviet);
                battle.crossfire.strangers = vec![stranger(there, !tank.is_soviet())];
                let behind = ahead(Spot::new(0.0, 0.0), heading + (off as f32 + 0.5) / 100.0, -5.0);
                battle.crossfire.strangers.extend(vec![stranger(behind, tank.is_soviet()); ESCORT]);
            }
            battle.tanks_shoot(NOON, &mut SeededRandom::new(seed), &mut Vec::new());
            let after = battle.tanks[0];
            let runs = tank.runs();
            let guns = runs && gun_ready_at <= NOON;
            let hull_guns = runs && !is_far && hull_gun_ready_at <= NOON && tank.hull_guns_reach(there);
            let cannon = runs && cannon_ready_at <= NOON;
            let of = |weapon| battle.shots.iter().filter(|shot| shot.weapon == weapon).count();
            prop_assert_eq!(of(Weapon::MachineGun), usize::from(guns) + usize::from(hull_guns));
            prop_assert_eq!(of(Weapon::Cannon), usize::from(cannon));
            prop_assert!(battle.shots.iter().all(|shot| shot.from == tank.spot && shot.at == NOON));
            for (fires, reload, before, after) in [
                (guns, GUN_RELOAD, gun_ready_at, after.gun_ready_at),
                (hull_guns, GUN_RELOAD, hull_gun_ready_at, after.hull_gun_ready_at),
                (cannon, CANNON_RELOAD, cannon_ready_at, after.cannon_ready_at),
            ] {
                if fires {
                    prop_assert!(reload.contains(&(after - NOON)));
                } else {
                    prop_assert_eq!(before, after);
                }
            }
            let points_at = if guns || cannon { tank.spot.heading_to(there) } else { turret };
            prop_assert_eq!(after.turret, points_at);
            prop_assert_eq!(after.has_the_range_of, cannon.then_some(there));
        }

        /// A shell that is meant for a tank, a gun or a bunker strikes that, less often the further it is.
        #[test]
        fn shells_at_hard_targets_hit_them_as_often_as_their_distance_allows(
            seed: u64, kind in 0..4, theirs in prop::sample::select(vec![Model::T26, Model::T28]), away in 20..900_i32, which in 0..3_usize,
        ) {
            const SHELLS: usize = 400;
            let random = &mut SeededRandom::new(seed);
            let fight = Fight::Neighbour(1);
            let away = away as f32;
            let small = |away: f32| CANNON_AIM * (1.0 - away / FURTHEST_SHELL);
            let place = if kind == 2 { TankGun::SPOT } else { crate::ground::Works::new().bunkers()[0].spot };
            let model = if kind == 0 { Model::Vickers } else { Model::T26 };
            let tank = Tank { model, ..at(Spot::new(place.x, place.z - away)) }.with_a_crew_on_guard();
            let there = Spot::new(tank.spot.x, tank.spot.z - away);
            let mut battle = battle_of([], vec![tank]);
            let (mut hits, mut lost) = (0, 0);
            for _ in 0..SHELLS {
                let mut events = Vec::new();
                battle.tanks = vec![tank];
                battle.works = crate::ground::Works::new();
                (battle.crossfire.heavy, battle.shots) = (Vec::new(), Vec::new());
                match kind {
                    0 => battle.crossfire.hard = vec![(fight, Hard::Tank(which, theirs), there)],
                    1 => battle.crossfire.hard = vec![(fight, Hard::Gun, there)],
                    2 => battle.works.tank_gun = Some(gun(true, false)),
                    _ => battle.works.bunkers_mut()[0].seen_until = NOON + 1,
                }
                battle.tanks_shoot(NOON, random, &mut events);
                prop_assert_eq!(battle.shots.len(), 1);
                let aimed_at = if kind < 2 { there } else { place };
                prop_assert_eq!((battle.shots[0].from, battle.shots[0].to), (tank.spot, aimed_at));
                prop_assert_eq!(battle.shots[0].weapon, Weapon::Cannon);
                match battle.crossfire.heavy[..] {
                    [] => {}
                    [(Some(at), Blow::StopsATank(tank))] => {
                        prop_assert_eq!((kind, at, tank), (0, fight, which));
                        hits += 1;
                    }
                    [(Some(at), Blow::MissesATank)] => prop_assert_eq!((kind, at), (0, fight)),
                    [(Some(at), Blow::HitsTheGun)] => {
                        prop_assert_eq!((kind, at), (1, fight));
                        hits += 1;
                    }
                    _ => prop_assert!(false, "{:?}", battle.crossfire.heavy),
                }
                let is_lost = battle.works.tank_gun.is_some_and(|gun| gun.lost) || battle.works.bunkers()[0].destroyed;
                prop_assert_eq!(!events.is_empty(), is_lost);
                lost += usize::from(is_lost);
            }
            let share = if kind == 0 { stops_at(away) * theirs.lets_through() } else { small(away) };
            let struck = if kind < 2 { hits } else { lost };
            prop_assert_eq!(hits + lost, struck);
            prop_assert!(is_about(struck, SHELLS, share), "{} {}", struck, share);
        }

        /// Armor keeps some shells out, and a bigger gun throws its splinters further. Shells hit whoever is
        /// there, also their own side.
        #[test]
        fn a_bigger_tank_is_harder_to_stop_and_its_shells_hit_more(seed: u64, off in spot(20)) {
            const SHELLS: u64 = 40;
            prop_assert!(Model::T28.lets_through() < Model::T26.lets_through());
            prop_assert!(Model::T28.throws() > Model::T26.throws());
            let there = Spot::new(0.0, -40.0);
            // Each time the same shells land in the same places.
            let hits = |model: Model, role: Role| {
                let man = Fighter::new(role, Spot::new(there.x + off.x, there.z + off.z), 0);
                let tank = Tank { model, ..at(Spot::new(0.0, -90.0)) };
                let is_hit = |shell| {
                    let mut battle = battle_of([man], Vec::new());
                    battle.shell_men(&tank, there, NOON, &mut SeededRandom::new(seed.wrapping_add(shell)));
                    battle.fighters[1].fallen || battle.fighters[1].wounds.hits > 0
                };
                (0..SHELLS).map(is_hit).collect::<Vec<bool>>()
            };
            let (small, big) = (hits(Model::T26, Role::Finn(0)), hits(Model::T28, Role::Finn(0)));
            prop_assert!(small.iter().zip(&big).all(|(small, big)| big >= small));
            prop_assert_eq!(hits(Model::T28, Role::Soviet(0)), big);
        }

        #[test]
        fn a_lost_bunker_takes_some_of_those_inside_with_it(
            seed: u64, which in 0..2_usize, outside in spot(20), fallen: bool,
        ) {
            const INSIDE: usize = 300;
            let bunker = crate::ground::Works::new().bunkers()[which];
            let there = Spot::new(bunker.spot.x + outside.x, bunker.spot.z + outside.z);
            let mut men = vec![Fighter::new(Role::Finn(0), bunker.spot, 0); INSIDE];
            men.push(Fighter::new(Role::Finn(0), there, 0));
            men[INSIDE].fallen = fallen;
            let mut battle = battle_of(men, Vec::new());
            let mut events = Vec::new();
            battle.lose_a_bunker(which, &mut SeededRandom::new(seed), &mut events);
            prop_assert_eq!(events, vec![Event::BunkerLost]);
            let lost: Vec<bool> = battle.works.bunkers().iter().map(|bunker| bunker.destroyed).collect();
            prop_assert_eq!(lost, vec![which == 0, which == 1]);
            let inside = battle.fighters[1..=INSIDE].iter().filter(|man| man.fallen).count();
            prop_assert!(is_about(inside, INSIDE, DIES_WITH_THE_BUNKER), "{}", inside);
            if !bunker.holds(there) {
                prop_assert_eq!(battle.fighters[INSIDE + 1].fallen, fallen);
            }
        }

        /// Only the player and the Platoon Leader decide for themselves when to throw.
        #[test]
        fn a_charge_is_thrown_by_whoever_is_close_and_able(
            seed: u64, state in state(), away in about(THROWS_WITHIN), charges in 0..3_u32, ready in NOON - 1..=NOON + 1,
            (is_leader, by_hand, fallen, hunts) in (rarely(), rarely(), rarely(), any::<bool>()),
        ) {
            let tank = Tank { state, ..at(Spot::new(0.0, 0.0)) };
            let role = if is_leader { Role::Leader } else { Role::Finn(0) };
            let mut man = Fighter::new(role, Spot::new(away, 0.0), 0);
            (man.charges, man.next_throw_at, man.by_hand, man.fallen) = (charges, ready, by_hand, fallen);
            man.hunts = hunts.then_some(0);
            let mut battle = battle_of([man], vec![tank]);
            let index = usize::from(!is_leader);
            if is_leader {
                battle.fighters.remove(0);
            }
            let can_throw = tank.runs() && !fallen && charges > 0 && ready <= NOON && away <= THROWS_WITHIN;
            prop_assert_eq!(battle.can_throw(index, 0, NOON), can_throw);
            battle.throw_charges(NOON, &mut SeededRandom::new(seed));
            let throws = can_throw && !by_hand && !is_leader;
            let after = battle.fighters[index];
            prop_assert_eq!(after.charges, charges - u32::from(throws));
            prop_assert_eq!(after.next_throw_at, if throws { NOON + NEXT_THROW } else { ready });
            prop_assert_eq!(battle.shots.len(), usize::from(throws));
            for shot in &battle.shots {
                prop_assert_eq!((shot.from, shot.to, shot.weapon, shot.at), (man.spot, tank.spot, Weapon::Charge, NOON));
                prop_assert_eq!(after.heading, man.spot.heading_to(tank.spot));
            }
            prop_assert!(throws || battle.tanks[0] == tank);
            // He is after it until it is done for, or he has nothing left to throw.
            let goes_on = hunts && after.charges > 0 && battle.tanks[0].runs();
            prop_assert_eq!(after.hunts, goes_on.then_some(0));
        }

        #[test]
        fn a_charge_that_is_placed_by_hand_stops_a_tank_more_often(seed: u64, who in 0..4) {
            const THROWN_IN_ALL: usize = 600;
            let role = if who == 1 { Role::Leader } else { Role::Finn(0) };
            let mut man = Fighter::new(role, Spot::new(1.0, 0.0), 0);
            man.charges = 1;
            man.by_hand = who == 2;
            man.hunts = (who == 3).then_some(0);
            let mut battle = battle_of([man], Vec::new());
            let random = &mut SeededRandom::new(seed);
            let stops = (0..THROWN_IN_ALL).filter(|_| {
                battle.fighters[1] = man;
                battle.tanks = vec![at(Spot::new(0.0, 0.0))];
                battle.throw(1, 0, NOON, random);
                battle.tanks[0].state == TankState::Destroyed
            });
            let (stops, share) = (stops.count(), if who == 0 { THROWN } else { PLACED });
            const { assert!(PLACED > THROWN) };
            prop_assert!(is_about(stops, THROWN_IN_ALL, share), "{} {}", stops, share);
        }

        /// Two men who are free, can run and have a charge go after the nearest tank that still runs.
        #[test]
        fn the_two_nearest_who_can_go_hunt_the_nearest_tank(
            men in prop_oneof![prop::collection::vec(man(), 0..3), prop::collection::vec(man(), 4..10)],
            tanks in prop::collection::vec((spot(90), state()), 0..3),
            out_of_charges in prop::bool::weighted(0.1),
        ) {
            let tanks: Vec<Tank> = tanks.iter().map(|(spot, state)| Tank { state: *state, ..at(*spot) }).collect();
            let mut men: Vec<Fighter> = men.iter().map(|man| man.joins(tanks.len())).collect();
            if out_of_charges {
                men.iter_mut().for_each(|man| man.charges = 0);
            }
            let mut battle = battle_of(men, tanks.clone());
            let before = battle.fighters.clone();
            let its = |man: &&Fighter| man.role == Role::Finn(0);
            let there: Vec<Spot> = before.iter().filter(its).filter(|man| !man.fallen).map(|man| man.spot).collect();
            let middle = battle.middle_of(0);
            prop_assert_eq!(middle.is_some(), !there.is_empty());
            let able = |man: &Fighter| {
                let is_fit = !man.fallen && !man.by_hand && !man.radio_man && !man.wounds.leg;
                its(&man) && is_fit && man.charges > 0
            };
            let some_run = tanks.iter().any(Tank::runs);
            let answer = match (some_run, before.iter().any(able)) {
                (false, _) => Err(CantHunt::NoTank),
                (true, false) => Err(CantHunt::NoCharge),
                (true, true) => Ok(()),
            };
            prop_assert_eq!(battle.can_hunt(0), answer);
            battle.hunt(0);
            prop_assert_eq!(battle.hunters(0), battle.fighters.iter().filter(its).filter(|man| man.hunts.is_some()).count());
            let sent: Vec<usize> = (0..before.len()).filter(|man| battle.fighters[*man] != before[*man]).collect();
            for man in &sent {
                let was = before[*man];
                prop_assert!(able(&was) && was.hunts.is_none());
                prop_assert_eq!(battle.fighters[*man], { let mut man = was; man.hunts = battle.fighters[sent[0]].hunts; man });
            }
            let Some(middle) = middle.filter(|_| some_run) else {
                prop_assert_eq!(sent.len(), 0);
                return Ok(());
            };
            let count = there.len() as f32;
            let sum = |of: fn(&Spot) -> f32| there.iter().map(of).sum::<f32>() / count;
            prop_assert!(middle.distance(Spot::new(sum(|it| it.x), sum(|it| it.z))) < 0.01);
            let away = |tank: usize| tanks[tank].spot.distance(middle);
            let nearest = (0..tanks.len()).filter(|tank| tanks[*tank].runs()).min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap();
            let hunts_it = |man: &&Fighter| its(man) && man.hunts == Some(nearest) && !man.fallen;
            let already = before.iter().filter(hunts_it).count();
            let free: Vec<usize> = (0..before.len()).filter(|man| able(&before[*man]) && before[*man].hunts.is_none()).collect();
            prop_assert_eq!(sent.len(), free.len().min(HUNTERS.saturating_sub(already)));
            for man in &sent {
                prop_assert_eq!(battle.fighters[*man].hunts, Some(nearest));
                let away = |man: usize| before[man].spot.distance(tanks[nearest].spot);
                prop_assert!(free.iter().all(|other| sent.contains(other) || away(*other) >= away(*man)));
            }
        }

        /// Until then he does whatever his squad does.
        #[test]
        fn a_hunter_waits_in_cover_until_the_tank_is_close(away in about(RUNS_WITHIN), is_down: bool, x in quarters(-40, 40)) {
            let here = Spot::new(x, LINE);
            let mut man = Fighter::new(Role::Finn(0), here, 0);
            man.charges = 1;
            let tank = at(Spot::new(x, LINE - away.max(10.0)));
            let mut waits = battle_of([man], vec![tank]);
            waits.down[0] = is_down;
            let mut hunts = waits.clone();
            hunts.fighters[1].hunts = Some(0);
            let runs = away.max(10.0) <= RUNS_WITHIN;
            prop_assert_eq!(hunts.runs_at(&hunts.fighters[1]), runs.then_some(0));
            prop_assert_eq!(hunts.keeps_down(&hunts.fighters[1]), is_down && !runs);
            waits.move_everyone(1);
            hunts.move_everyone(1);
            let (waiting, hunting) = (waits.fighters[1].spot, hunts.fighters[1].spot);
            if runs {
                prop_assert!(hunting.distance(tank.spot) < here.distance(tank.spot), "{:?}", hunting);
            } else {
                prop_assert_eq!(hunting, waiting);
            }
        }

        /// A squad without the player lets tanks pass that come ahead of their infantry, and hunts one that is on
        /// its own nearby.
        #[test]
        fn a_squad_keeps_down_from_tanks_and_hunts_a_lone_one(
            middle in quarters(-40, 40), tanks in prop::collection::vec((
                prop_oneof![Just(HUNTS_WITHIN), Just(HUNTS_WITHIN + 0.25), quarters(-20, 50)], prop::bool::weighted(0.7), state(), prop::bool::weighted(0.3),
            ), 0..4),
            infantry in prop::option::weighted(0.8, (prop_oneof![4 => Just(SQUADS_OPEN_FIRE_WITHIN), 1 => Just(SQUADS_OPEN_FIRE_WITHIN - 0.25), 1 => quarters(-20, 90)], rarely())),
            hunted in prop::option::weighted(0.4, (0..4_usize, any::<bool>())), is_led in rarely(),
        ) {
            let here = Spot::new(middle, LINE);
            let mut man = Fighter::new(Role::Finn(0), here, 0);
            man.charges = 1;
            let mut men = vec![man];
            // Someone else may be after one of them.
            let hunted = hunted.filter(|(tank, _)| *tank < tanks.len());
            men.extend(hunted.map(|(tank, fallen)| {
                let mut other = Fighter::new(Role::Sergeant, FAR, 0);
                (other.hunts, other.fallen) = (Some(tank), fallen);
                other
            }));
            let all: Vec<Tank> = tanks.iter().map(|(away, is_ahead, state, _)| {
                let spot = if *is_ahead { Spot::new(middle, LINE - away) } else { Spot::new(middle + away, LINE) };
                Tank { state: *state, ..at(spot) }
            }).collect();
            for ((_, _, _, is_escorted), tank) in tanks.iter().zip(&all) {
                let beside = Fighter::new(Role::Soviet(0), Spot::new(tank.spot.x, tank.spot.z), 0);
                men.extend(vec![beside; if *is_escorted { ESCORT } else { 0 }]);
            }
            men.extend(infantry.map(|(away, fallen)| {
                let mut soviet = Fighter::new(Role::Soviet(0), Spot::new(90.0, LINE - away), 0);
                soviet.fallen = fallen;
                soviet
            }));
            let mut battle = battle_of(men, all.clone());
            battle.holds_fire.fill(true);
            battle.led = is_led.then_some(0);
            let before = battle.clone();
            battle.squads_decide();
            if is_led {
                prop_assert_eq!(battle, before);
                return Ok(());
            }
            let comes = all.iter().any(|tank| tank.state == TankState::Attacking && tank.spot.z < LINE);
            let close = before.fighters.iter().any(|man| {
                man.role.is_soviet() && !man.fallen && LINE - man.spot.z < SQUADS_OPEN_FIRE_WITHIN
            });
            prop_assert_eq!((battle.down[0], battle.holds_fire[0]), (comes && !close, false));
            // The other squads have nobody left who could decide anything.
            prop_assert_eq!((&battle.down[1..], &battle.holds_fire[1..]), (&before.down[1..], &before.holds_fire[1..]));
            let is_worth_it = |index: usize| {
                let tank = &all[index];
                let is_hunted = hunted.is_some_and(|(tank, fallen)| tank == index && !fallen);
                tank.runs() && tank.spot.distance(here) <= HUNTS_WITHIN && before.is_alone(tank) && !is_hunted
            };
            let hunts = battle.fighters[1].hunts;
            prop_assert_eq!(hunts.is_some(), (0..all.len()).any(is_worth_it));
            prop_assert!(hunts.is_none_or(is_worth_it));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(16))]

        /// A crew that shoots at a trench in which it sees nobody hits less often.
        #[test]
        fn a_crew_that_fires_blindly_hits_less(in_the_hull: bool, x in quarters(-40, 40), seed: u64) {
            let there = Spot::new(x, 0.0);
            let man = Fighter::new(Role::Finn(0), there, 0);
            let hits = |away: f32| {
                let from = Spot::new(x, there.z - away);
                let tank = Tank { model: Model::T28, heading: from.heading_to(there), ..at(from) }.with_a_crew_on_guard();
                let (gun_ready_at, hull_gun_ready_at) = if in_the_hull { (u64::MAX, 0) } else { (0, u64::MAX) };
                let tank = Tank { gun_ready_at, hull_gun_ready_at, cannon_ready_at: u64::MAX, ..tank };
                let guards = vec![Fighter::new(Role::Soviet(0), Spot::new(x, from.z - 5.0), 0); ESCORT];
                let mut battle = battle_of(std::iter::once(man).chain(guards), vec![tank]);
                battle.down[0] = true;
                let mut hits = 0;
                for volley in 0..VOLLEYS {
                    // The same luck for both, so that only the aim differs.
                    let random = &mut SeededRandom::new(seed.wrapping_add(volley));
                    (battle.fighters[1], battle.tanks[0]) = (man, tank);
                    battle.tanks_shoot(NOON, random, &mut Vec::new());
                    for now in NOON + 1..NOON + 4 {
                        battle.bullets_fly(now, random);
                    }
                    let man = &battle.fighters[1];
                    hits += usize::from(man.fallen || man.wounds.hits > 0);
                    battle.shots.clear();
                }
                hits
            };
            let (blind, aimed) = (hits(FINDS_HIDDEN_WITHIN + 0.25), hits(FINDS_HIDDEN_WITHIN));
            prop_assert!(blind < aimed, "{} {}", blind, aimed);
        }
    }
}
