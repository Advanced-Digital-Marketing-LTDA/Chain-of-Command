use serde::{Deserialize, Serialize};

use crate::battle::Event;
use crate::dispatches::{Conditions, Task};
use crate::links::Links;
use crate::shelling::Shelling;
use crate::{
    Answer, Battle, Battlefield, Carrier, Claim, Crater, Dispatches, Ending, Location, News, Order,
    Report, SeededRandom, Spot, Temperament,
};

const HOUR: u64 = steps_in(60 * 60);
const NOON: u64 = 2 * HOUR;
const DARK: u64 = 6 * HOUR;
/// How long before an attack its barrage begins.
const BARRAGE_BEFORE: u64 = steps_in(6 * 60);
/// How long a platoon has to leave the line once it is told to.
const TIME_TO_LEAVE: u64 = steps_in(15 * 60);
/// Headquarters demands a Report after this long without one.
const PATIENCE: u64 = steps_in(90 * 60);
/// The Staff sends its only reserve squad to a platoon that reports at least this many losses.
const LOSSES_WORTH_A_RESERVE: usize = 8;

/// The position in the chain of command that the player holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Post {
    PlatoonLeader,
    BranchGeneral,
}

/// Everything a player can do. What their Post can't do is ignored, and so is everything from a
/// Platoon Leader who has fallen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Run this way until told otherwise. No direction means stop.
    Walk(Spot),
    Shoot(Spot),
    SendSquad(usize, Spot),
    CallSquad(usize),
    /// Whether this squad keeps down instead of shooting.
    KeepDown(usize, bool),
    /// Sends two men of this squad after the nearest tank.
    HuntTank(usize),
    /// Answers the Order that counts, which also confirms it.
    Answer(Answer),
    /// Writes whatever the player likes, true or not. If it goes on foot, this many runners take it.
    Report {
        news: News,
        runners: usize,
    },
    GiveOrder(Task),
    SendReserve,
    SendEngineers,
}

/// The whole state of one War. It moves forward only in fixed steps, so the same seed and commands
/// always give the same War.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    post: Post,
    steps: u64,
    random: SeededRandom,
    battlefield: Battlefield,
    shelling: Shelling,
    battle: Battle,
    links: Links,
    dispatches: Dispatches,
    /// Of whoever leads the platoon when the player doesn't.
    temperament: Temperament,
    /// Picks the line in their service record that hints at it.
    service_record: u64,
    /// Whether the platoon has left the line without the player leading it.
    withdrawn: bool,
    /// When the platoon last left the line, and the Order that counted then.
    left_line: Option<(u64, Task)>,
    leader_fell_at: Option<u64>,
    /// Whether Headquarters has caught the Platoon Leader in a lie. It then sends no more help.
    caught_lying: bool,
    ending: Option<Ending>,
}

/// Something that needs the player now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    ShellingBegan,
    AttackBegan,
    AttackBeaten,
    TankDestroyed,
    BunkerLost,
    ReserveArrived,
    EngineersArrived,
    WireCut,
    WireRepaired,
    RadioLost,
    /// The reserve brought another radio man, who picked the radio up.
    RadioRecovered,
    RunnerPresumedDead,
    OrderArrived,
    ReportDemanded,
    CaughtLying,
    LeaderFell,
    ReportArrived,
    BattleOver,
}

/// What the platoon did about its Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Obeyed,
    Improvised,
    RefusedOpenly,
    DisobeyedInSecret,
}

/// The truth about the platoon, once the day is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollCall {
    pub deed: Deed,
    /// Whether the reason for the Order was served, however it was done.
    pub reason_served: bool,
    pub lies: usize,
    /// Demands for a Report that could have been answered within the hour, but weren't.
    pub ignored_demands: usize,
}

impl War {
    pub const STEPS_PER_SECOND: u32 = 20;
    /// 10:00 on 17 December 1939, the first day of the attack on Summa, in seconds from 1970.
    const START: i64 = -948_031_200;

    pub fn new(seed: u64, post: Post) -> Self {
        Self::at(Location::SUMMA, seed, post)
    }

