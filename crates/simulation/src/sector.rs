use serde::{Deserialize, Serialize};

use crate::army::Army;
use crate::battle::FURTHEST_SHOT;
use crate::day::{DAY, HOUR, is_dark, unix_time};
use crate::morale::{Morale, Runs};
use crate::platoon::{Fight, Outcome, Platoon};
use crate::points::{Holders, TAKEN_WITHIN};
use crate::soviets::Group;
use crate::terrain::Point;
use crate::unit::{Lines, PLATOONS, Stance};
use crate::war::steps_in;
use crate::{
    Alert, Answer, Battle, Carrier, Claim, Cover, Ending, Officer, Order, Place, Punishment,
    Relations, Report, SeededRandom, Side, Sighting, StrategicPoint, Task, Terrain, Unit,
    UnitBattle, Verdict,
};

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

/// Where the companies start: four in the main line and two behind it.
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
/// How much of that is left in the dark.
const IN_THE_DARK: f32 = 0.4;
/// Tanks are heard from this far away, day and night.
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
const REPAIR_TAKES: u64 = steps_in(5 * 60);
/// How long engineers need for a destroyed bunker. They work on it only in the dark.
const REBUILD_TAKES: u64 = 3 * HOUR;
/// Chance that new men come at midnight, and how many, if the Finns hold as much as on the first
/// day.
const MEN_COME: f32 = 0.75;
const MEN_A_NIGHT: std::ops::RangeInclusive<u64> = 45..=90;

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
    /// What is left.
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
    /// What arrives each midnight if the Finns hold as much as on the first day.
    pub const SHELLS_A_DAY: usize = 1_200;

    pub fn shells(&self) -> usize {
        self.shells
    }

    /// Everything they fire on now or later.
    pub fn missions(&self) -> &[Mission] {
        &self.missions
    }
}

/// A battle as the Branch General commands it: six companies on the ground around Summa and Lähde, and
/// the Soviets who come at them. It lasts until one side wins, and stops at every midnight until it
/// is told to go on. It moves forward only in fixed steps, like a `War`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sector {
    /// Since the first midnight.
    steps: u64,
    random: SeededRandom,
    units: Vec<Unit>,
    army: Army,
    guns: Guns,
    holders: Holders,
    /// Who held what at the last midnight, which is all that Headquarters knows of it.
    known_holders: Holders,
    /// For each telephone, how long engineers have worked on its wire since it was cut.
    cut_wires: Vec<Option<u64>>,
    /// Bunkers that were destroyed, by where the platoon stood that had them.
    lost_bunkers: Vec<(Point, usize)>,
    /// What each company has written about, and when.
    spotted: Vec<Vec<(Sighting, u64)>>,
    morning: Morning,
    arrived: Option<Arrivals>,
    relations: Relations,
    verdict: Option<Verdict>,
    ending: Option<Ending>,
    winner: Option<Side>,
    /// Nothing happens before this step.
    quiet_until: u64,
}

/// How a day began.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Morning {
    standing: usize,
    losses: usize,
    soviet_losses: usize,
    tanks_destroyed: usize,
    majors: usize,
    hit_by_our_guns: usize,
}

/// What reached the Finns at the last midnight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arrivals {
    pub shells: usize,
    pub men: usize,
}

