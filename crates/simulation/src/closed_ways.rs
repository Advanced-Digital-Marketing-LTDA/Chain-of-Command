//! No Supply gets past the enemy. A Strategic Point that the enemy holds closes every road and railway that runs
//! past it, from the moment it is taken until it is retaken. Trains, trucks and sleds all follow the same rule.

use crate::terrain::{Point, along};
use crate::{Extent, Ground};

/// A point closes everything this close to it, in metres.
pub(crate) const CLOSES_WITHIN: f32 = 1_500.0;
/// This close to it, nobody makes a new track through the country to get around it. They need a road.
pub(crate) const NEEDS_A_ROAD_WITHIN: f32 = 3_000.0;
/// Only this far from either end of a way are there tracks.
const FROM_THE_ROAD: f32 = 1_500.0;
/// Nobody gets this close to the point itself, whichever side of it they come from.
const AT_THE_POINT: f32 = 300.0;
/// Everything up to this cosine of the angle between someone and a place is on their side of the point. So two ends
/// with the point between them have no side in common.
const OWN_SIDE: f32 = 0.5;

/// Whether a place is on the same side of a point as one end of a way.
fn is_on_the_side_of(end: Point, point: Point, at: Point) -> bool {
    let away = |it: Point| (it.east - point.east, it.north - point.north);
    let ((a, b), (c, d)) = (away(end), away(at));
    a * c + b * d >= OWN_SIDE * a.hypot(b) * c.hypot(d)
}

/// Whether a point of the enemy closes this place to whoever goes from one end of a way to the other.
pub(crate) fn closes(
    point: Point,
    (from, to): (Point, Point),
    at: Point,
    ground: impl Fn(Point) -> Ground,
) -> bool {
    if !at.is_within(NEEDS_A_ROAD_WITHIN, point) {
        return false;
    }
    let is_near_an_end = |metres| at.is_within(metres, from) || at.is_within(metres, to);
    if at.is_within(AT_THE_POINT, point) {
        return !is_near_an_end(AT_THE_POINT);
    }
    let is_closed = at.is_within(CLOSES_WITHIN, point);
    // Whoever attacks the point has it ahead of them, and their Supply comes from behind.
    let is_open = |end: Point| {
        (!is_closed || end.is_within(CLOSES_WITHIN, point)) && is_on_the_side_of(end, point, at)
    };
    if is_open(from) || is_open(to) {
        return false;
    }
    is_closed
        || !is_near_an_end(FROM_THE_ROAD) && !matches!(ground(at), Ground::Road | Ground::Village)
}

/// Whether a point can close anything on this ground.
pub(crate) fn reaches(point: Point, ground: Extent) -> bool {
    ground.inside(point).is_within(NEEDS_A_ROAD_WITHIN, point)
}

/// Whether a place lies between these men and where their Supply comes from, as a commander sees it on the map.
pub(crate) fn lies_between(place: Point, (from, to): (Point, Point)) -> bool {
    let (metres, away) = along(&[from, to], place);
    let long = from.distance(to);
    away <= CLOSES_WITHIN && metres > 0.0 && metres < long
}

