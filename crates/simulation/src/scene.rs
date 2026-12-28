//! What can be seen from the Platoon Leader's ground beyond their own fight: the men of other platoons,
//! the Soviets who are in sight, and those who fell.

use serde::{Deserialize, Serialize};

use crate::Side;
use crate::sector::Sector;
use crate::site::{SOUTH, Site};
use crate::terrain::{Point, Terrain};

/// In a trench, men stand this far apart.
const APART_IN_A_TRENCH: f32 = 2.8;
/// Elsewhere they go in rows of so many, this far apart to the side and to the rear.
const IN_A_ROW: usize = 10;
const APART: f32 = 5.0;
const BETWEEN_ROWS: f32 = 7.0;
/// Tanks drive this far ahead of the men who follow them.
const TANKS_AHEAD: f32 = 14.0;
const BETWEEN_TANKS: f32 = 16.0;
/// Snow covers those who fell first once there are more than this.
const DEAD_SHOWN: usize = 600;

/// A platoon or a group of Soviets that stands or goes somewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Formation {
    pub side: Side,
    /// Which one of its side it is.
    pub number: usize,
    pub men: usize,
    pub tanks: usize,
    /// Where its middle is.
    pub at: Point,
    /// Where it looks, as a bearing in radians to the right of north.
    pub faces: f32,
    pub in_a_trench: bool,
}

impl Formation {
    /// Where each of its men is, if its middle is here. Whoever is left keeps his place when others
    /// fall.
    pub fn men_around(&self, middle: Point) -> impl Iterator<Item = Point> {
        let of = Self {
            at: middle,
            ..*self
        };
        (0..self.men).map(move |man| of.place_of(man))
    }

    pub fn tanks_around(&self, middle: Point) -> impl Iterator<Item = Point> {
        let of = Self {
            at: middle,
            ..*self
        };
        (0..self.tanks)
            .map(move |tank| of.beside(from_the_middle(tank) * BETWEEN_TANKS, TANKS_AHEAD))
    }

    fn place_of(&self, man: usize) -> Point {
        if self.in_a_trench {
            self.beside(from_the_middle(man) * APART_IN_A_TRENCH, 0.0)
        } else {
            let row = (man / IN_A_ROW) as f32;
            // Nobody walks right behind anyone else.
            let aside = from_the_middle(man % IN_A_ROW) + (row % 2.0) / 2.0;
            self.beside(aside * APART, -row * BETWEEN_ROWS)
        }
    }

    /// So many metres to the right of its middle and ahead of it.
    fn beside(&self, right: f32, ahead: f32) -> Point {
        let (sin, cos) = self.faces.sin_cos();
        Point {
            east: self.at.east + cos * right + sin * ahead,
            north: self.at.north - sin * right + cos * ahead,
        }
    }
}

/// 0, 1, -1, 2, -2 and so on.
fn from_the_middle(index: usize) -> f32 {
    let far = index.div_ceil(2) as f32;
    if index % 2 == 1 { far } else { -far }
}

/// Someone who fell today.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dead {
    pub side: Side,
    pub at: Point,
}

/// Everyone who fell today, outside the fight that the player leads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct TheDead(Vec<Dead>);

impl TheDead {
    pub fn all(&self) -> &[Dead] {
        &self.0
    }

    /// So many men of a formation have fallen where they stood. It counts only those who are left.
    pub fn fell(&mut self, left: &Formation, fallen: usize) {
        self.0.extend((left.men..left.men + fallen).map(|man| Dead {
            side: left.side,
            at: left.place_of(man),
        }));
        let too_many = self.0.len().saturating_sub(DEAD_SHOWN);
        self.0.drain(..too_many);
    }

    pub fn are_buried(&mut self) {
        self.0.clear();
    }
}

