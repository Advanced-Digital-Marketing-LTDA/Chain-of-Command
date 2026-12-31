//! Runners whom the player can watch: from Headquarters to the platoon, and between the Platoon Leader and
//! the player's squad.

use serde::{Deserialize, Serialize};

use crate::battle::{Event, Role, pace};
use crate::war::steps_in;
use crate::{Battle, Fighter, Spot};

/// How far behind the Platoon Leader a Runner from Headquarters comes into sight, in metres.
const COMES_IN_SIGHT: f32 = 60.0;
pub(crate) const RUN: f32 = pace(3.5);
/// How long he is in sight before he is there.
pub(crate) const IN_SIGHT: u64 = (COMES_IN_SIGHT / RUN) as u64;
/// He has reached someone this close, in metres.
const HANDS_OVER: f32 = 3.0;
/// How long someone who has brought an Order waits for a Report to take back.
const WAITS: u64 = steps_in(30);

/// What a Runner on the Battlefield carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Message {
    /// The Orders that Headquarters wrote at this time.
    FromHeadquarters(u64),
    /// The Order to the player's squad with this number, counted from 0.
    ToTheSquad(usize),
    /// The same for a Report from it.
    ToThePlatoon(usize),
}

/// A Runner's way with a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Delivery {
    message: Message,
    delivered_at: Option<u64>,
}

impl Delivery {
    fn of(message: Message) -> Option<Self> {
        Some(Self {
            message,
            delivered_at: None,
        })
    }

    fn waits_for_a_report(self) -> bool {
        matches!(self.message, Message::ToTheSquad(_)) && self.delivered_at.is_some()
    }
}

impl Battle {
    /// A Runner with these Orders from Headquarters comes into sight behind the platoon.
    pub(crate) fn a_runner_comes(&mut self, written_at: u64, now: u64) {
        let leader = self.leader().spot;
        let from = self.on_the_ground(Spot::new(leader.x, leader.z + COMES_IN_SIGHT));
        let mut runner = Fighter::new(Role::Runner, from, now);
        runner.delivery = Delivery::of(Message::FromHeadquarters(written_at));
        self.fighters.push(runner);
    }

    /// Nobody watches the platoon any more. Returns when the Orders were written that a Runner in sight
    /// still carries.
    pub(crate) fn runners_leave_sight(&mut self) -> Vec<u64> {
        let coming = |man: &Fighter| man.role == Role::Runner && !man.fallen;
        let written = |man: &Fighter| match man.delivery?.message {
            Message::FromHeadquarters(at) if man.delivery?.delivered_at.is_none() => Some(at),
            _ => None,
        };
        let men = self.fighters.iter().filter(|man| coming(man));
        let orders = men.filter_map(written).collect();
        self.fighters.retain(|man| !coming(man));
        orders
    }

    /// The Platoon Leader sends a man to the player's squad. Returns whether there is anyone to send.
    pub(crate) fn sends_to_the_squad(&mut self, order: usize) -> bool {
        let free = |man: &Fighter| man.can_run() && man.role.squad() != self.led;
        let runner = |man: &Fighter| free(man) && man.role == Role::PlatoonRunner;
        let from = self.leader().spot;
        let runner = self.nearest_of(from, runner);
        let runner = runner.or_else(|| self.nearest_of(from, free));
        self.sets_out(runner, Message::ToTheSquad(order))
    }

    /// The player sends a man to the Platoon Leader, above all one who has come from there.
    pub(crate) fn sends_to_the_platoon(&mut self, report: usize) -> bool {
        let runner = self.next_to_the_platoon();
        self.sets_out(runner, Message::ToThePlatoon(report))
    }

    /// Who would go from the player to the Platoon Leader.
    pub(crate) fn next_to_the_platoon(&self) -> Option<usize> {
        let here = self.player().spot;
        let waits = |man: &Fighter| {
            let waits = man.delivery.is_some_and(Delivery::waits_for_a_report);
            waits && !man.fallen && !man.flees
        };
        let own = |man: &Fighter| man.can_run() && man.role.squad() == self.led;
        self.nearest_of(here, waits)
            .or_else(|| self.nearest_of(here, own))
    }

