//! What the player answers for while they lead a squad: the Platoon Leader's Orders to it, and what it
//! reports back.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Task};
use crate::war::steps_in;
use crate::{Answer, Claim, Deed, News, Relations, RollCall, SeededRandom, Site, Spot, Verdict};

/// How loud a shout is this close, and how it fades: 6 dB each time the distance doubles.
const SHOUT: f32 = 60.0;
const SHOUT_AT: f32 = 7.3;
const SILENCE: f32 = 35.0;
const GUNFIRE: f32 = 65.0;
/// How long shots are still going off after the last one.
const FIRE_LASTS: u64 = steps_in(10);
/// Metres a second of a Runner between the platoon and its squads.
const RUNNER: f32 = 3.5;
/// The squad is where it was told to be within these many metres.
const AT_ITS_POST: f32 = 40.0;
const WITH_THE_PLATOON: f32 = 80.0;
/// Metres a second at which a squad has to get there, and how long it has on top of that.
const HAS_TO_GO: f32 = 1.0;
const TIME_TO_SET_OUT: u64 = steps_in(2 * 60);

/// What the Platoon Leader tells the player's squad to do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SquadTask {
    Hold(Spot),
    Withdraw(Spot),
    Follow,
}

/// An Order to the player's squad.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SquadOrder {
    pub task: SquadTask,
    pub written_at: u64,
    pub arrives_at: u64,
    /// Whether it was shouted. Otherwise a Runner takes it.
    pub shouted: bool,
}

/// What the player told the Platoon Leader.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SquadReport {
    pub news: News,
    pub written_at: u64,
    pub arrives_at: u64,
    pub shouted: bool,
    pub is_lie: bool,
    pub true_losses: usize,
}

/// The player as the leader of a squad.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SquadPost {
    pub(crate) relations: Relations,
    orders: Vec<SquadOrder>,
    reports: Vec<SquadReport>,
    /// What the player says to the Order that counts.
    pub(crate) answer: Option<Answer>,
    /// When the squad has to be where it was told.
    due_at: u64,
    /// Since when it isn't there, and what the player had answered by then.
    left: Option<(u64, Option<Answer>)>,
    /// How many of it had fallen when the player took over.
    fallen_before: usize,
    pub(crate) verdict: Option<Verdict>,
}

/// What happened to the squad's Orders and Reports on a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SquadNews {
    OrderArrived,
    HelpArrived,
}

impl SquadTask {
    /// Where the squad is to be, unless it follows the Platoon Leader.
    pub fn place(self) -> Option<Spot> {
        match self {
            Self::Hold(spot) | Self::Withdraw(spot) => Some(spot),
            Self::Follow => None,
        }
    }

    fn of(task: Task, leaves: bool) -> Self {
        match task.place() {
            Some(spot) if leaves => Self::Withdraw(spot),
            Some(spot) => Self::Hold(spot),
            None => Self::Follow,
        }
    }

    pub(crate) fn as_task(self) -> Task {
        self.place().map_or(Task::Follow, Task::Hold)
    }
}

impl SquadPost {
    /// The player takes the squad over with the Order it has.
    pub(crate) fn new(relations: Relations, battle: &Battle, leaves: bool, now: u64) -> Self {
        let order = SquadOrder {
            task: SquadTask::of(battle.wanted, leaves),
            written_at: now,
            arrives_at: now,
            shouted: true,
        };
        let mut post = Self {
            relations,
            orders: vec![order],
            reports: Vec::new(),
            answer: None,
            due_at: now,
            left: None,
            fallen_before: 0,
            verdict: None,
        };
        post.fallen_before = post.losses(battle);
        post.has_time(battle, now);
        post
    }

    /// How many of the squad have fallen since the player took over.
    pub fn losses(&self, battle: &Battle) -> usize {
        battle.fallen_in(battle.led.expect("the player leads a squad")) - self.fallen_before
    }

    /// The Order that counts: the newest that has arrived.
    pub fn order(&self, now: u64) -> &SquadOrder {
        let mut orders = self.orders.iter();
        let order = orders.rfind(|order| order.arrives_at <= now);
        order.expect("the first one has")
    }

    /// Everything that has been said to the squad, with whatever is still on its way last.
    pub fn orders(&self) -> &[SquadOrder] {
        &self.orders
    }

