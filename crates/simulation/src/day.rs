use crate::war::steps_in;

pub(crate) const HOUR: u64 = steps_in(60 * 60);
/// From 00:00 to 23:59.
pub(crate) const DAY: u64 = 24 * HOUR;
/// Midnight at the start of 17 December 1939, the first day of the attack on Summa, in seconds from
/// 1970.
const START: i64 = -948_067_200;
/// The last of the light is gone, and the first of it comes back.
const DUSK: u64 = 16 * HOUR;
const DAWN: u64 = 8 * HOUR + HOUR / 4;

#[cfg(test)]
pub(crate) const NOON: u64 = 12 * HOUR;

/// Whether it is dark after this many steps from the first midnight.
pub(crate) fn is_dark(steps: u64) -> bool {
    !(DAWN..DUSK).contains(&(steps % DAY))
}

/// Local time after this many steps from the first midnight, in seconds from 1970.
pub(crate) fn unix_time(steps: u64) -> i64 {
    START + (steps / steps_in(1)).cast_signed()
}
