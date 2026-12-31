//! The generals above the divisions. Every evening they decide which division holds its line, goes back,
//! advances or attacks. The Finnish Corps Generals command their divisions, and the General of the Army those
//! without a corps. The Soviet Army General says where to attack, and sends men there.

use serde::{Deserialize, Serialize};

use crate::day::{DAY, HOUR};
use crate::dispatches::STAFF_TAKES;
use crate::points::Side;
use crate::sector::Sector;
use crate::tactics::Mastery;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit::Unit;
use crate::{Goal, Line, Place, Reason, SeededRandom};

/// When they plan.
const PLANS_AT: u64 = 21 * HOUR;
/// How far off a general with average judgement is when they count the enemy.
const MISCOUNTS: f32 = 0.3;
/// So many evenings in a row with the enemy behind the line are too many, if there are this many enemies for
/// each Finn.
const EVENINGS_TO_HOLD: u32 = 2;
const TOO_STRONG: f32 = 1.2;
/// With fewer enemies than this for each Finn, the line can move forward.
const WEAK: f32 = 0.5;
/// A division with fewer enemies than this for each of its men has nobody to fight, and can help another that
/// is no further away than this, in metres.
const NOBODY: f32 = 0.1;
const HELPS_WITHIN: f32 = 20_000.0;
/// So many Soviets behind the line have broken through it.
const A_BREACH: usize = 300;
/// Soviets with fewer men than this for each Finn don't attack, and with fewer than this they go back to what
/// they hold.
const CAN_ATTACK: f32 = 1.0;
const GO_BACK: f32 = 0.6;
/// An attack that is this much further from where they want to get, in metres, promises half as much.
const HALF_AS_GOOD: f32 = 50_000.0;
/// The part of those who wait behind one division that is sent to where the main attack is, each night, and
/// how long they march.
const SENT_ON: usize = 4;
const MARCH: u64 = DAY;

/// What the Soviets who come at one division have been told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effort {
    /// This is the main attack. Nobody waits.
    Main,
    /// Attack once there are enough men.
    #[default]
    Attack,
    /// Stay and hold what they have.
    Hold,
    /// Go back to what they hold.
    GoBack,
}

/// Men and tanks on their way from behind one division to behind another.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct March {
    to: usize,
    men: usize,
    tanks: usize,
    arrives_at: u64,
}

/// The plans of all these generals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HighCommand {
    /// Whether the Finnish ones plan at all.
    pub is_automatic: bool,
    random: SeededRandom,
    /// Which line each division held last evening, and for how many evenings in a row the enemy has been
    /// behind it.
    breached_for: Vec<(Line, u32)>,
    marches: Vec<March>,
}

/// What a general knows about a division when they plan.
#[derive(Clone, Debug, PartialEq)]
struct Situation {
    /// Whom it is under, from the closest to the highest.
    under: Vec<String>,
    /// Every line that it has, from the border to the rear, and which one it holds.
    lines: Vec<Line>,
    holds: usize,
    /// How many enemies there are for each of its men.
    pressure: f32,
    breached_for: u32,
    /// The closest Strategic Point that it has lost and that isn't before its line.
    lost: Option<Place>,
    middle: Point,
}

impl Situation {
    /// Whether the same general commands both, or the one of the first commands that of the other.
    fn is_beside(&self, other: &Self) -> bool {
        self.under.contains(&other.under[0]) || other.under.contains(&self.under[0])
    }

    fn stays(&self) -> (Goal, Reason) {
        (Goal::Hold(self.lines[self.holds]), Reason::StandFast)
    }

    fn goes_back(&self, reason: Reason) -> Option<(Goal, Reason)> {
        let next = self.lines.get(self.holds + 1)?;
        Some((Goal::Hold(*next), reason))
    }

    /// Whether it can't hold its line any longer.
    fn is_broken(&self) -> bool {
        self.breached_for >= EVENINGS_TO_HOLD && self.pressure >= TOO_STRONG
    }

    /// What it should do if nobody else mattered.
    fn alone(&self) -> (Goal, Reason) {
        if self.is_broken()
            && let Some(back) = self.goes_back(Reason::BrokenThrough)
        {
            return back;
        }
        if let Some(place) = self.lost.filter(|_| self.pressure < TOO_STRONG) {
            return (Goal::Attack(place), Reason::CanBeTakenBack);
        }
        let ahead = self.holds.checked_sub(1).map(|ahead| self.lines[ahead]);
        match ahead {
            Some(ahead) if self.breached_for == 0 && self.pressure < WEAK => {
                (Goal::Hold(ahead), Reason::EnemyIsWeak)
            }
            _ => self.stays(),
        }
    }

