//! The player goes over to another division. The one they leave goes on like every other Sector.

use serde::{Deserialize, Serialize};

use crate::battle::{SQUADS, can_be_a_man_of};
use crate::day::DAY;
use crate::front::{Character, ENOUGH_TO_LEAD};
use crate::ranks::Held;
use crate::trace::Thing;
use crate::whole_front::Quarter;
use crate::{Commander, Front, Seat, Site, Works};

/// What waits in a division for the player, until they come back to it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct LeftBehind {
    /// Whom the player has been there.
    characters: Vec<Character>,
    pub fell_today: Vec<Seat>,
    strongpoints: Vec<(Site, Works)>,
    held: Vec<Held>,
}

impl Front {
    /// The number of the player's division, if the whole front is played.
    pub fn division(&self) -> Option<usize> {
        self.other_sectors()?.own()
    }

    /// Whether the player can become this one in this division now. Nobody goes over in the last minute of a
    /// day. The screens ask this about generals with every frame, so that never waits for the other divisions.
    pub fn can_take_in(&self, division: usize, seat: Seat) -> bool {
        let Some(others) = self.other_sectors() else {
            return false;
        };
        if others.own() == Some(division) {
            return self.can_take(seat);
        }
        let is_underway = !self.sector.is_day_over() && !others.next_meeting().is_multiple_of(DAY);
        let left = self.elsewhere.get(division);
        let is_open = is_underway && left.is_none_or(|left| !left.fell_today.contains(&seat));
        let has_men = |unit: usize, index: usize| {
            let there = others.look_at(division, |sector| {
                let company = sector.units().get(unit);
                let platoon = company.and_then(|it| it.platoons().get(index));
                platoon.is_some_and(|platoon| platoon.everyone() >= ENOUGH_TO_LEAD)
            });
            there == Some(true)
        };
        is_open
            && match seat {
                Seat::SupremeCommander => {
                    !others.rolls()[division].above.is_empty() && others.left()[division].a_platoon
                }
                Seat::ArmyGeneral => {
                    others.rolls()[division].army_general().is_some()
                        && others.left()[division].a_platoon
                }
                Seat::CorpsGeneral => {
                    others.rolls()[division].corps().is_some() && others.left()[division].a_platoon
                }
                Seat::BranchGeneral => others.left()[division].a_platoon,
                Seat::Platoon(unit, index) => has_men(unit, index),
                Seat::Squad(unit, index, squad) => squad < SQUADS && has_men(unit, index),
                Seat::Soldier(unit, index, squad, number) => {
                    squad < SQUADS && can_be_a_man_of(squad, number) && has_men(unit, index)
                }
            }
    }

    /// The player is this one in this division from now on. In another division, they are there within a
    /// minute of the War. If this one can't be played any more by then, they are someone with the same Post
    /// in the strongest platoon that has one, or the general if nobody else is left.
    pub fn take_in(&mut self, division: usize, seat: Seat) {
        assert!(self.can_take_in(division, seat), "there is someone to be");
        let Some(own) = self.division().filter(|own| *own != division) else {
            self.take(seat);
            return;
        };
        if self.is_led() {
            self.take(Seat::BranchGeneral);
        }
        self.goes_over_to(own, division, Seat::BranchGeneral);
        if seat != Seat::BranchGeneral
            && let Some(seat) = self.someone_like(seat)
        {
            self.take(seat);
        }
    }

    /// Every corps on the front and who leads it, in the order of their divisions.
    pub fn every_corps(&self) -> Vec<&Commander> {
        let mut all: Vec<&Commander> = Vec::new();
        for roll in self.rolls().iter().filter(|it| it.above.len() > 1) {
            if all.iter().all(|it| it.leads != roll.above[0].leads) {
                all.push(&roll.above[0]);
            }
        }
        all
    }

