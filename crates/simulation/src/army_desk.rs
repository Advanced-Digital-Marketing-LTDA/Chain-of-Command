//! The player as the General of the Army. They split the front between the Corps Generals, tell them what to
//! hold or take, and know only what these write. The Supreme Commander tells the army what to do.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::corps::{
    Career, Desk, FINDS_OUT_AFTER, HAS_TIME_FOR_IT, KEEPS, Kind, LOOKS_EVERY, PUTS_OFF_FOR, Truth,
    WRITES_EVERY, breached, everyone, is_put_under, miscounts, objects, responds,
    someone_else_leads, turned_out, wants_of_them, who_counts, writes,
};
use crate::dispatches::STAFF_TAKES;
use crate::high_command::{HighCommand, PlayersArmy};
use crate::long_war::middle;
use crate::relations::{DayOfAUnit, START};
use crate::sector::Sector;
use crate::tactics::Mastery;
use crate::temperament::Temperament;
use crate::{
    Alert, FromAbove, Goal, Judged, Land, Line, Place, Punishment, Reason, Regard, Relations,
    Response, Roll, SeededRandom, Side, Word,
};

/// What the General of the Army tells a corps to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmyOrder {
    /// All of its divisions hold this line, and go there first if they are somewhere else. One that has no such
    /// line takes the closest one ahead of it.
    Hold(Line),
    /// One of its divisions takes this place.
    Attack(Place),
}

impl ArmyOrder {
    fn goal(self) -> Goal {
        match self {
            Self::Hold(line) => Goal::Hold(line),
            Self::Attack(place) => Goal::Attack(place),
        }
    }
}

/// Everything that the General of the Army can do. Each corps goes by its name, and a division by its number on
/// the front.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmyCommand {
    Order(String, ArmyOrder),
    /// Puts a division under this corps, or keeps it as the army's reserve.
    Give(usize, Option<String>),
    /// The main effort is with this corps, or nowhere.
    MainEffort(Option<String>),
    /// Takes the corps away from its general.
    Remove(String),
}

/// What a Corps General writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorpsReport {
    pub corps: String,
    pub word: Word,
    /// The one furthest back of those that its divisions hold against an enemy.
    pub line: Line,
    /// Where most of its men are.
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
    /// The objective of the Supreme Commander that it is about, by its number.
    pub objective: Option<u32>,
    has_arrived: bool,
}

/// The last Order that a corps has had from the player.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorpsTold {
    pub order: ArmyOrder,
    pub written_at: u64,
    /// Nothing until the Staff has taken it up, within a minute.
    arrives_at: Option<u64>,
    response: Option<Response>,
    /// When whoever puts it off begins.
    begins_at: Option<u64>,
}

/// A Corps General, as the General of the Army knows them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorpsGeneral {
    name: String,
    pub temperament: Temperament,
    pub regard: Regard,
    pub told: Option<CorpsTold>,
    disobeyed: bool,
    lies: usize,
    /// Whether they are known to have lied or disobeyed.
    pub has_offended: bool,
    /// When the Staff finds out about a lie.
    found_out_at: Option<u64>,
    /// What they really think of how the corps is doing, and the last word of theirs that has arrived.
    last: Option<Word>,
    last_heard: Option<Word>,
}

impl CorpsGeneral {
    fn new(seed: u64, name: &str, regard: Regard) -> Self {
        let mix = |mixed: u64, byte: u8| mixed.wrapping_mul(31).wrapping_add(byte.into());
        let mut random = SeededRandom::new(name.bytes().fold(seed, mix));
        Self {
            name: name.to_owned(),
            temperament: Temperament::any(&mut random),
            regard,
            told: None,
            disobeyed: false,
            lies: 0,
            has_offended: false,
            found_out_at: None,
            last: None,
            last_heard: None,
        }
    }
}

/// A division on its way to another corps, as far as the Staffs are concerned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transfer {
    pub division: usize,
    /// None is the army's reserve.
    pub to: Option<String>,
    /// Nothing until the Staff has taken it up, within a minute.
    counts_from: Option<u64>,
}

/// Everything on the desk of the General of the Army. It is empty while the player is someone else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArmyDesk {
    random: SeededRandom,
    /// Draws the Temperament of every Corps General.
    seed: u64,
    army: Option<String>,
    careers: BTreeMap<String, Career>,
    generals: BTreeMap<String, CorpsGeneral>,
    /// Every corps whose general has to go.
    removals: BTreeSet<String>,
    transfers: Vec<Transfer>,
    /// Those on their way too, in the order in which they were written.
    reports: Vec<CorpsReport>,
    main_effort: Option<String>,
    from_above: Option<FromAbove>,
    judged: Option<Judged>,
    #[serde(skip)]
    news: Vec<Alert>,
}

/// The name of the corps that the division is under, if this army has it.
fn corps_in<'a>(roll: &'a Roll, army: &str) -> Option<&'a str> {
    let corps = roll.corps().filter(|_| is_in(roll, army))?;
    Some(&corps.leads)
}

/// Whether the division is in this army. Every one is in the armed forces.
fn is_in(roll: &Roll, army: &str) -> bool {
    let is_everyone = army == Roll::supreme_commander().leads;
    roll.army()
        .is_some_and(|it| is_everyone || it.leads == army)
}

