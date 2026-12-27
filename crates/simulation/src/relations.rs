use serde::{Deserialize, Serialize};

use crate::temperament::Temperament;
use crate::war::{Deed, RollCall};
use crate::{Ending, SeededRandom};

/// Standing, Trust and Fear go from 0 to this.
pub(crate) const MOST: i32 = 100;
/// The Standing and Trust that everyone starts with, Replacements included.
const START: i32 = 50;
/// The first attack on Summa lasted from 17 to 22 December.
const DAYS: u32 = 6;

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
const LOW: i32 = 40;
const HIGH: i32 = 65;
/// How much each lie or disobedience adds to the chance of the next punishment.
const RISK_OF_AN_OFFENCE: f32 = 0.4;
/// Below this Standing, the Supreme Commander gives the Branch General's reserve to others.
const LOSES_THE_RESERVE_BELOW: i32 = 35;
/// Below this Standing, the Supreme Commander may remove the Branch General.
const GENERAL_REMOVED_BELOW: i32 = 25;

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

/// The AI Platoon Leader, as Headquarters knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Officer {
    pub temperament: Temperament,
    /// Picks the line in their service record that hints at it.
    pub service_record: u64,
    /// Whether they lied or disobeyed on an earlier day.
    pub(crate) offended: bool,
}

/// What the player's superior and subordinates think of them. It lasts from one day to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relations {
    /// Counted from 0.
    pub day: u32,
    /// With the Branch General, or with the Supreme Commander if the player is the Branch General.
    pub standing: i32,
    /// Of the squads, or of the Platoon Leader if the player is the Branch General.
    pub trust: i32,
    /// Of the Platoon Leaders under the Branch General.
    pub fear: i32,
    /// The last punishment the player has had as Platoon Leader.
    pub punishment: Option<Punishment>,
    /// Of the AI Branch General.
    pub harshness: Harshness,
    pub officer: Officer,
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
        }
    }
}

impl Relations {
    pub(crate) fn new(officer: Officer) -> Self {
        // The other end of this number picks a line in the service record.
        let harshness = match (officer.service_record >> 32) % 3 {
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
            officer,
        }
    }

    pub fn is_last_day(&self) -> bool {
        self.day + 1 >= DAYS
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

    /// Whether an AI Branch General sends engineers when asked.
    pub(crate) fn gets_engineers(&self) -> bool {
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

    /// The chance that a Platoon Leader refuses an Order. Fear keeps them from it.
    pub(crate) fn officer_refuses(&self) -> f32 {
        share(REFUSES_BELOW - self.trust, 60)
            * share(TOO_AFRAID_TO_REFUSE - self.fear, TOO_AFRAID_TO_REFUSE)
    }

    /// The chance that a Platoon Leader lies until they are replaced or the day is over.
    pub(crate) fn officer_lies(&self) -> f32 {
        share(self.fear - LIES_ABOVE, 60)
    }

    /// The Branch General has punished their Platoon Leader.
    pub(crate) fn punish_officer(&mut self, punishment: Punishment, guilty: bool) {
        let (fear, trust, standing) = match (punishment, guilty) {
            (Punishment::Execution, true) => (35, -5, 0),
            (Punishment::Execution, false) => (35, -30, -20),
            (_, true) => (15, 0, 0),
            (_, false) => (15, -10, 0),
        };
        self.fear = within(self.fear + fear);
        self.trust = within(self.trust + trust);
        self.standing = within(self.standing + standing);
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
            Deed::Improvised if served => 14,
            Deed::Improvised => -16,
            Deed::RefusedOpenly => -12,
            Deed::DisobeyedInSecret => -22,
        };
        let standing = deed - 8 * few(roll_call.lies) - 4 * few(roll_call.ignored_demands);
        let left = (LOW - within(self.standing + standing)).max(0);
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

    /// What the day does to the Branch General.
    pub(crate) fn judge_general(
        &self,
        ending: Ending,
        losses: f32,
        random: &mut SeededRandom,
    ) -> Verdict {
        // The Supreme Commander wants the line held.
        let standing = match ending {
            Ending::Held => 6,
            Ending::GivenUp => -8,
            Ending::Overrun => -14,
        };
        let left = within(self.standing + standing);
        let removed = random.chance(share(GENERAL_REMOVED_BELOW - left, GENERAL_REMOVED_BELOW));
        Verdict {
            standing,
            trust: trust_after(losses),
            punishment: removed.then_some(Punishment::Removal),
        }
    }

    /// The same people a day later.
    pub(crate) fn after(self, verdict: Verdict) -> Self {
        Self {
            day: self.day + 1,
            standing: within(self.standing + verdict.standing),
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
            Deed::Obeyed => false,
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