    /// A division in which the player can become the general of this corps now, if there is one. That is their
    /// own if it is under that corps. Nobody takes the one that they lead already.
    pub fn where_to_take_corps(&self, corps: &str) -> Option<usize> {
        if self.other_sectors()?.desk().corps() == Some(corps) {
            return None;
        }
        let rolls = self.rolls();
        let own = self.division();
        let all = own.into_iter().chain(0..rolls.len());
        let mut its = all.filter(|it| rolls[*it].above[0].leads == corps);
        its.find(|it| self.can_take_in(*it, Seat::CorpsGeneral))
    }

    /// A division in which the player can become a Corps General now, if they aren't one. That is their own if
    /// it is under a corps.
    pub fn where_to_take_a_corps(&self) -> Option<usize> {
        if self.seat() == Seat::CorpsGeneral {
            return None;
        }
        let all = self.division().into_iter().chain(0..self.rolls().len());
        all.into_iter()
            .find(|it| self.can_take_in(*it, Seat::CorpsGeneral))
    }

    /// This one, if the player can be them, or else someone with the same Post in the strongest platoon
    /// that has one.
    pub(crate) fn someone_like(&self, seat: Seat) -> Option<Seat> {
        if self.can_take(seat) {
            return Some(seat);
        }
        let companies = self.sector.units().iter().enumerate();
        let platoons = companies.flat_map(|(unit, company)| {
            let platoons = company.platoons().iter().enumerate();
            platoons.map(move |(index, platoon)| ((unit, index), platoon.everyone()))
        });
        let has_one = platoons.filter_map(|((unit, index), men)| {
            let squads = 0..SQUADS;
            let seat = match seat {
                Seat::SupremeCommander
                | Seat::ArmyGeneral
                | Seat::CorpsGeneral
                | Seat::BranchGeneral => None,
                Seat::Platoon(..) => Some(Seat::Platoon(unit, index)),
                Seat::Squad(..) => squads
                    .map(|squad| Seat::Squad(unit, index, squad))
                    .find(|seat| self.can_take(*seat)),
                Seat::Soldier(..) => squads
                    .filter_map(|squad| self.a_soldier_to_take((unit, index), squad))
                    .next(),
            };
            let seat = seat.filter(|seat| self.can_take(*seat))?;
            Some((men, seat))
        });
        let strongest = has_one.max_by_key(|(men, _)| *men);
        strongest.map(|(_, seat)| seat)
    }

    /// The Division General of one division becomes that of another one. A general above them only follows
    /// another one of their divisions.
    pub(crate) fn goes_over_to(&mut self, own: usize, division: usize, seat: Seat) {
        let mut others = self.others.take().expect("there are other divisions");
        self.sector.trace.is_over(Thing::PlayerTookOver);
        self.sector.real.clear();
        if !self.general_is_the_ai() {
            self.general.takes_over(&self.sector);
        }
        let left = Quarter {
            sector: self.sector.clone(),
            general: self.general.clone(),
        };
        let mut there = others.changes_places(left, division);
        there.is_automated_as(&self.sector.automation, division);
        let mut elsewhere = std::mem::take(&mut self.elsewhere);
        elsewhere.resize_with(others.sectors(), LeftBehind::default);
        elsewhere[own] = LeftBehind {
            characters: std::mem::take(&mut self.characters),
            fell_today: std::mem::take(&mut self.fell_today),
            strongpoints: std::mem::take(&mut self.strongpoints),
            held: std::mem::take(&mut self.held),
        };
        let known = std::mem::take(&mut elsewhere[division]);
        let random = self.random.clone();
        let (names, log) = (self.names, self.log.take());
        *self = Self::without_names(random, there.sector, there.general, seat);
        self.characters = known.characters;
        self.fell_today = known.fell_today;
        self.held = known.held;
        for (site, works) in known.strongpoints {
            match self.strongpoints.iter_mut().find(|(it, _)| *it == site) {
                Some((_, its)) => *its = works,
                None => self.strongpoints.push((site, works)),
            }
        }
        (self.names, self.log) = (names, log);
        self.elsewhere = elsewhere;
        self.others = Some(others);
        self.others_go_along();
        self.names_everyone();
        self.takes_a_headquarters(seat);
    }
}

