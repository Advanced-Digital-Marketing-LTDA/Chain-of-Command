use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::jobs::Craft;
use crate::superiors::BETWEEN;
use crate::terrain::Point;
use crate::trace::EventId;
use crate::war::steps_in;
use crate::{Carrier, Change, OfficerName, PassedOn, Place, RadioHelp, SeededRandom};

/// How long the Staff takes to pass a message on, up or down.
pub(crate) const STAFF_TAKES: RangeInclusive<u64> = steps_in(5 * 60)..=steps_in(15 * 60);
pub(crate) const MARCH_TAKES: RangeInclusive<u64> = steps_in(20 * 60)..=steps_in(35 * 60);
/// A Report read out over the telephone when the wire is cut arrives half heard.
const CALL_TAKES: u64 = steps_in(60);

const RUNNER_DIES: f32 = 0.15;
const RUNNER_DIES_IN_DANGER: f32 = 0.4;

const PANIC: f32 = 0.25;
const BAD_SIGNAL: f32 = 0.15;
const SHAKEN_RUNNER: f32 = 0.25;
pub(crate) const HUMAN_ERROR: f32 = 0.1;

/// What the Branch General wants done, as the Staff passes it to the platoon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    HoldUntilDark,
    HoldUntilNoon,
    /// Hold the line until another Order comes.
    Hold,
    Withdraw,
    SendReport,
    /// These three are only for a company. Take up positions here and hold them.
    Defend(Place),
    /// Go back to here without stopping to fight, and hold it.
    WithdrawTo(Place),
    /// Drive the enemy from here and hold it.
    Attack(Place),
    /// Send a few men here to look for the enemy. Everyone else goes on with the Order before it.
    Patrol(Place),
    /// Send this one platoon here. The others go on with the Order before it.
    SendPlatoon {
        platoon: usize,
        to: Place,
        /// Whether it goes for any enemies it meets.
        attacks: bool,
    },
}

impl Task {
    /// Whether it leaves the Order before it as it is.
    pub(crate) fn is_on_the_side(self) -> bool {
        matches!(
            self,
            Self::SendReport | Self::Patrol(_) | Self::SendPlatoon { .. }
        )
    }

    /// Where it sends someone, if it does.
    pub fn place(self) -> Option<Place> {
        match self {
            Self::Defend(place)
            | Self::WithdrawTo(place)
            | Self::Attack(place)
            | Self::Patrol(place)
            | Self::SendPlatoon { to: place, .. } => Some(place),
            _ => None,
        }
    }