/// What part of these men gets its Supply past this place, from the closest of these depots, from 0 to 1.
pub(crate) fn cuts_off(place: Point, depots: &[Point], men: &[Point]) -> f32 {
    let is_cut_off = |at: &&Point| {
        let others = depots.iter().filter(|it| **it != place);
        let depot = others.min_by(|a, b| a.distance(**at).total_cmp(&b.distance(**at)));
        depot.is_some_and(|it| lies_between(place, (*it, **at)))
    };
    men.iter().filter(is_cut_off).count() as f32 / men.len().max(1) as f32
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn beside(from: Point, angle: f32, metres: f32) -> Point {
        let (north, east) = angle.sin_cos();
        Point {
            east: from.east + east * metres,
            north: from.north + north * metres,
        }
    }

    fn angle() -> impl Strategy<Value = f32> {
        0.0..std::f32::consts::TAU
    }

    fn a_ground() -> impl Strategy<Value = Ground> {
        prop::sample::select(Ground::ALL.to_vec())
    }

    const POINT: Point = Point {
        east: 50_000.0,
        north: 50_000.0,
    };

    proptest! {
            /// Whoever comes from far away and goes far away doesn't get past it on any ground. A little further out they
            /// need a road to get to the other side. Far from it everything is open.
            #[test]
            fn a_point_closes_whatever_runs_past_it(
                ends in prop::array::uniform2((angle(), 5_000.0..40_000.0_f32)),
                bearing in angle(), away in 0.0..6_000.0_f32, ground in a_ground(),
            ) {
                let [from, to] = ends.map(|(angle, metres)| beside(POINT, angle, metres));
                let at = beside(POINT, bearing, away);
                let is_closed = closes(POINT, (from, to), at, |_| ground);
                let is_a_road = matches!(ground, Ground::Road | Ground::Village);
                let apart = ends.map(|(angle, _)| {
                    let apart = (angle - bearing).abs();
                    apart.min(std::f32::consts::TAU - apart).to_degrees()
                });
                match away {
                    ..1_499.0 => prop_assert!(is_closed),
                    1_501.0..2_999.0 if apart.iter().all(|it| *it > 60.1) => {
                        prop_assert_eq!(is_closed, !is_a_road);
                    }
                    1_501.0..2_999.0 if apart.iter().any(|it| *it < 59.9) => prop_assert!(!is_closed),
                    3_001.0.. => prop_assert!(!is_closed),
                    _ => {}
                }
                prop_assert_eq!(closes(POINT, (to, from), at, |_| ground), is_closed);
            }

            /// The way behind those who attack the point is open all along, and nothing beyond the point is.
            #[test]
            fn attackers_keep_the_way_behind_them(
                bearing in angle(), stand in 301.0..1_499.0_f32, far in 5_000.0..30_000.0_f32,
                part in 0.0..1.0_f32, beyond in 301.0..1_499.0_f32, ground in a_ground(),
            ) {
                let to = beside(POINT, bearing, stand);
                let from = beside(POINT, bearing, far);
                let behind = beside(POINT, bearing, stand + (far - stand) * part);
                prop_assert!(!closes(POINT, (from, to), behind, |_| ground));
                let other_side = beside(POINT, bearing + std::f32::consts::PI, beyond);
                prop_assert!(closes(POINT, (from, to), other_side, |_| ground));
            }

            /// The more of them have the place between them and their depot, the more it cuts off, wherever it lies.
            /// Whoever stands before it, and whoever has a depot on their own side of it, isn't cut off.
            #[test]
            fn a_place_cuts_off_whoever_is_behind_it(
                bearing in angle(), base in 3_000.0..30_000.0_f32, aside in -1_000.0..1_000.0_f32,
                behind in prop::collection::vec(1_000.0..9_000.0_f32, 1..6),
                before in prop::collection::vec(0.1..0.9_f32, 0..6),
            ) {
                use std::f32::consts::PI;
                let depot = beside(POINT, bearing + PI, base);
                let men = |ahead: f32| beside(depot, bearing, base + ahead);
                let place = beside(POINT, bearing + PI / 2.0, aside);
                let all: Vec<Point> = behind.iter().map(|it| men(*it)).collect();
                let others = before.iter().map(|part| beside(depot, bearing, (base - 1.0) * part));
                let mixed: Vec<Point> = all.iter().copied().chain(others).collect();
                prop_assert_eq!(cuts_off(place, &[depot], &all), 1.0);
                let part = all.len() as f32 / mixed.len() as f32;
                prop_assert!((cuts_off(place, &[depot], &mixed) - part).abs() < 1e-6);
    prop_assert_eq!(cuts_off(place, &[depot, men(behind[0] + 10.0)], &all[..1]), 0.0);
                prop_assert_eq!(cuts_off(place, &[], &all), 0.0);
                prop_assert_eq!(cuts_off(place, &[depot], &[]), 0.0);
            }

            /// Two ends on opposite sides never meet next to the point, however close they are.
            #[test]
            fn nobody_slips_through_between_two_sides(
                bearing in angle(), stands in prop::array::uniform2(600.0..1_499.0_f32),
                across in 301.0..1_499.0_f32, left: bool, ground in a_ground(),
            ) {
                use std::f32::consts::{FRAC_PI_2, PI};
                let ends = (beside(POINT, bearing, stands[0]), beside(POINT, bearing + PI, stands[1]));
                let aside = beside(POINT, bearing + if left { FRAC_PI_2 } else { -FRAC_PI_2 }, across);
                prop_assert!(closes(POINT, ends, aside, |_| ground));
                prop_assert!(closes(POINT, ends, POINT, |_| ground));
            }
        }
}
