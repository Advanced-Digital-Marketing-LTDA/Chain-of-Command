//! Who is who. Everyone near the player keeps one name for as long as they are there, whoever moves or
//! fights them, so that a check can follow each of them from step to step.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::footwork::FASTEST;
use crate::moving::SPRINTS;
use crate::tank::DRIVE;
use crate::terrain::Point;
use crate::war::War;
use crate::{Band, Front, Neighbour, Side, TankState, UnitBattle};

/// A man or a tank. No name is ever given twice. Whoever has just come has none yet.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Person(u64);

#[cfg(test)]
impl Person {
    pub(crate) fn of(number: u64) -> Self {
        Self(number)
    }
}

/// Gives out the names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Names {
    given: u64,
}

impl Names {
    /// Names this one, unless he has a name. Returns whether it did.
    pub fn name(&mut self, person: &mut Person) -> bool {
        let is_new = *person == Person::default();
        if is_new {
            self.given += 1;
            *person = Person(self.given);
        }
        is_new
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Man,
    Tank,
}

impl Class {
    /// How far one of these gets in a step at most, in metres.
    pub fn furthest_in_a_step(self) -> f32 {
        /// What is lost in turning a place on a map into one on the ground and back.
        const ROUNDING: f32 = 0.01;
        // A man goes at most `FASTEST`, the player can sprint, and no tank is faster than one that drives over a field.
        let pace = match self {
            Self::Man => {
                FASTEST.max(SPRINTS * War::STEPS_PER_SECOND as f32) / War::STEPS_PER_SECOND as f32
            }
            Self::Tank => DRIVE,
        };
        pace + ROUNDING
    }
}

/// Who moves him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// He is on his way with a group of this side that nobody fights man by man.
    Ranks(Side, usize),
    /// He is in a fight man by man: the player's, one close by or a band's.
    Fight,
    /// He lies where he fell outside a fight.
    Ground,
}

/// Whether he is drawn, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Drawn,
    /// No Finn sees him.
    Unseen,
    /// His group is too far off to tell its men apart.
    FarOff,
    /// He has left the ground of his fight.
    Away,
}

/// One man or tank at one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub person: Person,
    pub at: Point,
    pub class: Class,
    pub fallen: bool,
    pub owner: Owner,
    pub seen: Seen,
}

impl Sample {
    fn is_on_the_ground(&self) -> bool {
        matches!(self.seen, Seen::Drawn | Seen::Unseen)
    }
}

/// Why someone begins or stops being there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Arrived(Person),
    Left(Person),
}

/// Something that nobody can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    /// Further in a step than anyone of his kind goes, in metres.
    Jumped(Person, f32),
    /// In two places at once.
    Twice(Person),
    /// Gone without a reason.
    Vanished(Person),
    /// There without a reason.
    Appeared(Person),
    /// Stands after he has fallen.
    Rose(Person),
}

/// So many steps before and after the first fault are kept.
pub const KEPT: usize = 40;

impl Front {
    /// From now on, who arrives and who leaves is noted for `take_events`.
    pub fn watch(&mut self) {
        self.log = Some(Vec::new());
    }

