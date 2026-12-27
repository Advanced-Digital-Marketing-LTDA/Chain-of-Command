use serde::{Deserialize, Serialize};

use crate::battle::{BETWEEN_WAVES, FIRST_WAVE, WAVES};
use crate::tank::TANKS;
use crate::war::steps_in;
use crate::{Location, SeededRandom, UnitBattle};

/// Platoons that hold a stretch of the front side by side.
pub(crate) const PLATOONS: usize = 3;
/// Chance that the shells before an attack cut the telephone wire.
const WIRE_CUT: f32 = 0.35;
const REPAIR_TAKES: u64 = steps_in(5 * 60);

/// A part of the front that one unit can hold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stretch {
    location: Location,
    platoons: [UnitBattle; PLATOONS],
    attacks: Vec<Attack>,
    wire_is_cut: bool,
    repaired_for: u64,
    /// When the Soviets broke through, unless a unit has closed the gap since.
    open_since: Option<u64>,
}

/// An attack that is yet to come.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Attack {
    at: u64,
    /// The platoons it hits.
    hits: [bool; PLATOONS],
    tanks: usize,
}

/// What a piece of the battle changed for a stretch.
#[derive(Default)]
pub(crate) struct Changes {
    pub attack_beaten: bool,
    pub broken_through: bool,
    pub wire_cut: bool,
}

impl Stretch {
    /// How many platoons each attack hits decides how hard this stretch has it today.
    pub(crate) fn new(
        location: Location,
        weights: [usize; WAVES],
        random: &mut SeededRandom,
    ) -> Self {
        let mut at = random.pick(FIRST_WAVE);
        let mut attacks = Vec::new();
        for (weight, tanks) in weights.into_iter().zip(TANKS) {
            let first = random.pick(0..=PLATOONS as u64 - 1) as usize;
            let mut hits = [false; PLATOONS];
            for next in 0..weight {
                hits[(first + next) % PLATOONS] = true;
            }
            attacks.push(Attack { at, hits, tanks });
            at += random.pick(BETWEEN_WAVES);
        }
        Self {
            location,
            platoons: std::array::from_fn(|_| UnitBattle::empty()),
            attacks,
            wire_is_cut: false,
            repaired_for: 0,
            open_since: None,
        }
    }

    pub fn location(&self) -> Location {
        self.location
    }

    /// When the Soviets broke through, or nothing while the line is closed.
    pub fn open_since(&self) -> Option<u64> {
        self.open_since
    }

    pub fn has_telephone(&self) -> bool {
        self.location.has_wires && !self.wire_is_cut
    }

    pub fn is_under_attack(&self) -> bool {
        self.platoons.iter().any(UnitBattle::is_under_attack)
    }

    /// Finns standing in the line here.
    pub fn standing(&self) -> usize {
        self.platoons.iter().map(UnitBattle::standing).sum()
    }

    pub fn soviet_losses(&self) -> usize {
        self.platoons.iter().map(UnitBattle::soviet_losses).sum()
    }

    pub fn tanks_destroyed(&self) -> usize {
        self.platoons.iter().map(UnitBattle::tanks_destroyed).sum()
    }

    /// These men take over the trenches, which closes a gap.
    pub(crate) fn man(&mut self, men: usize) {
        self.spread(men);
        self.open_since = None;
    }

    /// Everyone is out of the trenches.
    pub(crate) fn leave(&mut self) {
        self.spread(0);
    }

    fn spread(&mut self, men: usize) {
        for (index, platoon) in self.platoons.iter_mut().enumerate() {
            platoon.man((men + index) / PLATOONS);
        }
    }

    pub(crate) fn withdraw(&mut self, now: u64) {
        for platoon in &mut self.platoons {
            platoon.withdraw(now);
        }
    }

    pub(crate) fn is_away(&self, now: u64) -> bool {
        self.platoons.iter().all(|platoon| platoon.is_away(now))
    }

    /// Works out what happened since the last piece.
    pub(crate) fn advance(
        &mut self,
        now: u64,
        guns: bool,
        withdrawing: bool,
        random: &mut SeededRandom,
    ) -> Changes {
        let mut changes = Changes::default();
        let was_under_attack = self.is_under_attack();
        let begins = |attack: &mut Attack| attack.at <= now;
        for attack in self.attacks.extract_if(.., begins).collect::<Vec<_>>() {
            // Nobody has to fight their way through a gap.
            if self.open_since.is_some() {
                continue;
            }
            let hit = self.platoons.iter_mut().zip(attack.hits);
            for (platoon, _) in hit.filter(|(_, hit)| *hit) {
                platoon.come_under_attack(attack.tanks, random);
                if guns {
                    platoon.shell_the_attackers(random);
                }
            }
            if self.has_telephone() && random.chance(WIRE_CUT) {
                self.wire_is_cut = true;
                self.repaired_for = 0;
                changes.wire_cut = true;
            }
        }
        for platoon in &mut self.platoons {
            platoon.fight_on(now, random);
        }
        if self.platoons.iter().any(UnitBattle::is_broken_through) {
            for platoon in &mut self.platoons {
                platoon.let_them_through();
            }
            self.open_since = Some(now);
            changes.broken_through = true;
        } else if was_under_attack && !self.is_under_attack() {
            changes.attack_beaten = true;
            if !withdrawing {
                // Whoever is left spreads out again.
                self.spread(self.standing());
            }
        }
        changes
    }

    /// Engineers work on a cut wire for one more piece.
    pub(crate) fn repair(&mut self) {
        if self.wire_is_cut {
            self.repaired_for += UnitBattle::PIECE;
            self.wire_is_cut = self.repaired_for < REPAIR_TAKES;
        }
    }
}
