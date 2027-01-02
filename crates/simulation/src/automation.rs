//! Who acts by themselves, and who only does what the player tells them. A choice for someone counts for
//! everyone below them too, and never for anyone above. The last choice that is about someone counts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::battle::SQUADS;
use crate::unit::PLATOONS;
use crate::{Front, Roll, Seat, Sector};

/// The levels of the chain of command, from the highest to the lowest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rung {
    Supreme,
    Army,
    Corps,
    Division,
    Company,
    Platoon,
    Squad,
}

/// Someone who leads: what they lead, by its name or by its number under whoever is above them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Leader {
    Supreme,
    Army(String),
    Corps(String),
    Division(usize),
    Company(usize),
    Platoon(usize),
    Squad(usize),
}

impl Leader {
    pub fn rung(&self) -> Rung {
        match self {
            Self::Supreme => Rung::Supreme,
            Self::Army(_) => Rung::Army,
            Self::Corps(_) => Rung::Corps,
            Self::Division(_) => Rung::Division,
            Self::Company(_) => Rung::Company,
            Self::Platoon(_) => Rung::Platoon,
            Self::Squad(_) => Rung::Squad,
        }
    }
}

/// A leader and everyone above them, the highest first.
pub type Chain = Vec<Leader>;

/// Whom a choice is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Whom {
    /// The last one of these, and everyone below them.
    One(Chain),
    /// Everyone on this level, and everyone below them.
    All(Rung),
}

impl Whom {
    fn is_about(&self, chain: &[Leader]) -> bool {
        match self {
            Self::One(its) => chain.starts_with(its),
            Self::All(rung) => chain.iter().any(|it| it.rung() == *rung),
        }
    }
}

/// How some of those who lead act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixture {
    Automatic,
    Manual,
    /// Some by themselves, and others only as the player tells them.
    Mixed,
}

impl Mixture {
    fn with(self, other: Self) -> Self {
        if self == other { self } else { Self::Mixed }
    }
}

/// Every choice of the player that still counts for someone, the last one at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Automation {
    choices: Vec<(Whom, bool)>,
    /// Whether the Staffs ask for aircraft and send them on their own, whoever else is manual.
    air: bool,
    /// Whether engineers and railway crews wait until the player sends them.
    repairs_by_hand: bool,
}

impl Automation {
    /// Whether the Staffs decide about all aircraft, and not the player.
    pub fn is_air_automatic(&self) -> bool {
        self.air
    }

    pub(crate) fn choose(&mut self, whom: Whom, is_automatic: bool) {
        self.choices.retain(|(before, _)| match before {
            Whom::One(chain) => !whom.is_about(chain),
            Whom::All(_) => *before != whom,
        });
        self.choices.push((whom, is_automatic));
    }

    /// Whether everything that is broken is repaired without an Order.
    pub fn are_repairs_automatic(&self) -> bool {
        !self.repairs_by_hand
    }

    pub(crate) fn leaves_repairs_to_the_staffs(&mut self, is_automatic: bool) {
        self.repairs_by_hand = !is_automatic;
    }

    pub(crate) fn leaves_the_air_to_the_staffs(&mut self, is_automatic: bool) {
        self.air = is_automatic;
    }

    /// What the player has chosen for the last one of these, if anything.
    pub fn chosen(&self, chain: &[Leader]) -> Option<bool> {
        let mut choices = self.choices.iter().rev();
        let last = choices.find(|(whom, _)| whom.is_about(chain));
        last.map(|(_, is_automatic)| *is_automatic)
    }

    /// Whether they only do what the player tells them.
    pub(crate) fn is_manual(&self, chain: &[Leader]) -> bool {
        self.chosen(chain) == Some(false)
    }
}

impl Roll {
    /// Everyone above the general of this division, the highest first.
    pub fn chain_above(&self) -> Chain {
        let supreme = (!self.above.is_empty()).then_some(Leader::Supreme);
        let army = self.army_general().map(|it| Leader::Army(it.leads.clone()));
        let corps = self.corps().map(|it| Leader::Corps(it.leads.clone()));
        supreme.into_iter().chain(army).chain(corps).collect()
    }

    /// The general of this division, which has this number on the front, with everyone above them.
    pub fn chain(&self, division: usize) -> Chain {
        let mut chain = self.chain_above();
        chain.push(Leader::Division(division));
        chain
    }
}

