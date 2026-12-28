use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::day::is_dark;
use crate::morale::Morale;
use crate::terrain::{Mover, Point};
use crate::unit_battle::hits;
use crate::war::steps_in;
use crate::{Ground, Place, SeededRandom, Terrain};

/// How long a detachment gathers in the woods before it attacks.
const GATHERS: RangeInclusive<u64> = steps_in(50 * 60)..=steps_in(80 * 60);
/// How long a beaten group rests before it comes again, and the fewest men who do.
const RESTS: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(90 * 60);
const COMES_AGAIN: usize = 25;
/// Trust in the Soviet officers.
const TRUST: i32 = 50;
/// Fifty men, some with tanks, who move and fight as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub(crate) men: usize,
    pub(crate) tanks: usize,
    pub(crate) at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    pub(crate) gathers_at: Point,
    crosses_at: Point,
    pub(crate) target: Point,
    pub(crate) doing: Doing,
    /// Whether the guns still have a barrage for its first attack.
    pub(crate) has_a_barrage: bool,
    /// Whether it is in a fight.
    pub(crate) fights: bool,
    /// Whether it attacks in the dark.
    pub(crate) by_night: bool,
    /// Whether it stays behind to guard its target.
    pub(crate) guards: bool,
    pub(crate) morale: Morale,
}

/// Where a group goes, and when it sets out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    pub sets_out: u64,
    pub gathers_at: Point,
    pub crosses_at: Point,
    pub target: Point,
    pub by_night: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Doing {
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
    /// Men who stay to guard this place.
    pub(crate) fn guarding(men: usize, place: Point) -> Self {
        Self {
            men,
            tanks: 0,
            at: place,
            way: Vec::new(),
            gathers_at: place,
            crosses_at: place,
            target: place,
            doing: Doing::Holding,
            has_a_barrage: false,
            fights: false,
            by_night: false,
            guards: true,
            morale: Self::usual_morale(1.0),
        }
    }

    /// Men who have just arrived here, and wait for a plan.
    pub(crate) fn arriving(men: usize, tanks: usize, at: Point) -> Self {
        Self {
            tanks,
            doing: Doing::Waiting(u64::MAX),
            guards: false,
            ..Self::guarding(men, at)
        }
    }

    pub(crate) fn follows(&mut self, plan: Plan) {
        self.gathers_at = plan.gathers_at;
        self.crosses_at = plan.crosses_at;
        self.target = plan.target;
        self.by_night = plan.by_night;
        self.has_a_barrage = true;
        self.doing = Doing::Waiting(plan.sets_out);
        self.way.clear();
    }

    /// Whether tanks can drive all the way.
    pub(crate) fn can_drive(&self, plan: &Plan) -> bool {
        let terrain = Terrain::summa();
        let drives = |from, to| terrain.route(from, to, Mover::Tanks).is_some();
        drives(self.at, plan.crosses_at) && drives(plan.crosses_at, plan.target)
    }

    pub(crate) fn usual_morale(supply: f32) -> Morale {
        Morale::usual(TRUST, supply)
    }

    /// What a fight has left of it.
    pub(crate) fn has_left(&mut self, men: usize, tanks: usize) {
        self.morale.loses(self.men - men, self.men.max(1));
        (self.men, self.tanks) = (men, tanks);
    }

    /// Whether it can be sent somewhere else.
    pub(crate) fn is_free(&self) -> bool {
        let waits = matches!(
            self.doing,
            Doing::Waiting(_) | Doing::Gathering(_) | Doing::Retreating
        );
        waits && self.is_there() && !self.fights && !self.guards
    }

    /// Whether it has taken this place and stays there.
    pub(crate) fn holds(&self, place: Point) -> bool {
        self.doing == Doing::Holding && !self.fights && !self.guards && self.target == place
    }

    /// Whether everyone who is left has gone back to the Soviet base, or nobody is left.
    pub(crate) fn is_gone(&self) -> bool {
        !self.fights && !self.is_there()
    }

    pub fn men(&self) -> usize {
        self.men
    }

    pub fn tanks(&self) -> usize {
        self.tanks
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
        let is_ready = self.morale.is_calm() && (self.by_night || !is_dark(now));
        match self.doing {
            Doing::Waiting(until) if now >= until => {
                let there_until = now + random.pick(GATHERS);
                self.doing = Doing::Gathering(there_until);
                self.set_out(self.gathers_at);
            }
            // Whoever arrives late still waits for a moment.
            Doing::Gathering(until) if now >= until && self.way.is_empty() && is_ready => {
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

    /// Shells hit each of its men with this chance, and those who are left may run back.
    pub(crate) fn is_shelled(&mut self, chance: f32, random: &mut SeededRandom) {
        let fallen = hits(self.men as f32, chance, random);
        self.has_left(self.men - fallen, self.tanks);
        self.morale.is_shelled();
        let runs = self.morale.breaks(0, random).is_some();
        if !self.is_retreating() && (self.is_spent() || runs) {
            self.retreats();
        }
    }

    pub(crate) fn retreats(&mut self) {
        self.by_night = false;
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
