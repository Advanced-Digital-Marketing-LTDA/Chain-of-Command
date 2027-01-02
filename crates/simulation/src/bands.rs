//! Everyone close to the player who is in nobody's fight. They are real men too: they shoot at any enemy
//! they see, Soviets go after them, and each of them can be hit by anyone.

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::battle::{
    ATTACK, BOUND, Battle, Event, FURTHEST_SHOT, HAND_TO_HAND, MARCH, ONE_FALLS, REAR, STORM,
    STORMS_WITHIN, Shot, TIRES_FROM, TRENCH_WINS, Weapon, pace,
};
use crate::footwork::{FASTEST, March, gets_down, own};
use crate::jobs::Craft;
use crate::morale::Morale;
use crate::neighbours::{self, Fight, Harm};
use crate::nerves::Nerves;
use crate::ranks::{Places, left_in};
use crate::squad_drill::Leads;
use crate::tank::Tank;
use crate::terrain::Point;
use crate::trace::{self, Thing};
use crate::war::steps_in;
use crate::{
    Fighter, Formation, Front, PLATOONS, Role, SeededRandom, Side, Site, Spot, UnitBattle,
};

/// Whoever comes this close to the player's men is real, until they are this far away again, in metres.
const REAL_WITHIN: f32 = 250.0;
const REAL_UNTIL: f32 = 350.0;
/// Finns whom nobody attacks are only needed with Soviets this close to them.
const NEEDS_SOVIETS_WITHIN: f32 = 200.0;
/// How far Soviets go after an enemy from where their group is.
const CHASES_WITHIN: f32 = 150.0;
/// How long they look for whoever shot at them or close to them.
const LOOKS_FOR: u64 = steps_in(60);
/// They look around and shoot once in this many steps, and less often while nobody is there.
const LOOKS_EVERY: u64 = 5;
const LOOKS_EVERY_WHEN_CALM: u64 = steps_in(1);
/// How long someone takes to see where the enemy is and to bring his rifle up.
const REACTS_IN: std::ops::RangeInclusive<u64> = steps_in(2)..=steps_in(8);
/// They stop this close to an enemy, and fight him there.
const BESIDE: f32 = 1.5;
/// Nobody goes slower than this until he is where he belongs.
const LEAST: f32 = pace(0.2);

/// A group of Soviets, or a platoon, that no fight has yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Who {
    Soviets(usize),
    Finns(usize, usize),
    /// A Finnish tank company, by its number and its number among all Finns.
    Tanks(usize, usize),
}

impl Who {
    /// Tanks reach far, so they are real as soon as the fights around the player are. They also are
    /// wherever they can reach one of those fights.
    fn is_real_within(self) -> f32 {
        match self {
            Self::Tanks(..) => neighbours::REAL_WITHIN,
            Self::Soviets(_) | Self::Finns(..) => REAL_WITHIN,
        }
    }

