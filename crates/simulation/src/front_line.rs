//! The front of a Sector: which way its enemy is, its parts, and where it is crossed.

use std::f32::consts::PI;

use serde::Deserialize;

use crate::terrain::Point;
use crate::{Land, Place};

/// Where the front isn't cut by a lake or a river, they cross it where it is closest to a target behind
/// it, or up to this much further away, in metres.
const CROSSES_WITHIN: f32 = 6_000.0;

/// How the Soviet commander thinks of the front.
#[derive(Debug, Deserialize)]
pub(crate) struct FrontLine {
    /// The way from the enemy to the rear of the Finns, in degrees to the right of north.
    #[serde(default)]
    pub rear: f32,
    /// The middle of each part, from west to east.
    pub parts: Vec<Place>,
    /// Between which parts they cross it on the way to a target this far in the west, where lakes and
    /// rivers leave no other way.
    #[serde(default)]
    pub crossings: Vec<Crossing>,
    /// Whatever is at least this many metres to the rear of the nearest part is behind the main line.
    pub behind: f32,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Crossing {
    pub targets_west_of: i32,
    pub parts: (usize, usize),
}

impl Land {
    fn rear(self) -> f32 {
        self.front.rear.to_radians()
    }

    /// Which way the enemy is, as a bearing in radians to the right of north.
    pub(crate) fn faces(self) -> f32 {
        self.rear() + PI
    }

    /// How far it is from one point to another to the right, for someone who looks to the rear, and how
    /// far to the rear.
    pub(crate) fn from_here(self, from: Point, to: Point) -> (f32, f32) {
        let (sin, cos) = self.rear().sin_cos();
        let (east, north) = (to.east - from.east, to.north - from.north);
        (cos * east - sin * north, sin * east + cos * north)
    }

    /// The point so many metres to the right of this one, for someone who looks to the rear, and so many
    /// to the rear.
    pub(crate) fn beside(self, from: Point, (right, back): (f32, f32)) -> Point {
        let (sin, cos) = self.rear().sin_cos();
        Point {
            east: from.east + cos * right + sin * back,
            north: from.north - sin * right + cos * back,
        }
    }

    /// The nearest place that bears men so many metres to the rear.
    pub(crate) fn behind(self, from: Point, metres: f32, now: u64) -> Point {
        let there = self.beside(from, (0.0, metres));
        self.ground.shore(there, now)
    }

    fn part_nearest_to(self, at: Point) -> usize {
        let away = |part: &usize| Point::from(self.front.parts[*part]).distance(at);
        let parts = 0..self.front.parts.len();
        let nearest = parts.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.expect("every front has parts")
    }

    /// The part of the front that someone at this point is at.
    pub(crate) fn part_at(self, at: Point) -> usize {
        self.part_nearest_to(at)
    }

    pub(crate) fn is_behind_the_line(self, at: Point) -> bool {
        let line = self.front.parts[self.part_nearest_to(at)];
        self.from_here(line.into(), at).1 > self.front.behind
    }

    /// The parts between which they cross the front on the way to a target here. Whatever isn't behind the
    /// front is gone for directly.
    pub(crate) fn crossings_to(self, target: Place) -> Vec<usize> {
        let front = &self.setting().front;
        if !front.crossings.is_empty() {
            let mut crossings = front.crossings.iter();
            let crossing = crossings.find(|it| target.east < it.targets_west_of);
            let (first, last) = crossing.expect("the front reaches to the east").parts;
            return (first..=last).collect();
        }
        if !self.is_behind_the_line(target.into()) {
            return Vec::new();
        }
        let away = |part: usize| Point::from(front.parts[part]).distance(target.into());
        let nearest = away(self.part_nearest_to(target.into()));
        let parts = 0..front.parts.len();
        parts
            .filter(|part| away(*part) <= nearest + CROSSES_WITHIN)
            .collect()
    }

    /// The nearest place that the Soviets come from.
    pub(crate) fn base_near(self, at: Point) -> Point {
        let bases = self.setting().soviets.bases.iter();
        let bases = bases.map(|base| Point::from(*base));
        let nearest = bases.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        nearest.expect("they come from somewhere")
    }
}
