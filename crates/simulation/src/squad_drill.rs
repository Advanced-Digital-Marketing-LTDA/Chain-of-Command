//! How well a squad is led, and what its leader answers for.

use serde::{Deserialize, Serialize};

use crate::battle::Role;
use crate::relations::{COMMANDER_REMOVED_BELOW, MOST, START};
use crate::{Battle, Fighter, SeededRandom};

/// How often a trained squad leader does each thing right, from 0 to 1, as a Platoon Leader of the same
/// side does.
const FINNISH_SQUAD_LEADERS: f32 = 0.6;
const SOVIET_SQUAD_LEADERS: f32 = 0.3;
/// How much of that a man knows who takes over when his leader falls.
const TAKES_OVER: f32 = 0.5;
/// How much more often someone does it right who has been through everything, and how much more often men
/// do as they are told by someone with the best Standing.
const EXPERIENCE_HELPS: f32 = 0.3;
const STANDING_HELPS: f32 = 0.2;
/// How far apart men stand in a squad that is led well, in metres, and in one that isn't.
const SPREAD_OUT: f32 = 2.6;
const BUNCHED: f32 = 1.3;
/// How far a machine gun reaches with bursts from a place that was picked for it, and from any other.
const FROM_A_GOOD_PLACE: f32 = 80.0;
const FROM_ANY_PLACE: f32 = 50.0;

/// What a day changes in a squad leader's Standing.
const STOOD: i32 = 5;
const RAN: i32 = -10;
/// What a word from the Platoon Leader changes in it.
const PRAISED: i32 = 10;
const BLAMED: i32 = -10;
/// How much Morale it gives a squad to be praised for what it did, or costs it to be blamed for nothing.
const HEARTENS: f32 = 6.0;
/// What the squads think of a Platoon Leader who is fair, praises those who ran or blames those who
/// didn't.
const FAIR: i32 = 2;
const FAVOURS: i32 = -2;
const UNJUST: i32 = -4;

/// What a squad does well now, because its leader sees to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SquadDrill {
    /// The men keep apart instead of bunching up.
    pub spreads_out: bool,
    /// Half of them shoot while the others move, instead of all moving at once.
    pub takes_turns: bool,
    /// The machine gun stands where it can see far.
    pub places_the_gun: bool,
}

/// How someone leads a squad, or would.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Leads {
    /// What he was taught, from 0 to 1.
    taught: f32,
    /// How good he has to be before he does each thing right.
    hard: [f32; 3],
    pub standing: i32,
}

/// What a squad has been through today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SquadDay {
    /// Whether it was there when an attack was beaten.
    stood: bool,
    ran: bool,
    /// Whether the Platoon Leader has praised or blamed its leader.
    judged: bool,
}

/// What the Platoon Leader says to a squad leader about today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Judgement {
    Praise,
    Blame,
}

impl SquadDrill {
    pub(crate) fn metres_apart(self) -> f32 {
        if self.spreads_out {
            SPREAD_OUT
        } else {
            BUNCHED
        }
    }

    pub(crate) fn bursts_reach(self) -> f32 {
        if self.places_the_gun {
            FROM_A_GOOD_PLACE
        } else {
            FROM_ANY_PLACE
        }
    }
}

impl Leads {
    /// Someone who does everything right.
    pub const WELL: Self = Self {
        taught: 1.0,
        hard: [0.0; 3],
        standing: START,
    };

    fn any(taught: f32, random: &mut SeededRandom) -> Self {
        Self {
            taught: taught * TAKES_OVER,
            hard: std::array::from_fn(|_| random.between(0.0, 1.0)),
            standing: START,
        }
    }

    pub fn of_a_finn(random: &mut SeededRandom) -> Self {
        Self::any(FINNISH_SQUAD_LEADERS, random)
    }

    pub fn of_a_soviet(random: &mut SeededRandom) -> Self {
        Self::any(SOVIET_SQUAD_LEADERS, random)
    }

    /// The same for a man who may lead his squad.
    pub fn of_a_soviet_who_leads(leads: bool, random: &mut SeededRandom) -> Self {
        let mut its = Self::of_a_soviet(random);
        if leads {
            its.is_made_leader(true);
        }
        its
    }