    fn is_real_until(self) -> f32 {
        match self {
            Self::Tanks(..) => neighbours::REAL_UNTIL,
            Self::Soviets(_) | Self::Finns(..) => REAL_UNTIL,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    who: Who,
    site: Site,
    /// Its men and tanks. The first of the Soviets is only there because every battle has a leader.
    pub(crate) battle: Battle,
    /// Where someone has shot from whom they can't see, and until when they look there.
    looks_at: Option<(Spot, u64)>,
    /// Whether they know that enemies are here.
    is_alarmed: bool,
    /// Where each man goes until they look around again, and how fast. Without it he goes to his place.
    ways: Vec<Option<(Spot, f32)>>,
    /// Whether its men go after enemies. Finns stay at their post, and Soviets who retreat go on.
    chases: bool,
    /// Where the middle of them was when the sector went on last.
    was_at: Point,
}

/// What a band knows about the ground, besides where it goes.
struct Around {
    now: u64,
    in_danger: bool,
    holes: Vec<Point>,
}

impl Band {
    pub fn site(&self) -> &Site {
        &self.site
    }

    pub fn battle(&self) -> &Battle {
        &self.battle
    }

    /// Whether these are the same men.
    pub(crate) fn is(&self, formation: &Formation) -> bool {
        (formation.side, formation.number) == self.name()
    }

    pub(crate) fn name(&self) -> (Side, usize) {
        match self.who {
            Who::Soviets(group) => (Side::Soviets, group),
            Who::Finns(unit, index) => (Side::Finns, unit * PLATOONS + index),
            Who::Tanks(_, number) => (Side::Finns, number),
        }
    }

    pub(crate) fn battle_mut(&mut self) -> &mut Battle {
        &mut self.battle
    }

    fn of_soviets(
        land: Land,
        group: usize,
        formation: &Formation,
        (morale, gunners): (Morale, Craft),
        random: &mut SeededRandom,
    ) -> Self {
        let mut battle = Battle::new(random);
        battle.fighters.truncate(1);
        battle.fighters[0].is_nobody();
        let mut band = Self {
            who: Who::Soviets(group),
            site: Site::in_the_country(land, formation.at, formation.faces),
            battle,
            looks_at: None,
            is_alarmed: false,
            ways: Vec::new(),
            chases: true,
            was_at: formation.at,
        };
        band.fills_up(formation, (morale, gunners), random);
        band.battle.has_dug(formation.digs);
        band
    }

    fn of_finns(
        land: Land,
        (unit, index): (usize, usize),
        formation: &Formation,
        nerves: Nerves,
        random: &mut SeededRandom,
    ) -> Self {
        let morale = nerves.usual;
        let mut band = Self {
            who: Who::Finns(unit, index),
            site: Site::in_the_country(land, formation.at, formation.faces),
            battle: Battle::in_the_sector(formation.men, morale, nerves, random),
            looks_at: None,
            is_alarmed: false,
            ways: Vec::new(),
            chases: false,
            was_at: formation.at,
        };
        band.battle.works = crate::Works::on(band.site);
        for (man, at) in band.battle.fighters.iter_mut().zip(formation.men_in_it()) {
            man.spot = band.site.spot(at);
            (man.was, man.goal) = (man.spot, man.spot);
        }
        band.battle.has_dug(formation.digs);
        band
    }

    /// Who they are for whoever asks what caused something.
    pub(crate) fn who(&self) -> trace::Who {
        match self.who {
            Who::Soviets(group) => trace::Who::Soviets(group),
            Who::Finns(unit, platoon) => trace::Who::Platoon(unit, platoon),
            Who::Tanks(company, _) => trace::Who::Tanks(company),
        }
    }

    /// A band of tanks without any men.
    fn of_tanks(land: Land, who: Who, formation: &Formation, random: &mut SeededRandom) -> Self {
        let mut battle = Battle::new(random);
        battle.fighters.truncate(1);
        battle.fighters[0].is_nobody();
        let mut band = Self {
            who,
            site: Site::in_the_country(land, formation.at, formation.faces),
            battle,
            looks_at: None,
            is_alarmed: false,
            ways: Vec::new(),
            chases: false,
            was_at: formation.at,
        };
        band.battle.works = crate::Works::on(band.site);
        band.has_its_tanks(formation);
        band
    }

    /// As many tanks are here as the sector has left.
    fn has_its_tanks(&mut self, formation: &Formation) {
        self.battle.tanks.truncate(formation.tanks);
        let tanks = formation.tanks_in_it().map(|at| self.site.spot(at));
        for spot in tanks.skip(self.battle.tanks.len()).collect::<Vec<_>>() {
            let tank = Tank::that_stays(spot, 0);
            self.battle.tanks.push(match self.who {
                Who::Tanks(..) => tank.is_finnish(),
                Who::Soviets(_) | Who::Finns(..) => tank,
            });
        }
    }

    /// Its men and tanks were already here.
    fn begins_from(&mut self, places: Option<Places>) {
        let Some((men, tanks)) = places else { return };
        let first = self.first();
        for (man, (person, at)) in self.battle.fighters[first..].iter_mut().zip(men) {
            man.person = person;
            man.spot = self.site.spot(at);
            man.was = man.spot;
        }
        for (tank, (person, at)) in self.battle.tanks.iter_mut().zip(tanks) {
            tank.person = person;
            *tank = tank.from(Some(&self.site.spot(at)));
        }
    }

    /// The first who is really there.
    /// Where its men begin. A band of Soviets or tanks has a leader who is nobody.
    pub(crate) fn first(&self) -> usize {
        usize::from(!matches!(self.who, Who::Finns(..)))
    }

    /// As many are here as the sector has left, each with his place there.
    fn fills_up(
        &mut self,
        formation: &Formation,
        (morale, gunners): (Morale, Craft),
        random: &mut SeededRandom,
    ) {
        let first = self.first();
        self.battle.works = crate::Works::on(self.site);
        self.battle.fighters.truncate(first + formation.men);
        let here = self.battle.fighters.len() - first;
        let experience = morale.experience();
        let mut led = Leads::WELL;
        let places: Vec<Spot> = formation.men_in_it().map(|at| self.site.spot(at)).collect();
        for (man, spot) in places.into_iter().enumerate().skip(here) {
            let is_the_leader = man.is_multiple_of(crate::battle::MEN_IN_A_SECTION);
            let leads = Leads::of_a_soviet_who_leads(is_the_leader, random);
            if is_the_leader || man == here {
                led = leads;
            }
            let mut soviet = Fighter::new(Role::Soviet(0), spot, 0);
            soviet.is_a_soviet(man, (leads, led.drill(experience)), experience, random);
            if soviet.kit.arm.is_automatic() {
                soviet.craft = gunners;
            }
            self.battle.fighters.push(soviet);
        }
        self.has_its_tanks(formation);
    }

    /// Everyone belongs where the sector has him now, and goes there in his own way.
    fn follows(&mut self, formation: &Formation, around: &Around) {
        let first = self.first();
        let from = std::mem::replace(&mut self.was_at, formation.at);
        let march = March {
            ground: &self.site.land().ground,
            formation,
            from,
            now: around.now,
            in_danger: around.in_danger || self.is_alarmed,
            is_close: true,
            holes: &around.holes,
        };
        self.battle.holes.clone_from(&around.holes);
        let heading = self.site.facing() - formation.faces;
        for (man, place) in self.battle.fighters[first..]
            .iter_mut()
            .zip(formation.ranks())
        {
            let here = (self.site.point(man.spot), man.stops);
            let stride = march.stride(here, place);
            let spot = self.site.spot(stride.to);
            let (sets_off, takes) = (stride.sets_off, stride.arrives - stride.sets_off);
            man.goal = spot;
            man.stops = stride.then;
            man.sets_off_at = around.now + (sets_off * UnitBattle::PIECE as f32) as u64;
            man.strides = man.spot.distance(spot) / (takes * UnitBattle::PIECE as f32);
            if man.spot.distance(spot) < 0.1 && man.ready_at == 0 {
                man.heading = heading;
            }
        }
        let places = formation.tanks_in_it().map(|at| self.site.spot(at));
        for (tank, spot) in self.battle.tanks.iter_mut().zip(places) {
            tank.goes_with_its_men(spot);
        }
    }

    /// Whether it is time to look for enemies again.
    fn looks_around(&self, now: u64) -> bool {
        now.is_multiple_of(if self.is_alarmed {
            LOOKS_EVERY
        } else {
            LOOKS_EVERY_WHEN_CALM
        })
    }

    /// Everyone goes on by one step.
    fn step(&mut self, now: u64, random: &mut SeededRandom) {
        self.battle.sees_the_clock(now);
        self.battle.everyone_calms_down();
        self.battle.bullets_fly(now, random);
        self.battle.own_men_were_hit(&mut Vec::new());
        self.battle.shots_fade(now);
        if self.looks_around(now) {
            self.sees_who_is_there(now, random);
        }
        self.battle.a_band_moves(&self.ways, now);
        self.battle.everyone_digs(now);
        if self.looks_around(now) {
            let battle = &mut self.battle;
            battle.everyone_shoots(now, random);
            battle.tanks_shoot(now, random, &mut Vec::<Event>::new());
            // Tanks see further than men, and the men look for whoever their tank fires at.
            let mut shells = battle.shots.iter().filter(|it| it.weapon == Weapon::Cannon);
            if let Some(shell) = shells.find(|it| it.at == now) {
                self.looks_at = Some((shell.to, now + LOOKS_FOR));
            }
            battle.fight_strangers_hand_to_hand(LOOKS_EVERY, now, random);
            battle.squad_leaders_throw(now, random);
            battle.tend_the_wounded(now);
            battle.gunners_get_assistants();
        }
        self.battle.grenades_burst(now, random);
    }

    fn sees_who_is_there(&mut self, now: u64, random: &mut SeededRandom) {
        self.looks_at = self.looks_at.filter(|(_, until)| now < *until);
        let looks_at = self.looks_at.map(|(there, _)| there);
        let is_alarmed = looks_at.is_some() || self.battle.anyone_sees_a_stranger();
        if is_alarmed && !self.is_alarmed {
            self.battle.is_surprised(now, random);
        }
        self.is_alarmed = is_alarmed;
        self.ways = if is_alarmed {
            self.battle.ways_of_a_band(self.chases, looks_at, now)
        } else {
            Vec::new()
        };
    }
}

impl Battle {
    /// Nobody shoots the moment enemies turn up.
    fn is_surprised(&mut self, now: u64, random: &mut SeededRandom) {
        for man in &mut self.fighters {
            man.ready_at = man.ready_at.max(now + random.pick(REACTS_IN));
        }
    }

    fn anyone_sees_a_stranger(&self) -> bool {
        self.fighters.iter().any(|man| {
            man.can_fight()
                && self
                    .nearest_stranger(man.role.is_soviet(), man.spot, |_| true)
                    .is_some()
        })
    }

    /// Soviets go after the nearest enemy they see, or to where someone shot from. Half of them run while the
    /// others shoot. Everyone else stays with their platoon.
    fn ways_of_a_band(
        &self,
        chases: bool,
        looks_at: Option<Spot>,
        now: u64,
    ) -> Vec<Option<(Spot, f32)>> {
        let way = |man: &Fighter| {
            let is_soviet = man.role.is_soviet();
            let seen = self.nearest_stranger(is_soviet, man.spot, |_| true);
            let seen = seen.map(|(at, _)| self.crossfire.strangers[at]);
            let there = seen.map_or(looks_at, |it| (!it.is_dug_in).then_some(it.spot));
            let there = there.filter(|there| chases && there.distance(man.goal) <= CHASES_WITHIN);
            let Some(there) = there else {
                let stays = seen.is_some() && !(is_soviet && !chases);
                return stays.then_some((man.spot, MARCH));
            };
            let metres = there.distance(man.spot);
            let shoots = ((now + man.turn()) / BOUND).is_multiple_of(2);
            let stops = metres <= BESIDE || seen.is_some() && shoots;
            let goal = if stops { man.spot } else { there };
            let pace = if metres <= STORMS_WITHIN {
                STORM
            } else {
                ATTACK
            };
            Some((goal, pace))
        };
        self.fighters.iter().map(way).collect()
    }

    fn a_band_moves(&mut self, ways: &[Option<(Spot, f32)>], now: u64) {
        for index in 0..self.fighters.len() {
            let mut man = self.fighters[index];
            man.was = man.spot;
            self.fighters[index] = man;
            if man.is_led_away() && !man.fallen {
                man.move_towards(Spot::new(man.spot.x, man.goal.z + REAR), MARCH);
                self.fighters[index] = man;
                continue;
            }
            if !man.can_fight() {
                continue;
            }
            let told = ways.get(index).copied().flatten();
            if told.is_some_and(|(there, _)| there == man.spot) {
                man.stops = gets_down(own(man.rhythm as usize, index));
            }
            let way = match told {
                Some(way) => way,
                None if now < man.sets_off_at => (man.spot, MARCH),
                None => (man.goal, man.strides.clamp(LEAST, pace(FASTEST))),
            };
            // Under fire he hides, whether he stays, attacks or follows the others.
            let (goal, pace) = match self.goes_under_fire(&man, way) {
                Some(hides) => hides,
                None if told.is_some() && way.1 == ATTACK && way.0 != man.spot => {
                    self.finds_a_way(&mut man, way.0, way.1, now)
                }
                None => way,
            };
            let runs = pace > TIRES_FROM && goal != man.spot;
            let pace = if runs { man.out_of_breath(pace) } else { pace };
            man.breathes(f32::from(u8::from(runs)));
            man.move_towards(goal, pace);
            self.fighters[index] = man;
        }
        for tank in self.tanks.iter_mut().filter(|tank| tank.runs()) {
            tank.keeps_up(UnitBattle::PIECE as f32);
        }
    }

    /// Soviets who reach Finns of another fight fight them until one of the two falls.
    /// This is for so many steps at once.
    pub(crate) fn fight_strangers_hand_to_hand(
        &mut self,
        steps: u64,
        now: u64,
        random: &mut SeededRandom,
    ) {
        for index in 0..self.fighters.len() {
            let soviet = self.fighters[index];
            if !soviet.role.is_soviet() || !soviet.can_fight() {
                continue;
            }
            let Some((at, away)) = self.nearest_stranger(true, soviet.spot, |_| true) else {
                continue;
            };
            if away > HAND_TO_HAND || !random.chance(ONE_FALLS * steps as f32) {
                continue;
            }
            let finn = self.crossfire.strangers[at];
            let better_placed = if finn.is_dug_in { TRENCH_WINS } else { 0.5 };
            let ours = finn.wrestles * better_placed;
            let theirs = soviet.wrestles() * (1.0 - better_placed);
            let finn_wins = random.chance(ours / (ours + theirs));
            let (from, to) = if finn_wins {
                self.fighters[index].loses_hand_to_hand();
                (finn.spot, soviet.spot)
            } else {
                self.crossfire.away.push((at, Harm::Falls));
                (soviet.spot, finn.spot)
            };
            self.shots.push(Shot {
                from,
                to,
                weapon: Weapon::Rifle,
                at: now,
                ends_above: Shot::AT_THE_BELT,
                by_hand: false,
            });
        }
    }
}

impl Front {
    /// Everyone close by who is in nobody's fight.
    pub fn bands(&self) -> &[Band] {
        &self.bands
    }

    /// How far these are from the nearest of the player's men, unless that is further than this.
    fn away_from_the_player(&self, formation: &Formation) -> f32 {
        let there = self.site.spot(formation.at);
        let men = self.war().battle().fighters().iter();
        let men = men.filter(|man| !man.fallen && man.role.is_in_the_platoon());
        men.map(|man| man.spot.distance(there))
            .fold(f32::INFINITY, f32::min)
    }

    /// Whoever is in a fight belongs there, and those who are far away or gone are the sector's again.
    pub(crate) fn keeps_the_bands(&mut self) {
        self.bands_lose_their_fallen();
        for band in std::mem::take(&mut self.bands) {
            self.keeps(band);
        }
    }

    fn around(&self, formation: &Formation) -> Around {
        Around {
            now: self.sector.steps(),
            in_danger: self.is_in_danger(formation),
            holes: self.holes(),
        }
    }

    /// Whoever comes close to the player's men is real from now on.
    pub(crate) fn looks_for_bands(&mut self) {
        let groups = (0..self.sector.soviets().len()).map(Who::Soviets);
        let platoons = self.sector.every_platoon();
        let platoons = platoons.map(|(unit, index)| Who::Finns(unit, index));
        let tanks = self.sector.tanks_left();
        let tanks = tanks.map(|it| Who::Tanks(it, self.sector.number_of_tanks(it)));
        for who in groups.chain(platoons).chain(tanks).collect::<Vec<_>>() {
            if self.bands.iter().any(|band| band.who == who) {
                continue;
            }
            let Some(formation) = self.free_formation(who, who.is_real_within()) else {
                continue;
            };
            let mut new = match who {
                Who::Soviets(group) => {
                    let its = &self.sector.soviets()[group];
                    let knows = (its.morale, its.gunners.craft);
                    Band::of_soviets(self.sector.land, group, &formation, knows, &mut self.random)
                }
                Who::Tanks(..) => {
                    Band::of_tanks(self.sector.land, who, &formation, &mut self.random)
                }
                Who::Finns(unit, index) => {
                    let company = &self.sector.units()[unit];
                    let its = &company.platoons()[index];
                    let nerves = Nerves::new(its.morale, company.regard.fear);
                    let mut band = Band::of_finns(
                        self.sector.land,
                        (unit, index),
                        &formation,
                        nerves,
                        &mut self.random,
                    );
                    band.battle
                        .knows_its_jobs(its.gunners.craft, its.on_the_radio);
                    band
                }
            };
            new.was_at = self.was_at(new.name()).unwrap_or(formation.at);
            new.begins_from(self.takes_from_the_ranks(new.name()));
            new.follows(&formation, &self.around(&formation));
            self.bands.push(new);
        }
    }

    /// Goes on with a band as the sector has it now, or lets it go.
    fn keeps(&mut self, mut band: Band) {
        let formation = self.free_formation(band.who, band.who.is_real_until());
        let is_busy = band.is_alarmed;
        if let Who::Soviets(group) = band.who {
            let waits = self.met == Some(group) && self.awaits_a_wave();
            band.chases = !waits && !self.sector.soviets()[group].is_retreating();
            let stays = is_busy && band.chases && formation.is_some();
            self.sector.is_busy(group, stays);
        }
        let Some(formation) = formation else {
            self.is_let_go(&band);
            return;
        };
        // Whoever has fallen in the sector lies where he really was.
        let men = band.battle.fighters[band.first()..].iter().enumerate();
        for (index, man) in men.skip(formation.men) {
            let place = formation.place_in_the_ranks(index);
            let there = band.site.point(man.spot);
            self.sector
                .fell_there(band.name(), place, man.person, there);
        }
        match band.who {
            Who::Soviets(group) => {
                let its = &self.sector.soviets()[group];
                let knows = (its.morale, its.gunners.craft);
                band.fills_up(&formation, knows, &mut self.random);
                band.follows(&formation, &self.around(&formation));
            }
            Who::Tanks(..) => {
                band.has_its_tanks(&formation);
                band.follows(&formation, &self.around(&formation));
            }
            Who::Finns(..) if band.battle.fighters.len() < formation.men => {
                self.is_let_go(&band);
                return;
            }
            Who::Finns(..) => {
                band.battle.fighters.truncate(formation.men);
                band.follows(&formation, &self.around(&formation));
            }
        }
        self.bands.push(band);
    }

    /// How these stand or go, if they are this close to the player's men and no fight has them.
    fn free_formation(&self, who: Who, within: f32) -> Option<Formation> {
        let formation = match who {
            Who::Soviets(group) => {
                let its = &self.sector.soviets()[group];
                let waits = self.met == Some(group) && self.awaits_a_wave();
                let is_free = its.is_there() && (!its.fights || waits);
                is_free.then(|| self.formation((Side::Soviets, group)))?
            }
            Who::Tanks(company, _) => {
                let is_left = self.sector.tank_companies[company].tanks > 0;
                is_left.then(|| self.sector.formation_of_tanks(company))?
            }
            Who::Finns(unit, index) => {
                let its = self.sector.platoon((unit, index));
                let is_free = its.men > 0 && !its.by_hand && !its.is_fighting() && !its.flees;
                let needed = is_free && self.sector.soviets_within(NEEDS_SOVIETS_WITHIN, its.at);
                needed.then(|| self.sector.formation_of((unit, index)))?
            }
        };
        // Tanks shoot at whoever fights man by man, and only real ones can hit him or be hit by him.
        let shoots_there = matches!(who, Who::Tanks(..))
            && self.fights_close_to(formation.at, self.sector.shells_see());
        (shoots_there || self.away_from_the_player(&formation) <= within).then_some(formation)
    }

    pub(crate) fn bands_go_on(&mut self) {
        self.bands_lose_their_fallen();
        let now = self.sector.steps();
        for index in 0..self.bands.len() {
            let band = &self.bands[index];
            if band.looks_around(now) || band.battle.bullets_in_the_air() > 0 {
                self.sees_strangers(Fight::Band(index));
            }
            self.band_hears(index, now);
            self.bands[index].step(now, &mut self.random);
            self.shots_arrive(Fight::Band(index));
        }
    }

    /// Soviets look for Finns of the player's platoon who shoot close to them.
    fn band_hears(&mut self, index: usize, now: u64) {
        let (battle, site, steps) = self.fight(Fight::OfThePlayer);
        let band = &self.bands[index];
        let men = battle.fighters().iter();
        let ours = |from: Spot| {
            men.clone()
                .any(|man| !man.role.is_soviet() && man.spot.distance(from) < 1.0)
        };
        let new = battle.shots().iter().filter(|shot| {
            let is_dug_in = battle.works().is_dug_in(shot.from);
            shot.weapon != Weapon::Cannon && shot.at + 1 >= steps && !is_dug_in && ours(shot.from)
        });
        let near = new
            .map(|shot| site.moved(shot.from, &band.site))
            .find(|from| {
                let mut men = band.battle.fighters().iter();
                men.any(|man| man.can_fight() && man.spot.distance(*from) <= FURTHEST_SHOT)
            });
        if let Some(from) = near {
            self.bands[index].looks_at = Some((from, now + LOOKS_FOR));
        }
    }

    /// The sector hears who has fallen, and they lie where they fell.
    pub(crate) fn bands_lose_their_fallen(&mut self) {
        for index in 0..self.bands.len() {
            let who = self.bands[index].who;
            let first = self.bands[index].first();
            let shells = Thing::Shelled(self.bands[index].who());
            let shells = self.sector.trace.is_over(shells);
            for man in (first..self.bands[index].battle.fighters.len()).rev() {
                let band = &mut self.bands[index];
                if !band.battle.fighters[man].fallen {
                    continue;
                }
                if man < band.ways.len() {
                    band.ways.remove(man);
                }
                let fallen = band.battle.fighters.remove(man);
                let (person, at) = (fallen.person, band.site.point(fallen.spot));
                match who {
                    Who::Soviets(group) => {
                        let mut because = self.sector.finns_who_meet(group, at);
                        because.extend(&shells);
                        self.sector
                            .soviet_falls(group, man - first, (person, at), &because);
                    }
                    Who::Tanks(..) => {}
                    Who::Finns(unit, platoon) => {
                        let mut because = self.sector.soviets_there(at);
                        because.extend(&shells);
                        self.sector
                            .finn_falls((unit, platoon), (person, at), &because);
                    }
                }
            }
            let site = self.bands[index].site;
            let mut theirs = std::mem::take(&mut self.bands[index].battle.tanks);
            self.leaves_wrecks(&theirs, site);
            let tanks = &mut theirs;
            let before = tanks.len();
            tanks.retain(Tank::runs);
            let lost = before - tanks.len();
            self.bands[index].battle.tanks = theirs;
            match who {
                Who::Soviets(group) => {
                    let at = self.sector.soviets()[group].at;
                    let mut because = self.sector.finns_who_meet(group, at);
                    because.extend(&shells);
                    self.sector.tanks_are_lost(group, lost, &because);
                }
                Who::Tanks(company, _) if lost > 0 => {
                    self.sector.tank_company_loses(company, lost, &shells);
                }
                Who::Tanks(..) | Who::Finns(..) => {}
            }
        }
        let sector = &mut self.sector;
        self.bands.retain(|it| {
            let is_here = it.battle.fighters.len() > it.first() || !it.battle.tanks.is_empty();
            if !is_here && let Who::Soviets(group) = it.who {
                sector.is_busy(group, false);
            }
            is_here
        });
    }

    /// The player goes somewhere else, or leads nobody any more.
    pub(crate) fn leaves_the_bands(&mut self) {
        self.bands_lose_their_fallen();
        for band in std::mem::take(&mut self.bands) {
            self.is_let_go(&band);
        }
    }

    /// This group is in nobody's hands any more, and its men go on from where they are.
    pub(crate) fn band_goes_back(&mut self, group: usize) {
        self.bands_lose_their_fallen();
        let its = |band: &Band| band.who == Who::Soviets(group);
        if let Some(index) = self.bands.iter().position(its) {
            let band = self.bands.remove(index);
            self.is_let_go(&band);
        }
    }

    fn is_let_go(&mut self, band: &Band) {
        if let Who::Soviets(group) = band.who {
            self.sector.is_busy(group, false);
        }
        // Whatever their gunners have learned here they still know.
        self.sector.gunners_know(band.who(), &band.battle);
        let [soviets, finns] = left_in(&band.battle, &band.site);
        let its = match band.who {
            Who::Soviets(_) => soviets,
            Who::Finns(..) => finns,
            Who::Tanks(..) => soviets,
        };
        self.go_back_to_the_ranks(band.name(), its);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::NOON;
    use crate::footwork::Stance;
    use crate::foxholes::Foxhole;
    use crate::ground::LINE;
    use crate::people::Person;
    use crate::soviets::Doing;
    use crate::terrain::Point;
    use crate::{Command, Look, What};

    const SQUAD: usize = 1;
    const MINUTE: usize = steps_in(60) as usize;

    /// The player with their squad 400 metres in front of the platoon, and one group of Soviets that rests
    /// this many metres from them. Nobody else is around.
    fn behind_the_lines(seed: u64, metres: f32) -> Front {
        behind_the_lines_at(NOON, seed, metres)
    }

    fn behind_the_lines_at(now: u64, seed: u64, metres: f32) -> Front {
        let mut front = Front::of_a_squad_leader(seed).without_soviets_at(now);
        // Whoever has done nothing for a while is hidden if they keep down.
        for _ in 0..steps_in(11) {
            front.step();
        }
        for man in &mut front.war.battle.fighters {
            if man.role == Role::Finn(SQUAD) {
                man.spot.z -= 400.0;
                man.was = man.spot;
            }
        }
        front.command(Command::CallSquad(SQUAD));
        let player = front.war.battle().player().spot;
        let there = Spot::new(player.x, player.z - metres);
        let resting = &mut front.sector.army.groups[0];
        (resting.men, resting.at) = (50, front.site.point(there));
        (resting.doing, resting.guards) = (Doing::Waiting(u64::MAX), false);
        front.looks_for_bands();
        front
    }

    /// The player and their squad keep down.
    fn hides(front: &mut Front) {
        front.command(Command::Crouch(true));
        front.war.battle.down.fill(true);
        front.war.battle.is_hidden = true;
    }

    fn squad(front: &Front) -> usize {
        let men = front.war().battle().fighters().iter();
        men.filter(|man| man.role == Role::Finn(SQUAD) && !man.fallen)
            .count()
    }

    fn soviets(front: &Front) -> usize {
        front.sector().soviets()[0].men()
    }

    #[test]
    fn soviets_behind_the_lines_and_a_squad_fight_each_other() {
        let (mut finns, mut fallen) = (0, 0);
        for seed in 0..6 {
            let mut front = behind_the_lines(seed, 60.0);
            let before = squad(&front);
            assert_eq!(front.bands().len(), 1);
            for _ in 0..5 * MINUTE {
                front.step();
            }
            finns += before - squad(&front);
            fallen += 50 - soviets(&front);
        }
        assert!(finns > 12 && fallen > 12, "{finns} {fallen}");
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, max_shrink_iters: 0, ..Default::default() })]

        #[test]
        fn nobody_of_the_squad_is_hit_before_the_player_is_told_of_the_shots(
            seed: u64, metres in 40.0..120.0_f32, tanks in 0..4_usize, is_there: bool,
        ) {
            let mut front = behind_the_lines(seed, if is_there { metres } else { 2_000.0 });
            front.sector.army.groups[0].tanks = tanks;
            let hits = |front: &Front| {
                let men = front.war().battle().fighters().iter();
                let men = men.filter(|man| man.role == Role::Finn(SQUAD));
                men.map(|man| man.wounds.hits as usize + usize::from(man.fallen)).sum::<usize>()
            };
            let before = hits(&front);
            let mut told = Vec::new();
            for step in 0..3 * MINUTE as u64 {
                if front.step().contains(&crate::Alert::ShotAt) {
                    told.push(step);
                }
                if front.war().battle().is_attacked() {
                    break;
                }
                prop_assert!(!told.is_empty() || hits(&front) == before, "{}", step);
            }
            prop_assert!(is_there || told.is_empty());
            prop_assert!(told.windows(2).all(|two| two[1] - two[0] >= steps_in(60)), "{:?}", told);
        }
    }

