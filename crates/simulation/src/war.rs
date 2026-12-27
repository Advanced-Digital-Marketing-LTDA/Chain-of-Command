use serde::{Deserialize, Serialize};

use crate::shelling::Shelling;
use crate::{Battlefield, Crater, Kind, Mover, Place, SeededRandom, march};

/// The whole state of one War. It moves forward only in fixed steps, so the same seed always gives
/// the same War.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    steps: u64,
    random: SeededRandom,
    battlefield: Battlefield,
    shelling: Shelling,
    movers: Vec<Mover>,
}

/// Something that needs the player now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    ShellingBegan,
}

impl War {
    pub const STEPS_PER_SECOND: u32 = 20;
    /// 10:00 on 17 December 1939, the first day of the attack on Summa, in seconds from 1970.
    const START: i64 = -948_031_200;

    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let battlefield = Battlefield::generate(random.next_u64());
        let shelling = Shelling::new(&mut random);
        let movers = march::muster(&mut random);
        Self {
            steps: 0,
            random,
            battlefield,
            shelling,
            movers,
        }
    }

    pub fn step(&mut self) -> Option<Alert> {
        self.steps += 1;
        march::step(&mut self.movers, self.steps, &mut self.random);
        self.shelling.step(self.steps, &mut self.random)
    }

    /// Steps taken since the War began.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        Self::START + (self.steps / u64::from(Self::STEPS_PER_SECOND)).cast_signed()
    }

    pub fn battlefield(&self) -> &Battlefield {
        &self.battlefield
    }

    /// Everyone's place at this many steps since the War began, which may be partway to the next.
    pub fn places_at(&self, steps: f64) -> impl Iterator<Item = (Kind, Place)> {
        self.movers
            .iter()
            .map(move |mover| (mover.kind(), mover.place_at(steps)))
    }

    pub fn craters(&self) -> &[Crater] {
        self.shelling.craters()
    }
}

/// How many steps a length of time in the War takes.
pub(crate) const fn steps_in(seconds: u64) -> u64 {
    seconds * War::STEPS_PER_SECOND as u64
}
