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

    /// How things stand with a man: whether he has fallen, runs away, waits for a Report or is the radio man,
    /// and where he is.
    fn man() -> impl Strategy<Value = ([bool; 4], (i32, i32))> {
        let states = [0.3, 0.3, 0.3, 0.1].map(prop::bool::weighted);
        (states, (-50..50, -50..50))
    }

    proptest! {
        #[test]
        fn a_report_goes_with_the_nearest_man_who_can_bring_it(men in prop::collection::vec(man(), 60)) {
            let mut battle = led(100.0);
            let player = battle.player_index();
            for (man, ([fallen, flees, waits, radio_man], (x, z))) in battle.fighters.iter_mut().zip(men) {
                if man.by_hand {
                    continue;
                }
                (man.fallen, man.flees, man.radio_man) = (fallen, flees, radio_man);
                man.spot = Spot::new(x as f32, z as f32);
                let message = Message::ToTheSquad(0);
                man.delivery = waits.then_some(Delivery { message, delivered_at: Some(0) });
            }
            let here = battle.fighters[player].spot;
            let up = |man: &&Fighter| !man.fallen && !man.flees && !man.by_hand;
            let away = |man: &Fighter| man.spot.distance(here);
            let men = || battle.fighters.iter().filter(up);
            let waiting = men().filter(|man| man.delivery.is_some()).map(away).min_by(f32::total_cmp);
            let own = men().filter(|man| man.role == Role::Finn(SQUAD) && !man.radio_man);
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
            prop_assert!(up(&who) && who.delivery.is_some() == waiting.is_some());
            prop_assert_eq!(away(who), nearest);
            prop_assert_eq!(delivery, Delivery::of(Message::ToThePlatoon(7)));
        }
    }

    /// Plays until something happens to a message, and says when.
    fn until_news(battle: &mut Battle, from: u64) -> (u64, Vec<Event>) {
        for now in from.. {
            let events = battle.step(now, &mut SeededRandom::new(1));
            if !events.is_empty() {
                return (now, events);
            }
            assert!(now < from + steps_in(120), "nothing happens");
        }
        unreachable!()
    }

    fn runner(battle: &Battle) -> Option<&Fighter> {
        battle.fighters.iter().find(|man| man.delivery.is_some())
    }

    #[test]
    fn a_runner_from_headquarters_is_seen_coming_and_goes_back() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        let men = (battle.finns(), battle.holding());
        battle.a_runner_comes(77, 0);
        let away = |battle: &Battle| {
            let spot = runner(battle).unwrap().spot;
            spot.distance(battle.leader().spot)
        };
        assert_eq!(away(&battle), 60.0);
        assert_eq!((battle.finns(), battle.holding()), men);
        let (at, events) = until_news(&mut battle, 1);
        assert_eq!(events, [Event::Delivered(Message::FromHeadquarters(77))]);
        assert!(at <= IN_SIGHT && at > IN_SIGHT * 9 / 10, "{at}");
        assert!(battle.runners_leave_sight().is_empty());
        battle.a_runner_comes(78, at);
        until_news(&mut battle, at + 1);
        for now in at..at + 3 * IN_SIGHT {
            battle.step(now, &mut SeededRandom::new(1));
        }
        assert!(runner(&battle).is_none());
        assert_eq!(battle.fighters.len(), men.0);
    }

    #[test]
    fn orders_get_lost_with_the_runner_who_falls() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.a_runner_comes(77, 0);
        battle.step(1, &mut SeededRandom::new(1));
        battle.fighters.last_mut().unwrap().fallen = true;
        let lost = Event::MessageLost(Message::FromHeadquarters(77));
        assert_eq!(battle.step(2, &mut SeededRandom::new(1)), [lost]);
        assert_eq!(battle.step(3, &mut SeededRandom::new(1)), []);
        // He wasn't one of the platoon.
        assert_eq!(battle.losses(), 0);
        assert!(battle.runners_leave_sight().is_empty());
    }

    #[test]
    fn orders_on_their_way_are_known_when_the_player_looks_away() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.a_runner_comes(77, 0);
        assert_eq!(battle.runners_leave_sight(), [77]);
        assert!(runner(&battle).is_none());
    }

    #[test]
    fn whoever_brings_an_order_takes_a_report_back() {
        let mut battle = led(100.0);
        let strength = |battle: &Battle| [0, 1, 2, 3].map(|squad| battle.strength(squad));
        let before = strength(&battle);
        assert!(battle.sends_to_the_squad(0));
        let away = runner(&battle).unwrap().spot.distance(battle.player().spot);
        let role = runner(&battle).unwrap().role;
        assert_eq!(role, Role::PlatoonRunner);
        let (at, events) = until_news(&mut battle, 1);
        assert_eq!(events, [Event::Delivered(Message::ToTheSquad(0))]);
        // All but the last three metres, at 3.5 metres a second.
        let steps = (away - 3.0) / 3.5 * 20.0;
        assert!((at as f32 - steps).abs() < 5.0, "{at} {steps}");
        assert!(battle.sends_to_the_platoon(4));
        assert_eq!(runner(&battle).unwrap().role, role);
        let (_, events) = until_news(&mut battle, at + 1);
        assert_eq!(events, [Event::Delivered(Message::ToThePlatoon(4))]);
        battle.step(at + steps_in(60), &mut SeededRandom::new(1));
        assert!(runner(&battle).is_none());
        assert_eq!(strength(&battle), before);
    }

    #[test]
    fn whoever_brings_an_order_waits_half_a_minute_for_a_report() {
        let mut battle = led(100.0);
        battle.sends_to_the_squad(0);
        let (at, _) = until_news(&mut battle, 1);
        for now in at + 1..at + WAITS {
            battle.step(now, &mut SeededRandom::new(1));
            assert!(runner(&battle).is_some());
        }
        battle.step(at + WAITS, &mut SeededRandom::new(1));
        assert!(runner(&battle).is_none());
        // Now one of the player's own men has to go.
        battle.sends_to_the_platoon(0);
        assert_eq!(runner(&battle).unwrap().role, Role::Finn(SQUAD));
    }

    #[test]
    fn a_man_who_runs_away_takes_the_message_with_him() {
        let mut battle = led(100.0);
        battle.sends_to_the_platoon(3);
        let its = |man: &&mut Fighter| man.delivery.is_some();
        battle.fighters.iter_mut().find(its).unwrap().runs();
        let events = battle.step(1, &mut SeededRandom::new(1));
        assert_eq!(events, [Event::MessageLost(Message::ToThePlatoon(3))]);
    }

    #[test]
    fn nobody_is_sent_if_nobody_can_go() {
        let mut battle = led(100.0);
        for man in &mut battle.fighters {
            let squad = man.role.squad();
            man.fallen = man.role == Role::PlatoonRunner || squad.is_some_and(|its| its != SQUAD);
        }
        assert!(!battle.sends_to_the_squad(0));
        assert!(battle.sends_to_the_platoon(0));
        battle.the_squads_runners_are_free();
        assert!(runner(&battle).is_none());
    }
}
