use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::ground::{BARBED_WIRE, LINE};
use crate::morale::Morale;
use crate::nerves::Nerves;
use crate::platoon::Attackers;
use crate::skill::{self, FINNS_ARE_BETTER_BY, Seasoning, Skills, an_attack_teaches, grown};
use crate::tank::{STAYS_ENGAGED, TANKS, THROWS_WITHIN};
use crate::war::steps_in;
use crate::{Battlefield, Cover, SeededRandom, Site, Tank, TankState, War, Works, wire};

const SQUADS: usize = 3;
pub(crate) const MEN_IN_A_SQUAD: usize = 13;
/// The Platoon Leader and their squads.
pub(crate) const PLATOON: usize = 1 + SQUADS * MEN_IN_A_SQUAD;
pub(crate) const MEN_IN_THE_RESERVE: usize = 12;
const ENGINEERS: usize = 2;
/// Carries the radio, in the middle of his squad.
const RADIO_MAN: usize = MEN_IN_A_SQUAD / 2;
pub(crate) const MEN_IN_A_WAVE: usize = 50;
pub(crate) const WAVES: usize = 3;
pub(crate) const FIRST_WAVE: RangeInclusive<u64> = steps_in(20 * 60)..=steps_in(40 * 60);
pub(crate) const BETWEEN_WAVES: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(100 * 60);
/// Attackers start between the edge and here.
pub(crate) const NEAREST_START: f32 = -75.0;
/// A wave turns back once this many of its men have fallen.
pub(crate) const WAVE_BREAKS_AT: usize = 30;
/// Squads that keep down open fire at infantry this close to the line.
pub(crate) const SQUADS_OPEN_FIRE_WITHIN: f32 = 45.0;
/// The line is lost once this many Soviets are past it.
pub(crate) const BREAKTHROUGH: usize = 15;

pub(crate) const FIELD_EDGE: f32 = Battlefield::FIELD_WIDTH / 2.0;
/// Anyone further back than this has left the line.
pub(crate) const BEHIND_THE_LINE: f32 = LINE + 15.0;
pub(crate) const REAR: f32 = 85.0;
/// A squad follows once its leader is this far from where it was told to stay, in metres.
const LEAVES_BEHIND: f32 = 300.0;
pub(crate) const EDGE: f32 = Battlefield::SIDE / 2.0 - 3.0;

pub(crate) const FURTHEST_SHOT: f32 = 110.0;
/// Chance to hit someone in the open at no distance.
pub(crate) const FINNISH_AIM: f32 = 0.11;
pub(crate) const SOVIET_AIM: f32 = 0.045;
/// The Platoon Leader is played by hand, so their shots count for more.
const LEADER_AIM: f32 = 0.6;
const LEADER_AIM_RADIUS: f32 = 4.0;
pub(crate) const MACHINE_GUN_RELOAD: RangeInclusive<u64> = steps_in(1)..=steps_in(2);
/// How much of the chance to be hit is left for men who keep down.
const KEEPING_DOWN: f32 = 0.3;
/// Attackers can't see men who keep down until they are this close.
const FINDS_HIDDEN_WITHIN: f32 = 25.0;
/// How much of the chance to be hit is left behind a tank, and how close to it that is.
const BEHIND_A_TANK: f32 = 0.4;
/// The same for an attacker who lies down to shoot while others run.
pub(crate) const LIES_DOWN: f32 = 0.6;
/// How much closer attackers start who follow their own shells.
const BEHIND_THE_SHELLS: f32 = 25.0;
/// Chance for each step that an attacker with charges this close to a bunker blows it up.
const REACHES_A_BUNKER_WITHIN: f32 = 8.0;
const BLOWS_UP_A_BUNKER: f32 = 0.01;
const BEHIND: f32 = 10.0;
pub(crate) const RELOAD: RangeInclusive<u64> = steps_in(3)..=steps_in(6);
const LEADER_RELOAD: u64 = steps_in(2);
/// One man in each squad has a light machine gun, or a Suomi submachine gun in its place. It fires
/// bursts at enemies this close, and another man takes it when he falls.
const AUTOMATIC_WITHIN: f32 = 50.0;
/// How often men in a trench win hand to hand against men as good as they are.
const TRENCH_WINS: f32 = 0.6;
/// Rounds in a burst from a machine gun. Each one is aimed at someone this close to the target, and hits
/// this much less often than a rifle.
const BURST: usize = 6;
const SWEPT: f32 = 4.0;
const SPRAYED: f32 = 0.25;
/// Attackers take turns running and shooting, each for this long.
const BOUND: u64 = steps_in(6);
/// Where in that pattern an attacker can start, so that they don't all stop together.
const RHYTHMS: RangeInclusive<u64> = 0..=2 * BOUND - 1;
/// How much of their pace attackers keep in barbed wire.
const TANGLED: f32 = 0.25;
/// Attackers cut the barbed wire here, by x, with this many men in each place.
pub(crate) const CUTS_AT: [f32; 2] = [-25.0, 25.0];
pub(crate) const CUTTERS: usize = 3;
/// They don't cut it where there is a gap this close already.
const CLOSE_TO_A_GAP: f32 = 15.0;
/// How far in front of the barbed wire someone stands who cuts it.
const IN_FRONT_OF_IT: f32 = 1.0;
/// The others lie down between here and this much further back until there is a gap, and shoot.
pub(crate) const COVERS_FROM: f32 = -4.0;
const COVERS_DEPTH: u64 = 12;
/// From here on they make for the gap.
const SEES_THE_GAP_FROM: f32 = -25.0;
/// How well attackers aim at a trench in which they can't see anyone.
pub(crate) const BLINDLY: f32 = 0.5;
/// Attackers who are past the barbed wire go for any Finn this close.
const STORMS_WITHIN: f32 = 30.0;
/// Two enemies this close fight hand to hand, and each step has this chance to end it for one.
const HAND_TO_HAND: f32 = 2.5;
const ONE_FALLS: f32 = 0.02;
/// Charges against tanks that each man carries.
const CHARGES: u32 = 1;
const LEADER_CHARGES: u32 = 3;

pub(crate) const MARCH: f32 = pace(1.6);
pub(crate) const ATTACK: f32 = pace(1.4);
/// The last metres to the trench.
pub(crate) const STORM: f32 = pace(2.5);
const LEADER_RUN: f32 = pace(3.5);
const HUNT: f32 = pace(3.0);
const FLEES: f32 = pace(3.0);

