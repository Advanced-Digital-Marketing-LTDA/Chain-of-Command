//! How good men are at a job that only some of them have: working the radio, repairing what is broken, or
//! firing the machine gun. A veteran is twice as good at it as whoever has just been given it.

use serde::{Deserialize, Serialize};

use crate::Seasoning;
use crate::battle::{Battle, Fighter, Role, Spot};
use crate::skill::learned;

/// Those who come to the front with a job have been trained for it, and are average.
const TRAINED: f32 = 0.5;
/// What doing it once teaches a new man.
const A_BURST_TEACHES: f32 = 0.002;
const A_MESSAGE_TEACHES: f32 = 0.03;
const A_REPAIR_TEACHES: f32 = 0.08;
/// How fast whoever only helps learns.
const AN_ASSISTANT_LEARNS: f32 = 0.5;
/// What a platoon's gunners learn in each second of a fight that isn't fought man by man.
const A_SECOND_TEACHES: f32 = A_BURST_TEACHES / 3.0;
/// How much of what a platoon or a group fires comes out of its machine guns.
const THE_GUNS_FIRE: f32 = 0.5;

/// How long someone has done a job, from 0 for a new man to 1 for a veteran.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
pub(crate) struct Craft(f32);

impl Craft {
    pub const NEW: Self = Self(0.0);
    pub const TRAINED: Self = Self(TRAINED);

    /// How good he is, where 1 is whoever was trained for it.
    pub fn does(self) -> f32 {
        (1.0 + self.0) / (1.0 + TRAINED)
    }

    fn learns(&mut self, teaches: f32) {
        self.0 = learned(self.0, teaches);
    }

    pub fn fires_a_burst(&mut self) {
        self.learns(A_BURST_TEACHES);
    }

    pub fn helps_with_a_burst(&mut self) {
        self.learns(A_BURST_TEACHES * AN_ASSISTANT_LEARNS);
    }

    pub fn sends_a_message(&mut self) {
        self.learns(A_MESSAGE_TEACHES);
    }

    pub fn repairs_something(&mut self) {
        self.learns(A_REPAIR_TEACHES);
    }

    /// How many steps he needs for a repair that takes someone who was trained for it so many.
    pub fn takes(self, steps: u64) -> u64 {
        (steps as f32 / self.does()).ceil() as u64
    }

    /// What several of them are on average, if there are any.
    pub fn of_all(all: impl Iterator<Item = Self>) -> Option<Self> {
        let (sum, many) = all.fold((0.0, 0.0), |(sum, many), it| (sum + it.0, many + 1.0));
        (many > 0.0).then(|| Self(sum / many))
    }

    pub fn seasoning(self) -> Seasoning {
        Seasoning::of(self.0)
    }
}

/// The machine gunners of a platoon or a group of Soviets that isn't fought for man by man.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Gunners {
    pub craft: Craft,
    /// How many men there were when this was last looked at.
    men: usize,
}

impl Gunners {
    pub fn trained(men: usize) -> Self {
        Self {
            craft: Craft::TRAINED,
            men,
        }
    }

    /// How well they all fire, where 1 is men who were trained for it.
    pub fn fire(&self) -> f32 {
        1.0 + THE_GUNS_FIRE * (self.craft.does() - 1.0)
    }

    /// This has become of them where they were fought for man by man.
    pub fn are_as_good_as(&mut self, craft: Craft, men: usize) {
        *self = Self { craft, men };
    }

    /// Gunners fall as easily as anyone, and their assistants take over, who know half as much. Those who
    /// are left learn in a fight.
    pub fn go_on(&mut self, men: usize, fights: bool, seconds: f32) {
        let fallen = self.men.saturating_sub(men) as f32 / self.men.max(1) as f32;
        self.men = men;
        self.craft.0 *= 1.0 - fallen * (1.0 - AN_ASSISTANT_LEARNS);
        if fights {
            self.craft.learns(A_SECOND_TEACHES * seconds);
        }
    }
}

/// A job that only some men have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trade {
    MachineGunner,
    /// Whoever helps a machine gunner, and takes over from him.
    Assistant,
    RadioMan,
    Engineer,
}