    /// The same for another place.
    pub(crate) fn elsewhere(self, to: Place) -> Self {
        match self {
            Self::Defend(_) => Self::Defend(to),
            Self::WithdrawTo(_) => Self::WithdrawTo(to),
            Self::Attack(_) => Self::Attack(to),
            Self::Patrol(_) => Self::Patrol(to),
            Self::SendPlatoon {
                platoon, attacks, ..
            } => Self::SendPlatoon {
                platoon,
                to,
                attacks,
            },
            _ => self,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    /// What it says, as the officers on its way have passed it on.
    pub task: Task,
    /// What the general has ordered.
    pub asked: Task,
    /// The officers on its way down to a company, the highest first.
    pub passed_on: [Option<PassedOn>; BETWEEN],
    pub written_at: u64,
    /// When the Staff has passed it on.
    pub leaves_at: u64,
    /// What carried it, once it has left Headquarters.
    pub carrier: Option<Carrier>,
    /// When it reaches the platoon. Nothing before it leaves, or if its runner was killed.
    pub arrives_at: Option<u64>,
    /// The last thing in the trace that has happened to it.
    pub(crate) event: Option<EventId>,
}

/// What the Platoon Leader tells their superior about an Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Obey,
    Improvise,
    Refuse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Claim {
    Holding,
    NeedHelp,
    Withdrawing,
    NeedEngineers,
    /// Its radio, its radio man or both are lost.
    NeedRadio(RadioHelp),
    /// It runs short of something.
    NeedSupplies,
    ReserveArrived,
    /// These are only for a company. It has reached the place it was sent to.
    InPosition,
    /// The Soviets are past it.
    BrokenThrough,
    /// Its men have run, against their Orders.
    MenRan,
    /// One of its platoons was surrounded and has surrendered.
    Surrendered,
    /// Its attack was beaten back.
    AttackFailed,
    /// Nothing has happened since its last Report.
    AllQuiet,
    /// It has seen enemies.
    Spotted(Sighting),
    /// Its Patrol is back, and has seen enemies.
    PatrolSaw(Sighting),
    /// Its Patrol is back, and has seen nobody.
    PatrolSawNobody,
    /// Its Patrol is back, and has raided Soviets who were resting.
    PatrolRaided,
    /// Its Patrol should have been back long ago.
    PatrolMissing,
    /// It has too few men to send a Patrol.
    NoMenForAPatrol,
    /// It refuses to send a Patrol, and still does everything else it was told.
    RefusesAPatrol,
    /// A Confirmation: the Order has been received, and this is the answer.
    Received(Answer),
}

impl Claim {
    /// Whether the Branch General may have to act on it at once.
    pub(crate) fn is_trouble(self) -> bool {
        matches!(
            self,
            Self::NeedHelp
                | Self::BrokenThrough
                | Self::Withdrawing
                | Self::MenRan
                | Self::Surrendered
                | Self::AttackFailed
                | Self::NoMenForAPatrol
                | Self::RefusesAPatrol
                | Self::Received(Answer::Improvise | Answer::Refuse)
        )
    }

    /// The enemies it is about, if any.
    pub fn sighting(self) -> Option<Sighting> {
        match self {
            Self::Spotted(sighting) | Self::PatrolSaw(sighting) => Some(sighting),
            _ => None,
        }
    }

    /// The same claim with other enemies, if it is about any.
    pub(crate) fn with_sighting(self, change: impl FnOnce(Sighting) -> Sighting) -> Self {
        match self {
            Self::Spotted(sighting) => Self::Spotted(change(sighting)),
            Self::PatrolSaw(sighting) => Self::PatrolSaw(change(sighting)),
            _ => self,
        }
    }
}

/// Enemies that someone has seen: where, about how many, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub at: Place,
    pub men: usize,
    pub tanks: usize,
    pub seen_at: u64,
}

impl Sighting {
    /// Whether these are tanks without any infantry.
    pub(crate) fn is_only_tanks(self) -> bool {
        self.men == 0
    }

    /// Whether both could be the same enemies, seen within this many metres. Lone tanks are never
    /// the same as infantry.
    pub(crate) fn is_same_kind_near(self, other: Self, metres: f32) -> bool {
        self.is_only_tanks() == other.is_only_tanks()
            && Point::from(self.at).distance(other.at.into()) <= metres
    }

    pub(crate) fn is_stronger_than(self, other: Self) -> bool {
        (self.men, self.tanks) > (other.men, other.tanks)
    }
}

/// The contents of a Report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct News {
    pub claim: Claim,
    pub losses: usize,
}

/// What made a Report wrong by accident.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mistake {
    /// It was written in the middle of an attack.
    Panic,
    /// The telephone wire was cut during the call.
    CutWire,
    BadSignal,
    /// Its runner came through shelling or an attack.
    ShakenRunner,
    HumanError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub written: News,
    /// What the Branch General reads, which can differ from what was written.
    pub read: News,
    /// The losses the writer knew of.
    pub true_losses: usize,
    /// Those of them that the last Roll Call had counted, which nobody gets wrong.
    counted: usize,
    /// Whether the player wrote something they knew to be untrue. A Temperament that colours a Report
    /// isn't lying.
    pub is_lie: bool,
    pub mistake: Option<Mistake>,
    /// The officers who have passed it on to the general, the lowest first.
    pub passed_on: [Option<PassedOn>; BETWEEN],
    pub written_at: u64,
    pub carrier: Carrier,
    /// When it is read, if anyone gets through with it.
    pub arrives_at: u64,
    /// Runners who will get through, or one for a call.
    getting_through: usize,
    /// The last thing in the trace that has happened to it.
    pub(crate) event: Option<EventId>,
}

impl Order {
    /// One that whoever it is for has already received.
    fn already_there(task: Task, now: u64) -> Self {
        Self {
            task,
            asked: task,
            passed_on: [None; BETWEEN],
            written_at: now,
            leaves_at: now,
            carrier: Some(Carrier::Telephone),
            arrives_at: Some(now),
            event: None,
        }
    }
}

impl Report {
    pub fn is_lost(&self) -> bool {
        self.getting_through == 0
    }

    /// The losses that nobody gets wrong.
    pub(crate) fn counted(&self) -> usize {
        self.counted
    }

