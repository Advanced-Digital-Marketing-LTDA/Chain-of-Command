use serde::{Deserialize, Serialize};

use crate::skill::grown;
use crate::temperament::Temperament;
use crate::war::{Deed, RollCall};
use crate::{Ending, SeededRandom};

/// Standing, Trust and Fear go from 0 to this.
pub(crate) const MOST: i32 = 100;
/// The Standing and Trust that everyone starts with, Replacements included.
pub(crate) const START: i32 = 50;

/// Below this much Trust, squads hesitate.
const HESITATES_BELOW: i32 = 40;
/// Below this much Trust, squads refuse some commands.
const DISOBEYS_BELOW: i32 = 30;
/// Below this much Trust, a Platoon Leader refuses some Orders.
const REFUSES_BELOW: i32 = 45;
/// From this much Fear on, nobody refuses.
const TOO_AFRAID_TO_REFUSE: i32 = 50;
/// Above this much Fear, Platoon Leaders start to lie.
const LIES_ABOVE: i32 = 20;

/// Below this Standing, a superior may punish someone who did nothing wrong.
pub(crate) const LOW: i32 = 40;
const HIGH: i32 = 65;
/// How much each lie or disobedience adds to the chance of the next punishment.
const RISK_OF_AN_OFFENCE: f32 = 0.4;
/// Below this Standing, the Supreme Commander gives the Branch General's reserve to others.
const LOSES_THE_RESERVE_BELOW: i32 = 35;

/// Below this Standing, an AI Branch General has a unit's commander removed.
pub(crate) const COMMANDER_REMOVED_BELOW: i32 = 25;
/// What a day changes in the Standing of a unit's commander, and what it costs in their trust if the
/// Branch General's guns hit their men.
const DID_WELL: i32 = 5;
const DISOBEYED: i32 = -15;
const LIED: i32 = -8;
const HIT_BY_OWN_GUNS: i32 = -10;

/// How an AI Branch General punishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Harshness {
    Patient,
    Strict,
    /// The only kind who has anyone executed.
    Harsh,
}

/// What a superior does about someone, in the order they do it. Removal and Execution are the last
/// step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Punishment {
    Warning,
    /// No reserve and no engineers.
    WorseSupport,
    Removal,
    Execution,
}

/// An AI Platoon Leader or unit commander, as Headquarters knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Officer {
    pub temperament: Temperament,
    /// Picks the line in their service record that hints at it.
    pub service_record: u64,
    /// Whether they lied or disobeyed on an earlier day.
    pub(crate) offended: bool,
    pub(crate) skills: OfficerSkills,
    /// The fights they have led their men through.
    pub fights: u32,
}

/// What an officer does well or badly, in percent of an average one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OfficerSkills {
    /// Keeps up their men's Morale.
    leading: u8,
    /// Knows when to hold, fall back or ask for help.
    judgement: u8,
    /// Makes fewer mistakes in Reports.
    reporting: u8,
}

/// What an officer is known for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strength {
    Leading,
    Judgement,
    Reporting,
}

/// What a unit's commander and the Branch General think of each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regard {
    /// How much the Branch General has reason to trust them.
    pub standing: i32,
    /// How much they trust the Branch General.
    pub trust: i32,
    /// How much they fear the Branch General.
    pub fear: i32,
}

/// What the player's superior and subordinates think of them. It lasts from one day to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relations {
    /// Counted from 0.
    pub day: u32,
    /// With the Branch General, or with the Supreme Commander if the player is the Branch General.
    pub standing: i32,
    /// Of the squads, or of the officers under the player if they are the Branch General. Those are the
    /// unit commanders on average.
    pub trust: i32,
    /// Of the Platoon Leaders under the Branch General.
    pub fear: i32,
    /// The last punishment the player has had as Platoon Leader.
    pub punishment: Option<Punishment>,
    /// Of the AI Branch General.
    pub harshness: Harshness,
    /// Whether they started from zero and haven't earned any Standing to lose yet. Then only what they do
    /// wrong is punished.
    pub(crate) has_to_earn_it: bool,
}

/// What a day has changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub standing: i32,
    pub trust: i32,
    /// What the player's superior does to them.
    pub punishment: Option<Punishment>,
}

impl Officer {
    pub(crate) fn any(random: &mut SeededRandom) -> Self {
        Self {
            temperament: Temperament::any(random),
            service_record: random.next_u64(),
            offended: false,
            skills: OfficerSkills::AVERAGE,
            fights: 0,
        }
    }

