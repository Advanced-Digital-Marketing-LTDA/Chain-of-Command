//! The player as a Corps General. They know their divisions only from what the Division Generals write, who
//! obey, put off, refuse or lie as everyone does. The General of the Army tells the corps what to do.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::calendar::{Day, Roll};
use crate::day::HOUR;
use crate::dispatches::STAFF_TAKES;
use crate::high_command::{HighCommand, NOBODY, TOO_STRONG};
use crate::long_war::{IS_READY, fills_up_at, middle};
use crate::relations::{COMMANDER_REMOVED_BELOW, DayOfAUnit, MOST, START, share, within};
use crate::sector::Sector;
use crate::tactics::Mastery;
use crate::temperament::{Temperament, steadied};
use crate::trace::{EventId, Thing, What, Who};
use crate::{
    AirMission, AirPlan, Aircraft, Alert, Goal, GunsAt, Judged, Line, Place, Punishment, Reason,
    Regard, Relations, SeededRandom, Side, StrategicPoint,
};

/// A division writes this often, and looks this often whether something has gone wrong.
pub(crate) const WRITES_EVERY: u64 = 6 * HOUR;
pub(crate) const LOOKS_EVERY: u64 = HOUR;
/// Whoever puts an Order off begins so much later.
pub(crate) const PUTS_OFF_FOR: std::ops::RangeInclusive<u64> = 6 * HOUR..=12 * HOUR;
/// How long the Staff of the corps takes to find out about a lie.
pub(crate) const FINDS_OUT_AFTER: std::ops::RangeInclusive<u64> = 24 * HOUR..=48 * HOUR;
/// A Division General with average judgement is this far off when they count the enemy.
pub(crate) const MISCOUNTS: f32 = 0.3;
/// Someone who disobeys for a reason that weighs this much says so, and puts it off for a smaller one.
const REFUSES_FROM: f32 = 0.75;
/// The General of the Army lends nobody a division below this Standing.
const LENDS_FROM: i32 = 35;
/// The General of the Army judges nobody by an Order that they have had for less than this.
pub(crate) const HAS_TIME_FOR_IT: u64 = 12 * HOUR;
/// So many Reports of each division are kept.
pub(crate) const KEEPS: usize = 8;

/// What a Corps General tells a division to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorpsOrder {
    /// Hold this line, and go there first if it is somewhere else.
    Hold(Line),
    /// Take this place, in the area of the division with this number.
    Attack(usize, Place),
    /// Take over the line of another division, which fills up behind the front until it can come back.
    Relieve(usize),
    /// Leave the front, and wait behind this division as a reserve. It can be its own area.
    WaitBehind(usize),
}

/// Everything that a Corps General can do. Divisions go by their number on the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorpsCommand {
    Order(usize, CorpsOrder),
    /// Takes the division away from its general.
    Remove(usize),
    /// Asks the General of the Army for a division of the army's reserve.
    AskForADivision,
    /// Sends aircraft of the corps to a place, now or later.
    SendAircraft(AirPlan),
    /// Calls off the Air Mission with this number, which hasn't set out yet.
    CallOffAircraft(u32),
    /// Sends this division aircraft of the kind that it has asked for, as this plan says, or none.
    AnswerForAircraft(usize, AirMission, Option<AirPlan>),
    /// Whether the player wants to hear when it becomes good to fly.
    HearOfFlyingWeather(bool),
    /// Moves the aircraft of one kind that came with this division to the airfield with this number.
    MoveAircraft(usize, Aircraft, usize),
    /// Moves the anti-aircraft guns with this number from one place to another.
    MoveGuns {
        from: GunsAt,
        number: usize,
        to: GunsAt,
    },
}

/// What a Division General does about an Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Response {
    Obeys,
    /// Does it, but only hours later.
    PutsOff,
    Refuses,
    /// Writes that it is being done, and doesn't do it.
    Pretends,
}

/// What a Division General writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Word {
    Holds,
    NeedsHelp,
    BrokenThrough,
    /// The division has lost too many men and has to be pulled out.
    AsksForRelief,
    /// About the last Order.
    Obeys,
    PutsOff,
    Refuses,
    /// No station behind the front is left where the division could wait.
    NowhereToGo,
    /// Someone new leads the division.
    TakesOver,
    /// The Staff of the corps has found out that its general has lied.
    HasLied,
    /// The place of an objective is in Finnish hands.
    HasThePlace,
}

impl Word {
    /// Whether the player should hear of it at once.
    pub(crate) fn is_trouble(self) -> bool {
        !matches!(self, Self::Holds | Self::Obeys | Self::TakesOver)
    }
}

/// How a division is doing, as its general writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DivisionReport {
    pub division: usize,
    pub word: Word,
    pub line: Line,
    /// Where most of it is.
    pub at: Option<Place>,
    pub men: usize,
    pub losses_today: usize,
    pub enemies: usize,
    /// How many of them are surrounded.
    pub surrounded: usize,
    /// The Strategic Points that it has lost.
    pub lost: Vec<Place>,
    /// The Strategic Points of the enemy that it has taken.
    pub taken: Vec<Place>,
    pub written_at: u64,
    pub arrives_at: u64,
}

/// The last Order that a division has had from the player.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Told {
    pub order: CorpsOrder,
    pub written_at: u64,
    arrives_at: Option<u64>,
    event: Option<EventId>,
    /// What its general really does about it.
    response: Option<Response>,
    /// When whoever puts it off begins.
    begins_at: Option<u64>,
}

/// A Division General, as the Corps General knows them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Subordinate {
    /// How many have led the division before them.
    served: usize,
    pub temperament: Temperament,
    pub regard: Regard,
    pub told: Option<Told>,
    disobeyed: bool,
    lies: usize,
    /// Whether they are known to have lied or disobeyed.
    pub has_offended: bool,
    /// When the Staff finds out about a lie.
    found_out_at: Option<u64>,
    /// What they have last written about how the division is doing.
    last: Option<Word>,
}

/// What those above want from a corps or an army.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FromAbove {
    /// No division goes further back than this line, or one of them takes this place.
    pub goal: Goal,
    pub reason: Reason,
    pub written_at: u64,
    pub arrives_at: u64,
    pub has_arrived: bool,
}

/// What the General of the Army says when asked for a division.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmyAnswer {
    /// This one comes under the corps.
    Lends(usize),
    /// Every division under the army has enemies before it, or too few men.
    NobodyIsFree,
    /// The corps can hold out with what it has.
    IsNotNeeded,
    /// The General of the Army trusts the Corps General too little.
    HasNoConfidence,
}

/// What those above think of whoever leads a corps or an army.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Career {
    pub standing: i32,
    /// Whether they started from zero and haven't earned any Standing to lose yet.
    pub(crate) has_to_earn_it: bool,
}

impl Default for Career {
    fn default() -> Self {
        Self {
            standing: START,
            has_to_earn_it: false,
        }
    }
}

impl Career {
    /// Returns who has the Post after such a day, and whether that is someone else.
    pub(crate) fn after(self, standing: i32) -> (Self, bool) {
        let now = within(self.standing + standing);
        if !self.has_to_earn_it && now < COMMANDER_REMOVED_BELOW {
            let next = Self {
                standing: 0,
                has_to_earn_it: true,
            };
            return (next, true);
        }
        let next = Self {
            standing: now,
            has_to_earn_it: self.has_to_earn_it && now < COMMANDER_REMOVED_BELOW,
        };
        (next, false)
    }
}

/// Everything on the desk of a Corps General. It is empty while the player is someone else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Desk {
    random: SeededRandom,
    /// Draws the Temperament of every Division General.
    seed: u64,
    corps: Option<String>,
    careers: BTreeMap<String, Career>,
    /// Of every division on the front.
    subordinates: Vec<Subordinate>,
    commands: Vec<CorpsCommand>,
    /// Those on their way too, in the order in which they were written.
    reports: Vec<DivisionReport>,
    from_the_army: Option<FromAbove>,
    judged: Option<Judged>,
    /// When the answer of the General of the Army arrives, and the last one.
    asked_until: Option<u64>,
    answer: Option<ArmyAnswer>,
    /// Where the player has sent aircraft since the Sectors last met.
    air_missions: Vec<AirPlan>,
    /// Which ones that were planned the player has called off since then.
    called_off: Vec<u32>,
    hears_of_flying_weather: bool,
    gun_moves: Vec<(GunsAt, usize, GunsAt)>,
    aircraft_moves: Vec<(usize, Aircraft, usize)>,
    #[serde(skip)]
    news: Vec<Alert>,
}

/// What kind of Order it is for the general who gets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Stays,
    GoesBack,
    /// Attacks, goes ahead or takes over a line where the enemy is.
    Dares,
    Rests,
}

/// How much a Division General has against an Order, from 0 to 1, if there are this many enemies for each
/// of their men where they are sent.
pub(crate) fn objects(who: Temperament, judgement: f32, kind: Kind, pressure: f32) -> f32 {
    let limit = |of: fn(Temperament) -> f32| steadied(of(who), of(Temperament::Steady), judgement);
    let too_many = |limit: f32| match pressure / limit - 1.0 {
        ..=0.0 => 0.0,
        over => 0.5 + 0.5 * over.min(1.0),
    };
    match kind {
        Kind::Dares => too_many(limit(|who| match who {
            Temperament::Cautious => 1.5,
            Temperament::Steady => 2.5,
            Temperament::Stubborn => 4.0,
        })),
        Kind::Stays => too_many(limit(|who| match who {
            Temperament::Cautious => 2.5,
            Temperament::Steady => 4.0,
            Temperament::Stubborn => 8.0,
        })),
        // Someone stubborn leaves only a line that they can't hold.
        Kind::GoesBack => {
            let gives_up_from = limit(|who| match who {
                Temperament::Cautious | Temperament::Steady => 0.0,
                Temperament::Stubborn => 1.0,
            });
            if pressure < gives_up_from {
                0.5 + 0.5 * (gives_up_from - pressure).min(1.0)
            } else {
                0.0
            }
        }
        Kind::Rests => 0.0,
    }
}