    pub fn reports(&self) -> &[SquadReport] {
        &self.reports
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        for order in &mut self.orders {
            if let SquadTask::Hold(spot) | SquadTask::Withdraw(spot) = &mut order.task {
                *spot = from.moved(*spot, to);
            }
        }
    }

    /// The Platoon Leader wants something else from the squad.
    pub(crate) fn is_told(&mut self, battle: &Battle, leaves: bool, now: u64, noisy: bool) {
        let (arrives_at, shouted) = travels(battle, now, noisy);
        // Whatever is still on its way doesn't overtake what was said before.
        let after = self.orders.iter().map(|order| order.arrives_at).max();
        self.orders.push(SquadOrder {
            task: SquadTask::of(battle.wanted, leaves),
            written_at: now,
            arrives_at: after.map_or(arrives_at, |after| arrives_at.max(after)),
            shouted,
        });
    }

    /// Tells the Platoon Leader something, true or not.
    pub(crate) fn reports_up(&mut self, news: News, battle: &Battle, now: u64, noisy: bool) {
        let (arrives_at, shouted) = travels(battle, now, noisy);
        let is_gone = self.order(now).task != SquadTask::Follow && !self.is_there(battle, now);
        let true_losses = self.losses(battle);
        let is_lie = news.losses != true_losses || news.claim == Claim::Holding && is_gone;
        self.reports.push(SquadReport {
            news,
            written_at: now,
            arrives_at,
            shouted,
            is_lie,
            true_losses,
        });
    }

    /// One step of the squad's Orders and Reports.
    pub(crate) fn step(&mut self, battle: &mut Battle, now: u64) -> Vec<SquadNews> {
        let mut news = Vec::new();
        // The player hears an Order one step after it was given at the earliest.
        if self.orders.iter().skip(1).any(|it| it.arrives_at == now) {
            self.answer = None;
            self.has_time(battle, now);
            news.push(SquadNews::OrderArrived);
        }
        let mut reports = self.reports.iter();
        let asks = reports.any(|it| it.arrives_at == now && it.news.claim == Claim::NeedHelp);
        let squad = battle.led.expect("the player leads a squad");
        if asks && self.relations.gets_help() && battle.is_helped(squad) > 0 {
            news.push(SquadNews::HelpArrived);
        }
        if now.is_multiple_of(steps_in(1)) && now >= self.due_at {
            if self.is_there(battle, now) {
                self.left = None;
            } else if self.left.is_none() {
                self.left = Some((now, self.answer));
            }
        }
        news
    }

    /// The squad has a while to get where it was told.
    fn has_time(&mut self, battle: &Battle, now: u64) {
        let there = self.goes_to(battle, now);
        let squad = battle.led.expect("the player leads a squad");
        let away = battle.middle_of(squad).map_or(0.0, |at| at.distance(there));
        self.due_at = now + steps_in((away / HAS_TO_GO) as u64) + TIME_TO_SET_OUT;
        self.left = None;
    }

    fn goes_to(&self, battle: &Battle, now: u64) -> Spot {
        let place = self.order(now).task.place();
        place.unwrap_or(battle.leader().spot)
    }

    /// Whether the squad is where the Order that counts wants it. Nobody expects it from the dead.
    fn is_there(&self, battle: &Battle, now: u64) -> bool {
        let within = match self.order(now).task {
            SquadTask::Follow => WITH_THE_PLATOON,
            SquadTask::Hold(_) | SquadTask::Withdraw(_) => AT_ITS_POST,
        };
        let there = self.goes_to(battle, now);
        let squad = battle.led.expect("the player leads a squad");
        let middle = battle.middle_of(squad);
        middle.is_none_or(|at| at.distance(there) <= within)
    }

    /// What the day does to the player. The dead aren't punished.
    pub(crate) fn is_judged(
        &mut self,
        battle: &Battle,
        reason_served: bool,
        random: &mut SeededRandom,
    ) -> Verdict {
        let squad = battle.led.expect("the player leads a squad");
        let losses = self.losses(battle);
        let men = losses + battle.strength(squad);
        let verdict = if battle.player().fallen {
            Verdict::NOTHING
        } else {
            let part = losses as f32 / men.max(1) as f32;
            let roll_call = self.roll_call(battle, reason_served);
            self.relations.judge_leader(roll_call, part, random)
        };
        self.verdict = Some(verdict);
        verdict
    }