    /// A unit's commander, whose service record also says what they are good at.
    pub(crate) fn of_a_unit(random: &mut SeededRandom) -> Self {
        let officer = Self::any(random);
        // The high bits. The low ones pick a line of the service record.
        let [.., leading, judgement, reporting] = officer.service_record.to_le_bytes();
        let percent = |byte: u8| 80 + byte % 41;
        Self {
            skills: OfficerSkills {
                leading: percent(leading),
                judgement: percent(judgement),
                reporting: percent(reporting),
            },
            ..officer
        }
    }

    /// What they do best.
    pub fn strength(&self) -> Strength {
        let OfficerSkills {
            leading,
            judgement,
            reporting,
        } = self.skills;
        if leading >= judgement.max(reporting) {
            Strength::Leading
        } else if judgement >= reporting {
            Strength::Judgement
        } else {
            Strength::Reporting
        }
    }

    /// A Skill of theirs with everything they have learned, where 1 is average and new.
    fn skill(&self, percent: u8) -> f32 {
        const EACH_FIGHT_TEACHES: f32 = 0.15;
        let experience = (0..self.fights).fold(0.0, |so_far, _| {
            crate::skill::learned(so_far, EACH_FIGHT_TEACHES)
        });
        f32::from(percent) / 100.0 * grown(experience)
    }

    pub(crate) fn leading(&self) -> f32 {
        self.skill(self.skills.leading)
    }

    pub(crate) fn judgement(&self) -> f32 {
        self.skill(self.skills.judgement)
    }

    pub(crate) fn reporting(&self) -> f32 {
        self.skill(self.skills.reporting)
    }
}

impl OfficerSkills {
    const AVERAGE: Self = Self {
        leading: 100,
        judgement: 100,
        reporting: 100,
    };
}

impl Regard {
    /// They hardly know each other, but have heard this about the Branch General.
    pub(crate) fn new(trust: i32, fear: i32) -> Self {
        Self {
            standing: START,
            trust,
            fear,
        }
    }

    /// Whoever replaces them has heard the same, and nobody knows them yet.
    pub(crate) fn of_a_replacement(self) -> Self {
        Self::new(self.trust, self.fear)
    }

    /// The chance that they refuse an Order. Fear keeps them from it.
    pub(crate) fn refuses(&self) -> f32 {
        share(REFUSES_BELOW - self.trust, 60)
            * share(TOO_AFRAID_TO_REFUSE - self.fear, TOO_AFRAID_TO_REFUSE)
    }

    /// The chance that they lie until they are replaced or the day is over.
    pub(crate) fn lies(&self) -> f32 {
        share(self.fear - LIES_ABOVE, 60)
    }

    /// The Branch General has punished them or someone they know.
    pub(crate) fn hears_of_a_punishment(&mut self, punishment: Punishment, guilty: bool) {
        let (fear, trust) = match (punishment, guilty) {
            (Punishment::Execution, true) => (35, -5),
            (Punishment::Execution, false) => (35, -30),
            (_, true) => (15, 0),
            (_, false) => (15, -10),
        };
        self.fear = within(self.fear + fear);
        self.trust = within(self.trust + trust);
    }

    /// What a day has changed. `losses` is the part of their men that it cost, from 0 to 1.
    pub(crate) fn after_a_day(self, day: DayOfAUnit) -> Self {
        let shelled = if day.was_shelled { HIT_BY_OWN_GUNS } else { 0 };
        let disobeyed = if day.disobeyed { DISOBEYED } else { 0 };
        let did = if day.disobeyed || day.lies > 0 {
            disobeyed + LIED * few(day.lies)
        } else {
            DID_WELL
        };
        Self {
            standing: within(self.standing + did),
            trust: within(self.trust + trust_after(day.losses) + shelled),
            ..self
        }
    }

    /// What all of them think on average, as trust and fear.
    pub(crate) fn of_all(all: impl Iterator<Item = Self> + Clone) -> (i32, i32) {
        let mean = |of: fn(Self) -> i32| {
            let sum: i32 = all.clone().map(of).sum();
            (sum as f32 / all.clone().count() as f32).round() as i32
        };
        (mean(|regard| regard.trust), mean(|regard| regard.fear))
    }
}

/// What a unit has been through and done in a day.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DayOfAUnit {
    /// The part of its men that it lost, from 0 to 1.
    pub losses: f32,
    /// Whether the Branch General's own guns killed any of them.
    pub was_shelled: bool,
    pub disobeyed: bool,
    pub lies: usize,
}

impl Verdict {
    pub(crate) const NOTHING: Self = Self {
        standing: 0,
        trust: 0,
        punishment: None,
    };
}