    pub fn has_arrived(&self, now: u64) -> bool {
        !self.is_lost() && self.arrives_at <= now
    }
}

/// Men sent from Headquarters to the platoon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detachment {
    pub sent_at: u64,
    pub arrives_at: u64,
}

impl Detachment {
    fn leaving(now: u64, random: &mut SeededRandom) -> Self {
        Self {
            sent_at: now,
            arrives_at: now + random.pick(MARCH_TAKES),
        }
    }

    /// When they can be expected, as far as the sender knows.
    pub fn due(&self) -> RangeInclusive<u64> {
        self.sent_at + MARCH_TAKES.start()..=self.sent_at + MARCH_TAKES.end()
    }
}

/// What a message goes through on its way.
#[derive(Clone, Copy)]
pub(crate) struct Conditions {
    pub now: u64,
    pub carrier: Carrier,
    /// How long a runner takes.
    pub trip: u64,
    pub shelling: bool,
    pub attack: bool,
    /// How few mistakes the writer makes, where 1 is average.
    pub care: f32,
    /// How good the radio man is.
    pub on_the_radio: Craft,
}

impl Conditions {
    fn runner_dies(&self, random: &mut SeededRandom) -> bool {
        random.chance(if self.shelling || self.attack {
            RUNNER_DIES_IN_DANGER
        } else {
            RUNNER_DIES
        })
    }

    fn on_the_way(&self) -> u64 {
        if self.carrier == Carrier::Runner {
            self.trip
        } else {
            0
        }
    }

    fn mistake(&self, random: &mut SeededRandom) -> Option<Mistake> {
        let danger = self.shelling || self.attack;
        let risks = [
            (self.attack, PANIC / self.care, Mistake::Panic),
            (
                self.carrier == Carrier::Radio,
                BAD_SIGNAL / self.on_the_radio.does(),
                Mistake::BadSignal,
            ),
            (
                self.carrier == Carrier::Runner && danger,
                SHAKEN_RUNNER,
                Mistake::ShakenRunner,
            ),
            (true, HUMAN_ERROR / self.care, Mistake::HumanError),
        ];
        let mut met = risks.into_iter().filter(|(applies, ..)| *applies);
        met.find(|(_, chance, _)| random.chance(*chance))
            .map(|(.., mistake)| mistake)
    }
}

/// Every Order, Report and request between the Branch General and the platoon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dispatches {
    land: Land,
    random: SeededRandom,
    orders: Vec<Order>,
    reports: Vec<Report>,
    pub(crate) answer: Option<Answer>,
    reserve: Option<Detachment>,
    engineers: Option<Detachment>,
    /// The last radio or radio man sent.
    radio: Option<(Detachment, RadioHelp)>,
    /// Everyone there is to lose. Headquarters never reads a higher number.
    men: usize,
}

impl Dispatches {
    /// The day starts with this Order already received.
    pub(crate) fn new(land: Land, seed: u64, task: Task, men: usize) -> Self {
        let order = Order::already_there(task, 0);
        Self {
            land,
            random: SeededRandom::new(seed),
            orders: vec![order],
            reports: Vec::new(),
            answer: None,
            reserve: None,
            engineers: None,
            radio: None,
            men,
        }
    }

    pub(crate) fn moves_to(&mut self, land: Land) {
        self.land = land;
    }

    pub(crate) fn land(&self) -> Land {
        self.land
    }

    /// A new day begins with this Order. Everything from the day before is settled.
    pub(crate) fn begins_a_day(&mut self, task: Task, now: u64, men: usize) {
        self.orders = vec![Order::already_there(task, now)];
        self.reports.clear();
        self.answer = None;
        self.reserve = None;
        self.engineers = None;
        self.men = men;
    }

    /// The Order that counts: the last one written of those that have reached the platoon.
    pub fn order(&self, now: u64) -> Order {
        let mut newest_first = self.orders.iter().rev();
        *newest_first
            .find(|order| {
                !order.task.is_on_the_side() && order.arrives_at.is_some_and(|at| at <= now)
            })
            .expect("the first Order arrives at once")
    }

    /// Every Order so far, including those on their way or lost.
    pub fn orders(&self) -> &[Order] {
        &self.orders
    }

    /// This has happened to one of the Orders.
    pub(crate) fn order_is(&mut self, number: usize, event: EventId) {
        self.orders[number].event = Some(event);
    }