impl Sector {
    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let relations = Relations::new(random.next_u64());
        Self::with(random, relations)
    }

    /// A battle that starts with these Relations.
    pub fn on(seed: u64, relations: Relations) -> Self {
        Self::with(SeededRandom::new(seed), relations)
    }

    fn with(mut random: SeededRandom, relations: Relations) -> Self {
        let units: Vec<Unit> = STARTS
            .into_iter()
            .map(|start| {
                let officer = Officer::any(&mut random);
                Unit::new(start, officer, &relations, &mut random)
            })
            .collect();
        let holders = Holders::at_first();
        Self {
            steps: 0,
            army: Army::new(&mut random),
            random,
            spotted: vec![Vec::new(); units.len()],
            morning: Morning {
                standing: units.iter().map(Unit::standing).sum(),
                losses: 0,
                soviet_losses: 0,
                tanks_destroyed: 0,
                majors: holders.majors_of(Side::Finns),
                hit_by_our_guns: 0,
            },
            units,
            guns: Guns {
                shells: Guns::SHELLS_A_DAY,
                missions: Vec::new(),
                finns_hit: 0,
            },
            holders,
            known_holders: holders,
            lost_bunkers: Vec::new(),
            cut_wires: vec![None; Terrain::TELEPHONES.len()],
            arrived: None,
            relations,
            verdict: None,
            ending: None,
            winner: None,
            quiet_until: 0,
        }
    }

    /// Goes on with the same battle at midnight. A player who was removed carries on as a
    /// Replacement. Returns whether it did, which it doesn't before the day is over or once a side
    /// has won.
    pub fn next_day(&mut self) -> bool {
        let Some(verdict) = self.verdict.filter(|_| self.winner.is_none()) else {
            return false;
        };
        self.relations = self.relations.after(verdict);
        if verdict.punishment >= Some(Punishment::Removal) {
            self.relations = self.relations.of_a_replacement();
        }
        (self.verdict, self.ending) = (None, None);
        for unit in &mut self.units {
            unit.new_day(self.steps, &self.relations, &mut self.random);
        }
        self.receive_supplies();
        self.army
            .new_day(self.steps, &self.holders, &mut self.random);
        self.morning = Morning {
            standing: self.standing(),
            losses: self.losses(),
            soviet_losses: self.army.losses(),
            tanks_destroyed: self.army.tanks_destroyed(),
            majors: self.holders.majors_of(Side::Finns),
            hit_by_our_guns: self.guns.finns_hit,
        };
        true
    }

    /// Shells come every midnight, and men on some. Out of favour, the men go to others.
    fn receive_supplies(&mut self) {
        let supply = self.holders.supply(Side::Finns);
        let shells = (Guns::SHELLS_A_DAY as f32 * supply) as usize;
        self.guns.shells += shells;
        let mut men = 0;
        if self.relations.has_a_reserve() && self.random.chance(MEN_COME) {
            let sent = (self.random.pick(MEN_A_NIGHT) as f32 * supply) as usize;
            men = (0..sent).take_while(|_| self.man_joins()).count();
        }
        if men > 0 {
            for unit in &mut self.units {
                unit.gets_a_radio(self.steps, &mut self.random);
            }
        }
        self.arrived = Some(Arrivals { shells, men });
    }

    fn usual_morale(&self) -> Morale {
        Morale::usual(self.relations.trust, self.supply())
    }

    /// How much of the Finns' supply gets through, with 1 as usual.
    pub fn supply(&self) -> f32 {
        self.holders.supply(Side::Finns)
    }

    /// Sends one man to whoever needs him most. Returns whether anyone does.
    fn man_joins(&mut self) -> bool {
        let needy = (0..self.units.len()).filter_map(|unit| {
            let platoon = self.units[unit].weakest_platoon()?;
            Some((unit, platoon))
        });
        let men = |(unit, platoon): &(usize, usize)| self.units[*unit].platoons[*platoon].men;
        let Some((unit, platoon)) = needy.min_by_key(men) else {
            return false;
        };
        let usual = self.usual_morale();
        self.units[unit].man_joins(platoon, usual);
        true
    }

    pub fn command(&mut self, command: SectorCommand) {
        self.quiet_until = 0;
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
        if now < self.quiet_until {
            return Vec::new();
        }
        let lines = Lines {
            now,
            cut_wires: &self.cut_wires,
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
            self.rebuild_bunkers();
        }
        if now.is_multiple_of(LOOKS_EVERY) {
            self.look_around();
            self.take_points();
            let (usual, fear) = (self.usual_morale(), self.relations.fear);
            self.army.rests(LOOKS_EVERY, &self.holders);
            for unit in &mut self.units {
                unit.rests(LOOKS_EVERY, usual, fear);
            }
        }
        let arriving = self
            .units
            .iter()
            .flat_map(|unit| unit.dispatches().arriving(now));
        let news = arriving.filter(|report| self.is_news(report));
        let mut alerts: Vec<Alert> = news.map(|_| Alert::ReportArrived).collect();
        if now.is_multiple_of(UnitBattle::PIECE) {
            self.winner = self.wins();
        }
        if self.winner.is_some() || now.is_multiple_of(DAY) {
            let ending = self.ends();
            self.ending = Some(ending);
            self.known_holders = self.holders;
            let lost_today = self.losses() - self.morning.losses;
            let losses = lost_today as f32 / self.morning.standing as f32;
            let verdict = self
                .relations
                .judge_general(ending, losses, &mut self.random);
            self.verdict = Some(verdict);
            alerts.push(Alert::BattleOver);
        }
        self.quiet_until = self.next_event();
        alerts
    }

    /// The next step in which anything can happen, unless someone is told something before.
    fn next_event(&self) -> u64 {
        let next_piece = (self.steps / UnitBattle::PIECE + 1) * UnitBattle::PIECE;
        let events = self.units.iter().map(|unit| unit.next_event(self.steps));
        events.fold(next_piece, u64::min)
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

    /// Has a company write a Report.
    fn report(&mut self, unit: usize, claim: Claim) {
        let lines = Lines {
            now: self.steps,
            cut_wires: &self.cut_wires,
        };
        self.units[unit].report(claim, lines, &mut self.random);
    }

    fn move_everyone(&mut self) {
        let seconds = UnitBattle::SECONDS as f32;
        self.move_the_finns(seconds);
        self.move_the_soviets(seconds);
    }

    fn move_the_finns(&mut self, seconds: f32) {
        for index in 0..self.units.len() {
            if self.units[index].may_withdraw(self.steps) {
                self.report(index, Claim::Withdrawing);
            }
            for platoon in &mut self.units[index].platoons {
                if platoon.is_on_the_way() {
                    platoon.moves(seconds * self.holders.haste(Side::Finns, platoon.at));
                }
            }
            if self.units[index].takes_up_positions() {
                self.report(index, Claim::InPosition);
            }
        }
    }

    fn move_the_soviets(&mut self, seconds: f32) {
        for index in 0..self.army.groups.len() {
            let group = &self.army.groups[index];
            if !group.is_there() || group.fights {
                continue;
            }
            let prey = group.attacks().then(|| self.nearest_finns(index)).flatten();
            let group = &mut self.army.groups[index];
            let seconds = seconds * self.holders.haste(Side::Soviets, group.at);
            match prey {
                Some(prey) => group.close_in(prey, seconds),
                None => group.go_on(self.steps, seconds, &mut self.random),
            }
        }
    }

    /// Finns whom this group can go for.
    fn nearest_finns(&self, group: usize) -> Option<Point> {
        let from = self.army.groups[group].at;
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
                let free = (0..self.army.groups.len()).filter(|index| {
                    let group = &self.army.groups[*index];
                    group.is_there() && !group.fights
                });
                let nearest = |within: f32, wanted: fn(&Group) -> bool| {
                    free.clone()
                        .filter(|index| wanted(&self.army.groups[*index]))
                        .filter(|index| near(&self.army.groups[*index]) <= within)
                        .min_by(|a, b| {
                            near(&self.army.groups[*a]).total_cmp(&near(&self.army.groups[*b]))
                        })
                };
                let attacker = nearest(FURTHEST_SHOT, Group::attacks);
                let may_attack = !platoon.is_beaten && !platoon.flees && !platoon.by_hand;
                let goes_at_them = company.stance == Stance::Attacking && may_attack;
                if let Some(attacker) = attacker {
                    self.defend(unit, index, attacker);
                } else if goes_at_them && let Some(target) = nearest(FIGHTS_WITHIN, |_| true) {
                    let group = &mut self.army.groups[target];
                    group.fights = true;
                    let (men, tanks, at) = (group.men, group.tanks, group.at);
                    self.units[unit].platoons[index].attacks(target, men, tanks, at);
                }
            }
        }
    }

    /// This platoon is attacked where it is.
    fn defend(&mut self, unit: usize, index: usize, attacker: usize) {
        let group = &mut self.army.groups[attacker];
        group.fights = true;
        let barrage = std::mem::take(&mut group.has_a_barrage);
        let by_hand = self.units[unit].platoons[index].by_hand;
        let soviets = (group.men, group.tanks);
        let bunkers = self.bunkers_for(&self.units[unit].platoons[index]);
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        let before = platoon.men;
        platoon.is_attacked_by(attacker, soviets, bunkers, barrage, &mut self.random);
        let fallen = before - platoon.men;
        platoon.morale.loses(fallen, before);
        company.loses(fallen, &mut self.random);
        if company.stance == Stance::Withdrawing {
            company.platoons[index].breaks_off(self.steps);
        }
        // The player's platoon has a wire of its own.
        let Some(telephone) = company.telephone().filter(|_| !by_hand) else {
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
                self.army.groups[group].has_left(men, tanks);
                platoon.morale.loses(fallen, before);
                let runs = if platoon.by_hand {
                    None
                } else {
                    platoon.morale.breaks(self.relations.fear, &mut self.random)
                };
                if let Some(Runs::Men(men)) = runs {
                    platoon.men_run(men);
                }
                let is_empty = platoon.men == 0 && before > fallen;
                self.units[unit].loses(fallen, &mut self.random);
                if let Some(outcome) = outcome {
                    self.end_fight(unit, index, group, outcome);
                } else if runs == Some(Runs::Everyone) || is_empty {
                    self.army.groups[group].fights = false;
                    self.platoon_flees(unit, index);
                }
            }
        }
    }

    fn end_fight(&mut self, unit: usize, index: usize, group: usize, outcome: Outcome) {
        self.quiet_until = 0;
        let group = &mut self.army.groups[group];
        group.fights = false;
        match outcome {
            Outcome::Won => {
                group.morale.is_overrun();
                group.retreats();
            }
            Outcome::Overrun | Outcome::LetGo => group.morale.wins(),
        }
        let company = &mut self.units[unit];
        let is_attacking = company.stance == Stance::Attacking;
        let is_withdrawing = company.stance == Stance::Withdrawing;
        let platoon = &mut company.platoons[index];
        platoon.fight = None;
        match outcome {
            Outcome::Won => platoon.morale.wins(),
            Outcome::Overrun => platoon.morale.is_overrun(),
            Outcome::LetGo => {}
        }
        let is_beaten_back = outcome == Outcome::LetGo && is_attacking;
        if outcome == Outcome::Overrun || is_beaten_back {
            platoon.runs(RUNS);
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

    /// A platoon runs, which frightens the others in its company. Once most of them have run, the
    /// whole company does.
    fn platoon_flees(&mut self, unit: usize, index: usize) {
        let company = &mut self.units[unit];
        company.platoons[index].flees = true;
        company.platoons[index].runs(RUNS);
        for platoon in &mut company.platoons {
            platoon.morale.sees_others_run();
        }
        if company.breaks() {
            for platoon in &mut company.platoons {
                if platoon.men == 0 || platoon.flees || platoon.by_hand {
                    continue;
                }
                if let Some(fight) = &platoon.fight {
                    self.army.groups[fight.group].fights = false;
                }
                platoon.flees = true;
                platoon.runs(RUNS);
            }
        }
        self.report(unit, Claim::MenRan);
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
        let within = |at: Point| at.distance(middle) <= reach;
        for unit in &mut self.units {
            let mut fallen = 0;
            for platoon in &mut unit.platoons {
                if platoon.men > 0 && !platoon.by_hand && within(platoon.at) {
                    let before = platoon.men;
                    let killed = platoon.is_shelled(shells, area, &mut self.random);
                    platoon.morale.loses(killed, before);
                    platoon.morale.is_shelled();
                    fallen += killed;
                }
                let enemies = platoon.fight.as_ref().map(|fight| fight.group);
                if enemies.is_some_and(|it| within(self.army.groups[it].at)) {
                    platoon.shell_its_enemies(chance, &mut self.random);
                }
            }
            unit.loses(fallen, &mut self.random);
            self.guns.finns_hit += fallen;
        }
        for group in &mut self.army.groups {
            if !group.fights && within(group.at) {
                group.is_shelled(chance, &mut self.random);
            }
        }
    }

    /// Engineers work in the dark on a bunker of the company they are with.
    fn rebuild_bunkers(&mut self) {
        if !is_dark(self.steps) {
            return;
        }
        for unit in &mut self.units {
            if !unit.has_engineers || unit.is_fighting() {
                continue;
            }
            let near = |at: Point| {
                let mut platoons = unit.platoons.iter().filter(|platoon| platoon.men > 0);
                platoons.any(|it| it.is_entrenched() && it.at.distance(at) < PART_OF_A_TRENCH)
            };
            let Some(index) = self.lost_bunkers.iter().position(|(at, _)| near(*at)) else {
                continue;
            };
            unit.worked_on_a_bunker += UnitBattle::PIECE;
            if unit.worked_on_a_bunker >= REBUILD_TAKES {
                unit.worked_on_a_bunker = 0;
                self.lost_bunkers[index].1 -= 1;
                self.lost_bunkers.retain(|(_, lost)| *lost > 0);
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

    /// Whoever takes a point is glad of it.
    fn take_points(&mut self) {
        let before = self.holders;
        let (units, groups) = (&self.units, &self.army.groups);
        self.holders.change(|side, at, within| match side {
            Side::Finns => {
                let mut platoons = units.iter().flat_map(Unit::platoons);
                platoons.any(|platoon| platoon.men > 0 && platoon.at.distance(at) <= within)
            }
            Side::Soviets => groups.iter().any(|group| {
                group.men > 0 && !group.is_retreating() && group.at.distance(at) <= within
            }),
        });
        for (point, holder) in self.holders.taken_since(&before) {
            let near = |at: Point| at.distance(point.place.into()) <= TAKEN_WITHIN;
            match holder {
                Side::Finns => {
                    let platoons = self.units.iter_mut().flat_map(|unit| &mut unit.platoons);
                    for platoon in platoons.filter(|platoon| near(platoon.at)) {
                        platoon.morale.takes_a_point(point.is_major);
                    }
                }
                Side::Soviets => {
                    for group in self.army.groups.iter_mut().filter(|group| near(group.at)) {
                        group.morale.takes_a_point(point.is_major);
                    }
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
                cut_wires: &self.cut_wires,
            };
            self.units[unit].writes_regularly(lines, &mut self.random);
        }
    }

    /// The bodies of enemies that this company really sees.
    fn seen_by(&self, unit: usize) -> Vec<Sighting> {
        let mut bodies: Vec<Sighting> = Vec::new();
        let dark = is_dark(self.steps);
        let watching = |group: &&Group| {
            let platoons = self.units[unit].platoons.iter();
            let mut standing = platoons.filter(|platoon| platoon.men > 0);
            group.is_there() && standing.any(|platoon| sees(platoon.at, group, dark))
        };
        for group in self.army.groups.iter().filter(watching) {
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

    /// A side wins once the other has nobody left, or none of the major points that were its own.
    fn wins(&self) -> Option<Side> {
        // Finns who ran can still come back.
        let has_finns = self.units.iter().any(|unit| unit.everyone() > 0);
        if !has_finns || self.holders.has_lost_everything(Side::Finns) {
            Some(Side::Soviets)
        } else if self.army.standing() == 0 || self.holders.has_lost_everything(Side::Soviets) {
            Some(Side::Finns)
        } else {
            None
        }
    }

    /// How the day went: whether it cost the Finns a major point.
    fn ends(&self) -> Ending {
        let fewer = self.holders.majors_of(Side::Finns) < self.morning.majors;
        if fewer || self.winner == Some(Side::Soviets) {
            Ending::Overrun
        } else {
            Ending::Held
        }
    }

    /// Who really holds each Strategic Point.
    pub fn holders(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.holders.each()
    }

    /// Who held each Strategic Point at the last midnight.
    pub fn known_holders(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.known_holders.each()
    }

    /// Who has won the battle, once it is over.
    pub fn winner(&self) -> Option<Side> {
        self.winner
    }

    /// What reached the Finns at the last midnight, or nothing on the first day.
    pub fn arrived(&self) -> Option<Arrivals> {
        self.arrived
    }

    /// The platoon that the player leads.
    pub(crate) fn platoon(&self, (unit, index): (usize, usize)) -> &Platoon {
        &self.units[unit].platoons[index]
    }

    /// The men, the tanks and whether shells fall first, if the player's platoon is attacked.
    pub(crate) fn new_attack(&self, platoon: (usize, usize)) -> Option<(usize, usize, bool)> {
        let fight = self.platoon(platoon).fight.as_ref()?;
        let barrage = fight.begins_by_hand()?;
        let (men, tanks) = fight.soviets_left();
        Some((men, tanks, barrage))
    }

    /// Whether it is midnight, or a side has won.
    pub fn is_day_over(&self) -> bool {
        self.ending.is_some()
    }

    /// The company's commander leads this platoon again.
    pub(crate) fn let_go(&mut self, (unit, index): (usize, usize)) {
        self.units[unit].platoons[index].by_hand = false;
    }

    /// The platoon with the most men.
    pub(crate) fn strongest_platoon(&self) -> (usize, usize) {
        let all = (0..self.units.len()).flat_map(|unit| (0..PLATOONS).map(move |it| (unit, it)));
        all.max_by_key(|platoon| self.platoon(*platoon).everyone())
            .expect("there are companies")
    }

    /// The player takes over this platoon, here.
    pub(crate) fn take_by_hand(&mut self, (unit, index): (usize, usize), at: Point) {
        let platoon = &mut self.units[unit].platoons[index];
        if let Some(fight) = platoon.fight.take() {
            self.army.groups[fight.group].fights = false;
        }
        let men = platoon.everyone();
        *platoon = Platoon {
            by_hand: true,
            ..Platoon::new(men, at, platoon.morale)
        };
    }

    /// What has become of the player's platoon and of whoever attacks it.
    pub(crate) fn goes_by_hand(
        &mut self,
        (unit, index): (usize, usize),
        battle: &Battle,
        soviets: Option<(usize, usize)>,
    ) {
        let platoon = &mut self.units[unit].platoons[index];
        platoon.men = battle.alive();
        if let Some(morale) = battle.morale() {
            platoon.morale = morale;
        }
        if let (Some(fight), Some(left)) = (&mut platoon.fight, soviets) {
            fight.goes_by_hand(left);
        }
    }

    /// The player's platoon has beaten whoever attacked it.
    pub(crate) fn wins_by_hand(&mut self, (unit, index): (usize, usize)) {
        if let Some(fight) = &self.units[unit].platoons[index].fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            self.end_fight(unit, index, group, Outcome::Won);
        }
    }

    /// The player's platoon has lost its line, and those who are left go on without them.
    pub(crate) fn loses_by_hand(&mut self, (unit, index): (usize, usize)) {
        let platoon = &mut self.units[unit].platoons[index];
        platoon.by_hand = false;
        if let Some(fight) = &platoon.fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            self.end_fight(unit, index, group, Outcome::Overrun);
        } else {
            platoon.runs(RUNS);
        }
    }

    /// A squad has joined the player's platoon.
    pub(crate) fn reserve_joins(&mut self, (unit, _): (usize, usize), men: usize) {
        self.units[unit].men_join(men);
    }

    /// Whether Soviets are this close to a place, in metres.
    pub(crate) fn soviets_within(&self, metres: f32, of: Point) -> bool {
        let mut groups = self.army.groups.iter();
        groups.any(|group| group.is_there() && group.at.distance(of) <= metres)
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        self.unix_time_at(self.steps)
    }

    /// Local time after this many steps.
    pub fn unix_time_at(&self, steps: u64) -> i64 {
        unix_time(steps)
    }

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The truth about the enemy, which the Branch General sees only once the day is over.
    pub fn soviets(&self) -> &[Group] {
        &self.army.groups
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

    /// Finns who fell to the sector's own guns today.
    pub fn hit_by_our_guns(&self) -> usize {
        self.guns.finns_hit - self.morning.hit_by_our_guns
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

    /// Finns who have fallen since the first day.
    pub fn losses(&self) -> usize {
        self.units.iter().map(Unit::losses).sum()
    }

    /// Finns who have fallen today.
    pub fn losses_today(&self) -> usize {
        self.losses() - self.morning.losses
    }

    /// Finns who can still fight.
    pub fn standing(&self) -> usize {
        self.units.iter().map(Unit::standing).sum()
    }

    /// Soviets who have fallen since the first day.
    pub fn soviet_losses(&self) -> usize {
        self.army.losses()
    }

    pub fn soviet_losses_today(&self) -> usize {
        self.army.losses() - self.morning.soviet_losses
    }

    /// Soviet tanks destroyed since the first day.
    pub fn tanks_destroyed(&self) -> usize {
        self.army.tanks_destroyed()
    }

    pub fn tanks_destroyed_today(&self) -> usize {
        self.army.tanks_destroyed() - self.morning.tanks_destroyed
    }

    /// What would carry a message to or from this company right now.
    pub fn carrier(&self, unit: usize) -> Carrier {
        self.units[unit].carrier(Lines {
            now: self.steps,
            cut_wires: &self.cut_wires,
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
fn sees(from: Point, group: &Group, dark: bool) -> bool {
    let far = Terrain::summa().ground(group.at).seen_from();
    let far = if Terrain::is_on_a_hill(from) {
        far * FROM_A_HILL
    } else {
        far
    };
    let far = if dark { far * IN_THE_DARK } else { far };
    let distance = from.distance(group.at);
    distance <= far || (group.tanks > 0 && distance <= TANKS_HEARD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finns_who_ran_are_not_wiped_out() {
        let mut sector = Sector::new(1);
        let platoons = |sector: &mut Sector, change: fn(&mut Platoon)| {
            let units = sector.units.iter_mut();
            units.flat_map(|unit| &mut unit.platoons).for_each(change);
        };
        platoons(&mut sector, |it| it.away += std::mem::take(&mut it.men));
        assert_eq!(sector.wins(), None);
        platoons(&mut sector, |it| it.away = 0);
        assert_eq!(sector.wins(), Some(Side::Soviets));
    }

    #[test]
    fn engineers_rebuild_a_bunker_in_three_hours_of_darkness() {
        let mut sector = Sector::new(1);
        let units = sector.units.iter().enumerate();
        let mut entrenched = units.filter_map(|(index, unit)| {
            let platoon = unit.platoons.iter().find(|platoon| platoon.is_entrenched());
            platoon.map(|platoon| (index, platoon.at))
        });
        let (unit, at) = entrenched.next().expect("some are in the trenches");
        sector.lost_bunkers = vec![(at, 2)];
        let work = |sector: &mut Sector, pieces: u64| {
            for _ in 0..pieces {
                sector.rebuild_bunkers();
            }
            sector.lost_bunkers.clone()
        };
        let takes = 3 * HOUR / UnitBattle::PIECE;
        assert_eq!(work(&mut sector, takes), [(at, 2)]);
        sector.units[unit].has_engineers = true;
        assert_eq!(work(&mut sector, takes - 1), [(at, 2)]);
        assert_eq!(work(&mut sector, 1), [(at, 1)]);
        sector.steps = 12 * HOUR;
        assert_eq!(work(&mut sector, takes), [(at, 1)]);
        sector.steps = 0;
        assert_eq!(work(&mut sector, takes), []);
    }

    #[test]
    fn soviets_are_faster_on_the_roads_of_a_crossroads_they_hold() {
        let at = |east, north| Point { east, north };
        // On the road, and in the woods far from any crossroads.
        for (from, haste) in [(at(3_700.0, 700.0), 1.25), (at(600.0, 1_200.0), 1.0)] {
            let mut sector = Sector::new(1);
            let mut group = Group::arriving(50, 0, from);
            group.follows(crate::soviets::Plan {
                sets_out: 0,
                gathers_at: at(from.east, 1_700.0),
                crosses_at: at(from.east, 2_350.0),
                target: Terrain::SUMMA_VILLAGE.into(),
                by_night: false,
            });
            let mut alone = group.clone();
            sector.army.groups = vec![group];
            assert_eq!(sector.holders.haste(Side::Soviets, from), haste);
            alone.go_on(0, 10.0 * haste, &mut sector.random.clone());
            sector.move_the_soviets(10.0);
            assert_ne!(sector.army.groups[0].at, from);
            assert_eq!(sector.army.groups[0].at, alone.at);
        }
    }
}