/// What someone does about an Order that they have this much against. Each chance is from 0 to 1.
pub(crate) fn responds(
    objection: f32,
    regard: &Regard,
    [resists, lies, dares]: [f32; 3],
) -> Response {
    let trusts = share(regard.trust, 2 * MOST);
    if resists >= (objection * (1.0 - trusts)).max(regard.refuses()) {
        Response::Obeys
    } else if lies < regard.lies() {
        Response::Pretends
    } else if dares >= regard.dares_to_refuse() {
        Response::Obeys
    } else if objection >= REFUSES_FROM || objection == 0.0 {
        Response::Refuses
    } else {
        Response::PutsOff
    }
}

/// How a division really is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Truth {
    pub men: usize,
    pub losses_today: usize,
    pub enemies: usize,
    pub surrounded: usize,
    pub is_breached: bool,
    pub asks_for_relief: bool,
}

/// What its general writes: the word, the men who are left, the losses of the day and the enemies. They
/// count this many times as many enemies as there are.
pub(crate) fn writes(
    truth: Truth,
    who: Temperament,
    miscounts: f32,
    lies: bool,
) -> (Word, usize, usize, usize) {
    let sees = miscounts * who.counts_enemies();
    let enemies = (truth.enemies as f32 * sees).round() as usize;
    let all = truth.men + truth.losses_today;
    let losses = who.writes(truth.losses_today).min(all);
    let men = all - losses;
    let needs_help_from = match who {
        Temperament::Cautious => 0.9,
        Temperament::Steady => TOO_STRONG,
        Temperament::Stubborn => 2.4,
    };
    let pressure = enemies as f32 / men.max(1) as f32;
    let word = if truth.asks_for_relief {
        Word::AsksForRelief
    } else if truth.is_breached && (who != Temperament::Stubborn || pressure >= TOO_STRONG) {
        Word::BrokenThrough
    } else if pressure >= needs_help_from {
        Word::NeedsHelp
    } else {
        Word::Holds
    };
    if !lies || word == Word::Holds {
        return (word, men, losses, enemies);
    }
    let hidden = losses - losses / 2;
    (Word::Holds, men + hidden, losses / 2, enemies / 2)
}

fn nearest_place(sector: &Sector) -> Option<Place> {
    middle(sector.companies_at()).map(Place::from)
}

pub(crate) fn everyone(sector: &Sector) -> usize {
    sector.units().iter().map(|it| it.everyone()).sum()
}

/// How many enemies there are at one division for each man of another one.
pub(crate) fn pressure(at: &Sector, of: &Sector) -> f32 {
    at.army.standing() as f32 / everyone(of).max(1) as f32
}

/// What a corps or an army should do if its divisions should do this: take back a place, or hold the last line
/// that any of them needs.
fn wants(plans: impl Iterator<Item = (Goal, Reason)> + Clone) -> Option<(Goal, Reason)> {
    let attack = plans
        .clone()
        .find(|(goal, _)| matches!(goal, Goal::Attack(_)));
    let holds = plans.filter_map(|(goal, reason)| match goal {
        Goal::Hold(line) => Some((line, reason)),
        _ => None,
    });
    let last = holds.max_by_key(|(line, _)| *line);
    attack.or(last.map(|(line, reason)| (Goal::Hold(line), reason)))
}

/// The same for everyone here. What the Supreme Commander has asked of any of these `divisions` comes first, and
/// otherwise only those who `count` matter.
pub(crate) fn wants_of_them(
    divisions: &[usize],
    count: &[usize],
    plans: &[(Goal, Reason)],
) -> Option<(Goal, Reason)> {
    let of = |all: &[usize]| all.iter().map(|it| plans[*it]).collect::<Vec<_>>();
    let asked = of(divisions).into_iter();
    let asked = asked.filter(|(_, reason)| *reason == Reason::SupremeCommanderWantsIt);
    wants(asked).or_else(|| wants(of(count).into_iter()))
}

/// Those of these divisions that fight. One without enemies holds whatever line it likes, so they count only if
/// nobody fights.
pub(crate) fn who_counts(divisions: &[usize], sectors: &[&mut Sector]) -> Vec<usize> {
    let fights = |it: &&usize| pressure(sectors[**it], sectors[**it]) >= NOBODY;
    let fighting: Vec<usize> = divisions.iter().filter(fights).copied().collect();
    if fighting.is_empty() {
        divisions.to_vec()
    } else {
        fighting
    }
}

/// The divisions are under this corps from now on, or straight under the army. They know who has taken over
/// there before.
pub(crate) fn is_put_under(division: usize, corps: Option<String>, sectors: &mut [&mut Sector]) {
    let leads = |roll: &Roll| roll.corps().map(|it| it.leads.clone());
    let there = sectors.iter().find(|it| leads(&it.roll) == corps);
    let successors = there.map(|it| it.roll.successors.clone());
    let sector = &mut *sectors[division];
    if let Some(successors) = successors {
        sector.roll.successors = successors;
    }
    let day = Day::at(sector.steps());
    sector.roll.is_assigned(sector.land, day, corps);
    sector.commands_change_because(false, sector.trace.why(Thing::Day));
}

/// Someone unknown takes over from the general of this corps or army.
pub(crate) fn someone_else_leads(leads: &str, sectors: &mut [&mut Sector]) {
    let is_above = |it: &Sector| it.roll.above.iter().any(|it| it.leads == leads);
    for sector in sectors.iter_mut().filter(|it| is_above(it)) {
        let day = Day::at(sector.steps());
        sector.roll.someone_else_leads(leads, day);
        sector.commands_change_because(false, sector.trace.why(Thing::Day));
    }
}

/// How many of these divisions have the enemy behind their line.
pub(crate) fn breached(divisions: &[usize], sectors: &[&mut Sector]) -> usize {
    let breached = |it: &&usize| sectors[**it].is_breached();
    divisions.iter().filter(breached).count()
}

/// Whether those who got this from above did it, and whether that went well. Nobody has the place that they
/// were told to take, unless it is theirs or they have `sent` someone there. Whoever `holds_out` has done well
/// without taking anything.
pub(crate) fn turned_out(
    it: FromAbove,
    wanted_now: Goal,
    divisions: &[usize],
    sectors: &[&mut Sector],
    holds_out: bool,
    sent: impl Fn(Place) -> bool,
) -> (bool, bool) {
    let furthest_back = divisions.iter().map(|it| sectors[*it].land.line()).max();
    match it.goal {
        Goal::Attack(place) => {
            let is_ours = is_finnish(place, sectors);
            let was_obeyed = is_ours || sent(place);
            (was_obeyed, if was_obeyed { is_ours } else { holds_out })
        }
        Goal::Hold(line) => {
            let was_obeyed = furthest_back <= Some(line);
            let is_wanted_now =
                matches!(wanted_now, Goal::Hold(line) if furthest_back <= Some(line));
            (
                was_obeyed,
                if was_obeyed { holds_out } else { is_wanted_now },
            )
        }
        Goal::Relieve(_) | Goal::FillUp(_) => unreachable!("no corps is told that"),
    }
}

/// Whether the Finns hold this Strategic Point, wherever it is.
pub(crate) fn is_finnish(place: Place, sectors: &[&mut Sector]) -> bool {
    let mut points = sectors.iter().flat_map(|it| it.holders());
    points.any(|(point, side)| point.place == place && side == Side::Finns)
}

/// How many times as many enemies someone with this judgement counts as there are.
pub(crate) fn miscounts(skill: Mastery, random: &mut SeededRandom) -> f32 {
    let off = MISCOUNTS * skill.misjudges();
    random.between(1.0 - off, 1.0 + off)
}

impl Subordinate {
    fn new(seed: u64, division: usize, served: usize, regard: Regard) -> Self {
        let mut random = SeededRandom::new(seed);
        let draws = (0..=division * 64 + served).map(|_| Temperament::any(&mut random));
        Self {
            served,
            temperament: draws.last().expect("there is at least one"),
            regard,
            told: None,
            disobeyed: false,
            lies: 0,
            has_offended: false,
            found_out_at: None,
            last: None,
        }
    }
}

