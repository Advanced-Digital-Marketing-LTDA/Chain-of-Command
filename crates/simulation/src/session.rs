use crate::{
    Alert, Clock, Command, Formation, Front, Hit, Look, Post, SaveError, Seat, Sector,
    SectorCommand, Spot, War, save,
};

/// One War being played, and the clock that drives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub clock: Clock,
    front: Box<Front>,
}

impl Session {
    pub fn new(seed: u64, post: Post) -> Self {
        Self {
            clock: Clock::new(false),
            front: Box::new(match post {
                Post::SquadLeader => Front::of_a_squad_leader(seed),
                Post::PlatoonLeader => Front::new(seed),
                Post::BranchGeneral => Front::of_a_general(seed),
            }),
        }
    }

    /// Goes on to the next day of the War. A Platoon Leader whose day ended early may learn that the
    /// battle was won or lost before midnight, and then there is no next day.
    pub fn next_day(&mut self) {
        assert_eq!(self.sector().winner(), None, "the battle goes on");
        let goes_on = self.front.next_day();
        let is_won = self.sector().winner().is_some();
        assert!(goes_on || is_won, "the day is over");
        self.clock = Clock::new(true);
    }

    pub fn post(&self) -> Post {
        self.front.post()
    }

    /// The player becomes someone else in the same battle, which waits until they are ready.
    pub fn take(&mut self, seat: Seat) {
        self.front.take(seat);
        self.clock = Clock::new(true);
    }

    pub fn can_switch(&self) -> bool {
        self.front.can_switch()
    }

    /// The player takes over the other Post in the same battle, which waits until they are ready.
    pub fn switch(&mut self) {
        self.front.switch();
        self.clock = Clock::new(true);
    }

    /// The Platoon Leader's War.
    pub fn war(&self) -> &War {
        self.front().war()
    }

    /// The battle around the player's platoon, whoever leads it.
    pub fn front(&self) -> &Front {
        &self.front
    }

    /// The sector that the player commands, or that their platoon is part of.
    pub fn sector(&self) -> &Sector {
        self.front.sector()
    }

    /// How far the War is into its next step, from 0 up to 1, for drawing.
    pub fn part_of_step(&self) -> f32 {
        self.clock.part_of_step() as f32
    }

    /// Has the platoon do something. A Branch General has none to command.
    pub fn command(&mut self, command: Command) {
        if self.front.is_led() {
            self.front.command(command);
        }
    }

    /// The player shoots from above. `Front::shoots` has the details.
    pub fn shoots(&mut self, aim: Spot, others: &[Formation]) -> Option<Hit> {
        self.front.shoots(aim, others)
    }

    /// The player fires over their rifle. `Front::fires` has the details.
    pub fn fires(&mut self, look: Look, others: &[Formation]) -> Option<Hit> {
        self.front.fires(look, others)
    }

    /// Has the sector do something. A Platoon Leader has none to command.
    pub fn command_sector(&mut self, command: SectorCommand) {
        self.front.command_sector(command);
    }

    /// Plays this much real time. If something needs the player, it stops there and drops to normal
    /// speed.
    pub fn advance(&mut self, real_seconds: f64) -> Vec<Alert> {
        for _ in 0..self.clock.steps_for(real_seconds) {
            let alerts = self.front.step();
            if !alerts.is_empty() {
                self.clock.slow_down();
                return alerts;
            }
        }
        Vec::new()
    }

    pub fn save(&self) -> String {
        save::write(&self.front)
    }

    /// Opens a saved War, paused so the player can get their bearings.
    pub fn load(text: &str) -> Result<Self, SaveError> {
        Ok(Self {
            clock: Clock::new(true),
            front: Box::new(save::read(text)?),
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
        let front = &mut session.front;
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
