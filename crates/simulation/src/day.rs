use crate::Land;
use crate::war::steps_in;

pub(crate) const HOUR: u64 = steps_in(60 * 60);
/// From 00:00 to 23:59.
pub(crate) const DAY: u64 = 24 * HOUR;
#[cfg(test)]
pub(crate) const NOON: u64 = 12 * HOUR;

impl Land {
    /// Local time after this many steps from the first midnight, in seconds from 1970.
    pub(crate) fn unix_time(self, steps: u64) -> i64 {
        self.setting().first_midnight + (steps / steps_in(1)).cast_signed()
    }
}