    /// He has been made a squad leader, and trained as one of his side is.
    pub fn is_made_leader(&mut self, is_soviet: bool) {
        let trained = if is_soviet {
            SOVIET_SQUAD_LEADERS
        } else {
            FINNISH_SQUAD_LEADERS
        };
        self.taught = self.taught.max(trained);
    }

    /// How well he judges distances with this much experience, from 0 to 1.
    pub fn judges_distances(&self, experience: f32) -> f32 {
        (self.taught + EXPERIENCE_HELPS * experience).min(1.0)
    }

    /// What his squad does well with this much experience, from 0 to 1.
    pub fn drill(&self, experience: f32) -> SquadDrill {
        let respect = (self.standing - START) as f32 / (MOST - START) as f32;
        let skill = self.taught + EXPERIENCE_HELPS * experience + STANDING_HELPS * respect;
        let [spreads_out, takes_turns, places_the_gun] = self.hard.map(|hard| skill > hard);
        SquadDrill {
            spreads_out,
            takes_turns,
            places_the_gun,
        }
    }

    fn is_judged(&mut self, by: i32) {
        self.standing = (self.standing + by).clamp(0, MOST);
    }
}

impl Battle {
    /// Whoever leads this squad now: the player, or the first man who is left.
    pub(crate) fn squad_leader(&self, squad: usize) -> Option<usize> {
        let can_lead = |man: &Fighter| man.role == Role::Finn(squad) && man.can_fight();
        let mut men = self.fighters.iter();
        let player = men.position(|man| man.by_hand && self.led.is_some() && can_lead(man));
        // A player who is only a soldier never leads.
        let other = |man: &Fighter| can_lead(man) && !man.by_hand;
        player.or_else(|| self.fighters.iter().position(other))
    }

    /// What the Platoon Leader thinks of whoever leads this squad, from 0 to 100, or nothing if nobody is
    /// left to lead it.
    pub fn squad_leaders_standing(&self, squad: usize) -> Option<i32> {
        let leader = self.squad_leader(squad)?;
        Some(self.fighters[leader].leads.standing)
    }

    /// What this squad does well now. The places of a squad that has no men yet are where they should be.
    pub fn drill_of(&self, squad: usize) -> SquadDrill {
        let mut men = self.fighters.iter();
        let man = men.find(|man| man.role == Role::Finn(squad) && !man.fallen);
        man.map_or(Leads::WELL.drill(0.0), |man| man.drill)
    }

    /// Every squad of both sides does as well as whoever leads it now.
    pub(crate) fn squads_are_led(&mut self) {
        let mut led: Vec<(Role, usize, SquadDrill)> = Vec::new();
        for squad in 0..self.squads() {
            if let Some(leader) = self.squad_leader(squad) {
                let leader = &self.fighters[leader];
                led.push((leader.role, leader.section, leader.leads_like()));
            }
        }
        for man in &mut self.fighters {
            if man.fallen {
                continue;
            }
            let its = led
                .iter()
                .find(|(role, section, _)| (*role, *section) == (man.role, man.section));
            if let Some((.., drill)) = its {
                man.drill = *drill;
            } else if man.role.is_soviet() {
                man.drill = man.leads_like();
                led.push((man.role, man.section, man.drill));
            }
        }
    }

    /// An attack has been beaten. Squads that are still there have stood.
    pub(crate) fn squads_have_stood(&mut self) {
        for squad in 0..self.squads() {
            let stands = self.strength(squad) > 0 && !self.is_running(squad);
            self.days[squad].stood |= stands;
        }
    }

    pub(crate) fn squad_ran(&mut self, squad: usize) {
        self.days[squad].ran = true;
    }

    /// Whether the Platoon Leader can still praise or blame whoever leads this squad today.
    pub fn can_be_judged(&self, squad: usize) -> bool {
        self.days.get(squad).is_some_and(|day| !day.judged) && self.squad_leader(squad).is_some()
    }

