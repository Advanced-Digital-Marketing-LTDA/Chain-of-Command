//! The generals above the divisions. Every evening they decide which division holds its line, goes back,
//! advances or attacks. The Finnish Corps Generals command their divisions, and the General of the Army those
//! without a corps. The Soviet Army General says where to attack, and sends men there.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::commander::{Target, matters, targets};
use crate::corps::{is_finnish, pressure};
use crate::day::{DAY, HOUR};
use crate::dispatches::STAFF_TAKES;
use crate::long_war::{MAIN_EFFORT_GETS, Refit, Reserve, a_day_begins, refits_go_on};
use crate::points::Side;
use crate::sector::Sector;
use crate::supreme::{Frontier, Shares};
use crate::tactics::Mastery;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit::Unit;
use crate::{Extent, Goal, Land, Line, Place, Reason, Roll, SeededRandom};

/// When they plan.
const PLANS_AT: u64 = 21 * HOUR;
/// How far off a general with average judgement is when they count the enemy.
const MISCOUNTS: f32 = 0.3;
/// So many evenings in a row with the enemy behind the line are too many, if there are this many enemies for
/// each Finn.
const EVENINGS_TO_HOLD: u32 = 4;
pub(crate) const TOO_STRONG: f32 = 1.2;
/// With fewer enemies than this for each Finn, a division takes back what it has lost.
const CAN_TAKE_BACK: f32 = 0.6;
/// Where the main effort is, more enemies than that are not too many.
const DARES_TO_TAKE_BACK: f32 = 0.9;
/// With fewer enemies than this for each Finn, the line can move forward.
const WEAK: f32 = 0.2;
/// A division with fewer enemies than this for each of its men has nobody to fight, and can help another that
/// is no further away than this, in metres.
pub(crate) const NOBODY: f32 = 0.1;
const HELPS_WITHIN: f32 = 20_000.0;
/// So many Soviets behind the line have broken through it.
const A_BREACH: usize = 300;
/// Soviets with fewer men than this for each Finn don't attack, and with fewer than this they go back to what
/// they hold.
const CAN_ATTACK: f32 = 1.0;
const GO_BACK: f32 = 0.6;
/// An attack that is this much further from where they want to get, in metres, promises half as much.
const HALF_AS_GOOD: f32 = 50_000.0;
/// An attack with more men than this for each Finn doesn't promise more than one with as many.
const ENOUGH: f32 = 3.0;
/// The part of those who wait behind one division that is sent to where the main attack is, each night, and
/// how long they march.
const SENT_ON: usize = 4;
const MARCH: u64 = DAY;
/// A division that gets ready for an attack counts so many times when new men and Supply are shared out.
const GETS_READY: usize = 2;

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

/// What the player has ordered a corps to do as the General of the Army, and its general has taken up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Mandate {
    pub corps: String,
    pub goal: Goal,
    /// The division that takes the place, if that is the goal and nobody has it yet.
    attacker: Option<usize>,
    /// The divisions that the enemy has broken through since, while too many are still before them.
    went_back: BTreeSet<usize>,
}

impl Mandate {
    fn of(corps: &str, goal: Goal) -> Self {
        Self {
            corps: corps.to_owned(),
            goal,
            attacker: None,
            went_back: BTreeSet::new(),
        }
    }

    /// Whoever was told to take the place goes on with it. If they can't, someone else of the corps on the same
    /// ground does, until the Finns have it.
    fn finds_an_attacker(&mut self, sectors: &[&mut Sector], is_busy: impl Fn(usize) -> bool) {
        let Goal::Attack(place) = self.goal else {
            return;
        };
        let has_it = |land: Land| land.points.iter().any(|it| it.place == place);
        let there = sectors.iter().filter(|it| has_it(it.land));
        let grounds: Vec<Option<usize>> = there.map(|it| it.land.ground.region).collect();
        let can = |number: &usize| {
            let sector = &*sectors[*number];
            self.is_for(&sector.roll)
                && grounds.contains(&sector.land.ground.region)
                && sector.has_anyone_left()
                && sector.winner().is_none()
                && !is_busy(*number)
        };
        if is_finnish(place, sectors) {
            self.attacker = None;
        } else if !self.attacker.is_some_and(|it| can(&it)) {
            let costs = |number: &usize| {
                let sector = &*sectors[*number];
                let away = sector.middle_of(Side::Finns).distance(place.into());
                away * (1.0 + pressure(sector, sector))
            };
            let all = (0..sectors.len()).filter(can);
            self.attacker = all.min_by(|a, b| costs(a).total_cmp(&costs(b)));
        }
    }

    fn is_for(&self, roll: &Roll) -> bool {
        roll.corps().is_some_and(|it| it.leads == self.corps)
    }

    /// What this division has to do for it now.
    fn asks(&self, division: usize, sector: &Sector) -> Option<Goal> {
        match self.goal {
            _ if !self.is_for(&sector.roll) => None,
            Goal::Hold(line) => Some(Goal::Hold(sector.land.or_ahead(line).line())),
            goal => (self.attacker == Some(division)).then_some(goal),
        }
    }

    /// What this division does this evening if it has to do that, and would do this by itself.
    fn goes_on(
        &mut self,
        division: usize,
        it: &Situation,
        own: (Goal, Reason),
        asked: (Goal, Reason),
    ) -> (Goal, Reason) {
        if own.1 == Reason::BrokenThrough {
            self.went_back.insert(division);
        } else if it.pressure < TOO_STRONG {
            self.went_back.remove(&division);
        }
        under_orders(
            own,
            it.lines[it.holds],
            asked,
            self.went_back.contains(&division),
        )
    }
}

/// The army that the player commands, and how its generals act for them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct PlayersArmy {
    pub army: String,
    /// The corps that takes more risks and gets more new men.
    pub main_effort: Option<String>,
    mandates: Vec<Mandate>,
}

impl PlayersArmy {
    pub fn new(army: String) -> Self {
        Self {
            army,
            main_effort: None,
            mandates: Vec::new(),
        }
    }

    fn has(&self, roll: &Roll) -> bool {
        roll.army().is_some_and(|it| it.leads == self.army)
    }

    pub fn is_the_main_effort(&self, roll: &Roll) -> bool {
        let corps = roll.corps().filter(|_| self.has(roll));
        corps.is_some_and(|it| self.main_effort.as_ref() == Some(&it.leads))
    }

    fn mandate(&self, roll: &Roll) -> Option<&Mandate> {
        let corps = roll.corps().filter(|_| self.has(roll))?;
        self.mandates.iter().find(|it| it.corps == corps.leads)
    }

