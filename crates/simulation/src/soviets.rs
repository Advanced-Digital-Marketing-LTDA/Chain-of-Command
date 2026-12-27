use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::MEN_IN_A_WAVE;
use crate::terrain::{Mover, Point};
use crate::unit_battle::hits;
use crate::war::steps_in;
use crate::{Ground, Place, SeededRandom, Terrain};

/// Detachments that come one after the other in each of these waves, and when each wave sets out for
/// the woods in front of the line.
const DETACHMENTS_IN_A_WAVE: usize = 4;
const WAVES_SET_OUT: [RangeInclusive<u64>; 3] = [
    steps_in(0)..=steps_in(10 * 60),
    steps_in(70 * 60)..=steps_in(110 * 60),
    steps_in(150 * 60)..=steps_in(190 * 60),
];
/// Tanks with each group of a detachment, where tanks can go.
const TANKS: [usize; 3] = [2, 1, 1];
/// Chance that a detachment goes for the day's main target.
const MAIN_TARGET: f32 = 0.7;
/// How long a detachment gathers in the woods before it attacks.
const GATHERS: RangeInclusive<u64> = steps_in(50 * 60)..=steps_in(80 * 60);
/// How long a beaten group rests before it comes again, and the fewest men who do.
const RESTS: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(90 * 60);
const COMES_AGAIN: usize = 25;
/// Chance, every five seconds, that Soviets under our shells run back and start over.
const SCATTERS: f32 = 0.03;
/// Groups of a detachment go side by side, this far apart.
const SIDE_BY_SIDE: f32 = 180.0;

/// Where the Soviets try to get to, and where they cross the front on the way.
struct Target {
    place: Place,
    crossings: RangeInclusive<u64>,
}

const TARGETS: [Target; 2] = [
    Target {
        place: Terrain::SUMMA_VILLAGE,
        crossings: 1_100..=3_900,
    },
    Target {
        place: Terrain::LAHDE,
        crossings: 5_000..=6_500,
    },
];

/// Fifty men, some with tanks, who move and fight as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub(crate) men: usize,
    pub(crate) tanks: usize,
    /// Tanks it came with.
    came_with: usize,
    pub(crate) at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    gathers_at: Point,
    crosses_at: Point,
    target: Point,
    doing: Doing,
    /// Whether the guns still have a barrage for its first attack.
    pub(crate) has_a_barrage: bool,
    /// Whether it is in a fight.
    pub(crate) fights: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Doing {
    /// Waiting to set out for the place where it gathers.
    Waiting(u64),
    Gathering(u64),
    Attacking,
    /// It has reached its target.
    Holding,
    Retreating,
    /// Too few to come again, it has left the map.
    Gone,
}

impl Group {
    pub(crate) fn all(random: &mut SeededRandom) -> Vec<Self> {
        let any = |random: &mut SeededRandom| random.pick(0..=TARGETS.len() as u64 - 1) as usize;
        let main = any(random);
        let mut groups = Vec::new();
        for sets_out in WAVES_SET_OUT {
            for _ in 0..DETACHMENTS_IN_A_WAVE {
                let is_main = random.chance(MAIN_TARGET);
                let target = if is_main { main } else { 1 - main };
                groups.extend(Self::detachment(&TARGETS[target], &sets_out, random));
            }
        }
        groups
    }

    fn detachment(
        target: &Target,
        sets_out: &RangeInclusive<u64>,
        random: &mut SeededRandom,
    ) -> Vec<Self> {
        let sets_out = random.pick(sets_out.clone());
        let crossing = random.pick(target.crossings.clone()) as f32;
        let gathers = random.between(1_600.0, 1_900.0);
        let starts = random.between(200.0, 800.0);
        let beside = |index: usize| (index as f32 - 1.0) * SIDE_BY_SIDE;
        TANKS
            .into_iter()
            .enumerate()
            .map(|(index, tanks)| {
                let point = |north: f32| Point {
                    east: crossing + beside(index),
                    north,
                };
                let (at, gathers_at, crosses_at) = (point(starts), point(gathers), point(2_350.0));
                let terrain = Terrain::summa();
                let target = target.place.into();
                let drives = |from, to| terrain.route(from, to, Mover::Tanks).is_some();
                let can_drive = drives(at, crosses_at) && drives(crosses_at, target);
                let tanks = if can_drive { tanks } else { 0 };
                Self {
                    men: MEN_IN_A_WAVE,
                    tanks,
                    came_with: tanks,
                    at,
                    way: Vec::new(),
                    gathers_at,
                    crosses_at,
                    target,
                    doing: Doing::Waiting(sets_out),
                    has_a_barrage: true,
                    fights: false,
                }
            })
            .collect()
    }