    fn sets_out(&mut self, runner: Option<usize>, message: Message) -> bool {
        if let Some(runner) = runner {
            let runner = &mut self.fighters[runner];
            (runner.delivery, runner.hunts) = (Delivery::of(message), None);
        }
        runner.is_some()
    }

    /// Nobody has to carry anything to the squad or from it any more.
    pub(crate) fn the_squads_runners_are_free(&mut self) {
        for man in &mut self.fighters {
            if man.role != Role::Runner {
                man.delivery = None;
            }
        }
    }

    /// Where a Runner goes now.
    pub(crate) fn runners_way(&self, runner: &Fighter, delivery: Delivery) -> Spot {
        match (delivery.message, delivery.delivered_at) {
            (Message::FromHeadquarters(_), Some(_)) => runner.goal,
            (Message::ToTheSquad(_), Some(_)) => runner.spot,
            (Message::ToTheSquad(_), None) => self.player().spot,
            (Message::FromHeadquarters(_) | Message::ToThePlatoon(_), _) => self.leader().spot,
        }
    }

    /// Runners hand over what they carry, go back, or fall on the way.
    pub(crate) fn messages_arrive(&mut self, now: u64, events: &mut Vec<Event>) {
        let (leader, player) = (self.leader().spot, self.player().spot);
        for man in &mut self.fighters {
            let Some(delivery) = &mut man.delivery else {
                continue;
            };
            let Some(at) = delivery.delivered_at else {
                let to = match delivery.message {
                    Message::ToTheSquad(_) => player,
                    Message::FromHeadquarters(_) | Message::ToThePlatoon(_) => leader,
                };
                if man.fallen || man.flees {
                    events.push(Event::MessageLost(delivery.message));
                    man.delivery = None;
                } else if man.spot.distance(to) <= HANDS_OVER {
                    events.push(Event::Delivered(delivery.message));
                    delivery.delivered_at = Some(now);
                    man.goal = Spot::new(man.spot.x, man.spot.z + COMES_IN_SIGHT);
                }
                continue;
            };
            let is_done = match delivery.message {
                Message::FromHeadquarters(_) => false,
                Message::ToTheSquad(_) => now >= at + WAITS,
                Message::ToThePlatoon(_) => true,
            };
            if is_done || man.fallen {
                man.delivery = None;
            }
        }
        self.fighters
            .retain(|man| man.role != Role::Runner || man.fallen || man.spot != man.goal);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::SeededRandom;

    const SQUAD: usize = 1;

    /// The player leads the middle squad, this far from the Platoon Leader.
    fn led(away: f32) -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.is_led_in_person(SQUAD, None);
        let player = battle.player_index();
        let z = battle.leader().spot.z;
        battle.fighters[0].spot = Spot::new(away / 2.0, z);
        battle.fighters[player].spot = Spot::new(-away / 2.0, z);
        battle
    }

    /// How things stand with a man: whether he has fallen, runs away or is the radio man, what he carries or has
    /// handed over, and where he is.
    fn man() -> impl Strategy<Value = ([bool; 3], Option<Delivery>, (i32, i32))> {
        let states = [0.3, 0.3, 0.1].map(prop::bool::weighted);
        let delivery = (message(), any::<bool>()).prop_map(|(message, delivered)| Delivery {
            message,
            delivered_at: delivered.then_some(0),
        });
        (states, prop::option::of(delivery), (-50..50, -50..50))
    }

