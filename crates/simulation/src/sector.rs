use serde::{Deserialize, Serialize};

use crate::battle::FURTHEST_SHOT;
use crate::platoon::{Fight, Outcome, Platoon};
use crate::soviets::Group;
use crate::terrain::Point;
use crate::unit::{Lines, PLATOONS, Stance};
use crate::unit_battle::hits;
use crate::war::{DARK, steps_in, unix_time};
use crate::{
    Alert, Answer, Carrier, Claim, Cover, Ending, Officer, Order, Place, Punishment, Relations,
    Report, SeededRandom, Sighting, Task, Terrain, Unit, UnitBattle, Verdict,
};

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

/// Where the companies start the day: four in the main line and two behind it.
const STARTS: [Place; 6] = [
    at(1_250, 2_320),
    at(3_100, 2_310),
    at(5_250, 2_400),
    at(6_050, 2_350),
    at(2_900, 3_900),
    at(4_700, 3_750),
];
/// A company goes for enemies this close, and so do the Soviets.
const FIGHTS_WITHIN: f32 = 250.0;
/// Whoever goes back without fighting is caught only from this close.
const CATCHES_WITHIN: f32 = 110.0;
/// How far a platoon that has been overrun runs, in metres.
const RUNS: f32 = 800.0;
/// Someone on a hill sees this much farther.
const FROM_A_HILL: f32 = 1.5;
/// Tanks are heard from this far away.
const TANKS_HEARD: f32 = 700.0;
const LOOKS_EVERY: u64 = steps_in(60);
/// Enemies this close together are seen as one body.
const TOGETHER: f32 = 500.0;
/// A company doesn't write again about enemies this close to those it wrote about this recently,
/// unless there are many more of them.
const SAME_ENEMIES: f32 = 400.0;
const WROTE_WITHIN: u64 = steps_in(60 * 60);
const MANY_MORE: usize = 2;
/// Headquarters already knows of enemies that were reported this recently.
const REPORTED_WITHIN: u64 = steps_in(30 * 60);
/// How long a reported enemy stays on the map.
const ON_THE_MAP_FOR: u64 = steps_in(60 * 60);
/// Fewer enemies than this are not worth a Report.
const WORTH_WRITING: usize = 20;
/// Machine guns in the bunkers of a prepared trench, for each platoon's part of it, and how far that
/// part reaches to either side.
const BUNKERS: usize = 2;
const PART_OF_A_TRENCH: f32 = 175.0;
/// Chance that the shells before an attack cut the telephone wire.
const WIRE_CUT: f32 = 0.35;
/// Chance, every five seconds, that Soviets under our shells run back and start over.
const SCATTERS: f32 = 0.03;
const REPAIR_TAKES: u64 = steps_in(5 * 60);
/// A place is taken if Soviets are this close to it and no Finns are.
const HOLDS_WITHIN: f32 = 300.0;

/// Everything a Branch General can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SectorCommand {
    Order { unit: usize, task: Task },
    Shell(Place),
    SendEngineers(usize),
    RemoveCommander(usize),
    ExecuteCommander(usize),
}

/// The sector's own artillery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guns {
    /// What is left for today.
    shells: usize,
    /// What they are told to fire on, in turn.
    missions: Vec<Mission>,
    finns_hit: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub at: Place,
    /// When the first shell lands.
    pub begins_at: u64,
}

impl Mission {
    pub const SHELLS: usize = 150;
    /// How far from the middle the shells can land.
    pub const REACH: i32 = 200;
    const LASTS: u64 = steps_in(5 * 60);

    pub fn is_firing(&self, now: u64) -> bool {
        (self.begins_at..self.begins_at + Self::LASTS).contains(&now)
    }
}

impl Guns {
    pub const SHELLS_A_DAY: usize = 1_200;

    pub fn shells(&self) -> usize {
        self.shells
    }

    /// Everything they fire on now or later.
    pub fn missions(&self) -> &[Mission] {
        &self.missions
    }
}