#[cfg(test)]
mod tests {
    use std::mem::discriminant;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use proptest::prelude::*;

    use super::LeftBehind;
    use crate::whole_front::MEETS_EVERY;
    use crate::{
        ArmyCommand, CorpsCommand, Front, Frontier, Land, Post, Roll, Seat, Sector, SectorCommand,
        Share, SupremeCommand,
    };

    const DIVISIONS: usize = 3;

    fn front(seed: u64, own: usize, post: Post) -> Front {
        Front::of_many(seed, post, &[Land::summa(); DIVISIONS], own)
    }

    fn a_post() -> impl Strategy<Value = Post> {
        prop::sample::select(vec![
            Post::BranchGeneral,
            Post::PlatoonLeader,
            Post::SquadLeader,
            Post::Soldier,
        ])
    }

    fn a_seat() -> impl Strategy<Value = Seat> {
        let unit = 0..Land::summa().finns.companies.len();
        let one = (0..4_usize, unit, 0..crate::PLATOONS, 0..4_usize, 1..8_usize);
        one.prop_map(|(post, unit, index, squad, number)| match post {
            0 => Seat::BranchGeneral,
            1 => Seat::Platoon(unit, index),
            2 => Seat::Squad(unit, index, squad),
            _ => Seat::Soldier(unit, index, squad, number),
        })
    }