impl Desk {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            seed,
            corps: None,
            careers: BTreeMap::new(),
            subordinates: Vec::new(),
            commands: Vec::new(),
            reports: Vec::new(),
            from_the_army: None,
            judged: None,
            asked_until: None,
            answer: None,
            air_missions: Vec::new(),
            called_off: Vec::new(),
            hears_of_flying_weather: true,
            gun_moves: Vec::new(),
            aircraft_moves: Vec::new(),
            news: Vec::new(),
        }
    }

    /// The corps that the player commands, if any.
    pub fn corps(&self) -> Option<&str> {
        self.corps.as_deref()
    }

    /// Whether this division is under the player.
    pub fn commands(&self, roll: &Roll) -> bool {
        self.corps.is_some() && self.corps.as_ref() == roll.corps().map(|it| &it.leads)
    }

    /// The Standing of the player with the General of the Army.
    pub fn standing(&self) -> i32 {
        self.career().standing
    }

    fn career(&self) -> Career {
        let career = self.corps.as_ref().and_then(|it| self.careers.get(it));
        career.copied().unwrap_or_default()
    }

    /// What kind of person leads this division after so many others.
    pub(crate) fn temperament_of(&self, division: usize, served: usize) -> Temperament {
        let regard = Regard::new(START, 0);
        Subordinate::new(self.seed, division, served, regard).temperament
    }

    /// The general of this division.
    pub fn subordinate(&self, division: usize) -> Option<&Subordinate> {
        self.subordinates.get(division)
    }

    /// Every Report of this division that has arrived by now, the newest last.
    pub fn reports(
        &self,
        division: usize,
        now: u64,
    ) -> impl DoubleEndedIterator<Item = &DivisionReport> {
        let its = self.reports.iter();
        its.filter(move |it| it.division == division && it.arrives_at <= now)
    }

    /// What the General of the Army wants, once it has arrived.
    pub fn from_the_army(&self) -> Option<&FromAbove> {
        self.from_the_army.as_ref().filter(|it| it.has_arrived)
    }

    /// How the Order before that turned out.
    pub fn judged(&self) -> Option<&Judged> {
        self.judged.as_ref()
    }

    /// Whether the General of the Army still has to answer.
    pub fn waits_for_an_answer(&self) -> bool {
        self.asked_until.is_some() || self.commands.contains(&CorpsCommand::AskForADivision)
    }

    /// The last answer to a request for a division.
    pub fn answer(&self) -> Option<ArmyAnswer> {
        self.answer
    }

    /// Where the player has sent aircraft that nobody has told the air force of yet.
    pub fn air_missions(&self) -> &[AirPlan] {
        &self.air_missions
    }

    pub(crate) fn takes_air_missions(&mut self) -> Vec<AirPlan> {
        std::mem::take(&mut self.air_missions)
    }

    /// Whether the player has called off this Air Mission, and the air force hears of it within a minute.
    pub fn has_called_off(&self, id: u32) -> bool {
        self.called_off.contains(&id)
    }

    pub(crate) fn takes_what_is_called_off(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.called_off)
    }

    /// Whether the player wants to hear when it becomes good to fly.
    pub fn hears_of_flying_weather(&self) -> bool {
        self.hears_of_flying_weather
    }

    /// Which guns the player has told to go from where to where since the Sectors last met. The last ones of each place
    /// come first, so that the others keep their numbers.
    pub(crate) fn takes_gun_moves(&mut self) -> Vec<(GunsAt, usize, GunsAt)> {
        let mut moves = std::mem::take(&mut self.gun_moves);
        moves.sort_by_key(|(_, number, _)| std::cmp::Reverse(*number));
        moves
    }

    /// Which aircraft the player has told to move to which airfield since the Sectors last met.
    pub(crate) fn takes_aircraft_moves(&mut self) -> Vec<(usize, Aircraft, usize)> {
        std::mem::take(&mut self.aircraft_moves)
    }

    /// Whether the player has answered this request, and the division hears of it within a minute.
    pub fn has_answered(&self, division: usize, mission: AirMission) -> bool {
        let is_it = |it: &CorpsCommand| matches!(it, CorpsCommand::AnswerForAircraft(to, what, _) if (*to, *what) == (division, mission));
        self.commands.iter().any(is_it)
    }

    pub(crate) fn hears(&mut self, news: Alert) {
        self.news.push(news);
    }

    /// What the player has to hear of now.
    pub(crate) fn takes_news(&mut self) -> Vec<Alert> {
        std::mem::take(&mut self.news)
    }

    /// The player writes an Order. The Staff takes it up within a minute.
    pub(crate) fn command(&mut self, command: CorpsCommand, now: u64) {
        match command {
            CorpsCommand::Order(division, order) => {
                if let Some(it) = self.subordinates.get_mut(division) {
                    it.told = Some(Told {
                        order,
                        written_at: now,
                        arrives_at: None,
                        event: None,
                        response: None,
                        begins_at: None,
                    });
                }
            }
            CorpsCommand::Remove(_) if self.commands.contains(&command) => {}
            CorpsCommand::AskForADivision if self.waits_for_an_answer() => {}
            CorpsCommand::SendAircraft(plan) => self.air_missions.push(plan),
            CorpsCommand::CallOffAircraft(id) => self.called_off.push(id),
            CorpsCommand::HearOfFlyingWeather(wants) => self.hears_of_flying_weather = wants,
            CorpsCommand::MoveAircraft(division, aircraft, to) => {
                self.aircraft_moves.push((division, aircraft, to));
            }
            CorpsCommand::MoveGuns { from, number, to } => {
                let is_another = |it: &(GunsAt, usize, GunsAt)| (it.0, it.1) != (from, number);
                self.gun_moves.retain(is_another);
                self.gun_moves.push((from, number, to));
            }
            _ => self.commands.push(command),
        }
    }

    /// The player is someone else from now on, or the general of this corps. Then every division under them
    /// says how it is doing.
    pub(crate) fn is_led(&mut self, corps: Option<String>, sectors: &mut [&mut Sector]) {
        if self.corps == corps {
            return;
        }
        self.corps = corps;
        self.commands.clear();
        self.air_missions.clear();
        self.called_off.clear();
        self.gun_moves.clear();
        self.aircraft_moves.clear();
        self.reports.clear();
        self.news.clear();
        self.from_the_army = None;
        self.judged = None;
        self.asked_until = None;
        self.answer = None;
        for it in &mut self.subordinates {
            (it.told, it.last) = (None, None);
        }
        self.knows_its_divisions(sectors);
        for division in self.divisions(sectors) {
            self.gets_a_report(division, sectors, None, 0);
        }
    }

    /// The numbers of the divisions under the player.
    fn divisions(&self, sectors: &[&mut Sector]) -> Vec<usize> {
        let all = 0..sectors.len();
        all.filter(|it| self.commands(&sectors[*it].roll)).collect()
    }

    /// Whoever leads a division now, and whether the player gives it Orders.
    fn knows_its_divisions(&mut self, sectors: &mut [&mut Sector]) {
        for (division, sector) in sectors.iter_mut().enumerate() {
            sector.is_under_the_player =
                self.commands(&sector.roll) && !sector.is_automatic_from_above();
            let served = sector.roll.served;
            match self.subordinates.get_mut(division) {
                None => {
                    let regard = Regard::new(START, 0);
                    let new = Subordinate::new(self.seed, division, served, regard);
                    self.subordinates.push(new);
                }
                Some(it) if it.served != served => {
                    let regard = it.regard.of_a_replacement();
                    let told = it.told.filter(|it| it.response.is_none());
                    let new = Subordinate::new(self.seed, division, served, regard);
                    *it = Subordinate { told, ..new };
                }
                Some(_) => {}
            }
        }
    }

    /// Everything that has come up on the desk since the Sectors last met.
    pub(crate) fn goes_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        plans: Option<&[(Goal, Reason)]>,
    ) {
        if self.corps.is_none() {
            return;
        }
        let led: Vec<usize> = self.subordinates.iter().map(|it| it.served).collect();
        self.knows_its_divisions(sectors);
        let divisions = self.divisions(sectors);
        for &division in &divisions {
            if led.get(division) != Some(&sectors[division].roll.served) {
                self.gets_a_report(division, sectors, Some(Word::TakesOver), now);
            }
        }
        for command in std::mem::take(&mut self.commands) {
            match command {
                CorpsCommand::Remove(division) if divisions.contains(&division) => {
                    self.removes(division, sectors, now);
                }
                CorpsCommand::AskForADivision => {
                    self.asked_until = Some(now + 2 * self.random.pick(STAFF_TAKES));
                }
                CorpsCommand::AnswerForAircraft(division, mission, plan)
                    if divisions.contains(&division) =>
                {
                    sectors[division].is_answered_for_aircraft(mission, plan);
                }
                _ => {}
            }
        }
        for &division in &divisions {
            if sectors[division].winner().is_some() {
                continue;
            }
            self.order_goes_on(division, &divisions, sectors, high_command, now);
            self.is_found_out(division, sectors, now);
            self.writes_if_due(division, sectors, now);
        }
        if self.asked_until.is_some_and(|it| it <= now) {
            self.asked_until = None;
            self.army_answers(&divisions, sectors, high_command, now);
        }
        if let Some(plans) = plans {
            self.day_is_judged(&divisions, sectors);
            self.army_plans(&divisions, sectors, plans, now);
        }
        if let Some(it) = &mut self.from_the_army
            && !it.has_arrived
            && it.arrives_at <= now
        {
            it.has_arrived = true;
            self.news.push(Alert::Directed);
        }
        self.reports_arrive(now);
    }

    fn takes(&mut self, skill: Mastery) -> u64 {
        (self.random.pick(STAFF_TAKES) as f32 * skill.slows_the_staff()) as u64
    }

    /// The goal of a division that does this, unless there is nowhere to go.
    fn goal(order: CorpsOrder, divisions: &[usize], sectors: &[&mut Sector]) -> Option<Goal> {
        let is_one = |it: usize| divisions.contains(&it);
        Some(match order {
            CorpsOrder::Hold(line) => Goal::Hold(line),
            CorpsOrder::Attack(_, place) => Goal::Attack(place),
            CorpsOrder::Relieve(other) => {
                Goal::Relieve(is_one(other).then(|| sectors[other].land)?)
            }
            CorpsOrder::WaitBehind(other) => {
                Goal::FillUp(fills_up_at(sectors.get(other)?, sectors)?)
            }
        })
    }

    /// The last Order of the player to this division is on its way, or its general does something about it.
    fn order_goes_on(
        &mut self,
        division: usize,
        divisions: &[usize],
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        now: u64,
    ) {
        let Some(mut told) = self.subordinates[division].told else {
            return;
        };
        let is_begun = matches!(
            told.response,
            Some(Response::Obeys | Response::Refuses | Response::Pretends)
        );
        if is_begun || told.response.is_some() && told.begins_at.is_none() {
            return;
        }
        let Some(goal) = Self::goal(told.order, divisions, sectors) else {
            self.subordinates[division].told = None;
            self.gets_a_report(division, sectors, Some(Word::NowhereToGo), now);
            return;
        };
        let Some(arrives_at) = told.arrives_at else {
            told.arrives_at = Some(now + self.takes(sectors[division].roll.above[0].skill));
            told.event = Some(sectors[division].is_ordered_by_the_corps(goal));
            self.subordinates[division].told = Some(told);
            return;
        };
        if arrives_at > now {
            return;
        }
        let event = told.event.expect("it was written");
        if let Some(begins_at) = told.begins_at {
            if begins_at <= now {
                told.begins_at = None;
                self.is_done(division, (goal, told, event), sectors, high_command, now);
            }
        } else {
            let response = self.is_answered(division, told.order, sectors);
            told.response = Some(response);
            let word = match response {
                Response::Obeys | Response::Pretends => Word::Obeys,
                Response::PutsOff => Word::PutsOff,
                Response::Refuses => Word::Refuses,
            };
            if response != Response::Obeys {
                let answer = What::AnswersTheCorps(response);
                sectors[division].happens(Who::General, answer, [event]);
            }
            match response {
                Response::Obeys => {
                    self.is_done(division, (goal, told, event), sectors, high_command, now);
                }
                Response::PutsOff => told.begins_at = Some(now + self.random.pick(PUTS_OFF_FOR)),
                Response::Refuses => {
                    let it = &mut self.subordinates[division];
                    (it.disobeyed, it.has_offended) = (true, true);
                }
                Response::Pretends => self.has_lied(division, now),
            }
            self.gets_a_report(division, sectors, Some(word), now);
        }
        self.subordinates[division].told = Some(told);
    }

    fn is_done(
        &mut self,
        division: usize,
        (goal, told, event): (Goal, Told, EventId),
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        now: u64,
    ) {
        sectors[division].takes_it_up(goal, told.written_at, event);
        match told.order {
            CorpsOrder::Relieve(other) if other != division => {
                high_command.exchanges(now, other, division);
            }
            _ => high_command.ends_the_exchange_of(division),
        }
    }

    fn is_answered(
        &mut self,
        division: usize,
        order: CorpsOrder,
        sectors: &[&mut Sector],
    ) -> Response {
        let own = &*sectors[division];
        let (kind, at) = match order {
            CorpsOrder::Hold(line) if line < own.land.line() => (Kind::Dares, division),
            CorpsOrder::Hold(line) if line > own.land.line() => (Kind::GoesBack, division),
            CorpsOrder::Hold(_) => (Kind::Stays, division),
            CorpsOrder::Attack(at, _) | CorpsOrder::Relieve(at) => (Kind::Dares, at),
            CorpsOrder::WaitBehind(_) => (Kind::Rests, division),
        };
        let skill = own.roll.general.skill;
        let counts = self.miscounts(skill);
        let it = &self.subordinates[division];
        let judgement = 2.0 - skill.misjudges();
        let objection = objects(
            it.temperament,
            judgement,
            kind,
            counts * pressure(sectors[at], own),
        );
        let regard = it.regard;
        let draws = [(); 3].map(|()| self.random.unit());
        responds(objection, &regard, draws)
    }

    fn miscounts(&mut self, skill: Mastery) -> f32 {
        miscounts(skill, &mut self.random)
    }

    /// The Staff of the corps finds out in a day or two.
    pub(crate) fn has_lied(&mut self, division: usize, now: u64) {
        let at = now + self.random.pick(FINDS_OUT_AFTER);
        self.subordinates[division].found_out_at.get_or_insert(at);
    }

    fn is_found_out(&mut self, division: usize, sectors: &mut [&mut Sector], now: u64) {
        let it = &mut self.subordinates[division];
        if it.found_out_at.is_none_or(|at| at > now) {
            return;
        }
        it.found_out_at = None;
        it.lies += 1;
        it.has_offended = true;
        if let Some(told) = &mut it.told
            && told.response == Some(Response::Pretends)
        {
            told.response = Some(Response::Refuses);
            it.disobeyed = true;
        }
        self.gets_a_report(division, sectors, Some(Word::HasLied), now);
    }

    fn writes_if_due(&mut self, division: usize, sectors: &mut [&mut Sector], now: u64) {
        if now.is_multiple_of(WRITES_EVERY) {
            self.gets_a_report(division, sectors, None, now);
        } else if now.is_multiple_of(LOOKS_EVERY) {
            let sector = &*sectors[division];
            let it = &self.subordinates[division];
            let (word, ..) = writes(Truth::of(sector), it.temperament, 1.0, false);
            if word.is_trouble() && it.last != Some(word) {
                self.gets_a_report(division, sectors, None, now);
            }
        }
    }

    /// The division writes, or the Staff of the corps writes about it. With no word of its own, a Report says
    /// how the division is doing. One that is written at step 0 of the player's command is there at once.
    fn gets_a_report(
        &mut self,
        division: usize,
        sectors: &mut [&mut Sector],
        says: Option<Word>,
        now: u64,
    ) {
        let skill = sectors[division].roll.general.skill;
        let miscounts = self.miscounts(skill);
        let takes = self.takes(skill);
        let is_from_the_staff = says == Some(Word::HasLied);
        let it = self.subordinates[division];
        let truth = Truth::of(sectors[division]);
        let hides = self.random.chance(it.regard.lies()) && !is_from_the_staff;
        let (word, men, losses_today, enemies) = if is_from_the_staff {
            (Word::HasLied, truth.men, truth.losses_today, truth.enemies)
        } else {
            writes(truth, it.temperament, miscounts, hides)
        };
        let (honest, ..) = writes(truth, it.temperament, miscounts, false);
        let is_a_lie = hides && honest != word;
        if is_a_lie {
            self.has_lied(division, now);
        }
        if says.is_none() {
            self.subordinates[division].last = Some(honest);
        }
        let sector = &mut *sectors[division];
        let (lost, taken): (Vec<_>, Vec<_>) = sector
            .holders()
            .filter(|(point, holder)| point.belongs_to != *holder)
            .map(|(point, _)| point)
            .partition(|point| point.belongs_to == Side::Finns);
        let places = |points: &[&StrategicPoint]| points.iter().map(|it| it.place).collect();
        let report = DivisionReport {
            division,
            word: says.unwrap_or(word),
            line: sector.land.line(),
            at: nearest_place(sector),
            men,
            losses_today,
            enemies,
            surrounded: truth.surrounded_of(enemies),
            lost: if is_a_lie { Vec::new() } else { places(&lost) },
            taken: places(&taken),
            written_at: now.max(sector.steps()),
            arrives_at: if now == 0 { 0 } else { now + takes },
        };
        let because = sector.trace.why_all([Thing::Day, Thing::Directive]);
        let who = if is_from_the_staff {
            Who::Above(0)
        } else {
            Who::General
        };
        sector.happens(who, What::WritesToTheCorps(report.word), because);
        self.reports.push(report);
    }

    fn reports_arrive(&mut self, now: u64) {
        let new = self.reports.iter().enumerate();
        let mut new = new.filter(|(_, it)| {
            it.arrives_at <= now && it.arrives_at + crate::whole_front::MEETS_EVERY > now
        });
        let is_news = new.any(|(number, it)| {
            let mut before = self.reports[..number].iter().rev();
            let before = before.find(|other| other.division == it.division);
            it.word.is_trouble() && before.is_none_or(|before| before.word != it.word)
        });
        if is_news {
            self.news.push(Alert::DivisionInTrouble);
        }
        let mut kept = BTreeMap::new();
        let mut keeps = |it: &DivisionReport| {
            let count = kept.entry(it.division).or_insert(0);
            *count += usize::from(it.arrives_at <= now);
            it.arrives_at > now || *count <= KEEPS
        };
        self.reports.reverse();
        self.reports.retain(&mut keeps);
        self.reports.reverse();
    }

    /// Everyone else hears that the general of this division was removed.
    fn removes(&mut self, division: usize, sectors: &mut [&mut Sector], now: u64) {
        let guilty = self.subordinates[division].has_offended;
        let sector = &mut *sectors[division];
        sector.trace.acts_as_the_player();
        let id = sector.decides(Who::Above(0), What::RemovesTheGeneral);
        sector.trace.has_acted();
        sector.commands_change_because(true, vec![id]);
        for it in &mut self.subordinates {
            it.regard.hears_of_a_punishment(Punishment::Removal, guilty);
        }
        self.knows_its_divisions(sectors);
        self.gets_a_report(division, sectors, Some(Word::TakesOver), now);
    }

    fn army_answers(
        &mut self,
        divisions: &[usize],
        sectors: &mut [&mut Sector],
        high_command: &HighCommand,
        now: u64,
    ) {
        let is_needed = divisions.iter().any(|it| {
            let sector = &*sectors[*it];
            pressure(sector, sector) >= TOO_STRONG || sector.is_breached() || sector.is_broken()
        });
        let is_free = |number: &usize| {
            let sector = &*sectors[*number];
            sector.roll.corps().is_none()
                && pressure(sector, sector) < NOBODY
                && sector.strength() >= IS_READY
                && sector.winner().is_none()
                && !high_command.is_in_an_exchange(*number)
        };
        let free = (0..sectors.len()).find(is_free);
        let answer = match free {
            _ if self.standing() < LENDS_FROM => ArmyAnswer::HasNoConfidence,
            _ if !is_needed => ArmyAnswer::IsNotNeeded,
            None => ArmyAnswer::NobodyIsFree,
            Some(division) => ArmyAnswer::Lends(division),
        };
        if let ArmyAnswer::Lends(division) = answer {
            is_put_under(division, self.corps.clone(), sectors);
            self.knows_its_divisions(sectors);
            self.gets_a_report(division, sectors, None, now);
        }
        self.answer = Some(answer);
        self.news.push(Alert::ArmyAnswered);
    }

    /// What the day has done to how the Division Generals and the player think of each other.
    fn day_is_judged(&mut self, divisions: &[usize], sectors: &[&mut Sector]) {
        for &division in divisions {
            let it = &mut self.subordinates[division];
            let truth = Truth::of(sectors[division]);
            it.regard = it.regard.after_a_day(DayOfAUnit {
                losses: truth.losses_today as f32 / (truth.men + truth.losses_today).max(1) as f32,
                was_shelled: false,
                disobeyed: it.disobeyed,
                lies: it.lies,
            });
            (it.disobeyed, it.lies) = (false, 0);
        }
    }

    /// The General of the Army judges the corps by their last Order, and writes what they want now.
    fn army_plans(
        &mut self,
        divisions: &[usize],
        sectors: &mut [&mut Sector],
        plans: &[(Goal, Reason)],
        now: u64,
    ) {
        let counts = who_counts(divisions, sectors);
        let Some((goal, reason)) = wants_of_them(divisions, &counts, plans) else {
            return;
        };
        let due = self.from_the_army;
        let due = due.filter(|it| it.has_arrived && now >= it.arrives_at + HAS_TIME_FOR_IT);
        if let Some(before) = due {
            let (was_obeyed, went_well) = self.has_done(before, goal, &counts, sectors);
            let standing = Relations::judge_an_order(was_obeyed, went_well);
            self.judged = Some(Judged {
                goal: before.goal,
                was_obeyed,
                went_well,
                standing,
            });
            self.is_judged_by_the_army(standing, sectors);
        }
        let army = sectors[divisions[0]].roll.army();
        let skill = army.expect("a corps is under an army").skill;
        let takes = self.takes(skill);
        let is_the_same = self
            .from_the_army
            .is_some_and(|it| it.has_arrived && it.goal == goal);
        // Nobody needs to be told the same again, but it counts for another day.
        self.from_the_army = Some(FromAbove {
            goal,
            reason,
            written_at: now,
            arrives_at: if is_the_same { now } else { now + takes },
            has_arrived: is_the_same,
        });
    }

    /// Whether the corps did what it was told, and whether that went well.
    fn has_done(
        &self,
        it: FromAbove,
        wanted_now: Goal,
        divisions: &[usize],
        sectors: &[&mut Sector],
    ) -> (bool, bool) {
        let sent = |place: Place| {
            let told = divisions
                .iter()
                .filter_map(|it| self.subordinates[*it].told);
            let mut told = told.filter(|told| told.written_at >= it.arrives_at);
            told.any(|told| matches!(told.order, CorpsOrder::Attack(_, at) if at == place))
        };
        let holds_out = breached(divisions, sectors) == 0;
        turned_out(it, wanted_now, divisions, sectors, holds_out, sent)
    }

    fn is_judged_by_the_army(&mut self, standing: i32, sectors: &mut [&mut Sector]) {
        let corps = self.corps.clone().expect("the player commands one");
        let (career, is_removed) = self.career().after(standing);
        self.careers.insert(corps.clone(), career);
        if !is_removed {
            return;
        }
        someone_else_leads(&corps, sectors);
        // Nobody holds against the new one what the old one has done.
        for it in &mut self.subordinates {
            it.regard = Regard::new(START, 0);
        }
        self.news.push(Alert::LostTheCorps);
    }
}