    /// Which line it is on after this, counted from the main line. Whatever lies before that counts as the
    /// main line.
    fn depth_after(&self, goal: Goal) -> usize {
        let line = match goal {
            Goal::Hold(line) => line,
            Goal::Attack(_) => self.lines[self.holds],
        };
        match line {
            Line::Ahead(_) | Line::Main => 0,
            Line::Intermediate => 1,
            Line::Rear => 2,
        }
    }
}

/// What each division is told. A division that is more than one line ahead of another one under the same
/// general goes back, and one without enemies helps the closest one that can't take back what it has lost.
fn plans(all: &[Situation]) -> Vec<(Goal, Reason)> {
    let mut plans: Vec<_> = all.iter().map(Situation::alone).collect();
    let is_alone = |number: usize, plans: &[(Goal, Reason)]| {
        let beside = all.iter().zip(plans);
        let beside = beside.filter(|(its, _)| its.is_beside(&all[number]));
        let depths = beside.map(|(its, (goal, _))| its.depth_after(*goal));
        depths.max() > Some(all[number].depth_after(plans[number].0) + 1)
    };
    // Whoever goes back can leave another one alone.
    while let Some((number, back)) = (0..all.len()).find_map(|number| {
        let back = all[number].goes_back(Reason::NeighboursWentBack)?;
        let is_new = plans[number].0 != back.0;
        (is_new && is_alone(number, &plans)).then_some((number, back))
    }) {
        plans[number] = back;
    }
    for (number, it) in all.iter().enumerate() {
        if it.pressure < NOBODY && plans[number].1 == Reason::StandFast {
            let in_need = all.iter().filter(|other| other.pressure >= TOO_STRONG);
            let in_need = in_need.filter_map(|other| {
                let away = other.middle.distance(it.middle);
                Some((other.lost?, away)).filter(|_| away <= HELPS_WITHIN)
            });
            if let Some((place, _)) = in_need.min_by(|(_, a), (_, b)| a.total_cmp(b)) {
                plans[number] = (Goal::Attack(place), Reason::HelpsANeighbour);
            }
        }
    }
    plans
}

/// How the Soviets are doing at one division.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Force {
    /// How many there are for each Finn that they expect.
    strength: f32,
    /// How far it is from here to where they want to get, in metres.
    to_the_goal: f32,
}

impl Force {
    /// How much an attack here promises.
    fn promises(&self) -> f32 {
        self.strength / (1.0 + self.to_the_goal / HALF_AS_GOOD)
    }
}

/// What the Soviets do at each division. Nobody commands any where there is no force.
fn efforts(forces: &[Option<Force>]) -> Vec<Option<Effort>> {
    let there = forces.iter().enumerate();
    let there = there.filter_map(|(number, it)| Some((number, (*it)?)));
    let can_attack = there.filter(|(_, force)| force.strength >= CAN_ATTACK);
    let best = can_attack.max_by(|(_, a), (_, b)| a.promises().total_cmp(&b.promises()));
    let effort = |(number, force): (usize, &Option<Force>)| {
        Some(match (*force)?.strength {
            _ if best.is_some_and(|(main, _)| main == number) => Effort::Main,
            ..GO_BACK => Effort::GoBack,
            ..CAN_ATTACK => Effort::Hold,
            _ => Effort::Attack,
        })
    };
    forces.iter().enumerate().map(effort).collect()
}

impl Sector {
    /// Whether the enemy is behind the line, or holds what the division has to hold.
    fn is_breached(&self) -> bool {
        let groups = self.army.groups.iter();
        let through = groups.filter(|it| it.is_there() && !it.is_retreating());
        let through = through.filter(|it| self.land.is_behind_the_line(it.at));
        let men: usize = through.map(|it| it.men).sum();
        men >= A_BREACH || !self.holders.holds_its_majors(Side::Finns)
    }

    fn situation(&self, breached_for: u32, miscounts: f32) -> Situation {
        let now = self.steps;
        let finns: usize = self.units.iter().map(|it| it.told_strength(now).0).sum();
        let soviets = self.army.standing() as f32 * miscounts;
        let parts = &self.land.front.parts;
        let middle = Point::from(parts[parts.len() / 2]);
        let lost = self.holders().filter(|(point, holder)| {
            let is_ours = point.belongs_to == Side::Finns && !self.land.is_covered(point);
            is_ours && *holder == Side::Soviets
        });
        let lost = lost.map(|(point, _)| point.place);
        let away = |place: &Place| self.land.away_from_the_line((*place).into());
        let lines: Vec<Line> = self.land.lines().iter().map(|land| land.line()).collect();
        let holds = lines.iter().position(|line| *line == self.land.line());
        Situation {
            under: self.land.finns.above.iter().map(|it| it.leads.clone()).collect(),
            holds: holds.expect("it is one of them"),
            lines,
            pressure: soviets / finns.max(1) as f32,
            breached_for,
            lost: lost.min_by(|a, b| away(a).total_cmp(&away(b))),
            middle,
        }
    }
}