impl Front {
    /// The player wants these leaders and everyone below them to act by themselves, or to do only what the
    /// player tells them. Anyone can be chosen from any Post. Other divisions hear of it within a minute.
    pub fn automates(&mut self, whom: Whom, is_automatic: bool) {
        let was_led = self.general_is_the_ai();
        let mut automation = self.sector.automation.clone();
        automation.choose(whom, is_automatic);
        self.the_division_is_automated_as(&automation);
        if !was_led && self.general_is_the_ai() {
            self.general.takes_over(&self.sector);
        }
    }

    /// The player leaves every Air Mission to the Staffs, or takes them back. It changes nothing else.
    pub fn automates_the_air(&mut self, is_automatic: bool) {
        let mut automation = self.sector.automation.clone();
        automation.leaves_the_air_to_the_staffs(is_automatic);
        self.the_division_is_automated_as(&automation);
    }

    fn the_division_is_automated_as(&mut self, automation: &Automation) {
        let number = self.sector.number;
        self.sector.is_automated_as(automation, number);
        self.repairs_wait_for_the_player();
    }

    /// Only a Division General can send crews. They find their own work under any other, whatever the player chose.
    pub(crate) fn repairs_wait_for_the_player(&mut self) {
        let by_hand = !self.sector.automation.are_repairs_automatic();
        self.sector.repairs_by_hand = by_hand && self.seat() == Seat::BranchGeneral;
    }

    /// The engineers and railway crews of the player's division find their own work, or wait until the player sends
    /// them. It changes nothing else.
    pub fn automates_repairs(&mut self, is_automatic: bool) {
        let mut automation = self.sector.automation.clone();
        automation.leaves_repairs_to_the_staffs(is_automatic);
        self.the_division_is_automated_as(&automation);
    }

    /// Whether the AI leads the player's division. While the player is its general, it does so only if they
    /// have chosen that.
    pub fn general_is_the_ai(&self) -> bool {
        let chosen = self.sector.chosen_for_the_general();
        chosen.unwrap_or(self.seat() != Seat::BranchGeneral)
    }

    /// Whether the last one of these is the player, who leads them in person.
    pub fn is_led_in_person(&self, chain: &[Leader]) -> bool {
        let mut own = self.sector.chain();
        match self.seat() {
            Seat::BranchGeneral => {
                return own == chain && self.sector.chosen_for_the_general().is_none();
            }
            Seat::CorpsGeneral => {
                let above = self.sector.roll.chain_above();
                return above == chain && self.sector.automation.chosen(chain).is_none();
            }
            seat @ (Seat::SupremeCommander | Seat::ArmyGeneral) => {
                let above = self.sector.roll.chain_above();
                let length = if seat == Seat::ArmyGeneral { 2 } else { 1 };
                return above.get(..length) == Some(chain)
                    && self.sector.automation.chosen(chain).is_none();
            }
            Seat::Platoon(unit, index) => {
                own.extend([Leader::Company(unit), Leader::Platoon(index)]);
            }
            Seat::Squad(unit, index, squad) => {
                own.extend([
                    Leader::Company(unit),
                    Leader::Platoon(index),
                    Leader::Squad(squad),
                ]);
            }
            Seat::Soldier(..) => return false,
        }
        own == chain
    }

    /// Whether the last one of these acts by themselves.
    pub fn is_automatic(&self, chain: &[Leader]) -> bool {
        !self.is_led_in_person(chain) && !self.sector.automation.is_manual(chain)
    }

    /// How everyone acts, together with those below them: one after the other, and all on each level. Whoever
    /// the player leads in person doesn't count, and nobody is told of who has nobody else.
    pub fn mixtures(&self) -> BTreeMap<Whom, Mixture> {
        let mut mixtures = BTreeMap::new();
        for chain in self.everyone_who_leads() {
            if self.is_led_in_person(&chain) {
                continue;
            }
            let acts = if self.is_automatic(&chain) {
                Mixture::Automatic
            } else {
                Mixture::Manual
            };
            for (place, leader) in chain.iter().enumerate() {
                for whom in [
                    Whom::One(chain[..=place].to_vec()),
                    Whom::All(leader.rung()),
                ] {
                    let all = mixtures.entry(whom).or_insert(acts);
                    *all = all.with(acts);
                }
            }
        }
        mixtures
    }