    fn men(front: &Front) -> [usize; 2] {
        let counts = |sector: &Sector| {
            let soviets = sector.soviets().iter().map(|group| group.men()).sum();
            [sector.units().iter().map(|unit| unit.men()).sum(), soviets]
        };
        let others = front.other_sectors().unwrap();
        let mut all = counts(front.sector());
        for number in 0..others.sectors() {
            let some = others.look_at(number, counts).unwrap_or_default();
            all = [all[0] + some[0], all[1] + some[1]];
        }
        all
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        #[test]
        fn the_player_is_who_they_chose_in_the_division_they_chose_within_a_minute(
            seed: u64, own in 0..DIVISIONS, to in 0..DIVISIONS, post in a_post(), seat in a_seat(),
            steps in 0..3 * MEETS_EVERY,
        ) {
            let mut front = front(seed, own, post);
            (0..steps).for_each(|_| { front.step(); });
            prop_assume!(front.can_take_in(to, seat));
            let (before, now) = (men(&front), front.sector().steps());
            front.take_in(to, seat);
            prop_assert_eq!(front.division(), Some(to));
            prop_assert_eq!(front.seat(), seat);
            let waited = front.sector().steps() - now;
            prop_assert!(waited <= MEETS_EVERY && (own != to || waited == 0));
            // Nobody is there twice, and nobody is gone. Some may fall in the last seconds.
            let after = men(&front);
            for side in 0..2 {
                prop_assert!(after[side].abs_diff(before[side]) * 20 <= before[side]);
            }
            // The War goes on everywhere.
            (0..2 * MEETS_EVERY).for_each(|_| { front.step(); });
            let others = front.other_sectors().unwrap();
            for number in (0..DIVISIONS).filter(|it| *it != to) {
                let there = others.look_at(number, Sector::steps);
                prop_assert_eq!(there, Some(others.next_meeting()));
                prop_assert!(others.next_meeting() - front.sector().steps() <= MEETS_EVERY);
            }
        }

        /// The screens ask about generals with every frame, while the other divisions are still being calculated.
        #[test]
        fn nobody_waits_to_hear_which_divisions_can_be_commanded(
            seed: u64, own in 0..DIVISIONS, fallen in 0..DIVISIONS,
        ) {
            let mut front = front(seed, own, Post::BranchGeneral);
            front.elsewhere = vec![LeftBehind::default(); DIVISIONS];
            front.elsewhere[fallen].fell_today.push(Seat::BranchGeneral);
            let goes_on = front.other_sectors().unwrap().is_held_up();
            // Whoever waits for them gets there only after this long.
            let (go_on, told) = mpsc::channel::<()>();
            let holds_up = thread::spawn(move || {
                let _ = told.recv_timeout(Duration::from_secs(5));
                drop(goes_on);
            });
            let began = Instant::now();
            let open = |to: &usize| front.can_take_in(*to, Seat::BranchGeneral);
            let open: Vec<usize> = (0..DIVISIONS).filter(open).collect();
            let can_surrender = front.can_surrender();
            let took = began.elapsed();
            drop(go_on);
            holds_up.join().unwrap();
            prop_assert!(took < Duration::from_secs(2), "{:?}", took);
            let others: Vec<usize> = (0..DIVISIONS).filter(|it| ![own, fallen].contains(it)).collect();
            prop_assert_eq!(open, others);
            prop_assert!(can_surrender);
        }

        #[test]
        fn whoever_cannot_be_played_is_replaced_by_someone_with_the_same_post(
            seed: u64, seat in a_seat(), fallen in prop::collection::vec(a_seat(), 0..200),
        ) {
            prop_assume!(seat != Seat::BranchGeneral);
            let mut front = front(seed, 0, Post::BranchGeneral);
            // The strongest platoon has lost its leaders, too.
            let (unit, index) = front.sector.strongest_platoon();
            front.fell_today = fallen;
            front.fell_today.push(seat);
            front.fell_today.extend([
                Seat::Platoon(unit, index),
                Seat::Squad(unit, index, 0),
                Seat::Soldier(unit, index, 1, 1),
            ]);
            let found = front.someone_like(seat);
            prop_assert!(found.is_some_and(|it| front.can_take(it)));
            prop_assert!(found.is_some_and(|it| discriminant(&it) == discriminant(&seat)));
        }

        /// Whoever was the same there may have fallen today, too.
        #[test]
        fn a_leader_goes_on_as_one_of_the_same_kind_in_another_division(
            seed: u64, own in 0..DIVISIONS, seat in a_seat(),
            fallen in prop::collection::vec(a_seat(), 0..50),
        ) {
            prop_assume!(seat != Seat::BranchGeneral);
            let mut front = front(seed, own, Post::BranchGeneral);
            front.step();
            prop_assume!(front.can_take(seat));
            front.take(seat);
            let fallen = fallen.into_iter().filter(|it| *it != Seat::BranchGeneral);
            let fell_today = fallen.chain([seat]).collect();
            let left = LeftBehind { fell_today, ..Default::default() };
            front.elsewhere = vec![left; DIVISIONS];
            prop_assert!(front.starts_over_elsewhere());
            prop_assert!(front.division() != Some(own));
            prop_assert_eq!(discriminant(&front.seat()), discriminant(&seat));
            prop_assert!(front.seat() != seat);
        }

        #[test]
        fn whoever_the_player_was_in_a_division_waits_there_for_them(
            seed: u64, own in 0..DIVISIONS, further in 1..DIVISIONS, post in a_post(), seat in a_seat(),
        ) {
            let to = (own + further) % DIVISIONS;
            let mut front = front(seed, own, post);
            front.step();
            // Someone who has fallen today can't be taken before tomorrow.
            let fallen = Seat::Platoon(1, 0);
            front.fell_today.push(fallen);
            if front.is_led() {
                front.take(Seat::BranchGeneral);
            }
            let known = front.characters.clone();
            prop_assume!(front.can_take_in(to, seat));
            front.take_in(to, seat);
            prop_assert!(front.fell_today.is_empty());
            prop_assert!(!front.can_take_in(own, fallen));
            front.take_in(own, Seat::BranchGeneral);
            prop_assert!(front.characters == known);
            prop_assert_eq!(&front.fell_today, &[fallen]);
            prop_assert!(!front.can_take_in(own, fallen));
        }
    }