/// Where an assistant stays, to the right of his gunner and behind him, in metres.
const BESIDE_HIM: f32 = 1.5;
const BEHIND_HIM: f32 = 0.5;
/// Whoever has his post this far behind him is on the way back to it.
const GOES_BACK: f32 = 2.0;
/// He learns nothing from further away than this.
const HELPS_WITHIN: f32 = 10.0;

impl Fighter {
    /// The job he has, if he has one.
    fn trade(&self) -> Option<Trade> {
        if self.role == Role::Engineer {
            Some(Trade::Engineer)
        } else if self.radio_man {
            Some(Trade::RadioMan)
        } else if self.kit.arm.is_automatic() {
            Some(Trade::MachineGunner)
        } else {
            self.assists.then_some(Trade::Assistant)
        }
    }
}

impl Battle {
    /// Everyone of the platoon who has a job and can still do it, with his squad, if he is in one, and how
    /// much he has done of it.
    pub fn specialists(&self) -> Vec<(Option<usize>, Trade, Seasoning)> {
        // Engineers don't fight, but they work.
        let can_do_it = |man: &Fighter| {
            man.can_fight() || man.role == Role::Engineer && !man.fallen && !man.flees
        };
        let men = self
            .fighters
            .iter()
            .filter(|man| !man.role.is_soviet() && !man.by_hand && can_do_it(man) && man.is_here());
        let specialists = men.filter_map(|man| {
            let squad = match man.role {
                Role::Finn(squad) => Some(squad),
                _ => None,
            };
            Some((squad, man.trade()?, man.craft.seasoning()))
        });
        specialists.collect()
    }

    /// These men have had the platoon's jobs until now.
    pub(crate) fn knows_its_jobs(&mut self, gunners: Craft, on_the_radio: Craft) {
        for man in &mut self.fighters {
            if man.radio_man {
                man.craft = on_the_radio;
            } else if man.kit.arm.is_automatic() {
                man.craft = gunners;
            }
        }
    }

    /// Whoever has come after so many others was trained for his job.
    pub(crate) fn were_trained(&mut self, after: usize) {
        for man in &mut self.fighters[after..] {
            if man.radio_man || man.kit.arm.is_automatic() {
                man.craft = Craft::TRAINED;
            }
        }
    }

    /// How good the machine gunners among these men are on average.
    pub(crate) fn craft_of_gunners(&self, is_its: fn(Role) -> bool) -> Option<Craft> {
        let men = self.fighters.iter().filter(|man| is_its(man.role));
        let gunners = men.filter(|man| !man.fallen && man.kit.arm.is_automatic());
        Craft::of_all(gunners.map(|man| man.craft))
    }

    fn radio_men(&mut self) -> impl Iterator<Item = &mut Fighter> {
        let men = self.fighters.iter_mut();
        men.filter(|man| man.radio_man && !man.fallen && !man.flees)
    }

    /// How good the man is who works the radio now.
    pub(crate) fn on_the_radio(&self) -> Craft {
        let men = self.fighters.iter();
        let mut men = men.filter(|man| man.radio_man && !man.fallen && !man.flees);
        men.next().map_or(Craft::NEW, |man| man.craft)
    }

    /// Whoever works the radio has sent another message.
    pub(crate) fn a_message_goes_by_radio(&mut self) {
        if let Some(man) = self.radio_men().next() {
            man.craft.sends_a_message();
        }
    }

    /// A burst teaches the gunner, and his assistant half as much.
    pub(crate) fn gunner_learns(&mut self, gunner: usize) {
        self.fighters[gunner].craft.fires_a_burst();
        let it = self.fighters[gunner];
        let helps = |man: &&mut Fighter| {
            man.assists
                && man.is_with(&it)
                && man.can_fight()
                && man.spot.distance(it.spot) <= HELPS_WITHIN
        };
        if let Some(assistant) = self.fighters.iter_mut().find(helps) {
            assistant.craft.helps_with_a_burst();
        }
    }