    #[test]
    fn a_wreck_stays_where_it_is_while_its_group_goes_on() {
        let mut front = behind_the_lines(1, 60.0);
        let battle = &mut front.bands[0].battle;
        let mut wreck = Tank::that_stays(Spot::new(0.0, 0.0), 0);
        wreck.goes_with_its_men(Spot::new(50.0, 0.0));
        battle.tanks = vec![wreck, wreck];
        battle.tanks[1].is_stopped();
        battle.a_band_moves(&[], 0);
        let moved = battle.tanks.iter().map(|tank| tank.spot.x > 0.0);
        assert!(moved.eq([true, false]));
    }

    #[test]
    fn whoever_falls_to_a_far_shell_lies_where_he_was() {
        let mut front = behind_the_lines(1, 60.0);
        for man in &mut front.bands[0].battle.fighters {
            man.spot.x += 30.0;
        }
        let band = &front.bands[0];
        let men = band.battle.fighters[48..].iter();
        let before: Vec<Point> = men.map(|man| band.site.point(man.spot)).collect();
        front.sector.army.groups[0].men = 47;
        let dead = front.others_dead().len();
        front.sector.soviets_fall(0, 3);
        front.keeps_the_bands();
        assert_eq!(front.bands[0].battle.fighters.len(), 48);
        let dead = &front.others_dead()[dead..];
        assert_eq!(dead.len(), 3);
        for (was, body) in before.iter().zip(dead) {
            assert!(was.distance(body.at) < 0.1);
        }
    }