    pub fn at(location: Location, seed: u64, post: Post) -> Self {
        let mut random = SeededRandom::new(seed);
        let battlefield = Battlefield::generate(random.next_u64());
        let shelling = Shelling::new(&mut random);
        let battle = Battle::new(&mut random);
        let links = Links::new(location, &mut random);
        let dispatches = Dispatches::new(random.next_u64());
        let temperament = Temperament::any(&mut random);
        let service_record = random.next_u64();
        Self {
            post,
            steps: 0,
            random,
            battlefield,
            shelling,
            battle,
            links,
            dispatches,
            temperament,
            service_record,
            withdrawn: false,
            left_line: None,
            leader_fell_at: None,
            caught_lying: false,
            ending: None,
        }
    }

    pub fn command(&mut self, command: Command) {
        if self.ending.is_some() {
            return;
        }
        match self.post {
            Post::PlatoonLeader => self.command_as_leader(command),
            Post::BranchGeneral => self.command_as_general(command),
        }
    }

    fn command_as_leader(&mut self, command: Command) {
        if self.battle.leader().fallen {
            return;
        }
        match command {
            Command::Walk(direction) => self.battle.walk(direction),
            Command::Shoot(aim) => {
                self.battle.leader_shoots(aim, self.steps, &mut self.random);
            }
            Command::SendSquad(squad, spot) => self.battle.send(squad, spot),
            Command::CallSquad(squad) => self.battle.follow(squad),
            Command::KeepDown(squad, down) => self.battle.keep_down(squad, down),
            Command::HuntTank(squad) => self.battle.hunt(squad),
            Command::Answer(answer) => {
                if self.dispatches.answer != Some(answer) {
                    self.dispatches.answer = Some(answer);
                    self.report(self.truly(Claim::Received(answer)), 1);
                }
            }
            Command::Report { news, runners } => self.report(news, runners),
            Command::GiveOrder(_) | Command::SendReserve | Command::SendEngineers => {}
        }
    }

    fn command_as_general(&mut self, command: Command) {
        match command {
            Command::GiveOrder(task) => self.dispatches.give(task, self.steps),
            Command::SendReserve => self.dispatches.send_reserve(self.steps),
            Command::SendEngineers => self.dispatches.send_engineers(self.steps),
            _ => {}
        }
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        self.steps += 1;
        let now = self.steps;
        let mut alerts = Vec::new();
        let attack_ahead = self.battle.next_wave_at() == now + BARRAGE_BEFORE;
        if self.ending.is_none() && attack_ahead && self.shelling.prepare_attack(now) {
            alerts.push(Alert::ShellingBegan);
        }
        let landed = self.shelling.step(now, &mut self.random);
        if landed.as_ref().is_some_and(|shell| shell.begins) {
            alerts.push(Alert::ShellingBegan);
        }
        if self.ending.is_none() {
            self.fight(landed.map(|shell| shell.spot), &mut alerts);
            self.deliver_orders(&mut alerts);
            self.deliver_reports(&mut alerts);
            self.receive_detachments(&mut alerts);
            self.watch_the_line();
            self.ending = self.battle.ending(now >= DARK);
            if self.ending.is_some() {
                self.battle.count_the_missing();
                alerts.push(Alert::BattleOver);
            }
        }
        let general_hears =
            |alert: &Alert| matches!(alert, Alert::ReportArrived | Alert::BattleOver);
        match self.post {
            // The rest happens at the front, out of the Branch General's sight.
            Post::BranchGeneral => alerts.retain(general_hears),
            Post::PlatoonLeader => alerts.retain(|alert| *alert != Alert::ReportArrived),
        }
        alerts
    }

