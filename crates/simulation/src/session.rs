use crate::{Alert, Clock, Kind, Place, SaveError, War, save};

/// One War being played, and the clock that drives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub clock: Clock,
    war: War,
}

impl Session {
    pub fn new(seed: u64) -> Self {
        Self {
            clock: Clock::new(false),
            war: War::new(seed),
        }
    }

    pub fn war(&self) -> &War {
        &self.war
    }

    /// Everyone's place right now, including the part of a step that has yet to be played.
    pub fn places(&self) -> impl Iterator<Item = (Kind, Place)> {
        self.war
            .places_at(self.war.steps() as f64 + self.clock.part_of_step())
    }

    /// Plays this much real time. If something needs the player, it stops there and drops to normal
    /// speed.
    pub fn advance(&mut self, real_seconds: f64) -> Option<Alert> {
        for _ in 0..self.clock.steps_for(real_seconds) {
            let alert = self.war.step();
            if alert.is_some() {
                self.clock.slow_down();
                return alert;
            }
        }
        None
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