    /// The truth about the squad so far.
    pub(crate) fn roll_call(&self, battle: &Battle, reason_served: bool) -> RollCall {
        let squad = battle.led.expect("the player leads a squad");
        let deed = match self.left {
            _ if battle.squad_has_run(squad) => Deed::MenRan,
            None => Deed::Obeyed,
            Some((_, Some(Answer::Improvise))) => Deed::Improvised,
            Some((_, Some(Answer::Refuse))) => Deed::RefusedOpenly,
            Some((_, Some(Answer::Obey) | None)) => Deed::DisobeyedInSecret,
        };
        RollCall {
            deed,
            reason_served,
            lies: self.reports.iter().filter(|it| it.is_lie).count(),
            ignored_demands: 0,
        }
    }
}

/// How far a shout carries, in metres.
pub(crate) fn earshot(noisy: bool) -> f32 {
    let noise = if noisy { GUNFIRE } else { SILENCE };
    SHOUT_AT * 10_f32.powf((SHOUT - noise) / 20.0)
}

/// When something said between the player and the Platoon Leader arrives, and whether it is shouted.
fn travels(battle: &Battle, now: u64, noisy: bool) -> (u64, bool) {
    let away = battle.player().spot.distance(battle.leader().spot);
    let noisy = noisy || battle.attack_underway() || now < battle.last_fire_at + FIRE_LASTS;
    if away <= earshot(noisy) {
        (now + 1, true)
    } else {
        (now + 1 + (away / RUNNER) as u64 * steps_in(1), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relations::Harshness;

    const SQUAD: usize = 1;

    /// The player leads the middle squad of a platoon that stands in its line.
    fn led() -> (Battle, SquadPost) {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.is_led_in_person(SQUAD, None);
        let relations = Relations {
            harshness: Harshness::Strict,
            ..Relations::new(1)
        };
        let post = SquadPost::new(relations, &battle, false, 0);
        (battle, post)
    }

    fn moves_the_squad(battle: &mut Battle, metres: f32) {
        for man in &mut battle.fighters {
            if man.role == crate::Role::Finn(SQUAD) {
                man.spot.z += metres;
            }
        }
    }

    /// Goes through these seconds.
    fn play(post: &mut SquadPost, battle: &mut Battle, seconds: std::ops::Range<u64>) {
        for step in steps_in(seconds.start)..steps_in(seconds.end) {
            post.step(battle, step);
        }
    }

    #[test]
    fn a_shout_carries_far_in_a_silent_wood_and_nowhere_near_gunfire() {
        assert!((earshot(false) - 129.8).abs() < 0.5, "{}", earshot(false));
        assert!((earshot(true) - 4.1).abs() < 0.1, "{}", earshot(true));
    }

    #[test]
    fn an_order_is_shouted_to_whoever_hears_it_and_runs_to_the_others() {
        let (mut battle, _) = led();
        let away = |battle: &mut Battle, metres: f32| {
            let player = battle.player_index();
            battle.fighters[player].spot = battle.leader().spot;
            battle.fighters[player].spot.x += metres;
        };
        away(&mut battle, 100.0);
        assert_eq!(travels(&battle, 1000, false), (1001, true));
        // 28 whole seconds at 3.5 metres a second.
        assert_eq!(travels(&battle, 1000, true), (1001 + steps_in(28), false));
        away(&mut battle, 140.0);
        assert_eq!(travels(&battle, 1000, false), (1001 + steps_in(40), false));
        away(&mut battle, 3.0);
        assert!(travels(&battle, 1000, true).1);
        // Shots are heard for ten seconds.
        away(&mut battle, 100.0);
        battle.last_fire_at = 1000;
        assert!(!travels(&battle, 999 + steps_in(10), false).1);
        assert!(travels(&battle, 1000 + steps_in(10), false).1);
    }

    #[test]
    fn a_new_order_counts_once_it_arrives_and_asks_for_a_new_answer() {
        let (mut battle, mut post) = led();
        post.answer = Some(Answer::Obey);
        battle.wanted = Task::Follow;
        post.is_told(&battle, false, 1000, false);
        assert!(matches!(post.order(1000).task, SquadTask::Hold(_)));
        assert_eq!(post.step(&mut battle, 1000), []);
        assert_eq!(post.answer(), Some(Answer::Obey));
        assert_eq!(post.step(&mut battle, 1001), [SquadNews::OrderArrived]);
        assert_eq!(
            (post.answer(), post.order(1001).task),
            (None, SquadTask::Follow)
        );
        assert_eq!(post.orders().len(), 2);
    }

    #[test]
    fn later_orders_dont_overtake_earlier_ones() {
        let (mut battle, mut post) = led();
        let player = battle.player_index();
        battle.fighters[player].spot.x += 300.0;
        post.is_told(&battle, false, 10, false);
        battle.fighters[player].spot = battle.leader().spot;
        post.is_told(&battle, true, 20, false);
        let [_, first, second] = post.orders() else {
            panic!("there are three");
        };
        assert!(!first.shouted && second.shouted);
        assert_eq!(first.arrives_at, second.arrives_at);
        assert!(matches!(second.task, SquadTask::Withdraw(_)));
    }

    #[test]
    fn a_squad_that_leaves_its_line_has_disobeyed_unless_it_said_so() {
        for (answer, deed) in [
            (None, Deed::DisobeyedInSecret),
            (Some(Answer::Obey), Deed::DisobeyedInSecret),
            (Some(Answer::Improvise), Deed::Improvised),
            (Some(Answer::Refuse), Deed::RefusedOpenly),
        ] {
            let (mut battle, mut post) = led();
            post.answer = answer;
            // It is given two minutes to be there, and forty metres.
            moves_the_squad(&mut battle, 38.0);
            play(&mut post, &mut battle, 0..200);
            assert_eq!(post.roll_call(&battle, true).deed, Deed::Obeyed);
            moves_the_squad(&mut battle, 5.0);
            play(&mut post, &mut battle, 200..202);
            // What it answers afterwards is too late.
            post.answer = Some(Answer::Refuse);
            play(&mut post, &mut battle, 202..204);
            assert_eq!(post.roll_call(&battle, true).deed, deed);
            moves_the_squad(&mut battle, -20.0);
            play(&mut post, &mut battle, 204..206);
            assert_eq!(post.roll_call(&battle, true).deed, Deed::Obeyed);
        }
    }

    #[test]
    fn a_squad_that_follows_may_be_further_away() {
        let (mut battle, mut post) = led();
        battle.wanted = Task::Follow;
        post.is_told(&battle, false, 0, false);
        play(&mut post, &mut battle, 0..1);
        moves_the_squad(&mut battle, 70.0);
        play(&mut post, &mut battle, 1..300);
        assert_eq!(post.roll_call(&battle, true).deed, Deed::Obeyed);
        moves_the_squad(&mut battle, 20.0);
        play(&mut post, &mut battle, 300..302);
        assert_eq!(post.roll_call(&battle, true).deed, Deed::DisobeyedInSecret);
    }

    #[test]
    fn every_untrue_report_is_a_lie_and_costs_standing() {
        let (mut battle, mut post) = led();
        let news = |claim, losses| News { claim, losses };
        let lies = |post: &SquadPost| post.reports().iter().filter(|it| it.is_lie).count();
        post.reports_up(news(Claim::Holding, 0), &battle, 1000, false);
        assert_eq!((lies(&post), post.reports()[0].arrives_at), (0, 1001));
        let honest = post.is_judged(&battle, true, &mut SeededRandom::new(1));
        post.reports_up(news(Claim::Holding, 2), &battle, 1001, false);
        assert_eq!((lies(&post), post.reports()[1].true_losses), (1, 0));
        let liar = post.is_judged(&battle, true, &mut SeededRandom::new(1));
        assert_eq!(honest.standing - liar.standing, 8);
        // Nobody who has left their line holds it.
        moves_the_squad(&mut battle, 60.0);
        post.reports_up(news(Claim::Holding, 0), &battle, 1002, false);
        post.reports_up(news(Claim::Withdrawing, 0), &battle, 1003, false);
        assert_eq!(lies(&post), 2);
        assert_eq!(post.roll_call(&battle, true).lies, 2);
    }

    #[test]
    fn only_those_who_fall_under_the_player_count_as_their_losses() {
        let (mut battle, _) = led();
        let falls = |battle: &mut Battle| {
            let mut men = battle.fighters.iter_mut();
            let man =
                men.find(|man| man.role == crate::Role::Finn(SQUAD) && !man.by_hand && !man.fallen);
            man.expect("there are more").fallen = true;
        };
        falls(&mut battle);
        let post = SquadPost::new(Relations::new(1), &battle, false, 0);
        assert_eq!(post.losses(&battle), 0);
        falls(&mut battle);
        assert_eq!(post.losses(&battle), 1);
    }
}