    /// Who has arrived and who has left since the last time this was asked.
    pub fn take_events(&mut self) -> Vec<Event> {
        self.log.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Every man and tank of the Battlefield and around it, whether drawn or not.
    pub fn everyone(&self) -> Vec<Sample> {
        let mut all: Vec<Sample> = self.everyone_in_the_ranks().collect();
        let own = (self.war.battle(), self.site(), 0);
        let neighbours = self.neighbours.iter();
        let neighbours = neighbours.map(|it| (it.battle(), it.site(), 0));
        let bands = self.bands.iter();
        let bands = bands.map(|it| (it.battle(), it.site(), it.first()));
        for (battle, site, first) in std::iter::once(own).chain(neighbours).chain(bands) {
            let seen = |is_here| if is_here { Seen::Drawn } else { Seen::Away };
            all.extend(battle.fighters().iter().skip(first).map(|man| Sample {
                person: man.person,
                at: site.point(man.spot),
                class: Class::Man,
                fallen: man.fallen,
                owner: Owner::Fight,
                seen: seen(man.is_here()),
            }));
            // A tank that is gone from a fight has driven home, or on to where its group has it.
            let tanks = battle
                .tanks()
                .iter()
                .filter(|tank| tank.state != TankState::Gone);
            all.extend(tanks.map(|tank| Sample {
                person: tank.person,
                at: site.point(tank.spot),
                class: Class::Tank,
                fallen: tank.state == TankState::Destroyed,
                owner: Owner::Fight,
                seen: Seen::Drawn,
            }));
        }
        all.extend(self.sector.wrecks().iter().map(|it| Sample {
            person: it.person,
            at: it.at,
            class: Class::Tank,
            fallen: true,
            owner: Owner::Ground,
            seen: Seen::Drawn,
        }));
        all.extend(self.sector.dead().iter().map(|it| Sample {
            person: it.person,
            at: it.at,
            class: Class::Man,
            fallen: true,
            owner: Owner::Ground,
            seen: Seen::Drawn,
        }));
        all
    }

    /// Whoever has just come is given a name, and whoever has gone for good is noted.
    pub(crate) fn names_everyone(&mut self) {
        let mut names = self.names;
        let mut arrived = Vec::new();
        let mut name = |person: &mut Person| {
            if names.name(person) {
                arrived.push(Event::Arrived(*person));
            }
        };
        self.names_the_ranks(&mut name);
        let mut left = Vec::new();
        let neighbours = self.neighbours.iter_mut().map(Neighbour::battle_mut);
        let bands = self.bands.iter_mut().map(Band::battle_mut);
        let own = std::iter::once(&mut self.war.battle);
        for battle in own.chain(neighbours).chain(bands) {
            battle.names(&mut name);
            left.append(&mut battle.left);
        }
        let dead = self.sector.dead_mut();
        dead.names(&mut name);
        left.append(&mut dead.left);
        self.names = names;
        if let Some(log) = &mut self.log {
            log.append(&mut arrived);
            log.extend(left.into_iter().map(Event::Left));
        }
    }
}

/// Follows everyone from one step to the next.
#[derive(Debug, Default)]
pub struct Watch {
    last: Option<BTreeMap<Person, Sample>>,
    steps: VecDeque<(u64, Vec<Sample>)>,
    /// The first step with a fault, and what was wrong then.
    first: Option<(u64, Vec<Fault>)>,
    after: usize,
}

impl Watch {
    /// What is wrong with how everyone is now, after what has happened since the last look.
    pub fn look(&mut self, step: u64, samples: &[Sample], events: &[Event]) -> Vec<Fault> {
        let arrived: BTreeSet<Person> = events
            .iter()
            .filter_map(|it| match it {
                Event::Arrived(person) => Some(*person),
                Event::Left(_) => None,
            })
            .collect();
        let left: BTreeSet<Person> = events
            .iter()
            .filter_map(|it| match it {
                Event::Left(person) => Some(*person),
                Event::Arrived(_) => None,
            })
            .collect();
        let mut faults = Vec::new();
        let mut now = BTreeMap::new();
        for sample in samples {
            if now.insert(sample.person, *sample).is_some() {
                faults.push(Fault::Twice(sample.person));
            }
        }
        if let Some(last) = &self.last {
            for (person, it) in &now {
                let Some(was) = last.get(person) else {
                    if !arrived.contains(person) {
                        faults.push(Fault::Appeared(*person));
                    }
                    continue;
                };
                if was.fallen && !it.fallen {
                    faults.push(Fault::Rose(*person));
                }
                let went = was.at.distance(it.at);
                let both_here = was.is_on_the_ground() && it.is_on_the_ground();
                if both_here && went > it.class.furthest_in_a_step() {
                    faults.push(Fault::Jumped(*person, went));
                }
            }
            let gone = last.keys().filter(|person| !now.contains_key(person));
            let unexplained = gone.filter(|person| !left.contains(person));
            faults.extend(unexplained.map(|person| Fault::Vanished(*person)));
        }
        self.last = Some(now);
        self.keeps(step, samples, &faults);
        faults
    }

    fn keeps(&mut self, step: u64, samples: &[Sample], faults: &[Fault]) {
        if self.first.is_some() {
            if self.after < KEPT {
                self.after += 1;
                self.steps.push_back((step, samples.to_vec()));
            }
            return;
        }
        self.steps.push_back((step, samples.to_vec()));
        if self.steps.len() > KEPT + 1 {
            self.steps.pop_front();
        }
        if !faults.is_empty() {
            self.first = Some((step, faults.to_vec()));
        }
    }

    /// The steps around the first fault, with where everyone who was at fault then was in each of them.
    pub fn report(&self) -> String {
        let Some((first, faults)) = &self.first else {
            return String::new();
        };
        let at_fault: BTreeSet<Person> = faults
            .iter()
            .map(|fault| match fault {
                Fault::Jumped(person, _)
                | Fault::Twice(person)
                | Fault::Vanished(person)
                | Fault::Appeared(person)
                | Fault::Rose(person) => *person,
            })
            .collect();
        let mut report = format!("step {first}: {faults:?}\n");
        for (step, samples) in &self.steps {
            let its = samples.iter().filter(|it| at_fault.contains(&it.person));
            for sample in its {
                report += &format!("{step} {sample:?}\n");
            }
        }
        report
    }

    /// Whether enough has been seen of what went wrong.
    pub fn has_seen_enough(&self) -> bool {
        self.after == KEPT
    }
}

/// How often the sector goes on, in steps.
pub const PIECE: u64 = UnitBattle::PIECE;

#[cfg(test)]
mod tests;