    #[test]
    fn soviets_right_next_to_the_player_kill_them() {
        for seed in 0..12 {
            let mut front = behind_the_lines(seed, 15.0);
            for _ in 0..MINUTE {
                front.step();
            }
            assert!(front.war().battle().player().fallen, "{seed}");
        }
    }

    #[test]
    fn nobody_shoots_the_moment_enemies_turn_up() {
        let mut front = behind_the_lines(1, 60.0);
        for _ in 0..REACTS_IN.start() - 1 {
            front.step();
            assert!(front.bands()[0].battle().shots().is_empty());
        }
        for _ in 0..REACTS_IN.count() {
            front.step();
        }
        assert!(!front.bands()[0].battle().shots().is_empty());
    }

    #[test]
    fn nobody_is_seen_further_off_at_night_than_the_player_sees_until_someone_fires() {
        const MIDNIGHT: u64 = 0;
        let is_seen = |front: &mut Front| {
            for _ in 0..steps_in(2) {
                front.step();
            }
            front.bands()[0].is_alarmed
        };
        assert!(is_seen(&mut behind_the_lines_at(NOON, 1, 60.0)));
        assert!(is_seen(&mut behind_the_lines_at(MIDNIGHT, 1, 40.0)));
        let mut front = behind_the_lines_at(MIDNIGHT, 1, 60.0);
        assert!(!is_seen(&mut front));
        let up = Look {
            heading: 0.0,
            pitch: 1.0,
        };
        front.fires(up);
        assert!(is_seen(&mut front));
    }