    /// Who commands in every division, one after the other, or in the only Sector that there is.
    pub fn rolls(&self) -> &[Roll] {
        let own = std::slice::from_ref(&self.sector.roll);
        self.other_sectors().map_or(own, |it| it.rolls())
    }

    /// Everyone who leads on the front, each with everyone above them. Whoever is above comes first.
    pub fn everyone_who_leads(&self) -> Vec<Chain> {
        let mut everyone: Vec<Chain> = Vec::new();
        for (number, roll) in self.rolls().iter().enumerate() {
            let above = roll.chain_above();
            for length in 1..=above.len() {
                if !everyone.iter().any(|it| *it == above[..length]) {
                    everyone.push(above[..length].to_vec());
                }
            }
            let mut below = vec![roll.chain(number)];
            for (rung, many) in [
                (Leader::Company as fn(usize) -> Leader, roll.companies()),
                (Leader::Platoon, PLATOONS),
                (Leader::Squad, SQUADS),
            ] {
                everyone.extend(below.iter().cloned());
                below = below
                    .iter()
                    .flat_map(|above| {
                        (0..many).map(move |it| [above.as_slice(), &[rung(it)]].concat())
                    })
                    .collect();
            }
            everyone.extend(below);
        }
        everyone
    }
}

impl Sector {
    /// Whether the player decides where the aircraft of this division's corps fly. The General of the Army
    /// decides about none, not even for a division in the army's reserve.
    pub(crate) fn has_its_aircraft_from_the_player(&self) -> bool {
        self.is_under_the_player && self.roll.corps().is_some() && !self.automation.air
    }

    /// The player's choices count here from now on. The division has this number on the front.
    pub(crate) fn is_automated_as(&mut self, automation: &Automation, division: usize) {
        self.automation = automation.clone();
        self.number = division;
        self.repairs_by_hand = false;
        let mut chain = self.roll.chain(division);
        for (number, unit) in self.units.iter_mut().enumerate() {
            chain.push(Leader::Company(number));
            unit.is_manual = automation.is_manual(&chain);
            for (index, platoon) in unit.platoons.iter_mut().enumerate() {
                chain.push(Leader::Platoon(index));
                platoon.is_manual = automation.is_manual(&chain);
                chain.pop();
            }
            chain.pop();
        }
    }

    /// The general of the division, with everyone above them.
    pub(crate) fn chain(&self) -> Chain {
        self.roll.chain(self.number)
    }

    /// What the player has chosen for its general.
    pub(crate) fn chosen_for_the_general(&self) -> Option<bool> {
        self.automation.chosen(&self.chain())
    }

    /// Whether nobody above the division gives it Orders.
    pub(crate) fn gets_nothing_from_above(&self) -> bool {
        self.automation.is_manual(&self.roll.chain_above())
    }

    /// Whether the player has chosen that the generals above it act by themselves.
    pub(crate) fn is_automatic_from_above(&self) -> bool {
        self.automation.chosen(&self.roll.chain_above()) == Some(true)
    }