    fn isthmus(seed: u64, post: Post, own: usize) -> Front {
        Front::of_many(seed, post, Land::on_the_first_day(), own)
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        /// The corps is the player's for as long as they are its general, and only where there is one.
        #[test]
        fn a_corps_is_led_only_by_its_general(
            seed: u64, own in 0..Land::on_the_first_day().len(), to in 0..Land::on_the_first_day().len(), post in a_post(), seat in a_seat(),
        ) {
            let mut front = isthmus(seed, post, own);
            let corps = |front: &Front| {
                let desk = front.other_sectors().unwrap().desk();
                desk.corps().map(str::to_owned)
            };
            let has_one = |front: &Front, division: usize| {
                front.other_sectors().unwrap().rolls()[division].above.len() > 1
            };
            prop_assert_eq!(corps(&front), None);
            prop_assert_eq!(front.can_take(Seat::CorpsGeneral), has_one(&front, own));
            prop_assert_eq!(front.can_take_in(to, Seat::CorpsGeneral), has_one(&front, to));
            front.command_corps(CorpsCommand::AskForADivision);
            prop_assert!(!front.other_sectors().unwrap().desk().waits_for_an_answer());
            prop_assume!(has_one(&front, own));
            front.take(Seat::CorpsGeneral);
            prop_assert_eq!(front.post(), Post::CorpsGeneral);
            prop_assert!(!front.can_take(Seat::CorpsGeneral) && !front.is_led());
            prop_assert!(front.general_is_the_ai());
            prop_assert_eq!(corps(&front), Some(front.sector.roll.above[0].leads.clone()));
            front.command_corps(CorpsCommand::AskForADivision);
            prop_assert!(front.other_sectors().unwrap().desk().waits_for_an_answer());
            // Companies are none of their business.
            let orders = front.sector.trace.len();
            front.command_sector(SectorCommand::SendEngineers(0));
            prop_assert_eq!(front.sector.trace.len(), orders);
            let saved = serde_json::to_string(&front).unwrap();
            let loaded: Front = serde_json::from_str(&saved).unwrap();
            prop_assert_eq!(corps(&loaded), corps(&front));
            prop_assert_eq!(loaded.seat(), front.seat());
            prop_assume!(front.can_take_in(to, seat));
            front.take_in(to, seat);
            prop_assert_eq!(front.seat(), seat);
            prop_assert_eq!(corps(&front), None);
            prop_assert!(!front.sector.is_under_the_player);
        }

        /// The army is the player's for as long as they are its general. Nobody else commands it, and the AI leads
        /// every division.
        #[test]
        fn an_army_is_led_only_by_its_general(seed: u64, own in 0..Land::on_the_first_day().len(), to in 0..Land::on_the_first_day().len(), seat in a_seat(), from_a_corps: bool) {
            let mut front = isthmus(seed, Post::BranchGeneral, own);
            let desk = |front: &Front| front.other_sectors().unwrap().army_desk().clone();
            let corps = front.rolls().iter().find_map(|it| it.corps()).unwrap().leads.clone();
            let asks = || ArmyCommand::MainEffort(Some(corps.clone()));
            if from_a_corps && front.can_take(Seat::CorpsGeneral) {
                front.take(Seat::CorpsGeneral);
            }
            let before = desk(&front);
            front.command_army(asks());
            prop_assert_eq!(&desk(&front), &before);
            prop_assert!(before.army().is_none());
            // Nobody stands between the corps in the north and the Supreme Commander.
            let has_one = |division: usize| {
                front.rolls()[division].above.last().is_some_and(|it| it.leads != Roll::supreme_commander().leads)
            };
            prop_assert_eq!(front.can_take_in(to, Seat::ArmyGeneral), has_one(to));
            prop_assert_eq!(front.can_take(Seat::ArmyGeneral), has_one(own));
            prop_assume!(has_one(own));
            front.take(Seat::ArmyGeneral);
            prop_assert_eq!(front.post(), Post::ArmyGeneral);
            prop_assert!(!front.can_take(Seat::ArmyGeneral) && !front.is_led() && !front.goes_by_itself());
            prop_assert!(front.general_is_the_ai() && !front.loses_the_post());
            let army = front.sector.roll.army().unwrap().leads.clone();
            let its = desk(&front);
            prop_assert_eq!(its.army(), Some(army.as_str()));
            prop_assert!(front.other_sectors().unwrap().desk().corps().is_none());
            let chain = front.sector.roll.chain_above();
            prop_assert!(front.is_led_in_person(&chain[..2]) && !front.is_led_in_person(&chain[..1]));
            prop_assert!(chain.len() == 2 || !front.is_led_in_person(&chain));
            let orders = front.sector.trace.len();
            front.command_sector(SectorCommand::SendEngineers(0));
            prop_assert_eq!(front.sector.trace.len(), orders, "companies are none of their business");
            front.command_army(asks());
            prop_assert_ne!(&desk(&front), &its);
            let saved = serde_json::to_string(&front).unwrap();
            let loaded: Front = serde_json::from_str(&saved).unwrap();
            prop_assert_eq!(desk(&loaded), desk(&front));
            prop_assert_eq!(loaded.seat(), front.seat());
            prop_assume!(front.can_take_in(to, seat));
            front.take_in(to, seat);
            prop_assert!(desk(&front).army().is_none() && !front.sector.is_under_the_player);
        }

        /// The player decides for the whole border only while they are the Supreme Commander. What they have decided
        /// goes on when they are someone else.
        #[test]
        fn only_the_supreme_commander_decides_for_the_whole_border(
            seed: u64, own in 0..Land::on_the_first_day().len(), to in 0..Land::on_the_first_day().len(), seat in a_seat(),
            part in prop::sample::select(Frontier::ALL.to_vec()), share in prop::sample::select(vec![Share::Nothing, Share::Less, Share::More]),
        ) {
            let mut front = isthmus(seed, Post::BranchGeneral, own);
            let desk = |front: &Front| front.other_sectors().unwrap().supreme_desk().clone();
            let before = desk(&front);
            front.command_as_supreme(SupremeCommand::ShareMen(part, share));
            prop_assert_eq!(&desk(&front), &before);
            prop_assert!(front.can_take_in(to, Seat::SupremeCommander) && front.can_take(Seat::SupremeCommander));
            front.take(Seat::SupremeCommander);
            prop_assert_eq!(front.post(), Post::SupremeCommander);
            prop_assert!(!front.can_take(Seat::SupremeCommander) && !front.is_led() && !front.goes_by_itself());
            prop_assert!(front.general_is_the_ai() && !front.loses_the_post());
            let others = front.other_sectors().unwrap();
            prop_assert!(others.desk().corps().is_none() && others.army_desk().army().is_none());
            let chain = front.sector.roll.chain_above();
            prop_assert!(front.is_led_in_person(&chain[..1]) && !front.is_led_in_person(&chain));
            let all = front.every_corps().into_iter().map(|it| it.leads.clone());
            let all: Vec<String> = all.collect();
            prop_assert!(all.iter().all(|it| desk(&front).staff().reports(it).count() == 1), "everyone has written");
            front.command_as_supreme(SupremeCommand::ShareMen(part, share));
            let decided = desk(&front);
            prop_assert_eq!(decided.men().of(part), share);
            let saved = serde_json::to_string(&front).unwrap();
            let loaded: Front = serde_json::from_str(&saved).unwrap();
            prop_assert_eq!(desk(&loaded), desk(&front));
            prop_assert_eq!(loaded.seat(), front.seat());
            prop_assume!(front.can_take_in(to, seat));
            front.take_in(to, seat);
            front.command_as_supreme(SupremeCommand::ShareMen(part, Share::Usual));
            prop_assert!(desk(&front).men() == decided.men());
        }

        /// The General of the Army goes on for as long as any division has men, whichever corps it is in.
        #[test]
        fn an_army_fights_on_without_some_of_its_divisions(seed: u64, own in 0..Land::on_the_first_day().len(), lost in 1..6_usize) {
            let mut front = isthmus(seed, Post::BranchGeneral, own);
            prop_assume!(front.can_take(Seat::ArmyGeneral));
            front.take(Seat::ArmyGeneral);
            for _ in 0..lost {
                let gone = front.division();
                front.sector.division_gives_up();
                prop_assert!(!front.leaves_a_lost_division());
                prop_assert_ne!(front.division(), gone);
                prop_assert!(front.sector.has_anyone_left());
                prop_assert_eq!(front.post(), Post::ArmyGeneral);
                prop_assert!(front.other_sectors().unwrap().army_desk().army().is_some());
            }
        }

        /// From any Post and any division, the player can lead every corps but the one that they lead already.
        #[test]
        fn a_player_can_lead_every_corps(
            seed: u64, own in 0..Land::on_the_first_day().len(), post in a_post(),
            order in prop::collection::vec(any::<prop::sample::Index>(), 1..4),
        ) {
            let mut front = isthmus(seed, post, own);
            let all: Vec<String> = front.every_corps().iter().map(|it| it.leads.clone()).collect();
            for roll in front.rolls().iter().filter(|it| it.above.len() > 1) {
                prop_assert_eq!(all.iter().filter(|it| **it == roll.above[0].leads).count(), 1);
            }
            let first = front.where_to_take_a_corps();
            prop_assert!(first.is_some_and(|it| front.can_take_in(it, Seat::CorpsGeneral)));
            prop_assert_eq!(first == Some(own), front.can_take(Seat::CorpsGeneral));
            let mut led = None;
            for which in order {
                for corps in &all {
                    prop_assert_eq!(front.where_to_take_corps(corps).is_none(), led.as_ref() == Some(corps));
                }
                let army = &front.rolls()[own].above.last().unwrap().leads;
                prop_assert_eq!(front.where_to_take_corps(army), None);
                let corps = which.get(&all);
                let Some(division) = front.where_to_take_corps(corps) else { continue };
                front.take_in(division, Seat::CorpsGeneral);
                led = Some(corps.clone());
                let its = |it: &crate::Roll| it.above.len() > 1 && it.above[0].leads == *corps;
                prop_assert_eq!(front.post(), Post::CorpsGeneral);
                prop_assert_eq!(front.where_to_take_a_corps(), None);
                prop_assert!(its(&front.sector.roll));
                let others = front.other_sectors().unwrap();
                prop_assert_eq!(others.desk().corps(), Some(corps.as_str()));
                for roll in front.rolls() {
                    prop_assert_eq!(others.desk().commands(roll), its(roll));
                }
            }
        }
    }