    fn mandate_mut(&mut self, roll: &Roll) -> Option<&mut Mandate> {
        let corps = roll.corps().filter(|_| self.has(roll))?;
        let mut mandates = self.mandates.iter_mut();
        mandates.find(|it| it.corps == corps.leads)
    }

    /// What this division has to do for its corps now, if it wouldn't do that anyway.
    fn asks(&self, division: usize, sector: &Sector) -> Option<Goal> {
        self.mandate(&sector.roll)?.asks(division, sector)
    }

    fn finds_attackers(&mut self, sectors: &[&mut Sector], is_busy: impl Fn(usize) -> bool) {
        let army = self.army.clone();
        for it in &mut self.mandates {
            let is_in_it = |number: usize| {
                let over = sectors[number].roll.army();
                over.is_some_and(|it| it.leads == army)
            };
            it.finds_an_attacker(sectors, |number| !is_in_it(number) || is_busy(number));
        }
    }
}

/// What a division does if its corps has to do this for whoever is above it. To take back what was lost is no reason to
/// leave the line, or to stay out of it. Whoever has the enemy behind their line, or went back because of that,
/// isn't sent forward again.
fn under_orders(
    own: (Goal, Reason),
    holds: Line,
    asked: (Goal, Reason),
    went_back: bool,
) -> (Goal, Reason) {
    match (own.0, asked.0) {
        (Goal::Attack(_), Goal::Hold(line)) if line == holds => own,
        (_, Goal::Hold(line)) if line > holds => asked,
        _ if went_back => own,
        _ => asked,
    }
}

/// What the Supreme Commander wants from a corps, and its general has taken up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Charge {
    /// The number of the objective.
    objective: u32,
    /// Before then the corps gets ready, and doesn't attack the place.
    begins_at: u64,
    has_begun: bool,
    mandate: Mandate,
}

/// What the player has decided as the Supreme Commander. It goes on when they are someone else.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct FromTheTop {
    charges: Vec<Charge>,
    pub men: Shares,
    pub supply: Shares,
}

impl FromTheTop {
    /// Whether this division gets ready for an attack that begins later.
    fn gets_ready(&self, division: usize) -> bool {
        let mut later = self.charges.iter().filter(|it| !it.has_begun);
        later.any(|it| it.mandate.attacker == Some(division))
    }

    /// How much this division counts when something is shared out like this.
    fn weighs(&self, shares: &Shares, division: usize, land: Land) -> usize {
        let ready = if self.gets_ready(division) {
            GETS_READY
        } else {
            1
        };
        ready * shares.of(Frontier::of(land)).weighs()
    }

    pub fn weighs_for_supply(&self, division: usize, land: Land) -> usize {
        self.weighs(&self.supply, division, land)
    }

    /// Whether this corps has taken up this objective, and has nobody free who could attack for it.
    pub fn has_nobody_for(&self, id: u32, corps: &str) -> bool {
        let mut all = self.charges.iter();
        let charge = all.find(|it| it.objective == id && it.mandate.corps == corps);
        charge.is_some_and(|it| it.has_begun && it.mandate.attacker.is_none())
    }

    /// Nobody attacks for two objectives at once.
    fn finds_attackers(&mut self, sectors: &[&mut Sector], is_busy: impl Fn(usize) -> bool) {
        for number in 0..self.charges.len() {
            let all = self.charges.iter().enumerate();
            let others = all.filter(|(it, _)| *it != number);
            let others: Vec<usize> = others.filter_map(|(_, it)| it.mandate.attacker).collect();
            let mandate = &mut self.charges[number].mandate;
            mandate.finds_an_attacker(sectors, |it| is_busy(it) || others.contains(&it));
        }
    }

    /// The charge that this division has something to do for now, and what. To take a place comes before a line.
    fn asks(&self, division: usize, sector: &Sector) -> Option<(usize, Goal)> {
        let all = self.charges.iter().enumerate();
        let begun = all.filter(|(_, it)| it.has_begun);
        let asked = begun.filter_map(|(number, it)| {
            let goal = it.mandate.asks(division, sector)?;
            Some((number, goal))
        });
        asked.min_by_key(|(_, goal)| !matches!(goal, Goal::Attack(_)))
    }

    /// Nobody goes for a place before the day that the Supreme Commander has set, and whoever gets ready for it
    /// goes nowhere else.
    fn waits(&self, division: usize, roll: &Roll, plan: Goal) -> bool {
        let is_for_it = |it: &Charge| it.mandate.goal == plan && it.mandate.is_for(roll);
        let mut later = self.charges.iter().filter(|it| !it.has_begun);
        matches!(plan, Goal::Attack(_)) && (self.gets_ready(division) || later.any(is_for_it))
    }
}

/// The plans of all these generals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HighCommand {
    random: SeededRandom,
    /// Which line each division held last evening, and for how many evenings in a row the enemy has been
    /// behind it.
    breached_for: Vec<(Line, u32)>,
    marches: Vec<March>,
    refits: Vec<Refit>,
    /// Only while the player is the General of the Army.
    pub players_army: Option<PlayersArmy>,
    pub from_the_top: FromTheTop,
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
    /// Whether the army's main effort is there.
    is_main: bool,
    /// The closest Strategic Point that it has lost and that isn't before its line.
    lost: Option<Place>,
    middle: Point,
}

impl Situation {
    /// Whether the same general commands both, or the one of the first commands that of the other.
    fn is_beside(&self, other: &Self) -> bool {
        self.under.contains(&other.under[0]) || other.under.contains(&self.under[0])
    }

    /// North of the Isthmus a general has few men for a front of hundreds of kilometres, and sends them
    /// wherever they are needed on the same ground. There is no way to another one.
    fn is_sent_far_to(&self, other: &Self) -> bool {
        let here = Extent::of(self.middle);
        here != 0 && here == Extent::of(other.middle) && self.under[0] == other.under[0]
    }

    fn stays(&self) -> (Goal, Reason) {
        (Goal::Hold(self.lines[self.holds]), Reason::StandFast)
    }

    fn goes_back(&self, reason: Reason) -> Option<(Goal, Reason)> {
        let next = self.lines.get(self.holds + 1)?;
        Some((Goal::Hold(*next), reason))
    }

