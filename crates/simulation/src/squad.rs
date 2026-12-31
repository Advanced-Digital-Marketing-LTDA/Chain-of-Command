//! What the player answers for while they lead a squad: the Platoon Leader's Orders to it, and what it
//! reports back.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Task};
use crate::runners::Message;
use crate::trace::EventId;
use crate::war::steps_in;
use crate::{Answer, Claim, Deed, News, Relations, RollCall, SeededRandom, Site, Spot, Verdict};

/// How loud a shout is this close, and how it fades: 6 dB each time the distance doubles.
const SHOUT: f32 = 60.0;
const SHOUT_AT: f32 = 7.3;
const SILENCE: f32 = 35.0;
const GUNFIRE: f32 = 65.0;
/// How long shots are still going off after the last one.
const FIRE_LASTS: u64 = steps_in(10);
/// How long the Platoon Leader waits before sending an Order again that a Runner hasn't brought.
const SENDS_AGAIN_AFTER: u64 = steps_in(60);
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
    /// Nothing while a Runner has it, and if he never gets there.
    pub arrives_at: Option<u64>,
    /// Whether it was shouted. Otherwise a Runner takes it.
    pub shouted: bool,
    /// When it is sent again, if nobody has it.
    again_at: Option<u64>,
    /// What the trace knows it as.
    pub(crate) event: Option<EventId>,
}