impl Relations {
    /// Everyone is a stranger. This number decides how harsh an AI Branch General is.
    pub(crate) fn new(number: u64) -> Self {
        let harshness = match number % 3 {
            0 => Harshness::Patient,
            1 => Harshness::Strict,
            _ => Harshness::Harsh,
        };
        Self {
            day: 0,
            standing: START,
            trust: START,
            fear: 0,
            punishment: None,
            harshness,
            has_to_earn_it: false,
        }
    }

    /// The same superior, for someone whom nobody trusts yet.
    pub(crate) fn starting_over(self) -> Self {
        Self {
            standing: 0,
            trust: 0,
            has_to_earn_it: true,
            ..self.of_a_replacement()
        }
    }

    /// The losses an AI Branch General wants to read before sending the reserve. None are enough
    /// for someone who is being punished.
    pub fn losses_worth_a_reserve(&self) -> Option<usize> {
        if self.punishment >= Some(Punishment::WorseSupport) {
            None
        } else if self.standing >= HIGH {
            Some(5)
        } else if self.standing >= LOW {
            Some(8)
        } else {
            Some(12)
        }
    }

    /// Whether an AI Branch General sends engineers, radios and supplies when asked.
    pub(crate) fn gets_support(&self) -> bool {
        self.punishment < Some(Punishment::WorseSupport)
    }

    /// Whether the Supreme Commander lets the Branch General have a reserve.
    pub fn has_a_reserve(&self) -> bool {
        self.standing >= LOSES_THE_RESERVE_BELOW
    }

    /// The longest a squad waits before it does what it was told, in seconds.
    pub(crate) fn hesitation(&self) -> u64 {
        u64::from((HESITATES_BELOW - self.trust).max(0).unsigned_abs()) / 2
    }

    /// The chance that a squad ignores a command.
    pub(crate) fn squad_disobeys(&self) -> f32 {
        share(DISOBEYS_BELOW - self.trust, 60)
    }

    /// Whether the Platoon Leader sends the player's squad more men when asked.
    pub(crate) fn gets_help(&self) -> bool {
        self.punishment < Some(Punishment::WorseSupport) && self.standing >= LOW
    }

    /// The squads have heard whom the Platoon Leader praised or blamed.
    pub(crate) fn squads_hear_of_it(&mut self, trust: i32) {
        self.trust = within(self.trust + trust);
    }

    /// What the Platoon Leader under this Branch General thinks of them.
    pub(crate) fn regard(&self) -> Regard {
        Regard::new(self.trust, self.fear)
    }

    /// The Branch General has punished their Platoon Leader.
    pub(crate) fn punish_officer(&mut self, punishment: Punishment, guilty: bool) {
        let mut regard = self.regard();
        regard.hears_of_a_punishment(punishment, guilty);
        (self.trust, self.fear) = (regard.trust, regard.fear);
        self.answers_for(punishment, guilty);
    }

    /// The Supreme Commander hears that the Branch General has punished someone.
    pub(crate) fn answers_for(&mut self, punishment: Punishment, guilty: bool) {
        if punishment == Punishment::Execution && !guilty {
            self.standing = within(self.standing - 20);
        }
    }

    /// What the day does to a Platoon Leader who saw the end of it.
    pub(crate) fn judge_leader(
        &self,
        roll_call: RollCall,
        losses: f32,
        random: &mut SeededRandom,
    ) -> Verdict {
        let served = roll_call.reason_served;
        let deed = match roll_call.deed {
            Deed::Obeyed if served => 6,
            Deed::Obeyed => -6,
            // Those who lead the men below them share the blame.
            Deed::MenRan => -6,
            Deed::Improvised if served => 14,
            Deed::Improvised => -16,
            Deed::RefusedOpenly => -12,
            Deed::DisobeyedInSecret => -22,
            Deed::Ran | Deed::Wandered => unreachable!("only a soldier does that"),
        };
        let standing = deed - 8 * few(roll_call.lies) - 4 * few(roll_call.ignored_demands);
        let left = if self.has_to_earn_it {
            0
        } else {
            (LOW - within(self.standing + standing)).max(0)
        };
        let risk = RISK_OF_AN_OFFENCE * roll_call.offences() as f32 + share(left, LOW);
        let punished = random.chance(risk);
        Verdict {
            standing,
            trust: trust_after(losses),
            punishment: punished.then(|| self.next_punishment(roll_call.offences() > 0)),
        }
    }

