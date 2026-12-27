use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::war::steps_in;
use crate::{Battlefield, SeededRandom, War, wire};

const SQUADS: usize = 3;
const MEN_IN_A_SQUAD: usize = 13;
const MEN_IN_THE_RESERVE: usize = 12;
const ENGINEERS: usize = 2;
/// Carries the radio, in the middle of his squad.
const RADIO_MAN: usize = MEN_IN_A_SQUAD / 2;
const MEN_IN_A_WAVE: usize = 50;
const WAVES: usize = 3;
const FIRST_WAVE: RangeInclusive<u64> = steps_in(20 * 60)..=steps_in(40 * 60);
const BETWEEN_WAVES: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(100 * 60);
/// A wave turns back once this many of its men have fallen.
const WAVE_BREAKS_AT: usize = 30;
/// The line is lost once this many Soviets are past it.
const BREAKTHROUGH: usize = 15;

const FIELD_EDGE: f32 = Battlefield::FIELD_WIDTH / 2.0;
/// Where the platoon starts, just inside its trees.
const LINE: f32 = FIELD_EDGE + 3.0;
/// Anyone further back than this has left the line.
const BEHIND_THE_LINE: f32 = LINE + 15.0;
const REAR: f32 = 85.0;
const EDGE: f32 = Battlefield::SIDE / 2.0 - 3.0;

const FURTHEST_SHOT: f32 = 110.0;
/// Chance to hit someone in the open at no distance. The Finns shoot from prepared places.
const FINNISH_AIM: f32 = 0.11;
const SOVIET_AIM: f32 = 0.08;
/// The Platoon Leader is played by hand, so their shots count for more.
const LEADER_AIM: f32 = 0.6;
const LEADER_AIM_RADIUS: f32 = 4.0;
/// How much of that chance is left against someone among trees.
const TREES: f32 = 0.35;
const RELOAD: RangeInclusive<u64> = steps_in(3)..=steps_in(6);
const LEADER_RELOAD: u64 = steps_in(2);
const SHOT_SHOWS: u64 = 4;
/// Attackers take turns running and shooting, each for this long.
const BOUND: u64 = steps_in(6);
/// Where in that pattern an attacker can start, so that they don't all stop together.
const RHYTHMS: RangeInclusive<u64> = 0..=2 * BOUND - 1;
const SHELL_KILLS_WITHIN: f32 = 5.0;

const MARCH: f32 = pace(1.6);
const ATTACK: f32 = pace(1.4);
const LEADER_RUN: f32 = pace(3.5);

const fn pace(metres_per_second: f32) -> f32 {
    metres_per_second / War::STEPS_PER_SECOND as f32
}

/// A point on the ground, in metres from the middle of the Battlefield. The Soviets come from -z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub x: f32,
    pub z: f32,
}

impl Spot {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.z - other.z)
    }

    fn among_trees(self) -> bool {
        self.z.abs() > FIELD_EDGE
    }

    fn on_the_battlefield(self) -> Self {
        Self::new(self.x.clamp(-EDGE, EDGE), self.z.clamp(-EDGE, EDGE))
    }

    /// The way someone here faces to look at `other`, in radians turned left from -z.
    fn heading_to(self, other: Self) -> f32 {
        (self.x - other.x).atan2(self.z - other.z)
    }

    fn between(self, other: Self, part: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * part,
            self.z + (other.z - self.z) * part,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Leader,
    /// A Finn in this squad, counted from 0. The reserve is the last squad.
    Finn(usize),
    /// Sent from Headquarters to repair the wire. He doesn't fight.
    Engineer,
    /// A Soviet in this wave, counted from 0.
    Soviet(usize),
}

impl Role {
    fn is_soviet(self) -> bool {
        matches!(self, Self::Soviet(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub role: Role,
    pub fallen: bool,
    pub spot: Spot,
    /// Where they were a step ago, so that they can be drawn between steps.
    pub was: Spot,
    /// Radians turned left from -z.
    pub heading: f32,
    goal: Spot,
    ready_at: u64,
    /// Sets when an attacker runs and when they shoot.
    rhythm: u64,
    pub radio_man: bool,
    errand: Option<Errand>,
}

/// A run to Headquarters and back with a Report.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Errand {
    /// Which Report, counted from 0.
    report: usize,
    /// Whether he is killed beyond the Battlefield, which nobody knows until he is overdue.
    killed: bool,
    back_at: u64,
    /// Whether he has left the Battlefield.
    gone: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub from: Spot,
    pub to: Spot,
    at: u64,
}

/// What a squad has been told to do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Task {
    Hold(Spot),
    Follow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    /// The platoon still held the line at dark.
    Held,
    /// The Soviets broke through a line that was still defended.
    Overrun,
    /// The platoon left the line.
    GivenUp,
}

/// Something that happened in the fight during one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    AttackBegan,
    AttackBeaten,
    LeaderFell,
    /// A runner fell on the Battlefield with this Report, which would have got through.
    RunnerFell(usize),
    RunnerPresumedDead,
}