impl Truth {
    pub(crate) fn of(sector: &Sector) -> Self {
        Self {
            men: everyone(sector),
            losses_today: sector.losses_today(),
            enemies: sector.army.standing(),
            surrounded: sector.surrounded(),
            is_breached: sector.is_breached(),
            asks_for_relief: sector.asks_for_relief(),
        }
    }

    /// Of so many enemies that someone counts, the surrounded ones are the same part as they really are.
    pub(crate) fn surrounded_of(self, counted: usize) -> usize {
        counted * self.surrounded / self.enemies.max(1)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;
    use crate::expected::unexpected;
    use crate::{Automation, Chain, Land, Point, Whom};

    const MINUTE: u64 = crate::whole_front::MEETS_EVERY;
    /// Cautious and stubborn generals are on either side of steady ones.
    const WHO: [Temperament; 3] = [
        Temperament::Cautious,
        Temperament::Steady,
        Temperament::Stubborn,
    ];

    fn who() -> impl Strategy<Value = Temperament> {
        prop::sample::select(&WHO[..])
    }

    fn a_regard() -> impl Strategy<Value = Regard> {
        (0..=MOST, 0..=MOST, 0..=MOST).prop_map(|(standing, trust, fear)| Regard {
            standing,
            trust,
            fear,
        })
    }

    fn a_truth() -> impl Strategy<Value = Truth> {
        let numbers = (1..12_000_usize, 0..4_000_usize, 0..40_000_usize);
        (numbers, any::<(bool, bool)>(), any::<prop::sample::Index>()).prop_map(
            |((men, losses_today, enemies), (is_breached, asks_for_relief), part)| Truth {
                men,
                losses_today,
                enemies,
                surrounded: part.index(enemies + 1),
                is_breached,
                asks_for_relief,
            },
        )
    }

    fn a_kind() -> impl Strategy<Value = Kind> {
        prop::sample::select(vec![Kind::Stays, Kind::GoesBack, Kind::Dares, Kind::Rests])
    }

    fn a_line() -> impl Strategy<Value = Line> {
        prop::sample::select(vec![
            Line::Ahead(0),
            Line::Ahead(1),
            Line::Main,
            Line::Intermediate,
            Line::Rear,
        ])
    }

    fn a_plan() -> impl Strategy<Value = (Goal, Reason)> {
        let place = (0..9_i32).prop_map(|it| Goal::Attack(Place { east: it, north: 0 }));
        let goal = prop_oneof![4 => a_line().prop_map(Goal::Hold), 1 => place];
        goal.prop_map(|goal| (goal, Reason::StandFast))
    }

    /// More readily done is less.
    fn resistance(it: Response) -> usize {
        match it {
            Response::Obeys => 0,
            Response::PutsOff => 1,
            Response::Refuses | Response::Pretends => 2,
        }
    }

    fn is_bad(word: Word) -> bool {
        word != Word::Holds
    }

    proptest! {
        /// More enemies are never a reason to dare or to stay, and the careful dare less than the stubborn.
        #[test]
        fn more_enemies_make_a_bold_order_worse(
            judgement in 0.5..1.5_f32, pressure in 0.0..20.0_f32, more in 0.0..20.0_f32,
        ) {
            for kind in [Kind::Dares, Kind::Stays] {
                let all = WHO.map(|who| objects(who, judgement, kind, pressure));
                prop_assert!(all[0] >= all[1] && all[1] >= all[2], "{all:?}");
                for (who, now) in WHO.into_iter().zip(all) {
                    let then = objects(who, judgement, kind, pressure + more);
                    prop_assert!(then >= now && (0.0..=1.0).contains(&then));
                    prop_assert_eq!(objects(who, judgement, kind, 0.0), 0.0);
                    prop_assert_eq!(objects(who, judgement, kind, 1_000.0), 1.0);
                    // To stay in a trench is never worse than to leave it.
                    let (stays, dares) = (Kind::Stays, Kind::Dares);
                    prop_assert!(objects(who, judgement, stays, pressure) <= objects(who, judgement, dares, pressure));
                }
            }
        }

        /// Only the stubborn mind going back, and less the more enemies there are. Nobody minds a rest.
        #[test]
        fn only_the_stubborn_cling_to_a_line(
            who in who(), judgement in 0.5..1.5_f32, pressure in 0.0..5.0_f32, more in 0.0..5.0_f32,
        ) {
            let now = objects(who, judgement, Kind::GoesBack, pressure);
            prop_assert!(objects(who, judgement, Kind::GoesBack, pressure + more) <= now);
            prop_assert!((0.0..=1.0).contains(&now));
            prop_assert_eq!(objects(who, judgement, Kind::GoesBack, 2.0), 0.0);
            prop_assert!(objects(Temperament::Stubborn, 1.0, Kind::GoesBack, 0.0) > 0.0);
            if who != Temperament::Stubborn {
                prop_assert_eq!(now, 0.0);
            }
            prop_assert_eq!(objects(who, judgement, Kind::Rests, pressure), 0.0);
        }

        /// Better judgement brings everyone closer to what a steady general thinks.
        #[test]
        fn good_judges_agree(who in who(), kind in a_kind(), pressure in 0.0..20.0_f32, worse in 1.0..1.5_f32, better in 1.0..1.5_f32) {
            let (worse, better) = (worse.min(better), worse.max(better));
            let steady = objects(Temperament::Steady, 1.0, kind, pressure);
            let off = |judgement: f32| (objects(who, judgement, kind, pressure) - steady).abs();
            prop_assert!(off(better) <= off(worse) + 1e-5);
            prop_assert!(off(1.5) < 1e-5);
        }

        #[test]
        fn trust_and_reasons_decide_who_obeys(
            regard in a_regard(), objection in 0.0..=1.0_f32, less in 0.0..=1.0_f32, more_trust in 0..=MOST,
            draws in any::<[prop::sample::Index; 3]>(),
        ) {
            let draws = draws.map(|it| it.index(1_000) as f32 / 1_000.0);
            let response = responds(objection, &regard, draws);
            // Less to object to, or more trust, never make anyone resist who obeyed.
            if response == Response::Obeys {
                let trusting = Regard { trust: regard.trust.max(more_trust), ..regard };
                prop_assert_eq!(responds(objection, &trusting, draws), Response::Obeys);
                prop_assert_eq!(responds(objection * less, &regard, draws), Response::Obeys);
            }
            // The worse the Order, the more plainly it is resisted.
            if regard.lies() == 0.0 && objection > 0.0 {
                prop_assert!(resistance(responds(1.0, &regard, draws)) >= resistance(response));
            }
            match response {
                Response::Obeys => {}
                Response::Pretends => prop_assert!(regard.lies() > 0.0, "only fear makes liars"),
                Response::PutsOff => prop_assert!(regard.dares_to_refuse() > 0.0 && objection < REFUSES_FROM),
                Response::Refuses => prop_assert!(regard.dares_to_refuse() > 0.0 && (objection == 0.0 || objection >= REFUSES_FROM)),
            }
            // Whoever is afraid and won't do it says that they do.
            let afraid = Regard { trust: 0, fear: MOST, standing: 0 };
            prop_assert_eq!(responds(1.0, &afraid, [0.5, 0.5, 0.5]), Response::Pretends);
            // Someone who would resist does, if nothing keeps them from it.
            let open = Regard { trust: 0, fear: 0, standing: 0 };
            prop_assert_ne!(responds(1.0, &open, [0.5, 0.5, 0.5]), Response::Obeys);
            prop_assert_eq!(responds(0.0, &Regard { trust: MOST, ..regard }, draws), Response::Obeys);
        }

        /// Nobody is made up: whoever is written off as lost is missing among the men.
        #[test]
        fn a_report_keeps_the_sum_of_men_and_losses(truth in a_truth(), who in who(), miscounts in 0.5..1.5_f32, lies: bool) {
            let (_, men, losses, _) = writes(truth, who, miscounts, lies);
            prop_assert_eq!(men + losses, truth.men + truth.losses_today);
        }

        /// The careful write of more enemies and losses than the stubborn, and ask for help before them.
        #[test]
        fn a_report_shows_who_wrote_it(truth in a_truth(), miscounts in 0.5..1.5_f32, more in 0..20_000_usize) {
            let all = WHO.map(|who| writes(truth, who, miscounts, false));
            for pair in all.windows(2) {
                let [(careful, _, lost, counted), (bold, _, lost_less, counted_less)] = [pair[0], pair[1]];
                prop_assert!(lost >= lost_less && counted >= counted_less);
                prop_assert!(is_bad(careful) || !is_bad(bold));
            }
            prop_assert!(truth.losses_today < 2 || truth.men < truth.losses_today || all[0].2 > all[1].2 && all[1].2 > all[2].2);
            prop_assert!(truth.enemies < 10 || all[0].3 > all[1].3 && all[1].3 > all[2].3);
            for (who, (word, ..)) in WHO.into_iter().zip(all) {
                let worse = Truth { enemies: truth.enemies + more, ..truth };
                let (then, _, _, counted) = writes(worse, who, miscounts, false);
                prop_assert!(is_bad(then) || !is_bad(word), "more enemies are no better news");
                prop_assert!(counted >= writes(truth, who, miscounts, false).3);
                prop_assert_eq!(word == Word::AsksForRelief, truth.asks_for_relief);
                let can_be_told = truth.is_breached && !truth.asks_for_relief;
                prop_assert!(word != Word::BrokenThrough || can_be_told);
                if who != Temperament::Stubborn {
                    prop_assert_eq!(word == Word::BrokenThrough, can_be_told);
                }
            }
            let quiet = Truth { enemies: 0, is_breached: false, asks_for_relief: false, ..truth };
            let overrun = Truth { enemies: 100 * (truth.men + truth.losses_today), ..quiet };
            for who in WHO {
                prop_assert_eq!(writes(quiet, who, miscounts, false).0, Word::Holds);
                prop_assert_eq!(writes(overrun, who, miscounts, false).0, Word::NeedsHelp);
            }
        }

        /// Nobody writes of more surrounded enemies than enemies, and of none or all only if that is so.
        #[test]
        fn a_report_tells_how_many_are_surrounded(truth in a_truth(), counted in 0..60_000_usize, more in 0..5_000_usize) {
            let surrounded = truth.surrounded_of(counted);
            prop_assert!(surrounded <= counted);
            let more = Truth { surrounded: (truth.surrounded + more).min(truth.enemies), ..truth };
            prop_assert!(more.surrounded_of(counted) >= surrounded);
            prop_assert_eq!(Truth { surrounded: 0, ..truth }.surrounded_of(counted), 0);
            if truth.enemies > 0 {
                prop_assert_eq!(Truth { surrounded: truth.enemies, ..truth }.surrounded_of(counted), counted);
            }
        }

        /// A lie hides bad news, and nothing else.
        #[test]
        fn a_lie_sounds_better_than_the_truth(truth in a_truth(), who in who(), miscounts in 0.5..1.5_f32) {
            let honest = writes(truth, who, miscounts, false);
            let lie = writes(truth, who, miscounts, true);
            if !is_bad(honest.0) {
                prop_assert_eq!(lie, honest);
            }
            prop_assert_eq!(lie.0, Word::Holds);
            prop_assert!(lie.1 >= honest.1 && lie.2 <= honest.2 && lie.3 <= honest.3);
            if is_bad(honest.0) && honest.2 > 1 && honest.3 > 1 {
                prop_assert!(lie.1 > honest.1 && lie.2 < honest.2 && lie.3 < honest.3);
            }
        }

        /// The corps takes back what was lost before it does anything else, or holds what its worst off
        /// division can still hold.
        #[test]
        fn the_army_wants_what_the_divisions_need(plans in prop::collection::vec(a_plan(), 0..6)) {
            let wanted = wants(plans.iter().copied()).map(|(goal, _)| goal);
            let is_attack = |goal: &Goal| matches!(goal, Goal::Attack(_));
            let goals: Vec<Goal> = plans.iter().map(|(goal, _)| *goal).collect();
            match wanted {
                None => prop_assert!(goals.is_empty()),
                Some(Goal::Hold(line)) => {
                    prop_assert!(!goals.iter().any(is_attack) && goals.contains(&Goal::Hold(line)));
                    let is_enough = |goal: &Goal| matches!(goal, Goal::Hold(other) if *other <= line);
                    prop_assert!(goals.iter().all(is_enough));
                }
                Some(goal) => prop_assert!(is_attack(&goal) && goals.contains(&goal)),
            }
        }

        /// Whoever falls below the limit is gone, and the next one has to earn what they can lose.
        #[test]
        fn a_corps_general_is_removed_once_for_what_they_did(days in prop::collection::vec(-40..40_i32, 0..40)) {
            let mut career = Career::default();
            for day in days {
                let (next, is_removed) = career.after(day);
                let reached = (career.standing + day).clamp(0, MOST);
                let has_earned_it = !career.has_to_earn_it;
                prop_assert_eq!(is_removed, has_earned_it && reached < COMMANDER_REMOVED_BELOW);
                prop_assert_eq!(next.standing, if is_removed { 0 } else { reached });
                let still = is_removed || career.has_to_earn_it && reached < COMMANDER_REMOVED_BELOW;
                prop_assert_eq!(next.has_to_earn_it, still);
                career = next;
            }
        }
    }

    /// A front on which nobody moves, with a Corps General and everyone above them.
    struct Headquarters {
        sectors: Vec<Sector>,
        desk: Desk,
        high_command: HighCommand,
        now: u64,
    }

    fn corps_of(sector: &Sector) -> Option<&str> {
        let above = &sector.roll.above;
        (above.len() > 1).then(|| above[0].leads.as_str())
    }

    impl Headquarters {
        fn without_a_corps(seed: u64) -> Self {
            let lands = Land::on_the_first_day();
            Self {
                sectors: Sector::on_the_whole_border(seed),
                desk: Desk::new(seed),
                high_command: HighCommand::new(lands.len(), seed),
                now: 0,
            }
        }

        fn new(seed: u64, which: prop::sample::Index) -> Self {
            let mut new = Self::without_a_corps(seed);
            new.is_led(which);
            new
        }

        /// The player takes over one of the corps.
        fn is_led(&mut self, which: prop::sample::Index) {
            let mut all: Vec<_> = self.sectors.iter().filter_map(corps_of).collect();
            all.sort_unstable();
            all.dedup();
            let corps = Some((*which.get(&all)).to_owned());
            self.desk
                .is_led(corps, &mut self.sectors.iter_mut().collect::<Vec<_>>());
        }

        fn divisions(&self) -> Vec<usize> {
            let all = 0..self.sectors.len();
            all.filter(|it| corps_of(&self.sectors[*it]) == self.desk.corps())
                .collect()
        }

        fn some(&self, which: prop::sample::Index) -> usize {
            *which.get(&self.divisions())
        }

        /// The Sectors meet once more.
        fn meets(&mut self, plans: Option<Vec<(Goal, Reason)>>) -> Vec<Alert> {
            self.now += MINUTE;
            for sector in &mut self.sectors {
                sector.steps = self.now;
            }
            let mut sectors: Vec<_> = self.sectors.iter_mut().collect();
            self.desk.goes_on(
                self.now,
                &mut sectors,
                &mut self.high_command,
                plans.as_deref(),
            );
            self.desk.takes_news()
        }

        fn passes(&mut self, hours: u64) {
            let until = self.now + hours * HOUR;
            while self.now < until {
                self.meets(None);
            }
        }

        fn orders(&mut self, division: usize, order: CorpsOrder) {
            self.desk
                .command(CorpsCommand::Order(division, order), self.now);
        }

        fn told(&self, division: usize) -> Option<Told> {
            self.desk.subordinates[division].told
        }

        /// What the division does because the corps wants it.
        fn does(&self, division: usize) -> Vec<Goal> {
            let all = self.sectors[division].directives.iter();
            let all = all.filter(|it| it.reason == Reason::CorpsWantsIt);
            all.map(|it| it.goal).collect()
        }

        fn arrived(&self, division: usize) -> Vec<&DivisionReport> {
            self.desk.reports(division, self.now).collect()
        }

        /// There are this many Soviets at the division for each of its men, in tenths.
        fn meets_enemies(&mut self, division: usize, tenths: usize) {
            let sector = &mut self.sectors[division];
            let wanted = everyone(sector) * tenths / 10;
            sector.army.men_behind = wanted;
            sector.army.groups.iter_mut().for_each(|it| it.men = 0);
        }

        /// So many tenths of the men of the division are left.
        fn is_left_with(&mut self, division: usize, tenths: usize) {
            let units = self.sectors[division].units.iter_mut();
            for platoon in units.flat_map(|it| &mut it.platoons) {
                platoon.men = platoon.men * tenths / 10;
            }
        }
    }

    /// Anything that can be told to a division, from numbers that mean something else for each corps.
    type AnOrder = (u8, prop::sample::Index, prop::sample::Index);

    fn an_order() -> impl Strategy<Value = AnOrder> {
        (
            0..4_u8,
            any::<prop::sample::Index>(),
            any::<prop::sample::Index>(),
        )
    }

    fn order_from(it: &Headquarters, division: usize, (kind, which, other): AnOrder) -> CorpsOrder {
        let other = it.some(other);
        match kind {
            0 => CorpsOrder::Hold(which.get(&it.sectors[division].land.lines()).line()),
            1 => CorpsOrder::Attack(other, which.get(&it.sectors[other].land.points).place),
            2 => CorpsOrder::Relieve(other),
            _ => CorpsOrder::WaitBehind(other),
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// The player commands the divisions of their corps and no others, and hears from each at once.
        #[test]
        fn a_corps_has_its_divisions(seed: u64, which: prop::sample::Index, then: prop::sample::Index, hours in 0..9_u64) {
            let mut it = Headquarters::new(seed, which);
            it.passes(hours);
            it.is_led(then);
            let divisions = it.divisions();
            prop_assert!(!divisions.is_empty());
            for (division, sector) in it.sectors.iter().enumerate() {
                let is_one = divisions.contains(&division);
                prop_assert_eq!(sector.is_under_the_player, is_one);
                prop_assert_eq!(it.desk.commands(&sector.roll), is_one);
                prop_assert_eq!(!it.arrived(division).is_empty(), is_one);
            }
            let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
            it.desk.is_led(None, &mut sectors);
            prop_assert!(it.sectors.iter().all(|it| !it.is_under_the_player));
            prop_assert!((0..6).all(|division| it.arrived(division).is_empty()));
        }

        /// A division that is automatic from above listens to the AI, and so does everyone else's.
        #[test]
        fn nobody_else_orders_the_players_divisions(
            seed: u64, which: prop::sample::Index, one: prop::sample::Index, is_automatic: bool, evenings in 1..3_u64,
        ) {
            let mut it = Headquarters::new(seed, which);
            if is_automatic {
                let chain: Chain = it.sectors[it.some(one)].roll.chain_above();
                let mut automation = Automation::default();
                automation.choose(Whom::One(chain), true);
                for (number, sector) in it.sectors.iter_mut().enumerate() {
                    sector.is_automated_as(&automation, number);
                }
            }
            it.meets(None);
            for evening in 0..evenings {
                let now = evening * DAY + 21 * HOUR;
                let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
                prop_assert!(it.high_command.goes_on(now, &mut sectors).is_some());
            }
            let divisions = it.divisions();
            for (division, sector) in it.sectors.iter().enumerate() {
                let is_the_players = divisions.contains(&division) && !is_automatic;
                prop_assert_eq!(sector.is_under_the_player, is_the_players);
                prop_assert_eq!(sector.directives.is_empty(), is_the_players);
            }
        }

        /// What a general says about an Order arrives, and the division does it only if they obey.
        #[test]
        fn a_division_does_what_its_general_decides(
            seed: u64, which: prop::sample::Index, one: prop::sample::Index, order in an_order(),
            regard in a_regard(), tenths in 0..60_usize,
        ) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            for division in it.divisions() {
                it.meets_enemies(division, tenths);
            }
            it.desk.subordinates[division].regard = regard;
            let order = order_from(&it, division, order);
            it.orders(division, order);
            prop_assert!(it.does(division).is_empty());
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            let goal = Desk::goal(order, &it.desk.divisions(&sectors), &sectors);
            it.passes(1);
            let Some(goal) = goal else {
                prop_assert!(it.told(division).is_none() && it.does(division).is_empty());
                it.passes(1);
                prop_assert!(it.arrived(division).iter().any(|it| it.word == Word::NowhereToGo));
                return Ok(());
            };
            let response = it.told(division).unwrap().response.expect("the Order has arrived");
            let is_done = it.does(division);
            prop_assert_eq!(is_done.as_slice(), if response == Response::Obeys { &[goal][..] } else { &[] });
            let after = it.now;
            while it.does(division).is_empty() && it.now < after + 12 * HOUR {
                it.meets(None);
            }
            if response == Response::PutsOff {
                prop_assert_eq!(it.does(division), vec![goal]);
                prop_assert!(it.now >= after + 4 * HOUR);
            } else {
                prop_assert_eq!(it.does(division).len(), is_done.len(), "once is enough");
            }
            it.passes(1);
            let word = match response {
                Response::Obeys | Response::Pretends => Word::Obeys,
                Response::PutsOff => Word::PutsOff,
                Response::Refuses => Word::Refuses,
            };
            let is_written = it.arrived(division).iter().any(|it| it.word == word);
            prop_assert!(is_written, "{:?} {:?}", response, it.arrived(division));
            let offends = matches!(response, Response::Refuses);
            prop_assert!(it.desk.subordinates[division].has_offended || !offends);
            let others = it.divisions().into_iter().filter(|it| *it != division);
            for other in others {
                prop_assert!(it.does(other).is_empty());
            }
            let exchanges = matches!(order, CorpsOrder::Relieve(other) if other != division);
            let is_in_one = it.high_command.is_in_an_exchange(division);
            prop_assert_eq!(is_in_one, exchanges && !it.does(division).is_empty());
            for sector in &it.sectors {
                let unknown: Vec<_> = unexpected(&sector.trace).collect();
                prop_assert!(unknown.is_empty(), "{unknown:?}");
            }
        }

        /// To go ahead or to attack takes more courage than to stay, and someone stubborn hates to go back.
        /// What counts is the enemy at the place where the division is sent.
        #[test]
        fn what_is_asked_decides_who_resists(seed: u64, which: prop::sample::Index, one: prop::sample::Index) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            let other = it.divisions().into_iter().find(|it| *it != division).unwrap();
            // They refuse nothing without a reason.
            it.desk.subordinates[division].regard = Regard::new(START, 0);
            let mut obeys = |who: Temperament, order: CorpsOrder, [here, there]: [usize; 2]| {
                it.desk.subordinates[division].temperament = who;
                it.meets_enemies(division, here);
                it.meets_enemies(other, there);
                let sectors: Vec<_> = it.sectors.iter_mut().collect();
                let answers = (0..200).map(|_| it.desk.is_answered(division, order, &sectors));
                answers.filter(|it| *it == Response::Obeys).count()
            };
            let (steady, stubborn) = (Temperament::Steady, Temperament::Stubborn);
            let [ahead, stays, back] = [Line::Ahead(0), Line::Main, Line::Rear].map(CorpsOrder::Hold);
            prop_assert!(obeys(steady, ahead, [60, 0]) < obeys(steady, ahead, [0, 0]));
            prop_assert!(obeys(stubborn, back, [0, 0]) < obeys(stubborn, stays, [0, 0]));
            // Three for each man are too many to go out to, but not to wait for.
            it.meets_enemies(division, 30);
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            let mut obeyed = |order: CorpsOrder| {
                it.desk.subordinates[division].temperament = steady;
                let answers = (0..400).map(|_| it.desk.is_answered(division, order, &sectors));
                answers.filter(|it| *it == Response::Obeys).count()
            };
            prop_assert!(obeyed(ahead) < obeyed(stays));
            let place = Place { east: 0, north: 0 };
            prop_assert!(obeyed(CorpsOrder::Attack(division, place)) < obeyed(CorpsOrder::Attack(other, place)));
            prop_assert_eq!(obeyed(CorpsOrder::WaitBehind(division)), obeyed(CorpsOrder::WaitBehind(other)));
        }

        /// The next Order takes the place of the last one, and ends an exchange that it began.
        #[test]
        fn only_the_last_order_counts(
            seed: u64, which: prop::sample::Index, one: prop::sample::Index, before in an_order(), after in an_order(),
            waits in 0..3_u64,
        ) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            for division in it.divisions() {
                it.meets_enemies(division, 0);
            }
            it.desk.subordinates[division].regard = Regard::new(MOST, 0);
            let (before, after) = (order_from(&it, division, before), order_from(&it, division, after));
            it.orders(division, before);
            it.passes(waits);
            it.orders(division, after);
            it.passes(1);
            let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
            let goal = Desk::goal(after, &it.desk.divisions(&sectors), &sectors);
            sectors.clear();
            let response = it.told(division).and_then(|it| it.response);
            if let Some(goal) = goal && response == Some(Response::Obeys) {
                prop_assert_eq!(it.does(division).pop(), Some(goal));
                prop_assert!(waits > 0 || it.does(division).len() == 1);
                let exchanges = matches!(after, CorpsOrder::Relieve(other) if other != division);
                prop_assert_eq!(it.high_command.is_in_an_exchange(division), exchanges);
            }
        }