    fn next_punishment(&self, offended: bool) -> Punishment {
        match self.punishment {
            None => Punishment::Warning,
            Some(Punishment::Warning) => Punishment::WorseSupport,
            Some(_) if self.harshness == Harshness::Harsh && offended => Punishment::Execution,
            Some(_) => Punishment::Removal,
        }
    }

    /// What the day does to the Branch General, whom nobody removes.
    pub(crate) fn judge_general(ending: Ending, losses: f32) -> Verdict {
        // The Supreme Commander wants the line held.
        let standing = match ending {
            Ending::Held => 6,
            Ending::GivenUp => -8,
            Ending::Overrun => -14,
        };
        Verdict {
            standing,
            trust: trust_after(losses),
            punishment: None,
        }
    }

    /// The same people a day later.
    pub(crate) fn after(self, verdict: Verdict) -> Self {
        let standing = within(self.standing + verdict.standing);
        Self {
            day: self.day + 1,
            standing,
            has_to_earn_it: self.has_to_earn_it && standing < LOW,
            trust: within(self.trust + verdict.trust),
            punishment: self.punishment.max(verdict.punishment),
            ..self
        }
    }

    /// A Replacement takes over from the player, and nobody knows them yet.
    pub(crate) fn of_a_replacement(self) -> Self {
        Self {
            standing: START,
            trust: START,
            fear: 0,
            punishment: None,
            has_to_earn_it: false,
            ..self
        }
    }
}

impl RollCall {
    /// Lies, and disobedience that didn't pay off.
    fn offences(&self) -> usize {
        self.lies + usize::from(self.disobeyed())
    }

    pub(crate) fn disobeyed(&self) -> bool {
        match self.deed {
            Deed::Obeyed | Deed::MenRan => false,
            Deed::Ran | Deed::Wandered => true,
            Deed::Improvised => !self.reason_served,
            Deed::RefusedOpenly | Deed::DisobeyedInSecret => true,
        }
    }
}

/// Men follow whoever brings them back.
fn trust_after(losses: f32) -> i32 {
    match losses {
        ..0.25 => 10,
        ..0.5 => 0,
        ..0.75 => -12,
        _ => -24,
    }
}

/// Nobody is blamed for more than three of the same thing in a day.
fn few(times: usize) -> i32 {
    times.min(3) as i32
}

fn within(value: i32) -> i32 {
    value.clamp(0, MOST)
}

