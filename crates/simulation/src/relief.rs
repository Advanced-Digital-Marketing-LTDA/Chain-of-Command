//! The dips, mounds and drifts of the ground, which the maps of the time are too coarse to show. They are the same
//! in every war, and deep enough to hide a man who lies down.

use crate::isthmus::wandering;
use crate::{Ground, Point};

/// How wide and how high they are, in metres: mounds with dips between them, and the drifts on top.
const MOUNDS: (f32, f32) = (26.0, 3.2);
const DRIFTS: (f32, f32) = (9.0, 0.7);

/// How much higher the ground is here than the maps say, or lower. `level` is how much of it is left, from 0 to 1.
pub(crate) fn rises(at: Point, level: f32) -> f32 {
    if level <= 0.0 {
        return 0.0;
    }
    let wave = |(wide, high): (f32, f32), which| (wandering(at, wide, which) - 0.5) * high;
    level * (wave(MOUNDS, 11) + wave(DRIFTS, 12))
}

/// How much of it each kind of ground keeps. Water is flat, and people build where the ground is even.
pub(crate) fn left_on(ground: Ground) -> f32 {
    match ground {
        Ground::Ice => 0.0,
        Ground::Village => 0.3,
        Ground::Swamp => 0.5,
        Ground::Open | Ground::Woods | Ground::Road => 1.0,
    }
}

/// The same between the squares of a map that are this wide. It grows from nothing one square away from any ice on,
/// because the edges of lakes wander.
pub(crate) fn left_between(at: (f32, f32), wide: f32, left: impl Fn(i32, i32) -> f32) -> f32 {
    /// So many squares lie around each corner.
    const AROUND: usize = 4;
    let (x, y) = (at.0 / wide, at.1 / wide);
    let (column, row) = (x.floor(), y.floor());
    let (right, above) = (x - column, y - row);
    let (column, row) = (column as i32 - 2, row as i32 - 2);
    let squares: [[f32; AROUND + 1]; AROUND + 1] = std::array::from_fn(|up| {
        std::array::from_fn(|across| left(column + across as i32, row + up as i32))
    });
    let corner = |across: usize, up: usize| {
        let rows = squares[up..up + AROUND].iter();
        rows.flat_map(|row| &row[across..across + AROUND])
            .copied()
            .fold(1.0, f32::min)
    };
    let row = |up: usize| corner(0, up) * (1.0 - right) + corner(1, up) * right;
    row(0) * (1.0 - above) + row(1) * above
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn a_place() -> impl Strategy<Value = Point> {
        (0..100_000_i32, 0..100_000_i32).prop_map(|(east, north)| Point {
            east: east as f32 / 4.0,
            north: north as f32 / 4.0,
        })
    }

    /// A map of squares with a few kinds of ground.
    fn a_map() -> impl Strategy<Value = Vec<Ground>> {
        let ground = prop_oneof![
            1 => Just(Ground::Ice),
            6 => prop::sample::select(vec![Ground::Open, Ground::Woods, Ground::Village, Ground::Swamp]),
        ];
        prop::collection::vec(ground, MANY * MANY)
    }

    const MANY: usize = 12;

    proptest! {
        #[test]
        fn the_more_is_left_the_further_the_ground_is_from_even(
            at in a_place(), less in 0.0..1.0_f32, more in 0.0..1.0_f32,
        ) {
            let (less, more) = (less.min(more), less.max(more));
            prop_assert_eq!(rises(at, 0.0), 0.0);
            prop_assert!(rises(at, less).abs() <= rises(at, more).abs() + 1e-5);
            prop_assert!(rises(at, less) * rises(at, more) >= 0.0);
        }

        /// Somewhere within a short walk a man who lies down is lower than others who stand, and nobody needs to climb.
        #[test]
        fn there_are_dips_to_hide_in_everywhere_and_no_cliffs(at in a_place(), bearing in 0.0..6.3_f32) {
            let (sin, cos) = bearing.sin_cos();
            let along = |metres: f32| rises(Point { east: at.east + sin * metres, north: at.north + cos * metres }, 1.0);
            let heights: Vec<f32> = (0..150).map(|metres| along(metres as f32)).collect();
            let high = heights.iter().copied().fold(f32::MIN, f32::max);
            let low = heights.iter().copied().fold(f32::MAX, f32::min);
            prop_assert!(high - low > 0.6, "{}", high - low);
            prop_assert!(heights.windows(2).all(|it| (it[1] - it[0]).abs() < 0.5));
        }

        #[test]
        fn ice_is_flat_and_the_ground_rises_slowly_from_it(
            map in a_map(), east in 0.0..120.0_f32, north in 0.0..120.0_f32, off in 0.0..0.5_f32,
        ) {
            const WIDE: f32 = 10.0;
            let ground = |column: i32, row: i32| {
                let inside = |it: i32| it.clamp(0, MANY as i32 - 1) as usize;
                map[inside(row) * MANY + inside(column)]
            };
            let left = |east, north| left_between((east, north), WIDE, |column, row| left_on(ground(column, row)));
            let here = left(east, north);
            let (column, row) = ((east / WIDE) as i32, (north / WIDE) as i32);
            prop_assert!((0.0..=left_on(ground(column, row)) + 1e-5).contains(&here));
            let around = (-1..=1).flat_map(|up| (-1..=1).map(move |across| (up, across)));
            let has_ice = around.into_iter().any(|(up, across)| ground(column + across, row + up) == Ground::Ice);
            prop_assert!(!has_ice || here < 1e-5, "{here}");
            prop_assert!((left(east + off, north) - here).abs() <= 1.01 * off / WIDE + 1e-5);
            let all_open = left_between((east, north), WIDE, |_, _| left_on(Ground::Open));
            prop_assert!((all_open - 1.0).abs() < 1e-5);
        }
    }
}
