use serde::{Deserialize, Serialize};

use crate::battle::{Event, Role};
use crate::morale::{FEARS_TANKS_WITHIN, FEELS_SHELLS_WITHIN, Mood, Morale, SEES_WITHIN};
use crate::{Battle, SeededRandom, Spot, TankState, War};

/// How close a Platoon Leader has to be to steady men, and to rally those who run, in metres.
const STEADIES_WITHIN: f32 = 12.0;
const RALLIES_WITHIN: f32 = 8.0;

/// What makes the platoon's men stay or run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Nerves {
    /// The Morale that men go back to in quiet hours.
    pub usual: Morale,
    pub fear: i32,
    /// Where shells have landed in this second, and where men started to run in the last one.
    shells: Vec<Spot>,
    gone: Vec<Spot>,
}

impl Nerves {
    pub fn new(usual: Morale, fear: i32) -> Self {
        Self {
            usual,
            fear,
            shells: Vec::new(),
            gone: Vec::new(),
        }
    }

    pub fn shell_lands(&mut self, spot: Spot) {
        self.shells.push(spot);
    }
}

/// Morale, man by man. The Platoon Leader does what the player says, so theirs isn't here.
impl Battle {
    /// Everyone looks around once a second: those who see too much run, and it spreads.
    pub(crate) fn feel(&mut self, now: u64, random: &mut SeededRandom, events: &mut Vec<Event>) {
        let second = u64::from(War::STEPS_PER_SECOND);
        if !now.is_multiple_of(second) {
            return;
        }
        let Some(mut nerves) = self.nerves.take() else {
            return;
        };
        let squads_before = self.squads_running();
        let ran_before = self.count(|man| man.flees);
        let in_danger = self.attack_underway() || !nerves.shells.is_empty();
        let tanks: Vec<Spot> = self
            .tanks
            .iter()
            .filter(|tank| tank.state == TankState::Attacking)
            .map(|tank| tank.spot)
            .collect();
        let fallen = self.newly_fallen();
        let leader = self.leader().spot;
        let leads = !self.leader().fallen;
        let mut gone = Vec::new();
        for man in &mut self.fighters {
            if man.fallen || !man.is_here() || !matches!(man.role, Role::Finn(_)) {
                continue;
            }
            let close = |spots: &[Spot], within: f32| {
                let near = spots
                    .iter()
                    .filter(|spot| spot.distance(man.spot) <= within);
                near.count()
            };
            let to_leader = if leads {
                leader.distance(man.spot)
            } else {
                f32::INFINITY
            };
            man.morale.sees(
                close(&fallen, SEES_WITHIN),
                close(&nerves.gone, SEES_WITHIN),
                close(&nerves.shells, FEELS_SHELLS_WITHIN),
                close(&tanks, FEARS_TANKS_WITHIN),
            );
            if !in_danger {
                man.morale.rests(second, nerves.usual, nerves.fear);
            }
            if to_leader <= STEADIES_WITHIN {
                man.morale.is_steadied(nerves.usual);
            }
            if man.flees {
                if to_leader <= RALLIES_WITHIN {
                    man.morale.is_rallied();
                }
                let comes_back = !in_danger || to_leader <= RALLIES_WITHIN;
                man.flees = !(comes_back && man.morale.is_calm());
            } else if in_danger && man.morale.a_man_runs(nerves.fear, random) {
                man.runs();
                gone.push(man.spot);
            }
        }
        self.it_spreads();
        if self.count(|man| man.flees) > 0 && ran_before == 0 {
            events.push(Event::MenRan);
        }
        let squads = self.squads_running();
        events.extend((squads_before..squads).map(|_| Event::SquadRan));
        nerves.shells.clear();
        nerves.gone = gone;
        self.nerves = Some(nerves);
    }

    /// Where Finns have fallen since this was last asked.
    fn newly_fallen(&mut self) -> Vec<Spot> {
        let mut spots = Vec::new();
        for man in &mut self.fighters {
            if man.fallen && !man.is_missed && man.is_here() && !man.role.is_soviet() {
                man.is_missed = true;
                spots.push(man.spot);
            }
        }
        spots
    }

    /// A squad runs once half of it has, and the platoon once most of its squads have.
    fn it_spreads(&mut self) {
        for squad in 0..self.squads() {
            if self.is_running(squad) {
                self.squad_runs(squad);
            }
        }
        if self.squads_running() * 2 > self.squads() {
            for squad in 0..self.squads() {
                self.squad_runs(squad);
            }
        }
    }

    fn squad_runs(&mut self, squad: usize) {
        let its_men = |man: &&mut crate::Fighter| man.role == Role::Finn(squad) && man.can_fight();
        self.fighters
            .iter_mut()
            .filter(its_men)
            .for_each(crate::Fighter::runs);
    }

    fn squads_running(&self) -> usize {
        (0..self.squads())
            .filter(|squad| self.is_running(*squad))
            .count()
    }

    /// Whether at least half of a squad's men have run.
    pub fn is_running(&self, squad: usize) -> bool {
        let ran = self.men_running(squad);
        ran > 0 && ran >= self.strength(squad)
    }

    /// Men of a squad who have left it out of fear.
    pub fn men_running(&self, squad: usize) -> usize {
        self.count(|man| man.role == Role::Finn(squad) && man.flees && !man.fallen)
    }

    /// Whether more of the platoon's men have run than are left.
    pub(crate) fn has_run(&self) -> bool {
        let ran = self.count(|man| man.flees && !man.fallen);
        ran > 0 && ran >= self.count(|man| man.can_fight() && matches!(man.role, Role::Finn(_)))
    }

    /// How a squad looks to its leader, or nothing if none of it is left.
    pub fn mood(&self, squad: usize) -> Option<Mood> {
        if self.is_running(squad) {
            return Some(Mood::Breaking);
        }
        let fear = self.nerves.as_ref().map_or(0, |nerves| nerves.fear);
        let its_men = |man: &&crate::Fighter| man.role == Role::Finn(squad) && !man.fallen;
        let men = self.fighters.iter().filter(its_men);
        Morale::of_all(men.map(|man| man.morale)).map(|morale| morale.mood(fear))
    }

    /// The Morale of everyone who is left, on average.
    pub(crate) fn morale(&self) -> Option<Morale> {
        let men = self.fighters.iter();
        let men = men.filter(|man| matches!(man.role, Role::Finn(_)) && !man.fallen);
        Morale::of_all(men.map(|man| man.morale))
    }

    pub(crate) fn everyone_wins(&mut self) {
        for man in &mut self.fighters {
            if man.can_fight() {
                man.morale.wins();
            }
        }
    }
}
