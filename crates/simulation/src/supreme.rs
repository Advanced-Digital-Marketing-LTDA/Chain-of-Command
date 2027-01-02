//! The player as the Supreme Commander. They mark what the corps go after, and decide how the new men, the Supply
//! and the aircraft are split between the parts of the border. They know only what the Corps Generals write.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::army_desk::ArmyDesk;
use crate::corps::{Desk, PUTS_OFF_FOR, is_finnish};
use crate::day::DAY;
use crate::high_command::HighCommand;
use crate::sector::Sector;
use crate::{
    Aircraft, Alert, ArmyOrder, CorpsReport, Goal, Land, Line, Place, Relations, Response, Roll,
    SeededRandom, Word,
};

/// So much more a Corps General has against an objective that gives them one day. With more days it gets less.
const HURRY: f32 = 0.5;
/// How long an objective that is over stays on the desk.
const KEPT_FOR: u64 = 3 * DAY;

/// A part of the border that has its own share of what comes for the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Frontier {
    Isthmus,
    LadogaKarelia,
    North,
}

impl Frontier {
    pub const ALL: [Self; 3] = [Self::Isthmus, Self::LadogaKarelia, Self::North];

    pub fn of(land: Land) -> Self {
        match land.ground.region {
            None | Some(0) => Self::Isthmus,
            Some(1) => Self::LadogaKarelia,
            Some(_) => Self::North,
        }
    }
}

/// How much a part of the border gets, next to what it would get.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Share {
    Nothing,
    Less,
    #[default]
    Usual,
    More,
}

impl Share {
    pub const ALL: [Self; 4] = [Self::Nothing, Self::Less, Self::Usual, Self::More];

    pub(crate) fn weighs(self) -> usize {
        match self {
            Self::Nothing => 0,
            Self::Less => 1,
            Self::Usual => 2,
            Self::More => 4,
        }
    }
}

/// The share of each part of the border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shares([Share; Frontier::ALL.len()]);

impl Shares {
    pub fn of(&self, part: Frontier) -> Share {
        self.0[part as usize]
    }

    /// Someone always gets something.
    fn change(&mut self, part: Frontier, share: Share) {
        let before = *self;
        self.0[part as usize] = share;
        if self.0.iter().all(|it| *it == Share::Nothing) {
            *self = before;
        }
    }
}

/// What the corps go after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aim {
    /// All of their divisions hold this line, and go back there if they are ahead of it.
    Hold(Line),
    /// They take this place as soon as they can.
    Attack(Place),
    /// They attack this place from the first day on, and have it at the end of the last one. Days are counted from
    /// 0, the first of the War.
    Capture { place: Place, from: u32, until: u32 },
}

impl Aim {
    pub fn place(self) -> Option<Place> {
        match self {
            Self::Hold(_) => None,
            Self::Attack(place) | Self::Capture { place, .. } => Some(place),
        }
    }

    fn goal(self) -> Goal {
        match self {
            Self::Hold(line) => Goal::Hold(line),
            Self::Attack(place) | Self::Capture { place, .. } => Goal::Attack(place),
        }
    }

    fn order(self) -> ArmyOrder {
        match self {
            Self::Hold(line) => ArmyOrder::Hold(line),
            Self::Attack(place) | Self::Capture { place, .. } => ArmyOrder::Attack(place),
        }
    }

    fn begins_at(self) -> u64 {
        match self {
            Self::Capture { from, .. } => u64::from(from) * DAY,
            _ => 0,
        }
    }

    fn ends_at(self) -> Option<u64> {
        match self {
            Self::Capture { until, .. } => Some((u64::from(until) + 1) * DAY),
            _ => None,
        }
    }

    /// How much there is against the days that it gives.
    fn hurries(self) -> f32 {
        match self {
            Self::Capture { from, until, .. } => HURRY / (until - from + 1) as f32,
            _ => 0.0,
        }
    }
}

/// Everything that the Supreme Commander can do. Each corps goes by its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupremeCommand {
    /// These corps go after this from now on.
    Mark(Aim, BTreeSet<String>),
    /// The objective with this number is this one now, for these corps.
    Change(u32, Aim, BTreeSet<String>),
    CallOff(u32),
    /// How much of the new men this part of the border gets.
    ShareMen(Frontier, Share),
    /// The same for everything that the trains bring.
    ShareSupply(Frontier, Share),
    SendAircraft(Sent),
    /// Takes the corps or the army away from its general.
    Remove(String),
}

/// So many aircraft that go from one corps to another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sent {
    pub from: String,
    pub to: String,
    pub aircraft: Aircraft,
    pub many: usize,
}

/// An Order about an objective that isn't done with yet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Written {
    /// Nothing calls the objective off.
    aim: Option<Aim>,
    /// Nothing until the Staff has taken it up, within a minute.
    arrives_at: Option<u64>,
    response: Option<Response>,
    /// When whoever puts it off begins.
    begins_at: Option<u64>,
}

