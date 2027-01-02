use serde::{Deserialize, Serialize};

use crate::own_men::OwnMan;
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
/// How much less than the leader before him the squads trust whoever takes over. A leader whom they
/// trusted less than anyone they don't know is no reason to trust the next one less.
const TRUSTS_THE_NEXT_LESS: i32 = 10;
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
/// What it costs someone in the trust of those who follow them when they are seen to hit one of their own.
const AN_ACCIDENT: i32 = -5;
const A_MURDER: i32 = -25;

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
        share(REFUSES_BELOW - self.trust, 60) * self.dares_to_refuse()
    }

    /// The chance that someone who won't do what they are told says so.
    pub(crate) fn dares_to_refuse(&self) -> f32 {
        share(TOO_AFRAID_TO_REFUSE - self.fear, TOO_AFRAID_TO_REFUSE)
    }

    /// The chance that they lie until they are replaced or the day is over.
    pub(crate) fn lies(&self) -> f32 {
        share(self.fear - LIES_ABOVE, 60)
    }

    /// This has come of an Order that they had.
    pub(crate) fn is_judged(self, standing: i32) -> Self {
        Self {
            standing: within(self.standing + standing),
            ..self
        }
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

    /// The same superior, for someone who takes over from a leader whom the squads trusted this much. They
    /// give him the benefit of the doubt, but Headquarters doesn't.
    pub(crate) fn starting_over(self, trusted: i32) -> Self {
        Self {
            standing: 0,
            trust: trusted.max(START) - TRUSTS_THE_NEXT_LESS,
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

    /// Those who follow someone have seen what they did to a man of their own.
    pub(crate) fn has_hit_an_own_man(&mut self, what: OwnMan) {
        self.trust = within(
            self.trust
                + match what {
                    OwnMan::Accident => AN_ACCIDENT,
                    OwnMan::Murder => A_MURDER,
                },
        );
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
            Deed::Obeyed => Self::judge_an_order(true, served),
            // Those who lead the men below them share the blame.
            Deed::MenRan => -6,
            Deed::Improvised => Self::judge_an_order(false, served),
            Deed::RefusedOpenly => -12,
            Deed::DisobeyedInSecret | Deed::Murdered => -22,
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

    /// What it does to someone's Standing that they obeyed an Order or did something else, and that it went
    /// well or badly.
    pub(crate) fn judge_an_order(was_obeyed: bool, went_well: bool) -> i32 {
        match (was_obeyed, went_well) {
            (true, true) => 6,
            (true, false) => -6,
            (false, true) => 14,
            (false, false) => -16,
        }
    }

    /// What a day does to a Division General whom others command. They judge by their Orders, and whoever has
    /// lost their confidence is removed. Someone who starts from zero has to earn it first.
    pub(crate) fn judge_a_division(&self, standing: i32, losses: f32) -> Verdict {
        let tomorrow = within(self.standing + standing);
        let is_removed = !self.has_to_earn_it && tomorrow < COMMANDER_REMOVED_BELOW;
        Verdict {
            standing,
            trust: trust_after(losses),
            punishment: is_removed.then_some(Punishment::Removal),
        }
    }

    /// Whether these losses, from 0 to 1, are few for a day.
    pub(crate) fn are_few(losses: f32) -> bool {
        trust_after(losses) > 0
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
            Deed::RefusedOpenly | Deed::DisobeyedInSecret | Deed::Murdered => true,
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

pub(crate) fn within(value: i32) -> i32 {
    value.clamp(0, MOST)
}

pub(crate) fn share(part: i32, whole: i32) -> f32 {
    (part as f32 / whole as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const PEOPLE: usize = 2_000;
    const PUNISHMENTS: [Punishment; 4] = [
        Punishment::Warning,
        Punishment::WorseSupport,
        Punishment::Removal,
        Punishment::Execution,
    ];

    fn regard() -> impl Strategy<Value = Regard> {
        (0..=MOST, 0..=MOST, 0..=MOST).prop_map(|(standing, trust, fear)| Regard {
            standing,
            trust,
            fear,
        })
    }

    fn losses() -> impl Strategy<Value = f32> {
        (0..=100_u8).prop_map(|hundredths| f32::from(hundredths) / 100.0)
    }

    fn day() -> impl Strategy<Value = DayOfAUnit> {
        (losses(), any::<bool>(), any::<bool>(), 0..6_usize).prop_map(
            |(losses, was_shelled, disobeyed, lies)| DayOfAUnit {
                losses,
                was_shelled,
                disobeyed,
                lies,
            },
        )
    }

    fn punishment() -> impl Strategy<Value = Punishment> {
        prop::sample::select(&PUNISHMENTS[..])
    }

    fn relations() -> impl Strategy<Value = Relations> {
        let harshness = prop::sample::select(vec![
            Harshness::Patient,
            Harshness::Strict,
            Harshness::Harsh,
        ]);
        (
            0..100_u32,
            regard(),
            prop::option::of(punishment()),
            harshness,
            any::<bool>(),
        )
            .prop_map(
                |(day, regard, punishment, harshness, has_to_earn_it)| Relations {
                    day,
                    standing: regard.standing,
                    trust: regard.trust,
                    fear: regard.fear,
                    punishment,
                    harshness,
                    has_to_earn_it,
                },
            )
    }

    fn roll_call() -> impl Strategy<Value = RollCall> {
        let deed = prop::sample::select(vec![
            Deed::Obeyed,
            Deed::MenRan,
            Deed::Improvised,
            Deed::RefusedOpenly,
            Deed::DisobeyedInSecret,
        ]);
        (deed, any::<bool>(), 0..6_usize, 0..6_usize).prop_map(
            |(deed, reason_served, lies, ignored_demands)| RollCall {
                deed,
                reason_served,
                lies,
                ignored_demands,
            },
        )
    }

    fn officer() -> impl Strategy<Value = Officer> {
        (
            any::<u64>(),
            80..=120_u8,
            80..=120_u8,
            80..=120_u8,
            0..10_u32,
        )
            .prop_map(|(seed, leading, judgement, reporting, fights)| Officer {
                skills: OfficerSkills {
                    leading,
                    judgement,
                    reporting,
                },
                fights,
                ..Officer::any(&mut SeededRandom::new(seed))
            })
    }

    fn skills(of: &Officer) -> [f32; 3] {
        [of.leading(), of.judgement(), of.reporting()]
    }

    /// Whether it is more, or can't be.
    fn rises(from: i32, to: i32) -> bool {
        to > from && to <= MOST || from == MOST && to == MOST
    }

    fn falls(from: i32, to: i32) -> bool {
        to < from && to >= 0 || from == 0 && to == 0
    }

    fn judged(they: &Relations, day: RollCall, losses: f32, seed: u64) -> Verdict {
        they.judge_leader(day, losses, &mut SeededRandom::new(seed))
    }

    #[test]
    fn trust_falls_in_steps_from_a_cheap_day_to_a_disaster() {
        let changes = || (0..=100_u8).map(|percent| trust_after(f32::from(percent) / 100.0));
        assert!(changes().any(|change| change == 0));
        assert!(changes().any(|change| change < 0 && change > trust_after(1.0)));
    }

    proptest! {
        #[test]
        fn faithful_commanders_gain_standing_and_lies_and_disobedience_cost_it(
            before in regard(), day in day(),
        ) {
            let standing = |disobeyed, lies| {
                before.after_a_day(DayOfAUnit { disobeyed, lies, ..day }).standing
            };
            prop_assert!(rises(before.standing, standing(false, 0)));
            prop_assert!(falls(before.standing, standing(true, 0)));
            prop_assert!(falls(before.standing, standing(false, 1)));
            prop_assert!(falls(standing(true, day.lies), standing(true, day.lies + 1)) || day.lies > 1);
            prop_assert!(standing(day.disobeyed, day.lies + 1) <= standing(day.disobeyed, day.lies));
            prop_assert!(falls(standing(false, day.lies + 1), standing(true, day.lies + 1)));
            prop_assert_eq!(before.after_a_day(day).fear, before.fear);
        }

        #[test]
        fn nobody_is_blamed_without_end_for_the_same_thing(times in 0..1_000_usize) {
            prop_assert!(few(0) == 0 && few(1) == 1 && few(times) <= few(times + 1));
            prop_assert!(few(times) <= times as i32 && few(times) < 10);
        }

        #[test]
        fn men_trust_whoever_brings_them_back(before in regard(), day in day(), more in losses()) {
            let trust = |losses, was_shelled| {
                before.after_a_day(DayOfAUnit { losses, was_shelled, ..day }).trust
            };
            prop_assert!(rises(before.trust, trust(0.0, false)));
            prop_assert!(falls(before.trust, trust(1.0, false)));
            prop_assert!(trust(day.losses.max(more), false) <= trust(day.losses.min(more), false));
            // A day's changes are added up first, so the limits can hide one of them.
            let (spared, shelled) = (trust(day.losses, false), trust(day.losses, true));
            prop_assert!(shelled < spared || shelled == MOST || spared == 0);

            let (all_back, some) = (trust_after(0.0), trust_after(day.losses));
            for ending in [Ending::Held, Ending::GivenUp, Ending::Overrun] {
                prop_assert_eq!(Relations::judge_general(ending, day.losses).trust, some);
            }
            prop_assert!(all_back > 0 && some <= all_back && trust_after(1.0) < 0);
        }

        #[test]
        fn punishments_frighten_and_unfair_ones_cost_trust(
            before in regard(), they in relations(), punishment in punishment(), guilty: bool,
        ) {
            let after = |punishment, guilty| {
                let mut after = before;
                after.hears_of_a_punishment(punishment, guilty);
                after
            };
            let heard = after(punishment, guilty);
            prop_assert!(rises(before.fear, heard.fear));
            prop_assert!(heard.trust <= before.trust);
            prop_assert_eq!(heard.standing, before.standing);
            prop_assert!(falls(before.trust, after(punishment, false).trust));
            prop_assert!(falls(after(punishment, true).trust, after(punishment, false).trust));
            let execution = after(Punishment::Execution, guilty);
            prop_assert!(execution.fear >= heard.fear && execution.trust <= heard.trust);
            let other = after(Punishment::Removal, guilty);
            prop_assert!(rises(other.fear, execution.fear) && falls(other.trust, execution.trust));

            let mut general = they;
            general.punish_officer(punishment, guilty);
            let mut regard = they.regard();
            regard.hears_of_a_punishment(punishment, guilty);
            prop_assert_eq!((general.trust, general.fear), (regard.trust, regard.fear));
            let is_murder = punishment == Punishment::Execution && !guilty;
            if is_murder {
                prop_assert!(falls(they.standing, general.standing));
                let mut best = Relations { standing: MOST, ..they };
                best.answers_for(punishment, guilty);
                let cost = MOST - best.standing;
                prop_assert_eq!(general.standing, within(they.standing - cost));
            } else {
                prop_assert_eq!(general.standing, they.standing);
            }
            // Nobody holds a fair punishment against the general, unless someone died of it.
            prop_assert_eq!(after(Punishment::Removal, true).trust, before.trust);
        }

        #[test]
        fn replacements_are_unknown_and_know_what_everyone_knows(before in regard(), they in relations(), trusted in 0..=MOST) {
            let next = before.of_a_replacement();
            prop_assert_eq!(next, Regard { standing: START, ..before });
            prop_assert_eq!(they.regard(), Regard::new(they.trust, they.fear));
            prop_assert_eq!(they.regard().standing, START);

            let new = Relations { standing: START, trust: START, fear: 0, punishment: None, has_to_earn_it: false, ..they };
            prop_assert_eq!(they.of_a_replacement(), new);
            let next = they.starting_over(trusted);
            prop_assert_eq!(next, Relations { standing: 0, trust: next.trust, has_to_earn_it: true, ..new });
            prop_assert_eq!(next.trust, (trusted - TRUSTS_THE_NEXT_LESS).max(START - TRUSTS_THE_NEXT_LESS));
            // No squad refuses someone only because he is new.
            prop_assert_eq!(next.squad_disobeys(), 0.0);
        }

        #[test]
        fn distrust_makes_people_refuse_and_fear_makes_them_lie(before in regard(), less in 1..=MOST) {
            let with = |trust: i32, fear: i32| Regard::new(within(trust), within(fear));
            let Regard { trust, fear, .. } = before;
            let refuses = before.refuses();
            prop_assert!((0.0..=1.0).contains(&refuses));
            prop_assert_eq!(refuses > 0.0, trust < REFUSES_BELOW && fear < TOO_AFRAID_TO_REFUSE);
            prop_assert!(with(trust - less, fear).refuses() > refuses || refuses == 0.0 || trust == 0);
            prop_assert!(with(trust, fear + less).refuses() < refuses || refuses == 0.0);

            let lies = before.lies();
            prop_assert!((0.0..=1.0).contains(&lies));
            prop_assert_eq!(lies > 0.0, fear > LIES_ABOVE);
            prop_assert!(with(trust, fear + less).lies() > lies || lies == 1.0 || fear + less <= LIES_ABOVE || fear == MOST);
            prop_assert_eq!(with(trust - less, fear).lies(), lies);
        }

        #[test]
        fn squads_hesitate_and_disobey_the_less_they_trust(they in relations(), less in 2..=MOST) {
            let less_trusted = Relations { trust: within(they.trust - less), ..they };
            let (waits, disobeys) = (they.hesitation(), they.squad_disobeys());
            prop_assert!((0.0..=1.0).contains(&disobeys));
            prop_assert_eq!(disobeys > 0.0, they.trust < DISOBEYS_BELOW);
            prop_assert!(less_trusted.squad_disobeys() > disobeys || disobeys == 0.0 || they.trust == 0);
            prop_assert!(they.trust < HESITATES_BELOW || waits == 0);
            prop_assert!(they.trust > HESITATES_BELOW - 2 || waits > 0);
            let can_hesitate_more = they.trust >= 2 && less_trusted.trust < HESITATES_BELOW - 1;
            prop_assert!(less_trusted.hesitation() > waits || !can_hesitate_more);

            let mut praised = they;
            praised.squads_hear_of_it(less);
            prop_assert_eq!(praised, Relations { trust: within(they.trust + less), ..they });
            let mut blamed = they;
            blamed.squads_hear_of_it(-less);
            prop_assert_eq!(blamed, less_trusted);
        }

        #[test]
        fn everyone_together_thinks_what_they_think_on_average(
            all in prop::collection::vec(regard(), 1..12),
        ) {
            let (trust, fear) = Regard::of_all(all.iter().copied());
            let turned = Regard::of_all(all.iter().rev().copied());
            prop_assert_eq!((trust, fear), turned);
            let count = all.len() as i32;
            for (mean, sum) in [
                (trust, all.iter().map(|it| it.trust).sum::<i32>()),
                (fear, all.iter().map(|it| it.fear).sum::<i32>()),
            ] {
                prop_assert!(2 * (mean * count - sum).abs() <= count, "{mean} of {count} for {sum}");
            }
        }

        #[test]
        fn an_officer_is_known_for_what_they_do_best(they in officer()) {
            let [leading, judgement, reporting] = skills(&they);
            let known = match they.strength() {
                Strength::Leading => leading,
                Strength::Judgement => judgement,
                Strength::Reporting => reporting,
            };
            prop_assert!(known >= leading && known >= judgement && known >= reporting);
        }

        #[test]
        fn every_fight_teaches_an_officer_everything_a_little_less(they in officer()) {
            let after = |fights| skills(&Officer { fights, ..they });
            let percent = [they.skills.leading, they.skills.judgement, they.skills.reporting];
            for (which, percent) in percent.into_iter().enumerate() {
                let new = f32::from(percent) / 100.0;
                let now = after(they.fights)[which];
                let (next, later) = (after(they.fights + 1)[which], after(they.fights + 2)[which]);
                prop_assert!((after(0)[which] - new).abs() < 1e-6);
                prop_assert!(now < next && next < later && later - next < next - now);
                prop_assert!(later <= new * grown(1.0));
            }
        }

        #[test]
        fn commanders_differ_around_the_average(seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let all: Vec<_> = (0..PEOPLE).map(|_| Officer::of_a_unit(random)).collect();
            for of in [Officer::leading, Officer::judgement, Officer::reporting] {
                let skills = || all.iter().map(of);
                let mean = skills().sum::<f32>() / PEOPLE as f32;
                prop_assert!((mean - 1.0).abs() < 0.03, "{mean}");
                let (worst, best) = (skills().fold(f32::INFINITY, f32::min), skills().fold(0.0, f32::max));
                prop_assert!(worst < best);
                prop_assert!((best + worst - 2.0).abs() < 1e-5, "{best}");
            }
            for strength in [Strength::Leading, Strength::Judgement, Strength::Reporting] {
                prop_assert!(all.iter().any(|it| it.strength() == strength));
            }
            let unknown = Officer::any(random);
            prop_assert_eq!(skills(&unknown), [1.0; 3]);
            for it in all.iter().chain([&unknown]) {
                prop_assert!(!it.offended && it.fights == 0);
            }
        }

        #[test]
        fn help_depends_on_standing_and_punishment(they in relations(), more in 1..=MOST) {
            let helped = they.punishment.is_none_or(|it| it == Punishment::Warning);
            prop_assert_eq!(they.gets_support(), helped);
            prop_assert_eq!(they.gets_help(), helped && they.standing >= LOW);
            prop_assert_eq!(they.has_a_reserve(), they.standing >= LOSES_THE_RESERVE_BELOW);
            prop_assert_eq!(they.losses_worth_a_reserve().is_some(), helped);

            let with = |standing| Relations { standing: within(standing), punishment: None, ..they };
            let needs = |standing| with(standing).losses_worth_a_reserve();
            prop_assert!(needs(they.standing + more) <= needs(they.standing));
            prop_assert!(needs(LOW) < needs(LOW - 1) && needs(HIGH) < needs(HIGH - 1));
            prop_assert!(needs(MOST) > Some(0));
        }

        #[test]
        fn a_leader_is_judged_by_what_they_did(they in relations(), day in roll_call(), lost in losses(), seed: u64) {
            let standing = |day| judged(&they, day, lost, seed).standing;
            let did = |deed, reason_served| standing(RollCall { deed, reason_served, ..day });
            let obeyed = did(Deed::Obeyed, true);
            prop_assert!(did(Deed::Improvised, true) > obeyed);
            prop_assert!(obeyed > did(Deed::Obeyed, false));
            prop_assert!(did(Deed::Obeyed, false) > did(Deed::Improvised, false));
            prop_assert!(obeyed > did(Deed::MenRan, day.reason_served));
            prop_assert!(did(Deed::Obeyed, false) > did(Deed::RefusedOpenly, day.reason_served));
            prop_assert!(did(Deed::RefusedOpenly, day.reason_served) > did(Deed::DisobeyedInSecret, day.reason_served));

            let honest = RollCall { deed: Deed::Obeyed, reason_served: true, lies: 0, ignored_demands: 0 };
            prop_assert!(standing(honest) > 0);
            for deed in [Deed::MenRan, Deed::RefusedOpenly, Deed::DisobeyedInSecret] {
                let blamed = standing(RollCall { deed, ..honest });
                prop_assert!(blamed < 0);
            }
            let liar = standing(RollCall { lies: 1, ..honest });
            prop_assert!(liar < 0);
            let lied = |lies| standing(RollCall { lies, ..day });
            prop_assert!(lied(1) < lied(0) && lied(day.lies + 1) <= lied(day.lies));
            let ignored = |ignored_demands| standing(RollCall { ignored_demands, ..day });
            prop_assert!(ignored(1) < ignored(0));
            prop_assert!(ignored(day.ignored_demands + 1) <= ignored(day.ignored_demands));
            prop_assert_eq!(judged(&they, day, lost, seed).trust, trust_after(lost));
        }

        #[test]
        fn only_disobedience_that_did_not_pay_off_is_an_offence(day in roll_call()) {
            let disobeyed = match day.deed {
                Deed::Obeyed | Deed::MenRan => false,
                Deed::Improvised => !day.reason_served,
                Deed::RefusedOpenly | Deed::DisobeyedInSecret => true,
                Deed::Ran | Deed::Wandered | Deed::Murdered => true,
            };
            prop_assert_eq!(day.disobeyed(), disobeyed);
            prop_assert_eq!(day.offences(), day.lies + usize::from(disobeyed));
        }

        #[test]
        fn offences_and_low_standing_bring_punishment(
            they in relations(), day in roll_call(), lower in 1..=MOST, seed: u64,
        ) {
            let punished = |they: &Relations, day| judged(they, day, 0.0, seed).punishment.is_some();
            let is_punished = punished(&they, day);
            let honest = RollCall { deed: Deed::Obeyed, reason_served: true, lies: 0, ignored_demands: 0 };
            let has_standing = Relations { standing: MOST, ..they };
            let newcomer = Relations { has_to_earn_it: true, ..they };
            let known = Relations { has_to_earn_it: false, ..they };
            prop_assert!(!punished(&has_standing, honest) && !punished(&newcomer, honest));

            let worse = RollCall { lies: day.lies + 1, ..day };
            let distrusted = Relations { standing: within(they.standing - lower), ..they };
            for more_likely in [punished(&they, worse), punished(&distrusted, day), punished(&known, day)] {
                prop_assert!(more_likely || !is_punished);
            }

            let hopeless = Relations { standing: 0, ..known };
            let failed = RollCall { reason_served: false, ..honest };
            let lies = (1.0 / RISK_OF_AN_OFFENCE).ceil() as usize;
            let liar = RollCall { lies, ..honest };
            prop_assert!(punished(&hopeless, failed) && punished(&has_standing, liar));
        }

        #[test]
        fn one_offence_is_often_forgiven_and_poor_standing_seldom(seed: u64, standing in 0..LOW) {
            let random = &mut SeededRandom::new(seed);
            let mut often = |they: &Relations, day: RollCall| {
                let days = (0..PEOPLE).map(|_| they.judge_leader(day, 0.0, random));
                days.filter(|it| it.punishment.is_some()).count() as f32 / PEOPLE as f32
            };
            let honest = RollCall { deed: Deed::Obeyed, reason_served: true, lies: 0, ignored_demands: 0 };
            let they = Relations { standing: MOST, ..Relations::new(seed) };
            let refused = often(&they, RollCall { deed: Deed::RefusedOpenly, ..honest });
            prop_assert!((refused - RISK_OF_AN_OFFENCE).abs() < 0.07, "{refused}");

            let they = Relations { standing, ..they };
            let left = within(standing + judged(&they, honest, 0.0, seed).standing);
            let distrusted = often(&they, honest);
            let missing = (LOW - left).max(0) as f32 / LOW as f32;
            prop_assert!((distrusted - missing).abs() < 0.07, "{distrusted}, not {missing}");
        }

        #[test]
        fn punishments_come_in_steps_and_only_harsh_generals_execute(
            they in relations(), day in roll_call(), seed: u64,
        ) {
            let hopeless = Relations { standing: 0, has_to_earn_it: false, ..they };
            let day = RollCall { ignored_demands: 5, reason_served: false, ..day };
            let verdict = judged(&hopeless, day, 0.0, seed);
            let punishment = verdict.punishment.expect("nothing is left of their standing");
            let may_execute = they.harshness == Harshness::Harsh && day.offences() > 0;
            prop_assert_eq!(punishment, match they.punishment {
                None => Punishment::Warning,
                Some(Punishment::Warning) => Punishment::WorseSupport,
                Some(_) if may_execute => Punishment::Execution,
                Some(_) => Punishment::Removal,
            });
        }

        #[test]
        fn a_general_answers_for_the_line_but_is_never_removed(lost in losses()) {
            let [held, given_up, overrun] = [Ending::Held, Ending::GivenUp, Ending::Overrun]
                .map(|ending| Relations::judge_general(ending, lost));
            prop_assert!(held.standing > 0 && 0 > given_up.standing && given_up.standing > overrun.standing);
            for verdict in [held, given_up, overrun] {
                prop_assert_eq!(verdict.punishment, None);
            }
        }

        #[test]
        fn the_next_day_remembers_the_last_one(
            they in relations(), standing in -MOST..=MOST, trust in -MOST..=MOST,
            punishment in prop::option::of(punishment()),
        ) {
            let next = they.after(Verdict { standing, trust, punishment });
            prop_assert_eq!(next.day, they.day + 1);
            prop_assert_eq!(next.standing, within(they.standing + standing));
            prop_assert_eq!(next.trust, within(they.trust + trust));
            prop_assert!((0..=MOST).contains(&next.standing) && (0..=MOST).contains(&next.trust));
            prop_assert!(next.punishment >= they.punishment && next.punishment >= punishment);
            prop_assert!(next.punishment == they.punishment || next.punishment == punishment);
            prop_assert_eq!(next.has_to_earn_it, they.has_to_earn_it && next.standing < LOW);
            prop_assert_eq!((next.fear, next.harshness), (they.fear, they.harshness));

            let quiet = they.after(Verdict::NOTHING);
            prop_assert_eq!((quiet.standing, quiet.trust, quiet.punishment), (they.standing, they.trust, they.punishment));
        }

        #[test]
        fn every_kind_of_general_is_as_likely(number in 0..u64::MAX - 3) {
            let three: Vec<_> = (0..3).map(|more| Relations::new(number + more)).collect();
            for harshness in [Harshness::Patient, Harshness::Strict, Harshness::Harsh] {
                prop_assert_eq!(three.iter().filter(|it| it.harshness == harshness).count(), 1);
            }
            for they in three {
                prop_assert_eq!(they, Relations { day: 0, ..they.of_a_replacement() });
            }
        }
    }
}