    /// Every machine gunner has one man of his squad with him.
    pub(crate) fn gunners_get_assistants(&mut self) {
        for index in 0..self.fighters.len() {
            let gunner = self.fighters[index];
            let has_a_job = gunner.can_fight() && gunner.is_here() && gunner.kit.arm.is_automatic();
            let of_his = |man: &Fighter| man.is_with(&gunner) && man.can_fight() && man.is_here();
            if !has_a_job || self.count(|man| of_his(man) && man.assists) > 0 {
                continue;
            }
            let is_free =
                |man: &Fighter| !man.by_hand && !man.radio_man && !man.kit.arm.is_automatic();
            let squad = self.fighters.iter().enumerate();
            // The first of them leads the squad.
            let men = squad.filter(|(_, man)| of_his(man)).skip(1);
            let next = men
                .filter(|(_, man)| is_free(man))
                .map(|(next, man)| (next, man.spot.distance(gunner.spot)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((next, _)) = next {
                let man = &mut self.fighters[next];
                (man.assists, man.craft) = (true, Craft::NEW);
                // They run and lie down together.
                man.rhythm = gunner.rhythm;
            }
        }
    }

    /// Where an assistant belongs, while there is a gunner to help. On the way back to his post, and once
    /// the platoon withdraws, he waits for his gunner instead of going towards the enemy again.
    pub(crate) fn beside_the_gunner(&self, man: &Fighter, post: Spot) -> Option<Spot> {
        let is_his = |it: &&Fighter| {
            it.is_with(man) && it.can_fight() && it.is_here() && it.kit.arm.is_automatic()
        };
        if !man.assists {
            return None;
        }
        let gunner = self.fighters.iter().find(is_his)?;
        let mut there = Spot::new(gunner.spot.x + BESIDE_HIM, gunner.spot.z + BEHIND_HIM);
        if post.z > man.spot.z + GOES_BACK || self.is_withdrawing(man) {
            there.z = there.z.max(man.spot.z);
        }
        Some(self.on_the_ground(there))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::SeededRandom;
    use crate::arms::Arm;
    use crate::battle::PLATOON;
    use crate::morale::Morale;
    use crate::nerves::Nerves;

    fn craft() -> impl Strategy<Value = Craft> {
        (0.0..=1.0_f32).prop_map(Craft)
    }

    type Teaches = fn(&mut Craft);
    const DOES: [Teaches; 4] = [
        Craft::fires_a_burst,
        Craft::helps_with_a_burst,
        Craft::sends_a_message,
        Craft::repairs_something,
    ];

    proptest! {
        #[test]
        fn doing_a_job_makes_a_man_better_at_it_until_he_is_twice_as_good_as_a_new_one(
            before in craft(),
            does in prop::sample::select(DOES.to_vec()),
        ) {
            let mut now = before;
            does(&mut now);
            prop_assert!(now.does() > before.does() || before.0 > 0.99);
            let veteran = Craft(1.0);
            prop_assert!(now.does() <= veteran.does());
            prop_assert!((veteran.does() - 2.0 * Craft::NEW.does()).abs() < 1e-5);
            prop_assert!(now.does() >= Craft::NEW.does());
        }

        #[test]
        fn several_men_are_as_good_as_their_average_and_nobody_has_none(
            all in prop::collection::vec(craft(), 0..10),
            joins in craft(),
        ) {
            let average = |all: &[Craft]| Craft::of_all(all.iter().copied()).map(|it| it.0);
            prop_assert_eq!(average(&all).is_none(), all.is_empty());
            prop_assert_eq!(average(&[joins]), Some(joins.0));
            if let Some(before) = average(&all) {
                let after = average(&[&all[..], &[joins]].concat()).unwrap();
                // Whoever joins draws the average towards himself, and not past him.
                let (low, high) = (before.min(joins.0) - 1e-5, before.max(joins.0) + 1e-5);
                prop_assert!((low..=high).contains(&after));
                prop_assert!((before - joins.0).abs() < 1e-3 || after != before);
            }
        }

        #[test]
        fn every_gunner_gets_one_assistant_as_long_as_someone_is_free(
            seed: u64, falls in prop::collection::vec(any::<bool>(), 64), again in 1..3_usize,
        ) {
            let usual = Morale::usual(50, 1.0);
            let nerves = Nerves::new(usual, 0);
            let mut battle = Battle::in_the_sector(PLATOON, usual, nerves, &mut SeededRandom::new(seed));
            for (man, falls) in battle.fighters.iter_mut().zip(falls) {
                (man.fallen, man.assists) = (man.fallen || falls, false);
            }
            (0..again).for_each(|_| battle.gunners_get_assistants());
            for squad in 0..battle.squads() {
                let his = |man: &&Fighter| man.role == Role::Finn(squad) && man.can_fight();
                let men: Vec<_> = battle.fighters.iter().filter(his).collect();
                let is_gunner = |man: &&&Fighter| man.kit.arm.is_automatic();
                let is_free = |man: &&&Fighter| !is_gunner(man) && !man.radio_man && !man.by_hand;
                let gunners = men.iter().filter(is_gunner).count();
                let free = men.iter().skip(1).filter(is_free).count();
                let assistants = men.iter().filter(|man| man.assists);
                prop_assert!(assistants.clone().all(|man| is_free(&man)));
                prop_assert_eq!(assistants.count(), gunners.min(free).min(1));
            }
        }

        #[test]
        fn engineers_are_among_those_with_a_job_until_they_fall(
            seed: u64, falls in prop::collection::vec(any::<bool>(), 2),
        ) {
            let usual = Morale::usual(50, 1.0);
            let nerves = Nerves::new(usual, 0);
            let mut battle = Battle::in_the_sector(PLATOON, usual, nerves, &mut SeededRandom::new(seed));
            let engineers = |battle: &Battle| {
                let all = battle.specialists().into_iter();
                all.filter(|(_, trade, _)| *trade == Trade::Engineer).count()
            };
            prop_assert_eq!(engineers(&battle), 0);
            let others = battle.specialists().len();
            battle.engineers_arrive();
            let came = battle.fighters.iter_mut().filter(|man| man.role == Role::Engineer);
            for (man, falls) in came.zip(&falls) {
                man.fallen = *falls;
            }
            let stand = falls.iter().filter(|falls| !**falls).count();
            prop_assert_eq!(engineers(&battle), stand);
            prop_assert_eq!(battle.specialists().len(), others + stand);
        }

        #[test]
        fn a_burst_teaches_the_gunner_and_only_an_assistant_of_his_who_is_there_to_see_it(
            metres in 0.0..20.0_f32,
            assists: bool,
            is_in_his_squad: bool,
            has_fallen: bool,
        ) {
            prop_assume!((metres - HELPS_WITHIN).abs() > 0.01);
            let mut battle = crate::aim::tests::alone();
            let gunner = Fighter::new(Role::Finn(0), Spot::new(0.0, 0.0), 0);
            let squad = usize::from(!is_in_his_squad);
            let mut other = Fighter::new(Role::Finn(squad), Spot::new(metres, 0.0), 0);
            (other.assists, other.fallen) = (assists, has_fallen);
            battle.fighters.extend([gunner, other]);
            for man in &mut battle.fighters {
                man.craft = Craft::NEW;
            }
            battle.gunner_learns(1);
            let learned = [0, 1, 2].map(|man: usize| battle.fighters[man].craft.0 > 0.0);
            let sees_it = assists && is_in_his_squad && !has_fallen && metres < HELPS_WITHIN;
            prop_assert_eq!(learned, [false, true, sees_it]);
        }

        #[test]
        fn an_assistant_goes_where_he_can_help_his_gunner_wherever_the_battle_is(
            (x, z) in (-1_000.0..1_000.0_f32, -1_000.0..1_000.0_f32),
            away in 0.0..200.0_f32,
        ) {
            let mut battle = crate::aim::tests::alone();
            battle.in_the_sector = true;
            let mut gunner = Fighter::new(Role::Finn(0), Spot::new(x, z), 0);
            gunner.kit.arm = Arm::Suomi;
            let mut other = Fighter::new(Role::Finn(0), Spot::new(x, z + away), 0);
            other.assists = true;
            battle.fighters.extend([gunner, other]);
            let there = battle.beside_the_gunner(&other, gunner.spot).expect("he has a gunner");
            prop_assert!(there.distance(gunner.spot) < HELPS_WITHIN);
        }

        #[test]
        fn the_radio_is_worked_as_well_as_the_first_radio_man_can_who_stands(
            men in prop::collection::vec((any::<[bool; 3]>(), craft()), 0..6),
        ) {
            let mut battle = crate::aim::tests::alone();
            battle.fighters[0].radio_man = false;
            for ([has_the_radio, fallen, flees], craft) in &men {
                let mut man = Fighter::new(Role::Finn(0), Spot::new(0.0, 0.0), 0);
                (man.radio_man, man.fallen, man.flees) = (*has_the_radio, *fallen, *flees);
                man.craft = *craft;
                battle.fighters.push(man);
            }
            let works = |man: &&([bool; 3], Craft)| man.0 == [true, false, false];
            let expected = men.iter().find(works).map_or(Craft::NEW, |man| man.1);
            prop_assert_eq!(battle.on_the_radio(), expected);
            let others = battle.fighters.iter().map(|man| man.craft).collect::<Vec<_>>();
            battle.a_message_goes_by_radio();
            // Sending a message teaches him, and nobody else.
            prop_assert!(battle.on_the_radio() >= expected);
            for (man, before) in battle.fighters.iter().zip(others) {
                let works = man.radio_man && !man.fallen && !man.flees;
                prop_assert!(works || man.craft == before);
            }
        }

        #[test]
        fn mending_the_wire_teaches_the_engineers_who_were_there(
            there in prop::collection::vec(any::<bool>(), 2), metres in 1.0..20.0_f32,
        ) {
            let mut battle = crate::aim::tests::alone();
            battle.engineers_arrive();
            for (man, is_there) in battle.fighters[1..].iter_mut().zip(&there) {
                man.goal = man.spot;
                if !is_there {
                    man.goal.z -= metres;
                }
            }
            let before: Vec<Craft> = battle.fighters.iter().map(|man| man.craft).collect();
            battle.engineers_have_repaired_it();
            let after = battle.fighters.iter().map(|man| man.craft);
            let learned: Vec<bool> = after.zip(before).map(|(now, was)| now > was).collect();
            prop_assert_eq!(learned, [vec![false], there].concat());
        }

        #[test]
        fn an_assistant_learns_half_as_fast_as_his_gunner(bursts in 1..20_usize) {
            let (mut gunner, mut assistant) = (Craft::NEW, Craft::NEW);
            for _ in 0..bursts {
                gunner.fires_a_burst();
                assistant.helps_with_a_burst();
            }
            prop_assert!((assistant.0 / gunner.0 - 0.5).abs() < 0.02);
        }

        #[test]
        fn gunners_get_worse_with_every_loss_and_better_in_every_fight(
            craft in craft(),
            men in 2..200_usize,
            (some, more) in (1..100_usize, 1..100_usize),
            seconds in 1.0..60.0_f32,
        ) {
            prop_assume!(craft.0 > 0.01 && craft.0 < 0.99 && some + more <= men);
            let after = |fallen: usize, fights: bool| {
                let mut gunners = Gunners { craft, men };
                gunners.go_on(men - fallen, fights, seconds);
                // Nobody falls twice.
                let now = gunners;
                gunners.go_on(men - fallen, false, seconds);
                assert_eq!(now, gunners);
                gunners.fire()
            };
            let before = Gunners { craft, men }.fire();
            prop_assert_eq!(after(0, false), before);
            prop_assert!(after(some, false) < before);
            prop_assert!(after(some + more, false) < after(some, false));
            prop_assert!(after(0, true) > before);
            // Assistants know something, so even whoever loses everyone isn't left with new men only.
            let new = Gunners { craft: Craft::NEW, men };
            prop_assert!(after(men, false) > new.fire());
        }
    }
}
