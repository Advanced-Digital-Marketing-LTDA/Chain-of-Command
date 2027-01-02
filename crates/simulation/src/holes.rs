//! The holes that shells leave in the ground. Men lie in them, and only what reaches over the edge can be seen and hit.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::Point;

/// How deep a hole is in its middle, and how high the earth is heaped up around it, for each metre of its radius.
/// The model in `art/models.py` has the same shape.
const DEEP: f32 = 0.42;
const HEAPED: f32 = 0.12;
/// How far the heaped earth reaches, for each metre of its radius.
const HEAP_REACHES: f32 = 1.35;
/// Nothing of a hole reaches further from its middle than this, in metres.
const WIDEST: f32 = Holes::REACH * HEAP_REACHES;
/// Whoever lies at the edge lies this deep, in metres, so that he can just look over it.
const AT_ITS_EDGE: f32 = 0.15;

/// A hole on the map. Its radius is in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hole {
    pub at: Point,
    pub radius: f32,
}

impl Hole {
    /// How much higher the ground is than before the shell fell, this far from the middle. In the hole that is less
    /// than nothing.
    fn rises(&self, away: f32) -> f32 {
        let part = away / self.radius;
        if part < 1.0 {
            ((DEEP + HEAPED) * part * part - DEEP) * self.radius
        } else {
            let left = (HEAP_REACHES - part) / (HEAP_REACHES - 1.0);
            HEAPED * self.radius * left.max(0.0)
        }
    }

    /// Where someone lies in it who keeps his eyes on an enemy in this direction. `who` is his own number from 0 to 1,
    /// so that two men don't lie in the same place.
    pub(crate) fn lies_in(&self, enemy: f32, who: f32) -> Point {
        /// They lie this far apart at most, as an angle around its middle.
        const SIDE_BY_SIDE: f32 = 2.0;
        let part = ((DEEP - AT_ITS_EDGE / self.radius) / (DEEP + HEAPED)).sqrt();
        let (sin, cos) = (enemy + (who - 0.5) * SIDE_BY_SIDE).sin_cos();
        Point {
            east: self.at.east + sin * part * self.radius,
            north: self.at.north + cos * part * self.radius,
        }
    }
}

/// All holes around a fight, from west to east.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<Hole>", into = "Vec<Hole>")]
pub struct Holes {
    all: Arc<[Hole]>,
    /// Another number for other holes.
    mark: u64,
}

impl From<Vec<Hole>> for Holes {
    fn from(all: Vec<Hole>) -> Self {
        all.into_iter().collect()
    }
}

impl From<Holes> for Vec<Hole> {
    fn from(holes: Holes) -> Self {
        holes.all.to_vec()
    }
}

impl FromIterator<Hole> for Holes {
    fn from_iter<T: IntoIterator<Item = Hole>>(all: T) -> Self {
        let mut all: Vec<Hole> = all.into_iter().collect();
        all.sort_by(|a, b| a.at.east.total_cmp(&b.at.east));
        let numbers = all
            .iter()
            .flat_map(|it| [it.at.east, it.at.north, it.radius]);
        let mark = numbers.fold(0, |mark: u64, it| {
            (mark.rotate_left(5) ^ u64::from(it.to_bits())).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        });
        Self {
            all: all.into(),
            mark,
        }
    }
}

impl Holes {
    /// Nobody in a hole is further from its middle than this, in metres.
    pub(crate) const REACH: f32 = 2.5;

    /// A number that other holes don't have.
    pub(crate) fn mark(&self) -> u64 {
        self.mark
    }

    /// Those whose middle is this close to a place.
    pub(crate) fn near(&self, at: Point, within: f32) -> impl Iterator<Item = &Hole> {
        let first = self.all.partition_point(|it| it.at.east < at.east - within);
        let those = self.all[first..].iter();
        those
            .take_while(move |it| it.at.east <= at.east + within)
            .filter(move |it| it.at.distance(at) <= within)
    }