impl Written {
    fn new(aim: Option<Aim>) -> Self {
        Self {
            aim,
            arrives_at: None,
            response: None,
            begins_at: None,
        }
    }
}

/// How one corps stands to an objective.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Charged {
    written: Option<Written>,
    /// Since when one of its divisions has had the Order to attack the place, or nobody
    /// has been free for it or needed.
    attacks_since: Option<u64>,
    /// Whether it attacked from the first day on, and whether the place was taken by the end of the last one.
    pub judged: Option<(bool, bool)>,
}

/// Something that the Supreme Commander has marked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub id: u32,
    pub aim: Aim,
    pub written_at: u64,
    pub is_called_off: bool,
    corps: BTreeMap<String, Charged>,
    over_since: Option<u64>,
}

impl Objective {
    /// Every corps that goes after it, by its name.
    pub fn corps(&self) -> impl Iterator<Item = (&str, &Charged)> {
        self.corps.iter().map(|(name, it)| (name.as_str(), it))
    }

    /// Everyone who had it before gets another Order, and so does everyone who goes after it from now on.
    fn is_written(&mut self, aim: Aim, to: &BTreeSet<String>, now: u64) {
        (self.aim, self.written_at, self.over_since) = (aim, now, None);
        for name in to {
            self.corps.entry(name.clone()).or_default();
        }
        for (name, it) in &mut self.corps {
            *it = Charged {
                written: Some(Written::new(to.contains(name).then_some(aim))),
                ..Charged::default()
            };
        }
    }
}

/// Everything on the desk of the Supreme Commander. It is empty until the player is the Supreme Commander for the
/// first time. What they have decided goes on when they are someone else.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupremeDesk {
    random: SeededRandom,
    /// What the Corps Generals write, and how they and the Supreme Commander think of each other.
    staff: ArmyDesk,
    has_begun: bool,
    objectives: Vec<Objective>,
    next_id: u32,
    men: Shares,
    supply: Shares,
    aircraft: Vec<Sent>,
    removals: BTreeSet<String>,
}

impl SupremeDesk {
    pub(crate) fn new(army_desk: &ArmyDesk, seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        Self {
            staff: army_desk.of_the_supreme_commander(random.next_u64()),
            random,
            has_begun: false,
            objectives: Vec::new(),
            next_id: 1,
            men: Shares::default(),
            supply: Shares::default(),
            aircraft: Vec::new(),
            removals: BTreeSet::new(),
        }
    }

    /// What the Corps Generals have written, and what they think.
    pub fn staff(&self) -> &ArmyDesk {
        &self.staff
    }

    pub fn objectives(&self) -> &[Objective] {
        &self.objectives
    }

    pub fn men(&self) -> &Shares {
        &self.men
    }

    pub fn supply(&self) -> &Shares {
        &self.supply
    }

    /// The last Report of this corps about this objective that has arrived since it was written.
    pub fn answer<'a>(&'a self, objective: &Objective, corps: &'a str) -> Option<&'a CorpsReport> {
        let all = self.staff.reports(corps);
        let mut its = all.filter(|it| it.objective == Some(objective.id));
        its.rfind(|it| it.written_at >= objective.written_at)
    }