    pub fn men(&self) -> usize {
        self.men
    }

    pub fn tanks(&self) -> usize {
        self.tanks
    }

    pub fn losses(&self) -> usize {
        MEN_IN_A_WAVE - self.men
    }

    pub fn tanks_destroyed(&self) -> usize {
        self.came_with - self.tanks
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    /// Whether there is anyone left to see.
    pub(crate) fn is_there(&self) -> bool {
        (self.men > 0 || self.tanks > 0) && self.doing != Doing::Gone
    }

    /// Whether it goes for any Finns it meets.
    pub(crate) fn attacks(&self) -> bool {
        matches!(self.doing, Doing::Attacking | Doing::Holding)
    }

    pub(crate) fn is_retreating(&self) -> bool {
        self.doing == Doing::Retreating
    }

    /// Decides what to do next, and moves for this many seconds.
    pub(crate) fn go_on(&mut self, now: u64, seconds: f32, random: &mut SeededRandom) {
        match self.doing {
            Doing::Waiting(until) if now >= until => {
                let there_until = now + random.pick(GATHERS);
                self.doing = Doing::Gathering(there_until);
                self.set_out(self.gathers_at);
            }
            // Whoever arrives late still waits for a moment.
            Doing::Gathering(until) if now >= until && self.way.is_empty() => {
                self.doing = Doing::Attacking;
                self.set_out(self.crosses_at);
            }
            Doing::Attacking if self.way.is_empty() => {
                if self.at.distance(self.target) < 1.0 {
                    self.doing = Doing::Holding;
                } else {
                    self.set_out(self.target);
                }
            }
            // A fight can have drawn it away.
            Doing::Holding if self.way.is_empty() && self.at != self.target => {
                self.set_out(self.target);
            }
            Doing::Retreating if self.way.is_empty() => {
                self.doing = if self.is_spent() {
                    Doing::Gone
                } else {
                    Doing::Gathering(now + random.pick(RESTS))
                };
            }
            _ => {}
        }
        self.at = advance(self.at, &mut self.way, Mover::Foot, seconds);
    }

    /// Goes straight at these Finns.
    pub(crate) fn close_in(&mut self, on: Point, seconds: f32) {
        let mut way = vec![on];
        self.at = advance(self.at, &mut way, Mover::Foot, seconds);
        // Whatever comes after the fight begins from here.
        self.way.clear();
    }

    /// Whether too few are left to go on with an attack.
    pub(crate) fn is_spent(&self) -> bool {
        self.men < COMES_AGAIN
    }

    /// Shells hit each of its men with this chance, and can scatter those who are left.
    pub(crate) fn is_shelled(&mut self, chance: f32, random: &mut SeededRandom) {
        self.men -= hits(self.men as f32, chance, random);
        if !self.is_retreating() && (self.is_spent() || random.chance(SCATTERS)) {
            self.retreats();
        }
    }

    pub(crate) fn retreats(&mut self) {
        self.doing = Doing::Retreating;
        let to = if self.is_spent() {
            Point {
                north: 0.0,
                ..self.gathers_at
            }
        } else {
            self.gathers_at
        };
        self.set_out(to);
    }

    fn set_out(&mut self, to: Point) {
        let terrain = Terrain::summa();
        // Tanks that followed their men in among the trees go back out the same way.
        let drives = (self.tanks > 0)
            .then(|| terrain.route(self.at, to, Mover::Tanks))
            .flatten();
        let way = drives.or_else(|| terrain.route(self.at, to, Mover::Foot));
        self.way = way.expect("men on foot can go anywhere");
        self.way.reverse();
    }
}

/// Where someone gets to in this many seconds along a way whose next point is last.
pub(crate) fn advance(
    mut at: Point,
    way: &mut Vec<Point>,
    mover: Mover,
    mut seconds: f32,
) -> Point {
    while let Some(next) = way.last().copied() {
        let ground: Ground = Terrain::summa().ground(at);
        let pace = ground
            .pace(mover)
            .expect("nobody sets out where they can't go");
        let distance = at.distance(next);
        let takes = distance / pace;
        if takes > seconds {
            return at.towards(next, seconds / takes);
        }
        seconds -= takes;
        at = next;
        way.pop();
    }
    at
}
