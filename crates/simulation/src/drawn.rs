//! What the tests of several modules draw, set up and compare in the same way.

use proptest::prelude::*;

use crate::Land;
use crate::heavy_fire::FURTHEST_SHELL;
use crate::sector::Sector;

/// Every distance is a quarter of a metre, so that it is exact along an axis.
pub(crate) fn quarters(from: i32, to: i32) -> impl Strategy<Value = f32> {
    (4 * from..=4 * to).prop_map(|it| it as f32 / 4.0)
}

/// Just within this, just beyond it, or anywhere up to twice as far.
pub(crate) fn about(limit: f32) -> impl Strategy<Value = f32> {
    prop_oneof![
        Just(limit - 0.25),
        Just(limit + 0.25),
        quarters(0, 2 * limit as i32)
    ]
}

pub(crate) fn rarely() -> impl Strategy<Value = bool> {
    prop::bool::weighted(0.15)
}

/// Whether so many of all of them are about this share, further off than chance would ever have it.
pub(crate) fn is_about(many: usize, all: usize, share: f32) -> bool {
    let (all, share) = (all as f32, share.clamp(0.0, 1.0));
    let by_chance = 6.0 * (all * share * (1.0 - share)).sqrt();
    (many as f32 - all * share).abs() <= by_chance + 1.0
}

/// A sector at this time in which no platoon has any men.
pub(crate) fn sector_without_men(seed: u64, now: u64) -> Sector {
    let mut sector = Sector::new(seed);
    sector.steps = now;
    for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
        platoon.men = 0;
    }
    sector
}

/// How far tanks and anti-tank guns see at Summa, where the air is always clear.
pub(crate) fn sight(now: u64) -> f32 {
    Land::summa().sight(now).of(FURTHEST_SHELL)
}
