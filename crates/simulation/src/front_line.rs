//! The front of a Sector: which way its enemy is, its parts, and where it is crossed.

use std::f32::consts::PI;
use std::ops::RangeInclusive;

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

impl FrontLine {
    /// Between which parts they cross it on the way to this target, where that is known.
    fn only_way_to(&self, target: Place) -> RangeInclusive<usize> {
        let mut crossings = self.crossings.iter();
        let crossing = crossings.find(|it| target.east < it.targets_west_of);
        let (first, last) = crossing.expect("the front reaches to the east").parts;
        first..=last
    }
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
    pub(crate) fn seen_from(self, from: Point, to: Point) -> (f32, f32) {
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
        self.ground.shore(there, self.ice(now))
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
        self.seen_from(line.into(), at).1 > self.front.behind
    }

    /// The parts between which they cross the front on the way to a target here. Whatever isn't behind the
    /// front is gone for directly.
    pub(crate) fn crossings_to(self, target: Place) -> Vec<usize> {
        let front = &self.setting().front;
        if !front.crossings.is_empty() {
            return front.only_way_to(target).collect();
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

    /// Whether the divisions here stand far apart, each on its road through the woods, and no line goes from one
    /// to the next. That is so everywhere north of Lake Ladoga.
    pub(crate) fn is_without_a_front(self) -> bool {
        self.ground.region.is_some_and(|region| region != 0)
    }

    /// What the part of the border is called that the division defends on the first day.
    pub fn front(self) -> &'static str {
        let fronts = [
            "Karelian Isthmus",
            "Ladoga Karelia",
            "Kainuu",
            "Salla",
            "Petsamo",
        ];
        fronts[self.ground.region.unwrap_or_default()]
    }

    /// The nearest place that the Soviets come from.
    pub(crate) fn base_near(self, at: Point) -> Point {
        let bases = self.setting().soviets.bases.iter();
        let bases = bases.map(|base| Point::from(*base));
        let nearest = bases.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        nearest.expect("they come from somewhere")
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Terrain;

    fn any_land() -> impl Strategy<Value = Land> {
        let mut lands = Land::on_the_first_day().to_vec();
        lands.push(Land::summa());
        prop::sample::select(lands)
    }

    fn metres() -> impl Strategy<Value = f32> {
        -5_000.0f32..5_000.0
    }

    proptest! {
        #[test]
        fn whoever_goes_aside_and_back_is_as_far_aside_and_back(
            land in any_land(), right in metres(), back in metres(), part in any::<prop::sample::Index>(),
        ) {
            let from = Point::from(*part.get(&land.front.parts));
            let there = land.beside(from, (right, back));
            let found = land.seen_from(from, there);
            // The further from the corner of the map, the more a place is rounded: to 12 cm in the far north.
            let rounded = 0.02 + 2.0 * f32::EPSILON * from.east.abs().max(from.north.abs());
            prop_assert!((found.0 - right).abs() < rounded && (found.1 - back).abs() < rounded);
            prop_assert!((from.distance(there) - right.hypot(back)).abs() < rounded);
            // The enemy is on the other side.
            let (sin, cos) = land.faces().sin_cos();
            let ahead = Point { east: from.east + sin * 100.0, north: from.north + cos * 100.0 };
            prop_assert!(land.seen_from(from, ahead).1 < 0.0);
        }

        #[test]
        fn they_cross_the_front_near_whatever_is_behind_it(
            land in prop::sample::select(Land::on_the_first_day()), right in metres(), back in metres(),
            part in any::<prop::sample::Index>(),
        ) {
            let from = Point::from(*part.get(&land.front.parts));
            let target = Place::from(land.beside(from, (right, back)));
            let crossings = land.crossings_to(target);
            prop_assert_eq!(crossings.is_empty(), !land.is_behind_the_line(target.into()));
            let away = |part: usize| Point::from(land.front.parts[part]).distance(target.into());
            let nearest = (0..land.front.parts.len()).map(away).fold(f32::INFINITY, f32::min);
            for part in 0..land.front.parts.len() {
                let is_near = away(part) <= nearest + CROSSES_WITHIN;
                prop_assert_eq!(crossings.contains(&part), is_near && !crossings.is_empty());
            }
        }

        #[test]
        fn no_other_base_is_nearer_than_the_one_they_come_from(
            land in any_land(), right in metres(), back in metres(),
            part in any::<prop::sample::Index>(),
        ) {
            let at = land.beside((*part.get(&land.front.parts)).into(), (right, back));
            let base = land.base_near(at);
            let bases = || land.soviets.bases.iter().map(|base| Point::from(*base));
            prop_assert!(bases().any(|it| it == base));
            prop_assert!(bases().all(|it| it.distance(at) >= base.distance(at)));
        }

        #[test]
        fn they_cross_where_the_target_is(
            crossings in prop::collection::btree_map(0..7_000_i32, (0..5_usize, 0..5_usize), 1..5),
            target in 0..7_000_i32, is_at_a_limit in prop::option::of(any::<prop::sample::Index>()),
            further in 0..7_000_i32, north in 0..6_000_i32,
        ) {
            let limits: Vec<i32> = crossings.keys().copied().collect();
            let target = is_at_a_limit.map_or(target, |it| *it.get(&limits));
            let (last, _) = crossings.last_key_value().expect("there is one");
            let [target, further] = [target, target + further].map(|it| it.min(last - 1));
            let crossing = |(west_of, parts): (&i32, &(usize, usize))| Crossing {
                targets_west_of: *west_of,
                parts: (parts.0, parts.0 + parts.1),
            };
            let front = FrontLine {
                rear: 0.0,
                parts: Vec::new(),
                crossings: crossings.iter().map(crossing).collect(),
                behind: 0.0,
            };
            let crosses = |east| front.only_way_to(Place { east, north });
            // The nearest limit to the east of the target counts.
            let limit = crossings.keys().filter(|it| **it > target).min().expect("the last one");
            let (first, more) = crossings[limit];
            prop_assert_eq!(crosses(target), first..=first + more);
            // The same goes for whoever is as far as that limit.
            let is_between = crossings.keys().any(|it| (target + 1..=further).contains(it));
            prop_assert!(is_between || crosses(further) == crosses(target));
        }

        #[test]
        fn every_target_at_summa_can_be_reached(
            east in 0..Terrain::WIDTH, north in 0..Terrain::DEPTH,
        ) {
            let land = Land::summa();
            let crossings = land.crossings_to(Place { east, north });
            prop_assert!(!crossings.is_empty());
            prop_assert!(crossings.iter().all(|it| *it < land.front.parts.len()));
        }
    }
}
