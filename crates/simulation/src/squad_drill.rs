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
    use super::*;
    use crate::Land;
    use crate::Spot;
    use crate::battle::{MEN_IN_A_SECTION, PLATOON, size_of};
    use crate::morale::Morale;
    use crate::nerves::Nerves;
    use crate::platoon::Attackers;
    use crate::terrain::Point;
    use crate::{Site, Works};

    const SQUAD: usize = 1;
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

    fn led(leads: Leads) -> Battle {
        let mut battle = platoon();
        for man in &mut battle.fighters {
            man.leads = leads;
        }
        battle.squads_are_led();
        battle
    }

    fn leader(battle: &Battle) -> &Fighter {
        &battle.fighters[battle.squad_leader(SQUAD).unwrap()]
    }

    #[test]
    fn better_leaders_do_more_right() {
        let random = &mut SeededRandom::new(1);
        let mut mean = |any: fn(&mut SeededRandom) -> Leads, soviet, promoted, experience| {
            let mut right = 0;
            for _ in 0..1_000 {
                let mut leads = any(random);
                if promoted {
                    leads.is_made_leader(soviet);
                }
                let drill = leads.drill(experience);
                right += [drill.spreads_out, drill.takes_turns, drill.places_the_gun]
                    .map(usize::from)
                    .iter()
                    .sum::<usize>();
            }
            right as f32 / 3_000.0
        };
        for (any, soviet, promoted, experience, expected) in [
            (Leads::of_a_finn as fn(&mut _) -> _, false, true, 0.0, 0.6),
            (Leads::of_a_finn, false, false, 0.0, 0.3),
            (Leads::of_a_finn, false, true, 1.0, 0.9),
            (Leads::of_a_soviet, true, true, 0.0, 0.3),
            (Leads::of_a_soviet, true, false, 1.0, 0.45),
        ] {
            let part = mean(any, soviet, promoted, experience);
            assert!(
                (part - expected).abs() < 0.03,
                "{part} instead of {expected}"
            );
        }
    }

    #[test]
    fn men_follow_someone_with_a_good_standing_more_often() {
        let mut leads = Leads {
            taught: 0.5,
            hard: [0.35, 0.5, 0.65],
            standing: START,
        };
        let right = |leads: &Leads| {
            let drill = leads.drill(0.0);
            [drill.spreads_out, drill.takes_turns, drill.places_the_gun]
        };
        assert_eq!(right(&leads), [true, false, false]);
        leads.standing = MOST;
        assert_eq!(right(&leads), [true; 3]);
        leads.standing = 0;
        assert_eq!(right(&leads), [false; 3]);
    }

    #[test]
    fn a_squad_is_only_as_good_as_whoever_leads_it_now() {
        let mut battle = led(POORLY);
        let first = battle.squad_leader(SQUAD).unwrap();
        battle.fighters[first].leads = Leads::WELL;
        battle.squads_are_led();
        let all = SquadDrill {
            spreads_out: true,
            takes_turns: true,
            places_the_gun: true,
        };
        assert_eq!(battle.drill_of(SQUAD), all);
        assert_eq!(battle.drill_of(0), SquadDrill::default());
        battle.fighters[first].fallen = true;
        battle.squads_are_led();
        assert_eq!(battle.drill_of(SQUAD), SquadDrill::default());
        assert_eq!(battle.squad_leader(SQUAD), Some(first + 1));
    }

    #[test]
    fn a_poor_squad_bunches_up() {
        for (leads, apart) in [(Leads::WELL, 2.6), (POORLY, 1.3)] {
            let mut battle = led(leads);
            for now in 0..2_000 {
                battle.step(now, &mut SeededRandom::new(1));
            }
            let its = |man: &&Fighter| man.role == Role::Finn(SQUAD);
            let along = battle.fighters.iter().filter(its).map(|man| man.spot.x);
            let (left, right) = (
                along.clone().fold(f32::INFINITY, f32::min),
                along.fold(f32::NEG_INFINITY, f32::max),
            );
            let wide = (size_of(SQUAD) - 1) as f32 * apart;
            assert!((right - left - wide).abs() < 0.1, "{left} {right}");
        }
    }

    /// Soviets who come at the platoon and are all led like this.
    fn attacked_by(leads: Leads) -> (Battle, SeededRandom) {
        let mut battle = platoon();
        let mut random = SeededRandom::new(3);
        battle.will_be_attacked(0, Attackers::new(48, 0));
        battle.step(0, &mut random);
        for man in &mut battle.fighters {
            man.leads = leads;
        }
        battle.squads_are_led();
        (battle, random)
    }

    #[test]
    fn well_led_attackers_take_turns_and_others_stop_together() {
        for (leads, moves) in [(Leads::WELL, 1..=11), (POORLY, 0..=0)] {
            let (mut battle, mut random) = attacked_by(leads);
            // Where there is no barbed wire, nobody runs ahead to cut it.
            let at = Point {
                east: 3_000.0,
                north: 2_300.0,
            };
            battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
            for squad in 0..battle.squads() {
                battle.hold_fire(squad, true);
            }
            let mut stops = 0;
            for now in 1..1_200 {
                battle.step(now, &mut random);
                let its = |man: &&Fighter| {
                    let is_near = (-43.0..-10.0).contains(&man.spot.z);
                    man.role.is_soviet() && man.section == 1 && is_near
                };
                let men = battle.fighters.iter().filter(its);
                let moving = men.clone().filter(|man| man.spot != man.was).count();
                let all = men.count();
                if all == MEN_IN_A_SECTION && moving < all {
                    stops += 1;
                    assert!(moves.contains(&moving), "{moving} at {now}");
                }
            }
            assert!(stops > 20, "{stops}");
        }
    }

    #[test]
    fn a_squad_leader_answers_for_his_men_at_the_end_of_the_day() {
        for (stood, ran, standing) in [(true, false, 55), (true, true, 40), (false, false, 50)] {
            let mut battle = platoon();
            (battle.days[SQUAD].stood, battle.days[SQUAD].ran) = (stood, ran);
            battle.squad_leaders_answer();
            assert_eq!(battle.squad_leaders_standing(SQUAD), Some(standing));
            assert_eq!(battle.squad_leaders_standing(0), Some(50));
            assert_eq!(battle.days[SQUAD], SquadDay::default());
        }
    }

    #[test]
    fn someone_else_leads_once_nobody_believes_in_the_squad_leader() {
        let mut battle = platoon();
        let first = battle.squad_leader(SQUAD).unwrap();
        battle.fighters[first].leads.standing = 34;
        battle.fighters[first].spot = Spot::new(77.0, 7.0);
        battle.days[SQUAD].ran = true;
        battle.squad_leaders_answer();
        assert_eq!(battle.squad_leaders_standing(SQUAD), Some(50));
        assert_ne!(leader(&battle).spot, Spot::new(77.0, 7.0));
        assert_eq!(battle.alive(), PLATOON);
        // A bit better, and he stays.
        battle.fighters[first].leads.standing = 35;
        battle.days[SQUAD].ran = true;
        battle.squad_leaders_answer();
        assert_eq!(battle.squad_leaders_standing(SQUAD), Some(25));
    }

    #[test]
    fn praise_and_blame_count_once_and_have_to_be_fair() {
        use Judgement::{Blame, Praise};
        for (stood, ran, judgement, standing, morale, trust) in [
            (true, false, Praise, 60, 6.0, 2),
            (false, false, Praise, 55, 0.0, -2),
            (true, true, Praise, 55, 0.0, -2),
            (true, true, Blame, 40, 0.0, 0),
            (true, false, Blame, 40, -6.0, -4),
        ] {
            let mut battle = platoon();
            for man in &mut battle.fighters {
                man.morale = Morale::usual(50, 1.0);
            }
            (battle.days[SQUAD].stood, battle.days[SQUAD].ran) = (stood, ran);
            let before = leader(&battle).morale.left();
            assert_eq!(battle.judges(SQUAD, judgement), trust);
            let after = leader(&battle);
            assert_eq!(after.leads.standing, standing);
            assert!((after.morale.left() - before - morale).abs() < 0.01);
            assert!(!battle.can_be_judged(SQUAD) && battle.can_be_judged(0));
            assert_eq!(battle.judges(SQUAD, judgement), 0);
            assert_eq!(battle.squad_leaders_standing(SQUAD), Some(standing));
        }
    }

    #[test]
    fn a_beaten_attack_is_to_the_credit_of_those_who_stayed() {
        let mut battle = platoon();
        for man in &mut battle.fighters {
            if man.role == Role::Finn(0) {
                man.runs();
            }
        }
        battle.squads_have_stood();
        let stood: Vec<bool> = battle.days.iter().map(|day| day.stood).collect();
        assert_eq!(stood, [false, true, true, true]);
    }

    #[test]
    fn a_squad_that_runs_is_remembered() {
        let random = &mut SeededRandom::new(1);
        let mut battle = platoon();
        for man in &mut battle.fighters {
            if man.role == Role::Finn(SQUAD) {
                man.runs();
                man.morale = Morale::usual(0, 0.0);
            }
        }
        battle.feel(0, random, &mut Vec::new());
        let ran: Vec<bool> = battle.days.iter().map(|day| day.ran).collect();
        assert_eq!(ran, [false, true, false, false]);
    }

    proptest::proptest! {
        #[test]
        fn whoever_has_been_through_more_judges_distances_better(
            taught in 0.0..=1.0_f32, (less, more) in (0.0..=1.0_f32, 0.0..=1.0_f32),
        ) {
            proptest::prop_assume!(more - less > 0.001);
            let leads = Leads { taught, ..Leads::WELL };
            let [worse, better] = [less, more].map(|it| leads.judges_distances(it));
            proptest::prop_assert!(better > worse || worse == 1.0, "{worse} {better}");
            proptest::prop_assert!((0.0..=1.0).contains(&better));
            // Nobody judges them perfectly without all the training or any experience.
            proptest::prop_assert!(leads.judges_distances(0.0) < 1.0 || taught == 1.0);
        }

        #[test]
        fn a_player_who_is_only_a_soldier_never_gets_the_squad_of_a_leader_who_loses_it(
            number in 1..size_of(SQUAD),
            standing in 0..=100,
        ) {
            let mut battle = platoon();
            proptest::prop_assume!(battle.can_be_a_soldier(SQUAD, number));
            battle.is_a_soldier(SQUAD, number, None);
            let leader = battle.squad_leader(SQUAD).unwrap();
            battle.fighters[leader].leads.standing = standing;
            battle.squad_leaders_answer();
            proptest::prop_assert_eq!(battle.number_in_the_squad(), Some(number));
            let after = battle.squad_leader(SQUAD).unwrap();
            proptest::prop_assert!(!battle.fighters[after].by_hand);
            let is_out = standing < COMMANDER_REMOVED_BELOW;
            let still_leads = battle.fighters[after].leads.standing == standing;
            proptest::prop_assert!(is_out || still_leads);
        }
    }
}