    /// One step of the battle, and of what it does to the links with Headquarters.
    fn fight(&mut self, shell: Option<Spot>, alerts: &mut Vec<Alert>) {
        let now = self.steps;
        let radio_worked = self.radio_works_at(now - 1);
        let mut events = self.battle.step(now, &mut self.random);
        if let Some(spot) = shell {
            events.extend(self.battle.shell_lands(spot));
            if self.links.shell_lands(spot) {
                self.dispatches.wire_is_cut(now);
                alerts.push(Alert::WireCut);
            }
        }
        for event in &events {
            match event {
                Event::AttackBegan => alerts.push(Alert::AttackBegan),
                Event::AttackBeaten => alerts.push(Alert::AttackBeaten),
                Event::LeaderFell => {
                    self.leader_fell_at = Some(now);
                    alerts.push(Alert::LeaderFell);
                }
                Event::RunnerFell(report) => self.dispatches.runner_fell(*report),
                Event::TankDestroyed => alerts.push(Alert::TankDestroyed),
                Event::BunkerLost => alerts.push(Alert::BunkerLost),
                Event::RunnerPresumedDead => alerts.push(Alert::RunnerPresumedDead),
            }
        }
        if radio_worked && !self.radio_works_at(now) {
            alerts.push(Alert::RadioLost);
        }
        if self.battle.engineers_work(self.links.cut_at) && self.links.repair() {
            alerts.push(Alert::WireRepaired);
        }
        if self.leads_itself() {
            self.lead(events.contains(&Event::AttackBeaten));
            if alerts.contains(&Alert::WireCut) && !self.battle.engineer_stands() {
                self.report(self.as_they_write(Claim::NeedEngineers), 1);
            }
        }
    }

    /// Whether the platoon acts without the player.
    fn leads_itself(&self) -> bool {
        self.post == Post::BranchGeneral || self.battle.leader().fallen
    }

    /// The platoon follows its Order as its leader's Temperament allows, but won't stay to be wiped
    /// out.
    fn lead(&mut self, attack_beaten: bool) {
        if self.withdrawn {
            return;
        }
        if self.steps.is_multiple_of(u64::from(Self::STEPS_PER_SECOND)) {
            self.battle.squads_decide();
        }
        let order = self.dispatches.order(self.steps);
        let leaves_at = match order.task {
            Task::HoldUntilNoon => Some(NOON),
            Task::Withdraw => order.arrives_at,
            Task::HoldUntilDark | Task::SendReport => None,
        };
        let leaves = leaves_at.is_some_and(|time| self.steps >= time + self.temperament.lingers());
        let (losses, finns) = (self.battle.losses(), self.battle.finns());
        if leaves || self.temperament.gives_up(losses, finns) {
            self.withdrawn = true;
            self.battle.withdraw();
            self.report(self.as_they_write(Claim::Withdrawing), 1);
        } else if attack_beaten {
            self.report(self.as_they_write(self.claim_after_an_attack()), 1);
        }
    }

    fn claim_after_an_attack(&self) -> Claim {
        let (losses, finns) = (self.battle.losses(), self.battle.finns());
        if self.temperament.asks_for_help(losses, finns) {
            Claim::NeedHelp
        } else {
            Claim::Holding
        }
    }

    /// This claim with the losses the platoon knows of.
    pub fn truly(&self, claim: Claim) -> News {
        News {
            claim,
            losses: self.battle.losses(),
        }
    }

    /// This claim as the AI Platoon Leader puts it.
    fn as_they_write(&self, claim: Claim) -> News {
        News {
            claim,
            losses: self.temperament.writes(self.battle.losses()),
        }
    }

    /// Sends a Report by the best carrier there is. On foot, it needs someone to run.
    fn report(&mut self, news: News, runners: usize) {
        let conditions = self.conditions();
        let runners = runners.min(self.battle.possible_runners());
        if conditions.carrier == Carrier::Runner && runners == 0 {
            return;
        }
        let truth = self.battle.losses();
        let false_claim = match news.claim {
            Claim::Holding => !self.battle.anyone_holds(),
            Claim::NeedEngineers => self.links.cut_at.is_none(),
            _ => false,
        };
        let is_lie = !self.leads_itself() && (false_claim || news.losses != truth);
        let killed = self
            .dispatches
            .report(news, truth, is_lie, runners, conditions);
        let report = self.dispatches.reports().len() - 1;
        let back_at = self.steps + self.links.location.runner_overdue();
        self.battle.send_runners(report, &killed, back_at);
    }

    fn conditions(&self) -> Conditions {
        Conditions {
            now: self.steps,
            carrier: self.carrier(),
            trip: self.links.location.trip(),
            shelling: self.shelling.underway(),
            attack: self.battle.attack_underway(),
        }
    }

    fn deliver_orders(&mut self, alerts: &mut Vec<Alert>) {
        if self.post == Post::PlatoonLeader
            && self.steps - self.dispatches.last_contact(self.steps) >= PATIENCE
        {
            self.dispatches.give(Task::SendReport, self.steps);
        }
        if !self.dispatches.orders_move(self.steps) {
            return;
        }
        for order in self.dispatches.move_orders(self.conditions()) {
            self.receive(order, alerts);
        }
    }