/// The fight for the platoon's strongpoint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    /// The Platoon Leader comes first.
    fighters: Vec<Fighter>,
    tasks: Vec<Task>,
    walk: Spot,
    waves_sent: usize,
    next_wave_at: u64,
    wave_fighting: bool,
    past_the_line: usize,
    shots: Vec<Shot>,
}

impl Battle {
    pub(crate) fn new(random: &mut SeededRandom) -> Self {
        let tasks: Vec<Task> = (0..SQUADS)
            .map(|squad| Task::Hold(Spot::new((squad as f32 - 1.0) * 36.0, LINE)))
            .collect();
        let mut battle = Self {
            fighters: vec![Fighter::new(Role::Leader, Spot::new(0.0, LINE + 6.0), 0)],
            tasks,
            walk: Spot::new(0.0, 0.0),
            waves_sent: 0,
            next_wave_at: random.pick(FIRST_WAVE),
            wave_fighting: false,
            past_the_line: 0,
            shots: Vec::new(),
        };
        for squad in 0..SQUADS {
            for man in 0..MEN_IN_A_SQUAD {
                let spot = battle.post_of(squad, man);
                battle
                    .fighters
                    .push(Fighter::new(Role::Finn(squad), spot, 0));
            }
        }
        let radio_man = 1 + MEN_IN_A_SQUAD + RADIO_MAN;
        battle.fighters[radio_man].radio_man = true;
        battle
    }

    pub fn fighters(&self) -> &[Fighter] {
        &self.fighters
    }

    pub fn leader(&self) -> &Fighter {
        &self.fighters[0]
    }

    /// Shots fired in the last moment, for drawing.
    pub fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// Squads present, with the reserve last once it has arrived.
    pub fn squads(&self) -> usize {
        self.tasks.len()
    }

    /// Men in a squad who can still fight.
    pub fn strength(&self, squad: usize) -> usize {
        self.count(|fighter| fighter.can_fight() && fighter.role == Role::Finn(squad))
    }

    /// Finns who have fallen.
    pub fn losses(&self) -> usize {
        self.count(|fighter| fighter.fallen && !fighter.role.is_soviet())
    }

    pub fn soviet_losses(&self) -> usize {
        self.count(|fighter| fighter.fallen && fighter.role.is_soviet())
    }

    /// Finns who can still fight and haven't left the line.
    pub fn holding(&self) -> usize {
        self.count(Fighter::holds)
    }

    pub(crate) fn anyone_holds(&self) -> bool {
        self.fighters.iter().any(Fighter::holds)
    }

