use serde::{Deserialize, Serialize};

use crate::{Alert, Clock, Command, Front, Post, SaveError, Sector, SectorCommand, War, save};

/// One War being played, and the clock that drives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub clock: Clock,
    played: Played,
}

/// What the player commands, in as much detail as their Post sees.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Played {
    Platoon(Box<Front>),
    Sector(Box<Sector>),
}

impl Session {
    pub fn new(seed: u64, post: Post) -> Self {
        Self {
            clock: Clock::new(false),
            played: match post {
                Post::PlatoonLeader => Played::Platoon(Box::new(Front::new(seed))),
                Post::BranchGeneral => Played::Sector(Box::new(Sector::new(seed))),
            },
        }
    }

    /// Goes on to the next day of the War. A Platoon Leader whose day ended early may learn that the
    /// battle was won or lost before midnight, and then there is no next day.
    pub fn next_day(&mut self) {
        assert_eq!(self.sector().winner(), None, "the battle goes on");
        let goes_on = match &mut self.played {
            Played::Platoon(front) => front.next_day(),
            Played::Sector(sector) => sector.next_day(),
        };
        let is_won = self.sector().winner().is_some();
        assert!(goes_on || is_won, "the day is over");
        self.clock = Clock::new(true);
    }

    pub fn post(&self) -> Post {
        match self.played {
            Played::Platoon(_) => Post::PlatoonLeader,
            Played::Sector(_) => Post::BranchGeneral,
        }
    }

    /// The Platoon Leader's War. Panics if the player is the Branch General.
    pub fn war(&self) -> &War {
        self.front().war()
    }

    /// The battle as the Platoon Leader plays it. Panics if the player is the Branch General.
    pub fn front(&self) -> &Front {
        match &self.played {
            Played::Platoon(front) => front,
            Played::Sector(_) => panic!("a Branch General commands a sector"),
        }
    }

    /// The sector that the player commands, or that their platoon is part of.
    pub fn sector(&self) -> &Sector {
        match &self.played {
            Played::Platoon(front) => front.sector(),
            Played::Sector(sector) => sector,
        }
    }

    /// How far the War is into its next step, from 0 up to 1, for drawing.
    pub fn part_of_step(&self) -> f32 {
        self.clock.part_of_step() as f32
    }

    /// Has the platoon do something. A Branch General has none to command.
    pub fn command(&mut self, command: Command) {
        if let Played::Platoon(front) = &mut self.played {
            front.command(command);
        }
    }

    /// Has the sector do something. A Platoon Leader has none to command.
    pub fn command_sector(&mut self, command: SectorCommand) {
        if let Played::Sector(sector) = &mut self.played {
            sector.command(command);
        }
    }

    /// Plays this much real time. If something needs the player, it stops there and drops to normal
    /// speed.
    pub fn advance(&mut self, real_seconds: f64) -> Vec<Alert> {
        for _ in 0..self.clock.steps_for(real_seconds) {
            let alerts = match &mut self.played {
                Played::Platoon(front) => front.step(),
                Played::Sector(sector) => sector.step(),
            };
            if !alerts.is_empty() {
                self.clock.slow_down();
                return alerts;
            }
        }
        Vec::new()
    }

    pub fn save(&self) -> String {
        save::write(&self.played)
    }

    /// Opens a saved War, paused so the player can get their bearings.
    pub fn load(text: &str) -> Result<Self, SaveError> {
        Ok(Self {
            clock: Clock::new(true),
            played: save::read(text)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platoon_leader_can_learn_at_midnight_that_the_battle_is_over() {
        // The platoon is overrun long before midnight, and then the battle is lost without it.
        let is_lost_early = |seed: &u64| {
            let mut front = Front::new(*seed);
            while front.war().ending().is_none() {
                front.step();
            }
            !front.sector().is_day_over()
        };
        let seed = (0..20).find(is_lost_early).expect("some are overrun");
        let mut session = Session::new(seed, Post::PlatoonLeader);
        let Played::Platoon(front) = &mut session.played else {
            panic!("it is a platoon's");
        };
        while front.war().ending().is_none() {
            front.step();
        }
        front.sector.everyone_falls();
        assert_eq!(session.sector().winner(), None);
        session.next_day();
        assert_eq!(session.sector().winner(), Some(crate::Side::Soviets));
        assert!(session.war().ending().is_some());
    }
}