    #[test]
    fn men_who_keep_down_shoot_only_once_they_are_found() {
        for (metres, shoots) in [(60.0, false), (20.0, true)] {
            let mut front = behind_the_lines(1, metres);
            hides(&mut front);
            let mut shot = false;
            for _ in 0..steps_in(10) {
                front.step();
                let mut shots = front.war().battle().shots().iter();
                shot |= shots.any(|shot| shot.weapon != Weapon::Cannon);
            }
            assert_eq!(shot, shoots, "{metres}");
        }
    }

    #[test]
    fn a_saved_fight_behind_the_lines_goes_on_exactly_so() {
        let mut front = behind_the_lines(3, 60.0);
        for _ in 0..steps_in(10) {
            front.step();
        }
        let rules = crate::save::Rules {
            seed: 3,
            reloads: true,
        };
        let saved = crate::save::write(rules, 0.0, &front);
        let (_, _, mut loaded) = crate::save::read(&saved).expect("it can be read");
        for _ in 0..MINUTE {
            front.step();
            loaded.step();
        }
        assert!(!front.bands().is_empty() && loaded == front);
    }

    #[test]
    fn soviets_look_for_whoever_shoots_at_them_from_hiding() {
        let mut front = behind_the_lines_at(0, 1, 80.0);
        hides(&mut front);
        for _ in 0..MINUTE {
            front.step();
        }
        let place = |front: &Front| -> Vec<Spot> {
            let men = front.bands()[0].battle().fighters()[1..].iter();
            men.map(|man| man.spot).collect()
        };
        assert_eq!(soviets(&front), 50);
        let before = place(&front);
        let up = Look {
            heading: 0.0,
            pitch: 1.0,
        };
        front.fires(up);
        for _ in 0..MINUTE {
            front.step();
        }
        let after = place(&front);
        let went = before.iter().zip(&after);
        assert!(went.filter(|(a, b)| a.distance(**b) > 5.0).count() > 25);
    }

