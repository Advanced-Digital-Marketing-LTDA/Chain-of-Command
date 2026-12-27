use serde::{Deserialize, Serialize};

use crate::battle::Event;
use crate::dispatches::Task;
use crate::shelling::Shelling;
use crate::{
    Answer, Battle, Battlefield, Claim, Crater, Dispatches, Ending, News, SeededRandom, Spot,
};

const NOON: u64 = steps_in(2 * 60 * 60);
const DARK: u64 = steps_in(6 * 60 * 60);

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
    Answer(Answer),
    Report(Claim),
    GiveOrder(Task),
    SendReserve,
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
    dispatches: Dispatches,
    /// Whether the platoon has left the line without the player leading it.
    withdrawn: bool,
    ending: Option<Ending>,
}

/// Something that needs the player now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    ShellingBegan,
    AttackBegan,
    AttackBeaten,
    ReserveArrived,
    LeaderFell,
    ReportArrived,
    BattleOver,
}

impl War {
    pub const STEPS_PER_SECOND: u32 = 20;
    /// 10:00 on 17 December 1939, the first day of the attack on Summa, in seconds from 1970.
    const START: i64 = -948_031_200;

    pub fn new(seed: u64, post: Post) -> Self {
        let mut random = SeededRandom::new(seed);
        let battlefield = Battlefield::generate(random.next_u64());
        let shelling = Shelling::new(&mut random);
        let battle = Battle::new(&mut random);
        Self {
            post,
            steps: 0,
            random,
            battlefield,
            shelling,
            battle,
            dispatches: Dispatches::new(),
            withdrawn: false,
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
        let now = self.steps;
        if self.battle.leader().fallen {
            return;
        }
        match command {
            Command::Walk(direction) => self.battle.walk(direction),
            Command::Shoot(aim) => self.battle.leader_shoots(aim, now, &mut self.random),
            Command::SendSquad(squad, spot) => self.battle.send(squad, spot),
            Command::CallSquad(squad) => self.battle.follow(squad),
            Command::Answer(answer) => self.dispatches.answer = Some(answer),
            Command::Report(claim) if !self.dispatches.report_on_its_way(now) => self.report(claim),
            Command::Report(_) | Command::GiveOrder(_) | Command::SendReserve => {}
        }
    }

    fn command_as_general(&mut self, command: Command) {
        match command {
            Command::GiveOrder(task) => self.dispatches.give(task, self.steps, &mut self.random),
            Command::SendReserve => self.dispatches.send_reserve(self.steps, &mut self.random),
            _ => {}
        }
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        self.steps += 1;
        let now = self.steps;
        let mut alerts = Vec::new();
        let landed = self.shelling.step(now, &mut self.random);
        if landed.as_ref().is_some_and(|shell| shell.begins) {
            alerts.push(Alert::ShellingBegan);
        }
        if self.ending.is_none() {
            let mut events = self.battle.step(now, &mut self.random);
            events.extend(landed.and_then(|shell| self.battle.shell_lands(shell.spot)));
            alerts.extend(events.iter().map(|event| match event {
                Event::AttackBegan => Alert::AttackBegan,
                Event::AttackBeaten => Alert::AttackBeaten,
                Event::LeaderFell => Alert::LeaderFell,
            }));
            if self.leads_itself() {
                self.lead(events.contains(&Event::AttackBeaten));
            }
            self.deliver(&mut alerts);
            self.ending = self.battle.ending(now >= DARK);
            if self.ending.is_some() {
                alerts.push(Alert::BattleOver);
            }
        }
        if self.post == Post::BranchGeneral {
            // The rest happens at the front, out of the Branch General's sight.
            alerts.retain(|alert| matches!(alert, Alert::ReportArrived | Alert::BattleOver));
        }
        alerts
    }

    /// Whether the platoon acts without the player.
    fn leads_itself(&self) -> bool {
        self.post == Post::BranchGeneral || self.battle.leader().fallen
    }

    /// The platoon follows its Order, but won't stay to be wiped out.
    fn lead(&mut self, attack_beaten: bool) {
        if self.withdrawn {
            return;
        }
        let leaves = match self.dispatches.order(self.steps).task {
            Task::HoldUntilDark => false,
            Task::HoldUntilNoon => self.steps >= NOON,
            Task::Withdraw => true,
        };
        let (losses, finns) = (self.battle.losses(), self.battle.finns());
        if leaves || losses * 5 >= finns * 3 {
            self.withdrawn = true;
            self.battle.withdraw();
            self.report(Claim::Withdrawing);
        } else if attack_beaten {
            self.report(if losses * 4 >= finns {
                Claim::NeedHelp
            } else {
                Claim::Holding
            });
        }
    }

    fn report(&mut self, claim: Claim) {
        let losses = self.battle.losses();
        let news = News { claim, losses };
        self.dispatches.report(news, self.steps, &mut self.random);
    }

    fn deliver(&mut self, alerts: &mut Vec<Alert>) {
        for report in self.dispatches.arriving(self.steps) {
            alerts.push(Alert::ReportArrived);
            // With the player at the front, the Staff decides. It won't back a refusal.
            let staff_helps = self.post == Post::PlatoonLeader
                && report.read.claim == Claim::NeedHelp
                && self.dispatches.answer != Some(Answer::Refuse);
            if staff_helps {
                self.dispatches.send_reserve(self.steps, &mut self.random);
            }
        }
        if self.dispatches.reserve_arrives(self.steps) {
            self.battle.reserve_arrives();
            if self.withdrawn {
                self.battle.withdraw();
            }
            if self.leads_itself() {
                self.report(Claim::ReserveArrived);
            }
            alerts.push(Alert::ReserveArrived);
        }
        if self.post == Post::PlatoonLeader {
            alerts.retain(|alert| *alert != Alert::ReportArrived);
        }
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