    fn receive(&mut self, order: Order, alerts: &mut Vec<Alert>) {
        let demand = order.task == Task::SendReport;
        // An old Order that was overtaken by a newer one changes nothing.
        let counts = !demand && self.dispatches.order(self.steps) == order;
        if counts {
            self.dispatches.answer = self.leads_itself().then_some(Answer::Obey);
        }
        if !self.leads_itself() {
            alerts.push(if demand {
                Alert::ReportDemanded
            } else {
                Alert::OrderArrived
            });
        } else if demand {
            let claim = if self.withdrawn {
                Claim::Withdrawing
            } else {
                self.claim_after_an_attack()
            };
            self.report(self.as_they_write(claim), 1);
        } else {
            self.report(self.as_they_write(Claim::Received(Answer::Obey)), 1);
        }
    }

    fn deliver_reports(&mut self, alerts: &mut Vec<Alert>) {
        for report in self.dispatches.arriving(self.steps) {
            alerts.push(Alert::ReportArrived);
            if self.post == Post::PlatoonLeader {
                self.headquarters_reads(&report, alerts);
            }
        }
    }

    /// With the player at the front, Headquarters decides by itself. It believes what it reads until
    /// it catches a lie, and it won't back a refusal.
    fn headquarters_reads(&mut self, report: &Report, alerts: &mut Vec<Alert>) {
        let now = self.steps;
        if !self.caught_lying && self.dispatches.exposes_a_lie(report, now) {
            self.caught_lying = true;
            alerts.push(Alert::CaughtLying);
        }
        if self.caught_lying {
            return;
        }
        let mut orders = self.dispatches.orders().iter();
        let told_to_leave =
            orders.any(|order| order.task == Task::Withdraw && !self.presumed_lost(order));
        if report.read.losses * 2 >= self.battle.finns() && !told_to_leave {
            self.dispatches.give(Task::Withdraw, now);
        }
        if self.dispatches.heard_a_refusal(now) {
            return;
        }
        match report.read.claim {
            Claim::NeedHelp if report.read.losses >= LOSSES_WORTH_A_RESERVE => {
                self.dispatches.send_reserve(now);
            }
            Claim::NeedEngineers => self.dispatches.send_engineers(now),
            _ => {}
        }
    }

    fn receive_detachments(&mut self, alerts: &mut Vec<Alert>) {
        let arrives_now = |sent: Option<crate::Detachment>| {
            sent.is_some_and(|sent| sent.arrives_at == self.steps)
        };
        let (reserve, engineers) = (
            arrives_now(self.dispatches.reserve()),
            arrives_now(self.dispatches.engineers()),
        );
        if reserve {
            let had_radio = self.radio_works_at(self.steps);
            self.battle.reserve_arrives();
            if self.withdrawn {
                self.battle.withdraw();
            }
            if self.leads_itself() {
                self.report(self.as_they_write(Claim::ReserveArrived), 1);
            }
            alerts.push(Alert::ReserveArrived);
            if !had_radio && self.radio_works_at(self.steps) {
                alerts.push(Alert::RadioRecovered);
            }
        }
        if engineers {
            self.battle.engineers_arrive();
            alerts.push(Alert::EngineersArrived);
        }
    }

    /// Notes when the platoon leaves the line, and forgets it if anyone goes back.
    fn watch_the_line(&mut self) {
        if self.battle.anyone_holds() {
            self.left_line = None;
        } else if self.left_line.is_none() && self.battle.anyone_left() {
            self.left_line = Some((self.steps, self.dispatches.order(self.steps).task));
        }
    }

    /// The truth, once the day is over.
    pub fn roll_call(&self) -> Option<RollCall> {
        self.ending?;
        let reports = self.dispatches.reports().iter();
        Some(RollCall {
            deed: self.deed(),
            reason_served: self.reason_served(),
            lies: reports.filter(|report| report.is_lie).count(),
            ignored_demands: self.ignored_demands(),
        })
    }