    pub(crate) fn newest_order_is(&mut self, event: EventId) {
        self.order_is(self.orders.len() - 1, event);
    }

    /// This has happened to one of the Reports.
    pub(crate) fn report_is(&mut self, number: usize, event: EventId) {
        self.reports[number].event = Some(event);
    }

    /// The answer to the Order that counts.
    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    /// Every Report so far, including those on their way or lost.
    pub fn reports(&self) -> &[Report] {
        &self.reports
    }

    /// Puts away everything written before this, except the Order that counts. Returns which of the
    /// Reports it kept.
    pub(crate) fn puts_away(&mut self, before: u64, now: u64) -> Vec<bool> {
        let counts = self.order(now);
        self.orders
            .retain(|order| order.written_at >= before || *order == counts);
        let is_new = |report: &Report| report.written_at >= before;
        let kept = self.reports.iter().map(is_new).collect();
        self.reports.retain(is_new);
        kept
    }

    /// More men have come, who can be lost too.
    pub(crate) fn men_join(&mut self, men: usize) {
        self.men += men;
    }

    pub fn reserve(&self) -> Option<Detachment> {
        self.reserve
    }

    pub fn engineers(&self) -> Option<Detachment> {
        self.engineers
    }

    /// The last radio or radio man sent, whether they have arrived or not.
    pub fn radio(&self) -> Option<(Detachment, RadioHelp)> {
        self.radio
    }

    /// What a Report asked for to get the radio working, unless something was sent since then.
    pub fn asks_for_radio(&self, now: u64) -> Option<RadioHelp> {
        let arrived = self.reports.iter().filter(|report| report.has_arrived(now));
        let asked = arrived.filter_map(|report| match report.read.claim {
            Claim::NeedRadio(help) => Some((report.written_at, help)),
            _ => None,
        });
        let (written_at, help) = asked.max_by_key(|(written_at, _)| *written_at)?;
        let is_sent = |(sent, _): (Detachment, _)| sent.arrives_at >= written_at;
        (!self.radio.is_some_and(is_sent)).then_some(help)
    }

    /// The radio or radio man who arrives now.
    pub(crate) fn radio_arriving(&self, now: u64) -> Option<RadioHelp> {
        let (sent, help) = self.radio?;
        (sent.arrives_at == now).then_some(help)
    }

    /// Whether what was read in this Report can't be true if an earlier one was. The dead don't get
    /// up again.
    pub fn contradicts_an_earlier(&self, report: &Report, now: u64) -> bool {
        self.reports
            .iter()
            .any(|earlier| earlier.has_arrived(now) && losses_shrink(earlier, report))
    }

    /// Whether this Report gives away a lie, in itself or in another one. Reports can arrive in a
    /// different order than they were written.
    pub(crate) fn exposes_a_lie(&self, report: &Report, now: u64) -> bool {
        self.reports.iter().any(|other| {
            other.has_arrived(now)
                && (other.is_lie || report.is_lie)
                && (losses_shrink(other, report) || losses_shrink(report, other))
        })
    }

    /// What had been answered before this step to the Order that counted then.
    pub(crate) fn answer_before(&self, step: u64) -> Option<Answer> {
        let order_came_at = self.order(step).arrives_at;
        let mut newest_first = self.reports.iter().rev();
        newest_first.find_map(|report| match report.written.claim {
            Claim::Received(answer)
                if report.written_at < step && Some(report.written_at) >= order_came_at =>
            {
                Some(answer)
            }
            _ => None,
        })
    }

    /// Whether the last answer that reached Headquarters was a refusal.
    pub(crate) fn heard_a_refusal(&self, now: u64) -> bool {
        let mut newest_first = self.reports.iter().rev();
        let last = newest_first.find_map(|report| match report.read.claim {
            Claim::Received(answer) if report.has_arrived(now) => Some(answer),
            _ => None,
        });
        last == Some(Answer::Refuse)
    }

    /// When Headquarters last heard from the platoon or asked it for a Report.
    pub(crate) fn last_contact(&self, now: u64) -> u64 {
        let heard = self
            .reports
            .iter()
            .filter(|report| report.has_arrived(now))
            .map(|report| report.arrives_at);
        let asked = self
            .orders
            .iter()
            .filter(|order| order.task == Task::SendReport)
            .map(|order| order.written_at);
        let first = self.orders[0].written_at;
        heard.chain(asked).max().unwrap_or(first)
    }