pub(crate) const fn pace(metres_per_second: f32) -> f32 {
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

    pub(crate) fn among_trees(self) -> bool {
        self.z.abs() > FIELD_EDGE
    }

    fn on_the_battlefield(self) -> Self {
        Self::new(self.x.clamp(-EDGE, EDGE), self.z.clamp(-EDGE, EDGE))
    }

    /// The way someone here faces to look at `other`, in radians turned left from -z.
    pub(crate) fn heading_to(self, other: Self) -> f32 {
        (self.x - other.x).atan2(self.z - other.z)
    }

    pub(crate) fn between(self, other: Self, part: f32) -> Self {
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
    pub(crate) fn is_soviet(self) -> bool {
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
    /// Where an attacker cuts the barbed wire, by x.
    cuts: Option<f32>,
    errand: Option<Errand>,
    /// Charges they still carry against tanks.
    pub charges: u32,
    pub(crate) next_throw_at: u64,
    /// The tank they have been sent after, counted from 0.
    pub(crate) hunts: Option<usize>,
    pub(crate) morale: Morale,
    pub(crate) skills: Skills,
    /// Whether they run to the rear against their Orders.
    pub flees: bool,
    /// Whether those around them have noticed that they fell.
    pub(crate) is_missed: bool,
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
    pub weapon: Weapon,
    pub(crate) at: u64,
}

impl Shot {
    /// How many steps ago it was fired.
    pub fn age(&self, now: u64) -> u64 {
        now - self.at
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weapon {
    Rifle,
    /// A burst from a bunker or a tank.
    MachineGun,
    Cannon,
    /// Thrown at a tank.
    Charge,
}

impl Weapon {
    /// For how many steps a shot can be seen.
    pub fn shows_for(self) -> u64 {
        match self {
            Self::Rifle => 4,
            Self::Charge => 10,
            Self::MachineGun => 14,
            Self::Cannon => 20,
        }
    }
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
    TankDestroyed,
    BunkerLost,
    /// The first men run, against their Orders.
    MenRan,
    SquadRan,
}

/// The fight for the platoon's strongpoint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    /// The Platoon Leader comes first.
    pub(crate) fighters: Vec<Fighter>,
    pub(crate) tanks: Vec<Tank>,
    pub(crate) works: Works,
    tasks: Vec<Task>,
    /// Which squads keep down instead of shooting.
    pub(crate) down: Vec<bool>,
    /// Whether the Platoon Leader keeps down too. They do while every squad does, unless they shoot.
    leader_down: bool,
    /// When the platoon last fired, which gives it away to the tanks.
    pub(crate) last_fire_at: u64,
    /// How many destroyed tanks the player has been told of.
    destroyed_told: usize,
    walk: Spot,
    waves_sent: usize,
    next_wave_at: u64,
    /// The wave that comes next, or that is here.
    wave: Attackers,
    /// Finns who had fallen before it came.
    lost_before: usize,
    /// Tanks destroyed before this wave came.
    destroyed_before: usize,
    /// Soviets of this wave who fell on the days before.
    fallen_before: usize,
    /// Wrecks from the days before.
    pub(crate) old_wrecks: usize,
    /// Whether the waves come from the sector instead of by themselves.
    in_the_sector: bool,
    /// Where the Soviets of this wave wait for the platoon, if they don't come to it.
    they_stay_at: Option<Spot>,
    /// How far men get on skis in one step here, while the platoon is on its way over the country.
    pub(crate) on_the_way: Option<f32>,
    wave_fighting: bool,
    past_the_line: usize,
    /// The line is lost once this many are past it.
    breakthrough: usize,
    pub(crate) shots: Vec<Shot>,
    /// What decides who runs. In a battle on its own, without the sector, nobody does.
    pub(crate) nerves: Option<Nerves>,
}

impl Battle {
    pub(crate) fn new(random: &mut SeededRandom) -> Self {
        let tasks: Vec<Task> = (0..SQUADS)
            .map(|squad| Task::Hold(Spot::new((squad as f32 - 1.0) * 36.0, LINE)))
            .collect();
        let mut battle = Self {
            fighters: vec![Fighter::new(Role::Leader, Spot::new(0.0, LINE + 2.0), 0)],
            tanks: Vec::new(),
            works: Works::new(),
            tasks,
            down: vec![false; SQUADS],
            leader_down: false,
            last_fire_at: 0,
            destroyed_told: 0,
            walk: Spot::new(0.0, 0.0),
            waves_sent: 0,
            next_wave_at: random.pick(FIRST_WAVE),
            wave: Attackers::new(MEN_IN_A_WAVE, TANKS[0]),
            lost_before: 0,
            destroyed_before: 0,
            fallen_before: 0,
            old_wrecks: 0,
            in_the_sector: false,
            they_stay_at: None,
            on_the_way: None,
            wave_fighting: false,
            past_the_line: 0,
            breakthrough: BREAKTHROUGH,
            shots: Vec::new(),
            nerves: None,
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

    /// A platoon of this many men, whose attackers come from the sector. Their Morale is about this
    /// much.
    pub(crate) fn in_the_sector(
        men: usize,
        morale: Morale,
        nerves: Nerves,
        random: &mut SeededRandom,
    ) -> Self {
        let mut battle = Self::new(random);
        battle.nerves = Some(nerves);
        for man in &mut battle.fighters {
            man.is_a_finn(morale.of_one(random), random);
        }
        battle.in_the_sector = true;
        battle.next_wave_at = u64::MAX;
        while battle.alive() > men {
            battle.loses_a_place();
        }
        while battle.alive() < men {
            let squad = battle.weakest_squad();
            let spot = battle.post_of(squad, battle.strength(squad));
            let morale = morale.of_one(random);
            battle.man_joins(squad, spot, morale, random);
        }
        battle
    }

    /// The player's character starts as good as anyone new, and has been through this much since, from 0
    /// to 1.
    pub(crate) fn leader_has_experience(&mut self, experience: f32) {
        let leader = &mut self.fighters[0];
        leader.skills = Skills::AVERAGE;
        leader.morale = leader.morale.with_nerve(1.0).with_experience(experience);
    }

    /// A lost attack teaches the Platoon Leader as much as one that was beaten.
    pub(crate) fn leader_learns_from_defeat(&mut self) {
        if self.wave_fighting {
            let losses = self.part_lost();
            self.fighters[0].morale.learns(an_attack_teaches(losses));
        }
    }

    /// The part of the platoon that this attack has cost.
    fn part_lost(&self) -> f32 {
        let lost = self.losses() - self.lost_before;
        lost as f32 / (self.alive() + lost) as f32
    }

    /// How well the Platoon Leader leads, where 1 is someone new.
    pub(crate) fn leading(&self) -> f32 {
        grown(self.leader().morale.experience())
    }

    /// Squads make up their minds faster if someone experienced leads them.
    pub(crate) fn shortens(&self, hesitation: u64) -> u64 {
        (hesitation as f32 / self.leading()).round() as u64
    }

    /// Takes the last man of the biggest squad off the list.
    fn loses_a_place(&mut self) {
        let biggest = (0..self.squads()).max_by_key(|squad| self.men_in(*squad));
        let role = Role::Finn(biggest.expect("there are squads"));
        let last = self.fighters.iter().rposition(|man| man.role == role);
        self.fighters
            .remove(last.expect("the biggest squad has men"));
    }

    /// Finns of the platoon who haven't fallen, wherever they are.
    pub(crate) fn alive(&self) -> usize {
        self.count(|man| matches!(man.role, Role::Leader | Role::Finn(_)) && !man.fallen)
    }

    /// Soviets from the sector attack at this time.
    pub(crate) fn will_be_attacked(&mut self, at: u64, attackers: Attackers) {
        self.next_wave_at = at;
        self.wave = attackers;
        self.they_stay_at = None;
        self.past_the_line = 0;
        self.breakthrough = (attackers.men * BREAKTHROUGH).div_ceil(MEN_IN_A_WAVE);
    }

    /// The platoon goes for Soviets who stay where they are.
    pub(crate) fn will_meet(&mut self, at: u64, soviets: Attackers, there: Spot) {
        self.will_be_attacked(at, soviets);
        self.they_stay_at = Some(there);
    }

    /// The Soviets have gone on or been left behind, and the platoon is alone again.
    pub(crate) fn is_left_alone(&mut self) {
        self.fighters
            .retain(|fighter| fighter.fallen || !fighter.role.is_soviet());
        self.tanks.iter_mut().for_each(Tank::leaves);
        if self.next_wave_at != u64::MAX {
            // They never got here.
            self.waves_sent += 1;
            (self.fallen_before, self.destroyed_before) = (0, self.wrecks());
        }
        self.wave_fighting = false;
        self.next_wave_at = u64::MAX;
        self.past_the_line = 0;
    }

    /// Whether the Platoon Leader has left the ground that is fought over, on any side, with most of the
    /// men.
    pub(crate) fn has_got_away(&self) -> bool {
        const FAR: f32 = 60.0;
        let is_ours = |man: &Fighter| matches!(man.role, Role::Leader | Role::Finn(_));
        let is_far = |spot: Spot| spot.x.abs() > FAR || spot.z.abs() > FAR;
        let away = self.count(|man| is_ours(man) && !man.fallen && is_far(man.spot));
        let leader = self.leader().spot;
        self.is_attacked() && leader.x.abs().max(leader.z.abs()) >= EDGE && away * 2 >= self.alive()
    }

    /// Everyone who can be led stays within the map.
    pub(crate) fn stays_within(&mut self, nearest: impl Fn(Spot) -> Spot) {
        for man in &mut self.fighters {
            if matches!(man.role, Role::Leader | Role::Finn(_)) {
                man.spot = nearest(man.spot);
            }
        }
    }

    /// Only a battle outside the sector has an end to its ground.
    fn on_the_ground(&self, spot: Spot) -> Spot {
        if self.in_the_sector {
            spot
        } else {
            spot.on_the_battlefield()
        }
    }

    /// Where the platoon is: the middle of everyone who is left.
    pub(crate) fn middle(&self) -> Spot {
        let men = self.fighters.iter();
        let men = men.filter(|man| {
            matches!(man.role, Role::Leader | Role::Finn(_)) && !man.fallen && man.is_here()
        });
        let (mut x, mut z, mut count) = (0.0, 0.0, 0);
        for man in men {
            x += man.spot.x;
            z += man.spot.z;
            count += 1;
        }
        let count = count.max(1) as f32;
        Spot::new(x / count, z / count)
    }

    /// Goes on in the same place, measured from another piece of ground. Whoever would be too far
    /// off comes along, and squads whose post is too far off follow their leader.
    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        let turn = from.turn() - to.turn();
        for man in &mut self.fighters {
            man.was = from.moved(man.was, to);
            man.spot = from.moved(man.spot, to);
            man.goal = from.moved(man.goal, to);
            man.heading += turn;
        }
        for tank in &mut self.tanks {
            tank.is_measured_from(from, to);
        }
        let leader = self.leader().spot;
        for task in &mut self.tasks {
            if let Task::Hold(spot) = task {
                let there = from.moved(*spot, to);
                *task = if there.distance(leader) <= LEAVES_BEHIND {
                    Task::Hold(there)
                } else {
                    Task::Follow
                };
            }
        }
        self.shots.clear();
        let (here, there) = (Spot::new(0.0, 0.0), self.walk);
        let (here, there) = (from.moved(here, to), from.moved(there, to));
        self.walk = Spot::new(there.x - here.x, there.z - here.z);
    }

    /// Whether an attack is on its way or underway.
    pub fn is_attacked(&self) -> bool {
        self.wave_fighting || self.next_wave_at != u64::MAX
    }

    /// The men and tanks that this wave has left.
    pub(crate) fn wave_left(&self) -> (usize, usize) {
        let Attackers { men, tanks, .. } = self.wave;
        if self.next_wave_at != u64::MAX {
            return (men, tanks);
        }
        let destroyed = self.wrecks() - self.destroyed_before;
        (men - self.fallen_in_this_wave(), tanks - destroyed)
    }

    fn fallen_in_this_wave(&self) -> usize {
        let wave = Role::Soviet(self.waves_sent - 1);
        self.fallen_before + self.count(|fighter| fighter.fallen && fighter.role == wave)
    }

    /// Everyone is back in the line at midnight. The fallen have been carried away, new men fill the
    /// squads up to this many, and a Replacement leads if the Platoon Leader has fallen.
    pub(crate) fn new_day(&mut self, men: usize, nerves: Nerves, random: &mut SeededRandom) {
        let usual = nerves.usual;
        self.nerves = Some(nerves);
        let leader_fell = self.leader().fallen;
        if self.wave_fighting {
            self.fallen_before = self.fallen_in_this_wave();
        }
        self.fighters.retain(|fighter| !fighter.fallen);
        self.lost_before = 0;
        self.tanks.retain(|tank| tank.state != TankState::Gone);
        self.old_wrecks = self.wrecks();
        for fighter in &mut self.fighters {
            fighter.errand = None;
            fighter.hunts = None;
            fighter.charges = fighter.charges.max(charges_of(fighter.role));
        }
        if leader_fell {
            let leader = Fighter::new(Role::Leader, Spot::new(0.0, LINE + 2.0), 0);
            self.fighters.insert(
                0,
                Fighter {
                    morale: usual,
                    ..leader
                },
            );
        }
        while self.alive() > men {
            self.loses_a_place();
        }
        while self.alive() < men {
            let squad = self.weakest_squad();
            let spot = Spot::new(self.post_of(squad, MEN_IN_A_SQUAD / 2).x, EDGE);
            self.man_joins(squad, spot, usual, random);
        }
        if self.engineer_stands() {
            self.works.rebuild_a_bunker();
        }
        if !self.wave_fighting {
            self.works.mend_the_wire();
        }
    }

    /// The player leads the platoon again, which has gone on without them. Whoever it has lost
    /// meanwhile has fallen, and new men have come.
    pub(crate) fn is_led_again(
        &mut self,
        men: usize,
        morale: Morale,
        nerves: Nerves,
        random: &mut SeededRandom,
    ) {
        self.is_left_alone();
        while self.alive() > men {
            let biggest = (0..self.squads()).max_by_key(|squad| self.men_in(*squad));
            let role = Role::Finn(biggest.expect("there are squads"));
            let stands = |man: &&mut Fighter| man.role == role && !man.fallen;
            let last = self.fighters.iter_mut().rfind(stands);
            last.expect("the biggest squad has men").fallen = true;
        }
        for man in &mut self.fighters {
            if matches!(man.role, Role::Finn(_)) && !man.fallen {
                man.morale = morale.of_one(random);
            }
        }
        while self.alive() < men {
            let squad = self.weakest_squad();
            let spot = self.post_of(squad, self.strength(squad));
            self.man_joins(squad, spot, morale.of_one(random), random);
        }
        self.nerves = Some(nerves);
    }

    /// Everyone goes to their first post on this piece of ground, and nobody follows or hunts any more.
    pub(crate) fn forms_up(&mut self) {
        self.walk = Spot::new(0.0, 0.0);
        let centre = (self.squads() - 1) as f32 / 2.0;
        for (squad, task) in self.tasks.iter_mut().enumerate() {
            *task = Task::Hold(Spot::new((squad as f32 - centre) * 36.0, LINE));
        }
        let mut men_seen = vec![0; self.squads()];
        for index in 0..self.fighters.len() {
            let man = &self.fighters[index];
            let to = match man.role {
                Role::Leader => Spot::new(0.0, LINE + 2.0),
                Role::Finn(squad) if !man.fallen && man.errand.is_none() => {
                    men_seen[squad] += 1;
                    self.post_of(squad, men_seen[squad] - 1)
                }
                _ => continue,
            };
            let man = &mut self.fighters[index];
            (man.spot, man.was, man.goal) = (to, to, to);
            (man.flees, man.hunts, man.heading) = (false, None, 0.0);
        }
    }

    /// Where new men are needed most.
    fn weakest_squad(&self) -> usize {
        let weakest = (0..self.squads()).min_by_key(|squad| self.men_in(*squad));
        weakest.expect("there are squads")
    }

    /// Men of a squad who haven't fallen, even if they have run.
    fn men_in(&self, squad: usize) -> usize {
        self.count(|fighter| !fighter.fallen && fighter.role == Role::Finn(squad))
    }

    fn man_joins(&mut self, squad: usize, spot: Spot, morale: Morale, random: &mut SeededRandom) {
        let mut man = Fighter::new(Role::Finn(squad), spot, 0);
        man.is_a_finn(morale, random);
        self.fighters.push(man);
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

    pub fn works(&self) -> &Works {
        &self.works
    }

    /// Whether this squad keeps down instead of shooting.
    pub fn is_down(&self, squad: usize) -> bool {
        self.down[squad]
    }

    /// Whether this fighter keeps down, where the enemy hardly sees them.
    pub fn keeps_down(&self, fighter: &Fighter) -> bool {
        match fighter.role {
            Role::Leader => self.leader_down,
            Role::Finn(squad) => self.down[squad] && fighter.hunts.is_none() && !fighter.flees,
            Role::Engineer | Role::Soviet(_) => false,
        }
    }

    /// Squads present, with the reserve last once it has arrived.
    pub fn squads(&self) -> usize {
        self.tasks.len()
    }

    /// How much a squad has been through, or nothing if none of it is left.
    pub fn seasoning(&self, squad: usize) -> Option<Seasoning> {
        let men = self.fighters.iter();
        let its_men = men.filter(|man| man.role == Role::Finn(squad) && !man.fallen);
        let average = Morale::of_all(its_men.map(|man| man.morale))?;
        Some(Seasoning::of(average.experience()))
    }

    /// How much the Platoon Leader has been through.
    pub fn leader_seasoning(&self) -> Seasoning {
        Seasoning::of(self.leader().morale.experience())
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

    /// Whether any of the platoon who are here are left, even if they have run.
    pub(crate) fn anyone_left(&self) -> bool {
        self.fighters.iter().any(|fighter| {
            let runs = fighter.flees && !fighter.fallen;
            (fighter.can_fight() || runs) && !fighter.role.is_soviet()
        })
    }

    /// Runners who haven't come back and aren't presumed dead yet.
    pub fn runners_out(&self) -> usize {
        self.count(|fighter| fighter.errand.is_some() && !fighter.fallen)
    }

    /// Whether one of the men who can work the radio is still standing.
    pub fn radio_man_stands(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.radio_man && !fighter.fallen && !fighter.flees)
    }

    /// Men who could carry a Report.
    pub fn possible_runners(&self) -> usize {
        self.count(Fighter::can_run)
    }

    pub(crate) fn attack_underway(&self) -> bool {
        self.wave_fighting
    }

    pub(crate) fn count(&self, test: impl Fn(&Fighter) -> bool) -> usize {
        self.fighters.iter().filter(|fighter| test(fighter)).count()
    }

    /// Which way the Platoon Leader runs from now on. Only the direction counts.
    pub(crate) fn walk(&mut self, direction: Spot) {
        self.walk = direction;
    }

    pub(crate) fn send(&mut self, squad: usize, spot: Spot) {
        let spot = self.on_the_ground(spot);
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Hold(spot);
            self.end_hunts(squad);
        }
    }

    pub(crate) fn follow(&mut self, squad: usize) {
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Follow;
            self.end_hunts(squad);
        }
    }

    /// A squad that is sent somewhere takes its hunters along.
    fn end_hunts(&mut self, squad: usize) {
        for fighter in &mut self.fighters {
            if fighter.role == Role::Finn(squad) {
                fighter.hunts = None;
            }
        }
    }

    /// Has a squad keep down, or open fire again.
    pub(crate) fn keep_down(&mut self, squad: usize, down: bool) {
        if let Some(squad) = self.down.get_mut(squad) {
            *squad = down;
        }
    }

    pub(crate) fn next_wave_at(&self) -> u64 {
        self.next_wave_at
    }

    /// The whole platoon goes to the rear, its leader included.
    pub(crate) fn withdraw(&mut self) {
        self.down.fill(false);
        for fighter in &mut self.fighters {
            fighter.hunts = None;
        }
        self.walk = Spot::new(0.0, 1.0);
        for (squad, task) in self.tasks.iter_mut().enumerate() {
            *task = Task::Hold(Spot::new((squad as f32 - 1.0) * 36.0, REAR));
        }
    }

    /// The reserve comes, or fills up again if it came on an earlier day. Returns how many men came.
    pub(crate) fn reserve_arrives(&mut self, random: &mut SeededRandom) -> usize {
        if self.squads() == SQUADS {
            self.tasks.push(Task::Hold(Spot::new(0.0, LINE + 4.0)));
            self.down.push(false);
        }
        let there = self.count(|man| man.role == Role::Finn(SQUADS));
        for man in there..MEN_IN_THE_RESERVE {
            let spot = Spot::new(self.post_of(SQUADS, man).x, EDGE);
            let mut finn = Fighter::new(Role::Finn(SQUADS), spot, 0);
            finn.radio_man = man == RADIO_MAN;
            if let Some(nerves) = &self.nerves {
                finn.is_a_finn(nerves.usual, random);
            }
            self.fighters.push(finn);
        }
        MEN_IN_THE_RESERVE.saturating_sub(there)
    }

    /// Headquarters sends another radio man.
    pub(crate) fn radio_man_arrives(&mut self, random: &mut SeededRandom) {
        let squad = self.weakest_squad();
        let spot = Spot::new(self.post_of(squad, MEN_IN_A_SQUAD / 2).x, EDGE);
        let mut man = Fighter::new(Role::Finn(squad), spot, 0);
        man.radio_man = true;
        if let Some(nerves) = &self.nerves {
            man.is_a_finn(nerves.usual, random);
        }
        self.fighters.push(man);
    }

    /// Whether one of the men who can work the radio hasn't fallen, even if he has run.
    pub(crate) fn radio_man_is_alive(&self) -> bool {
        let mut fighters = self.fighters.iter();
        fighters.any(|fighter| fighter.radio_man && !fighter.fallen)
    }

    /// Sends one man for each of these out with a Report. Each says whether he will be killed.
    pub(crate) fn send_runners(&mut self, report: usize, killed: &[bool], back_at: u64) {
        for killed in killed {
            let runner = self.next_runner();
            self.fighters[runner].hunts = None;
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

    /// The Platoon Leader throws a charge at a tank close by, or shoots at the Soviet nearest to
    /// where they aim.
    pub(crate) fn leader_shoots(&mut self, aim: Spot, now: u64, random: &mut SeededRandom) {
        let leader = self.fighters[0];
        if leader.fallen || leader.ready_at > now {
            return;
        }
        let aimed_at = |tank: &usize| self.tanks[*tank].spot.distance(aim) <= LEADER_AIM_RADIUS;
        let tank =
            (0..self.tanks.len()).find(|tank| aimed_at(tank) && self.can_throw(0, *tank, now));
        if let Some(tank) = tank {
            self.fighters[0].ready_at = now + LEADER_RELOAD;
            self.throw(0, tank, now, random);
            return;
        }
        let target = self
            .nearest_enemy(leader.role, aim)
            .filter(|target| self.fighters[*target].spot.distance(aim) <= LEADER_AIM_RADIUS);
        self.fighters[0].ready_at = now + LEADER_RELOAD;
        self.fighters[0].heading = leader.spot.heading_to(aim);
        match target {
            Some(target) => {
                let nerves = if self.nerves.is_some() {
                    leader.morale.steadiness()
                } else {
                    1.0
                };
                let aim = LEADER_AIM * leader.shoots() * nerves;
                self.shoot(leader.spot, target, aim, now, random);
            }
            None => self.shots.push(Shot {
                from: leader.spot,
                to: aim,
                weapon: Weapon::Rifle,
                at: now,
            }),
        }
    }

    /// Whoever is close to where a shell lands may be hit, above all if he is on his feet.
    pub(crate) fn shell_lands(&mut self, spot: Spot, random: &mut SeededRandom) -> Option<Event> {
        let leader_stood = !self.leader().fallen;
        self.works.shell_lands(spot);
        if let Some(nerves) = &mut self.nerves {
            nerves.shell_lands(spot);
        }
        for fighter in &mut self.fighters {
            if fighter.fallen || !fighter.is_here() {
                continue;
            }
            let on_his_feet = fighter.spot != fighter.was;
            let cover = self.works.cover_at(fighter.spot);
            let chance = cover.hit_by_a_shell(fighter.spot.distance(spot), on_his_feet);
            fighter.fallen = chance > 0.0 && random.chance(chance);
        }
        (leader_stood && self.leader().fallen).then_some(Event::LeaderFell)
    }

    pub(crate) fn step(&mut self, now: u64, random: &mut SeededRandom) -> Vec<Event> {
        let mut events = Vec::new();
        let leader_stood = !self.leader().fallen;
        self.shots
            .retain(|shot| now.saturating_sub(shot.at) < shot.weapon.shows_for());
        if now == self.next_wave_at {
            self.send_wave(now, random);
            events.push(Event::AttackBegan);
        }
        let leader_was_quiet = now >= self.leader().ready_at + STAYS_ENGAGED;
        self.leader_down = leader_was_quiet && self.down.iter().all(|down| *down);
        self.answer_the_trench(now);
        self.drive_tanks(now, random);
        self.cut_the_wire();
        self.move_everyone(now);
        self.check_runners(now, &mut events);
        if self.wave_fighting {
            self.everyone_shoots(now, random);
            self.bunkers_shoot(now, random);
            self.tanks_shoot(now, random, &mut events);
            self.fight_hand_to_hand(now, random);
            self.blow_up_bunkers(random, &mut events);
            self.throw_charges(now, random);
            self.settle_wave(&mut events);
        }
        self.feel(now, random, &mut events);
        if events.contains(&Event::AttackBeaten) {
            self.everyone_wins(self.part_lost());
        }
        let destroyed = self.wrecks();
        events.extend((self.destroyed_told..destroyed).map(|_| Event::TankDestroyed));
        self.destroyed_told = destroyed;
        if leader_stood && self.leader().fallen {
            events.push(Event::LeaderFell);
        }
        events
    }

    /// How the fight has ended, once the Soviets are through or it is dark.
    pub(crate) fn ending(&self, dark: bool) -> Option<Ending> {
        if self.is_broken_through() {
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

    /// Whether enough Soviets are past the line for the platoon to lose it.
    pub(crate) fn is_broken_through(&self) -> bool {
        self.past_the_line >= self.breakthrough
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
                // Without a trench, squads go one behind the other.
                let row = if self.works.are_missing() { squad } else { 0 };
                Spot::new(leader.x, leader.z + 3.0 + 4.0 * row as f32)
            }
        };
        // Every other man stands a little further back, so the line isn't ruler-straight.
        self.on_the_ground(Spot::new(
            centre.x + along,
            centre.z + (man % 2) as f32 * 1.5,
        ))
    }

    fn send_wave(&mut self, now: u64, random: &mut SeededRandom) {
        let role = Role::Soviet(self.waves_sent);
        let Attackers {
            men,
            tanks,
            experience,
            drill,
            ..
        } = self.wave;
        let ahead = if drill.follows_the_barrage {
            BEHIND_THE_SHELLS
        } else {
            0.0
        };
        self.lost_before = self.losses();
        self.destroyed_before = self.wrecks();
        self.fallen_before = 0;
        for _ in 0..men {
            let x = random.between(-50.0, 50.0);
            let (spot, goal) = match self.they_stay_at {
                Some(there) => {
                    let spot = Spot::new(there.x + x, there.z + random.between(-8.0, 8.0));
                    let spot = spot.on_the_battlefield();
                    (spot, spot)
                }
                None => (
                    Spot::new(x, random.between(-EDGE, NEAREST_START) + ahead),
                    Spot::new(x, EDGE),
                ),
            };
            let mut soviet = Fighter::new(role, spot, now);
            soviet.goal = goal;
            soviet.rhythm = random.pick(RHYTHMS);
            soviet.morale = soviet.morale.with_experience(experience);
            self.fighters.push(soviet);
        }
        for _ in 0..tanks {
            let x = random.between(-45.0, 45.0);
            let tank = match self.they_stay_at {
                Some(there) => Tank::that_stays(Spot::new(there.x + x, there.z), now),
                None => Tank::new(x, now),
            };
            self.tanks.push(tank.is_any_model(random));
        }
        self.waves_sent += 1;
        self.wave_fighting = true;
        self.next_wave_at = if self.waves_sent < WAVES && !self.in_the_sector {
            now + random.pick(BETWEEN_WAVES)
        } else {
            u64::MAX
        };
    }

    fn move_everyone(&mut self, now: u64) {
        // Whoever follows can catch up.
        let march = self.on_the_way.map_or(MARCH, |pace| pace * 1.2);
        let mut men_seen = vec![0; self.tasks.len()];
        for index in 0..self.fighters.len() {
            let fighter = &mut self.fighters[index];
            fighter.was = fighter.spot;
            if fighter.fallen {
                if let Role::Finn(squad) = fighter.role {
                    men_seen[squad] += 1;
                }
                continue;
            }
            let mut fighter = *fighter;
            let (goal, pace) = match fighter.role {
                Role::Leader => {
                    let walk = self.walk;
                    let ahead = Spot::new(fighter.spot.x + walk.x, fighter.spot.z + walk.z);
                    let pace = self.on_the_way.unwrap_or(LEADER_RUN);
                    (self.on_the_ground(ahead), pace)
                }
                Role::Finn(squad) => {
                    let man = men_seen[squad];
                    men_seen[squad] += 1;
                    let goal = if fighter.errand.is_some() {
                        Spot::new(fighter.spot.x, EDGE)
                    } else {
                        self.post_of(squad, man)
                    };
                    let to_the_rear = Spot::new(fighter.spot.x, REAR);
                    match fighter.hunts {
                        _ if fighter.flees => (to_the_rear, FLEES),
                        Some(tank) => (self.beside(tank, fighter.spot), HUNT),
                        None => (goal, march),
                    }
                }
                Role::Engineer => (fighter.goal, MARCH),
                Role::Soviet(_) => self.attackers_way(&fighter),
            };
            if !fighter.stops_to_shoot(now) {
                fighter.move_towards(goal, pace);
            }
            self.fighters[index] = fighter;
        }
    }

    /// Where an attacker goes next and how fast. They stop in front of barbed wire until there is a gap,
    /// and go for the men in the trench once they are through.
    fn attackers_way(&self, soviet: &Fighter) -> (Spot, f32) {
        let (spot, goal) = (soviet.spot, soviet.goal);
        if self.works.tangles(spot) {
            (goal, ATTACK * TANGLED)
        } else if !soviet.attacks() {
            (goal, ATTACK)
        } else if self.works.wire_is_ahead(spot) {
            (self.way_through_the_wire(soviet), ATTACK)
        } else {
            let finn = self.nearest_of(spot, |man| man.holds());
            let finn = finn.map(|index| self.fighters[index].spot);
            match finn.filter(|finn| finn.distance(spot) <= STORMS_WITHIN) {
                Some(finn) => (finn, STORM),
                None => (goal, ATTACK),
            }
        }
    }

    fn way_through_the_wire(&self, soviet: &Fighter) -> Spot {
        let spot = soviet.spot;
        let in_front = BARBED_WIRE.start() - IN_FRONT_OF_IT;
        if let Some(x) = soviet.cuts {
            // They kneel side by side.
            let beside = (soviet.rhythm % CUTTERS as u64) as f32 - 1.0;
            return Spot::new(x + beside, in_front);
        }
        match self.works.nearest_gap(spot.x) {
            Some(gap) if spot.z >= SEES_THE_GAP_FROM => {
                let sideways = (gap - spot.x).abs();
                if sideways < Works::GAP_WIDTH / 2.0 - 1.0 {
                    Spot::new(spot.x, EDGE)
                } else {
                    Spot::new(gap, (spot.z + sideways).min(in_front.max(spot.z)))
                }
            }
            Some(_) => soviet.goal,
            None => Spot::new(spot.x, soviet.covers_from().max(spot.z)),
        }
    }

    /// Soviets who stay where they are come at a strongpoint that fires at them.
    fn answer_the_trench(&mut self, now: u64) {
        let is_fired_on = self.wave_fighting && now < self.last_fire_at + STAYS_ENGAGED;
        if !is_fired_on || self.works.are_missing() || self.they_stay_at.take().is_none() {
            return;
        }
        for fighter in &mut self.fighters {
            if fighter.role.is_soviet() {
                fighter.goal = Spot::new(fighter.spot.x, EDGE);
            }
        }
        self.tanks.iter_mut().for_each(Tank::sets_off);
    }

    /// A few of the attackers cut gaps in the barbed wire, and others take over from those who fall.
    fn cut_the_wire(&mut self) {
        for x in CUTS_AT {
            let is_close = |gap: f32| (gap - x).abs() <= CLOSE_TO_A_GAP;
            let there = Spot::new(x, BARBED_WIRE.start() - IN_FRONT_OF_IT);
            if self.works.are_missing() || self.works.nearest_gap(x).is_some_and(is_close) {
                for man in &mut self.fighters {
                    man.cuts = man.cuts.filter(|at| *at != x);
                }
                continue;
            }
            let cuts = |man: &Fighter| man.attacks() && man.cuts == Some(x);
            for _ in self.count(cuts)..CUTTERS {
                let free = |man: &Fighter| {
                    man.attacks() && man.cuts.is_none() && self.works.wire_is_ahead(man.spot)
                };
                let Some(next) = self.nearest_of(there, free) else {
                    break;
                };
                self.fighters[next].cuts = Some(x);
            }
            let at_work = |man: &Fighter| cuts(man) && man.spot.distance(there) <= CUTTERS as f32;
            for _ in 0..self.count(at_work) {
                self.works.is_cut(x);
            }
        }
    }

    /// Men who meet in the trench or in front of it fight until one of them falls.
    fn fight_hand_to_hand(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.fighters.len() {
            let soviet = self.fighters[index];
            if !soviet.role.is_soviet() || soviet.fallen {
                continue;
            }
            let Some(other) = self.nearest_of(soviet.spot, Fighter::holds) else {
                continue;
            };
            let finn = self.fighters[other];
            if finn.spot.distance(soviet.spot) > HAND_TO_HAND || !random.chance(ONE_FALLS) {
                continue;
            }
            let in_a_trench = matches!(
                self.works.cover_at(finn.spot),
                Cover::Trench | Cover::Bunker
            );
            let better_placed = if in_a_trench { TRENCH_WINS } else { 0.5 };
            let ours = finn.shoots() * better_placed;
            let theirs = soviet.shoots() * (1.0 - better_placed);
            let finn_wins = random.chance(ours / (ours + theirs));
            let (winner, loser) = if finn_wins {
                (other, index)
            } else {
                (index, other)
            };
            self.shots.push(Shot {
                from: self.fighters[winner].spot,
                to: self.fighters[loser].spot,
                weapon: Weapon::Rifle,
                at: now,
            });
            self.fighters[loser].fallen = true;
        }
    }

    /// Whoever of these is closest to a spot.
    pub(crate) fn nearest_of(
        &self,
        spot: Spot,
        wanted: impl Fn(&Fighter) -> bool,
    ) -> Option<usize> {
        let men = self.fighters.iter().enumerate();
        men.filter(|(_, man)| wanted(man))
            .min_by(|(_, a), (_, b)| a.spot.distance(spot).total_cmp(&b.spot.distance(spot)))
            .map(|(index, _)| index)
    }

    /// Whether an attacker lies in front of the barbed wire, where others are cutting it.
    pub fn lies_down(&self, fighter: &Fighter) -> bool {
        fighter.attacks()
            && fighter.spot == fighter.was
            && fighter.spot.z >= COVERS_FROM - COVERS_DEPTH as f32
            && self.works.wire_is_ahead(fighter.spot)
    }

    /// A spot close enough to a tank to use a charge, on this side of it.
    fn beside(&self, tank: usize, from: Spot) -> Spot {
        let tank = self.tanks[tank].spot;
        let distance = tank.distance(from);
        let close = THROWS_WITHIN - 2.0;
        if distance <= close {
            from
        } else {
            tank.between(from, close / distance)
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
                errand.gone = fighter.spot.z >= EDGE;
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
            let busy = by_hand || self.keeps_down(&fighter);
            if !fighter.can_fight() || moving || busy || fighter.ready_at > now {
                continue;
            }
            let in_reach =
                |target: &usize| self.fighters[*target].spot.distance(fighter.spot) < FURTHEST_SHOT;
            let seen = self.nearest_enemy(fighter.role, fighter.spot);
            let seen = seen.filter(in_reach).map(|target| (target, 1.0));
            let target = seen.or_else(|| {
                // They know where the trench is, and where shots have just come from.
                let knows = !self.works.are_missing() || now < self.last_fire_at + STAYS_ENGAGED;
                let shoots_blindly = fighter.role.is_soviet() && knows;
                let hidden = self.nearest_of(fighter.spot, |man| shoots_blindly && man.holds());
                hidden.filter(in_reach).map(|target| (target, BLINDLY))
            });
            if let Some((target, sees)) = target {
                let there = self.fighters[target].spot;
                if self.has_the_automatic(index) && there.distance(fighter.spot) <= AUTOMATIC_WITHIN
                {
                    self.fighters[index].ready_at = now + random.pick(MACHINE_GUN_RELOAD);
                    self.fighters[index].heading = fighter.spot.heading_to(there);
                    let aim = FINNISH_AIM * fighter.shoots();
                    self.fire_a_burst(fighter.spot, target, aim, now, random);
                    continue;
                }
                self.fighters[index].ready_at = now + random.pick(RELOAD);
                self.fighters[index].heading = fighter.spot.heading_to(self.fighters[target].spot);
                let aim = if fighter.role.is_soviet() {
                    SOVIET_AIM
                } else {
                    FINNISH_AIM
                };
                self.shoot(
                    fighter.spot,
                    target,
                    aim * sees * fighter.shoots(),
                    now,
                    random,
                );
            }
        }
    }

    /// Whether he is the first man of his squad who can fight.
    fn has_the_automatic(&self, index: usize) -> bool {
        let man = &self.fighters[index];
        let before_him = &self.fighters[..index];
        matches!(man.role, Role::Finn(_))
            && !before_him
                .iter()
                .any(|other| other.role == man.role && other.can_fight())
    }

    /// Attackers with charges go for the bunkers they reach.
    fn blow_up_bunkers(&mut self, random: &mut SeededRandom, events: &mut Vec<Event>) {
        if !self.wave.drill.blows_up_bunkers {
            return;
        }
        for index in 0..self.works.bunkers().len() {
            let bunker = self.works.bunkers()[index];
            let close = self.count(|man| {
                man.role.is_soviet()
                    && !man.fallen
                    && man.spot.distance(bunker.spot) <= REACHES_A_BUNKER_WITHIN
            });
            if !bunker.destroyed && (0..close).any(|_| random.chance(BLOWS_UP_A_BUNKER)) {
                self.lose_a_bunker(index, random, events);
            }
        }
    }

    /// Each bunker's machine gun fires to the front while someone in there can work it.
    fn bunkers_shoot(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.works.bunkers().len() {
            let bunker = self.works.bunkers()[index];
            let crew = |man: &Fighter| {
                matches!(man.role, Role::Finn(_))
                    && man.can_fight()
                    && !self.keeps_down(man)
                    && bunker.holds(man.spot)
            };
            if bunker.ready_at > now || !self.fighters.iter().any(crew) {
                continue;
            }
            let target = self
                .nearest_enemy_in(Role::Leader, bunker.spot, |spot| spot.z < bunker.spot.z)
                .filter(|target| self.fighters[*target].spot.distance(bunker.spot) < FURTHEST_SHOT);
            if let Some(target) = target {
                let firing = &mut self.works.bunkers_mut()[index];
                firing.ready_at = now + random.pick(MACHINE_GUN_RELOAD);
                firing.seen_until = now + STAYS_ENGAGED;
                self.fire_a_burst(bunker.spot, target, FINNISH_AIM, now, random);
            }
        }
    }

    fn nearest_enemy(&self, role: Role, spot: Spot) -> Option<usize> {
        self.nearest_enemy_in(role, spot, |_| true)
    }

    /// The nearest enemy among those who stand where they can be hit.
    fn nearest_enemy_in(
        &self,
        role: Role,
        spot: Spot,
        in_reach: impl Fn(Spot) -> bool,
    ) -> Option<usize> {
        let enemies = self.fighters.iter().enumerate().filter(|(_, other)| {
            !other.fallen
                && other.is_here()
                && in_reach(other.spot)
                && other.role.is_soviet() != role.is_soviet()
                && (!self.keeps_down(other) || other.spot.distance(spot) <= FINDS_HIDDEN_WITHIN)
        });
        enemies
            .min_by(|(_, a), (_, b)| a.spot.distance(spot).total_cmp(&b.spot.distance(spot)))
            .map(|(index, _)| index)
    }

    pub(crate) fn shoot(
        &mut self,
        from: Spot,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        self.is_seen_firing(from, at, Weapon::Rifle, now);
        self.may_hit(from, at, aim, now, random);
    }

    /// A machine gun sweeps the target and whoever is close to it.
    pub(crate) fn fire_a_burst(
        &mut self,
        from: Spot,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        self.is_seen_firing(from, at, Weapon::MachineGun, now);
        let target = self.fighters[at];
        let swept = |man: &Fighter| {
            man.is_here()
                && man.role.is_soviet() == target.role.is_soviet()
                && man.spot.distance(target.spot) <= SWEPT
        };
        let men = 0..self.fighters.len();
        let swept: Vec<usize> = men.filter(|man| swept(&self.fighters[*man])).collect();
        for _ in 0..BURST {
            let man = swept[random.pick(0..=swept.len() as u64 - 1) as usize];
            if !self.fighters[man].fallen {
                self.may_hit(from, man, aim * SPRAYED, now, random);
            }
        }
    }

    fn is_seen_firing(&mut self, from: Spot, at: usize, weapon: Weapon, now: u64) {
        let target = self.fighters[at];
        self.shots.push(Shot {
            from,
            to: target.spot,
            weapon,
            at: now,
        });
        if target.role.is_soviet() {
            self.last_fire_at = now;
        }
    }

    fn may_hit(&mut self, from: Spot, at: usize, aim: f32, now: u64, random: &mut SeededRandom) {
        let target = self.fighters[at];
        let closeness = (1.0 - from.distance(target.spot) / FURTHEST_SHOT).max(0.0);
        if random.chance(aim * closeness * self.exposed(&target, now)) {
            self.fighters[at].fallen = true;
        }
    }

    /// How much of the chance to be hit someone's cover leaves.
    fn exposed(&self, target: &Fighter, now: u64) -> f32 {
        let behind_a_tank = |tank: &Tank| {
            tank.state == TankState::Attacking
                && tank.spot.z > target.spot.z
                && tank.spot.distance(target.spot) <= BEHIND
        };
        let cover = self.works.cover_at(target.spot);
        // Attackers don't know the trench, so it is only good for the platoon.
        let cover = if target.role.is_soviet() && cover == Cover::Trench {
            Cover::Trees
        } else {
            cover
        };
        let hidden = if self.keeps_down(target) {
            KEEPING_DOWN
        } else if target.role.is_soviet() && self.tanks.iter().any(behind_a_tank) {
            BEHIND_A_TANK
        } else if self.lies_down(target) || self.wave.drill.rushes && target.stops_to_shoot(now) {
            LIES_DOWN
        } else {
            1.0
        };
        cover.chance_left() * hidden / target.hides()
    }

    /// Lets Soviets through the line, turns a beaten wave back, and notices when it is gone.
    fn settle_wave(&mut self, events: &mut Vec<Event>) {
        let fallen = self.fallen_in_this_wave();
        if fallen * MEN_IN_A_WAVE >= self.wave.men * WAVE_BREAKS_AT {
            self.turn_the_wave_back();
        }
        let past = |fighter: &Fighter| {
            fighter.role.is_soviet() && !fighter.fallen && fighter.spot.z > BEHIND_THE_LINE
        };
        self.past_the_line += self.count(past);
        self.fighters.retain(|fighter| {
            let home = fighter.role.is_soviet() && fighter.spot.z <= -EDGE;
            fighter.fallen || !(home || past(fighter))
        });
        let infantry_left = self.count(|fighter| fighter.role.is_soviet() && !fighter.fallen) > 0;
        if !infantry_left {
            self.turn_the_wave_back();
        }
        if !infantry_left && !self.tanks_run() {
            self.wave_fighting = false;
            if !self.in_the_sector && self.waves_sent < WAVES {
                self.wave = Attackers::new(MEN_IN_A_WAVE, TANKS[self.waves_sent]);
            }
            events.push(Event::AttackBeaten);
        }
    }

    fn turn_the_wave_back(&mut self) {
        for fighter in &mut self.fighters {
            if fighter.role.is_soviet() {
                fighter.goal = Spot::new(fighter.spot.x, -EDGE);
            }
        }
        for tank in &mut self.tanks {
            tank.turn_back();
        }
    }
}

/// What someone starts a day with.
fn charges_of(role: Role) -> u32 {
    match role {
        Role::Leader => LEADER_CHARGES,
        Role::Finn(_) => CHARGES,
        Role::Engineer | Role::Soviet(_) => 0,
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
            cuts: None,
            errand: None,
            charges: charges_of(role),
            next_throw_at: 0,
            hunts: None,
            morale: Morale::usual(0, 0.0),
            skills: Skills::AVERAGE,
            flees: false,
            is_missed: false,
        }
    }

    /// Gives him this much Morale, and Skills of his own.
    fn is_a_finn(&mut self, morale: Morale, random: &mut SeededRandom) {
        self.skills = Skills::of_a_finn(random);
        self.morale = morale.with_nerve(skill::any(random) + FINNS_ARE_BETTER_BY);
    }

    /// How well they shoot, where 1 is average and new.
    fn shoots(&self) -> f32 {
        self.skills.shooting * grown(self.morale.experience())
    }

    /// How well they hide and use cover, where 1 is average and new.
    fn hides(&self) -> f32 {
        self.skills.fieldcraft * grown(self.morale.experience())
    }

    /// He leaves everything and runs to the rear.
    pub(crate) fn runs(&mut self) {
        self.flees = true;
        self.hunts = None;
    }

    /// Whether they are on the Battlefield. A runner who has left it isn't, dead or alive.
    pub fn is_here(&self) -> bool {
        self.errand.is_none_or(|errand| !errand.gone)
    }

    /// Whether they are standing and free to fight.
    pub fn can_fight(&self) -> bool {
        !self.fallen && !self.flees && self.errand.is_none() && self.role != Role::Engineer
    }

    pub(crate) fn holds(&self) -> bool {
        self.can_fight() && !self.role.is_soviet() && self.spot.z < BEHIND_THE_LINE
    }

    pub(crate) fn can_run(&self) -> bool {
        self.can_fight() && matches!(self.role, Role::Finn(_)) && !self.radio_man
    }

    /// Where they are this far into the next step.
    pub fn drawn_at(&self, part_of_step: f32) -> Spot {
        self.was.between(self.spot, part_of_step)
    }

    /// Whether this is a Soviet who comes at the platoon and hasn't been turned back.
    fn attacks(&self) -> bool {
        self.role.is_soviet() && !self.fallen && self.goal.z > 0.0
    }

    /// Where he lies down to shoot while others cut the barbed wire.
    fn covers_from(&self) -> f32 {
        COVERS_FROM - (self.rhythm % COVERS_DEPTH) as f32
    }

    /// Nobody stops who cuts the barbed wire or is past it.
    fn stops_to_shoot(&self, now: u64) -> bool {
        self.attacks()
            && self.cuts.is_none()
            && (-FIELD_EDGE - 20.0..*BARBED_WIRE.start()).contains(&self.spot.z)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_squad_is_as_seasoned_as_its_own_men() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        for man in &mut battle.fighters {
            if man.role == Role::Finn(1) {
                man.morale = man.morale.with_experience(1.0);
            }
        }
        assert_eq!(battle.seasoning(0), Some(Seasoning::Green));
        assert_eq!(battle.seasoning(1), Some(Seasoning::Veteran));
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Finn(1);
        }
        assert_eq!(battle.seasoning(1), None);
    }

    #[test]
    fn a_man_shoots_and_hides_as_well_as_his_skills_and_experience_allow() {
        let mut man = Battle::new(&mut SeededRandom::new(1)).fighters[1];
        man.skills = Skills {
            shooting: 0.8,
            fieldcraft: 1.2,
        };
        for (experience, shoots, hides) in [(0.0, 0.8, 1.2), (1.0, 1.2, 1.8)] {
            man.morale = man.morale.with_experience(experience);
            assert!((man.shoots() - shoots).abs() < 1e-5 && (man.hides() - hides).abs() < 1e-5);
        }
    }

    #[test]
    fn a_platoon_takes_all_its_men_to_a_new_line() {
        let random = &mut SeededRandom::new(1);
        let usual = Morale::usual(50, 1.0);
        for men in [8, 40, 52] {
            let battle = Battle::in_the_sector(men, usual, Nerves::new(usual, 0), random);
            assert_eq!(battle.alive(), men);
            assert!(battle.fighters().iter().all(|man| man.spot.z < EDGE));
        }
    }

    #[test]
    fn new_men_come_up_from_behind_and_have_the_usual_morale() {
        let random = &mut SeededRandom::new(1);
        let usual = Morale::usual(50, 1.0);
        let nerves = || Nerves::new(usual, 0);
        let mut battle = Battle::in_the_sector(40, Morale::usual(0, 0.0), nerves(), random);
        battle.new_day(45, nerves(), random);
        assert_eq!(battle.alive(), 45);
        let new = &battle.fighters()[40..];
        assert!(
            new.iter()
                .all(|man| man.spot.z == EDGE && man.morale.left() == usual.left())
        );
    }

    #[test]
    fn a_new_leader_takes_the_place_of_a_man_who_ran() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(40, Morale::usual(50, 1.0), nerves(), random);
        let last = Role::Finn(battle.squads() - 1);
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Leader || man.role == last;
            man.runs();
        }
        let men = battle.alive();
        battle.new_day(men, nerves(), random);
        assert_eq!(battle.alive(), men);
        assert!(!battle.leader().flees);
        assert_eq!(battle.leader().spot, Spot::new(0.0, LINE + 2.0));
    }

    #[test]
    fn nobody_is_left_once_those_who_ran_have_fallen() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.iter_mut().for_each(Fighter::runs);
        assert!(battle.anyone_left());
        for man in &mut battle.fighters {
            man.fallen = true;
        }
        assert!(!battle.anyone_left());
    }

    #[test]
    fn soviets_who_fell_before_midnight_stay_dead_in_an_attack_that_goes_on() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(40, Morale::usual(50, 1.0), nerves(), random);
        battle.will_be_attacked(0, Attackers::new(40, 0));
        let mut now = 0;
        while battle.wave_left().0 > 30 {
            battle.step(now, random);
            now += 1;
        }
        battle.new_day(40, nerves(), random);
        assert_eq!(battle.wave_left(), (30, 0));
        for _ in 0..200 {
            battle.step(now, random);
            now += 1;
            assert!(battle.wave_left().0 <= 30);
        }
    }

    /// A strongpoint whose men keep down while this many attack it.
    fn attacked(men: usize, tanks: usize, random: &mut SeededRandom) -> Battle {
        let nerves = Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(40, Morale::usual(50, 1.0), nerves, random);
        (0..battle.squads()).for_each(|squad| battle.keep_down(squad, true));
        battle.will_be_attacked(0, Attackers::new(men, tanks));
        battle
    }

    fn soviets(battle: &Battle) -> impl Iterator<Item = &Fighter> + Clone {
        battle
            .fighters
            .iter()
            .filter(|man| man.role.is_soviet() && !man.fallen)
    }

    /// Steps until this is so, and says which step it was then.
    fn until(
        battle: &mut Battle,
        random: &mut SeededRandom,
        done: impl Fn(&Battle) -> bool,
    ) -> u64 {
        for now in 0..steps_in(300) {
            battle.step(now, random);
            if done(battle) {
                return now;
            }
        }
        panic!("it never happens");
    }

    #[test]
    fn a_few_men_cut_the_wire_while_the_others_lie_down_and_shoot() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        let mut blind = 0;
        for now in 0..steps_in(300) {
            battle.step(now, random);
            if !battle.works.gaps().is_empty() {
                break;
            }
            let cutters = |x| soviets(&battle).filter(|man| man.cuts == Some(x)).count();
            assert_eq!(CUTS_AT.map(cutters), [CUTTERS; 2]);
            assert!(soviets(&battle).all(|man| man.spot.z <= 5.0));
            let others = soviets(&battle).filter(|man| man.cuts.is_none());
            assert!(others.clone().all(|man| man.spot.z <= COVERS_FROM));
            for man in others.filter(|man| battle.lies_down(man)) {
                blind += battle
                    .shots
                    .iter()
                    .filter(|shot| shot.at == now && shot.from == man.spot)
                    .count();
            }
        }
        assert!(blind > 5, "{blind}");
        let mut gaps = battle.works.gaps().to_vec();
        gaps.sort_by(f32::total_cmp);
        assert!(gaps.iter().all(|gap| CUTS_AT.contains(gap)));
    }

    #[test]
    fn others_take_over_from_wire_cutters_who_fall() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.step(0, random);
        for man in battle.fighters.iter_mut().filter(|man| man.cuts.is_some()) {
            man.fallen = true;
        }
        until(&mut battle, random, |battle| battle.works.gaps().len() == 2);
        let cutting = soviets(&battle).filter(|man| man.cuts.is_some());
        assert!(cutting.count() <= CUTTERS);
        battle.step(steps_in(300), random);
        assert!(soviets(&battle).all(|man| man.cuts.is_none()));
    }

    #[test]
    fn nobody_cuts_wire_next_to_a_gap_or_where_there_is_none() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.works.flatten(Spot::new(-15.0, 7.0));
        battle.works.flatten(Spot::new(45.0, 7.0));
        battle.step(0, random);
        assert!(soviets(&battle).all(|man| man.cuts != Some(-25.0)));
        let right = soviets(&battle).filter(|man| man.cuts == Some(25.0));
        assert_eq!(right.count(), CUTTERS);
        let mut in_the_country = attacked(50, 0, random);
        let line = crate::terrain::Point {
            east: 3_000.0,
            north: 2_300.0,
        };
        in_the_country.works = Works::on(Site::in_the_country(line, 0.0));
        in_the_country.step(0, random);
        assert!(soviets(&in_the_country).all(|man| man.cuts.is_none()));
    }

    #[test]
    fn attackers_storm_the_trench_and_fight_there_hand_to_hand() {
        let (mut finns, mut fallen) = (0, 0);
        for seed in 0..6 {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(50, 0, random);
            let in_the_trench = |battle: &Battle| {
                let near = |man: &Fighter| {
                    let enemy = battle.nearest_of(man.spot, Fighter::holds);
                    enemy.is_some_and(|it| battle.fighters[it].spot.distance(man.spot) < 1.0)
                };
                soviets(battle).any(near)
            };
            let now = until(&mut battle, random, in_the_trench);
            let (before, standing) = (battle.losses(), battle.soviet_losses());
            for later in 1..=steps_in(30) {
                battle.step(now + later, random);
            }
            finns += battle.losses() - before;
            // Everyone keeps down, so only men who are fought hand to hand can hit anyone.
            fallen += battle.soviet_losses() - standing;
        }
        assert!(finns > 30 && fallen > 30, "{finns} {fallen}");
    }

    #[test]
    fn soviets_who_wait_near_a_strongpoint_come_at_it_once_it_fires() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(20, 1, random);
        battle.will_meet(1_000, Attackers::new(20, 1), Spot::new(0.0, -40.0));
        for now in 1_000..1_400 {
            battle.step(now, random);
        }
        assert!(soviets(&battle).all(|man| man.spot.z < -30.0 && man.spot == man.was));
        battle.last_fire_at = 1_400;
        battle.step(1_400, random);
        assert!(soviets(&battle).all(Fighter::attacks));
        assert!(battle.tanks[0].spot.z > -40.0);
    }

    #[test]
    fn a_platoon_mends_its_wire_at_midnight_unless_it_is_attacked() {
        let random = &mut SeededRandom::new(1);
        for (is_attacked, gaps) in [(true, 1), (false, 0)] {
            let mut battle = attacked(50, 0, random);
            if is_attacked {
                battle.step(0, random);
            }
            battle.shell_lands(Spot::new(10.0, 7.0), random);
            assert_eq!(battle.works.gaps(), [10.0]);
            battle.new_day(40, Nerves::new(Morale::usual(50, 1.0), 0), random);
            assert_eq!(battle.works.gaps().len(), gaps);
        }
    }
}