fn share(part: i32, whole: i32) -> f32 {
    (part as f32 / whole as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUIET: DayOfAUnit = DayOfAUnit {
        losses: 0.0,
        was_shelled: false,
        disobeyed: false,
        lies: 0,
    };

    /// The Standing and Trust that a day leaves of 50 each.
    fn after(day: DayOfAUnit) -> (i32, i32) {
        let regard = Regard::new(50, 7).after_a_day(day);
        assert_eq!(regard.fear, 7);
        (regard.standing, regard.trust)
    }

    #[test]
    fn a_day_changes_what_a_commander_and_the_general_think_of_each_other() {
        assert_eq!(after(QUIET), (55, 60));
        for (losses, trust) in [(0.24, 60), (0.25, 50), (0.5, 38), (0.75, 26)] {
            assert_eq!(after(DayOfAUnit { losses, ..QUIET }), (55, trust));
        }
        let was_shelled = true;
        assert_eq!(
            after(DayOfAUnit {
                was_shelled,
                ..QUIET
            }),
            (55, 50)
        );
        for (disobeyed, lies, standing) in [
            (true, 0, 35),
            (false, 1, 42),
            (false, 3, 26),
            (false, 9, 26),
            (true, 2, 19),
        ] {
            let day = DayOfAUnit {
                disobeyed,
                lies,
                ..QUIET
            };
            assert_eq!(after(day), (standing, 60));
        }
    }

    #[test]
    fn standing_and_trust_stay_between_0_and_100() {
        let mut regard = Regard::new(50, 0);
        for _ in 0..12 {
            regard = regard.after_a_day(QUIET);
        }
        assert_eq!((regard.standing, regard.trust), (100, 100));
        for _ in 0..12 {
            regard = regard.after_a_day(DayOfAUnit {
                losses: 1.0,
                disobeyed: true,
                ..QUIET
            });
        }
        assert_eq!((regard.standing, regard.trust), (0, 0));
    }

    #[test]
    fn a_punishment_frightens_and_an_unfair_one_costs_trust() {
        for (punishment, guilty, trust, fear) in [
            (Punishment::Removal, true, 50, 15),
            (Punishment::Removal, false, 40, 15),
            (Punishment::Execution, true, 45, 35),
            (Punishment::Execution, false, 20, 35),
        ] {
            let mut regard = Regard::new(50, 0);
            regard.hears_of_a_punishment(punishment, guilty);
            assert_eq!((regard.trust, regard.fear), (trust, fear));
        }
    }

    #[test]
    fn a_replacement_has_heard_of_the_general_but_is_unknown() {
        let old = Regard {
            standing: 12,
            trust: 30,
            fear: 40,
        };
        let new = Regard {
            standing: 50,
            ..old
        };
        assert_eq!(old.of_a_replacement(), new);
    }

    #[test]
    fn whoever_starts_from_zero_is_only_punished_for_what_they_do_wrong() {
        let random = &mut SeededRandom::new(1);
        let mut they = Relations::new(1).starting_over();
        assert_eq!((they.standing, they.trust), (0, 0));
        let did = |deed| RollCall {
            deed,
            reason_served: true,
            lies: 0,
            ignored_demands: 0,
        };
        let punished = |they: &Relations, deed, random: &mut SeededRandom| {
            let days = (0..500).map(|_| they.judge_leader(did(deed), 0.0, random));
            days.filter(|day| day.punishment.is_some()).count()
        };
        assert_eq!(punished(&they, Deed::Obeyed, random), 0);
        let refused = punished(&they, Deed::RefusedOpenly, random);
        assert!((150..250).contains(&refused), "{refused}");
        for _ in 0..7 {
            assert!(they.has_to_earn_it);
            they = they.after(they.judge_leader(did(Deed::Obeyed), 0.0, random));
        }
        // From here on they have something to lose.
        assert_eq!((they.standing, they.has_to_earn_it), (42, false));
        they.standing = 10;
        assert!(punished(&they, Deed::Obeyed, random) > 200);
        assert!(!they.starting_over().of_a_replacement().has_to_earn_it);
    }

    #[test]
    fn distrust_makes_them_refuse_and_fear_makes_them_lie() {
        let near = |is: f32, should_be: f32| assert!((is - should_be).abs() < 1e-5, "{is}");
        for (trust, fear, refuses, lies) in [
            (45, 0, 0.0, 0.0),
            (15, 0, 0.5, 0.0),
            (15, 25, 0.25, 5.0 / 60.0),
            (0, 50, 0.0, 0.5),
        ] {
            let regard = Regard::new(trust, fear);
            near(regard.refuses(), refuses);
            near(regard.lies(), lies);
        }
    }

    #[test]
    fn everyone_together_thinks_what_they_think_on_average() {
        let all = [(10, 0), (20, 5), (45, 5)].map(|(trust, fear)| Regard::new(trust, fear));
        assert_eq!(Regard::of_all(all.into_iter()), (25, 3));
    }

    fn with_skills(leading: u8, judgement: u8, reporting: u8) -> Officer {
        Officer {
            skills: OfficerSkills {
                leading,
                judgement,
                reporting,
            },
            ..Officer::any(&mut SeededRandom::new(1))
        }
    }

    #[test]
    fn an_officer_is_known_for_what_they_do_best() {
        for (skills, strength) in [
            ((110, 100, 90), Strength::Leading),
            ((110, 90, 100), Strength::Leading),
            ((90, 110, 100), Strength::Judgement),
            ((100, 90, 110), Strength::Reporting),
        ] {
            let (leading, judgement, reporting) = skills;
            let officer = with_skills(leading, judgement, reporting);
            assert_eq!(officer.strength(), strength);
        }
    }

    #[test]
    fn every_fight_makes_an_officer_better_at_everything() {
        let mut officer = with_skills(80, 100, 120);
        let all = |it: &Officer| [it.leading(), it.judgement(), it.reporting()];
        assert_eq!(all(&officer), [0.8, 1.0, 1.2]);
        officer.fights = 1;
        for (is, should_be) in all(&officer).into_iter().zip([0.86, 1.075, 1.29]) {
            assert!((is - should_be).abs() < 1e-5);
        }
        officer.fights = 60;
        assert!(officer.judgement() > 1.49 && officer.judgement() <= 1.5);
    }

    #[test]
    fn commanders_differ_by_up_to_a_fifth() {
        let random = &mut SeededRandom::new(1);
        let all: Vec<Officer> = (0..500).map(|_| Officer::of_a_unit(random)).collect();
        for of in [Officer::leading, Officer::judgement, Officer::reporting] {
            let skills = || all.iter().map(of);
            assert_eq!(skills().fold(f32::INFINITY, f32::min), 0.8);
            assert_eq!(skills().fold(0.0, f32::max), 1.2);
        }
    }
}
