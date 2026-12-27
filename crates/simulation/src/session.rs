use crate::{Alert, Clock, Command, Post, SaveError, War, save};

/// One War being played, and the clock that drives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub clock: Clock,
    war: War,
}

impl Session {
    pub fn new(seed: u64, post: Post) -> Self {
        Self {
            clock: Clock::new(false),
            war: War::new(seed, post),
        }
    }

    /// Goes on to the next day of the War.
    pub fn next_day(&mut self) {
        let next = self.war.next_day();
        self.war = next.expect("the day is over and wasn't the last");
        self.clock = Clock::new(true);
    }

    pub fn war(&self) -> &War {
        &self.war
    }

    /// How far the War is into its next step, from 0 up to 1, for drawing.
    pub fn part_of_step(&self) -> f32 {
        self.clock.part_of_step() as f32
    }

    pub fn command(&mut self, command: Command) {
        self.war.command(command);
    }

    /// Plays this much real time. If something needs the player, it stops there and drops to normal
    /// speed.
    pub fn advance(&mut self, real_seconds: f64) -> Vec<Alert> {
        for _ in 0..self.clock.steps_for(real_seconds) {
            let alerts = self.war.step();
            if !alerts.is_empty() {
                self.clock.slow_down();
                return alerts;
            }
        }
        Vec::new()
    }

    pub fn save(&self) -> String {
        save::write(&self.war)
    }

    /// Opens a saved War, paused so the player can get their bearings.
    pub fn load(text: &str) -> Result<Self, SaveError> {
        Ok(Self {
            clock: Clock::new(true),
            war: save::read(text)?,
        })
    }
}