    /// Whether any of the platoon who are here can still fight.
    pub(crate) fn anyone_left(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.can_fight() && !fighter.role.is_soviet())
    }

    /// Runners who haven't come back and aren't presumed dead yet.
    pub fn runners_out(&self) -> usize {
        self.count(|fighter| fighter.errand.is_some() && !fighter.fallen)
    }

    /// Whether one of the men who can work the radio is still standing.
    pub fn radio_man_stands(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.radio_man && !fighter.fallen)
    }

    /// Men who could carry a Report.
    pub fn possible_runners(&self) -> usize {
        self.count(Fighter::can_run)
    }

    pub(crate) fn attack_underway(&self) -> bool {
        self.wave_fighting
    }

    fn count(&self, test: impl Fn(&Fighter) -> bool) -> usize {
        self.fighters.iter().filter(|fighter| test(fighter)).count()
    }

    /// Which way the Platoon Leader runs from now on. Only the direction counts.
    pub(crate) fn walk(&mut self, direction: Spot) {
        self.walk = direction;
    }

    pub(crate) fn send(&mut self, squad: usize, spot: Spot) {
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Hold(spot.on_the_battlefield());
        }
    }

    pub(crate) fn follow(&mut self, squad: usize) {
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Follow;
        }
    }

    /// The whole platoon goes to the rear, its leader included.
    pub(crate) fn withdraw(&mut self) {
        self.walk = Spot::new(0.0, 1.0);
        for (squad, task) in self.tasks.iter_mut().enumerate() {
            *task = Task::Hold(Spot::new((squad as f32 - 1.0) * 36.0, REAR));
        }
    }

    pub(crate) fn reserve_arrives(&mut self) {
        assert_eq!(self.squads(), SQUADS, "there is only one reserve");
        self.tasks.push(Task::Hold(Spot::new(0.0, LINE + 4.0)));
        for man in 0..MEN_IN_THE_RESERVE {
            let spot = Spot::new(self.post_of(SQUADS, man).x, EDGE);
            let mut finn = Fighter::new(Role::Finn(SQUADS), spot, 0);
            finn.radio_man = man == RADIO_MAN;
            self.fighters.push(finn);
        }
    }

    /// Sends one man for each of these out with a Report. Each says whether he will be killed.
    pub(crate) fn send_runners(&mut self, report: usize, killed: &[bool], back_at: u64) {
        for killed in killed {
            let runner = self.next_runner();
            self.fighters[runner].errand = Some(Errand {
                report,
                killed: *killed,
                back_at,
                gone: false,
            });
        }
    }

    /// The last man of the strongest squad.
    fn next_runner(&self) -> usize {
        let runners = (0..self.fighters.len()).filter(|index| self.fighters[*index].can_run());
        runners
            .max_by_key(|index| match self.fighters[*index].role {
                Role::Finn(squad) => self.strength(squad),
                _ => 0,
            })
            .expect("there is someone to send")
    }

    /// Two men come along the wire from the rear.
    pub(crate) fn engineers_arrive(&mut self) {
        let [_, rear] = wire();
        for man in 0..ENGINEERS {
            let spot = Spot::new(rear.x + man as f32 * 1.5, rear.z);
            self.fighters.push(Fighter::new(Role::Engineer, spot, 0));
        }
    }

    /// Sends the engineers to a cut in the wire, or back to wait for one. Returns whether any of
    /// them is at work.
    pub(crate) fn engineers_work(&mut self, cut_at: Option<Spot>) -> bool {
        let [_, rear] = wire();
        let mut at_work = false;
        for fighter in &mut self.fighters {
            if fighter.role == Role::Engineer {
                fighter.goal.z = cut_at.unwrap_or(rear).z;
                at_work |= cut_at.is_some() && !fighter.fallen && fighter.spot == fighter.goal;
            }
        }
        at_work
    }

    /// Whether an engineer who has come can still work.
    pub(crate) fn engineer_stands(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.role == Role::Engineer && !fighter.fallen)
    }

    /// The day is over, so runners who were killed out of sight are counted too.
    pub(crate) fn count_the_missing(&mut self) {
        for fighter in &mut self.fighters {
            fighter.fallen |= fighter.errand.is_some_and(|errand| errand.killed);
        }
    }

    /// The Platoon Leader shoots at the Soviet nearest to where they aim.
    pub(crate) fn leader_shoots(&mut self, aim: Spot, now: u64, random: &mut SeededRandom) {
        let leader = self.fighters[0];
        if leader.fallen || leader.ready_at > now {
            return;
        }
        let target = self
            .nearest_enemy(leader.role, aim)
            .filter(|target| self.fighters[*target].spot.distance(aim) <= LEADER_AIM_RADIUS);
        self.fighters[0].ready_at = now + LEADER_RELOAD;
        self.fighters[0].heading = leader.spot.heading_to(aim);
        match target {
            Some(target) => self.shoot(0, target, LEADER_AIM, now, random),
            None => self.shots.push(Shot {
                from: leader.spot,
                to: aim,
                at: now,
            }),
        }
    }

    /// Everyone standing close to where a shell lands falls.
    pub(crate) fn shell_lands(&mut self, spot: Spot) -> Option<Event> {
        let leader_stood = !self.leader().fallen;
        for fighter in &mut self.fighters {
            fighter.fallen |=
                fighter.is_here() && fighter.spot.distance(spot) <= SHELL_KILLS_WITHIN;
        }
        (leader_stood && self.leader().fallen).then_some(Event::LeaderFell)
    }

    pub(crate) fn step(&mut self, now: u64, random: &mut SeededRandom) -> Vec<Event> {
        let mut events = Vec::new();
        let leader_stood = !self.leader().fallen;
        self.shots
            .retain(|shot| now.saturating_sub(shot.at) < SHOT_SHOWS);
        if now == self.next_wave_at {
            self.send_wave(now, random);
            events.push(Event::AttackBegan);
        }
        self.move_everyone(now);
        self.check_runners(now, &mut events);
        if self.wave_fighting {
            self.everyone_shoots(now, random);
            self.settle_wave(&mut events);
        }
        if leader_stood && self.leader().fallen {
            events.push(Event::LeaderFell);
        }
        events
    }

    /// How the fight has ended, once the Soviets are through or it is dark.
    pub(crate) fn ending(&self, dark: bool) -> Option<Ending> {
        if self.past_the_line >= BREAKTHROUGH {
            let left = !self.anyone_holds() && self.anyone_left();
            Some(if left {
                Ending::GivenUp
            } else {
                Ending::Overrun
            })
        } else if dark {
            Some(if self.anyone_holds() {
                Ending::Held
            } else {
                Ending::GivenUp
            })
        } else {
            None
        }
    }

    /// Finns who have taken part, fallen or not.
    pub fn finns(&self) -> usize {
        self.count(|fighter| !fighter.role.is_soviet())
    }

    /// Where a man of a squad belongs right now. A squad spreads out in a line along the front.
    fn post_of(&self, squad: usize, man: usize) -> Spot {
        let along = (man as f32 - (MEN_IN_A_SQUAD / 2) as f32) * 2.6;
        let centre = match self.tasks[squad] {
            Task::Hold(spot) => spot,
            Task::Follow => {
                let leader = self.fighters[0].spot;
                Spot::new(leader.x, leader.z + 3.0)
            }
        };
        // Every other man stands a little further back, so the line isn't ruler-straight.
        Spot::new(centre.x + along, centre.z + (man % 2) as f32 * 1.5).on_the_battlefield()
    }

    fn send_wave(&mut self, now: u64, random: &mut SeededRandom) {
        assert!(self.waves_sent < WAVES, "there are only {WAVES} waves");
        let role = Role::Soviet(self.waves_sent);
        for _ in 0..MEN_IN_A_WAVE {
            let x = random.between(-50.0, 50.0);
            let mut soviet = Fighter::new(role, Spot::new(x, random.between(-EDGE, -75.0)), now);
            soviet.goal = Spot::new(x, EDGE);
            soviet.rhythm = random.pick(RHYTHMS);
            self.fighters.push(soviet);
        }
        self.waves_sent += 1;
        self.wave_fighting = true;
        self.next_wave_at = if self.waves_sent < WAVES {
            now + random.pick(BETWEEN_WAVES)
        } else {
            u64::MAX
        };
    }

    fn move_everyone(&mut self, now: u64) {
        let mut men_seen = vec![0; self.tasks.len()];
        for index in 0..self.fighters.len() {
            let mut fighter = self.fighters[index];
            fighter.was = fighter.spot;
            if fighter.fallen {
                self.fighters[index] = fighter;
                if let Role::Finn(squad) = fighter.role {
                    men_seen[squad] += 1;
                }
                continue;
            }
            let (goal, pace) = match fighter.role {
                Role::Leader => {
                    let walk = self.walk;
                    let ahead = Spot::new(fighter.spot.x + walk.x, fighter.spot.z + walk.z);
                    (ahead.on_the_battlefield(), LEADER_RUN)
                }
                Role::Finn(squad) => {
                    let man = men_seen[squad];
                    men_seen[squad] += 1;
                    let goal = if fighter.errand.is_some() {
                        Spot::new(fighter.spot.x, EDGE)
                    } else {
                        self.post_of(squad, man)
                    };
                    (goal, MARCH)
                }
                Role::Engineer => (fighter.goal, MARCH),
                Role::Soviet(_) => (fighter.goal, ATTACK),
            };
            if !fighter.stops_to_shoot(now) {
                fighter.move_towards(goal, pace);
            }
            self.fighters[index] = fighter;
        }
    }

    /// Notices runners who have fallen, left the Battlefield, come back or stayed away too long.
    fn check_runners(&mut self, now: u64, events: &mut Vec<Event>) {
        for fighter in &mut self.fighters {
            let Some(errand) = &mut fighter.errand else {
                continue;
            };
            if !errand.gone && fighter.fallen {
                if !errand.killed {
                    events.push(Event::RunnerFell(errand.report));
                }
                fighter.errand = None;
            } else if !errand.gone {
                errand.gone = fighter.spot.z == EDGE;
            } else if now >= errand.back_at && !fighter.fallen {
                if errand.killed {
                    fighter.fallen = true;
                    events.push(Event::RunnerPresumedDead);
                } else {
                    fighter.errand = None;
                }
            }
        }
    }

    fn everyone_shoots(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.fighters.len() {
            let fighter = self.fighters[index];
            let moving = fighter.spot != fighter.was;
            let by_hand = fighter.role == Role::Leader;
            if !fighter.can_fight() || moving || by_hand || fighter.ready_at > now {
                continue;
            }
            let target = self
                .nearest_enemy(fighter.role, fighter.spot)
                .filter(|target| {
                    self.fighters[*target].spot.distance(fighter.spot) < FURTHEST_SHOT
                });
            if let Some(target) = target {
                self.fighters[index].ready_at = now + random.pick(RELOAD);
                self.fighters[index].heading = fighter.spot.heading_to(self.fighters[target].spot);
                let aim = if fighter.role.is_soviet() {
                    SOVIET_AIM
                } else {
                    FINNISH_AIM
                };
                self.shoot(index, target, aim, now, random);
            }
        }
    }

    fn nearest_enemy(&self, role: Role, spot: Spot) -> Option<usize> {
        let enemies = self.fighters.iter().enumerate().filter(|(_, other)| {
            !other.fallen && other.is_here() && other.role.is_soviet() != role.is_soviet()
        });
        enemies
            .min_by(|(_, a), (_, b)| a.spot.distance(spot).total_cmp(&b.spot.distance(spot)))
            .map(|(index, _)| index)
    }

    fn shoot(&mut self, from: usize, at: usize, aim: f32, now: u64, random: &mut SeededRandom) {
        let (from, to) = (self.fighters[from].spot, self.fighters[at].spot);
        self.shots.push(Shot { from, to, at: now });
        if random.unit() < aim * chance_left(from.distance(to), to.among_trees()) {
            self.fighters[at].fallen = true;
        }
    }

    /// Lets Soviets through the line, turns a beaten wave back, and notices when it is gone.
    fn settle_wave(&mut self, events: &mut Vec<Event>) {
        let wave = Role::Soviet(self.waves_sent - 1);
        let fallen = self.count(|fighter| fighter.fallen && fighter.role == wave);
        if fallen >= WAVE_BREAKS_AT {
            self.turn_the_wave_back();
        }
        let past = |fighter: &Fighter| {
            fighter.role.is_soviet() && !fighter.fallen && fighter.spot.z > BEHIND_THE_LINE
        };
        self.past_the_line += self.count(past);
        self.fighters.retain(|fighter| {
            let home = fighter.role.is_soviet() && fighter.spot == fighter.goal;
            fighter.fallen || !(home || past(fighter))
        });
        if self.count(|fighter| fighter.role.is_soviet() && !fighter.fallen) == 0 {
            self.wave_fighting = false;
            events.push(Event::AttackBeaten);
        }
    }

    fn turn_the_wave_back(&mut self) {
        for fighter in &mut self.fighters {
            if fighter.role.is_soviet() {
                fighter.goal = Spot::new(fighter.spot.x, -EDGE);
            }
        }
    }
}