    /// Whether this squad only does what the player tells it.
    pub(crate) fn is_a_manual_squad(&self, (unit, index): (usize, usize), squad: usize) -> bool {
        let mut chain = self.chain();
        chain.extend([
            Leader::Company(unit),
            Leader::Platoon(index),
            Leader::Squad(squad),
        ]);
        self.automation.is_manual(&chain)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;
    use crate::unit::Stance;
    use crate::{Alert, General, Goal, Land, Place, Post, Reason, SectorCommand, Task};

    fn a_leader(rung: usize, which: usize) -> Leader {
        let name = || ["I", "II"][which % 2].to_string();
        [
            Leader::Supreme,
            Leader::Army(name()),
            Leader::Corps(name()),
            Leader::Division(which),
            Leader::Company(which),
            Leader::Platoon(which),
            Leader::Squad(which),
        ][rung]
            .clone()
    }

    /// Few enough that many are above, below or beside each other. Some have no corps.
    fn a_chain() -> impl Strategy<Value = Chain> {
        (prop::collection::vec(0..2_usize, 1..=7), any::<bool>()).prop_map(
            |(which, has_a_corps)| {
                let chain = which
                    .iter()
                    .enumerate()
                    .map(|(rung, it)| a_leader(rung, *it));
                let is_there = |it: &Leader| has_a_corps || it.rung() != Rung::Corps;
                chain.filter(is_there).collect()
            },
        )
    }

    fn whom() -> impl Strategy<Value = Whom> {
        prop_oneof![
            a_chain().prop_map(Whom::One),
            (0..7_usize).prop_map(|rung| Whom::All(a_leader(rung, 0).rung())),
        ]
    }

    fn choices() -> impl Strategy<Value = Automation> {
        prop::collection::vec((whom(), any::<bool>()), 0..12).prop_map(|choices| {
            let mut automation = Automation::default();
            for (whom, is_automatic) in choices {
                automation.choose(whom, is_automatic);
            }
            automation
        })
    }

    proptest! {
        #[test]
        fn a_choice_counts_for_everyone_below_and_for_nobody_else(
            before in choices(), whom in whom(), is_automatic: bool, chains in prop::collection::vec(a_chain(), 1..20),
        ) {
            let mut after = before.clone();
            after.choose(whom.clone(), is_automatic);
            for chain in chains {
                let is_below = match &whom {
                    Whom::One(its) => its.iter().zip(&chain).filter(|(a, b)| a == b).count() == its.len(),
                    Whom::All(rung) => chain.iter().map(Leader::rung).any(|it| it == *rung),
                };
                let chosen = if is_below { Some(is_automatic) } else { before.chosen(&chain) };
                prop_assert_eq!(after.chosen(&chain), chosen);
            }
        }
    }

    const POSTS: [Post; 4] = [
        Post::BranchGeneral,
        Post::PlatoonLeader,
        Post::SquadLeader,
        Post::Soldier,
    ];

    /// The whole Isthmus, and one of those who lead there.
    fn a_front() -> impl Strategy<Value = (Front, Chain)> {
        let divisions = Land::on_the_first_day().len();
        let some = (any::<u64>(), prop::sample::select(&POSTS[..]), 0..divisions);
        (some, any::<prop::sample::Index>(), 0..7_usize).prop_map(
            |((seed, post, own), who, rungs)| {
                let front = Front::of_many(seed, post, Land::on_the_first_day(), own);
                let mut who = who.get(&front.everyone_who_leads()).clone();
                who.truncate(rungs + 1);
                (front, who)
            },
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        #[test]
        fn it_is_mixed_only_where_both_are((mut front, _) in a_front(), who in prop::collection::vec((any::<prop::sample::Index>(), any::<bool>()), 0..6)) {
            let everyone = front.everyone_who_leads();
            for (who, is_automatic) in who {
                front.automates(Whom::One(who.get(&everyone).clone()), is_automatic);
            }
            let mixtures = front.mixtures();
            let others = everyone.iter().filter(|it| !front.is_led_in_person(it));
            let others: Vec<_> = others.map(|it| (it, front.is_automatic(it))).collect();
            let some = everyone.iter().step_by(37).map(|it| Whom::One(it.clone()));
            let levels = everyone.iter().map(|it| Whom::All(it[it.len() - 1].rung()));
            for whom in some.chain(levels.step_by(101)) {
                let its = others.iter().filter(|(it, _)| whom.is_about(it));
                let its: Vec<bool> = its.map(|(_, is_automatic)| *is_automatic).collect();
                let told = match (its.contains(&true), its.contains(&false)) {
                    (false, false) => None,
                    (true, false) => Some(Mixture::Automatic),
                    (false, true) => Some(Mixture::Manual),
                    (true, true) => Some(Mixture::Mixed),
                };
                prop_assert_eq!(mixtures.get(&whom).copied(), told);
            }
        }

        /// Whoever is manual stays so when the player leaves the aircraft to the Staffs, and the other way around.
        #[test]
        fn the_air_is_automated_apart_from_everyone_else((mut front, who) in a_front(), is_manual: bool, is_automatic: bool) {
            front.automates(Whom::One(who), !is_manual);
            let before = front.mixtures();
            front.automates_the_air(is_automatic);
            prop_assert_eq!(front.mixtures(), before);
            prop_assert_eq!(front.sector().automation().is_air_automatic(), is_automatic);
            let rung = Whom::All(Rung::Division);
            front.automates(rung, is_manual);
            prop_assert_eq!(front.sector().automation().is_air_automatic(), is_automatic);
        }

        /// Crews only wait for the player who can send them, and whoever is manual stays so.
        #[test]
        fn repairs_are_automated_apart_from_everyone_else((mut front, who) in a_front(), is_manual: bool, is_automatic: bool) {
            front.automates(Whom::One(who), !is_manual);
            let before = (front.mixtures(), front.sector().automation().is_air_automatic());
            front.automates_repairs(is_automatic);
            prop_assert_eq!((front.mixtures(), front.sector().automation().is_air_automatic()), before);
            prop_assert_eq!(front.sector().automation().are_repairs_automatic(), is_automatic);
            let is_general = front.post() == Post::BranchGeneral;
            prop_assert_eq!(front.sector.repairs_by_hand, is_general && !is_automatic);
            front.automates(Whom::All(Rung::Division), is_manual);
            prop_assert_eq!(front.sector.repairs_by_hand, is_general && !is_automatic);
        }

        #[test]
        fn everyone_on_a_level_changes_at_once((mut front, who) in a_front(), is_automatic: bool) {
            let rung = who[who.len() - 1].rung();
            front.automates(Whom::One(who), !is_automatic);
            front.automates(Whom::All(rung), is_automatic);
            let made = if is_automatic { Mixture::Automatic } else { Mixture::Manual };
            prop_assert_eq!(front.mixtures().get(&Whom::All(rung)).copied(), Some(made));
        }

        #[test]
        fn the_ai_leads_a_division_unless_the_player_does((mut front, _) in a_front(), choice: Option<bool>) {
            let own = front.sector.chain();
            if let Some(choice) = choice {
                front.automates(Whom::One(own.clone()), choice);
            }
            let is_general = front.post() == Post::BranchGeneral;
            prop_assert_eq!(front.general_is_the_ai(), choice.unwrap_or(!is_general));
            prop_assert_eq!(front.is_automatic(&own), front.general_is_the_ai());
        }

        #[test]
        fn a_general_sends_only_those_who_are_automatic(
            seed: u64, division in 0..Land::on_the_first_day().len(),
            manual in prop::collection::vec(any::<bool>(), 12), place: prop::sample::Index,
        ) {
            let mut sector = Sector::at(Land::on_the_first_day()[division], seed);
            let mut general = General::new(&mut sector);
            let place = place.get(&sector.land.finns.posts);
            sector.is_directed(0, (Goal::Attack(*place), Reason::CanBeTakenBack), 0);
            sector.steps = DAY / 2;
            let alerts = Vec::from_iter(sector.directives_arrive());
            prop_assert_eq!(&alerts, &[Alert::Directed]);
            let mut automation = Automation::default();
            for unit in 0..sector.units.len() {
                let mut chain = sector.chain();
                chain.push(Leader::Company(unit));
                automation.choose(Whom::One(chain), !manual[unit % manual.len()]);
            }
            sector.is_automated_as(&automation, 0);
            let written = |sector: &Sector, unit: usize| sector.units[unit].dispatches().orders().len();
            let before: Vec<usize> = (0..sector.units.len()).map(|it| written(&sector, it)).collect();
            general.acts_on(&alerts, &mut sector);
            let mut free = 0;
            for unit in 0..sector.units.len() {
                let is_manual = sector.units[unit].is_manual;
                prop_assert_eq!(is_manual, manual[unit % manual.len()]);
                prop_assert!(!is_manual || written(&sector, unit) == before[unit]);
                free += usize::from(!is_manual && !sector.units[unit].is_covering());
            }
            let sent = (0..sector.units.len()).any(|it| written(&sector, it) > before[it]);
            prop_assert_eq!(sent, free > 0);
        }
    }

    fn a_place() -> impl Strategy<Value = Place> {
        prop::sample::select(Land::summa().finns.posts.clone())
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        #[test]
        fn a_manual_platoon_goes_only_where_it_is_sent_itself(
            seed: u64, unit in 0..9_usize, index in 0..PLATOONS, to in a_place(), its in a_place(),
            is_manual: bool, with_its_company: bool,
        ) {
            let mut sector = Sector::new(seed);
            let mut automation = Automation::default();
            let mut chain = sector.chain();
            chain.push(Leader::Company(unit));
            automation.choose(Whom::One(chain.clone()), !with_its_company);
            chain.push(Leader::Platoon(index));
            automation.choose(Whom::One(chain), !is_manual);
            sector.is_automated_as(&automation, 0);
            let post = sector.units[unit].posts[index];
            sector.units[unit].does(Task::Attack(to), 1);
            let goes = sector.land.ground.positions(to);
            let stays = is_manual && !with_its_company;
            for (other, there) in goes.into_iter().enumerate() {
                let is_it = other == index;
                let company = &sector.units[unit];
                let expected = if is_it && stays { post } else { there };
                prop_assert_eq!(company.posts[other], expected);
                prop_assert_eq!(company.platoons[other].goes_to(), expected);
            }
            sector.command(SectorCommand::Order {
                unit,
                task: Task::SendPlatoon { platoon: index, to: its, attacks: true },
            });
            let is_told = |sector: &Sector| sector.units[unit].platoons[index].attacks_alone.is_some();
            let refuses = |sector: &Sector| sector.units[unit].disobeyed();
            while !is_told(&sector) && !refuses(&sector) && sector.steps() < DAY / 8 {
                sector.step();
            }
            if is_told(&sector) {
                // An officer on the way may let the attack end before the place.
                let order = sector.units[unit].dispatches().orders().last().copied().unwrap();
                prop_assert_eq!(order.asked.place(), Some(its));
                let there = order.task.place().unwrap();
                prop_assert_eq!(sector.units[unit].posts[index], sector.land.ground.position(there));
            }
        }

        #[test]
        fn a_manual_squad_stays_when_its_platoon_takes_up_the_line(
            seed: u64, manual in prop::collection::vec(any::<bool>(), SQUADS), away in 60..200_u8,
        ) {
            let mut front = Front::new(seed);
            let platoon = front.platoon();
            let mut chain = front.sector.chain();
            chain.extend([Leader::Company(platoon.0), Leader::Platoon(platoon.1)]);
            for (squad, is_manual) in manual.iter().enumerate() {
                let who = [chain.as_slice(), &[Leader::Squad(squad)]].concat();
                front.automates(Whom::One(who), !is_manual);
            }
            let there = crate::battle::Task::Hold(crate::Spot::new(f32::from(away), f32::from(away)));
            front.war.battle.tasks.fill(there);
            let stays: Vec<bool> = (0..SQUADS).map(|it| front.sector.is_a_manual_squad(platoon, it)).collect();
            prop_assert_eq!(&stays, &manual);
            front.war.takes_up_the_line(&stays);
            for (squad, is_manual) in manual.into_iter().enumerate() {
                prop_assert_eq!(front.war.battle.tasks[squad] == there, is_manual);
            }
        }

        #[test]
        fn a_manual_company_never_gives_up_by_itself(
            seed: u64, unit in 0..9_usize, left in 1..30_usize, is_manual: bool, to in prop::option::of(a_place()),
        ) {
            let mut sector = Sector::new(seed);
            let company = &mut sector.units[unit];
            company.is_manual = is_manual;
            for platoon in &mut company.platoons {
                platoon.men = platoon.men.min(left);
            }
            if let Some(to) = to {
                company.does(Task::WithdrawTo(to), 0);
            }
            let gave_up = (0..DAY / 2).step_by(1_200).any(|now| company.may_withdraw(now));
            prop_assert!(!(gave_up && is_manual));
            // An Order counts for it like for anyone.
            prop_assert!(to.is_none() || company.stance == Stance::Withdrawing);
            if left < 4 && to.is_none() {
                prop_assert_eq!(gave_up, !is_manual);
            }
        }

        #[test]
        fn a_manual_platoon_that_ran_waits_where_it_is(
            seed: u64, unit in 0..9_usize, index in 0..PLATOONS, metres in 100..800_u16,
            (is_manual, whole_company) in any::<(bool, bool)>(),
        ) {
            let mut sector = Sector::new(seed);
            let mastery = sector.general_mastery();
            let company = &mut sector.units[unit];
            company.platoons[index].is_manual = is_manual;
            // The player has given a manual company the posts that it goes back to.
            company.is_manual = whole_company;
            let waits = is_manual && !whole_company;
            company.throws_back(index, f32::from(metres), 0);
            let there = company.platoons[index].goes_to();
            company.platoons[index].at = there;
            company.platoons[index].way.clear();
            company.platoons[index].is_beaten = true;
            let back = company.rests(DAY / 2, DAY / 4, mastery);
            let platoon = &company.platoons[index];
            prop_assert!(!platoon.is_beaten);
            prop_assert_eq!(back.contains(&index), !waits);
            prop_assert_eq!(platoon.goes_to() == there, waits);
        }
    }
}