    proptest! {
        #[test]
        fn a_report_goes_with_the_nearest_man_who_can_bring_it(men in prop::collection::vec(man(), 60)) {
            let mut battle = led(100.0);
            let player = battle.player_index();
            for (man, ([fallen, flees, radio_man], delivery, (x, z))) in battle.fighters.iter_mut().zip(men) {
                if man.by_hand {
                    continue;
                }
                (man.fallen, man.flees, man.radio_man) = (fallen, flees, radio_man);
                man.spot = Spot::new(x as f32, z as f32);
                man.delivery = delivery;
            }
            let here = battle.fighters[player].spot;
            let up = |man: &&Fighter| !man.fallen && !man.flees && !man.by_hand;
            let away = |man: &Fighter| man.spot.distance(here);
            let men = || battle.fighters.iter().filter(up);
            let has_brought_an_order = |man: &&Fighter| {
                let delivery = man.delivery.filter(|it| it.delivered_at.is_some());
                delivery.is_some_and(|it| matches!(it.message, Message::ToTheSquad(_)))
            };
            let waiting = men().filter(has_brought_an_order).map(away).min_by(f32::total_cmp);
            let own = men().filter(|man| man.role == Role::Finn(SQUAD) && !man.radio_man && man.delivery.is_none());
            let nearest = waiting.or_else(|| own.map(away).min_by(f32::total_cmp));
            let before = battle.clone();
            prop_assert_eq!(battle.sends_to_the_platoon(7), nearest.is_some());
            let changed = before.fighters.iter().zip(&battle.fighters).filter(|(was, is)| was != is);
            let sent: Vec<_> = changed.map(|(was, is)| (was, is.delivery)).collect();
            let Some(nearest) = nearest else {
                prop_assert!(sent.is_empty());
                return Ok(());
            };
            prop_assert_eq!(sent.len(), 1);
            let (who, delivery) = sent[0];
            prop_assert!(up(&who) && has_brought_an_order(&who) == waiting.is_some());
            prop_assert_eq!(away(who), nearest);
            prop_assert_eq!(delivery, Delivery::of(Message::ToThePlatoon(7)));
        }
    }

    fn spot() -> impl Strategy<Value = Spot> {
        (-120..=120_i32, -60..=60_i32).prop_map(|(x, z)| Spot::new(x as f32 / 4.0, z as f32 / 4.0))
    }

    fn message() -> impl Strategy<Value = Message> {
        (0..3, 0..9_u64).prop_map(|(kind, number)| match kind {
            0 => Message::FromHeadquarters(number),
            1 => Message::ToTheSquad(number as usize),
            _ => Message::ToThePlatoon(number as usize),
        })
    }

    /// Whom a message is for, and who carries it.
    fn from_and_to(battle: &Battle, message: Message) -> (Role, Spot) {
        let (leader, player) = (battle.leader().spot, battle.player().spot);
        match message {
            Message::FromHeadquarters(_) => (Role::Runner, leader),
            Message::ToTheSquad(_) => (Role::PlatoonRunner, player),
            Message::ToThePlatoon(_) => (Role::Finn(SQUAD), leader),
        }
    }