    /// `slows` is how much longer than usual the Staff takes.
    pub(crate) fn give(&mut self, task: Task, now: u64, slows: f32) {
        self.give_through(task, now, slows, [None; BETWEEN]);
    }

    /// The same through these officers, each with their number, their name and how well they lead. They share
    /// the time that the Staff takes, and whoever leads better needs less of it.
    pub(crate) fn give_through(
        &mut self,
        task: Task,
        now: u64,
        slows: f32,
        officers: [Option<(usize, OfficerName, f32)>; BETWEEN],
    ) {
        let takes = self.random.pick(STAFF_TAKES) as f32 * slows;
        let share = takes / officers.iter().flatten().count().max(1) as f32;
        let mut at = now;
        let passed_on = officers.map(|officer| {
            officer.map(|(by, name, leading)| {
                at += (share / leading) as u64;
                PassedOn {
                    by,
                    name,
                    at,
                    change: None,
                    is_hidden: false,
                }
            })
        });
        self.orders.push(Order {
            task,
            asked: task,
            passed_on,
            written_at: now,
            leaves_at: if at > now { at } else { now + takes as u64 },
            carrier: None,
            arrives_at: None,
            event: None,
        });
    }

    /// The Orders that an officer passes on to the next one now, by their number, and which officer on their
    /// way that is.
    pub(crate) fn reach_officers(&self, now: u64) -> Vec<(usize, usize)> {
        let orders = self.orders.iter().enumerate();
        let reached = orders.flat_map(|(number, order)| {
            let passed_on = order.passed_on.iter().flatten().enumerate();
            let now = passed_on.filter(move |(_, it)| it.at == now);
            now.map(move |(place, _)| (number, place + 1))
        });
        let there = |(number, place): &(usize, usize)| {
            let order = &self.orders[*number];
            order.passed_on.get(*place).is_some_and(Option::is_some)
        };
        reached.filter(there).collect()
    }

    /// An officer has decided what becomes of an Order: who they are, what they change, whether they keep
    /// quiet about it, what the Order says from now on, and how much longer they keep it.
    pub(crate) fn order_is_passed_on(
        &mut self,
        number: usize,
        place: usize,
        (name, change, is_hidden): (OfficerName, Option<Change>, bool),
        task: Task,
        waits: u64,
    ) {
        let order = &mut self.orders[number];
        order.task = task;
        order.leaves_at += waits;
        for it in order.passed_on[place..].iter_mut().flatten() {
            it.at += waits;
        }
        if let Some(it) = &mut order.passed_on[place] {
            (it.name, it.change, it.is_hidden) = (name, change, is_hidden);
        }
    }

    pub(crate) fn report_is_passed_on(
        &mut self,
        number: usize,
        place: usize,
        by: PassedOn,
        read: News,
    ) {
        let report = &mut self.reports[number];
        report.passed_on[place] = Some(by);
        report.read = read;
    }

    /// Everyone there is to lose.
    pub(crate) fn men(&self) -> usize {
        self.men
    }

    /// Whether any Order leaves Headquarters or reaches the platoon now.
    pub(crate) fn orders_move(&self, now: u64) -> bool {
        let mut orders = self.orders.iter();
        orders.any(|order| order.leaves_at == now || order.arrives_at == Some(now))
    }

    /// When the next message leaves or arrives, or the next men do.
    pub(crate) fn next_event(&self, now: u64) -> u64 {
        let orders = self.orders.iter();
        let orders = orders.flat_map(|order| {
            let passed_on = order.passed_on.map(|it| it.map(|it| it.at));
            let moves = [Some(order.leaves_at), order.arrives_at];
            passed_on.into_iter().chain(moves)
        });
        let reports = self.reports.iter().map(|report| Some(report.arrives_at));
        let radio = self.radio.map(|(sent, _)| sent);
        let men = [self.reserve, self.engineers, radio];
        let men = men.map(|sent| sent.map(|sent| sent.arrives_at));
        let events = orders.chain(reports).chain(men).flatten();
        events.filter(|at| *at > now).min().unwrap_or(u64::MAX)
    }

    /// Orders by Runner that would arrive this many steps from now, by when they were written. When they
    /// do depends on the Runner from now on, whom the player can see.
    pub(crate) fn come_in_sight(&mut self, now: u64, ahead: u64) -> Vec<u64> {
        let mut written = Vec::new();
        for order in &mut self.orders {
            let by_runner = order.carrier == Some(Carrier::Runner);
            if by_runner && order.arrives_at == Some(now + ahead) {
                order.arrives_at = None;
                written.push(order.written_at);
            }
        }
        written
    }