    /// How much higher the ground is here because of them. Where two meet, the deeper one counts.
    pub fn rise(&self, at: Point) -> f32 {
        let all = self.near(at, WIDEST);
        let all = all.map(|it| it.rises(it.at.distance(at)));
        all.fold(0.0, |so_far, it| {
            if so_far < 0.0 || it < 0.0 {
                so_far.min(it)
            } else {
                so_far.max(it)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn a_hole() -> impl Strategy<Value = Hole> {
        (-10.0..10.0_f32, -10.0..10.0_f32, 1.0..=2.5_f32).prop_map(|(east, north, radius)| Hole {
            at: Point { east, north },
            radius,
        })
    }

    fn holes() -> impl Strategy<Value = Vec<Hole>> {
        prop::collection::vec(a_hole(), 0..8)
    }

    fn from(at: Point, bearing: f32, metres: f32) -> Point {
        Point {
            east: at.east + bearing.sin() * metres,
            north: at.north + bearing.cos() * metres,
        }
    }

    proptest! {
        /// From its middle the ground climbs to the edge, and from there it falls back to what it was.
        #[test]
        fn a_hole_is_deepest_in_its_middle_and_has_a_heap_around_it(
            hole in a_hole(), bearing in 0.0..6.3_f32, one in 0.0..1.0_f32, other in 0.0..1.0_f32,
        ) {
            let all: Holes = [hole].into_iter().collect();
            let rise = |part: f32| all.rise(from(hole.at, bearing, part * hole.radius));
            let (near, far) = (one.min(other), one.max(other));
            prop_assert!(rise(near) <= rise(far) + 1e-3);
            prop_assert!(rise(0.0) < -0.3 && rise(0.0) >= -1.1);
            prop_assert!(rise(0.99) > 0.05 && rise(1.01) > 0.05);
            let beyond = |part: f32| rise(1.0 + part * (HEAP_REACHES - 1.0));
            prop_assert!(beyond(near) >= beyond(far) - 1e-3 && beyond(far) >= 0.0);
            prop_assert_eq!(rise(HEAP_REACHES + 0.01), 0.0);
        }

        /// It doesn't matter in which order the shells fell, and another hole makes none less deep.
        #[test]
        fn where_holes_meet_the_deepest_counts(
            all in holes(), more in a_hole(), at in a_hole(), within in 0.0..12.0_f32,
        ) {
            let at = at.at;
            let rise = |all: &[Hole]| all.iter().copied().collect::<Holes>().rise(at);
            let mut turned = all.clone();
            turned.reverse();
            prop_assert_eq!(rise(&all), rise(&turned));
            let mut with_it = all.clone();
            with_it.push(more);
            let (before, alone) = (rise(&all), rise(&[more]));
            let deepest = before.min(alone);
            prop_assert_eq!(rise(&with_it), if deepest < 0.0 { deepest } else { before.max(alone) });
            let sorted: Holes = all.iter().copied().collect();
            let near = all.iter().filter(|it| it.at.distance(at) <= within).count();
            prop_assert_eq!(sorted.near(at, within).count(), near);
        }

        /// He lies in the half that is closer to the enemy, as deep as in any other hole, and beside the others.
        #[test]
        fn a_man_in_a_hole_looks_over_its_edge(
            hole in a_hole(), enemy in 0.0..6.3_f32, (one, other) in (0.0..1.0_f32, 0.0..1.0_f32),
        ) {
            let all: Holes = [hole].into_iter().collect();
            let (here, there) = (hole.lies_in(enemy, one), hole.lies_in(enemy, other));
            prop_assert!((all.rise(here) + AT_ITS_EDGE).abs() < 1e-3);
            let ahead = (here.east - hole.at.east) * enemy.sin() + (here.north - hole.at.north) * enemy.cos();
            prop_assert!(ahead > 0.0);
            prop_assert!(here.distance(there) >= (one - other).abs());
        }
    }
}
