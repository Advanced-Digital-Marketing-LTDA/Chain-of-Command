use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{Battlefield, SeededRandom, War};

/// Who or what is on the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Finn,
    Soviet,
    Tank,
}

/// Where someone stands, in metres, and which way they face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub z: f32,
    /// Radians turned left from facing the Soviet side, which is towards -z.
    pub heading: f32,
}

/// One man or tank. They turn towards a spot, go straight there, and then pick another.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mover {
    kind: Kind,
    from: Spot,
    to: Spot,
    old_heading: f32,
    turn: f32,
    turns_at: u64,
    departs_at: u64,
    arrives_at: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Spot {
    x: f32,
    z: f32,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Finn, Self::Soviet, Self::Tank];

    /// How many take part in the battle.
    pub fn count(self) -> usize {
        match self {
            Self::Finn => 40,
            Self::Soviet => 150,
            Self::Tank => 5,
        }
    }

    /// The strip of ground they keep to, from its -z edge to its +z edge.
    pub fn ground(self) -> Range<f32> {
        const FIELD_EDGE: f32 = Battlefield::FIELD_WIDTH / 2.0;
        match self {
            Self::Finn => FIELD_EDGE - 4.0..FIELD_EDGE + 36.0,
            Self::Soviet => -FIELD_EDGE - 36.0..FIELD_EDGE - 8.0,
            Self::Tank => 4.0 - FIELD_EDGE..FIELD_EDGE - 12.0,
        }
    }

    /// Slowest and fastest pace in metres per second.
    pub fn paces(self) -> Range<f32> {
        match self {
            Self::Finn | Self::Soviet => 0.8..1.6,
            Self::Tank => 2.0..4.0,
        }
    }

    /// Steps taken to turn towards the next spot.
    fn steps_to_turn(self) -> u64 {
        match self {
            Self::Finn | Self::Soviet => 10,
            Self::Tank => 80,
        }
    }

    fn pick_spot(self, random: &mut SeededRandom) -> Spot {
        let ground = self.ground();
        Spot {
            x: random.between(-Mover::REACH, Mover::REACH),
            z: random.between(ground.start, ground.end),
        }
    }
}

impl Mover {
    /// Furthest anyone goes from the middle of the Battlefield along the front, in metres.
    pub const REACH: f32 = 60.0;

    fn new(kind: Kind, random: &mut SeededRandom) -> Self {
        let from = kind.pick_spot(random);
        Self::head_out(kind, from, 0.0, 0, random)
    }

    fn head_out(
        kind: Kind,
        from: Spot,
        old_heading: f32,
        now: u64,
        random: &mut SeededRandom,
    ) -> Self {
        let to = kind.pick_spot(random);
        let (x, z) = (to.x - from.x, to.z - from.z);
        let paces = kind.paces();
        let seconds = x.hypot(z) / random.between(paces.start, paces.end);
        let departs_at = now + kind.steps_to_turn();
        Self {
            kind,
            from,
            to,
            old_heading,
            turn: shortest_turn((-x).atan2(-z) - old_heading),
            turns_at: now,
            departs_at,
            arrives_at: departs_at + 1 + (seconds * War::STEPS_PER_SECOND as f32) as u64,
        }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Where they are at a moment that may fall between two steps.
    pub(crate) fn place_at(&self, time: f64) -> Place {
        let gone = progress(time, self.departs_at, self.arrives_at);
        Place {
            x: self.from.x + (self.to.x - self.from.x) * gone,
            z: self.from.z + (self.to.z - self.from.z) * gone,
            heading: self.old_heading + self.turn * progress(time, self.turns_at, self.departs_at),
        }
    }
}

pub(crate) fn muster(random: &mut SeededRandom) -> Vec<Mover> {
    let mut movers = Vec::new();
    for kind in Kind::ALL {
        movers.extend((0..kind.count()).map(|_| Mover::new(kind, random)));
    }
    movers
}

/// Sends everyone who has just arrived to their next spot.
pub(crate) fn step(movers: &mut [Mover], now: u64, random: &mut SeededRandom) {
    for mover in movers {
        if mover.arrives_at == now {
            let heading = shortest_turn(mover.old_heading + mover.turn);
            *mover = Mover::head_out(mover.kind, mover.to, heading, now, random);
        }
    }
}

/// The same angle, from half a turn right to half a turn left.
fn shortest_turn(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// How much of the way `time` is from `start` to `end`, from 0 to 1.
fn progress(time: f64, start: u64, end: u64) -> f32 {
    let (start, end) = (start as f64, end as f64);
    ((time - start) / (end - start)).clamp(0.0, 1.0) as f32
}