impl ArmyDesk {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            seed,
            army: None,
            careers: BTreeMap::new(),
            generals: BTreeMap::new(),
            removals: BTreeSet::new(),
            transfers: Vec::new(),
            reports: Vec::new(),
            main_effort: None,
            from_above: None,
            judged: None,
            news: Vec::new(),
        }
    }

    /// The desk of the Supreme Commander, who knows the same Corps Generals as the General of the Army.
    pub(crate) fn of_the_supreme_commander(&self, seed: u64) -> Self {
        Self {
            army: Some(Roll::supreme_commander().leads.clone()),
            random: SeededRandom::new(seed),
            ..Self::new(self.seed)
        }
    }

    fn is_of_the_supreme_commander(&self) -> bool {
        self.army.as_ref() == Some(&Roll::supreme_commander().leads)
    }

    /// The army that the player commands, if any.
    pub fn army(&self) -> Option<&str> {
        self.army.as_deref()
    }

    /// Whether this division is in the player's army, under a corps or not.
    pub fn commands(&self, roll: &Roll) -> bool {
        self.army().is_some_and(|army| is_in(roll, army))
    }

    /// Whether this division is the player's reserve, and under no corps.
    fn keeps(&self, roll: &Roll) -> bool {
        self.commands(roll) && roll.corps().is_none() && !self.is_of_the_supreme_commander()
    }

    /// Every corps of the army, by its name.
    pub fn corps<'a>(&self, rolls: impl Iterator<Item = &'a Roll>) -> BTreeSet<&'a str> {
        let army = self.army().unwrap_or_default();
        rolls.filter_map(|roll| corps_in(roll, army)).collect()
    }

    /// The Standing of the player with the Supreme Commander.
    pub fn standing(&self) -> i32 {
        self.career().standing
    }

    fn career(&self) -> Career {
        let career = self.army.as_ref().and_then(|it| self.careers.get(it));
        career.copied().unwrap_or_default()
    }

    /// The general of this corps.
    pub fn general(&self, corps: &str) -> Option<&CorpsGeneral> {
        self.generals.get(corps)
    }

    /// Every Report of this corps that has arrived, the newest last.
    pub fn reports<'a>(
        &'a self,
        corps: &'a str,
    ) -> impl DoubleEndedIterator<Item = &'a CorpsReport> {
        let all = self.reports.iter();
        all.filter(move |it| it.corps == corps && it.has_arrived)
    }

    /// The corps with the main effort, if any.
    pub fn main_effort(&self) -> Option<&str> {
        self.main_effort.as_deref()
    }

    /// Divisions whose corps changes soon.
    pub fn transfers(&self) -> &[Transfer] {
        &self.transfers
    }

    /// What the Supreme Commander wants, once it has arrived.
    pub fn from_above(&self) -> Option<&FromAbove> {
        self.from_above.as_ref().filter(|it| it.has_arrived)
    }

    /// How the Order before that turned out.
    pub fn judged(&self) -> Option<&Judged> {
        self.judged.as_ref()
    }

    /// Every line that this corps can be told to hold, from the border to the rear.
    pub fn lines<'a>(
        &self,
        corps: &str,
        front: impl Iterator<Item = (&'a Roll, &'a Land)>,
    ) -> Vec<Line> {
        let army = self.army().unwrap_or_default();
        let its = front.filter(|(roll, _)| corps_in(roll, army) == Some(corps));
        let lines = its.flat_map(|(_, land)| land.lines());
        let lines: BTreeSet<Line> = lines.map(Land::line).collect();
        lines.into_iter().collect()
    }

    /// Whether the player can put this division there. Every corps keeps at least one that isn't leaving.
    pub fn can_give(&self, division: usize, to: Option<&str>, rolls: &[&Roll]) -> bool {
        let Some(roll) = rolls.get(division).filter(|roll| self.commands(roll)) else {
            return false;
        };
        let all = self.corps(rolls.iter().copied());
        let goes_to = |number: usize| {
            let mut leaves = self.transfers.iter();
            let leaves = leaves.find(|it| it.division == number);
            match leaves {
                Some(it) => it.to.as_deref(),
                None => rolls[number].corps().map(|it| it.leads.as_str()),
            }
        };
        let now = roll.corps().map(|it| it.leads.as_str());
        let is_needed = now.is_some_and(|corps| {
            let others = (0..rolls.len()).filter(|it| *it != division && self.commands(rolls[*it]));
            let stays = |it: &usize| {
                let its = rolls[*it].corps().map(|it| it.leads.as_str());
                its == Some(corps) && goes_to(*it) == Some(corps)
            };
            to != Some(corps) && !others.into_iter().any(|it| stays(&it))
        });
        goes_to(division) != to && to.is_none_or(|it| all.contains(it)) && !is_needed
    }

    /// What the player has to hear of now.
    pub(crate) fn takes_news(&mut self) -> Vec<Alert> {
        std::mem::take(&mut self.news)
    }

    /// The player writes something. The Staff takes it up within a minute.
    pub(crate) fn command(&mut self, command: ArmyCommand, rolls: &[&Roll], now: u64) {
        let all = self.corps(rolls.iter().copied());
        match command {
            ArmyCommand::Order(corps, order) if all.contains(corps.as_str()) => {
                self.known(&corps).told = Some(CorpsTold {
                    order,
                    written_at: now,
                    arrives_at: None,
                    response: None,
                    begins_at: None,
                });
            }
            ArmyCommand::Remove(corps) if all.contains(corps.as_str()) => {
                self.removals.insert(corps);
            }
            ArmyCommand::MainEffort(corps)
                if corps.as_ref().is_none_or(|it| all.contains(it.as_str())) =>
            {
                self.main_effort = corps;
            }
            ArmyCommand::Give(division, to) if self.can_give(division, to.as_deref(), rolls) => {
                self.transfers.retain(|it| it.division != division);
                // Whoever is to stay after all doesn't go anywhere.
                if rolls[division].corps().map(|it| &it.leads) != to.as_ref() {
                    self.transfers.push(Transfer {
                        division,
                        to,
                        counts_from: None,
                    });
                }
            }
            _ => {}
        }
    }

    /// The player is someone else from now on, or the general of this army. Then every corps under them says how
    /// it is doing.
    pub(crate) fn is_led(
        &mut self,
        army: Option<String>,
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        desk: &Desk,
    ) {
        if self.army == army {
            return;
        }
        for sector in sectors.iter_mut().filter(|it| self.keeps(&it.roll)) {
            sector.is_under_the_player = false;
        }
        self.army = army;
        self.removals.clear();
        self.transfers.clear();
        self.reports.clear();
        self.news.clear();
        (self.main_effort, self.from_above, self.judged) = (None, None, None);
        for it in self.generals.values_mut() {
            (it.told, it.last, it.last_heard) = (None, None, None);
        }
        high_command.players_army = self.army.clone().map(PlayersArmy::new);
        self.hears_from_everyone(sectors, desk);
    }

    /// Every corps says how it is doing.
    pub(crate) fn hears_from_everyone(&mut self, sectors: &mut [&mut Sector], desk: &Desk) {
        self.knows_its_generals(sectors);
        let now = sectors.first().map_or(0, |it| it.steps());
        for corps in self.every_corps(sectors) {
            self.gets_a_report(&corps, sectors, desk, (None, None), now);
            let report = self.reports.last_mut().expect("it has just been written");
            (report.arrives_at, report.has_arrived) = (now, true);
            let heard = Some(report.word);
            self.known(&corps).last_heard = heard;
        }
    }

    pub(crate) fn every_corps(&self, sectors: &[&mut Sector]) -> Vec<String> {
        let all = self.corps(sectors.iter().map(|it| &it.roll));
        all.into_iter().map(str::to_owned).collect()
    }

    pub(crate) fn divisions_of(&self, corps: &str, sectors: &[&mut Sector]) -> Vec<usize> {
        let army = self.army().unwrap_or_default();
        let is_its = |it: &usize| corps_in(&sectors[*it].roll, army) == Some(corps);
        (0..sectors.len()).filter(is_its).collect()
    }

    pub(crate) fn known(&mut self, corps: &str) -> &mut CorpsGeneral {
        let general = self.generals.get_mut(corps);
        general.expect("every corps has a general")
    }

    /// Whoever leads each corps now, and which divisions only the player gives Orders. Returns every corps with
    /// someone new.
    fn knows_its_generals(&mut self, sectors: &mut [&mut Sector]) -> Vec<String> {
        let is_supreme = self.is_of_the_supreme_commander();
        let its = sectors.iter_mut();
        for sector in its.filter(|it| self.commands(&it.roll) && !is_supreme) {
            sector.is_under_the_player =
                self.keeps(&sector.roll) && !sector.is_automatic_from_above();
        }
        let mut new = Vec::new();
        for corps in self.every_corps(sectors) {
            let first = self.divisions_of(&corps, sectors)[0];
            let name = &sectors[first].roll.above[0].name;
            let before = self.generals.get(&corps);
            if before.is_some_and(|it| it.name == *name) {
                continue;
            }
            let regard = before.map_or(Regard::new(START, 0), |it| it.regard.of_a_replacement());
            let mut general = CorpsGeneral::new(self.seed, name, regard);
            // Whoever takes over goes on with what is being done, and hears of what is still on its way.
            let told = before.and_then(|it| it.told);
            general.told = told.filter(|it| matches!(it.response, None | Some(Response::Obeys)));
            if before.is_some() {
                new.push(corps.clone());
            }
            self.generals.insert(corps, general);
        }
        new
    }

    /// Everything that has come up on the desk since the Sectors last met.
    pub(crate) fn goes_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        desk: &Desk,
        plans: Option<&[(Goal, Reason)]>,
    ) {
        if self.army.is_none() {
            return;
        }
        self.generals_take_over(sectors, desk, now);
        for corps in std::mem::take(&mut self.removals) {
            self.is_removed(&corps, sectors, desk, now);
        }
        let army = high_command.players_army.as_mut();
        army.expect("the player commands it")
            .main_effort
            .clone_from(&self.main_effort);
        for it in &mut self.transfers {
            it.counts_from
                .get_or_insert_with(|| now + 2 * self.random.pick(STAFF_TAKES));
        }
        let counts = |it: &mut Transfer| it.counts_from.is_some_and(|from| from <= now);
        for it in self.transfers.extract_if(.., counts) {
            high_command.ends_the_exchange_of(it.division);
            let is_in_reserve = it.to.is_none();
            is_put_under(it.division, it.to, sectors);
            if is_in_reserve {
                sectors[it.division].waits_in_the_reserve();
            }
        }
        self.knows_its_generals(sectors);
        for corps in self.every_corps(sectors) {
            self.order_goes_on(&corps, sectors, high_command, desk, now);
            self.is_found_out(&corps, sectors, desk, now);
            self.writes_if_due(&corps, sectors, desk, now);
        }
        if let Some(plans) = plans {
            self.day_is_judged(sectors);
            self.is_told_by_the_supreme_commander(sectors, plans, now);
        }
        if let Some(it) = &mut self.from_above
            && !it.has_arrived
            && it.arrives_at <= now
        {
            it.has_arrived = true;
            self.news.push(Alert::Directed);
        }
        self.reports_arrive(now);
    }

    /// Whoever leads a corps since the Sectors last met writes. Returns every corps with someone new.
    pub(crate) fn generals_take_over(
        &mut self,
        sectors: &mut [&mut Sector],
        desk: &Desk,
        now: u64,
    ) -> Vec<String> {
        let new = self.knows_its_generals(sectors);
        for corps in &new {
            self.gets_a_report(corps, sectors, desk, (Some(Word::TakesOver), None), now);
        }
        new
    }

    /// Someone else gets the corps, and every other Corps General hears of it.
    pub(crate) fn is_removed(
        &mut self,
        corps: &str,
        sectors: &mut [&mut Sector],
        desk: &Desk,
        now: u64,
    ) {
        if self.divisions_of(corps, sectors).is_empty() {
            return;
        }
        let is_guilty = self.known(corps).has_offended;
        someone_else_leads(corps, sectors);
        for it in self.generals.values_mut() {
            it.regard
                .hears_of_a_punishment(Punishment::Removal, is_guilty);
        }
        self.knows_its_generals(sectors);
        self.gets_a_report(corps, sectors, desk, (Some(Word::TakesOver), None), now);
    }

    /// How long the Staffs between here and this corps take over an Order or a Report.
    pub(crate) fn takes_to(&mut self, corps: &str, sectors: &[&mut Sector]) -> u64 {
        let roll = &sectors[self.divisions_of(corps, sectors)[0]].roll;
        let army = roll.army_general();
        let army = army.filter(|_| self.is_of_the_supreme_commander());
        let takes = self.takes(roll.above[0].skill);
        takes + army.map_or(0, |it| self.takes(it.skill))
    }

    fn takes(&mut self, skill: Mastery) -> u64 {
        (self.random.pick(STAFF_TAKES) as f32 * skill.slows_the_staff()) as u64
    }

    /// The last Order of the player to this corps arrives, or its general does something about it.
    fn order_goes_on(
        &mut self,
        corps: &str,
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        desk: &Desk,
        now: u64,
    ) {
        let Some(mut told) = self.known(corps).told else {
            return;
        };
        if told.arrives_at.is_none() {
            told.arrives_at = Some(now + self.takes_to(corps, sectors));
            self.known(corps).told = Some(told);
        }
        let goal = told.order.goal();
        match (told.response, told.begins_at) {
            (None, _) if told.arrives_at <= Some(now) => {
                let response = self.is_answered(corps, told.order, 0.0, sectors);
                told.response = Some(response);
                let word = match response {
                    Response::Obeys => {
                        high_command.takes_up(corps, goal, sectors);
                        Word::Obeys
                    }
                    Response::PutsOff => {
                        told.begins_at = Some(now + self.random.pick(PUTS_OFF_FOR));
                        Word::PutsOff
                    }
                    Response::Refuses => {
                        self.has_disobeyed(corps);
                        Word::Refuses
                    }
                    Response::Pretends => {
                        self.has_lied(corps, now);
                        Word::Obeys
                    }
                };
                self.known(corps).told = Some(told);
                self.gets_a_report(corps, sectors, desk, (Some(word), None), now);
            }
            (Some(Response::PutsOff), Some(begins_at)) if begins_at <= now => {
                high_command.takes_up(corps, goal, sectors);
                (told.response, told.begins_at) = (Some(Response::Obeys), None);
                self.known(corps).told = Some(told);
            }
            _ => {}
        }
    }

    pub(crate) fn has_disobeyed(&mut self, corps: &str) {
        let it = self.known(corps);
        (it.disobeyed, it.has_offended) = (true, true);
    }

    /// What the general says to an Order. They count the enemies in front of their own corps, or for a place,
    /// those of the division that has it. A date that is close gives them so much `more` against it.
    pub(crate) fn is_answered(
        &mut self,
        corps: &str,
        order: ArmyOrder,
        more: f32,
        sectors: &[&mut Sector],
    ) -> Response {
        let divisions = who_counts(&self.divisions_of(corps, sectors), sectors);
        let skill = sectors[divisions[0]].roll.above[0].skill;
        let furthest_back = divisions.iter().map(|it| sectors[*it].land.line()).max();
        let holds = furthest_back.expect("a corps has divisions");
        let (kind, at) = match order {
            ArmyOrder::Hold(line) if line < holds => (Kind::Dares, divisions.clone()),
            ArmyOrder::Hold(line) if line > holds => (Kind::GoesBack, divisions.clone()),
            ArmyOrder::Hold(_) => (Kind::Stays, divisions.clone()),
            ArmyOrder::Attack(place) => {
                let has = |it: &usize| {
                    let points = &sectors[*it].land.points;
                    points.iter().any(|point| point.place == place)
                };
                let there = (0..sectors.len()).filter(has);
                (Kind::Dares, there.collect())
            }
        };
        let enemies: usize = at.iter().map(|it| sectors[*it].army.standing()).sum();
        let men: usize = divisions.iter().map(|it| everyone(sectors[*it])).sum();
        let pressure = enemies as f32 / men.max(1) as f32 * miscounts(skill, &mut self.random);
        let it = self.known(corps);
        let (who, regard) = (it.temperament, it.regard);
        let objection = objects(who, 2.0 - skill.misjudges(), kind, pressure) + more;
        responds(objection, &regard, [(); 3].map(|()| self.random.unit()))
    }

    pub(crate) fn has_lied(&mut self, corps: &str, now: u64) {
        let at = now + self.random.pick(FINDS_OUT_AFTER);
        self.known(corps).found_out_at.get_or_insert(at);
    }

    /// Returns whether the Staff has just found out about a lie.
    pub(crate) fn is_found_out(
        &mut self,
        corps: &str,
        sectors: &mut [&mut Sector],
        desk: &Desk,
        now: u64,
    ) -> bool {
        let it = self.known(corps);
        if it.found_out_at.is_none_or(|at| at > now) {
            return false;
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
        self.gets_a_report(corps, sectors, desk, (Some(Word::HasLied), None), now);
        true
    }

    /// How the corps is, as its Division Generals write it to their Corps General.
    fn as_its_divisions_write(
        &mut self,
        divisions: &[usize],
        sectors: &[&mut Sector],
        desk: &Desk,
        mut counts: impl FnMut(&mut SeededRandom, Mastery) -> f32,
    ) -> Truth {
        let mut all = Truth {
            men: 0,
            losses_today: 0,
            enemies: 0,
            surrounded: 0,
            is_breached: false,
            asks_for_relief: false,
        };
        for division in divisions {
            let sector = &*sectors[*division];
            let who = desk.temperament_of(*division, sector.roll.served);
            let miscounts = counts(&mut self.random, sector.roll.general.skill);
            let truth = Truth::of(sector);
            let (word, men, losses, enemies) = writes(truth, who, miscounts, false);
            all.men += men;
            all.losses_today += losses;
            all.enemies += enemies;
            all.surrounded += truth.surrounded_of(enemies);
            all.is_breached |= word == Word::BrokenThrough;
            all.asks_for_relief |= word == Word::AsksForRelief;
        }
        all
    }

    pub(crate) fn writes_if_due(
        &mut self,
        corps: &str,
        sectors: &mut [&mut Sector],
        desk: &Desk,
        now: u64,
    ) {
        if now.is_multiple_of(WRITES_EVERY) {
            self.gets_a_report(corps, sectors, desk, (None, None), now);
        } else if now.is_multiple_of(LOOKS_EVERY) {
            let divisions = self.divisions_of(corps, sectors);
            let known = self.as_its_divisions_write(&divisions, sectors, desk, |_, _| 1.0);
            let it = self.known(corps);
            let (word, ..) = writes(known, it.temperament, 1.0, false);
            if word.is_trouble() && it.last != Some(word) {
                self.gets_a_report(corps, sectors, desk, (None, None), now);
            }
        }
    }

    /// The corps writes, or the Staff of the army writes about it. With no word of its own, a Report says how the
    /// corps is doing. It can be about an objective.
    pub(crate) fn gets_a_report(
        &mut self,
        corps: &str,
        sectors: &[&mut Sector],
        desk: &Desk,
        (says, objective): (Option<Word>, Option<u32>),
        now: u64,
    ) {
        let divisions = self.divisions_of(corps, sectors);
        let takes = self.takes_to(corps, sectors);
        let is_from_the_staff = says == Some(Word::HasLied);
        let (who, lies) = {
            let it = self.known(corps);
            (it.temperament, it.regard.lies())
        };
        let hides = self.random.chance(lies) && !is_from_the_staff;
        let (honest, written, surrounded) = if is_from_the_staff {
            let truths = divisions.iter().map(|it| Truth::of(sectors[*it]));
            let (men, losses, enemies, surrounded) =
                truths.fold((0, 0, 0, 0), |(men, losses, enemies, surrounded), it| {
                    (
                        men + it.men,
                        losses + it.losses_today,
                        enemies + it.enemies,
                        surrounded + it.surrounded,
                    )
                });
            (
                Word::HasLied,
                (Word::HasLied, men, losses, enemies),
                surrounded,
            )
        } else {
            let known = self.as_its_divisions_write(&divisions, sectors, desk, |random, skill| {
                miscounts(skill, random)
            });
            // What their divisions have counted, they only judge again.
            let (honest, ..) = writes(known, who, 1.0, false);
            let written = writes(known, who, 1.0, hides);
            (honest, written, known.surrounded_of(written.3))
        };
        let (word, men, losses_today, enemies) = written;
        let is_a_lie = hides && honest != word;
        if is_a_lie {
            self.has_lied(corps, now);
        }
        if says.is_none() {
            self.known(corps).last = Some(honest);
        }
        let changed = divisions.iter().flat_map(|it| sectors[*it].holders());
        let changed = changed.filter(|(point, holder)| point.belongs_to != *holder);
        let (lost, taken): (Vec<_>, Vec<_>) = changed
            .map(|(point, _)| point)
            .partition(|point| point.belongs_to == Side::Finns);
        let lines = who_counts(&divisions, sectors).into_iter();
        let line = lines.map(|it| sectors[it].land.line()).max();
        let companies = divisions.iter().flat_map(|it| sectors[*it].companies_at());
        self.reports.push(CorpsReport {
            corps: corps.to_owned(),
            word: says.unwrap_or(word),
            line: line.expect("a corps has divisions"),
            at: middle(companies).map(Place::from),
            men,
            losses_today,
            enemies,
            surrounded,
            lost: lost
                .iter()
                .filter(|_| !is_a_lie)
                .map(|it| it.place)
                .collect(),
            taken: taken.iter().map(|it| it.place).collect(),
            written_at: now,
            arrives_at: now + takes,
            objective,
            has_arrived: false,
        });
    }

    pub(crate) fn reports_arrive(&mut self, now: u64) {
        let due = self.reports.iter_mut();
        for it in due.filter(|it| !it.has_arrived && it.arrives_at <= now) {
            it.has_arrived = true;
            let general = self.generals.get_mut(&it.corps);
            let heard = &mut general.expect("every corps has a general").last_heard;
            if it.word.is_trouble() && *heard != Some(it.word) {
                self.news.push(Alert::CorpsInTrouble);
            }
            *heard = Some(it.word);
        }
        let mut kept = BTreeMap::new();
        let mut answered = BTreeSet::new();
        self.reports.reverse();
        self.reports.retain(|it| {
            let count = kept.entry(it.corps.clone()).or_insert(0);
            *count += usize::from(it.has_arrived);
            // The last answer about each objective stays.
            let is_the_answer = it.has_arrived
                && it.objective.is_some()
                && answered.insert((it.corps.clone(), it.objective));
            !it.has_arrived || *count <= KEEPS || is_the_answer
        });
        self.reports.reverse();
    }

    /// What the day has done to how the Corps Generals and the player think of each other.
    pub(crate) fn day_is_judged(&mut self, sectors: &[&mut Sector]) {
        for corps in self.every_corps(sectors) {
            let truths = self.divisions_of(&corps, sectors).into_iter();
            let truths = truths.map(|it| Truth::of(sectors[it]));
            let (men, losses) = truths.fold((0, 0), |(men, losses), it| {
                (men + it.men, losses + it.losses_today)
            });
            let it = self.known(&corps);
            it.regard = it.regard.after_a_day(DayOfAUnit {
                losses: losses as f32 / (men + losses).max(1) as f32,
                was_shelled: false,
                disobeyed: it.disobeyed,
                lies: it.lies,
            });
            (it.disobeyed, it.lies) = (false, 0);
        }
    }

    /// The Supreme Commander judges the army by its last Order, and writes what they want now.
    fn is_told_by_the_supreme_commander(
        &mut self,
        sectors: &mut [&mut Sector],
        plans: &[(Goal, Reason)],
        now: u64,
    ) {
        let all: Vec<usize> = (0..sectors.len())
            .filter(|it| self.commands(&sectors[*it].roll))
            .collect();
        let counts = who_counts(&all, sectors);
        let Some((goal, reason)) = wants_of_them(&all, &counts, plans) else {
            return;
        };
        let due = self.from_above;
        let due = due.filter(|it| it.has_arrived && now >= it.arrives_at + HAS_TIME_FOR_IT);
        if let Some(before) = due {
            let sent = |place: Place| {
                let told = self.generals.values().filter_map(|it| it.told);
                let mut told = told.filter(|told| told.written_at >= before.arrives_at);
                told.any(|told| told.order == ArmyOrder::Attack(place))
            };
            // An army this long has a hole somewhere on most days. It holds out while most of it does.
            let holds_out = 2 * breached(&counts, sectors) < counts.len();
            let (was_obeyed, went_well) =
                turned_out(before, goal, &counts, sectors, holds_out, sent);
            let standing = Relations::judge_an_order(was_obeyed, went_well);
            self.judged = Some(Judged {
                goal: before.goal,
                was_obeyed,
                went_well,
                standing,
            });
            self.is_judged(standing, sectors);
        }
        let takes = self.takes(Roll::supreme_commander().skill);
        let before = self.from_above;
        let is_the_same = before.is_some_and(|it| it.has_arrived && it.goal == goal);
        // Nobody needs to be told the same again, but it counts for another day.
        self.from_above = Some(FromAbove {
            goal,
            reason,
            written_at: now,
            arrives_at: if is_the_same { now } else { now + takes },
            has_arrived: is_the_same,
        });
    }

    /// The Corps General is judged by what came of an objective.
    pub(crate) fn judges(&mut self, corps: &str, standing: i32) {
        let it = self.known(corps);
        it.regard = it.regard.is_judged(standing);
    }

    /// Someone else leads this army, and every Corps General hears of it.
    pub(crate) fn army_gets_someone_else(&mut self, army: &str, sectors: &mut [&mut Sector]) {
        someone_else_leads(army, sectors);
        for it in self.generals.values_mut() {
            it.regard.hears_of_a_punishment(Punishment::Removal, false);
        }
    }

    fn is_judged(&mut self, standing: i32, sectors: &mut [&mut Sector]) {
        let army = self.army.clone().expect("the player commands one");
        let (career, is_removed) = self.career().after(standing);
        self.careers.insert(army.clone(), career);
        if is_removed {
            someone_else_leads(&army, sectors);
            // Nobody holds against the new one what the old one has done.
            for it in self.generals.values_mut() {
                it.regard = Regard::new(START, 0);
            }
            self.news.push(Alert::LostTheArmy);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::Index;

    use super::*;
    use crate::day::{DAY, HOUR};
    use crate::expected::unexpected;
    use crate::relations::{COMMANDER_REMOVED_BELOW, MOST};
    use crate::terrain::Point;

    const MINUTE: u64 = crate::whole_front::MEETS_EVERY;

    /// A front on which nobody moves, with the General of the Army and everyone below them.
    struct Headquarters {
        sectors: Vec<Sector>,
        corps: Desk,
        desk: ArmyDesk,
        high_command: HighCommand,
        now: u64,
    }

    impl Headquarters {
        fn without_the_player(seed: u64) -> Self {
            let lands = Land::on_the_first_day();
            Self {
                sectors: Sector::on_the_whole_border(seed),
                corps: Desk::new(seed),
                desk: ArmyDesk::new(seed),
                high_command: HighCommand::new(lands.len(), seed),
                now: 0,
            }
        }

        fn new(seed: u64) -> Self {
            let mut new = Self::without_the_player(seed);
            new.is_led(true);
            new
        }

        fn is_led(&mut self, by_the_player: bool) {
            let army = self.sectors[0].roll.army().unwrap().leads.clone();
            let mut sectors: Vec<_> = self.sectors.iter_mut().collect();
            let army = by_the_player.then_some(army);
            let high_command = &mut self.high_command;
            self.desk
                .is_led(army, &mut sectors, high_command, &self.corps);
        }

        fn rolls(&self) -> Vec<&Roll> {
            self.sectors.iter().map(|it| &it.roll).collect()
        }

        fn writes(&mut self, command: ArmyCommand) {
            let rolls: Vec<&Roll> = self.sectors.iter().map(|it| &it.roll).collect();
            self.desk.command(command, &rolls, self.now);
        }

        fn every_corps(&self) -> Vec<String> {
            let all = self.desk.corps(self.rolls().into_iter());
            all.into_iter().map(str::to_owned).collect()
        }

        fn some(&self, which: Index) -> String {
            which.get(&self.every_corps()).clone()
        }

        fn corps_of(&self, division: usize) -> Option<&str> {
            let corps = self.sectors[division].roll.corps();
            corps.map(|it| it.leads.as_str())
        }

        fn divisions(&self, corps: &str) -> Vec<usize> {
            let all = 0..self.sectors.len();
            all.filter(|it| self.corps_of(*it) == Some(corps)).collect()
        }

        /// The Sectors meet once more.
        fn meets(&mut self, plans: Option<&[(Goal, Reason)]>) -> Vec<Alert> {
            self.now += MINUTE;
            for sector in &mut self.sectors {
                sector.steps = self.now;
            }
            let mut sectors: Vec<_> = self.sectors.iter_mut().collect();
            let high_command = &mut self.high_command;
            self.desk
                .goes_on(self.now, &mut sectors, high_command, &self.corps, plans);
            self.desk.takes_news()
        }

        fn passes(&mut self, hours: u64) -> Vec<Alert> {
            let until = self.now + hours * HOUR;
            let mut alerts = Vec::new();
            while self.now < until {
                alerts.extend(self.meets(None));
            }
            alerts
        }

        fn known(&mut self, corps: &str) -> &mut CorpsGeneral {
            self.desk.known(corps)
        }

        fn arrived(&self, corps: &str) -> Vec<CorpsReport> {
            self.desk.reports(corps).cloned().collect()
        }

        /// What the division does because the army wants it.
        fn does(&self, division: usize) -> Vec<Goal> {
            let all = self.sectors[division].directives.iter();
            let all = all.filter(|it| it.reason == Reason::ArmyWantsIt);
            all.map(|it| it.goal).collect()
        }

        /// There are this many Soviets at the division for each of its men, in tenths.
        fn meets_enemies(&mut self, division: usize, tenths: usize) {
            let sector = &mut self.sectors[division];
            let wanted = everyone(sector) * tenths / 10;
            sector.army.men_behind = wanted;
            sector.army.groups.iter_mut().for_each(|it| it.men = 0);
        }

        fn everyone_meets(&mut self, tenths: usize) {
            (0..self.sectors.len()).for_each(|it| self.meets_enemies(it, tenths));
        }

        fn is_held_by(&mut self, side: Side) {
            let all = self.sectors.iter_mut();
            all.for_each(|it| it.holders.are_known_from(|_| side));
        }

        /// Somewhere on the ground of the army.
        fn any_place(&self, (sector, point): (Index, Index)) -> Place {
            let its = self
                .sectors
                .iter()
                .filter(|it| it.roll.army_general().is_some());
            let its: Vec<&Sector> = its.collect();
            point.get(&sector.get(&its).land.points).place
        }
    }

    fn a_regard() -> impl Strategy<Value = Regard> {
        (0..=MOST, 0..=MOST, 0..=MOST).prop_map(|(standing, trust, fear)| Regard {
            standing,
            trust,
            fear,
        })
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

    /// A line to hold, or a place to take.
    fn an_order() -> impl Strategy<Value = (Line, Option<(Index, Index)>)> {
        (a_line(), prop::option::of(any::<(Index, Index)>()))
    }

    /// A division, and a corps or the reserve.
    fn a_gift() -> impl Strategy<Value = (Index, Option<Index>)> {
        (any::<Index>(), prop::option::of(any::<Index>()))
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// The player hears from every corps of the army at once, and gives Orders only to the army's reserve.
        /// Whoever leaves the army leaves nothing behind.
        #[test]
        fn an_army_has_its_corps(seed: u64, hours in 0..9_u64) {
            let mut it = Headquarters::new(seed);
            for corps in it.every_corps() {
                prop_assert_eq!(it.arrived(&corps).len(), 1);
            }
            it.passes(hours);
            for division in 0..it.sectors.len() {
                let sector = &it.sectors[division];
                let is_its = sector.roll.army().unwrap().leads == it.desk.army().unwrap();
                prop_assert_eq!(it.desk.commands(&sector.roll), is_its);
                prop_assert_eq!(sector.is_under_the_player, is_its && it.corps_of(division).is_none());
            }
            it.is_led(false);
            prop_assert!(it.sectors.iter().all(|it| !it.is_under_the_player));
            prop_assert!(it.high_command.players_army.is_none() && it.every_corps().is_empty());
        }

        /// What a Corps General says about an Order arrives, and the divisions of the corps do it only if they
        /// obey. No other division does.
        #[test]
        fn a_corps_does_what_its_general_decides(
            seed: u64, which: Index, (line, place) in an_order(), regard in a_regard(), tenths in 0..60_usize,
        ) {
            let mut it = Headquarters::new(seed);
            it.everyone_meets(tenths);
            let corps = it.some(which);
            it.known(&corps).regard = regard;
            let place = place.map(|place| it.any_place(place));
            let order = place.map_or(ArmyOrder::Hold(line), ArmyOrder::Attack);
            it.writes(ArmyCommand::Order(corps.clone(), order));
            it.passes(1);
            let response = it.known(&corps).told.unwrap().response.expect("the Order has arrived");
            let does_it = |it: &Headquarters| -> Vec<(usize, Goal)> {
                let all = 0..it.sectors.len();
                all.flat_map(|division| it.does(division).into_iter().map(move |goal| (division, goal))).collect()
            };
            prop_assert!(response == Response::Obeys || does_it(&it).is_empty());
            let before = it.now;
            while does_it(&it).is_empty() && it.now < before + 12 * HOUR {
                it.meets(None);
            }
            prop_assert!(response != Response::PutsOff || it.now >= before + 4 * HOUR);
            let done = does_it(&it);
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            let is_ours = place.is_some_and(|place| crate::corps::is_finnish(place, &sectors));
            if matches!(response, Response::Refuses | Response::Pretends) || is_ours {
                prop_assert!(done.is_empty());
            } else if let Some(place) = place {
                prop_assert_eq!(done.len(), 1, "one division is sent");
                prop_assert!(it.divisions(&corps).contains(&done[0].0) && done[0].1 == Goal::Attack(place));
            } else {
                let holds = |division: usize| Goal::Hold(it.sectors[division].land.or_ahead(line).line());
                let all: Vec<_> = it.divisions(&corps).into_iter().map(|it| (it, holds(it))).collect();
                prop_assert_eq!(done, all);
            }
            it.passes(1);
            let word = match response {
                Response::Obeys | Response::Pretends => Word::Obeys,
                Response::PutsOff => Word::PutsOff,
                Response::Refuses => Word::Refuses,
            };
            prop_assert!(it.arrived(&corps).iter().any(|it| it.word == word));
            prop_assert!(it.known(&corps).has_offended || response != Response::Refuses);
            for sector in &it.sectors {
                prop_assert_eq!(unexpected(&sector.trace).count(), 0);
            }
        }

        /// To go ahead takes more courage than to stay, and more enemies at the place make an attack worse.
        #[test]
        fn what_is_asked_decides_who_resists(seed: u64, which: Index) {
            let mut it = Headquarters::new(seed);
            let corps = it.some(which);
            let obeys = |it: &mut Headquarters, who: Temperament, order: ArmyOrder| {
                let known = it.known(&corps);
                (known.temperament, known.regard) = (who, Regard::new(START, 0));
                let sectors: Vec<_> = it.sectors.iter_mut().collect();
                let answers = (0..300).map(|_| it.desk.is_answered(&corps, order, 0.0, &sectors));
                answers.filter(|it| *it == Response::Obeys).count()
            };
            let (steady, stubborn) = (Temperament::Steady, Temperament::Stubborn);
            let [ahead, stays, back] = [Line::Ahead(0), Line::Main, Line::Rear].map(ArmyOrder::Hold);
            it.everyone_meets(0);
            prop_assert!(obeys(&mut it, stubborn, back) < obeys(&mut it, stubborn, stays));
            it.everyone_meets(30);
            prop_assert!(obeys(&mut it, steady, ahead) < obeys(&mut it, steady, stays));
            let outside = (0..it.sectors.len()).find(|division| it.corps_of(*division) != Some(&corps)).unwrap();
            let attack = ArmyOrder::Attack(it.sectors[outside].land.points[0].place);
            it.meets_enemies(outside, 0);
            let easy = obeys(&mut it, steady, attack);
            it.meets_enemies(outside, 200);
            prop_assert!(obeys(&mut it, steady, attack) < easy);
        }

        /// A corps goes on with its last Order every evening, and nobody else hears of it. Someone manual does
        /// that and nothing else.
        #[test]
        fn a_corps_goes_on_with_its_order(
            seed: u64, which: Index, line in a_line(), is_manual: bool, evenings in 1..3_u64,
        ) {
            let mut it = Headquarters::new(seed);
            it.everyone_meets(3);
            let corps = it.some(which);
            if is_manual {
                let first = it.divisions(&corps)[0];
                let mut automation = crate::Automation::default();
                automation.choose(crate::Whom::One(it.sectors[first].roll.chain_above()), false);
                for (number, sector) in it.sectors.iter_mut().enumerate() {
                    sector.is_automated_as(&automation, number);
                }
            }
            let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
            it.high_command.takes_up(&corps, Goal::Hold(line), &mut sectors);
            for evening in 0..evenings {
                it.high_command.goes_on(evening * DAY + 21 * HOUR, &mut sectors);
            }
            for division in 0..it.sectors.len() {
                let sector = &it.sectors[division];
                let goals: Vec<_> = sector.directives.iter().map(|it| (it.goal, it.reason)).collect();
                match it.corps_of(division) {
                    Some(its) if its == corps => {
                        let asked = (Goal::Hold(sector.land.or_ahead(line).line()), Reason::ArmyWantsIt);
                        prop_assert_eq!(goals.len() as u64, 1 + evenings);
                        prop_assert!(goals.iter().all(|it| *it == asked), "{:?}", goals);
                    }
                    Some(_) => {
                        prop_assert_eq!(goals.len() as u64, evenings);
                        prop_assert!(goals.iter().all(|it| it.1 != Reason::ArmyWantsIt));
                    }
                    None => prop_assert!(goals.is_empty(), "the reserve waits for the player"),
                }
            }
        }

        /// The division that has the least against it takes the place. It goes on until the Finns have it.
        #[test]
        fn a_place_is_taken_by_whoever_can_best(seed: u64, which: Index, at in any::<(Index, Index)>()) {
            let mut it = Headquarters::new(seed);
            it.is_held_by(Side::Soviets);
            it.everyone_meets(5);
            let (corps, place) = (it.some(which), it.any_place(at));
            let sent = |it: &mut Headquarters| {
                let before: Vec<usize> = (0..it.sectors.len()).map(|division| it.does(division).len()).collect();
                let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
                it.high_command.takes_up(&corps, Goal::Attack(place), &mut sectors);
                (0..before.len()).filter(|division| it.does(*division).len() > before[*division]).collect::<Vec<_>>()
            };
            let first = sent(&mut it);
            prop_assert_eq!(first.len(), 1);
            let its = it.divisions(&corps);
            prop_assert!(its.contains(&first[0]));
            it.meets_enemies(first[0], 100_000);
            let second = sent(&mut it);
            prop_assert_eq!(second == first, its.len() == 1);
            it.is_held_by(Side::Finns);
            prop_assert!(sent(&mut it).is_empty());
        }

        /// However the player splits the divisions, each is in one place, and every corps keeps one.
        #[test]
        fn no_corps_is_ever_empty(seed: u64, gifts in prop::collection::vec((a_gift(), 0..2_u64), 1..12)) {
            let mut it = Headquarters::new(seed);
            let all = it.every_corps();
            for ((division, to), waits) in gifts {
                let division = division.index(it.sectors.len());
                let to = to.map(|to| to.get(&all).clone());
                let before = it.corps_of(division).map(str::to_owned);
                let can = it.desk.can_give(division, to.as_deref(), &it.rolls());
                let is_leaving = it.desk.transfers().iter().any(|it| it.division == division);
                prop_assert!(!can || is_leaving || before != to, "nobody goes where they are");
                it.writes(ArmyCommand::Give(division, to.clone()));
                it.meets(None);
                it.passes(waits);
                prop_assert_eq!(it.every_corps(), all.clone());
                if can && waits > 0 {
                    prop_assert_eq!(it.corps_of(division), to.as_deref());
                    prop_assert_eq!(it.sectors[division].is_under_the_player, to.is_none());
                    let has_to_ask_the_player = it.sectors[division].has_its_aircraft_from_the_player();
                    prop_assert!(!has_to_ask_the_player, "an army has no desk for aircraft");
                    if let Some(to) = &to {
                        let others = it.divisions(to);
                        let names = others.iter().map(|other| &it.sectors[*other].roll.corps().unwrap().name);
                        prop_assert_eq!(names.collect::<BTreeSet<_>>().len(), 1, "they have the same general");
                    }
                }
                if !can && !is_leaving {
                    prop_assert_eq!(it.corps_of(division), before.as_deref());
                }
            }
            for sector in &it.sectors {
                prop_assert_eq!(unexpected(&sector.trace).count(), 0);
            }
        }

        /// Whatever a division was told before, it stays in its line once it is in the reserve. In another corps its
        /// old Orders still count.
        #[test]
        fn a_division_in_the_reserve_forgets_its_orders(
            seed: u64, (division, to) in a_gift(), takes in 0..3 * HOUR, hours in 1..4_u64,
            place in prop::option::of((0..200_000_i32, 0..200_000_i32)), line in any::<Index>(),
        ) {
            let mut it = Headquarters::new(seed);
            let division = division.index(it.sectors.len());
            let to = to.map(|to| to.get(&it.every_corps()).clone());
            prop_assume!(it.desk.can_give(division, to.as_deref(), &it.rolls()));
            let sector = &mut it.sectors[division];
            let (holds, lines) = (sector.land.line(), sector.land.lines());
            let asked = match place {
                Some((east, north)) => Goal::Attack(Place { east, north }),
                None => Goal::Hold(line.get(&lines).line()),
            };
            sector.is_directed(0, (asked, Reason::StandFast), takes);
            it.writes(ArmyCommand::Give(division, to.clone()));
            it.passes(hours);
            let sector = &mut it.sectors[division];
            sector.directives_arrive();
            let is_here = takes <= sector.steps();
            let told = if to.is_none() { Some(Goal::Hold(holds)) } else { is_here.then_some(asked) };
            prop_assert_eq!(sector.goal(), told);
            sector.steps += takes;
            sector.directives_arrive();
            prop_assert_eq!(sector.goal(), Some(if to.is_none() { Goal::Hold(holds) } else { asked }));
            prop_assert_eq!(unexpected(&sector.trace).count(), 0);
        }

        /// A Report counts everyone in the corps, and everything that its divisions have lost or taken.
        #[test]
        fn a_report_is_about_the_whole_corps(
            seed: u64, which: Index, tenths in 0..30_usize, holder in prop::option::of(prop::sample::select(vec![Side::Finns, Side::Soviets])),
        ) {
            let mut it = Headquarters::without_the_player(seed);
            it.everyone_meets(tenths);
            if let Some(side) = holder {
                it.is_held_by(side);
            }
            it.is_led(true);
            let corps = it.some(which);
            let report = it.arrived(&corps).remove(0);
            let sectors: Vec<&Sector> = it.divisions(&corps).into_iter().map(|division| &it.sectors[division]).collect();
            prop_assert_eq!(report.men + report.losses_today, sectors.iter().map(|it| everyone(it)).sum::<usize>());
            let enemies = sectors.iter().map(|it| it.army.standing()).sum::<usize>() as f32;
            // Both generals can be careful or stubborn, and the lower one can't count.
            let (least, most) = (enemies * 0.55 * 0.7 * 0.7, enemies * 1.45 * 1.4 * 1.4);
            prop_assert!((least - 9.0..=most + 9.0).contains(&(report.enemies as f32)));
            for point in sectors.iter().flat_map(|it| &it.land.points) {
                let has_changed = holder.is_some_and(|it| it != point.belongs_to);
                let (lost, taken) = (report.lost.contains(&point.place), report.taken.contains(&point.place));
                let is_ours = point.belongs_to == Side::Finns;
                prop_assert_eq!((lost, taken), (has_changed && is_ours, has_changed && !is_ours));
            }
            let furthest = |of: fn(f32, f32) -> f32, start: f32| {
                let men = sectors.iter().flat_map(|it| it.companies_at());
                men.map(|at| at.east).fold(start, of)
            };
            let at = Point::from(report.at.unwrap());
            prop_assert!((furthest(f32::min, f32::MAX) - 1.0..=furthest(f32::max, 0.0) + 1.0).contains(&at.east));
        }

        /// A division that hides or makes up enemies changes what the whole corps writes.
        #[test]
        fn a_wrong_report_of_one_division_goes_on_to_the_army(seed: u64, which: Index, one: Index, off in 11..30_u8) {
            let mut it = Headquarters::new(seed);
            it.everyone_meets(10);
            let corps = it.some(which);
            let divisions = it.divisions(&corps);
            let wrong = one.index(divisions.len());
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            let mut writes_of = |by: f32| {
                let mut number = 0;
                it.desk.as_its_divisions_write(&divisions, &sectors, &it.corps, |_, _| {
                    number += 1;
                    if number == wrong + 1 { by } else { 1.0 }
                }).enemies
            };
            prop_assert!(writes_of(f32::from(off) / 10.0) > writes_of(1.0));
            prop_assert!(writes_of(10.0 / f32::from(off)) < writes_of(1.0));
        }

        /// Reports come from every corps all day long, and nobody sees one before it is there.
        #[test]
        fn every_corps_writes_every_six_hours(seed: u64, hours in 7..80_u64) {
            let mut it = Headquarters::new(seed);
            it.passes(hours);
            for corps in it.every_corps() {
                let reports = it.arrived(&corps);
                prop_assert!(reports.len() > 1 && reports.len() <= KEEPS);
                prop_assert!(reports.iter().all(|report| report.arrives_at <= it.now));
                let newest = reports.iter().map(|it| it.written_at).max().unwrap();
                prop_assert!(it.now - newest < WRITES_EVERY + HOUR);
            }
        }

        /// Trouble is written of within the hour, and the player hears of it once.
        #[test]
        fn trouble_is_news_once(seed: u64, which: Index) {
            let mut it = Headquarters::without_the_player(seed);
            it.everyone_meets(0);
            it.is_led(true);
            prop_assert!(!it.passes(7).contains(&Alert::CorpsInTrouble));
            let corps = it.some(which);
            for division in it.divisions(&corps) {
                it.meets_enemies(division, 80);
            }
            let soon = it.passes(2);
            let all = soon.into_iter().chain(it.passes(12));
            prop_assert_eq!(all.filter(|it| *it == Alert::CorpsInTrouble).count(), 1);
            prop_assert_eq!(it.arrived(&corps).last().unwrap().word, Word::NeedsHelp);
        }

        /// Whoever lies is found out within two days, and it counts against them in the evening.
        #[test]
        fn lies_come_out(seed: u64, which: Index) {
            let mut it = Headquarters::new(seed);
            it.everyone_meets(0);
            let corps = it.some(which);
            let now = it.now;
            it.desk.has_lied(&corps, now);
            it.passes(23);
            prop_assert!(!it.known(&corps).has_offended);
            it.passes(26);
            prop_assert!(it.known(&corps).has_offended);
            prop_assert!(it.arrived(&corps).iter().any(|it| it.word == Word::HasLied));
            let before = it.known(&corps).regard.standing;
            let plans = vec![(Goal::Hold(Line::Main), Reason::StandFast); it.sectors.len()];
            it.meets(Some(&plans));
            prop_assert!(it.known(&corps).regard.standing < before);
            for other in it.every_corps().into_iter().filter(|it| *it != corps) {
                prop_assert!(it.known(&other).regard.standing > it.known(&corps).regard.standing);
            }
        }

        /// The one who is removed is gone at once. The others fear the player more, and trust them less if it
        /// was for nothing.
        #[test]
        fn a_removal_is_heard_by_everyone(seed: u64, which: Index, is_guilty: bool, times in 1..4_usize) {
            let mut it = Headquarters::new(seed);
            let corps = it.some(which);
            let mut names = vec![it.known(&corps).name.clone()];
            for _ in 0..times {
                it.known(&corps).has_offended = is_guilty;
                let before = it.desk.generals.clone();
                it.writes(ArmyCommand::Remove(corps.clone()));
                it.meets(None);
                let new = it.known(&corps).clone();
                prop_assert!(!names.contains(&new.name) && !new.has_offended);
                let its = it.divisions(&corps).into_iter();
                let mut its = its.map(|division| &it.sectors[division].roll.corps().unwrap().name);
                prop_assert!(its.all(|name| *name == new.name));
                names.push(new.name);
                for (other, now) in it.desk.generals.iter().filter(|(other, _)| **other != corps) {
                    prop_assert_eq!(&now.name, &before[other].name);
                    prop_assert!(now.regard.fear > before[other].regard.fear || now.regard.fear == MOST);
                    prop_assert_eq!(now.regard.trust < before[other].regard.trust, !is_guilty);
                }
            }
            it.passes(1);
            prop_assert!(it.arrived(&corps).iter().any(|it| it.word == Word::TakesOver));
        }

        /// The Supreme Commander judges the army by an Order that it has had time for, and removes its general
        /// once their Standing is too low.
        #[test]
        fn the_supreme_commander_judges_what_they_have_ordered(
            seed: u64, wanted in a_line(), breached in 0..=6_usize, given in 1..30_u64, standing in COMMANDER_REMOVED_BELOW..=MOST,
        ) {
            let mut it = Headquarters::new(seed);
            let army = it.desk.army().unwrap().to_owned();
            it.desk.careers.insert(army.clone(), Career { standing, ..Career::default() });
            it.everyone_meets(30);
            for sector in &mut it.sectors[..breached] {
                sector.holders.are_known_from(|_| Side::Soviets);
            }
            // The divisions of this army come first. The others have no say in it.
            let is_its = |it: &&Sector| it.roll.army().unwrap().leads == army;
            let its = it.sectors.iter().filter(is_its).count();
            let holds = 2 * breached < its;
            let plans = vec![(Goal::Hold(wanted), Reason::StandFast); it.sectors.len()];
            it.meets(Some(&plans));
            prop_assert!(it.desk.from_above().is_none() && it.desk.judged().is_none());
            it.passes(given);
            let order = *it.desk.from_above().expect("it has arrived");
            prop_assert_eq!(order.goal, Goal::Hold(wanted));
            let name = it.sectors[0].roll.army().unwrap().name.clone();
            let alerts = it.meets(Some(&plans));
            let has_had_time = it.now >= order.arrives_at + HAS_TIME_FOR_IT;
            prop_assert_eq!(it.desk.judged().is_some(), has_had_time);
            let furthest_back = it.sectors[..its].iter().map(|it| it.land.line()).max().unwrap();
            let judged = it.desk.judged().map_or(0, |it| it.standing);
            prop_assert_eq!(judged > 0, has_had_time && holds && furthest_back <= wanted);
            let is_removed = standing + judged < COMMANDER_REMOVED_BELOW;
            prop_assert_eq!(alerts.contains(&Alert::LostTheArmy), is_removed);
            prop_assert!(it.sectors[..its].iter().all(|it| (it.roll.army().unwrap().name != name) == is_removed));
            let supreme = &Roll::supreme_commander().name;
            prop_assert!(it.sectors[its..].iter().all(|it| it.roll.army().unwrap().name == *supreme));
            prop_assert_eq!(it.desk.standing(), if is_removed { 0 } else { (standing + judged).min(MOST) });
        }

        /// The main effort is with one corps at a time, and its divisions are the only ones that count as it.
        #[test]
        fn the_main_effort_is_with_one_corps(seed: u64, choices in prop::collection::vec(prop::option::of(any::<Index>()), 1..5)) {
            let mut it = Headquarters::new(seed);
            for choice in choices {
                let corps = choice.map(|which| it.some(which));
                it.writes(ArmyCommand::MainEffort(corps.clone()));
                it.meets(None);
                it.writes(ArmyCommand::MainEffort(Some("no corps".into())));
                prop_assert_eq!(it.desk.main_effort(), corps.as_deref());
                it.meets(None);
                prop_assert_eq!(it.desk.main_effort(), corps.as_deref());
                let army = it.high_command.players_army.as_ref().unwrap();
                for division in 0..it.sectors.len() {
                    let is_main = corps.is_some() && it.corps_of(division) == corps.as_deref();
                    prop_assert_eq!(army.is_the_main_effort(&it.sectors[division].roll), is_main);
                }
            }
        }
    }
}