/// One day of a War as the Branch General commands it: six companies on the ground around Summa and
/// Lähde, and the Soviets who come at them. It moves forward only in fixed steps, like a `War`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sector {
    steps: u64,
    random: SeededRandom,
    units: Vec<Unit>,
    soviets: Vec<Group>,
    guns: Guns,
    /// For each telephone, how long engineers have worked on its wire since it was cut.
    cut_wires: Vec<Option<u64>>,
    /// Bunkers that were destroyed, by where the platoon stood that had them.
    lost_bunkers: Vec<(Point, usize)>,
    /// What each company has written about, and when.
    spotted: Vec<Vec<(Sighting, u64)>>,
    relations: Relations,
    verdict: Option<Verdict>,
    ending: Option<Ending>,
}

impl Sector {
    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let relations = Relations::new(random.next_u64());
        Self::with(random, relations, &[])
    }

    /// A day that starts with these Relations.
    pub fn on(seed: u64, relations: Relations) -> Self {
        Self::with(SeededRandom::new(seed), relations, &[])
    }

    /// These commanders lead the first companies, and strangers lead the others.
    fn with(mut random: SeededRandom, relations: Relations, officers: &[Officer]) -> Self {
        // Out of favour, one of the two behind the line goes to others.
        let companies = STARTS.len() - usize::from(!relations.has_a_reserve());
        let units: Vec<Unit> = STARTS[..companies]
            .iter()
            .enumerate()
            .map(|(index, start)| {
                let officer = officers.get(index).copied();
                let officer = officer.unwrap_or_else(|| Officer::any(&mut random));
                Unit::new(*start, officer, &relations, &mut random)
            })
            .collect();
        Self {
            steps: 0,
            soviets: Group::all(&mut random),
            random,
            spotted: vec![Vec::new(); units.len()],
            units,
            guns: Guns {
                shells: Guns::SHELLS_A_DAY,
                missions: Vec::new(),
                finns_hit: 0,
            },
            lost_bunkers: Vec::new(),
            cut_wires: vec![None; Terrain::TELEPHONES.len()],
            relations,
            verdict: None,
            ending: None,
        }
    }

    /// The next day of the same War, or nothing if this one isn't over or was the last. A player who
    /// was removed carries on as a Replacement.
    pub fn next_day(&self) -> Option<Self> {
        let verdict = self.verdict?;
        if self.relations.is_last_day() {
            return None;
        }
        let mut random = self.random.clone();
        let mut relations = self.relations.after(verdict);
        if verdict.punishment >= Some(Punishment::Removal) {
            relations = relations.of_a_replacement();
        }
        let officers: Vec<Officer> = self
            .units
            .iter()
            .map(|unit| unit.officer_tomorrow(&mut random))
            .collect();
        Some(Self::with(random, relations, &officers))
    }

    pub fn command(&mut self, command: SectorCommand) {
        let now = self.steps;
        match command {
            // Punishing can wait until the day is over.
            SectorCommand::RemoveCommander(unit) => self.punish(unit, Punishment::Removal),
            SectorCommand::ExecuteCommander(unit) => self.punish(unit, Punishment::Execution),
            _ if self.ending.is_some() => {}
            SectorCommand::Order { unit, task } => self.units[unit].give(task, now),
            SectorCommand::Shell(at) => self.shell(at),
            SectorCommand::SendEngineers(unit) => self.units[unit].send_engineers(now),
        }
    }

    /// The guns fire once the Staff has passed it on and they are done with what came before.
    fn shell(&mut self, at: Place) {
        if self.guns.shells < Mission::SHELLS {
            return;
        }
        self.guns.shells -= Mission::SHELLS;
        let ready_at = self.steps + self.random.pick(crate::dispatches::STAFF_TAKES);
        let last = self.guns.missions.last();
        let free_at = last.map_or(0, |mission| mission.begins_at + Mission::LASTS);
        self.guns.missions.push(Mission {
            at,
            begins_at: ready_at.max(free_at),
        });
    }

    /// Nobody is punished twice.
    fn punish(&mut self, unit: usize, punishment: Punishment) {
        let unit = &mut self.units[unit];
        if unit.awaits_a_replacement() {
            return;
        }
        self.relations.punish_officer(punishment, unit.is_guilty());
        unit.punish_commander(self.steps);
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        if self.ending.is_some() {
            return Vec::new();
        }
        self.steps += 1;
        let now = self.steps;
        let telephones = self.telephones();
        let lines = Lines {
            now,
            telephones: &telephones,
        };
        for unit in &mut self.units {
            unit.receive(lines, &self.relations, &mut self.random);
        }
        if now.is_multiple_of(UnitBattle::PIECE) {
            self.move_everyone();
            self.begin_fights();
            self.fight();
            self.fire_the_guns();
            self.mend_wires();
        }
        if now.is_multiple_of(LOOKS_EVERY) {
            self.look_around();
        }
        let arriving = self
            .units
            .iter()
            .flat_map(|unit| unit.dispatches().arriving(now));
        let news = arriving.filter(|report| self.is_news(report));
        let mut alerts: Vec<Alert> = news.map(|_| Alert::ReportArrived).collect();
        self.ending = self.ends();
        if let Some(ending) = self.ending {
            let men: usize = self.units.iter().map(Unit::men).sum();
            let losses = self.losses() as f32 / men as f32;
            let verdict = self
                .relations
                .judge_general(ending, losses, &mut self.random);
            self.verdict = Some(verdict);
            alerts.push(Alert::BattleOver);
        }
        alerts
    }

    /// Whether a Report that arrives now has to interrupt the Branch General. A company that will do
    /// as it was told doesn't, and neither do enemies who have just been reported.
    fn is_news(&self, report: &Report) -> bool {
        match report.read.claim {
            Claim::Received(Answer::Obey) | Claim::AllQuiet => false,
            Claim::Spotted(sighting) => {
                let reports = self.units.iter().flat_map(|it| it.dispatches().reports());
                let mut earlier = reports.filter(|earlier| {
                    earlier.has_arrived(self.steps - 1)
                        && self.steps < earlier.arrives_at + REPORTED_WITHIN
                });
                !earlier.any(|earlier| match earlier.read.claim {
                    Claim::Spotted(before) => is_known(sighting, before),
                    _ => false,
                })
            }
            _ => true,
        }
    }

    fn telephones(&self) -> Vec<bool> {
        self.cut_wires.iter().map(Option::is_none).collect()
    }

    /// Has a company write a Report.
    fn report(&mut self, unit: usize, claim: Claim) {
        let lines = Lines {
            now: self.steps,
            telephones: &self.telephones(),
        };
        self.units[unit].report(claim, lines, &mut self.random);
    }

    fn move_everyone(&mut self) {
        let now = self.steps;
        let seconds = UnitBattle::SECONDS as f32;
        for index in 0..self.units.len() {
            if self.units[index].may_withdraw(now) {
                self.report(index, Claim::Withdrawing);
            }
            for platoon in &mut self.units[index].platoons {
                if platoon.men > 0 && !platoon.is_fighting() {
                    platoon.moves(seconds);
                }
            }
            if self.units[index].takes_up_positions() {
                self.report(index, Claim::InPosition);
            }
        }
        for index in 0..self.soviets.len() {
            let group = &self.soviets[index];
            if !group.is_there() || group.fights {
                continue;
            }
            let prey = group.attacks().then(|| self.nearest_finns(index)).flatten();
            let group = &mut self.soviets[index];
            match prey {
                Some(prey) => group.close_in(prey, seconds),
                None => group.go_on(now, seconds, &mut self.random),
            }
        }
    }

    /// Finns whom this group can go for.
    fn nearest_finns(&self, group: usize) -> Option<Point> {
        let from = self.soviets[group].at;
        let near = self.units.iter().flat_map(|unit| {
            let within = if unit.stance == Stance::Withdrawing {
                CATCHES_WITHIN
            } else {
                FIGHTS_WITHIN
            };
            let free = unit
                .platoons
                .iter()
                .filter(|platoon| platoon.men > 0 && !platoon.is_fighting());
            free.map(|platoon| platoon.at)
                .filter(move |at| at.distance(from) <= within)
        });
        near.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    fn begin_fights(&mut self) {
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let company = &self.units[unit];
                let platoon = &company.platoons[index];
                if platoon.men == 0 || platoon.is_fighting() {
                    continue;
                }
                let from = platoon.at;
                let near = |group: &Group| from.distance(group.at);
                let free = (0..self.soviets.len()).filter(|index| {
                    let group = &self.soviets[*index];
                    group.is_there() && !group.fights
                });
                let nearest = |within: f32, wanted: fn(&Group) -> bool| {
                    free.clone()
                        .filter(|index| wanted(&self.soviets[*index]))
                        .filter(|index| near(&self.soviets[*index]) <= within)
                        .min_by(|a, b| near(&self.soviets[*a]).total_cmp(&near(&self.soviets[*b])))
                };
                let attacker = nearest(FURTHEST_SHOT, Group::attacks);
                let goes_at_them = company.stance == Stance::Attacking;
                if let Some(attacker) = attacker {
                    self.defend(unit, index, attacker);
                } else if goes_at_them && let Some(target) = nearest(FIGHTS_WITHIN, |_| true) {
                    let group = &mut self.soviets[target];
                    group.fights = true;
                    let (men, tanks, at) = (group.men, group.tanks, group.at);
                    self.units[unit].platoons[index].attacks(target, men, tanks, at);
                }
            }
        }
    }

    /// This platoon is attacked where it is.
    fn defend(&mut self, unit: usize, index: usize, attacker: usize) {
        let group = &mut self.soviets[attacker];
        group.fights = true;
        let barrage = std::mem::take(&mut group.has_a_barrage);
        let soviets = (group.men, group.tanks);
        let bunkers = self.bunkers_for(&self.units[unit].platoons[index]);
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        let before = platoon.men;
        platoon.is_attacked_by(attacker, soviets, bunkers, barrage, &mut self.random);
        let fallen = before - platoon.men;
        company.loses(fallen, &mut self.random);
        if company.stance == Stance::Withdrawing {
            company.platoons[index].breaks_off(self.steps);
        }
        let Some(telephone) = company.telephone() else {
            return;
        };
        let holds = self.cut_wires[telephone].is_none();
        if barrage && holds && self.random.chance(WIRE_CUT) {
            self.cut_wires[telephone] = Some(0);
            let company = &mut self.units[unit];
            company.wire_is_cut(self.steps);
            if !company.has_engineers {
                self.report(unit, Claim::NeedEngineers);
            }
        }
    }

    /// The bunkers around this platoon that still stand and that no other platoon is fighting from.
    fn bunkers_for(&self, platoon: &Platoon) -> usize {
        if !platoon.is_entrenched() {
            return 0;
        }
        let near = |at: Point| at.distance(platoon.at) < PART_OF_A_TRENCH;
        let lost = self.lost_bunkers.iter().filter(|(at, _)| near(*at));
        let others = self.units.iter().flat_map(Unit::platoons);
        let used = others.filter(|other| near(other.at)).map(|other| {
            let fight = other.fight.as_ref();
            fight.map_or(0, Fight::bunkers)
        });
        BUNKERS.saturating_sub(lost.map(|(_, lost)| lost).sum::<usize>() + used.sum::<usize>())
    }

    /// One piece of every fight.
    fn fight(&mut self) {
        let now = self.steps;
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let platoon = &mut self.units[unit].platoons[index];
                let before = platoon.men;
                let Some(fight) = &platoon.fight else {
                    continue;
                };
                let group = fight.group;
                let bunkers = fight.bunkers();
                let outcome = platoon.fights_on(now, &mut self.random);
                let fight = platoon.fight.as_ref().expect("it was fighting");
                let (men, tanks) = fight.soviets_left();
                let fallen = before - platoon.men;
                let destroyed = bunkers - fight.bunkers();
                if destroyed > 0 {
                    self.lost_bunkers.push((platoon.at, destroyed));
                }
                (self.soviets[group].men, self.soviets[group].tanks) = (men, tanks);
                self.units[unit].loses(fallen, &mut self.random);
                if let Some(outcome) = outcome {
                    self.end_fight(unit, index, group, outcome);
                }
            }
        }
    }

    fn end_fight(&mut self, unit: usize, index: usize, group: usize, outcome: Outcome) {
        let group = &mut self.soviets[group];
        group.fights = false;
        if outcome == Outcome::Won {
            group.retreats();
        }
        let company = &mut self.units[unit];
        let is_attacking = company.stance == Stance::Attacking;
        let is_withdrawing = company.stance == Stance::Withdrawing;
        let platoon = &mut company.platoons[index];
        platoon.fight = None;
        let is_beaten_back = outcome == Outcome::LetGo && is_attacking;
        if outcome == Outcome::Overrun || is_beaten_back {
            let back = Point {
                north: platoon.at.north + RUNS,
                ..platoon.at
            };
            platoon.sets_out(back.within_the_map());
        }
        if outcome == Outcome::Overrun {
            self.report(unit, Claim::BrokenThrough);
        } else if is_beaten_back {
            self.report(unit, Claim::AttackFailed);
        } else if !is_withdrawing && !company.is_fighting() {
            let claim = company.claim_after_an_attack();
            self.report(unit, claim);
        }
    }

    fn fire_the_guns(&mut self) {
        let now = self.steps;
        let ended = |mission: &Mission| now >= mission.begins_at + Mission::LASTS;
        self.guns.missions.retain(|mission| !ended(mission));
        let firing = self.guns.missions.iter();
        let Some(mission) = firing.copied().find(|mission| mission.is_firing(now)) else {
            return;
        };
        let shells = Mission::SHELLS as f32 * UnitBattle::PIECE as f32 / Mission::LASTS as f32;
        let reach = Mission::REACH as f32;
        let area = std::f32::consts::PI * reach.powi(2);
        let middle = Point::from(mission.at);
        let chance = Cover::None.hit_by(shells, area);
        for unit in &mut self.units {
            let mut fallen = 0;
            for platoon in &mut unit.platoons {
                if platoon.men > 0 && platoon.at.distance(middle) <= reach {
                    fallen += platoon.is_shelled(shells, area, &mut self.random);
                }
                let enemies = platoon.fight.as_ref().map(|fight| fight.group);
                if enemies.is_some_and(|it| self.soviets[it].at.distance(middle) <= reach) {
                    platoon.shell_its_enemies(chance, &mut self.random);
                }
            }
            unit.loses(fallen, &mut self.random);
            self.guns.finns_hit += fallen;
        }
        for group in &mut self.soviets {
            if !group.fights && group.at.distance(middle) <= reach {
                group.men -= hits(group.men as f32, chance, &mut self.random);
                if !group.is_retreating() && (group.is_spent() || self.random.chance(SCATTERS)) {
                    group.retreats();
                }
            }
        }
    }

    /// Engineers work on the wire of the company they are with.
    fn mend_wires(&mut self) {
        for index in 0..self.units.len() {
            let unit = &self.units[index];
            let telephone = unit.telephone().filter(|_| unit.has_engineers);
            let Some(telephone) = telephone else {
                continue;
            };
            if let Some(worked) = &mut self.cut_wires[telephone] {
                *worked += UnitBattle::PIECE;
                if *worked >= REPAIR_TAKES {
                    self.cut_wires[telephone] = None;
                }
            }
        }
    }

    /// Every company writes about the enemies it sees, or that nothing has happened.
    fn look_around(&mut self) {
        let now = self.steps;
        for unit in 0..self.units.len() {
            for seen in self.seen_by(unit) {
                let known = &mut self.spotted[unit];
                known.retain(|(_, at)| now < at + WROTE_WITHIN);
                if known.iter().any(|(before, _)| is_known(seen, *before)) {
                    continue;
                }
                known.push((seen, now));
                let estimate = self.estimate(seen);
                self.report(unit, Claim::Spotted(estimate));
            }
            let lines = Lines {
                now,
                telephones: &self.telephones(),
            };
            self.units[unit].writes_regularly(lines, &mut self.random);
        }
    }

    /// The bodies of enemies that this company really sees.
    fn seen_by(&self, unit: usize) -> Vec<Sighting> {
        let mut bodies: Vec<Sighting> = Vec::new();
        let watching = |group: &&Group| {
            let platoons = self.units[unit].platoons.iter();
            let mut standing = platoons.filter(|platoon| platoon.men > 0);
            group.is_there() && standing.any(|platoon| sees(platoon.at, group))
        };
        for group in self.soviets.iter().filter(watching) {
            let near = |body: &&mut Sighting| Point::from(body.at).distance(group.at) <= TOGETHER;
            if let Some(body) = bodies.iter_mut().find(near) {
                body.men += group.men;
                body.tanks += group.tanks;
            } else {
                bodies.push(Sighting {
                    at: group.place(),
                    men: group.men,
                    tanks: group.tanks,
                });
            }
        }
        bodies.retain(|body| body.men >= WORTH_WRITING || body.tanks > 0);
        bodies
    }

    /// Nobody counts exactly from far away.
    fn estimate(&mut self, seen: Sighting) -> Sighting {
        const OFF_BY: f32 = 100.0;
        let men = seen.men as f32 * self.random.between(0.6, 1.5);
        let mut off = |metres: i32| metres as f32 + self.random.between(-OFF_BY, OFF_BY);
        let at = Point {
            east: off(seen.at.east),
            north: off(seen.at.north),
        };
        Sighting {
            at: at.within_the_map().into(),
            men: ((men / 10.0).round() as usize * 10).max(10),
            ..seen
        }
    }

    fn ends(&self) -> Option<Ending> {
        if self.units.iter().all(|unit| unit.standing() == 0) {
            return Some(Ending::Overrun);
        }
        if self.steps < DARK {
            return None;
        }
        let lost = [Terrain::SUMMA_VILLAGE, Terrain::LAHDE]
            .into_iter()
            .any(|place| self.is_taken(place));
        Some(if lost { Ending::Overrun } else { Ending::Held })
    }

    /// Whether the Soviets really hold this place.
    pub fn is_taken(&self, place: Place) -> bool {
        let near = |at: Point| at.distance(place.into()) <= HOLDS_WITHIN;
        let mut platoons = self.units.iter().flat_map(Unit::platoons);
        let mut groups = self.soviets.iter();
        groups.any(|group| group.men > 0 && !group.is_retreating() && near(group.at))
            && !platoons.any(|platoon| platoon.men > 0 && near(platoon.at))
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        self.unix_time_at(self.steps)
    }

    /// Local time after this many steps of this day.
    pub fn unix_time_at(&self, steps: u64) -> i64 {
        unix_time(self.relations.day, steps)
    }

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The truth about the enemy, which the Branch General sees only once the day is over.
    pub fn soviets(&self) -> &[Group] {
        &self.soviets
    }

    /// The enemies on the map: what arrived Reports of the last hour say, with when they were
    /// written. A newer sighting takes the place of older ones close by.
    pub fn known_enemies(&self) -> Vec<(Sighting, u64)> {
        let reports = self.units.iter().flat_map(|it| it.dispatches().reports());
        let mut seen: Vec<(Sighting, u64)> = reports
            .filter(|report| report.has_arrived(self.steps))
            .filter(|report| self.steps < report.written_at + ON_THE_MAP_FOR)
            .filter_map(|report| match report.read.claim {
                Claim::Spotted(sighting) => Some((sighting, report.written_at)),
                _ => None,
            })
            .collect();
        seen.sort_by_key(|(_, written_at)| std::cmp::Reverse(*written_at));
        let mut known: Vec<(Sighting, u64)> = Vec::new();
        for (sighting, written_at) in seen {
            let near = |(newer, _): &(Sighting, u64)| {
                Point::from(newer.at).distance(sighting.at.into()) <= SAME_ENEMIES
            };
            if !known.iter().any(near) {
                known.push((sighting, written_at));
            }
        }
        known
    }

    pub fn guns(&self) -> &Guns {
        &self.guns
    }

    /// Finns who fell to the sector's own guns.
    pub fn hit_by_our_guns(&self) -> usize {
        self.guns.finns_hit
    }

    pub fn relations(&self) -> &Relations {
        &self.relations
    }

    pub fn verdict(&self) -> Option<Verdict> {
        self.verdict
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    pub fn losses(&self) -> usize {
        self.units.iter().map(Unit::losses).sum()
    }

    /// What would carry a message to or from this company right now.
    pub fn carrier(&self, unit: usize) -> Carrier {
        self.units[unit].carrier(Lines {
            now: self.steps,
            telephones: &self.telephones(),
        })
    }

    /// Whether the runner with this Order should have been back by now.
    pub fn presumed_lost(&self, unit: usize, order: &Order) -> bool {
        self.units[unit].presumed_lost(order, self.steps)
    }
}

/// Whether these are the same enemies as before, as far as anyone can tell.
fn is_known(seen: Sighting, before: Sighting) -> bool {
    Point::from(seen.at).distance(before.at.into()) <= SAME_ENEMIES
        && seen.men < before.men * MANY_MORE
}

/// Whether someone here can see this group.
fn sees(from: Point, group: &Group) -> bool {
    let far = Terrain::summa().ground(group.at).seen_from();
    let far = if Terrain::is_on_a_hill(from) {
        far * FROM_A_HILL
    } else {
        far
    };
    let distance = from.distance(group.at);
    distance <= far || (group.tanks > 0 && distance <= TANKS_HEARD)
}