    #[test]
    fn a_grenade_kills_soviets_whom_nobody_fights() {
        let (mut thrown, mut fallen) = (0, 0);
        for seed in 0..20 {
            let mut front = behind_the_lines(seed, 37.0);
            hides(&mut front);
            let high = Look {
                heading: 0.0,
                pitch: 0.75,
            };
            front.war.battle.holds_fire.fill(true);
            front.war.battle.player_throws(high, front.war.steps());
            for _ in 0..steps_in(6) {
                front.step();
            }
            // The day ends here when the player falls.
            if !front.war().battle().player().fallen {
                thrown += 1;
                fallen += 50 - soviets(&front);
            }
        }
        assert!(thrown >= 5 && fallen >= thrown, "{thrown} {fallen}");
    }

    #[test]
    fn whoever_is_far_from_the_player_is_the_sectors_again() {
        let mut front = behind_the_lines(1, 100.0);
        assert_eq!(front.bands().len(), 1);
        assert!(
            !front
                .others_in_sight()
                .iter()
                .any(|it| front.bands()[0].is(it))
        );
        front.bands[0].battle.fighters[1].fallen = true;
        let at = front.sector.army.groups[0].at;
        front.sector.army.groups[0].at = Point {
            north: at.north - REAL_UNTIL,
            ..at
        };
        front.keeps_the_bands();
        assert!(front.bands().is_empty() && !front.sector().soviets()[0].is_busy);
        assert_eq!(soviets(&front), 49);
        assert_eq!(front.others_dead().len(), 1);
    }

    #[test]
    fn soviets_go_back_to_their_group_once_nobody_is_there() {
        let mut front = behind_the_lines(1, 60.0);
        front
            .war
            .battle
            .fighters
            .retain(|man| man.role != Role::Finn(SQUAD) || man.by_hand);
        let man = &mut front.bands[0].battle.fighters[1];
        man.spot = Spot::new(man.spot.x + 20.0, man.spot.z);
        let player = front.war.battle.player_index();
        front.war.battle.fighters[player].spot.z += 160.0;
        for _ in 0..MINUTE {
            front.step();
        }
        let man = front.bands()[0].battle().fighters()[1];
        assert!(man.spot.distance(man.goal) < 0.1);
    }

    #[test]
    fn a_platoon_shoots_at_soviets_who_come_by_and_stays_where_it_is() {
        let mut front = Front::new(2).without_soviets_at(NOON);
        let next = front.sector.every_platoon().filter(|which| {
            let platoon = front.sector.platoon(*which);
            !platoon.by_hand && platoon.at.distance(front.site.line()) < 200.0
        });
        let which = next.min().expect("there is a platoon next to the player's");
        let at = front.sector.platoon(which).at;
        let group = &mut front.sector.army.groups[0];
        group.men = 50;
        group.at = Point {
            north: at.north - 70.0,
            ..at
        };
        group.doing = Doing::Waiting(u64::MAX);
        group.guards = false;
        front.looks_for_bands();
        let finns = Who::Finns(which.0, which.1);
        let its = |front: &Front| -> Vec<Spot> {
            let band = front.bands.iter().find(|band| band.who == finns);
            let band = band.expect("the platoon is real");
            band.battle.fighters.iter().map(|man| man.spot).collect()
        };
        let before = its(&front);
        for _ in 0..MINUTE {
            front.step();
        }
        assert!(soviets(&front) < 50);
        let after = its(&front);
        assert!(
            after
                .iter()
                .all(|spot| before.iter().any(|it| it.distance(*spot) < 3.0))
        );
    }