    /// The Runner is there with the Orders that were written at this time.
    pub(crate) fn are_brought(&mut self, written_at: u64, now: u64) {
        let by_runner = |order: &&mut Order| {
            order.carrier == Some(Carrier::Runner) && order.written_at == written_at
        };
        for order in self.orders.iter_mut().filter(by_runner) {
            order.arrives_at = order.arrives_at.or(Some(now));
        }
    }

    /// Sends off the Orders that the Staff has finished with. Returns those that arrive now.
    pub(crate) fn move_orders(&mut self, conditions: Conditions) -> Vec<Order> {
        let now = conditions.now;
        for order in &mut self.orders {
            if order.leaves_at == now {
                order.carrier = Some(conditions.carrier);
                let killed = conditions.carrier == Carrier::Runner
                    && conditions.runner_dies(&mut self.random);
                order.arrives_at = (!killed).then_some(now + conditions.on_the_way());
            }
        }
        let arriving = |order: &&Order| order.arrives_at == Some(now);
        self.orders.iter().filter(arriving).copied().collect()
    }

    /// Writes a Report and sends it off. Returns whether each of its runners will be killed.
    pub(crate) fn report(
        &mut self,
        written: News,
        true_losses: usize,
        counted: usize,
        is_lie: bool,
        runners: usize,
        conditions: Conditions,
    ) -> Vec<bool> {
        let by_runner = conditions.carrier == Carrier::Runner;
        let killed: Vec<bool> = (0..if by_runner { runners } else { 0 })
            .map(|_| conditions.runner_dies(&mut self.random))
            .collect();
        let mistake = conditions.mistake(&mut self.random);
        let read = match mistake {
            Some(_) => garble(self.land, written, counted, self.men, &mut self.random),
            None => written,
        };
        self.reports.push(Report {
            written,
            read,
            true_losses,
            counted,
            is_lie,
            // Without anything to get wrong, nobody notices one.
            mistake: mistake.filter(|_| read != written),
            passed_on: [None; BETWEEN],
            written_at: conditions.now,
            carrier: conditions.carrier,
            arrives_at: conditions.now + conditions.on_the_way() + self.random.pick(STAFF_TAKES),
            getting_through: if by_runner {
                killed.iter().filter(|killed| !**killed).count()
            } else {
                1
            },
            event: None,
        });
        killed
    }

    /// A runner who would have got through has fallen on the Battlefield.
    pub(crate) fn runner_fell(&mut self, report: usize) {
        self.reports[report].getting_through -= 1;
    }

    /// Whoever is on the telephone is cut off.
    pub(crate) fn wire_is_cut(&mut self, now: u64) {
        for report in &mut self.reports {
            let on_the_line =
                report.carrier == Carrier::Telephone && now - report.written_at < CALL_TAKES;
            if on_the_line && report.mistake.is_none() {
                report.read = garble(
                    self.land,
                    report.written,
                    report.counted,
                    self.men,
                    &mut self.random,
                );
                report.mistake = (report.read != report.written).then_some(Mistake::CutWire);
            }
        }
    }

    /// When whoever sets out now gets there.
    pub(crate) fn arrives_after_a_march(&mut self, now: u64) -> u64 {
        Detachment::leaving(now, &mut self.random).arrives_at
    }

    pub(crate) fn arriving(&self, now: u64) -> Vec<Report> {
        let reports = self.reports.iter();
        reports
            .filter(|report| report.arrives_at == now && !report.is_lost())
            .copied()
            .collect()
    }

    /// The numbers of the Reports that are read now.
    pub(crate) fn arriving_now(&self, now: u64) -> Vec<usize> {
        let reports = self.reports.iter().enumerate();
        let now = reports.filter(|(_, it)| it.arrives_at == now && !it.is_lost());
        now.map(|(number, _)| number).collect()
    }

    pub(crate) fn send_reserve(&mut self, now: u64) {
        if self.reserve.is_none() {
            self.reserve = Some(Detachment::leaving(now, &mut self.random));
        }
    }

    pub(crate) fn send_engineers(&mut self, now: u64) {
        if self.engineers.is_none() {
            self.engineers = Some(Detachment::leaving(now, &mut self.random));
        }
    }