        /// Whoever lies is found out within two days, and it counts against them in the evening.
        #[test]
        fn lies_come_out(seed: u64, which: prop::sample::Index, one: prop::sample::Index) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            it.meets_enemies(division, 0);
            it.desk.has_lied(division, it.now);
            it.passes(23);
            prop_assert!(!it.desk.subordinates[division].has_offended);
            it.passes(26);
            let found = it.desk.subordinates[division];
            prop_assert!(found.has_offended && found.found_out_at.is_none());
            let told = it.arrived(division).into_iter().any(|it| it.word == Word::HasLied);
            prop_assert!(told);
            let plans = it.sectors.iter().map(|it| (Goal::Hold(it.land.line()), Reason::StandFast)).collect();
            let others: Vec<_> = it.divisions().into_iter().filter(|it| *it != division).collect();
            it.meets(Some(plans));
            let after = &it.desk.subordinates;
            prop_assert!(after[division].regard.standing < found.regard.standing);
            for other in others {
                prop_assert!(after[other].regard.standing > after[division].regard.standing);
            }
        }

        /// Reports come from every division all day long, and nobody sees one before it is there.
        #[test]
        fn every_division_writes_every_six_hours(seed: u64, which: prop::sample::Index, hours in 7..80_u64) {
            let mut it = Headquarters::new(seed, which);
            let mut before = it.divisions().len();
            for _ in 0..hours {
                it.passes(1);
                let all = it.divisions().into_iter().flat_map(|division| it.arrived(division));
                let all: Vec<_> = all.collect();
                prop_assert!(all.iter().all(|report| report.written_at <= it.now));
                before = before.max(all.len());
            }
            for division in it.divisions() {
                let reports = it.arrived(division);
                prop_assert!(reports.len() <= KEEPS);
                prop_assert!(reports.len() > 1);
                let last = reports.last().unwrap();
                prop_assert!(it.now - last.written_at < WRITES_EVERY + HOUR);
                for pair in reports.windows(2) {
                    prop_assert!(pair[0].written_at <= pair[1].written_at);
                }
            }
            let others = (0..it.sectors.len()).filter(|other| !it.divisions().contains(other));
            for other in others {
                prop_assert!(it.arrived(other).is_empty());
            }
        }

        /// Trouble is written of within the hour, and the player hears of it once.
        #[test]
        fn trouble_is_news_once(seed: u64, which: prop::sample::Index, one: prop::sample::Index) {
            let mut it = Headquarters::new(seed, which);
            for division in it.divisions() {
                it.meets_enemies(division, 0);
            }
            it.is_led(which);
            it.passes(7);
            let division = it.some(one);
            it.desk.subordinates[division].temperament = Temperament::Steady;
            it.meets_enemies(division, 80);
            let mut heard = 0;
            for _ in 0..14 * HOUR / MINUTE {
                let alerts = it.meets(None);
                heard += alerts.iter().filter(|it| **it == Alert::DivisionInTrouble).count();
            }
            let last = it.arrived(division).last().unwrap().word;
            prop_assert_eq!(last, Word::NeedsHelp);
            prop_assert_eq!(heard, 1);
        }

        /// What an honest Report says is what there is, as far as its general can count.
        #[test]
        fn a_report_is_about_the_division(seed: u64, which: prop::sample::Index, one: prop::sample::Index, tenths in 0..30_usize, winner in prop::option::of(prop::sample::select(vec![Side::Finns, Side::Soviets]))) {
            let mut it = Headquarters::without_a_corps(seed);
            if let Some(winner) = winner {
                it.sectors.iter_mut().for_each(|it| it.holders.are_known_from(|_| winner));
            }
            (0..it.sectors.len()).for_each(|division| it.meets_enemies(division, tenths));
            it.is_led(which);
            let division = it.some(one);
            let sector = &it.sectors[division];
            let report = it.arrived(division)[0];
            prop_assert_eq!((report.men, report.losses_today), (everyone(sector), 0));
            let counts = |by: f32| sector.army.standing() as f32 * by;
            prop_assert!((counts(0.7 * 0.5) - 1.0..=counts(1.4 * 1.5) + 1.0).contains(&(report.enemies as f32)));
            prop_assert_eq!(report.line, sector.land.line());
            for point in &sector.land.points {
                let (lost, taken) = (report.lost.contains(&point.place), report.taken.contains(&point.place));
                let has_changed_hands = winner.is_some_and(|it| it != point.belongs_to);
                prop_assert_eq!((lost, taken), match point.belongs_to {
                    Side::Finns => (has_changed_hands, false),
                    Side::Soviets => (false, has_changed_hands),
                });
            }
            let at = Point::from(report.at.unwrap());
            prop_assert!(at.distance(middle(sector.companies_at()).unwrap()) < 2.0);
        }

        /// The one who is removed is gone at once. The others fear the player more, and trust them less if
        /// it was for nothing.
        #[test]
        fn a_removal_is_heard_by_everyone(
            seed: u64, which: prop::sample::Index, one: prop::sample::Index, is_guilty: bool, order in an_order(),
        ) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            let order = order_from(&it, division, order);
            it.orders(division, order);
            it.passes(1);
            it.desk.subordinates[division].has_offended = is_guilty;
            it.desk.subordinates[division].regard.standing = 0;
            let was_answered = it.told(division).is_some_and(|it| it.response.is_some());
            let before = it.desk.subordinates.clone();
            let name = it.sectors[division].roll.general.name.clone();
            it.desk.command(CorpsCommand::Remove(division), it.now);
            it.desk.command(CorpsCommand::Remove(division), it.now);
            it.meets(None);
            prop_assert_ne!(&it.sectors[division].roll.general.name, &name);
            prop_assert_eq!(it.sectors[division].roll.served, 1, "once");
            prop_assert!(!was_answered || it.told(division).is_none(), "the new one starts afresh");
            prop_assert!(!it.desk.subordinates[division].has_offended);
            let feared = it.desk.subordinates[division].regard;
            prop_assert!(feared.standing == START && feared.fear > 0);
            for other in it.divisions().into_iter().filter(|it| *it != division) {
                let (then, now) = (before[other].regard, it.desk.subordinates[other].regard);
                prop_assert!(now.fear > then.fear);
                prop_assert_eq!(now.trust < then.trust, !is_guilty);
                prop_assert_eq!(it.sectors[other].roll.served, 0);
            }
            it.passes(1);
            prop_assert!(it.arrived(division).iter().any(|it| it.word == Word::TakesOver));
            let outside = (0..it.sectors.len()).find(|other| !it.divisions().contains(other)).unwrap();
            it.desk.command(CorpsCommand::Remove(outside), it.now);
            it.meets(None);
            prop_assert_eq!(it.sectors[outside].roll.served, 0);
            for sector in &it.sectors {
                prop_assert_eq!(unexpected(&sector.trace).count(), 0);
            }
        }

        /// The army lends a division that has nothing to do to a corps in need that it trusts, and no other.
        #[test]
        fn the_army_lends_what_it_can_spare(
            seed: u64, which: prop::sample::Index, is_needed: bool, is_free: bool, has_men: bool, is_busy: bool,
            standing in 0..=MOST,
        ) {
            let mut it = Headquarters::new(seed, which);
            let divisions = it.divisions();
            for division in 0..it.sectors.len() {
                let is_ours = divisions.contains(&division);
                let has_enemies = if is_ours { is_needed } else { !is_free };
                it.meets_enemies(division, if has_enemies { 30 } else { 0 });
                if !is_ours && !has_men {
                    it.is_left_with(division, 6);
                }
            }
            let corps = it.desk.corps().unwrap().to_owned();
            it.desk.careers.insert(corps.clone(), Career { standing, ..Career::default() });
            let straight_under_the_army = it.sectors.iter().position(|it| it.roll.corps().is_none());
            let free = straight_under_the_army.expect("there is one");
            if is_busy {
                it.high_command.exchanges(it.now, divisions[0], free);
            }
            it.desk.command(CorpsCommand::AskForADivision, it.now);
            prop_assert!(it.desk.waits_for_an_answer());
            let mut alerts = Vec::new();
            for _ in 0..HOUR / MINUTE {
                alerts.extend(it.meets(None));
            }
            prop_assert!(!it.desk.waits_for_an_answer() && alerts.contains(&Alert::ArmyAnswered));
            let answer = match () {
                () if standing < LENDS_FROM => ArmyAnswer::HasNoConfidence,
                () if !is_needed => ArmyAnswer::IsNotNeeded,
                () if !is_free || !has_men || is_busy => ArmyAnswer::NobodyIsFree,
                () => ArmyAnswer::Lends(free),
            };
            prop_assert_eq!(it.desk.answer(), Some(answer));
            let now = it.divisions();
            prop_assert_eq!(now.contains(&free), answer == ArmyAnswer::Lends(free));
            prop_assert_eq!(it.sectors[free].is_under_the_player, now.contains(&free));
            prop_assert!(divisions.iter().all(|it| now.contains(it)));
            // It stays with the corps on the next days.
            let roll = &it.sectors[free].roll;
            let later = roll.clone().after(it.sectors[free].land, crate::calendar::Day(1), 0);
            prop_assert_eq!(it.desk.commands(&later), now.contains(&free));
        }

        /// The Order of the General of the Army arrives after they have written it, and is judged only once
        /// the corps has had time for it.
        #[test]
        fn the_army_judges_what_it_has_ordered(
            seed: u64, which: prop::sample::Index, wanted in a_line(), holds: bool,
            given in 1..30_u64, standing in COMMANDER_REMOVED_BELOW..=MOST,
        ) {
            let mut it = Headquarters::new(seed, which);
            let corps = it.desk.corps().unwrap().to_owned();
            it.desk.careers.insert(corps.clone(), Career { standing, ..Career::default() });
            for division in it.divisions() {
                it.meets_enemies(division, if holds { 5 } else { 30 });
                it.sectors[division].army.groups.clear();
            }
            if !holds {
                it.sectors.iter_mut().for_each(|it| it.holders.are_known_from(|_| Side::Soviets));
            }
            let plans = vec![(Goal::Hold(wanted), Reason::StandFast); it.sectors.len()];
            it.meets(Some(plans.clone()));
            prop_assert!(it.desk.from_the_army().is_none() && it.desk.judged().is_none());
            it.passes(given);
            let order = *it.desk.from_the_army().expect("it has arrived");
            prop_assert_eq!(order.goal, Goal::Hold(wanted));
            let names: Vec<String> = it.sectors.iter().map(|it| it.roll.above[0].name.clone()).collect();
            let alerts = it.meets(Some(plans));
            let has_had_time = it.now >= order.arrives_at + HAS_TIME_FOR_IT;
            prop_assert_eq!(it.desk.judged().is_some(), has_had_time);
            let Some(judged) = it.desk.judged().copied() else {
                prop_assert_eq!(it.desk.standing(), standing);
                return Ok(());
            };
            prop_assert_eq!(judged.was_obeyed, Line::Main <= wanted);
            if judged.was_obeyed {
                let breached = it.divisions().into_iter().any(|division| it.sectors[division].is_breached());
                prop_assert_eq!(judged.went_well, !breached);
            }
            let is_removed = standing + judged.standing < COMMANDER_REMOVED_BELOW;
            prop_assert_eq!(alerts.contains(&Alert::LostTheCorps), is_removed);
            let divisions = it.divisions();
            for (division, name) in names.iter().enumerate() {
                let is_someone_else = it.sectors[division].roll.above[0].name != *name;
                prop_assert_eq!(is_someone_else, is_removed && divisions.contains(&division));
            }
            let expected = if is_removed { 0 } else { (standing + judged.standing).min(MOST) };
            prop_assert_eq!(it.desk.standing(), expected);
        }

        /// An attack counts as done if the place is ours, or at least if someone was sent there in time.
        #[test]
        fn an_attack_is_judged_by_the_place(seed: u64, which: prop::sample::Index, at in any::<(prop::sample::Index, prop::sample::Index)>(), is_ours: bool, is_sent: bool) {
            let mut it = Headquarters::new(seed, which);
            it.passes(1);
            let division = it.some(at.0);
            let place = at.1.get(&it.sectors[division].land.points).place;
            let side = if is_ours { Side::Finns } else { Side::Soviets };
            it.sectors.iter_mut().for_each(|it| it.holders.are_known_from(|_| side));
            if is_sent {
                it.orders(division, CorpsOrder::Attack(division, place));
            }
            let order = FromAbove {
                goal: Goal::Attack(place),
                reason: Reason::CanBeTakenBack,
                written_at: 0,
                arrives_at: it.now,
                has_arrived: true,
            };
            let divisions = it.divisions();
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            let (was_obeyed, went_well) = it.desk.has_done(order, order.goal, &divisions, &sectors);
            prop_assert_eq!(was_obeyed, is_ours || is_sent);
            if was_obeyed {
                prop_assert_eq!(went_well, is_ours);
            }
        }

        /// Divisions without enemies hold whatever line they like, and nobody judges the corps by them.
        #[test]
        fn the_army_looks_only_at_divisions_that_fight(seed: u64, which: prop::sample::Index, one: prop::sample::Index, lines in prop::collection::vec(a_line(), Land::on_the_first_day().len())) {
            let mut it = Headquarters::new(seed, which);
            let fights = it.some(one);
            for division in it.divisions() {
                it.meets_enemies(division, if division == fights { 20 } else { 0 });
            }
            let plans = lines.iter().map(|line| (Goal::Hold(*line), Reason::StandFast)).collect();
            it.meets(Some(plans));
            it.passes(1);
            prop_assert_eq!(it.desk.from_the_army().unwrap().goal, Goal::Hold(lines[fights]));
        }

        /// Everything on the desk is saved.
        #[test]
        fn a_desk_is_saved(seed: u64, which: prop::sample::Index, one: prop::sample::Index, order in an_order(), hours in 0..8_u64) {
            let mut it = Headquarters::new(seed, which);
            let division = it.some(one);
            let order = order_from(&it, division, order);
            it.orders(division, order);
            it.desk.command(CorpsCommand::AskForADivision, it.now);
            it.passes(hours);
            let saved = serde_json::to_string(&it.desk).unwrap();
            prop_assert_eq!(serde_json::from_str::<Desk>(&saved).unwrap(), it.desk);
        }
    }
}