impl Sector {
    /// How the platoon stands or goes.
    pub(crate) fn formation_of(&self, (unit, index): (usize, usize)) -> Formation {
        let platoon = self.platoon((unit, index));
        let in_a_trench = platoon.is_entrenched();
        let faces = match platoon.way.last() {
            Some(next) => Site::bearing(platoon.at, *next),
            None if in_a_trench => Terrain::trench_faces(platoon.at),
            None => SOUTH,
        };
        Formation {
            side: Side::Finns,
            number: unit * crate::PLATOONS + index,
            men: platoon.men,
            tanks: 0,
            at: platoon.at,
            faces,
            in_a_trench,
        }
    }

    pub(crate) fn formation_of_soviets(&self, number: usize) -> Formation {
        let group = &self.soviets()[number];
        Formation {
            side: Side::Soviets,
            number,
            men: group.men,
            tanks: group.tanks,
            at: group.at,
            // They come from the south.
            faces: group
                .goes_to()
                .map_or(0.0, |next| Site::bearing(group.at, next)),
            in_a_trench: false,
        }
    }

    /// Every platoon but the one that the player leads, and the Soviets that any Finn can see, except
    /// those who fight the player.
    pub(crate) fn in_sight(&self) -> Vec<Formation> {
        let everyone = || {
            let units = self.units().iter().enumerate();
            units.flat_map(|(unit, it)| (0..it.platoons().len()).map(move |index| (unit, index)))
        };
        let finns = everyone().filter(|which| {
            let platoon = self.platoon(*which);
            platoon.men > 0 && !platoon.by_hand
        });
        let mut all: Vec<_> = finns.map(|which| self.formation_of(which)).collect();
        let by_hand = everyone().map(|which| self.platoon(which));
        let by_hand = by_hand.filter(|platoon| platoon.by_hand);
        let met = by_hand.filter_map(|platoon| platoon.fight.as_ref().map(|fight| fight.group));
        let met: Vec<usize> = met.collect();
        let seen = self.soviets().iter().enumerate().filter(|(number, group)| {
            group.is_there() && !met.contains(number) && self.any_finn_sees(group.at)
        });
        all.extend(seen.map(|(number, _)| self.formation_of_soviets(number)));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLATOON: Formation = Formation {
        side: Side::Finns,
        number: 0,
        men: 40,
        tanks: 2,
        at: Point {
            east: 1_000.0,
            north: 2_000.0,
        },
        faces: SOUTH,
        in_a_trench: false,
    };

    #[test]
    fn men_keep_their_places_when_others_fall_right_where_they_stood() {
        let before: Vec<Point> = PLATOON.men_around(PLATOON.at).collect();
        let left = Formation { men: 33, ..PLATOON };
        assert!(left.men_around(left.at).eq(before[..33].iter().copied()));
        let mut dead = TheDead::default();
        dead.fell(&left, 7);
        let places: Vec<Point> = dead.all().iter().map(|it| it.at).collect();
        assert_eq!(places, before[33..]);
        for _ in 0..200 {
            dead.fell(&left, 7);
        }
        assert_eq!(dead.all().len(), DEAD_SHOWN);
        dead.are_buried();
        assert!(dead.all().is_empty());
    }

    #[test]
    fn nobody_stands_on_anyone_else_and_tanks_drive_ahead() {
        for in_a_trench in [false, true] {
            let platoon = Formation {
                in_a_trench,
                ..PLATOON
            };
            let men: Vec<Point> = platoon.men_around(platoon.at).collect();
            for (index, man) in men.iter().enumerate() {
                assert!(man.distance(platoon.at) < 70.0);
                assert!(men[..index].iter().all(|other| other.distance(*man) > 2.5));
                // Along a trench that faces south, they all stand in it.
                assert!(!in_a_trench || (man.north - platoon.at.north).abs() < 0.01);
            }
            for tank in platoon.tanks_around(platoon.at) {
                assert!((tank.north - (platoon.at.north - TANKS_AHEAD)).abs() < 0.01);
            }
        }
    }
}
