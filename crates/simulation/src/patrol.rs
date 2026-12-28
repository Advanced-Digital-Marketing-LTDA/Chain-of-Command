use serde::{Deserialize, Serialize};

use crate::soviets::advance;
use crate::terrain::{Mover, Point};
use crate::war::steps_in;
use crate::{Place, SeededRandom, Sighting, Terrain};

pub(crate) const MEN: usize = 10;
/// Whoever sends a Patrol keeps at least this many men.
pub(crate) const LEAVES_BEHIND: usize = 15;
/// How long it looks around once it is there.
const LOOKS_FOR: u64 = steps_in(10 * 60);
/// It sees this much farther than men in the line, because it looks for enemies and moves for a
/// better view.
pub(crate) const SEES_FARTHER: f32 = 1.5;
/// It goes no closer to enemies than this.
const KEEPS_AWAY: f32 = 250.0;
/// Soviets this close can catch it, by day and by night. The chance is for every minute.
const CAUGHT_WITHIN: f32 = 300.0;
const CAUGHT_WITHIN_AT_NIGHT: f32 = 220.0;
const IS_CAUGHT: f32 = 0.3;
/// Chance that nobody gets away then. Otherwise half of them do.
const ALL_ARE_LOST: f32 = 0.5;
/// Enemies this close together are the same ones, seen again.
const SAME_ENEMIES: f32 = 500.0;

/// A few men who leave their company, look around at a place and come back. Nobody hears from them
/// before that.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patrol {
    men: usize,
    at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    doing: Doing,
    /// When their company gives them up.
    overdue_at: u64,
    /// What they have really seen.
    seen: Vec<Sighting>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Doing {
    OnTheWay,
    Looking { until: u64 },
    ComingBack,
}

impl Patrol {
    pub(crate) fn new(from: Point, to: Place, now: u64) -> Self {
        let to = to.into();
        let way = Terrain::summa().route(from, to, Mover::Skis);
        let mut way = way.expect("skiers can go anywhere");
        // Nobody misses them before they have had twice the time it takes to go there and back.
        let there = seconds_for(from, &way);
        way.reverse();
        Self {
            men: MEN,
            at: from,
            way,
            doing: Doing::OnTheWay,
            overdue_at: now + LOOKS_FOR + 4 * steps_in(there as u64),
            seen: Vec::new(),
        }
    }

    /// Men who are left.
    pub fn men(&self) -> usize {
        self.men
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    pub(crate) fn at(&self) -> Point {
        self.at
    }

    pub(crate) fn seen(&self) -> &[Sighting] {
        &self.seen
    }

    /// Whether nobody is left, and their company has given up on them.
    pub(crate) fn is_missed(&self, now: u64) -> bool {
        self.men == 0 && now >= self.overdue_at
    }

    /// Goes on for this many seconds, back to where its company is now. Returns whether it is back.
    pub(crate) fn goes_on(&mut self, now: u64, seconds: f32, company: Point) -> bool {
        const BACK_WITHIN: f32 = 50.0;
        if self.men == 0 {
            return false;
        }
        self.at = advance(self.at, &mut self.way, Mover::Skis, seconds);
        if !self.way.is_empty() {
            return false;
        }
        match self.doing {
            Doing::OnTheWay => {
                self.doing = Doing::Looking {
                    until: now + LOOKS_FOR,
                };
            }
            Doing::Looking { until } if now >= until => self.turns_back(company),
            Doing::Looking { .. } => {}
            Doing::ComingBack if self.at.distance(company) <= BACK_WITHIN => return true,
            Doing::ComingBack => self.turns_back(company),
        }
        false
    }

    fn turns_back(&mut self, company: Point) {
        self.doing = Doing::ComingBack;
        let way = Terrain::summa().route(self.at, company, Mover::Skis);
        self.way = way.expect("skiers can go anywhere");
        self.way.reverse();
    }

    /// Remembers these enemies. Newer news of the same ones takes the place of older.
    pub(crate) fn sees(&mut self, enemies: Vec<Sighting>) {
        for new in enemies {
            let is_new = |old: &Sighting| {
                Point::from(old.at).distance(new.at.into()) > SAME_ENEMIES || old.men > new.men
            };
            self.seen.retain(is_new);
            let is_known = |old: &Sighting| {
                Point::from(old.at).distance(new.at.into()) <= SAME_ENEMIES && old.men > new.men
            };
            if !self.seen.iter().any(is_known) {
                self.seen.push(new);
            }
        }
    }

    /// Looks from here if enemies are this close, or gets away if they have come closer since.
    pub(crate) fn keeps_away(&mut self, nearest: f32, now: u64, company: Point) {
        if self.men == 0 || nearest > KEEPS_AWAY {
            return;
        }
        match self.doing {
            Doing::OnTheWay => {
                self.way.clear();
                self.doing = Doing::Looking {
                    until: now + LOOKS_FOR,
                };
            }
            Doing::Looking { .. } => self.turns_back(company),
            Doing::ComingBack => {}
        }
    }

    /// Soviets this close may catch it in this minute. The better it hides, the closer they have to be.
    pub(crate) fn may_be_caught(
        &mut self,
        nearest: f32,
        dark: bool,
        hides: f32,
        company: Point,
        random: &mut SeededRandom,
    ) {
        let within = if dark {
            CAUGHT_WITHIN_AT_NIGHT
        } else {
            CAUGHT_WITHIN
        };
        if self.men == 0 || nearest > within / hides || !random.chance(IS_CAUGHT) {
            return;
        }
        self.men = if random.chance(ALL_ARE_LOST) {
            0
        } else {
            self.men / 2
        };
        if self.men > 0 && self.doing != Doing::ComingBack {
            self.turns_back(company);
        }
    }
}

fn seconds_for(mut from: Point, way: &[Point]) -> f32 {
    let mut seconds = 0.0;
    for &to in way {
        let pace = Terrain::summa().ground(from).pace(Mover::Skis);
        seconds += from.distance(to) / pace.expect("skiers can go anywhere");
        from = to;
    }
    seconds
}