    fn deed(&self) -> Deed {
        let order = self.dispatches.order(self.steps);
        let left_too_early = match self.left_line {
            Some((at, Task::HoldUntilDark)) => Some(at),
            Some((at, Task::HoldUntilNoon)) if at < NOON => Some(at),
            _ => None,
        };
        let held_until = match self.left_line {
            Some((at, _)) => Some(at),
            None => self.battle.anyone_left().then_some(self.steps),
        };
        let told_to_leave_at = match order.task {
            Task::Withdraw => order.arrives_at,
            Task::HoldUntilNoon => order.arrives_at.map(|at| at.max(NOON)),
            Task::HoldUntilDark | Task::SendReport => None,
        };
        let stayed_too_long = told_to_leave_at
            .map(|told| told + TIME_TO_LEAVE)
            .filter(|latest| held_until >= Some(*latest));
        let Some(disobeyed_at) = left_too_early.or(stayed_too_long) else {
            return Deed::Obeyed;
        };
        // Whatever they answer afterwards comes too late to make it open.
        match self.dispatches.answer_before(disobeyed_at) {
            Some(Answer::Improvise) => Deed::Improvised,
            Some(Answer::Refuse) => Deed::RefusedOpenly,
            Some(Answer::Obey) | None => Deed::DisobeyedInSecret,
        }
    }

    /// Holding buys time for those behind the line, and withdrawing saves the men.
    fn reason_served(&self) -> bool {
        match self.dispatches.order(self.steps).task {
            Task::Withdraw => self.battle.losses() * 2 < self.battle.finns(),
            Task::HoldUntilNoon => self.steps >= NOON,
            Task::HoldUntilDark | Task::SendReport => self.steps >= DARK,
        }
    }

    fn ignored_demands(&self) -> usize {
        let reports = self.dispatches.reports();
        let ignored = |asked: &u64| {
            let in_time = *asked..=asked + HOUR;
            let was_there = self
                .leader_fell_at
                .is_none_or(|fell| !in_time.contains(&fell));
            let answered = reports
                .iter()
                .any(|report| in_time.contains(&report.written_at));
            *in_time.end() <= self.steps && was_there && !answered
        };
        let orders = self.dispatches.orders().iter();
        orders
            .filter(|order| order.task == Task::SendReport)
            .filter_map(|order| order.arrives_at)
            .filter(ignored)
            .count()
    }

    pub fn post(&self) -> Post {
        self.post
    }

    /// Steps taken since the War began.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        Self::unix_time_at(self.steps)
    }

    /// Local time after this many steps.
    pub fn unix_time_at(steps: u64) -> i64 {
        Self::START + (steps / u64::from(Self::STEPS_PER_SECOND)).cast_signed()
    }

    pub fn battlefield(&self) -> &Battlefield {
        &self.battlefield
    }

    pub fn battle(&self) -> &Battle {
        &self.battle
    }

    pub fn dispatches(&self) -> &Dispatches {
        &self.dispatches
    }

    /// Whether the runner with this Order should have been back by now.
    pub fn presumed_lost(&self, order: &Order) -> bool {
        let overdue_at = order.leaves_at + self.links.location.runner_overdue();
        order.arrives_at.is_none() && self.steps >= overdue_at
    }

    pub fn location(&self) -> Location {
        self.links.location
    }

    /// What would carry a Report right now.
    pub fn carrier(&self) -> Carrier {
        self.links
            .carrier(self.steps, self.battle.radio_man_stands())
    }

    pub fn radio_works(&self) -> bool {
        self.radio_works_at(self.steps)
    }

    fn radio_works_at(&self, now: u64) -> bool {
        self.links.radio_works(now, self.battle.radio_man_stands())
    }

    /// Where the telephone wire is cut, if it is.
    pub fn wire_cut_at(&self) -> Option<Spot> {
        self.links.cut_at
    }

    pub fn temperament(&self) -> Temperament {
        self.temperament
    }

    /// A number that picks the line of their service record to show.
    pub fn service_record(&self) -> u64 {
        self.service_record
    }

    /// How the day ended, or nothing while the fight goes on.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    pub fn craters(&self) -> &[Crater] {
        self.shelling.craters()
    }
}

/// How many steps a length of time in the War takes.
pub(crate) const fn steps_in(seconds: u64) -> u64 {
    seconds * War::STEPS_PER_SECOND as u64
}