    /// Whoever needs engineers again can ask for them.
    pub(crate) fn engineers_are_back(&mut self) {
        self.engineers = None;
    }

    /// Only one is on the way at a time.
    pub(crate) fn send_radio(&mut self, help: RadioHelp, now: u64) {
        if self.radio.is_none_or(|(sent, _)| sent.arrives_at <= now) {
            self.radio = Some((Detachment::leaving(now, &mut self.random), help));
        }
    }
}

/// What a Report says once something has gone wrong with it. Losses that were already counted stay
/// right.
fn garble(
    land: Land,
    written: News,
    counted: usize,
    men: usize,
    random: &mut SeededRandom,
) -> News {
    if written.claim.sighting().is_some() {
        let garbled = |sighting| garble_sighting(land, sighting, random);
        return News {
            claim: written.claim.with_sighting(garbled),
            ..written
        };
    }
    let (new, men) = (written.losses - counted, men - counted);
    match (random.pick(0..=2), written.claim) {
        // Nobody lost can't be read as fewer.
        (0, _) if new > 0 => News {
            losses: counted + new / 3,
            ..written
        },
        (1, Claim::Holding) => News {
            claim: Claim::NeedHelp,
            ..written
        },
        (
            1,
            Claim::NeedHelp
            | Claim::Withdrawing
            | Claim::BrokenThrough
            | Claim::AttackFailed
            | Claim::MenRan
            | Claim::Surrendered,
        ) => News {
            claim: Claim::Holding,
            ..written
        },
        // Where nobody fell, there is no number to get wrong.
        _ if new == 0 => written,
        // Nobody can lose more than everyone.
        _ if new >= men => News {
            losses: counted + new / 3,
            ..written
        },
        _ => News {
            losses: counted + (new * 2 + 5).min(men),
            ..written
        },
    }
}

pub(crate) fn garble_sighting(
    land: Land,
    sighting: Sighting,
    random: &mut SeededRandom,
) -> Sighting {
    // Without any men, there are only the tanks to get wrong.
    match random.pick(0..=if sighting.is_only_tanks() { 1 } else { 2 }) {
        0 => Sighting {
            at: misplace(land, sighting.at, random),
            ..sighting
        },
        1 => Sighting {
            men: sighting.men * 3,
            tanks: sighting.tanks * 2,
            ..sighting
        },
        _ => Sighting {
            men: sighting.men / 3,
            tanks: 0,
            ..sighting
        },
    }
}

/// Another place than the one that was meant, half a kilometre away or more.
pub(crate) fn misplace(land: Land, place: Place, random: &mut SeededRandom) -> Place {
    let direction = random.between(0.0, std::f32::consts::TAU);
    let metres = random.between(500.0, 1_000.0);
    let to = Point {
        east: place.east as f32 + metres * direction.cos(),
        north: place.north as f32 + metres * direction.sin(),
    };
    land.ground.within(to).into()
}

/// Whether the later of two Reports was read with fewer losses than the earlier.
fn losses_shrink(earlier: &Report, later: &Report) -> bool {
    earlier.written_at < later.written_at && earlier.read.losses > later.read.losses
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn whoever_writes_with_care_makes_fewer_mistakes_and_a_good_radio_man_hears_better(
            seed: u64, shelling: bool, attack: bool, is_by_radio: bool,
        ) {
            let mistakes = |care: f32, on_the_radio: Craft| {
                let random = &mut SeededRandom::new(seed);
                let conditions = Conditions {
                    now: 0,
                    carrier: if is_by_radio { Carrier::Radio } else { Carrier::Runner },
                    trip: 1,
                    shelling,
                    attack,
                    care,
                    on_the_radio,
                };
                let all: Vec<_> = (0..2_000).filter_map(|_| conditions.mistake(random)).collect();
                move |kind: Mistake| all.iter().filter(|it| **it == kind).count()
            };
            let (hasty, careful) = (mistakes(0.7, Craft::NEW), mistakes(1.5, Craft::NEW));
            prop_assert!(hasty(Mistake::HumanError) > careful(Mistake::HumanError));
            prop_assert_eq!(hasty(Mistake::Panic) > careful(Mistake::Panic), attack);
            let trained = mistakes(1.0, Craft::TRAINED);
            let new = mistakes(1.0, Craft::NEW);
            prop_assert_eq!(new(Mistake::BadSignal) > trained(Mistake::BadSignal), is_by_radio);
        }
    }
}