    proptest! {
        #[test]
        fn a_message_is_handed_over_once_he_is_there_or_lost_with_him(
            message in message(), away in (-16..=16_i32, prop_oneof![Just(0), -16..=16_i32]),
            [fallen, flees, delivered] in [0.2, 0.2, 0.5].map(prop::bool::weighted),
            ago in prop_oneof![Just(0), Just(WAITS - 1), Just(WAITS), 0..2 * WAITS],
        ) {
            const NOW: u64 = 10_000;
            let mut battle = led(100.0);
            let (role, to) = from_and_to(&battle, message);
            let spot = Spot::new(to.x + away.0 as f32 / 4.0, to.z + away.1 as f32 / 4.0);
            let delivery = Delivery { message, delivered_at: delivered.then_some(NOW - ago) };
            let goal = Spot::new(spot.x, spot.z + 1.0);
            let mut man = Fighter::new(role, spot, 0);
            (man.fallen, man.flees, man.goal, man.delivery) = (fallen, flees, goal, Some(delivery));
            battle.fighters.push(man);
            let (before, mut events) = (battle.fighters.clone(), Vec::new());
            battle.messages_arrive(NOW, &mut events);

            let is_there = spot.distance(to) <= HANDS_OVER;
            let carries = |delivered_at| Some(Delivery { message, delivered_at });
            let waits = match message {
                Message::FromHeadquarters(_) => true,
                Message::ToTheSquad(_) => ago < WAITS,
                Message::ToThePlatoon(_) => false,
            };
            let (event, after) = match (delivered, fallen || flees, is_there) {
                (false, true, _) => (Some(Event::MessageLost(message)), None),
                (false, false, true) => (Some(Event::Delivered(message)), carries(Some(NOW))),
                (false, false, false) => (None, man.delivery),
                (true, ..) => (None, man.delivery.filter(|_| waits && !fallen)),
            };
            prop_assert_eq!(events, Vec::from_iter(event));
            let mut is = *battle.fighters.last().unwrap();
            prop_assert_eq!(is.delivery, after);
            if event == Some(Event::Delivered(message)) {
                prop_assert_eq!(is.goal, Spot::new(spot.x, spot.z + COMES_IN_SIGHT));
            }
            (is.delivery, is.goal) = (man.delivery, goal);
            prop_assert_eq!(is, man);
            // Nobody else has anything to do with it.
            prop_assert_eq!(&battle.fighters[..before.len() - 1], &before[..before.len() - 1]);
        }

        #[test]
        fn runners_from_headquarters_belong_to_nobody_here(
            runners in prop::collection::vec((0..1_000_u64, any::<[bool; 2]>()), 0..5), leader in spot(),
            message in message(),
        ) {
            let mut battle = led(100.0);
            battle.in_the_sector = true;
            battle.fighters[0].spot = leader;
            // Someone of the platoon is on his way too.
            battle.fighters[1].delivery = Delivery::of(message);
            let platoon = battle.fighters.clone();
            let strength = |battle: &Battle| (battle.finns(), battle.holding(), battle.losses());
            let before = strength(&battle);
            let (mut coming, mut bodies) = (Vec::new(), Vec::new());
            for (written_at, [fallen, delivered]) in runners {
                battle.a_runner_comes(written_at, 5);
                let runner = battle.fighters.last_mut().unwrap();
                prop_assert_eq!(runner.delivery, Delivery::of(Message::FromHeadquarters(written_at)));
                prop_assert_eq!(runner.role, Role::Runner);
                prop_assert_eq!(runner.spot, Spot::new(leader.x, leader.z + COMES_IN_SIGHT));
                runner.fallen = fallen;
                if delivered {
                    runner.delivery.as_mut().unwrap().delivered_at = Some(6);
                }
                if fallen {
                    bodies.push(*runner);
                } else if !delivered {
                    coming.push(written_at);
                }
            }
            prop_assert_eq!(strength(&battle), before);
            let mut free = battle.clone();
            prop_assert_eq!(battle.runners_leave_sight(), coming);
            prop_assert_eq!(&battle.fighters, &[&platoon[..], &bodies].concat());

            // Those from Headquarters go on when the squad needs no Runners any more.
            let all = free.fighters.clone();
            free.the_squads_runners_are_free();
            for (was, is) in all.iter().zip(&free.fighters) {
                let mut expected = *was;
                expected.delivery = was.delivery.filter(|_| was.role == Role::Runner);
                prop_assert_eq!(*is, expected);
            }
        }

        #[test]
        fn an_order_goes_with_the_nearest_runner_or_else_with_any_man_who_can_go(
            men in prop::collection::vec((prop::bool::weighted(0.3), prop::bool::weighted(0.3), spot()), 60),
            runners_are_there: bool,
        ) {
            let mut battle = led(100.0);
            for (man, (fallen, limps, spot)) in battle.fighters.iter_mut().skip(1).zip(men) {
                (man.fallen, man.wounds.leg, man.spot) = (fallen, limps, spot);
                man.fallen |= man.role == Role::PlatoonRunner && !runners_are_there;
                man.hunts = Some(0);
            }
            let from = battle.leader().spot;
            let away = |man: &Fighter| man.spot.distance(from);
            let men = || battle.fighters.iter().filter(|man| man.can_run());
            let nearest = |it: &dyn Fn(&Fighter) -> bool| {
                men().filter(|man| it(man)).map(away).min_by(f32::total_cmp)
            };
            let runner = nearest(&|man| man.role == Role::PlatoonRunner);
            let who = runner.or_else(|| nearest(&|man| man.role != Role::Finn(SQUAD)));
            let before = battle.clone();
            prop_assert_eq!(battle.sends_to_the_squad(7), who.is_some());
            let changed = before.fighters.iter().zip(&battle.fighters).filter(|(was, is)| was != is);
            let sent: Vec<_> = changed.collect();
            prop_assert_eq!(sent.len(), usize::from(who.is_some()));
            for (was, is) in sent {
                prop_assert!(was.can_run() && was.role != Role::Finn(SQUAD));
                prop_assert_eq!(was.role == Role::PlatoonRunner, runner.is_some());
                prop_assert_eq!(Some(away(was)), who);
                // He does nothing else on the way.
                let mut expected = *was;
                (expected.delivery, expected.hunts) = (Delivery::of(Message::ToTheSquad(7)), None);
                prop_assert_eq!(*is, expected);
            }
        }
    }