impl Fighter {
    fn new(role: Role, spot: Spot, ready_at: u64) -> Self {
        Self {
            role,
            fallen: false,
            spot,
            was: spot,
            heading: 0.0,
            goal: spot,
            ready_at,
            rhythm: 0,
            radio_man: false,
            errand: None,
        }
    }

    /// Whether they are on the Battlefield. A runner who has left it isn't, dead or alive.
    pub fn is_here(&self) -> bool {
        self.errand.is_none_or(|errand| !errand.gone)
    }

    /// Whether they are standing and free to fight.
    pub fn can_fight(&self) -> bool {
        !self.fallen && self.errand.is_none() && self.role != Role::Engineer
    }

    fn holds(&self) -> bool {
        self.can_fight() && !self.role.is_soviet() && self.spot.z < BEHIND_THE_LINE
    }

    fn can_run(&self) -> bool {
        self.can_fight() && matches!(self.role, Role::Finn(_)) && !self.radio_man
    }

    /// Where they are this far into the next step.
    pub fn drawn_at(&self, part_of_step: f32) -> Spot {
        self.was.between(self.spot, part_of_step)
    }

    fn stops_to_shoot(&self, now: u64) -> bool {
        let attacking = self.role.is_soviet() && self.goal.z > 0.0;
        attacking
            && self.spot.z > -FIELD_EDGE - 20.0
            && ((now + self.rhythm) / BOUND).is_multiple_of(2)
    }

    fn move_towards(&mut self, goal: Spot, pace: f32) {
        if self.spot != goal {
            let distance = self.spot.distance(goal);
            self.heading = self.spot.heading_to(goal);
            self.spot = self.spot.between(goal, (pace / distance).min(1.0));
        }
    }
}

/// How much of someone's aim is left at this distance.
fn chance_left(distance: f32, among_trees: bool) -> f32 {
    let cover = if among_trees { TREES } else { 1.0 };
    (1.0 - distance / FURTHEST_SHOT).max(0.0) * cover
}
