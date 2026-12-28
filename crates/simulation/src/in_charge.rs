use serde::{Deserialize, Serialize};

use crate::{Answer, Claim, News, Officer, Regard, SeededRandom, Sighting, Temperament};

/// Whoever leads a platoon or a unit without the player: what they decide, and what they write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct InCharge {
    pub officer: Officer,
    /// Whether they are too afraid to write the truth today.
    afraid: bool,
    /// Whether they have refused the Order that counts.
    pub refuses: bool,
    /// When the Replacement for a punished one arrives.
    pub replacement_at: Option<u64>,
    /// When they took over.
    pub since: u64,
}

impl InCharge {
    pub fn new(officer: Officer, regard: Regard, random: &mut SeededRandom) -> Self {
        Self {
            officer,
            afraid: random.chance(regard.lies()),
            refuses: false,
            replacement_at: None,
            since: 0,
        }
    }

    /// Until a Replacement arrives, those below lead together, and do as they are told.
    pub fn temperament(&self) -> Temperament {
        if self.awaits_a_replacement() {
            Temperament::Steady
        } else {
            self.officer.temperament
        }
    }

    fn judgement(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.judgement()
        }
    }

    /// How well they keep up their men's Morale, where 1 is average.
    pub fn leading(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.leading()
        }
    }

    /// How few mistakes they make in Reports, where 1 is average.
    pub fn reporting(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.reporting()
        }
    }

    pub fn awaits_a_replacement(&self) -> bool {
        self.replacement_at.is_some()
    }

    /// Nobody follows them any more, and a Replacement comes at this time.
    pub fn is_punished(&mut self, replacement_at: u64) {
        self.replacement_at = Some(replacement_at);
        self.afraid = false;
        self.refuses = false;
    }

    pub fn receive_replacement(
        &mut self,
        now: u64,
        regard: Regard,
        any_officer: fn(&mut SeededRandom) -> Officer,
        random: &mut SeededRandom,
    ) {
        if self.replacement_at == Some(now) {
            *self = Self {
                since: now,
                ..Self::new(any_officer(random), regard, random)
            };
        }
    }

    /// A new day can bring other fears.
    pub fn sleeps_on_it(&mut self, regard: Regard, random: &mut SeededRandom) {
        self.afraid = !self.awaits_a_replacement() && random.chance(regard.lies());
    }

    /// Whether they decide against an Order that has just come in.
    pub fn is_against_it(&self, regard: Regard, random: &mut SeededRandom) -> bool {
        !self.awaits_a_replacement() && random.chance(regard.refuses())
    }

    /// What they say about the Order that counts, also when an older one comes in.
    pub fn answer(&self) -> Answer {
        if self.refuses {
            Answer::Refuse
        } else {
            Answer::Obey
        }
    }

    /// Whether they leave the line now. The Order says when to leave, if at all. Nobody stays to be
    /// wiped out.
    pub fn leaves(&self, now: u64, ordered_at: Option<u64>, losses: usize, men: usize) -> bool {
        // Whoever refuses to hold goes at the first losses, and whoever refuses to leave stays.
        let goes_early = self.refuses && ordered_at.is_none() && losses * 10 >= men;
        let goes_as_ordered =
            !self.refuses && ordered_at.is_some_and(|at| now >= at + self.temperament().lingers());
        goes_early
            || goes_as_ordered
            || self
                .temperament()
                .gives_up_with(self.judgement(), losses, men)
    }

    pub fn claim_after_an_attack(&self, losses: usize, men: usize) -> Claim {
        let judgement = self.judgement();
        if self.temperament().asks_for_help(judgement, losses, men) {
            Claim::NeedHelp
        } else {
            Claim::Holding
        }
    }

    /// Whether they are afraid enough to lie, and have something to lie about.
    pub fn lies_about(&self, claim: Claim, losses: usize) -> bool {
        let enemies = matches!(
            claim,
            Claim::Spotted(_)
                | Claim::PatrolSaw(_)
                | Claim::BrokenThrough
                | Claim::AttackFailed
                | Claim::MenRan
                | Claim::Surrendered
        );
        self.afraid && (losses > 0 || enemies)
    }

    /// This claim as they put it. Out of Fear, they hide trouble and most losses, and see more enemies
    /// than there are.
    pub fn writes(&self, claim: Claim, losses: usize) -> News {
        let written = self.temperament().writes(losses);
        if !self.lies_about(claim, losses) {
            return News {
                claim,
                losses: written,
            };
        }
        let claim = match claim {
            Claim::NeedHelp
            | Claim::Withdrawing
            | Claim::BrokenThrough
            | Claim::AttackFailed
            | Claim::MenRan
            | Claim::Surrendered => Claim::Holding,
            _ => claim.with_sighting(|sighting| Sighting {
                men: sighting.men * 3,
                ..sighting
            }),
        };
        News {
            claim,
            losses: written / 3,
        }
    }
}