/// What the player told the Platoon Leader.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SquadReport {
    pub news: News,
    pub written_at: u64,
    /// Nothing while a Runner has it, and if he never gets there.
    pub arrives_at: Option<u64>,
    pub is_lost: bool,
    pub shouted: bool,
    pub is_lie: bool,
    pub true_losses: usize,
    /// What the trace knows it as.
    pub(crate) event: Option<EventId>,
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

    pub(crate) fn of(task: Task, leaves: bool) -> Self {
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
            arrives_at: Some(now),
            shouted: true,
            again_at: None,
            event: None,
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
        let order = orders.rfind(|order| order.arrives_at.is_some_and(|at| at <= now));
        order.expect("the first one has")
    }

    /// Everything that has been said to the squad, with whatever is still on its way last.
    pub fn orders(&self) -> &[SquadOrder] {
        &self.orders
    }

    pub fn reports(&self) -> &[SquadReport] {
        &self.reports
    }

    pub(crate) fn order_is(&mut self, number: usize, event: EventId) {
        self.orders[number].event = Some(event);
    }

    pub(crate) fn report_is(&mut self, number: usize, event: EventId) {
        self.reports[number].event = Some(event);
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
    pub(crate) fn is_told(&mut self, battle: &mut Battle, leaves: bool, now: u64, noisy: bool) {
        self.orders.push(SquadOrder {
            task: SquadTask::of(battle.wanted, leaves),
            written_at: now,
            arrives_at: None,
            shouted: false,
            again_at: None,
            event: None,
        });
        self.sends_the_newest_order(battle, now, noisy);
    }

    /// The Platoon Leader shouts it, or sends a man with it.
    fn sends_the_newest_order(&mut self, battle: &mut Battle, now: u64, noisy: bool) {
        let number = self.orders.len() - 1;
        let order = &mut self.orders[number];
        order.shouted = hears(battle, now, noisy);
        order.again_at = None;
        if order.shouted {
            order.arrives_at = Some(now + 1);
        } else if !battle.sends_to_the_squad(number) {
            order.again_at = Some(now + SENDS_AGAIN_AFTER);
        }
    }

    /// A Runner has brought this.
    pub(crate) fn is_brought(&mut self, message: Message, now: u64) {
        match message {
            Message::ToTheSquad(order) => self.orders[order].arrives_at = Some(now),
            Message::ToThePlatoon(report) => self.reports[report].arrives_at = Some(now),
            Message::FromHeadquarters(_) => {}
        }
    }

    /// The Runner with this has fallen or run away.
    pub(crate) fn is_lost(&mut self, message: Message, now: u64) {
        match message {
            Message::ToTheSquad(order) => {
                self.orders[order].again_at = Some(now + SENDS_AGAIN_AFTER);
            }
            Message::ToThePlatoon(report) => self.reports[report].is_lost = true,
            Message::FromHeadquarters(_) => {}
        }
    }

    /// Tells the Platoon Leader something, true or not.
    pub(crate) fn reports_up(&mut self, news: News, battle: &mut Battle, now: u64, noisy: bool) {
        let shouted = hears(battle, now, noisy);
        // Nobody writes a Report that nobody can take.
        if !shouted && !battle.sends_to_the_platoon(self.reports.len()) {
            return;
        }
        let is_gone = self.order(now).task != SquadTask::Follow && !self.is_there(battle, now);
        let true_losses = self.losses(battle);
        let is_lie = news.losses != true_losses || news.claim == Claim::Holding && is_gone;
        self.reports.push(SquadReport {
            news,
            written_at: now,
            arrives_at: shouted.then_some(now + 1),
            is_lost: false,
            shouted,
            is_lie,
            true_losses,
            event: None,
        });
    }

    /// Whether a Report would get to the Platoon Leader at all.
    pub(crate) fn can_report(battle: &Battle, now: u64, noisy: bool) -> bool {
        hears(battle, now, noisy) || battle.next_to_the_platoon().is_some()
    }

    /// One step of the squad's Orders and Reports.
    pub(crate) fn step(&mut self, battle: &mut Battle, now: u64, noisy: bool) -> Vec<SquadNews> {
        let mut news = Vec::new();
        // Only the newest Order is worth another Runner.
        if self
            .orders
            .last()
            .is_some_and(|it| it.again_at == Some(now))
        {
            self.sends_the_newest_order(battle, now, noisy);
        }
        // The player hears an Order one step after it was given at the earliest.
        // One that was overtaken by a newer one changes nothing.
        if self.orders.len() > 1 && self.order(now).arrives_at == Some(now) {
            self.answer = None;
            self.has_time(battle, now);
            news.push(SquadNews::OrderArrived);
        }
        let mut reports = self.reports.iter();
        let asks = reports.any(|it| it.arrives_at == Some(now) && it.news.claim == Claim::NeedHelp);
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
            _ if battle.player().has_murdered => Deed::Murdered,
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

/// Whether the player and the Platoon Leader hear each other shout.
fn hears(battle: &Battle, now: u64, noisy: bool) -> bool {
    let away = battle.player().spot.distance(battle.leader().spot);
    let noisy = noisy || battle.attack_underway() || now < battle.last_fire_at + FIRE_LASTS;
    away <= earshot(noisy)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::*;
    use crate::relations::LOW;
    use crate::terrain::Point;
    use crate::{Fighter, Land, RadioHelp, Role};

    const NOW: u64 = 1_000_000;
    /// Where the Platoon Leader is, and where nobody hears him.
    const HERE: Spot = Spot { x: 0.0, z: 10.0 };
    const FAR: Spot = Spot { x: 0.0, z: 500.0 };
    const CLAIMS: [Claim; 5] = [
        Claim::Holding,
        Claim::NeedHelp,
        Claim::Withdrawing,
        Claim::NeedRadio(RadioHelp::Both),
        Claim::NeedSupplies,
    ];

    /// The player leads this squad and stands here, and nobody has fired for a long time.
    fn led(squad: usize, player: Spot) -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.is_led_in_person(squad, None);
        battle.fighters[0].spot = HERE;
        let index = battle.player_index();
        battle.fighters[index].spot = player;
        battle
    }

    fn post(battle: &Battle) -> SquadPost {
        SquadPost::new(Relations::new(1), battle, false, 0)
    }

    fn squad() -> impl Strategy<Value = usize> {
        0..4_usize
    }

    fn men_of(battle: &mut Battle, squad: usize) -> impl Iterator<Item = &mut Fighter> {
        let its = move |man: &&mut Fighter| man.role == Role::Finn(squad) && !man.by_hand;
        battle.fighters.iter_mut().filter(its)
    }

    fn spot() -> impl Strategy<Value = Spot> {
        (-800..=800, -800..=800).prop_map(|(x, z)| Spot::new(x as f32 / 4.0, z as f32 / 4.0))
    }

    fn task() -> impl Strategy<Value = Task> {
        prop_oneof![
            spot().prop_map(Task::Hold),
            spot().prop_map(Task::Attack),
            Just(Task::Follow)
        ]
    }

    /// Just before, just at, just after, or any time around this.
    fn around(at: u64) -> impl Strategy<Value = u64> {
        prop_oneof![Just(at - 1), Just(at), Just(at + 1), 0..3 * at]
    }

    fn answer() -> impl Strategy<Value = Option<Answer>> {
        prop::option::of(prop::sample::select(vec![
            Answer::Obey,
            Answer::Improvise,
            Answer::Refuse,
        ]))
    }

    /// Often about holding or help, and often without losses.
    fn news() -> impl Strategy<Value = News> {
        let claim = prop_oneof![
            Just(Claim::Holding),
            Just(Claim::NeedHelp),
            prop::sample::select(CLAIMS.to_vec())
        ];
        (claim, prop_oneof![Just(0), 0..4_usize]).prop_map(|(claim, losses)| News { claim, losses })
    }

    fn message(number: usize) -> impl Strategy<Value = Message> {
        prop_oneof![
            (0..number).prop_map(Message::ToTheSquad),
            (0..number).prop_map(Message::ToThePlatoon),
            (0..number as u64).prop_map(Message::FromHeadquarters),
        ]
    }

    /// Who is on his way with something.
    fn on_their_way(battle: &Battle) -> BTreeSet<usize> {
        let men = battle.fighters.iter().enumerate();
        men.filter(|(_, man)| man.delivery.is_some())
            .map(|(index, _)| index)
            .collect()
    }

    fn event(number: u32) -> EventId {
        serde_json::from_value(number.into()).unwrap()
    }

    /// A Report that arrives then, if it does.
    fn report(news: News, arrives_at: Option<u64>) -> SquadReport {
        SquadReport {
            news,
            written_at: 0,
            arrives_at,
            is_lost: false,
            shouted: false,
            is_lie: false,
            true_losses: 0,
            event: None,
        }
    }

    proptest! {
        /// A shout fades by 6 dB each time the distance doubles, until it is as loud as everything else.
        #[test]
        fn a_shout_is_heard_as_far_as_it_is_louder_than_everything_else(noisy: bool, times in 1..=4_000) {
            let away = SHOUT_AT * times as f32 / 100.0;
            let loud = SHOUT - 20.0 * (away / SHOUT_AT).log10();
            let over_it = loud - if noisy { GUNFIRE } else { SILENCE };
            prop_assert!(over_it.abs() < 0.01 || (away < earshot(noisy)) == (over_it > 0.0));
            prop_assert!(earshot(true) < earshot(false));
        }

        #[test]
        fn whoever_is_near_enough_hears_a_shout_and_shots_drown_it_for_a_while(
            squad in squad(),
            away in prop_oneof![
                Just(earshot(true)), Just(earshot(false)), (0..=40).prop_map(|it| it as f32 / 4.0),
                (0..=800).prop_map(|it| it as f32 / 4.0),
            ],
            along: bool, noisy in prop::bool::weighted(0.2), attacked in prop::bool::weighted(0.2),
            ago in around(FIRE_LASTS),
        ) {
            let to = if along { Spot::new(away, 0.0) } else { Spot::new(0.0, away) };
            let mut battle = led(squad, to);
            battle.fighters[0].spot = Spot::new(0.0, 0.0);
            battle.last_fire_at = NOW - ago;
            battle.wave_fighting = attacked;
            let is_loud = noisy || attacked || ago < FIRE_LASTS;
            prop_assert_eq!(hears(&battle, NOW, noisy), away <= earshot(is_loud));
        }

        #[test]
        fn an_order_keeps_the_place_it_is_about(task in task(), leaves: bool) {
            let order = SquadTask::of(task, leaves);
            prop_assert_eq!(order.place(), task.place());
            prop_assert_eq!(matches!(order, SquadTask::Withdraw(_)), leaves && task.place().is_some());
            prop_assert_eq!(order.as_task(), task.place().map_or(Task::Follow, Task::Hold));
        }

        /// Whoever fell before is no loss of the player's, and neither is anyone in another squad.
        #[test]
        fn the_player_answers_for_those_who_fall_while_they_lead(
            squad in squad(), task in task(), leaves: bool, now in 0..NOW,
            fates in prop::collection::vec(0..3, 40),
        ) {
            let mut battle = led(squad, HERE);
            battle.wanted = task;
            for (man, fate) in battle.fighters.iter_mut().zip(&fates) {
                man.fallen = *fate == 0 && !man.by_hand;
            }
            let post = SquadPost::new(Relations::new(1), &battle, leaves, now);
            prop_assert_eq!(post.losses(&battle), 0);
            let mut losses = 0;
            for (man, fate) in battle.fighters.iter_mut().zip(&fates) {
                if *fate == 1 && !man.by_hand {
                    man.fallen = true;
                    losses += usize::from(man.role == Role::Finn(squad));
                }
            }
            prop_assert_eq!(post.losses(&battle), losses);
            // They know the Order it has.
            let order = post.order(now);
            prop_assert_eq!((order.task, order.arrives_at), (SquadTask::of(task, leaves), Some(now)));
            prop_assert_eq!((post.orders().len(), post.reports().len(), post.answer()), (1, 0, None));
        }

        /// However they come in, the newest that is there counts, and only one that begins to count asks for
        /// a new answer.
        #[test]
        fn the_newest_order_that_has_arrived_counts(
            squad in squad(), arrivals in prop::collection::vec(prop::option::of(0..6_u64), 0..4),
            answer in answer(), now in prop_oneof![Just(0), 0..6_u64],
        ) {
            let mut battle = led(squad, HERE);
            let mut post = post(&battle);
            post.answer = answer;
            for (number, arrives_at) in arrivals.iter().enumerate() {
                let task = SquadTask::Hold(Spot::new(number as f32, 0.0));
                post.orders.push(SquadOrder { task, arrives_at: *arrives_at, ..post.orders[0] });
            }
            let there = |at: &Option<u64>| at.is_some_and(|at| at <= now);
            let counts = arrivals.iter().rposition(there).map_or(0, |number| number + 1);
            prop_assert_eq!(post.order(now), &post.orders()[counts]);
            let has_come = !arrivals.is_empty() && post.orders()[counts].arrives_at == Some(now);
            let news = post.step(&mut battle, now, false);
            prop_assert_eq!(news, if has_come { vec![SquadNews::OrderArrived] } else { vec![] });
            prop_assert_eq!(post.answer(), if has_come { None } else { answer });
        }

        /// A shout is there at once. Otherwise one man takes it, or it is sent again later.
        #[test]
        fn an_order_is_shouted_or_sent_with_a_runner_or_sent_again(
            squad in squad(), is_near: bool, noisy: bool, task in task(), leaves: bool,
            has_men: bool, before in 1..4_usize,
        ) {
            let mut battle = led(squad, if is_near { Spot::new(1.0, HERE.z) } else { FAR });
            let mut post = post(&battle);
            post.orders = vec![post.orders[0]; before];
            battle.wanted = task;
            for man in &mut battle.fighters {
                man.fallen = !has_men && !man.by_hand;
            }
            let known = post.orders().to_vec();
            post.is_told(&mut battle, leaves, NOW, noisy);
            let (new, old) = post.orders().split_last().unwrap();
            prop_assert_eq!(old, known);
            prop_assert_eq!((new.task, new.written_at), (SquadTask::of(task, leaves), NOW));
            prop_assert_eq!(new.shouted, is_near);
            prop_assert_eq!(new.arrives_at, is_near.then_some(NOW + 1));
            prop_assert_eq!(on_their_way(&battle).len(), usize::from(!is_near && has_men));
            let again_at = NOW + SENDS_AGAIN_AFTER;
            prop_assert_eq!(new.again_at, (!is_near && !has_men).then_some(again_at));
        }

        /// It takes the Platoon Leader a while to find out, and an Order that has been overtaken isn't
        /// worth another man.
        #[test]
        fn only_the_newest_order_is_sent_again_and_only_once(
            squad in squad(), orders in 1..4_usize, lost in 0..4_usize, is_near: bool,
            later in around(SENDS_AGAIN_AFTER),
        ) {
            let mut battle = led(squad, FAR);
            let mut post = post(&battle);
            for number in 0..orders {
                post.is_told(&mut battle, false, number as u64, false);
            }
            let lost = 1 + lost % orders;
            post.is_lost(Message::ToTheSquad(lost), NOW);
            battle.the_squads_runners_are_free();
            if is_near {
                let player = battle.player_index();
                battle.fighters[player].spot = HERE;
            }
            let known = post.orders().to_vec();
            post.step(&mut battle, NOW + later, false);
            let is_sent = lost == orders && later == SENDS_AGAIN_AFTER;
            prop_assert_eq!(on_their_way(&battle).len(), usize::from(is_sent && !is_near));
            let newest = post.orders()[orders];
            prop_assert_eq!(newest.arrives_at, (is_sent && is_near).then_some(NOW + later + 1));
            prop_assert_eq!(&post.orders()[..orders], &known[..orders]);
            prop_assert_eq!(newest.again_at, if is_sent { None } else { known[orders].again_at });
        }

        #[test]
        fn a_runner_changes_only_what_he_carries(message in message(3), number in 0..3_usize, id in 0..9_u32) {
            let battle = led(0, FAR);
            let mut before = post(&battle);
            before.orders = vec![SquadOrder { arrives_at: None, ..before.orders[0] }; 3];
            before.reports = vec![report(News { claim: Claim::Holding, losses: 0 }, None); 3];
            let (mut brought, mut lost) = (before.clone(), before.clone());
            brought.is_brought(message, NOW);
            lost.is_lost(message, NOW);
            let (mut there, mut gone) = (before.clone(), before.clone());
            match message {
                Message::ToTheSquad(order) => {
                    there.orders[order].arrives_at = Some(NOW);
                    gone.orders[order].again_at = Some(NOW + SENDS_AGAIN_AFTER);
                }
                Message::ToThePlatoon(report) => {
                    there.reports[report].arrives_at = Some(NOW);
                    gone.reports[report].is_lost = true;
                }
                Message::FromHeadquarters(_) => {}
            }
            prop_assert_eq!((brought, lost), (there, gone));
            // The same goes for what the trace knows it as.
            let mut known = before.clone();
            known.order_is(number, event(id));
            known.report_is(number, event(id + 1));
            before.orders[number].event = Some(event(id));
            before.reports[number].event = Some(event(id + 1));
            prop_assert_eq!(known, before);
        }

        /// Nobody writes a Report that nobody can take, and a wrong one is a lie whether anyone hears it.
        #[test]
        fn a_report_says_what_the_player_says_and_is_a_lie_if_it_is_untrue(
            squad in squad(), is_near: bool, has_men: bool, noisy: bool, news in news(), fall in prop_oneof![Just(0), 0..4_usize],
            task in prop::sample::select(vec![SquadTask::Hold(HERE), SquadTask::Withdraw(HERE), SquadTask::Follow]),
            away in prop_oneof![Just(AT_ITS_POST), (0..=800).prop_map(|it| it as f32 / 4.0)],
        ) {
            let mut battle = led(squad, HERE);
            let mut post = post(&battle);
            post.orders[0].task = task;
            for man in men_of(&mut battle, squad).take(if has_men { fall } else { 99 }) {
                man.fallen = true;
            }
            let fallen = battle.fallen_in(squad);
            for man in &mut battle.fighters[1..] {
                if man.role == Role::Finn(squad) {
                    man.spot = Spot::new(HERE.x + away, HERE.z);
                }
            }
            // The Platoon Leader may be next to the player or out of sight, wherever the squad has to be.
            let player = battle.player().spot;
            battle.fighters[0].spot = if is_near { player } else { FAR };
            let is_taken = is_near || has_men;
            prop_assert_eq!(SquadPost::can_report(&battle, NOW, noisy), is_taken);
            post.reports_up(news, &mut battle, NOW, noisy);
            prop_assert_eq!(post.reports().len(), usize::from(is_taken));
            prop_assert_eq!(on_their_way(&battle).len(), usize::from(has_men && !is_near));
            let is_gone = task != SquadTask::Follow && away > AT_ITS_POST;
            if let Some(report) = post.reports().first() {
                let is_lie = news.losses != fallen || news.claim == Claim::Holding && is_gone;
                prop_assert_eq!((report.news, report.written_at, report.is_lost), (news, NOW, false));
                prop_assert_eq!((report.is_lie, report.true_losses), (is_lie, fallen));
                prop_assert_eq!((report.shouted, report.arrives_at), (is_near, is_near.then_some(NOW + 1)));
            }
            // Whoever says that they hold, with the right losses, only lies about where the squad is.
            let holds = News { claim: Claim::Holding, losses: fallen };
            battle.fighters[0].spot = player;
            post.reports_up(holds, &mut battle, NOW, noisy);
            prop_assert_eq!(post.reports().last().unwrap().is_lie, is_gone);
        }

        #[test]
        fn men_come_once_when_a_plea_for_help_arrives(
            squad in squad(), reports in prop::collection::vec((news(), prop_oneof![Just(Some(NOW)), prop::option::of(NOW - 1..=NOW + 1)]), 0..4),
            standing in prop_oneof![Just(LOW), Just(LOW - 1), 0..=100], fall in prop_oneof![Just(0), 0..7_usize],
        ) {
            let mut battle = led(squad, HERE);
            let mut post = post(&battle);
            post.relations.standing = standing;
            post.reports = reports.iter().map(|(news, at)| report(*news, *at)).collect();
            for man in men_of(&mut battle, squad).take(fall) {
                man.fallen = true;
            }
            let has_come = |(news, at): &(News, Option<u64>)| news.claim == Claim::NeedHelp && *at == Some(NOW);
            let is_heard = reports.iter().any(has_come) && standing >= LOW;
            let mut helped = battle.clone();
            let men = if is_heard { helped.is_helped(squad) } else { 0 };
            let before = battle.strength(squad);
            let news = post.step(&mut battle, NOW, false);
            prop_assert_eq!(news, if men > 0 { vec![SquadNews::HelpArrived] } else { vec![] });
            prop_assert_eq!(battle.strength(squad), before + men);
        }

        /// It has time to set out and to get there. After that, what the player had answered by the time it
        /// wasn't there decides what it is, until the squad comes back.
        #[test]
        fn a_squad_that_isnt_where_it_was_told_to_be_disobeys_as_openly_as_its_leader_said(
            squad in squad(),
            task in prop::sample::select(vec![Task::Hold(HERE), Task::Attack(HERE), Task::Follow]), leaves: bool,
            (at_first, away) in ((0..=800).prop_map(|it| it as f32 / 4.0), prop_oneof![
                Just(AT_ITS_POST), Just(WITH_THE_PLATOON), Just(AT_ITS_POST + 0.25), Just(WITH_THE_PLATOON + 0.25),
                (0..=800).prop_map(|it| it as f32 / 4.0),
            ]),
            (said, says_later) in (answer(), answer()),
            seconds in prop_oneof![Just(-1), Just(0), -200..200_i64], is_whole: bool, is_dead in prop::bool::weighted(0.1),
        ) {
            let mut battle = led(squad, HERE);
            let stands = |battle: &mut Battle, away: f32| {
                for man in &mut battle.fighters {
                    if man.role == Role::Finn(squad) {
                        man.spot = Spot::new(HERE.x, HERE.z + away);
                    }
                }
            };
            stands(&mut battle, at_first);
            battle.wanted = task;
            let mut post = SquadPost::new(Relations::new(1), &battle, leaves, NOW);
            post.answer = said;
            stands(&mut battle, away);
            for man in &mut battle.fighters {
                man.fallen |= is_dead && man.role == Role::Finn(squad);
            }
            // A metre a second and two minutes, or whatever they are.
            let has = TIME_TO_SET_OUT + steps_in((battle_metres(at_first) / HAS_TO_GO) as u64);
            let has_been = has as i64 + seconds * steps_in(1) as i64 + i64::from(!is_whole);
            let now = NOW + has_been.max(0) as u64;
            post.step(&mut battle, now, false);
            let within = if task == Task::Follow { WITH_THE_PLATOON } else { AT_ITS_POST };
            let is_away = away > within && !is_dead;
            let is_late = has_been >= has as i64 && now.is_multiple_of(steps_in(1));
            let deed = match said {
                _ if !is_away || !is_late => Deed::Obeyed,
                Some(Answer::Improvise) => Deed::Improvised,
                Some(Answer::Refuse) => Deed::RefusedOpenly,
                Some(Answer::Obey) | None => Deed::DisobeyedInSecret,
            };
            prop_assert_eq!(post.roll_call(&battle, true).deed, deed);
            // What they say afterwards is too late.
            if is_late {
                post.answer = says_later;
                post.step(&mut battle, now + steps_in(1), false);
                prop_assert_eq!(post.roll_call(&battle, true).deed, deed);
                stands(&mut battle, 0.0);
                post.step(&mut battle, now + steps_in(2), false);
                prop_assert_eq!(post.roll_call(&battle, true).deed, Deed::Obeyed);
            }
        }

        /// Whoever is told to go elsewhere has time again, and isn't blamed for where they were before.
        #[test]
        fn a_new_order_gives_the_squad_time_again(
            squad in squad(), away in 100..400_u16, said in answer(), seconds in 0..600_u64,
        ) {
            let mut battle = led(squad, HERE);
            for man in &mut battle.fighters {
                if man.role == Role::Finn(squad) {
                    man.spot = Spot::new(HERE.x, HERE.z + f32::from(away));
                }
            }
            battle.wanted = Task::Hold(HERE);
            let mut post = post(&battle);
            post.answer = said;
            post.step(&mut battle, NOW, false);
            prop_assert_ne!(post.roll_call(&battle, true).deed, Deed::Obeyed);
            post.is_told(&mut battle, true, NOW, false);
            post.is_brought(Message::ToTheSquad(1), NOW + 1);
            post.step(&mut battle, NOW + 1, false);
            prop_assert_eq!(post.roll_call(&battle, true).deed, Deed::Obeyed);
            let has = TIME_TO_SET_OUT / steps_in(1) + (f32::from(away) / HAS_TO_GO) as u64;
            post.step(&mut battle, NOW + steps_in(seconds), false);
            prop_assert_eq!(post.roll_call(&battle, true).deed == Deed::Obeyed, seconds <= has);
        }

        /// Murder is worse than anything, and men who have run weren't told to leave.
        #[test]
        fn the_worst_deed_counts_and_every_lie(
            squad in squad(), murdered: bool, run: bool, away: bool, reason_served: bool,
            lies in prop::collection::vec(any::<bool>(), 0..6),
        ) {
            let mut battle = led(squad, HERE);
            let mut post = post(&battle);
            post.left = away.then_some((NOW, Some(Answer::Refuse)));
            let honest = report(News { claim: Claim::Holding, losses: 0 }, None);
            post.reports = lies.iter().map(|is_lie| SquadReport { is_lie: *is_lie, ..honest }).collect();
            let player = battle.player_index();
            battle.fighters[player].has_murdered = murdered;
            for man in men_of(&mut battle, squad) {
                man.flees = run;
            }
            let deed = match (murdered, run, away) {
                (true, ..) => Deed::Murdered,
                (_, true, _) => Deed::MenRan,
                (.., true) => Deed::RefusedOpenly,
                _ => Deed::Obeyed,
            };
            let lies = lies.into_iter().filter(|it| *it).count();
            let expected = RollCall { deed, reason_served, lies, ignored_demands: 0 };
            prop_assert_eq!(post.roll_call(&battle, reason_served), expected);
        }

        /// The part of the squad that fell counts, and what its leader did. The dead aren't punished.
        #[test]
        fn the_day_judges_the_player_by_what_the_squad_did_and_lost(
            squad in squad(), (before, fall) in (0..4_usize, 0..10_usize), reason_served: bool, standing in 0..=100,
            lies in 0..5_usize, is_dead: bool, seed: u64,
        ) {
            let mut battle = led(squad, HERE);
            for man in men_of(&mut battle, squad).take(before) {
                man.fallen = true;
            }
            let mut post = post(&battle);
            post.relations.standing = standing;
            let lie = report(News { claim: Claim::Holding, losses: 9 }, None);
            post.reports = vec![SquadReport { is_lie: true, ..lie }; lies];
            let men = battle.strength(squad);
            let fallen = men_of(&mut battle, squad).filter(|man| !man.fallen).take(fall).map(|man| man.fallen = true).count();
            let player = battle.player_index();
            battle.fighters[player].fallen = is_dead;
            let verdict = post.is_judged(&battle, reason_served, &mut SeededRandom::new(seed));
            prop_assert_eq!(post.verdict, Some(verdict));
            if is_dead {
                prop_assert_eq!(verdict, Verdict::NOTHING);
                return Ok(());
            }
            let did = RollCall { deed: Deed::Obeyed, reason_served, lies, ignored_demands: 0 };
            let part = fallen as f32 / men as f32;
            let random = &mut SeededRandom::new(seed);
            prop_assert_eq!(verdict, post.relations.judge_leader(did, part, random));
        }

        /// The squad has to be at the same place on the map, wherever that is measured from.
        #[test]
        fn an_order_stays_about_the_same_place_on_the_map(
            tasks in prop::collection::vec((task(), any::<bool>()), 1..4),
            middles in prop::array::uniform2((1_000..5_000, 1_000..5_000, 0..=6)),
        ) {
            let [from, to] = middles.map(|(east, north, facing)| {
                let line = Point { east: east as f32, north: north as f32 };
                Site::in_the_country(Land::summa(), line, facing as f32)
            });
            let mut post = post(&led(0, HERE));
            let first = post.orders[0];
            let orders = tasks.iter().map(|(task, leaves)| SquadOrder { task: SquadTask::of(*task, *leaves), ..first });
            post.orders = orders.collect();
            let before = post.clone();
            post.is_measured_from(&from, &to);
            for (was, is) in before.orders().iter().zip(post.orders()) {
                prop_assert_eq!(std::mem::discriminant(&was.task), std::mem::discriminant(&is.task));
                if let (Some(was), Some(is)) = (was.task.place(), is.task.place()) {
                    let off = from.point(was).distance(to.point(is));
                    prop_assert!(off < 0.1, "{off}");
                }
            }
        }
    }

    fn battle_metres(away: f32) -> f32 {
        Spot::new(HERE.x, HERE.z + away).distance(HERE)
    }
}