impl Sector {
    /// The Army General has told their commander here what to do from the next day on.
    fn soviets_are_directed(&mut self, effort: Effort) {
        if self.army.effort == effort {
            return;
        }
        self.army.effort = effort;
        let because = self.trace.why(Thing::Plan);
        let id = self.happens(Who::SovietCommander, What::IsToldTo(effort), because);
        self.trace.is_also_because(Thing::Plan, id);
    }

    /// This part of those who wait behind the front, and of their tanks, leaves for another division.
    fn soviets_send_on(&mut self, part: usize) -> (usize, usize) {
        let (men, tanks) = self.army.sends_on(part);
        if men > 0 {
            let because = self.trace.why(Thing::Plan);
            self.happens(Who::SovietCommander, What::SendsMenAway(men), because);
        }
        (men, tanks)
    }

    /// They come from another division.
    fn soviets_are_sent(&mut self, men: usize, tanks: usize) {
        self.army.arrive(men, tanks);
        let because = self.trace.why(Thing::Plan);
        let id = self.happens(Who::SovietCommander, What::GetsMen(men), because);
        self.trace.is_also_because(Thing::Plan, id);
    }
}

impl HighCommand {
    pub fn new(sectors: usize, seed: u64) -> Self {
        Self {
            is_automatic: true,
            random: SeededRandom::new(seed),
            breached_for: vec![(Line::Main, 0); sectors],
            marches: Vec::new(),
        }
    }

    /// How many times as many enemies someone with this judgement counts as there are.
    fn miscounts(&mut self, mastery: Mastery) -> f32 {
        let off = MISCOUNTS * mastery.misjudges();
        self.random.between(1.0 - off, 1.0 + off)
    }

    /// Whoever is on the march arrives, and in the evening everyone plans. The Sectors are the divisions from
    /// the west to the east.
    pub fn goes_on(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        for march in self.marches.extract_if(.., |it| it.arrives_at <= now) {
            sectors[march.to].soviets_are_sent(march.men, march.tanks);
        }
        if now % DAY != PLANS_AT {
            return;
        }
        // Whoever plans nothing still draws the same chances, so that the button changes nothing else.
        let mut situations = Vec::new();
        for (number, sector) in sectors.iter().enumerate() {
            let miscounts = self.miscounts(sector.land.finns.above[0].skill);
            let line = sector.land.line();
            let (before, evenings) = self.breached_for[number];
            let evenings = if before == line { evenings } else { 0 };
            let evenings = if sector.is_breached() { evenings + 1 } else { 0 };
            self.breached_for[number] = (line, evenings);
            situations.push(sector.situation(evenings, miscounts));
        }
        for (sector, plan) in sectors.iter_mut().zip(plans(&situations)) {
            let slows = sector.land.finns.above[0].skill.slows_the_staff();
            let takes = self.random.pick(STAFF_TAKES) as f32 * slows;
            if self.is_automatic && sector.winner().is_none() {
                sector.is_directed(0, plan, takes as u64);
            }
        }
        self.soviets_plan(now, sectors);
    }

    fn soviets_plan(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let mut forces = Vec::new();
        for sector in sectors.iter() {
            let soviets = &sector.land.soviets;
            let (Some(general), Some(goal)) = (soviets.above.first(), soviets.goal) else {
                forces.push(None);
                continue;
            };
            let miscounts = self.miscounts(general.skill);
            let finns: usize = sector.units.iter().map(Unit::standing).sum();
            let men = sector.army.standing();
            forces.push((men > 0).then(|| Force {
                strength: men as f32 / (finns as f32 * miscounts).max(1.0),
                to_the_goal: sector.land.away_from_the_line(goal.into()),
            }));
        }
        let efforts = efforts(&forces);
        for (sector, effort) in sectors.iter_mut().zip(&efforts) {
            if let Some(effort) = effort {
                sector.soviets_are_directed(*effort);
            }
        }
        let Some(main) = efforts.iter().position(|it| *it == Some(Effort::Main)) else {
            return;
        };
        for (number, sector) in sectors.iter_mut().enumerate() {
            if number != main {
                let (men, tanks) = sector.soviets_send_on(SENT_ON);
                if men > 0 {
                    self.marches.push(March {
                        to: main,
                        men,
                        tanks,
                        arrives_at: now + MARCH,
                    });
                }
            }
        }
    }

    /// Everyone who is on the march.
    #[cfg(test)]
    fn men_on_the_march(&self) -> usize {
        self.marches.iter().map(|it| it.men).sum()
    }
}