    /// The Platoon Leader praises or blames whoever leads this squad for what it did today. Returns what
    /// that changes in the Trust of all squads.
    pub(crate) fn judges(&mut self, squad: usize, judgement: Judgement) -> i32 {
        if !self.can_be_judged(squad) {
            return 0;
        }
        let day = &mut self.days[squad];
        day.judged = true;
        let day = *day;
        let leader = self.squad_leader(squad).expect("someone can be judged");
        let its = |man: &&mut Fighter| man.role == Role::Finn(squad) && !man.fallen;
        let men = self.fighters.iter_mut().filter(its);
        let (standing, trust) = match judgement {
            Judgement::Praise if day.ran || !day.stood => (PRAISED / 2, FAVOURS),
            Judgement::Praise => {
                men.for_each(|man| man.morale.rises(HEARTENS));
                (PRAISED, FAIR)
            }
            Judgement::Blame if day.ran => (BLAMED, 0),
            Judgement::Blame => {
                men.for_each(|man| man.morale.falls(HEARTENS));
                (BLAMED, UNJUST)
            }
        };
        self.fighters[leader].leads.is_judged(standing);
        trust
    }

    /// The day is over. Squad leaders answer for what their men did, and someone else leads in the place
    /// of those in whom nobody believes any more.
    pub(crate) fn squad_leaders_answer(&mut self) {
        for squad in 0..self.squads() {
            let day = std::mem::take(&mut self.days[squad]);
            let Some(leader) = self.squad_leader(squad) else {
                continue;
            };
            let change = if day.ran {
                RAN
            } else if day.stood {
                STOOD
            } else {
                0
            };
            self.fighters[leader].leads.is_judged(change);
            let is_out = self.fighters[leader].leads.standing < COMMANDER_REMOVED_BELOW;
            if !is_out || self.led == Some(squad) {
                continue;
            }
            let can_follow = |man: &Fighter| {
                man.role == Role::Finn(squad) && man.can_fight() && !man.radio_man && !man.by_hand
            };
            let after = self.fighters.iter().skip(leader + 1);
            if let Some(next) = after.clone().position(can_follow) {
                self.fighters.swap(leader, leader + 1 + next);
            }
        }
    }
}

impl Fighter {
    fn leads_like(&self) -> SquadDrill {
        self.leads.drill(self.morale.experience())
    }