    #[test]
    fn nobody_jumps_when_the_platoon_begins_to_fight_a_band() {
        let mut front = behind_the_lines(1, 60.0);
        let there = Spot::new(0.0, LINE - 80.0);
        front.bands[0].site = Site::in_the_country(Land::summa(), front.site.point(there), 0.0);
        let band = &front.bands[0];
        let men = band.battle.fighters[1..].iter();
        let before: Vec<Spot> = men
            .map(|man| band.site.moved(man.spot, &front.site))
            .collect();
        let soviets = front.sector.soviets()[0].as_attackers();
        front.war.comes_upon(soviets, there);
        front.met = Some(0);
        front.wave_sets_out();
        assert!(front.bands().is_empty());
        front.war.step();
        let men = front.war().battle().fighters().iter();
        let men: Vec<_> = men.filter(|man| man.role.is_soviet()).collect();
        assert_eq!(men.len(), before.len());
        for (man, before) in men.iter().zip(before) {
            assert!(man.spot.distance(before) < 1.0);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 6, ..Default::default() })]

        #[test]
        fn only_whoever_has_murdered_one_of_his_own_is_led_to_the_rear(
            seed in 0..1_000_u64,
            who in any::<prop::sample::Index>(),
            minutes in 1..5_usize,
        ) {
            let mut front = behind_the_lines(seed, 200.0);
            let band = &mut front.bands[0];
            let looks = band.site.facing();
            let who = band.first() + who.index(band.battle.fighters.len() - band.first());
            band.battle.fighters[who].has_murdered = true;
            let ahead = |band: &Band, man: usize| {
                let at = band.site.point(band.battle.fighters[man].spot);
                at.east * looks.sin() + at.north * looks.cos()
            };
            let men = band.first()..band.battle.fighters.len();
            for man in men.clone() {
                let man = &mut band.battle.fighters[man];
                man.goal = man.spot;
            }
            let before: Vec<f32> = men.clone().map(|man| ahead(band, man)).collect();
            for now in 0..(minutes * MINUTE) as u64 {
                band.battle.a_band_moves(&[], now);
            }
            for (man, before) in men.zip(before) {
                let back = before - ahead(band, man);
                prop_assert_eq!(back > 10.0, man == who, "man {} went {} metres back", man, back);
                prop_assert!(back <= REAR + 0.1, "man {} went {} metres back", man, back);
            }
        }

        #[test]
        fn machine_gunners_know_their_job_as_well_as_their_group_does(
            seed in 0..1_000_u64,
            (some, more) in (10..40_usize, 1..50_usize),
            did in (0..200_usize, 0..200_usize),
        ) {
            let craft = |bursts: usize| {
                let mut craft = Craft::NEW;
                (0..bursts).for_each(|_| craft.fires_a_burst());
                craft
            };
            let (at_first, later) = (craft(did.0), craft(did.1));
            let mut front = behind_the_lines(seed, 60.0);
            front.bands.clear();
            let group = &mut front.sector.army.groups[0];
            (group.men, group.gunners.craft) = (some, at_first);
            front.looks_for_bands();
            let gunners = |front: &Front| -> Vec<Craft> {
                let men = front.bands[0].battle.fighters.iter();
                let men = men.filter(|man| man.role.is_soviet() && man.kit.arm.is_automatic());
                men.map(|man| man.craft).collect()
            };
            let first = gunners(&front);
            prop_assert!(!first.is_empty() && first.iter().all(|craft| *craft == at_first));
            // Whoever joins them knows what the group knows by then.
            let group = &mut front.sector.army.groups[0];
            (group.men, group.gunners.craft) = (some + more, later);
            let band = front.bands.remove(0);
            front.keeps(band);
            let now = gunners(&front);
            prop_assert_eq!(&now[..first.len()], &first[..]);
            prop_assert!(now[first.len()..].iter().all(|craft| *craft == later));
        }

        #[test]
        fn a_group_knows_what_its_machine_gunners_have_learned_close_to_the_player(
            seed in 0..1_000_u64,
            did in 0..200_usize,
            bursts in 1..200_usize,
        ) {
            let front = behind_the_lines(seed, 60.0);
            let mut before = Craft::NEW;
            (0..did).for_each(|_| before.fires_a_burst());
            let goes_back = |bursts: usize| {
                let mut front = front.clone();
                let battle = &mut front.bands[0].battle;
                let gunners = (0..battle.fighters.len())
                    .filter(|man| battle.fighters[*man].kit.arm.is_automatic());
                for gunner in gunners.collect::<Vec<_>>() {
                    battle.fighters[gunner].craft = before;
                    (0..bursts).for_each(|_| battle.gunner_learns(gunner));
                }
                front.band_goes_back(0);
                front.sector.army.groups[0].gunners.craft
            };
            let (idle, busy) = (goes_back(0), goes_back(bursts));
            prop_assert!((idle.does() - before.does()).abs() < 0.001);
            prop_assert!(busy > idle);
        }

        /// Close to the player tanks fight each other one by one, and further off they are calculated.
        /// Either way the sector knows what comes of it, and why.
        #[test]
        fn real_tanks_stop_each_other_and_the_sector_knows_why(
            seed: u64,
            finns in 5..15_usize,
            soviets in 5..15_usize,
            metres in 50.0..500.0_f32,
        ) {
            let mut front = Front::of_a_squad_leader(seed).without_soviets_at(NOON);
            front.step();
            let player = front.war.battle().player().spot;
            let ahead = |metres: f32| Spot::new(player.x, player.z - metres);
            let at = front.site.point(ahead(100.0));
            front.sector.is_lent_tanks(finns, at.into());
            let there = front.site.point(ahead(100.0 + metres));
            let group = &mut front.sector.army.groups[0];
            (group.tanks, group.at) = (soviets, there);
            (group.doing, group.guards) = (Doing::Waiting(u64::MAX), false);
            front.sector.group_fares(0, &[]);
            let left = |front: &Front| {
                [front.sector.tank_companies[0].tanks, front.sector.army.groups[0].tanks]
            };
            let mut before = left(&front);
            for _ in 0..60 {
                for _ in 0..UnitBattle::PIECE {
                    front.step();
                }
                let now = left(&front);
                prop_assert!(now[0] <= before[0] && now[1] <= before[1]);
                for (band, left) in [(Side::Finns, now[0]), (Side::Soviets, now[1])] {
                    let number = if band == Side::Finns { front.sector.number_of_tanks(0) } else { 0 };
                    let real = front.bands.iter().find(|it| it.name() == (band, number));
                    let run = real.map(|it| it.battle.tanks.iter().filter(|tank| tank.runs()).count());
                    // The sector counts them every five seconds.
                    prop_assert!(run.is_none_or(|run| run <= left));
                }
                before = now;
            }
            prop_assert!(before[0] < finns || before[1] < soviets, "{:?}", before);
            for by in [trace::Who::Tanks(0), trace::Who::Soviets(0)] {
                let fires = |event: &trace::Happening| {
                    event.who == by && matches!(event.what, What::TanksFireAt(_))
                };
                prop_assert!(front.sector.trace.all().any(|(_, event)| fires(event)), "{:?}", by);
            }
            // Everyone else was sent away without a reason to set this up.
            let is_about_tanks = |event: &trace::Happening| {
                let is_lost = matches!(event.what, What::Fares { tanks, .. } if tanks < 0);
                let is_fire = matches!(event.what, What::TanksFireAt(_) | What::TanksShell(_));
                is_lost && matches!(event.who, trace::Who::Soviets(0))
                    || is_fire
                    || matches!(event.who, trace::Who::Tanks(_))
            };
            let unexpected = crate::unexpected(&front.sector.trace);
            let unexpected: Vec<_> = unexpected.filter(|it| is_about_tanks(it.1)).collect();
            prop_assert!(unexpected.is_empty(), "{:?}", unexpected);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        /// Whoever storms runs straight at the enemy, and faster. Whoever attacks from further off goes from
        /// one place to the next, and gets closer all the same.
        #[test]
        fn men_go_where_they_are_sent_as_fast_as_they_are_told(
            seed in 0..1_000_u64,
            east in 40..200_i32,
            south in 40..200_i32,
            steps in 60..200_usize,
        ) {
            let front = behind_the_lines(seed, 200.0);
            let away = Spot::new(east as f32, south as f32);
            let goes = |pace: f32| {
                let mut battle = front.bands[0].battle.clone();
                let before = battle.fighters.clone();
                let ways: Vec<_> = before
                    .iter()
                    .map(|man| Some((Spot::new(man.spot.x + away.x, man.spot.z + away.z), pace)))
                    .collect();
                let mut aside = 0.0_f32;
                for now in 0..steps {
                    battle.a_band_moves(&ways, now as u64);
                    for (man, before) in battle.fighters.iter().zip(&before) {
                        let (x, z) = (man.spot.x - before.spot.x, man.spot.z - before.spot.z);
                        aside = aside.max((x * away.z - z * away.x).abs() / away.x.hypot(away.z));
                    }
                }
                let ahead: Vec<f32> = battle
                    .fighters
                    .iter()
                    .zip(&before)
                    .map(|(man, before)| {
                        let (x, z) = (man.spot.x - before.spot.x, man.spot.z - before.spot.z);
                        (x * away.x + z * away.z) / away.x.hypot(away.z)
                    })
                    .collect();
                (ahead, aside)
            };
            let (storms, strays) = goes(STORM);
            prop_assert!(strays < 0.01, "someone who storms went {strays} metres aside");
            let (attacks, strays) = goes(ATTACK);
            prop_assert!(strays > 0.1, "everyone attacks in a straight line");
            let (marches, _) = goes(MARCH);
            for (man, fighter) in front.bands[0].battle.fighters.iter().enumerate() {
                let went = [storms[man], attacks[man], marches[man]];
                prop_assert_eq!(went.iter().all(|it| *it > 0.0), fighter.can_fight());
                prop_assert!(!fighter.can_fight() || storms[man] > marches[man]);
            }
        }

        /// Whoever is told to stay where he is gets down there. Nobody else does on his way, and only those
        /// who run get out of breath.
        #[test]
        fn whoever_stays_gets_down(
            seed in 0..1_000_u64,
            stays in prop::collection::vec(any::<bool>(), 200),
            pace in prop::sample::select(vec![MARCH, ATTACK, STORM]),
        ) {
            let mut front = behind_the_lines(seed, 200.0);
            let battle = &mut front.bands[0].battle;
            for man in &mut battle.fighters {
                (man.stops, man.breath) = (Stance::Up, 0.5);
            }
            let before = battle.fighters.clone();
            let way = |(man, stays): (&Fighter, &bool)| {
                let ahead = if *stays { 0.0 } else { 50.0 };
                Some((Spot::new(man.spot.x, man.spot.z + ahead), pace))
            };
            let ways: Vec<_> = before.iter().zip(&stays).map(way).collect();
            battle.a_band_moves(&ways, 0);
            for ((man, before), stays) in battle.fighters.iter().zip(&before).zip(stays) {
                prop_assert_eq!(man.spot != before.spot, !stays && before.can_fight());
                prop_assert_eq!(man.stops != Stance::Up, stays && before.can_fight());
                let runs = !stays && pace == STORM;
                prop_assert_eq!(man.breath < before.breath, runs && before.can_fight());
                prop_assert_eq!(man.breath > before.breath, !runs && before.can_fight());
            }
        }

        /// Whether they stay, attack or follow the others, and whether they see the enemy or only hear his
        /// shells. While it is calm, nobody goes there.
        #[test]
        fn under_fire_everyone_runs_for_his_cover(
            seed in 0..1_000_u64,
            told in prop::option::of(prop::sample::select(vec![0.0, 5.0_f32])),
            waits: bool,
            (x, z) in (-6.0..6.0_f32, -6.0..6.0_f32),
            is_shelled: bool,
        ) {
            prop_assume!(x.hypot(z) > 0.5);
            let goes_there = |is_under_fire: bool| {
                let mut front = behind_the_lines(seed, 200.0);
                let battle = &mut front.bands[0].battle;
                let man = battle.fighters.iter().position(Fighter::can_fight).expect("somebody");
                battle.works.foxholes.clear();
                let from = battle.fighters[man].spot;
                let cover = Spot::new(from.x + x, from.z + z);
                let fighter = &mut battle.fighters[man];
                fighter.goal = from;
                fighter.sets_off_at = if waits { u64::MAX } else { 0 };
                if is_under_fire {
                    fighter.cover = Some((cover, Stance::Kneels));
                    fighter.startled = 1.0;
                }
                if is_under_fire && is_shelled {
                    (fighter.startled, fighter.ducks_for) = (0.0, u64::MAX);
                    battle.works.foxholes.push(Foxhole { spot: cover, dug: 1.0 });
                }
                let mut ways = vec![None; battle.fighters.len()];
                ways[man] = told.map(|ahead| (Spot::new(from.x, from.z + ahead), MARCH));
                (0..steps_in(10)).for_each(|now| battle.a_band_moves(&ways, now));
                battle.fighters[man].spot.distance(cover) < 0.01
            };
            prop_assert!(goes_there(true));
            prop_assert!(!goes_there(false));
        }

        /// Each of the fallen lies where he fell and is gone from his own place in the ranks. Everyone else
        /// keeps his place, and goes on where he was going. Nobody is held up by a band without men.
        #[test]
        fn a_band_loses_nobody_but_its_fallen(
            seed in 0..1_000_u64,
            falls in prop_oneof![
                4 => prop::collection::vec(prop::bool::weighted(0.3), 200),
                1 => Just(vec![true; 200]),
            ],
            is_alarmed: bool,
        ) {
            let mut front = behind_the_lines(seed, 200.0);
            let band = &mut front.bands[0];
            let first = band.first();
            let men = band.battle.fighters.len();
            band.ways = match is_alarmed {
                true => (0..men).map(|man| Some((Spot::new(man as f32, 0.0), MARCH))).collect(),
                false => Vec::new(),
            };
            for man in first..men {
                band.battle.fighters[man].person = Person::of(1_000 + man as u64);
                band.battle.fighters[man].fallen = falls[man];
            }
            let at = |man: usize| band.site.point(band.battle.fighters[man].spot);
            let (fallen, left): (Vec<usize>, Vec<usize>) = (first..men).partition(|man| falls[*man]);
            let fallen: Vec<_> = fallen.into_iter().map(|man| (1_000 + man as u64, at(man))).collect();
            let ranks: Vec<usize> = front.sector.formation_of_soviets(0).ranks().map(|it| it.place).collect();
            let dead = front.others_dead().len();
            front.sector.is_busy(0, true);
            front.bands_lose_their_fallen();
            let mut now: Vec<_> = front.others_dead()[dead..].to_vec();
            now.sort_by_key(|it| it.person);
            prop_assert_eq!(now.len(), fallen.len());
            for (dead, (person, at)) in now.iter().zip(fallen) {
                prop_assert_eq!((dead.person, dead.side, dead.at), (Person::of(person), Side::Soviets, at));
            }
            let theirs: Vec<usize> = left.iter().map(|man| ranks[man - first]).collect();
            let places = front.sector.formation_of_soviets(0);
            let places: Vec<usize> = places.ranks().map(|it| it.place).collect();
            prop_assert_eq!(places, theirs);
            prop_assert_eq!(front.bands.is_empty(), left.is_empty());
            prop_assert_eq!(front.sector.army.groups[0].is_busy, !left.is_empty());
            if let Some(band) = front.bands.first().filter(|_| is_alarmed) {
                for (index, man) in left.iter().enumerate() {
                    let way = band.ways[first + index].expect("he had a way");
                    prop_assert_eq!(way.0, Spot::new(*man as f32, 0.0));
                }
            }
        }

        /// A tank company loses exactly the tanks that are stopped, which stay there as wrecks.
        #[test]
        fn a_tank_company_loses_only_the_tanks_that_are_stopped(
            seed in 0..1_000_u64,
            stopped in prop::collection::vec(any::<bool>(), 5..15),
        ) {
            let mut front = Front::of_a_squad_leader(seed).without_soviets_at(NOON);
            front.step();
            let player = front.war.battle().player().spot;
            let at = front.site.point(Spot::new(player.x, player.z - 100.0));
            front.sector.is_lent_tanks(stopped.len(), at.into());
            let there = front.site.point(Spot::new(player.x, player.z - 200.0));
            let group = &mut front.sector.army.groups[0];
            (group.tanks, group.at) = (3, there);
            (group.doing, group.guards) = (Doing::Waiting(u64::MAX), false);
            front.looks_for_bands();
            let its = |band: &&mut Band| matches!(band.who, Who::Tanks(..));
            let band = front.bands.iter_mut().find(its).expect("they are real");
            prop_assert_eq!(band.battle.tanks.len(), stopped.len());
            for (tank, stopped) in band.battle.tanks.iter_mut().zip(&stopped) {
                if *stopped {
                    tank.is_stopped();
                }
            }
            let lost = stopped.iter().filter(|it| **it).count();
            let wrecks = front.wrecks().len();
            front.bands_lose_their_fallen();
            prop_assert_eq!(front.sector.tank_companies[0].tanks, stopped.len() - lost);
            prop_assert_eq!(front.wrecks().len() - wrecks, lost);
        }

        /// Men who go with their platoon wait for the moment when they set off.
        #[test]
        fn nobody_sets_off_before_his_moment(
            seed in 0..1_000_u64,
            waits in prop::collection::vec(1..60_u64, 200),
        ) {
            let mut front = behind_the_lines(seed, 200.0);
            let battle = &mut front.bands[0].battle;
            for (man, waits) in battle.fighters.iter_mut().zip(&waits) {
                man.goal = Spot::new(man.spot.x, man.spot.z + 50.0);
                man.sets_off_at = *waits;
            }
            let before = battle.fighters.clone();
            for now in 0..60 {
                battle.a_band_moves(&[], now);
                for ((man, before), waits) in battle.fighters.iter().zip(&before).zip(&waits) {
                    prop_assert_eq!(man.spot != before.spot, now >= *waits && before.can_fight());
                }
            }
        }
    }
}