    /// The same because its neighbours have, the furthest of them this deep. Its next line can be too far
    /// behind theirs to be worth it.
    fn goes_back_with_them(&self, deepest: usize) -> Option<(Goal, Reason)> {
        let back = self.goes_back(Reason::NeighboursWentBack)?;
        (self.depth_after(back.0) <= deepest + 1).then_some(back)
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
        let dares = if self.is_main {
            DARES_TO_TAKE_BACK
        } else {
            CAN_TAKE_BACK
        };
        if let Some(place) = self.lost.filter(|_| self.pressure < dares) {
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
            Goal::Attack(_) | Goal::Relieve(_) | Goal::FillUp(_) => self.lines[self.holds],
        };
        match line {
            Line::Ahead(_) | Line::Main => 0,
            Line::Intermediate => 1,
            Line::Rear => 2,
            Line::Behind(number) => 3 + number,
        }
    }
}

/// How many evenings the enemy has been behind the line by now. While they rest, nobody has to leave it.
fn evenings_of_a_breach(before: u32, is_breached: bool, they_rest: bool) -> u32 {
    if is_breached {
        before + u32::from(!they_rest)
    } else {
        0
    }
}

/// What each division is told. A division that is more than one line ahead of another one under the same
/// general goes back, and one without enemies helps the closest one that can't take back what it has lost.
fn plans(all: &[Situation]) -> Vec<(Goal, Reason)> {
    let mut plans: Vec<_> = all.iter().map(Situation::alone).collect();
    let deepest_beside = |number: usize, plans: &[(Goal, Reason)]| {
        let beside = all.iter().zip(plans);
        let beside = beside.filter(|(its, _)| its.is_beside(&all[number]));
        let depths = beside.map(|(its, (goal, _))| its.depth_after(*goal));
        depths.max().expect("it is beside itself")
    };
    // Whoever goes back can leave another one alone.
    while let Some((number, back)) = (0..all.len()).find_map(|number| {
        let deepest = deepest_beside(number, &plans);
        // Whoever wanted to go ahead stays first.
        let back = match plans[number].1 {
            Reason::EnemyIsWeak => all[number].stays(),
            _ => all[number].goes_back_with_them(deepest)?,
        };
        let is_new = plans[number].0 != back.0;
        let is_alone = deepest > all[number].depth_after(plans[number].0) + 1;
        (is_new && is_alone).then_some((number, back))
    }) {
        plans[number] = back;
    }
    for (number, it) in all.iter().enumerate() {
        if it.pressure < NOBODY && plans[number].1 == Reason::StandFast {
            let in_need = all.iter().filter(|other| other.pressure >= TOO_STRONG);
            let in_need = in_need.filter_map(|other| {
                let away = other.middle.distance(it.middle);
                let is_near = away <= HELPS_WITHIN || it.is_sent_far_to(other);
                is_near.then_some((other.lost?, away))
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
        self.strength.min(ENOUGH) / (1.0 + self.to_the_goal / HALF_AS_GOOD)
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
    pub(crate) fn is_breached(&self) -> bool {
        let groups = self.army.groups.iter();
        let through = groups.filter(|it| it.is_there() && !it.is_retreating());
        let through = through.filter(|it| self.land.is_behind_the_line(it.at));
        let men: usize = through.map(|it| it.men).sum();
        men >= A_BREACH || !self.holders.holds_its_majors(Side::Finns)
    }

    /// How many men its companies have, as far as they have written.
    fn told_strength(&self) -> usize {
        let now = self.steps;
        self.units.iter().map(|it| it.told_strength(now).0).sum()
    }

    /// So many Finns hold its line.
    fn situation(&self, finns: usize, breached_for: u32, miscounts: f32) -> Situation {
        let soviets = self.army.standing() as f32 * miscounts;
        let parts = &self.land.front.parts;
        let middle = Point::from(parts[parts.len() / 2]);
        let lost = self.holders().filter(|(point, holder)| {
            let is_ours = point.belongs_to == Side::Finns && !self.land.is_covered(point);
            is_ours && *holder == Side::Soviets
        });
        let lost = lost.map(|(point, _)| point.place);
        // Whatever cuts its men off comes first.
        let cut_off_by = self.places_that_cut_off();
        let away = |place: &Place| {
            let away = self.land.away_from_the_line((*place).into());
            (!cut_off_by.contains(place), away)
        };
        let lines: Vec<Line> = self.land.lines().iter().map(|land| land.line()).collect();
        let holds = lines.iter().position(|line| *line == self.land.line());
        Situation {
            under: self.roll.above.iter().map(|it| it.leads.clone()).collect(),
            holds: holds.expect("it is one of them"),
            lines,
            pressure: soviets / finns.max(1) as f32,
            breached_for,
            is_main: false,
            lost: lost.min_by(|a, b| {
                let (a, b) = (away(a), away(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            }),
            middle,
        }
    }
}

/// Where Soviets from here go once nothing is left to take in their own Sector: to the closest of these places
/// of the Finns that brings them closer to where they want to get, or else to the closest one of all.
fn further(from: Point, goal: Place, held: &[Place]) -> Option<Place> {
    let to_the_goal = |at: Point| at.distance(goal.into());
    let brings_closer = |place: &Place| to_the_goal((*place).into()) < to_the_goal(from);
    let away = |place: &Place| from.distance((*place).into());
    held.iter().copied().min_by(|a, b| {
        let first = brings_closer(b).cmp(&brings_closer(a));
        first.then(away(a).total_cmp(&away(b)))
    })
}

/// Where Soviets who want all of these places go now: to the first one that isn't taken yet, or to the last one.
fn next_goal(goals: &[Place], is_taken: impl Fn(Place) -> bool) -> Option<Place> {
    let next = goals.iter().find(|it| !is_taken(**it));
    next.or(goals.last()).copied()
}

impl Sector {
    /// Everything here that the Soviets want and the Finns still hold.
    fn held_by_the_finns(&self) -> impl Iterator<Item = Place> {
        let held = self.holders().filter(|(point, side)| {
            *side == Side::Finns && (point.is_in_the_city || matters(self.land, point))
        });
        held.map(|(point, _)| point.place)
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
        self.trace.is_also_because(Thing::SovietDirective, id);
    }

    /// Where nothing is left to take, they go on to one of these places, which the Finns still hold.
    fn soviets_go_further(&mut self, goal: Option<Place>, held: &[Place]) {
        let has_an_aim = targets(&self.holders, None).iter().any(Target::is_an_aim);
        let Some(goal) = goal.filter(|_| !has_an_aim) else {
            return;
        };
        let from = self.army.middle();
        let from = from.unwrap_or_else(|| self.land.soviets.bases[0].into());
        let Some(place) = further(from, goal, held) else {
            return;
        };
        if self.army.further != Some(place) {
            self.army.further = Some(place);
            let because = self.trace.why(Thing::Plan);
            let id = self.happens(Who::SovietCommander, What::IsSentOn(place), because);
            self.trace.is_also_because(Thing::SovietDirective, id);
        }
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
        self.trace.is_also_because(Thing::SovietDirective, id);
    }
}

impl HighCommand {
    pub fn new(sectors: usize, seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            breached_for: vec![(Line::Main, 0); sectors],
            marches: Vec::new(),
            refits: Vec::new(),
            players_army: None,
            from_the_top: FromTheTop::default(),
        }
    }

    pub fn random(&mut self) -> &mut SeededRandom {
        &mut self.random
    }

    /// Another division has arrived.
    pub fn has_another(&mut self) {
        self.breached_for.push((Line::Main, 0));
    }

    /// Whose men hold the line of this division now.
    fn who_holds(&self, division: usize) -> usize {
        let others = self.refits.iter().find_map(|it| it.holds_for(division));
        others.unwrap_or(division)
    }

    /// How many times as many enemies someone with this judgement counts as there are.
    fn miscounts(&mut self, mastery: Mastery) -> f32 {
        let off = MISCOUNTS * mastery.misjudges();
        self.random.between(1.0 - off, 1.0 + off)
    }

    /// Whoever is on the march arrives, and in the evening everyone plans. The Sectors are the divisions from
    /// the west to the east.
    /// Returns what each division should do now, if they have just planned.
    pub fn goes_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
    ) -> Option<Vec<(Goal, Reason)>> {
        for march in self.marches.extract_if(.., |it| it.arrives_at <= now) {
            sectors[march.to].soviets_are_sent(march.men, march.tanks);
        }
        if now > 0 && now.is_multiple_of(DAY) {
            let weighs = |division: usize, it: &Sector| {
                let army = self.players_army.as_ref();
                let is_main = army.is_some_and(|army| army.is_the_main_effort(&it.roll));
                let for_the_army = if is_main { MAIN_EFFORT_GETS } else { 1 };
                let top = &self.from_the_top;
                for_the_army * top.weighs(&top.men, division, it.land)
            };
            a_day_begins(now, sectors, &self.refits, weighs);
        }
        self.charges_begin(now, sectors);
        if now % DAY != PLANS_AT {
            return None;
        }
        // Whoever plans nothing still draws the same chances, so that nothing else changes.
        let mut situations = Vec::new();
        for (number, sector) in sectors.iter().enumerate() {
            let miscounts = self.miscounts(sector.roll.above[0].skill);
            let line = sector.land.line();
            let (before, evenings) = self.breached_for[number];
            let evenings = if before == line { evenings } else { 0 };
            let evenings = evenings_of_a_breach(evenings, sector.is_breached(), sector.army.rest());
            self.breached_for[number] = (line, evenings);
            let holds = sectors[self.who_holds(number)].told_strength();
            situations.push(sector.situation(holds, evenings, miscounts));
        }
        let reserve = |(it, sector): (&Situation, &&mut Sector)| Reserve {
            has_enemies: it.pressure >= NOBODY,
            is_the_players: sector.is_under_the_player,
            helps: self.players_army.as_ref().and_then(|army| {
                let corps = sector.roll.corps().filter(|_| army.has(&sector.roll));
                corps.map(|it| it.leads.clone())
            }),
        };
        let reserves = situations.iter().zip(sectors.iter());
        let reserves: Vec<Reserve> = reserves.map(reserve).collect();
        refits_go_on(&mut self.refits, now, sectors, &reserves);
        let mut wanted = plans(&situations);
        let mut plans = self.plans_for_the_player(sectors, &mut situations, &wanted);
        self.objectives_find_attackers(sectors);
        self.does_what_the_top_wants(sectors, &situations, &mut wanted);
        let mut others = plans.clone();
        self.does_what_the_top_wants(sectors, &situations, &mut others);
        let army = self.players_army.as_ref();
        for ((plan, other), sector) in plans.iter_mut().zip(others).zip(sectors.iter()) {
            // The General of the Army hears of it from above, and decides what their corps do.
            if !army.is_some_and(|army| army.has(&sector.roll)) {
                *plan = other;
            }
        }
        // The player gives their own divisions new Orders. Only an exchange that has begun goes on.
        for (plan, sector) in plans.iter_mut().zip(sectors.iter()) {
            if sector.is_under_the_player {
                *plan = (Goal::Hold(sector.land.line()), Reason::StandFast);
            }
        }
        for refit in &self.refits {
            for (number, plan) in refit.orders(sectors, &plans) {
                plans[number] = plan;
            }
        }
        for (number, (sector, plan)) in sectors.iter_mut().zip(plans).enumerate() {
            let slows = sector.roll.above[0].skill.slows_the_staff();
            let takes = self.random.pick(STAFF_TAKES) as f32 * slows;
            let is_told = !sector.is_under_the_player || self.is_in_an_exchange(number);
            // Someone manual plans nothing, and only does what the player has ordered.
            let is_wanted = matches!(
                plan.1,
                Reason::ArmyWantsIt | Reason::SupremeCommanderWantsIt
            );
            let plans = !sector.gets_nothing_from_above() || is_wanted;
            if is_told && plans && sector.winner().is_none() {
                sector.is_directed(0, plan, takes as u64);
            }
        }
        self.soviets_plan(now, sectors);
        Some(wanted)
    }

    /// What each division should do now that the Corps Generals have heard what the player wants.
    fn plans_for_the_player(
        &mut self,
        sectors: &[&mut Sector],
        situations: &mut [Situation],
        wanted: &[(Goal, Reason)],
    ) -> Vec<(Goal, Reason)> {
        let refits = &self.refits;
        let Some(army) = &mut self.players_army else {
            return wanted.to_vec();
        };
        for (it, sector) in situations.iter_mut().zip(sectors) {
            it.is_main = army.is_the_main_effort(&sector.roll);
        }
        army.finds_attackers(sectors, |it| refits.iter().any(|refit| refit.is_about(it)));
        let mut plans = plans(situations);
        for (number, (plan, sector)) in plans.iter_mut().zip(sectors).enumerate() {
            if let Some(asked) = army.asks(number, sector)
                && let Some(mandate) = army.mandate_mut(&sector.roll)
            {
                let asked = (asked, Reason::ArmyWantsIt);
                *plan = mandate.goes_on(number, &situations[number], *plan, asked);
            }
        }
        plans
    }

    /// A Corps General takes up what the player wants as the General of the Army, and writes to their divisions
    /// at once. Every evening they go on with it, until they have another Order.
    pub fn takes_up(&mut self, corps: &str, goal: Goal, sectors: &mut [&mut Sector]) {
        let refits = &self.refits;
        let Some(army) = &mut self.players_army else {
            return;
        };
        army.mandates.retain(|it| it.corps != corps);
        army.mandates.push(Mandate::of(corps, goal));
        let is_busy = |number: usize| refits.iter().any(|it| it.is_about(number));
        army.finds_attackers(sectors, is_busy);
        let asks = |(number, sector): (usize, &&mut Sector)| {
            let is_its = sector.roll.corps().is_some_and(|it| it.leads == corps);
            army.asks(number, sector).filter(|_| is_its)
        };
        let asked: Vec<Option<Goal>> = sectors.iter().enumerate().map(asks).collect();
        self.directs(&asked, Reason::ArmyWantsIt, sectors);
    }

    /// The Corps Generals write these Orders to their divisions.
    fn directs(&mut self, asked: &[Option<Goal>], reason: Reason, sectors: &mut [&mut Sector]) {
        for (number, sector) in sectors.iter_mut().enumerate() {
            if let Some(asked) = asked[number]
                && !self.is_in_an_exchange(number)
                && sector.winner().is_none()
            {
                let slows = sector.roll.above[0].skill.slows_the_staff();
                let takes = self.random.pick(STAFF_TAKES) as f32 * slows;
                sector.is_directed(0, (asked, reason), takes as u64);
            }
        }
    }

    fn objectives_find_attackers(&mut self, sectors: &[&mut Sector]) {
        let refits = &self.refits;
        let is_busy = |it: usize| refits.iter().any(|refit| refit.is_about(it));
        self.from_the_top.finds_attackers(sectors, is_busy);
    }

    /// What each division does now that its corps has heard what the Supreme Commander wants.
    fn does_what_the_top_wants(
        &mut self,
        sectors: &[&mut Sector],
        situations: &[Situation],
        plans: &mut [(Goal, Reason)],
    ) {
        let top = &mut self.from_the_top;
        for (number, (plan, sector)) in plans.iter_mut().zip(sectors).enumerate() {
            let it = &situations[number];
            if top.waits(number, &sector.roll, plan.0) {
                *plan = it.stays();
            }
            if let Some((charge, goal)) = top.asks(number, sector) {
                let asked = (goal, Reason::SupremeCommanderWantsIt);
                let mandate = &mut top.charges[charge].mandate;
                *plan = mandate.goes_on(number, it, *plan, asked);
            }
        }
    }

    /// A Corps General takes up an objective of the Supreme Commander, and no longer does what was wanted for it
    /// before. Nobody can hold two lines, so the last one counts.
    pub fn takes_up_an_objective(
        &mut self,
        (objective, begins_at): (u32, u64),
        corps: &str,
        goal: Goal,
        now: u64,
        sectors: &mut [&mut Sector],
    ) {
        self.drops_an_objective(objective, corps);
        let is_a_line = |goal: Goal| matches!(goal, Goal::Hold(_));
        self.from_the_top.charges.retain(|it| {
            it.mandate.corps != corps || !is_a_line(goal) || !is_a_line(it.mandate.goal)
        });
        self.from_the_top.charges.push(Charge {
            objective,
            begins_at,
            has_begun: false,
            mandate: Mandate::of(corps, goal),
        });
        self.objectives_find_attackers(sectors);
        self.charges_begin(now, sectors);
    }

    /// The corps does nothing more for this objective.
    pub fn drops_an_objective(&mut self, objective: u32, corps: &str) {
        let charges = &mut self.from_the_top.charges;
        charges.retain(|it| it.objective != objective || it.mandate.corps != corps);
    }

    /// The corps whose day has come write to their divisions at once. Those that the player leads hear of it in the
    /// evening, and decide for themselves.
    fn charges_begin(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let due = |it: &Charge| !it.has_begun && it.begins_at <= now;
        if !self.from_the_top.charges.iter().any(due) {
            return;
        }
        self.objectives_find_attackers(sectors);
        let charges = self.from_the_top.charges.iter_mut();
        let new = charges.map(|it| {
            let is_new = due(it);
            it.has_begun |= is_new;
            is_new
        });
        let new: Vec<bool> = new.collect();
        let army = self.players_army.as_ref();
        let asks = |(number, sector): (usize, &&mut Sector)| {
            let in_their_army = army.is_some_and(|it| it.has(&sector.roll));
            let (charge, goal) = self.from_the_top.asks(number, sector)?;
            let is_told = new[charge] && !sector.is_under_the_player && !in_their_army;
            is_told.then_some(goal)
        };
        let asked: Vec<Option<Goal>> = sectors.iter().enumerate().map(asks).collect();
        self.directs(&asked, Reason::SupremeCommanderWantsIt, sectors);
    }

    pub fn is_in_an_exchange(&self, division: usize) -> bool {
        self.refits.iter().any(|it| it.is_about(division))
    }

    /// The Corps General wants one division to take over the line of another one, which fills up behind the
    /// front until it can come back. The relief has its Order already.
    pub fn exchanges(&mut self, now: u64, broken: usize, relief: usize) {
        self.ends_the_exchange_of(broken);
        self.ends_the_exchange_of(relief);
        self.refits.push(Refit::of(now, broken, relief));
    }

    /// Someone in it has got another Order.
    pub fn ends_the_exchange_of(&mut self, division: usize) {
        self.refits.retain(|it| !it.is_about(division));
    }

    fn soviets_plan(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let points = sectors.iter().flat_map(|it| it.holders());
        let taken = points.filter(|(_, side)| *side == Side::Soviets);
        let taken: Vec<Place> = taken.map(|(point, _)| point.place).collect();
        let goals = sectors.iter();
        let goals = goals.map(|it| next_goal(&it.land.soviets.goals, |at| taken.contains(&at)));
        let goals: Vec<Option<Place>> = goals.collect();
        let mut forces = Vec::new();
        for (number, sector) in sectors.iter().enumerate() {
            let general = sector.roll.soviets_above.first();
            let (Some(general), Some(goal)) = (general, goals[number]) else {
                forces.push(None);
                continue;
            };
            let miscounts = self.miscounts(general.skill);
            let holds = &sectors[self.who_holds(number)];
            let finns: usize = holds.units.iter().map(Unit::standing).sum();
            let men = sector.army.standing();
            forces.push((men > 0).then(|| Force {
                strength: men as f32 / (finns as f32 * miscounts).max(1.0),
                to_the_goal: sector.land.away_from_the_line(goal.into()),
            }));
        }
        // Every army has a main attack of its own.
        let armies: Vec<Option<String>> = sectors
            .iter()
            .map(|it| it.roll.soviet_army().map(str::to_owned))
            .collect();
        let of_the_same = |army: &Option<String>| {
            let theirs = forces.iter().zip(&armies);
            let theirs: Vec<Option<Force>> = theirs
                .map(|(force, its)| force.filter(|_| its == army))
                .collect();
            efforts(&theirs)
        };
        let efforts: Vec<Option<Effort>> = armies
            .iter()
            .enumerate()
            .map(|(number, army)| of_the_same(army)[number])
            .collect();
        let held: Vec<Place> = sectors
            .iter()
            .flat_map(|it| it.held_by_the_finns())
            .collect();
        for ((sector, effort), goal) in sectors.iter_mut().zip(&efforts).zip(goals) {
            if let Some(effort) = effort {
                sector.soviets_are_directed(*effort);
            }
            sector.soviets_go_further(goal, &held);
        }
        for (number, sector) in sectors.iter_mut().enumerate() {
            let is_main =
                |it: &usize| efforts[*it] == Some(Effort::Main) && armies[*it] == armies[number];
            let Some(main) = (0..efforts.len()).find(is_main) else {
                continue;
            };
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Automation, Chain, Whom};

    fn hundredths(range: std::ops::Range<u16>) -> impl Strategy<Value = f32> {
        range.prop_map(|it| f32::from(it) / 100.0)
    }

    /// A division under one of two corps or straight under the army.
    fn a_situation() -> impl Strategy<Value = Situation> {
        let mut lines = vec![Line::Ahead(1), Line::Main, Line::Intermediate, Line::Rear];
        lines.extend((0..3).map(Line::Behind));
        let its_lines = prop::sample::subsequence(lines, 1..=7);
        (
            0..3_usize,
            its_lines,
            any::<prop::sample::Index>(),
            hundredths(0..400),
            0..5_u32,
            prop::option::of(a_place()),
            prop_oneof![a_place(), in_the_north()],
        )
            .prop_map(
                |(corps, lines, holds, pressure, breached_for, lost, middle)| {
                    let corps = ["I Corps", "II Corps"].get(corps);
                    let under = corps.into_iter().chain([&"Army"]);
                    Situation {
                        under: under.map(ToString::to_string).collect(),
                        holds: holds.index(lines.len()),
                        lines,
                        pressure,
                        breached_for,
                        is_main: false,
                        lost,
                        middle: middle.into(),
                    }
                },
            )
    }

    fn situations() -> impl Strategy<Value = Vec<Situation>> {
        prop::collection::vec(a_situation(), 1..8)
    }

    /// Which of its lines a division is at once it has done this, from the border.
    fn ends_at(it: &Situation, goal: Goal) -> usize {
        match goal {
            Goal::Hold(line) => it.lines.iter().position(|other| *other == line).unwrap(),
            Goal::Attack(_) => it.holds,
            Goal::Relieve(_) | Goal::FillUp(_) => unreachable!("nobody plans that for a line"),
        }
    }

    fn a_force() -> impl Strategy<Value = Option<Force>> {
        let force = (hundredths(0..400), hundredths(0..10_000));
        prop::option::of(force.prop_map(|(strength, away)| Force {
            strength,
            to_the_goal: away * 1_000.0,
        }))
    }

    fn does_more(effort: Effort) -> u8 {
        match effort {
            Effort::GoBack => 0,
            Effort::Hold => 1,
            Effort::Attack => 2,
            Effort::Main => 3,
        }
    }

    proptest! {
        #[test]
        fn a_division_goes_one_line_at_a_time_and_attacks_only_what_is_lost(all in situations()) {
            for (it, (goal, reason)) in all.iter().zip(plans(&all)) {
                prop_assert!(ends_at(it, goal).abs_diff(it.holds) <= 1);
                if let Goal::Attack(place) = goal {
                    let owner = all.iter().find(|other| other.lost == Some(place));
                    prop_assert!(owner.is_some());
                    prop_assert_eq!(it.lost != Some(place), reason == Reason::HelpsANeighbour);
                }
            }
        }

        /// More enemies, or enemies who have been behind a line for longer, never move any division closer
        /// to the border.
        #[test]
        fn a_worse_situation_never_moves_anyone_ahead(
            all in situations(), which in any::<prop::sample::Index>(),
            more in hundredths(0..400), evenings in 0..4_u32,
        ) {
            let mut worse = all.clone();
            let it = which.get(&all);
            let its = &mut worse[which.index(all.len())];
            its.pressure = it.pressure + more;
            its.breached_for = it.breached_for + evenings;
            for ((it, (before, _)), (after, _)) in all.iter().zip(plans(&all)).zip(plans(&worse)) {
                prop_assert!(ends_at(it, after) >= ends_at(it, before));
            }
        }

        /// The main effort makes a division more daring, and nobody else.
        #[test]
        fn a_main_effort_only_adds_attacks(all in situations(), which in any::<prop::sample::Index>()) {
            let number = which.index(all.len());
            let mut main = all.clone();
            main[number].is_main = true;
            let (before, after) = (all[number].alone(), main[number].alone());
            if before != after {
                prop_assert_eq!(after, (Goal::Attack(all[number].lost.unwrap()), Reason::CanBeTakenBack));
                prop_assert!(!matches!(before.0, Goal::Attack(_)));
            }
            // It takes more enemies to keep them from it.
            let keeps = |it: &Situation| (0..40).position(|tenths| {
                let it = Situation { pressure: tenths as f32 / 10.0, lost: Some(Place { east: 0, north: 0 }), ..it.clone() };
                !matches!(it.alone().0, Goal::Attack(_))
            });
            prop_assert!(keeps(&main[number]) > keeps(&all[number]));
        }

        /// What the army wants counts. Only whoever is in the line already may take back what was lost first, and
        /// whoever the enemy has broken through goes back.
        #[test]
        fn a_division_does_what_its_corps_is_told_unless_it_is_broken(
            it in a_situation(), to in any::<prop::sample::Index>(), place in prop::option::of(a_place()),
        ) {
            let holds = it.lines[it.holds];
            let asked = place.map_or(Goal::Hold(*to.get(&it.lines)), Goal::Attack);
            let own = it.alone();
            let does = Mandate::of("I Corps", asked).goes_on(0, &it, own, (asked, Reason::ArmyWantsIt));
            let takes_back_first = matches!(own.0, Goal::Attack(_)) && asked == Goal::Hold(holds);
            let is_sent_back = matches!(asked, Goal::Hold(line) if line > holds);
            let can_go_back = it.is_broken() && it.holds + 1 < it.lines.len();
            if takes_back_first || can_go_back && !is_sent_back {
                prop_assert_eq!(does, own);
            } else {
                prop_assert_eq!(does, (asked, Reason::ArmyWantsIt));
            }
            if can_go_back {
                prop_assert!(ends_at(&it, does.0) > it.holds);
            }
        }

        /// The Order from before doesn't send a broken division forward again until fewer enemies are there. A
        /// new one does, and the Order still counts for everyone else.
        #[test]
        fn whoever_went_back_stays_back_while_the_enemy_is_as_strong(
            mut it in a_situation(), to in any::<prop::sample::Index>(), place in prop::option::of(a_place()),
            evenings in prop::collection::vec(hundredths(0..400), 1..6),
        ) {
            prop_assume!(it.lines.len() > 1);
            it.holds = it.holds.min(it.lines.len() - 2);
            let asked = place.map_or(Goal::Hold(it.lines[to.index(it.holds + 1)]), Goal::Attack);
            (it.breached_for, it.pressure) = (EVENINGS_TO_HOLD, TOO_STRONG);
            let mut mandate = Mandate::of("I Corps", asked);
            let back = mandate.goes_on(0, &it, it.alone(), (asked, Reason::ArmyWantsIt));
            it.holds = ends_at(&it, back.0);
            it.breached_for = 0;
            let mut is_back = true;
            for pressure in evenings {
                it.pressure = pressure;
                is_back &= pressure >= TOO_STRONG;
                let obeys = (asked, Reason::ArmyWantsIt);
                let own = it.alone();
                let does = mandate.goes_on(0, &it, own, (asked, Reason::ArmyWantsIt));
                prop_assert_eq!(does, if is_back { it.stays() } else { obeys });
                prop_assert_eq!(mandate.clone().goes_on(1, &it, own, (asked, Reason::ArmyWantsIt)), obeys);
                prop_assert_eq!(Mandate::of("I Corps", asked).goes_on(0, &it, own, (asked, Reason::ArmyWantsIt)), obeys);
            }
        }

        #[test]
        fn a_line_is_left_only_when_it_is_broken_or_alone(all in situations()) {
            let plans = plans(&all);
            for (it, (goal, reason)) in all.iter().zip(&plans) {
                let ends = ends_at(it, *goal);
                let beside = all.iter().zip(&plans).filter(|(other, _)| other.is_beside(it));
                let deepest = beside.map(|(other, (goal, _))| other.depth_after(*goal)).max();
                let is_alone = |goal| deepest > Some(it.depth_after(goal) + 1);
                // It doesn't go further behind the others than one line.
                let is_worth_it = |next: &Line| {
                    it.is_broken() || deepest.is_some_and(|it_is| it.depth_after(Goal::Hold(*next)) <= it_is + 1)
                };
                let has_a_line_behind = it.lines.get(it.holds + 1).is_some_and(is_worth_it);
                if ends > it.holds {
                    prop_assert_eq!(*reason == Reason::BrokenThrough, it.is_broken());
                    prop_assert!(it.is_broken() || is_alone(Goal::Hold(it.lines[it.holds])));
                } else if has_a_line_behind {
                    prop_assert!(!it.is_broken() && !is_alone(*goal));
                }
            }
        }

        #[test]
        fn only_a_division_without_enemies_helps_one_that_is_near(all in situations()) {
            for (it, (goal, reason)) in all.iter().zip(plans(&all)) {
                if reason == Reason::HelpsANeighbour {
                    prop_assert!(it.pressure < NOBODY);
                    let helped = |other: &&Situation| {
                        other.lost.map(Goal::Attack) == Some(goal)
                            && other.pressure > it.pressure
                            && (other.middle.distance(it.middle) <= HELPS_WITHIN
                                || Extent::of(it.middle) != 0 && other.under[0] == it.under[0])
                            // Nobody can walk from one ground to another.
                            && Extent::of(it.middle) == Extent::of(other.middle)
                    };
                    prop_assert!(all.iter().any(|other| helped(&other)));
                }
            }
        }

        #[test]
        fn the_main_attack_is_the_one_that_promises_most(
            forces in prop::collection::vec(a_force(), 0..8),
        ) {
            let efforts = efforts(&forces);
            let is_main = |number: &usize| efforts[*number] == Some(Effort::Main);
            let main: Vec<usize> = (0..efforts.len()).filter(is_main).collect();
            let can: Vec<Force> = forces
                .iter()
                .flatten()
                .copied()
                .filter(|it| it.strength >= CAN_ATTACK)
                .collect();
            prop_assert_eq!(main.len(), usize::from(!can.is_empty()));
            for number in main {
                let best = forces[number].unwrap().promises();
                prop_assert!(can.iter().all(|other| other.promises() <= best));
            }
            for (force, effort) in forces.iter().zip(&efforts) {
                prop_assert_eq!(force.is_some(), effort.is_some());
            }
        }

        #[test]
        fn a_stronger_or_closer_force_never_does_less(
            forces in prop::collection::vec(a_force(), 1..8), which in any::<prop::sample::Index>(),
            more in hundredths(0..300), closer in hundredths(0..101),
        ) {
            let number = which.index(forces.len());
            let mut better = forces.clone();
            if let Some(force) = &mut better[number] {
                force.strength += more;
                force.to_the_goal *= closer;
            }
            let before = efforts(&forces)[number].map(does_more);
            prop_assert!(efforts(&better)[number].map(does_more) >= before);
        }
    }

    proptest! {
        /// They take one after the other, and then stay at the last.
        #[test]
        fn soviets_want_the_first_goal_that_is_not_taken(
            goals in prop::collection::vec((a_place(), any::<bool>()), 0..5),
        ) {
            let all: Vec<Place> = goals.iter().map(|it| it.0).collect();
            let is_taken = |place: Place| goals.iter().any(|it| it.0 == place && it.1);
            let next = next_goal(&all, is_taken);
            prop_assert_eq!(next.is_none(), all.is_empty());
            if let Some(next) = next {
                let before = all.iter().take_while(|it| **it != next);
                prop_assert!(before.copied().all(is_taken));
                prop_assert!(!is_taken(next) || Some(&next) == all.last() && all.iter().copied().all(is_taken));
            }
        }

        #[test]
        fn soviets_with_nothing_left_to_take_go_on_towards_their_goal(
            from in a_place(), goal in a_place(), held in prop::collection::vec(a_place(), 0..8),
        ) {
            let away = |a: Place, b: Place| Point::from(a).distance(b.into());
            let there = further(from.into(), goal, &held);
            prop_assert_eq!(there.is_some(), !held.is_empty());
            if let Some(there) = there {
                prop_assert!(held.contains(&there));
                let brings_closer = |it: Place| away(it, goal) < away(from, goal);
                for other in held {
                    let is_as_good = brings_closer(other) || !brings_closer(there);
                    prop_assert!(!is_as_good || away(from, there) <= away(from, other));
                    prop_assert!(brings_closer(there) || !brings_closer(other));
                }
            }
        }
    }

    fn in_the_north() -> impl Strategy<Value = Place> {
        let grounds = prop::sample::select(vec![450_000, 730_000]);
        (a_place(), grounds).prop_map(|(at, north)| Place {
            north: at.north + north,
            ..at
        })
    }

    fn a_place() -> impl Strategy<Value = Place> {
        (0..60_i32, 0..60_i32).prop_map(|(east, north)| Place {
            east: east * 1_000,
            north: north * 1_000,
        })
    }

    /// Every division at the start of the war, on an evening, after some of those who wait behind the front have left.
    fn an_evening(seed: u64, left: &[u8]) -> Vec<Sector> {
        let lands = Land::on_the_first_day().iter();
        let sectors = lands.zip(left).map(|(land, left)| {
            let mut sector = Sector::at(*land, seed);
            if *left < 4 {
                sector.army.sends_on(usize::from(*left) + 1);
            }
            sector.steps = PLANS_AT;
            sector
        });
        sectors.collect()
    }

    fn goes_on(command: &mut HighCommand, now: u64, sectors: &mut [Sector]) {
        let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
        for sector in &mut all {
            sector.steps = now;
        }
        command.goes_on(now, &mut all);
    }

    /// The player chooses this general above the divisions.
    fn are_chosen(sectors: &mut [Sector], who: &Chain, is_automatic: bool) {
        let mut automation = Automation::default();
        automation.choose(Whom::One(who.clone()), is_automatic);
        for (number, sector) in sectors.iter_mut().enumerate() {
            sector.is_automated_as(&automation, number);
        }
    }

    fn written(sectors: &[Sector]) -> usize {
        sectors.iter().map(|it| it.directives.len()).sum()
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        #[test]
        fn men_who_march_to_another_division_are_never_lost(
            seed: u64, left in prop::collection::vec(0..5_u8, Land::on_the_first_day().len()), evenings in 1..4_u64,
        ) {
            let mut sectors = an_evening(seed, &left);
            let mut command = HighCommand::new(sectors.len(), seed);
            let men = |sectors: &[Sector]| -> usize {
                sectors.iter().map(|it| it.army.standing()).sum()
            };
            let before = men(&sectors);
            for evening in 0..evenings {
                goes_on(&mut command, evening * DAY + PLANS_AT, &mut sectors);
                prop_assert_eq!(men(&sectors) + command.men_on_the_march(), before);
            }
            let last = (evenings - 1) * DAY + PLANS_AT;
            goes_on(&mut command, last + MARCH + 1, &mut sectors);
            prop_assert_eq!(command.men_on_the_march(), 0);
            prop_assert_eq!(men(&sectors), before);
        }

        /// A manual general takes nothing back and changes nothing for the enemy.
        #[test]
        fn generals_who_may_not_plan_write_nothing_and_plan_as_before_later(
            seed: u64, left in prop::collection::vec(0..5_u8, Land::on_the_first_day().len()), who: prop::sample::Index, rungs in 1..=3_usize,
        ) {
            let mut sectors = an_evening(seed, &left);
            let mut command = HighCommand::new(sectors.len(), seed);
            let mut who = who.get(&sectors).roll.chain_above();
            who.truncate(rungs);
            goes_on(&mut command, PLANS_AT, &mut sectors);
            prop_assert_eq!(written(&sectors), sectors.len());
            let (mut others, mut silent) = (sectors.clone(), command.clone());
            are_chosen(&mut others, &who, false);
            goes_on(&mut command, PLANS_AT + DAY, &mut sectors);
            goes_on(&mut silent, PLANS_AT + DAY, &mut others);
            prop_assert_eq!(written(&sectors), 2 * sectors.len());
            for (silent, sector) in others.iter().zip(&sectors) {
                // Those under other generals get the same as ever.
                let is_under = sector.roll.chain_above().starts_with(&who);
                let written = if is_under { 1 } else { 2 };
                prop_assert_eq!(silent.directives.len(), written);
                let told = |it: &Sector| Vec::from_iter(it.directives.iter().map(|it| (it.goal, it.arrives_at)));
                prop_assert_eq!(told(silent), &told(sector)[..written]);
                prop_assert!(silent.army == sector.army);
            }
            are_chosen(&mut others, &who, true);
            goes_on(&mut command, PLANS_AT + 2 * DAY, &mut sectors);
            goes_on(&mut silent, PLANS_AT + 2 * DAY, &mut others);
            for (silent, sector) in others.iter().zip(&sectors) {
                let last = |it: &Sector| it.directives.last().map(|it| (it.goal, it.arrives_at));
                prop_assert_eq!(last(silent), last(sector));
            }
        }

        /// Days of rest bring nobody closer to leaving, and a line that is whole again starts from zero.
        #[test]
        fn only_days_of_attack_wear_out_a_broken_line(
            before in 0..20_u32, days in prop::collection::vec(any::<[bool; 2]>(), 0..20),
        ) {
            let after = |days: &[[bool; 2]]| {
                let each = days.iter();
                each.fold(before, |it, [breached, rest]| evenings_of_a_breach(it, *breached, *rest))
            };
            let attacks: Vec<_> = days.iter().copied().filter(|[breached, rest]| !breached || !rest).collect();
            prop_assert_eq!(after(&days), after(&attacks));
            prop_assert_eq!(after(&[days.clone(), vec![[false, true]]].concat()), 0);
            prop_assert!(after(&[days.clone(), vec![[true, false]]].concat()) > after(&days));
        }

        #[test]
        fn generals_plan_in_the_evening_only(seed: u64, minute in 0..24 * 60_u64) {
            let mut sectors = an_evening(seed, &vec![4; Land::on_the_first_day().len()]);
            let mut command = HighCommand::new(sectors.len(), seed);
            let now = minute * HOUR / 60;
            goes_on(&mut command, now, &mut sectors);
            prop_assert_eq!(written(&sectors) > 0, now == PLANS_AT);
        }
    }
}