    proptest! {
        // Each case plays out the end of every division of a corps, which takes seconds.
        #![proptest_config(ProptestConfig { cases: 4, ..Default::default() })]

        /// A Corps General goes on with the others when one of their divisions is gone, and is the general of
        /// a division elsewhere once all of them are. Their War never goes by itself.
        #[test]
        fn a_corps_fights_on_without_one_of_its_divisions(seed: u64, own in 0..Land::on_the_first_day().len()) {
            let mut front = isthmus(seed, Post::BranchGeneral, own);
            prop_assume!(front.can_take(Seat::CorpsGeneral));
            front.take(Seat::CorpsGeneral);
            let corps = front.sector.roll.above[0].leads.clone();
            let its = front.rolls().iter().filter(|it| it.above[0].leads == corps).count();
            for left in (0..its).rev() {
                let gone = front.division();
                prop_assert!(!front.goes_by_itself());
                front.sector.division_gives_up();
                prop_assert_eq!(front.leaves_a_lost_division(), left == 0);
                prop_assert_ne!(front.division(), gone);
                prop_assert!(front.sector.has_anyone_left());
                prop_assert_eq!(front.sector.roll.above[0].leads == corps, left > 0);
                let leads = front.other_sectors().unwrap().desk().corps();
                prop_assert_eq!(leads, (left > 0).then_some(corps.as_str()));
                let post = if left > 0 { Post::CorpsGeneral } else { Post::BranchGeneral };
                prop_assert_eq!(front.post(), post);
            }
        }
    }
}