    /// Every corps that can go after this place: those with a division on the same ground. Nobody can get from one
    /// ground to another.
    pub fn can_go_to<'a>(
        place: Place,
        front: impl Iterator<Item = (&'a Roll, &'a Land)> + Clone,
    ) -> BTreeSet<&'a str> {
        let has_it = |land: &Land| land.points.iter().any(|it| it.place == place);
        let regions = front.clone().filter(|(_, land)| has_it(land));
        let regions: Vec<Option<usize>> = regions.map(|(_, land)| land.ground.region).collect();
        let there = front.filter(|(_, land)| regions.contains(&land.ground.region));
        let corps = there.filter_map(|(roll, _)| roll.corps());
        corps.map(|it| it.leads.as_str()).collect()
    }

    pub(crate) fn takes_news(&mut self) -> Vec<Alert> {
        self.staff.takes_news()
    }

    pub(crate) fn takes_aircraft(&mut self) -> Vec<Sent> {
        std::mem::take(&mut self.aircraft)
    }

    /// The player is the Supreme Commander from now on.
    pub(crate) fn begins(&mut self, sectors: &mut [&mut Sector], desk: &Desk) {
        if !self.has_begun {
            self.has_begun = true;
            self.staff.hears_from_everyone(sectors, desk);
        }
        // Nobody tells them now what came up while they were someone else.
        self.staff.takes_news();
    }

    /// The player writes something. The Staff takes it up within a minute.
    pub(crate) fn command(
        &mut self,
        command: SupremeCommand,
        rolls: &[Roll],
        lands: &[Land],
        now: u64,
    ) {
        let front = || rolls.iter().zip(lands);
        let can = |aim: Aim, corps: &BTreeSet<String>| {
            let all: BTreeSet<&str> = match aim.place() {
                Some(place) => Self::can_go_to(place, front()),
                None => self.staff.corps(rolls.iter()),
            };
            let has_time = match aim {
                Aim::Capture { from, until, .. } => from <= until && aim.ends_at() > Some(now),
                _ => true,
            };
            has_time && !corps.is_empty() && corps.iter().all(|it| all.contains(it.as_str()))
        };
        match command {
            SupremeCommand::Mark(aim, corps) if can(aim, &corps) => {
                let mut new = Objective {
                    id: self.next_id,
                    aim,
                    written_at: now,
                    is_called_off: false,
                    corps: BTreeMap::new(),
                    over_since: None,
                };
                new.is_written(aim, &corps, now);
                self.objectives.push(new);
                self.next_id += 1;
            }
            SupremeCommand::Change(id, aim, corps) if can(aim, &corps) => {
                let mut all = self.objectives.iter_mut();
                if let Some(it) = all.find(|it| it.id == id && !it.is_called_off) {
                    it.is_written(aim, &corps, now);
                }
            }
            SupremeCommand::CallOff(id) => {
                let mut all = self.objectives.iter_mut();
                if let Some(it) = all.find(|it| it.id == id && !it.is_called_off) {
                    it.is_called_off = true;
                    it.is_written(it.aim, &BTreeSet::new(), now);
                }
            }
            SupremeCommand::ShareMen(part, share) => self.men.change(part, share),
            SupremeCommand::ShareSupply(part, share) => self.supply.change(part, share),
            SupremeCommand::SendAircraft(sent) => self.aircraft.push(sent),
            SupremeCommand::Remove(leads) => {
                let armies = rolls.iter().filter_map(Roll::army_general);
                let corps = rolls.iter().filter_map(Roll::corps);
                if armies.chain(corps).any(|it| it.leads == leads) {
                    self.removals.insert(leads);
                }
            }
            SupremeCommand::Mark(..) | SupremeCommand::Change(..) => {}
        }
    }

    /// Everything that has come up on the desk since the Sectors last met. In the evening, the `day` is over.
    pub(crate) fn goes_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
        high_command: &mut HighCommand,
        (desk, army_desk): (&Desk, &ArmyDesk),
        is_evening: bool,
    ) {
        if !self.has_begun {
            return;
        }
        let mut new = self.staff.generals_take_over(sectors, desk, now);
        for leads in std::mem::take(&mut self.removals) {
            if self.staff.every_corps(sectors).contains(&leads) {
                self.staff.is_removed(&leads, sectors, desk, now);
                new.push(leads);
            } else {
                self.staff.army_gets_someone_else(&leads, sectors);
            }
        }
        for corps in new {
            self.successor_hears_of_it(&corps);
        }
        high_command.from_the_top.men = self.men;
        high_command.from_the_top.supply = self.supply;
        let every_corps = self.staff.every_corps(sectors);
        for number in 0..self.objectives.len() {
            for corps in &every_corps {
                let first = self.staff.divisions_of(corps, sectors)[0];
                let is_the_players =
                    desk.corps() == Some(corps) || army_desk.commands(&sectors[first].roll);
                let front = (&mut *sectors, &mut *high_command);
                self.order_goes_on(number, corps, is_the_players, front, desk, now);
            }
            self.objective_goes_on(number, sectors, high_command, desk, now);
        }
        self.objectives.retain(|it| {
            let is_done_with = it.is_called_off && it.corps.is_empty();
            !is_done_with && it.over_since.is_none_or(|since| now < since + KEPT_FOR)
        });
        for corps in &every_corps {
            if self.staff.is_found_out(corps, sectors, desk, now) {
                self.only_pretended(corps);
            }
            self.staff.writes_if_due(corps, sectors, desk, now);
        }
        if is_evening {
            self.staff.day_is_judged(sectors);
        }
        self.staff.reports_arrive(now);
    }

    fn written_to<'a>(&'a mut self, corps: &'a str) -> impl Iterator<Item = &'a mut Written> {
        let all = self.objectives.iter_mut();
        all.filter_map(move |it| it.corps.get_mut(corps)?.written.as_mut())
    }

    /// Whoever takes over a corps gets every Order again that the one before didn't obey.
    fn successor_hears_of_it(&mut self, corps: &str) {
        for it in self.written_to(corps) {
            if it.response.is_some() {
                *it = Written::new(it.aim);
            }
        }
    }

    fn only_pretended(&mut self, corps: &str) {
        let mut disobeyed = false;
        for it in self.written_to(corps) {
            if it.response == Some(Response::Pretends) {
                it.response = Some(Response::Refuses);
                disobeyed = true;
            }
        }
        if disobeyed {
            self.staff.has_disobeyed(corps);
        }
    }

    /// The Order about this objective arrives at this corps, or its general does something about it.
    fn order_goes_on(
        &mut self,
        number: usize,
        corps: &str,
        is_the_players: bool,
        (sectors, high_command): (&mut [&mut Sector], &mut HighCommand),
        desk: &Desk,
        now: u64,
    ) {
        let objective = &self.objectives[number];
        let id = objective.id;
        let Some(mut written) = objective.corps.get(corps).and_then(|it| it.written) else {
            return;
        };
        let arrives_at = *written
            .arrives_at
            .get_or_insert_with(|| now + self.staff.takes_to(corps, sectors));
        let mut is_taken_up = written.begins_at.is_some_and(|it| it <= now);
        if written.response.is_none() && arrives_at <= now {
            let Some(aim) = written.aim else {
                high_command.drops_an_objective(id, corps);
                self.objectives[number].corps.remove(corps);
                return;
            };
            let response = if is_the_players {
                Response::Obeys
            } else {
                let order = aim.order();
                self.staff.is_answered(corps, order, aim.hurries(), sectors)
            };
            written.response = Some(response);
            let word = match response {
                Response::Obeys => {
                    is_taken_up = true;
                    Word::Obeys
                }
                Response::PutsOff => {
                    let from = now.max(aim.begins_at());
                    written.begins_at = Some(from + self.random.pick(PUTS_OFF_FOR));
                    Word::PutsOff
                }
                Response::Refuses => {
                    self.staff.has_disobeyed(corps);
                    Word::Refuses
                }
                Response::Pretends => {
                    self.staff.has_lied(corps, now);
                    Word::Obeys
                }
            };
            let about = (Some(word), Some(id));
            self.staff.gets_a_report(corps, sectors, desk, about, now);
        }
        let charged = self.objectives[number].corps.get_mut(corps);
        let charged = charged.expect("it has an Order");
        charged.written = (!is_taken_up).then_some(written);
        if is_taken_up && let Some(aim) = written.aim {
            let what = (id, aim.begins_at());
            high_command.takes_up_an_objective(what, corps, aim.goal(), now, sectors);
        }
    }

    /// Looks who attacks the place, whether it is taken, and whether the last day is over.
    fn objective_goes_on(
        &mut self,
        number: usize,
        sectors: &[&mut Sector],
        high_command: &mut HighCommand,
        desk: &Desk,
        now: u64,
    ) {
        let it = &self.objectives[number];
        let (id, aim) = (it.id, it.aim);
        let Some(place) = aim.place() else {
            return;
        };
        if it.is_called_off || it.over_since.is_some() {
            return;
        }
        let corps: Vec<String> = it.corps.keys().cloned().collect();
        let is_taken = is_finnish(place, sectors);
        // Nobody has to attack what they have on the first day.
        let needs_nobody = is_taken && now >= aim.begins_at();
        for name in &corps {
            let divisions = self.staff.divisions_of(name, sectors);
            let attacks = |it: &usize| sectors[*it].goal() == Some(Goal::Attack(place));
            let is_new = needs_nobody
                || high_command.from_the_top.has_nobody_for(id, name)
                || divisions.iter().any(attacks);
            let charged = self.objectives[number].corps.get_mut(name);
            let charged = charged.expect("it is one of them");
            charged.attacks_since = charged.attacks_since.or(is_new.then_some(now));
        }
        let is_last = aim.ends_at().is_some_and(|it| it <= now);
        if is_last {
            self.is_judged(number, is_taken);
        }
        let is_over = is_taken && (is_last || aim.ends_at().is_none());
        // Whoever hasn't heard of it yet doesn't know that there was something to do.
        let has_heard = |it: &Charged| it.written.is_none_or(|it| it.response.is_some());
        if !is_over || !self.objectives[number].corps.values().all(has_heard) {
            return;
        }
        self.objectives[number].over_since = Some(now);
        for name in &corps {
            high_command.drops_an_objective(id, name);
            if !self.staff.divisions_of(name, sectors).is_empty() {
                let about = (Some(Word::HasThePlace), Some(id));
                self.staff.gets_a_report(name, sectors, desk, about, now);
            }
            let charged = self.objectives[number].corps.get_mut(name);
            charged.expect("it is one of them").written = None;
        }
    }

    /// Each corps is judged once, by whether it attacked from the first day on and whether the place is taken.
    fn is_judged(&mut self, number: usize, is_taken: bool) {
        let objective = &mut self.objectives[number];
        let in_time = objective.aim.begins_at().max(objective.written_at) + DAY;
        for (corps, it) in &mut objective.corps {
            if it.judged.is_some() {
                continue;
            }
            let was_obeyed = it.attacks_since.is_some_and(|since| since <= in_time);
            it.judged = Some((was_obeyed, is_taken));
            if self.staff.general(corps).is_some() {
                let standing = Relations::judge_an_order(was_obeyed, is_taken);
                self.staff.judges(corps, standing);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::Index;

    use super::*;
    use crate::day::HOUR;
    use crate::relations::MOST;
    use crate::{Reason, Regard, Side};

    /// A Staff takes less than this to pass something on.
    const IS_PASSED_ON: u64 = 2 * HOUR;

    /// A front on which nobody moves, with the Supreme Commander and everyone below them. The Soviets hold every
    /// Strategic Point.
    struct Headquarters {
        sectors: Vec<Sector>,
        corps: Desk,
        army: ArmyDesk,
        desk: SupremeDesk,
        high_command: HighCommand,
        now: u64,
    }

    impl Headquarters {
        /// There are this many Soviets for each Finn, in tenths.
        fn new(seed: u64, tenths: usize) -> Self {
            let mut sectors = Sector::on_the_whole_border(seed);
            for sector in &mut sectors {
                sector.army.men_behind = crate::corps::everyone(sector) * tenths / 10;
                sector.army.men_came = sector.army.men_behind;
                sector.army.groups.iter_mut().for_each(|it| it.men = 0);
                sector.holders.are_known_from(|_| Side::Soviets);
            }
            let army = ArmyDesk::new(seed);
            let mut new = Self {
                corps: Desk::new(seed),
                desk: SupremeDesk::new(&army, seed),
                army,
                high_command: HighCommand::new(sectors.len(), seed),
                sectors,
                now: 0,
            };
            let mut all: Vec<_> = new.sectors.iter_mut().collect();
            new.desk.begins(&mut all, &new.corps);
            new
        }

        /// Everyone obeys them.
        fn whom_all_obey(seed: u64) -> Self {
            let mut new = Self::new(seed, 2);
            for corps in new.every_corps() {
                new.desk.staff.known(&corps).regard = Regard {
                    standing: MOST,
                    trust: MOST,
                    fear: 0,
                };
            }
            new
        }

        fn writes(&mut self, command: SupremeCommand) {
            let rolls: Vec<Roll> = self.sectors.iter().map(|it| it.roll.clone()).collect();
            let lands: Vec<Land> = self.sectors.iter().map(|it| it.land).collect();
            self.desk.command(command, &rolls, &lands, self.now);
        }

        /// The Sectors meet every half an hour until this step.
        fn goes_on_until(&mut self, until: u64) {
            while self.now < until {
                self.now += HOUR / 2;
                for sector in &mut self.sectors {
                    sector.steps = self.now;
                    sector.directives_arrive();
                }
                let mut sectors: Vec<_> = self.sectors.iter_mut().collect();
                let plans = self.high_command.goes_on(self.now, &mut sectors);
                let high_command = &mut self.high_command;
                self.corps
                    .goes_on(self.now, &mut sectors, high_command, plans.as_deref());
                let desks = (&self.corps, &self.army);
                let is_evening = plans.is_some();
                self.desk
                    .goes_on(self.now, &mut sectors, high_command, desks, is_evening);
            }
        }

        fn every_corps(&self) -> BTreeSet<String> {
            let all = self.sectors.iter().filter_map(|it| it.roll.corps());
            all.map(|it| it.leads.clone()).collect()
        }

        /// Some place, and the corps that can go there of which `chosen` is true.
        fn somewhere(
            &self,
            (sector, point): (Index, Index),
            chosen: &[bool],
        ) -> (Place, BTreeSet<String>) {
            let place = point.get(&sector.get(&self.sectors).land.points).place;
            let front = self.sectors.iter().map(|it| (&it.roll, &it.land));
            let all = SupremeDesk::can_go_to(place, front).into_iter().zip(chosen);
            let some = all.filter(|(_, is_chosen)| **is_chosen);
            (place, some.map(|(name, _)| name.to_owned()).collect())
        }

        /// What the divisions of this corps do because the Supreme Commander wants it.
        fn does(&self, corps: &str) -> Vec<Goal> {
            let its = self.sectors.iter().filter(|it| is_under(it, corps));
            let last = its.filter_map(|it| it.directives.last());
            let asked = last.filter(|it| it.reason == Reason::SupremeCommanderWantsIt);
            asked.map(|it| it.goal).collect()
        }

        fn word_about(&self, number: usize, corps: &str) -> Option<Word> {
            let answer = self.desk.answer(&self.desk.objectives[number], corps);
            answer.map(|it| it.word)
        }
    }

    fn is_under(sector: &Sector, corps: &str) -> bool {
        sector.roll.corps().is_some_and(|it| it.leads == corps)
    }

    fn a_place() -> impl Strategy<Value = (Index, Index)> {
        any::<(Index, Index)>()
    }

    fn some_corps() -> impl Strategy<Value = Vec<bool>> {
        prop::collection::vec(any::<bool>(), 8)
    }

    fn a_share() -> impl Strategy<Value = Share> {
        prop::sample::select(Share::ALL.to_vec())
    }

    fn a_part() -> impl Strategy<Value = Frontier> {
        prop::sample::select(Frontier::ALL.to_vec())
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// Every chosen corps whose general obeys sends one division to the place or has all of them hold the line.
        /// Nobody else does anything for it.
        #[test]
        fn an_objective_is_for_the_corps_that_were_chosen(
            seed: u64, place in a_place(), chosen in some_corps(), line in prop::option::of(Just(Line::Main)),
            tenths in 0..60_usize, regard in (0..=MOST, 0..=MOST, 0..=MOST),
        ) {
            let mut it = Headquarters::new(seed, tenths);
            for corps in it.every_corps() {
                let (standing, trust, fear) = regard;
                it.desk.staff.known(&corps).regard = Regard { standing, trust, fear };
            }
            let (place, to) = it.somewhere(place, &chosen);
            prop_assume!(!to.is_empty());
            let aim = line.map_or(Aim::Attack(place), Aim::Hold);
            it.writes(SupremeCommand::Mark(aim, to.clone()));
            it.goes_on_until(IS_PASSED_ON);
            for corps in it.every_corps() {
                let charged = it.desk.objectives[0].corps.get(&corps);
                prop_assert_eq!(charged.is_some(), to.contains(&corps));
                let obeys = charged.is_some_and(|it| it.written.is_none());
                let does = it.does(&corps);
                match line {
                    None => prop_assert_eq!(does, if obeys { vec![Goal::Attack(place)] } else { vec![] }),
                    Some(_) => prop_assert_eq!(!does.is_empty(), obeys),
                }
                prop_assert!(!obeys || it.word_about(0, &corps) == Some(Word::Obeys));
                prop_assert_eq!(it.word_about(0, &corps).is_some(), to.contains(&corps));
            }
        }

        /// Whatever the Supreme Commander wants at once, nobody is sent to ground that they can't get to, and nobody
        /// has two places to attack. The Corps Generals aren't blamed for having nobody left.
        #[test]
        fn nobody_attacks_what_they_cannot_get_to(seed: u64, sector: Index, points in prop::collection::vec(any::<Index>(), 2..5)) {
            let mut it = Headquarters::whom_all_obey(seed);
            for point in points {
                let (place, to) = it.somewhere((sector, point), &[true; 8]);
                it.writes(SupremeCommand::Mark(Aim::Capture { place, from: 0, until: 0 }, to));
            }
            it.goes_on_until(DAY - HOUR / 2);
            let all_heard = it.desk.objectives.iter().all(|it| it.corps().all(|(_, it)| it.written.is_none()));
            let mut attack = 0;
            for sector in &it.sectors {
                if let Some(Goal::Attack(place)) = sector.goal() {
                    let others = it.sectors.iter().filter(|it| it.land.points.iter().any(|it| it.place == place));
                    let is_there = |other: &Sector| other.land.ground.region == sector.land.ground.region;
                    prop_assert!(others.clone().count() > 0 && others.clone().all(is_there));
                    attack += 1;
                }
            }
            prop_assert!(attack > 0 || !all_heard);
            it.goes_on_until(DAY + HOUR);
            for objective in it.desk.objectives.iter().filter(|_| all_heard) {
                prop_assert!(objective.corps().all(|(_, it)| it.judged == Some((true, false))));
            }
        }

        /// Nobody attacks the place before the first day, everyone who obeys does on that day, and it goes on after
        /// the last one until the Supreme Commander calls it off. Whoever gets ready gets more of what comes.
        #[test]
        fn a_dated_attack_begins_on_its_first_day(
            seed: u64, place in a_place(), chosen in some_corps(), from in 1..4_u32, days in 0..3_u32,
        ) {
            let mut it = Headquarters::whom_all_obey(seed);
            let (place, to) = it.somewhere(place, &chosen);
            prop_assume!(!to.is_empty());
            let until = from + days;
            it.writes(SupremeCommand::Mark(Aim::Capture { place, from, until }, to));
            it.goes_on_until(u64::from(from) * DAY - HOUR / 2);
            let charged: Vec<String> = it.desk.objectives[0].corps.iter()
                .filter(|(_, it)| it.written.is_none())
                .map(|(name, _)| name.clone())
                .collect();
            let goes_there = |it: &Headquarters, corps: &str| {
                let its = it.sectors.iter().filter(|it| is_under(it, corps));
                its.filter(|it| it.directives.iter().any(|it| it.goal == Goal::Attack(place))).count()
            };
            for corps in &charged {
                prop_assert_eq!(goes_there(&it, corps), 0);
            }
            let top = &it.high_command.from_the_top;
            let ready = it.sectors.iter().enumerate();
            let ready = ready.filter(|(number, it)| top.weighs_for_supply(*number, it.land) > Share::Usual.weighs());
            prop_assert_eq!(ready.count(), charged.len());
            it.goes_on_until(u64::from(from) * DAY + IS_PASSED_ON);
            for corps in &charged {
                prop_assert_eq!(it.does(corps), vec![Goal::Attack(place)]);
            }
            it.goes_on_until(u64::from(until + 1) * DAY - HOUR / 2);
            prop_assert!(it.desk.objectives[0].corps().all(|(_, it)| it.judged.is_none()));
            it.goes_on_until(u64::from(until + 1) * DAY + HOUR);
            for (corps, charged_with) in it.desk.objectives[0].corps() {
                let (was_obeyed, is_taken) = charged_with.judged.unwrap();
                prop_assert!(!is_taken);
                prop_assert!(was_obeyed || !charged.iter().any(|it| it == corps));
            }
            let evening = u64::from(until + 2) * DAY;
            it.goes_on_until(evening);
            for corps in &charged {
                prop_assert_eq!(it.does(corps), vec![Goal::Attack(place)]);
            }
            it.writes(SupremeCommand::CallOff(1));
            it.goes_on_until(evening + DAY);
            prop_assert!(it.desk.objectives.is_empty());
            prop_assert!(it.every_corps().iter().all(|corps| it.does(corps).is_empty()));
        }

        /// An attack ends once the place is taken, and every corps says so. One with dates goes on until the last day
        /// even then, and the Corps Generals who did it stand higher for it.
        #[test]
        fn an_objective_is_over_once_the_place_is_taken(
            seed: u64, place in a_place(), chosen in some_corps(), until in prop::option::of(1..3_u32), hours in 3..20_u64,
        ) {
            let mut it = Headquarters::whom_all_obey(seed);
            let (place, to) = it.somewhere(place, &chosen);
            prop_assume!(!to.is_empty());
            let aim = until.map_or(Aim::Attack(place), |until| Aim::Capture { place, from: 0, until });
            it.writes(SupremeCommand::Mark(aim, to.clone()));
            it.goes_on_until(hours * HOUR);
            let all_heard = it.desk.objectives[0].corps().all(|(_, it)| it.written.is_none());
            prop_assume!(all_heard);
            prop_assert!(it.desk.objectives[0].over_since.is_none());
            for sector in &mut it.sectors {
                sector.holders.are_known_from(|at| if Place::from(at) == place { Side::Finns } else { Side::Soviets });
            }
            let ends = until.map_or(0, |until| u64::from(until + 1) * DAY);
            it.goes_on_until(ends.max(hours * HOUR + 1) - HOUR);
            prop_assert!(until.is_none() || it.desk.objectives[0].over_since.is_none());
            it.goes_on_until(it.now + IS_PASSED_ON);
            prop_assert!(it.desk.objectives[0].over_since.is_some());
            for corps in &to {
                prop_assert_eq!(it.word_about(0, corps), Some(Word::HasThePlace));
                let judged = it.desk.objectives[0].corps[corps].judged;
                prop_assert_eq!(judged, until.map(|_| (true, true)));
            }
            it.goes_on_until(it.now + DAY);
            prop_assert!(to.iter().all(|corps| it.does(corps).is_empty()));
        }

        /// However much a corps writes afterwards, what it has answered stays on the desk.
        #[test]
        fn an_answer_is_never_lost(seed: u64, place in a_place(), chosen in some_corps(), writes in 1..40_u64) {
            let mut it = Headquarters::new(seed, 100);
            let (place, to) = it.somewhere(place, &chosen);
            prop_assume!(!to.is_empty());
            it.writes(SupremeCommand::Mark(Aim::Attack(place), to.clone()));
            it.goes_on_until(IS_PASSED_ON);
            let answers = |it: &Headquarters| -> Vec<Option<Word>> {
                to.iter().map(|corps| it.word_about(0, corps)).collect()
            };
            let before = answers(&it);
            let sectors: Vec<_> = it.sectors.iter_mut().collect();
            for number in 1..=writes {
                let now = it.now + number;
                for corps in &to {
                    it.desk.staff.gets_a_report(corps, &sectors, &it.corps, (None, None), now);
                }
                it.desk.staff.reports_arrive(now + DAY);
            }
            let after = answers(&it);
            prop_assert!(before.iter().zip(after).all(|(before, after)| before.is_none() || *before == after));
        }

        /// Whoever refuses does nothing for it. The officer who takes over the corps answers the same Order again.
        #[test]
        fn a_successor_answers_what_the_one_before_refused(seed: u64, place in a_place(), chosen in some_corps()) {
            let mut it = Headquarters::new(seed, 100);
            for corps in it.every_corps() {
                it.desk.staff.known(&corps).regard = Regard { standing: 0, trust: 0, fear: 0 };
            }
            let (place, to) = it.somewhere(place, &chosen);
            prop_assume!(!to.is_empty());
            it.writes(SupremeCommand::Mark(Aim::Attack(place), to));
            it.goes_on_until(IS_PASSED_ON);
            let refuses = it.desk.objectives[0].corps.iter().find(|(_, it)| {
                it.written.is_some_and(|it| it.response == Some(Response::Refuses))
            });
            let Some((corps, _)) = refuses else { return Ok(()) };
            let corps = corps.clone();
            prop_assert!(it.does(&corps).is_empty());
            let before = it.desk.staff.reports(&corps).filter(|it| it.objective.is_some()).count();
            it.writes(SupremeCommand::Remove(corps.clone()));
            it.goes_on_until(it.now + 2 * IS_PASSED_ON);
            let after = it.desk.staff.reports(&corps).filter(|it| it.objective.is_some()).count();
            prop_assert_eq!(after, before + 1);
        }

        /// A player who leads a corps hears of the objective as their Order from above.
        #[test]
        fn whoever_leads_a_corps_is_told_of_its_objective(seed: u64, place in a_place(), which: Index) {
            let mut it = Headquarters::whom_all_obey(seed);
            let (place, all) = it.somewhere(place, &[true; 8]);
            prop_assume!(!all.is_empty());
            let corps = which.get(&Vec::from_iter(all)).clone();
            it.writes(SupremeCommand::Mark(Aim::Attack(place), BTreeSet::from([corps.clone()])));
            let mut sectors: Vec<_> = it.sectors.iter_mut().collect();
            it.corps.is_led(Some(corps.clone()), &mut sectors);
            it.goes_on_until(DAY);
            prop_assert!(it.does(&corps).is_empty(), "only the player gives Orders to their divisions");
            let order = it.corps.from_the_army().unwrap();
            prop_assert_eq!((order.goal, order.reason), (Goal::Attack(place), Reason::SupremeCommanderWantsIt));
        }

        /// Nobody can be sent to other ground, without time, or nowhere at all.
        #[test]
        fn what_nobody_can_do_is_not_marked(seed: u64, place in a_place(), from in 0..5_u32, until in 0..5_u32, now in 0..5_u64) {
            let mut it = Headquarters::new(seed, 2);
            it.now = now * DAY;
            let (place, all) = it.somewhere(place, &[true; 8]);
            prop_assume!(!all.is_empty());
            it.writes(SupremeCommand::Mark(Aim::Attack(place), BTreeSet::new()));
            let others: BTreeSet<String> = it.every_corps().difference(&all).cloned().collect();
            for other in others {
                let with = all.iter().cloned().chain([other]).collect();
                it.writes(SupremeCommand::Mark(Aim::Attack(place), with));
            }
            prop_assert!(it.desk.objectives.is_empty());
            it.writes(SupremeCommand::Mark(Aim::Capture { place, from, until }, all));
            let has_time = from <= until && u64::from(until) >= now;
            prop_assert_eq!(it.desk.objectives.len(), usize::from(has_time));
        }
    }

    proptest! {
        /// A larger share of something counts for more in that part of the border, and changes nothing elsewhere.
        #[test]
        fn a_larger_share_counts_for_more(division in 0..Land::on_the_first_day().len(), part in a_part(), (one, other) in (a_share(), a_share())) {
            let land = Land::on_the_first_day()[division];
            let weighs = |share| {
                let mut top = HighCommand::new(Land::on_the_first_day().len(), 0).from_the_top;
                top.supply.change(part, share);
                top.weighs_for_supply(division, land)
            };
            let order = if Frontier::of(land) == part { one.cmp(&other) } else { std::cmp::Ordering::Equal };
            prop_assert_eq!(weighs(one).cmp(&weighs(other)), order);
        }

        /// Each part of the border has the share that it was given last, unless nobody would get anything.
        #[test]
        fn someone_always_gets_something(choices in prop::collection::vec((a_part(), a_share()), 1..12)) {
            let mut shares = Shares::default();
            for (part, share) in choices {
                let before = shares;
                shares.change(part, share);
                let others = Frontier::ALL.into_iter().filter(|it| *it != part);
                let others: Vec<Frontier> = others.collect();
                prop_assert!(others.iter().all(|it| shares.of(*it) == before.of(*it)));
                let is_last = share == Share::Nothing && others.iter().all(|it| before.of(*it) == Share::Nothing);
                prop_assert_eq!(shares.of(part), if is_last { before.of(part) } else { share });
            }
        }
    }
}