    proptest! {
        // Every case plays a minute or more.
        #![proptest_config(ProptestConfig::with_cases(ProptestConfig::default().cases.div_ceil(8)))]

        #[test]
        fn a_runner_goes_straight_there_and_whoever_is_done_goes_back(
            message in message(), away in 20..=100_i32, seed: u64,
        ) {
            let mut battle = led(away as f32);
            let random = &mut SeededRandom::new(seed);
            let strength = |battle: &Battle| (0..battle.squads()).map(|it| battle.strength(it)).collect::<Vec<_>>();
            let before = (battle.fighters.len(), strength(&battle));
            match message {
                Message::FromHeadquarters(at) => battle.a_runner_comes(at, 0),
                Message::ToTheSquad(order) => prop_assert!(battle.sends_to_the_squad(order)),
                Message::ToThePlatoon(report) => prop_assert!(battle.sends_to_the_platoon(report)),
            }
            let runner = |battle: &Battle| battle.fighters.iter().position(|man| man.delivery.is_some());
            let who = runner(&battle).unwrap();
            let (_, to) = from_and_to(&battle, message);
            let far = battle.fighters[who].spot.distance(to);
            let takes = ((far - HANDS_OVER) / RUN).max(0.0);
            let mut now = 0;
            let events = loop {
                now += 1;
                let events = battle.step(now, random);
                if !events.is_empty() {
                    break events;
                }
                prop_assert!((now as f32) < takes + 5.0, "{now} {takes}");
            };
            prop_assert_eq!(events, [Event::Delivered(message)]);
            prop_assert!(now as f32 > takes - 5.0, "{now} {takes}");
            if matches!(message, Message::FromHeadquarters(_)) {
                prop_assert!(now <= IN_SIGHT);
            }
            if matches!(message, Message::ToTheSquad(_)) {
                let there = battle.fighters[who].spot;
                for now in now + 1..now + WAITS {
                    battle.step(now, random);
                    prop_assert_eq!(battle.fighters[who].spot, there);
                }
                prop_assert_eq!(runner(&battle), Some(who));
            }
            now += WAITS + IN_SIGHT;
            for now in now..=now + IN_SIGHT {
                battle.step(now, random);
            }
            prop_assert_eq!(runner(&battle), None);
            prop_assert_eq!((battle.fighters.len(), strength(&battle)), before);
        }
    }
}