    /// How well he judges how far away an enemy is, from 0 to 1.
    pub(crate) fn judges_distances(&self) -> f32 {
        self.leads.judges_distances(self.morale.experience())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::{MEN_IN_A_SECTION, PLATOON, size_of};
    use crate::morale::Morale;
    use crate::nerves::Nerves;
    use crate::platoon::Attackers;
    use crate::terrain::Point;
    use crate::{Land, Site, Works};

    const SQUADS: usize = 4;
    const DRILLED: SquadDrill = SquadDrill {
        spreads_out: true,
        takes_turns: true,
        places_the_gun: true,
    };
    const POORLY: Leads = Leads {
        taught: 0.0,
        hard: [1.0; 3],
        standing: START,
    };

    fn platoon() -> Battle {
        let usual = Morale::usual(50, 1.0);
        let random = &mut SeededRandom::new(1);
        Battle::in_the_sector(PLATOON, usual, Nerves::new(usual, 0), random)
    }

    fn part() -> impl Strategy<Value = f32> {
        (0..=100).prop_map(|part| part as f32 / 100.0)
    }

    fn standing() -> impl Strategy<Value = i32> {
        let limits = [
            0,
            START,
            MOST,
            COMMANDER_REMOVED_BELOW,
            COMMANDER_REMOVED_BELOW - RAN,
        ];
        prop_oneof![prop::sample::select(limits.to_vec()), 0..=MOST]
    }

    fn leads() -> impl Strategy<Value = Leads> {
        (part(), prop::array::uniform3(part()), standing()).prop_map(|(taught, hard, standing)| {
            Leads {
                taught,
                hard,
                standing,
            }
        })
    }

    fn drill() -> impl Strategy<Value = SquadDrill> {
        any::<[bool; 3]>().prop_map(|[spreads_out, takes_turns, places_the_gun]| SquadDrill {
            spreads_out,
            takes_turns,
            places_the_gun,
        })
    }

    fn day() -> impl Strategy<Value = SquadDay> {
        (any::<[bool; 2]>(), prop::bool::weighted(0.2))
            .prop_map(|([stood, ran], judged)| SquadDay { stood, ran, judged })
    }

    fn does_right(drill: SquadDrill) -> [bool; 3] {
        [drill.spreads_out, drill.takes_turns, drill.places_the_gun]
    }

    /// A platoon after a hard day: who has fallen or run, what each man is like, and whom the player leads
    /// or is. In some squads nobody is left. Every man can be told apart by how far he keeps aside.
    fn a_worn_platoon() -> impl Strategy<Value = Battle> {
        let often = || {
            prop::collection::vec(
                prop_oneof![3 => Just(0), 1 => Just(10), 2 => 0..=10],
                SQUADS + 1,
            )
        };
        let fates = prop::collection::vec((0..10, 0..10, 0..10), PLATOON);
        let men = prop::collection::vec((leads(), drill(), part()), PLATOON);
        let days = prop::collection::vec(day(), SQUADS);
        let player = prop::option::of((0..PLATOON, any::<bool>()));
        (often(), often(), fates, men, days, player).prop_map(
            |(falls, runs, fates, men, days, player)| {
                let mut battle = platoon();
                battle.days = days;
                for (index, (man, (leads, drill, experience))) in
                    battle.fighters.iter_mut().zip(men).enumerate()
                {
                    (man.leads, man.drill, man.aside) = (leads, drill, index as f32);
                    man.morale = Morale::usual(50, 1.0).with_experience(experience);
                    let squad = man.role.squad().unwrap_or(SQUADS);
                    let (fall, run, radio) = fates[index];
                    (man.fallen, man.flees) = (fall < falls[squad], run < runs[squad]);
                    man.radio_man = radio == 0;
                }
                if let Some((index, leads)) = player
                    && let Some(squad) = battle.fighters[index].role.squad()
                {
                    battle.fighters[index].by_hand = true;
                    (battle.led, battle.serves) = if leads {
                        (Some(squad), None)
                    } else {
                        (None, Some(squad))
                    };
                }
                battle
            },
        )
    }

    /// Whoever should lead this squad: the player if it is theirs, or else the first man who is up to it.
    fn should_lead(battle: &Battle, squad: usize) -> Option<usize> {
        let men = battle.fighters.iter().enumerate();
        let up = |man: &Fighter| man.role == Role::Finn(squad) && !man.fallen && !man.flees;
        let mut up: Vec<_> = men.filter(|(_, man)| up(man)).collect();
        up.retain(|(_, man)| !man.by_hand || battle.led == Some(squad));
        up.sort_by_key(|(_, man)| !man.by_hand);
        up.first().map(|(index, _)| *index)
    }

    /// Whether it is about this large a part of all, as far as chance allows.
    fn is_about(many: usize, all: usize, share: f32) -> bool {
        let (all, share) = (all as f32, share.clamp(0.0, 1.0));
        let by_chance = 6.0 * (all * share * (1.0 - share)).sqrt();
        (many as f32 - all * share).abs() <= by_chance + 1.0
    }

    proptest! {
        /// What he was taught, his experience and his Standing add up. He does each thing right that is easier than that.
        #[test]
        fn a_leader_does_right_whatever_he_is_good_enough_for(
            leads in leads(), experience in part(), margins in prop::array::uniform3(prop_oneof![-50..=-1, 1..=50]),
        ) {
            let respect = (leads.standing - START) as f32 / (MOST - START) as f32;
            let good = leads.taught + experience * EXPERIENCE_HELPS + respect * STANDING_HELPS;
            let hard = margins.map(|margin| good + margin as f32 / 1_000.0);
            let right = Leads { hard, ..leads }.drill(experience);
            prop_assert_eq!(does_right(right), margins.map(|margin| margin < 0));
            // Just as good isn't good enough.
            let as_hard = Leads { hard: [leads.taught; 3], standing: START, ..leads };
            prop_assert_eq!(as_hard.drill(0.0), SquadDrill::default());
        }

        #[test]
        fn more_of_anything_that_helps_never_costs_a_leader_a_thing_he_did_right(
            leads in leads(), experience in part(), (taught, more, standing) in (part(), part(), standing()),
        ) {
            let better = Leads {
                taught: leads.taught.max(taught),
                standing: leads.standing.max(standing),
                ..leads
            };
            let (before, after) = (leads.drill(experience), better.drill(experience.max(more)));
            for (before, after) in does_right(before).into_iter().zip(does_right(after)) {
                prop_assert!(after >= before);
            }
        }

        /// Distances take an eye, not anybody's respect.
        #[test]
        fn whoever_has_learned_more_judges_distances_better(leads in leads(), experience in part(), more in part()) {
            let judges = leads.judges_distances(experience);
            prop_assert!((judges - (leads.taught + experience * EXPERIENCE_HELPS).min(1.0)).abs() < 1e-5);
            prop_assert!(leads.judges_distances(experience.max(more)) >= judges);
            prop_assert_eq!(Leads { standing: START, ..leads }.judges_distances(experience), judges);
            let mut man = platoon().fighters[1];
            (man.leads, man.morale) = (leads, man.morale.with_experience(experience));
            prop_assert_eq!(man.judges_distances(), judges);
        }

        /// A man who takes over knows less than a trained leader of his side, and training never makes
        /// anyone worse.
        #[test]
        fn training_makes_leaders_of_men(seed: u64, is_soviet: bool, taught in part(), leads: bool) {
            let new = |seed| {
                let random = &mut SeededRandom::new(seed);
                if is_soviet { Leads::of_a_soviet(random) } else { Leads::of_a_finn(random) }
            };
            let man = new(seed);
            prop_assert_eq!(man.standing, START);
            prop_assert!(man.hard.iter().all(|hard| (0.0..=1.0).contains(hard)));
            let mut trained = man;
            trained.is_made_leader(is_soviet);
            prop_assert!(man.taught > 0.0 && man.taught < trained.taught);
            prop_assert_eq!(Leads { taught: man.taught, ..trained }, man);
            let mut other = Leads { taught, ..man };
            other.is_made_leader(is_soviet);
            prop_assert_eq!(other.taught, taught.max(trained.taught));
            // The same man in a Soviet squad, who may be its leader from the start.
            let random = &mut SeededRandom::new(seed);
            let soviet = Leads::of_a_soviet_who_leads(leads, random);
            if is_soviet {
                prop_assert_eq!(soviet, if leads { trained } else { man });
            }
        }

        /// Leaders of the same training differ, and each does each thing right as often as they are good.
        #[test]
        fn better_leaders_do_more_right(seed: u64, is_soviet: bool, trained: bool, experience in part()) {
            const LEADERS: usize = 1_000;
            let random = &mut SeededRandom::new(seed);
            let mut right = [0; 3];
            let mut good = 0.0;
            for _ in 0..LEADERS {
                let mut leads = if is_soviet { Leads::of_a_soviet(random) } else { Leads::of_a_finn(random) };
                if trained {
                    leads.is_made_leader(is_soviet);
                }
                good = leads.judges_distances(experience);
                for (times, right) in right.iter_mut().zip(does_right(leads.drill(experience))) {
                    *times += usize::from(right);
                }
            }
            for times in right {
                prop_assert!(is_about(times, LEADERS, good), "{times} instead of {good}");
            }
        }

        /// Each thing a leader sees to changes only its own part.
        #[test]
        fn a_drilled_squad_stands_apart_and_its_gun_reaches_further(drill in drill(), squad in 0..SQUADS) {
            let without = SquadDrill::default();
            prop_assert_eq!(drill.metres_apart() > without.metres_apart(), drill.spreads_out);
            prop_assert_eq!(drill.bursts_reach() > without.bursts_reach(), drill.places_the_gun);
            prop_assert_eq!(drill.metres_apart() == DRILLED.metres_apart(), drill.spreads_out);
            prop_assert_eq!(drill.bursts_reach() == DRILLED.bursts_reach(), drill.places_the_gun);
            // They stand along the line, that far from each other.
            let mut battle = platoon();
            battle.fighters.iter_mut().for_each(|man| man.drill = drill);
            for man in 1..size_of(squad) {
                let [here, next] = [man - 1, man].map(|man| battle.post_of(squad, man));
                prop_assert!((next.x - here.x - drill.metres_apart()).abs() < 0.01);
            }
        }

        #[test]
        fn the_player_leads_their_own_squad_and_otherwise_the_first_man_who_is_up_to_it(battle in a_worn_platoon()) {
            for squad in 0..SQUADS {
                let leader = should_lead(&battle, squad);
                prop_assert_eq!(battle.squad_leader(squad), leader);
                let standing = leader.map(|leader| battle.fighters[leader].leads.standing);
                prop_assert_eq!(battle.squad_leaders_standing(squad), standing);
            }
        }

        /// Soviets have no player and nobody else to follow than the first of them who is left.
        #[test]
        fn a_squad_is_as_good_as_whoever_leads_it_now(
            battle in a_worn_platoon(),
            soviets in prop::collection::vec((0..2_usize, 0..3_usize, any::<bool>(), leads(), drill(), part()), 0..20),
        ) {
            let mut battle = battle;
            for (wave, section, fallen, leads, drill, experience) in soviets {
                let mut man = battle.fighters[0];
                (man.role, man.section, man.fallen) = (Role::Soviet(wave), section, fallen);
                (man.leads, man.drill, man.morale) = (leads, drill, man.morale.with_experience(experience));
                battle.fighters.push(man);
            }
            let before = battle.clone();
            battle.squads_are_led();
            for (was, is) in before.fighters.iter().zip(&battle.fighters) {
                let mut men = before.fighters.iter();
                let leader = match was.role {
                    Role::Finn(squad) => should_lead(&before, squad),
                    Role::Soviet(_) => men.position(|man| man.is_with(was) && !man.fallen),
                    _ => None,
                };
                let leader = leader.filter(|_| !was.fallen).map(|leader| before.fighters[leader]);
                let drill = leader.map_or(was.drill, |it| it.leads.drill(it.morale.experience()));
                let mut expected = *was;
                expected.drill = drill;
                prop_assert_eq!(*is, expected);
            }
            for squad in 0..SQUADS {
                let its = |man: &&Fighter| man.role == Role::Finn(squad) && !man.fallen;
                let drills: Vec<_> = battle.fighters.iter().filter(its).map(|man| man.drill).collect();
                // The places of a squad without men are where they should be.
                prop_assert_eq!(battle.drill_of(squad), *drills.first().unwrap_or(&DRILLED));
            }
        }

        #[test]
        fn a_beaten_attack_is_to_the_credit_of_those_who_stayed(battle in a_worn_platoon(), ran in 0..SQUADS) {
            let mut battle = battle;
            let before = battle.days.clone();
            battle.squads_have_stood();
            battle.squad_ran(ran);
            for (squad, was) in before.into_iter().enumerate() {
                let its = |man: &&Fighter| man.role == Role::Finn(squad) && !man.fallen;
                let men: Vec<_> = battle.fighters.iter().filter(its).collect();
                let run = men.iter().filter(|man| man.flees).count();
                let stands = men.len() - run > run;
                let day = SquadDay { stood: was.stood || stands, ran: was.ran || squad == ran, ..was };
                prop_assert_eq!(battle.days[squad], day);
            }
        }

        /// Fair words help everyone. Praise for nothing is worth less and costs Trust, and so does blame for
        /// nothing, which the whole squad takes to heart.
        #[test]
        fn praise_and_blame_count_once_and_have_to_be_fair(
            battle in a_worn_platoon(), squad in 0..=SQUADS, praises: bool,
        ) {
            let mut battle = battle;
            let judgement = if praises { Judgement::Praise } else { Judgement::Blame };
            let before = battle.clone();
            let can = squad < SQUADS && !before.days[squad].judged && should_lead(&before, squad).is_some();
            prop_assert_eq!(battle.can_be_judged(squad), can);
            let trust = battle.judges(squad, judgement);
            if !can {
                prop_assert!(trust == 0 && battle == before);
                return Ok(());
            }
            let SquadDay { stood, ran, .. } = before.days[squad];
            let is_fair = if praises { stood && !ran } else { ran };
            prop_assert_eq!(trust.signum(), if !is_fair { -1 } else { i32::from(praises) });
            let leader = should_lead(&before, squad).unwrap();
            let standing = |battle: &Battle| battle.fighters[leader].leads.standing;
            let word = if praises { PRAISED } else { BLAMED };
            let counts = if praises && !is_fair { word / 2 } else { word };
            prop_assert_eq!(standing(&battle), (standing(&before) + counts).clamp(0, MOST));
            // Praise never costs a leader anything, and blame never gains him anything.
            let gains = standing(&battle) - standing(&before);
            prop_assert!(gains == 0 || (gains > 0) == praises);
            for (index, (was, is)) in before.fighters.iter().zip(&battle.fighters).enumerate() {
                let mut expected = *was;
                if index == leader {
                    expected.leads.standing = standing(&battle);
                }
                if was.role == Role::Finn(squad) && !was.fallen && is_fair == praises {
                    let change = if praises { Morale::rises } else { Morale::falls };
                    change(&mut expected.morale, HEARTENS);
                    prop_assert_eq!(is.morale.left() > was.morale.left(), praises);
                }
                prop_assert_eq!(*is, expected);
            }
            // Everyone else has done nothing, and once is enough.
            let mut days = before.days.clone();
            days[squad].judged = true;
            prop_assert_eq!(&battle.days, &days);
            let after = battle.clone();
            prop_assert!(!battle.can_be_judged(squad));
            prop_assert_eq!(battle.judges(squad, judgement), 0);
            prop_assert!(battle == after);
        }

        /// Whoever nobody believes in changes places with the next man who can lead. The player isn't told to
        /// go by their squad, and never gets one that way.
        #[test]
        fn leaders_answer_for_their_squads_at_the_end_of_the_day(battle in a_worn_platoon()) {
            let mut battle = battle;
            let before = battle.clone();
            battle.squad_leaders_answer();
            prop_assert_eq!(&battle.days, &vec![SquadDay::default(); SQUADS]);
            let mut expected = before.fighters.clone();
            for squad in 0..SQUADS {
                let Some(leader) = should_lead(&before, squad) else {
                    continue;
                };
                let SquadDay { stood, ran, .. } = before.days[squad];
                let change = if ran { RAN } else if stood { STOOD } else { 0 };
                let standing = (expected[leader].leads.standing + change).clamp(0, MOST);
                // Nobody gains by a squad that ran, or loses by one that stood.
                let gains = standing - expected[leader].leads.standing;
                prop_assert!(gains == 0 || (gains < 0) == ran);
                expected[leader].leads.standing = standing;
                let can_follow = |index: &usize| {
                    let man = &before.fighters[*index];
                    let is_up = !man.fallen && !man.flees && !man.radio_man && !man.by_hand;
                    man.role == Role::Finn(squad) && is_up
                };
                let next = (leader + 1..expected.len()).find(can_follow);
                if standing < COMMANDER_REMOVED_BELOW && before.led != Some(squad) && let Some(next) = next {
                    expected.swap(leader, next);
                }
            }
            prop_assert_eq!(battle.fighters, expected);
        }
    }

    proptest! {
        // Each plays a minute of an attack.
        #![proptest_config(ProptestConfig { cases: 6, ..Default::default() })]
        #[test]
        fn well_led_attackers_take_turns_and_others_stop_together(seed: u64, well_led: bool) {
            let mut battle = platoon();
            let random = &mut SeededRandom::new(seed);
            battle.will_be_attacked(0, Attackers::new(48, 0));
            battle.step(0, random);
            for (index, man) in battle.fighters.iter_mut().enumerate() {
                man.leads = if well_led { Leads::WELL } else { POORLY };
                // Some of each squad belong to either half.
                man.rhythm = man.rhythm / 2 * 2 + index as u64 % 2;
            }
            battle.squads_are_led();
            // Where there is no barbed wire, nobody runs ahead to cut it.
            let at = Point { east: 3_000.0, north: 2_300.0 };
            battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
            for squad in 0..battle.squads() {
                battle.hold_fire(squad, true);
            }
            let mut stops = 0;
            for now in 1..1_200 {
                battle.step(now, random);
                for section in 0..48 / MEN_IN_A_SECTION {
                    let its = |man: &&Fighter| {
                        let is_near = (-43.0..-10.0).contains(&man.spot.z);
                        man.role.is_soviet() && man.section == section && is_near
                    };
                    let men = battle.fighters.iter().filter(its);
                    let moving = men.clone().filter(|man| man.spot != man.was).count();
                    if men.count() == MEN_IN_A_SECTION && moving < MEN_IN_A_SECTION {
                        stops += 1;
                        prop_assert_eq!(moving > 0, well_led, "{} at {}", moving, now);
                    }
                }
            }
            prop_assert!(stops > 0);
        }
    }
}
