//! Open water, and the days on which it freezes: first for men, and later for tanks.

use serde::Deserialize;

use crate::day::DAY;

/// The waters of the Isthmus, which don't freeze at the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Water {
    Lake,
    /// The Vuoksi with Suvanto and the river Taipale, where the current keeps it open for longer.
    Vuoksi,
    /// The Gulf of Finland, the Bay of Viipuri and Lake Ladoga.
    Sea,
}

/// Whom the ice bears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ice {
    /// Nobody: the water is open.
    None,
    Men,
    Tanks,
}

/// The first day of the war on the Isthmus, 30 November 1939, is day 0. The sources for these days are in
/// docs/isthmus.md.
const fn december(day: u64) -> u64 {
    day
}

const fn january(day: u64) -> u64 {
    december(31) + day
}

const fn february(day: u64) -> u64 {
    january(31) + day
}

impl Water {
    pub const ALL: [Self; 3] = [Self::Lake, Self::Vuoksi, Self::Sea];

    /// The days from which it bears men and tanks.
    const fn freezes_on(self) -> (u64, u64) {
        match self {
            Self::Lake => (december(15), january(1)),
            Self::Vuoksi => (december(25), january(20)),
            Self::Sea => (january(15), february(23)),
        }
    }

    /// How often any water has begun to bear someone new, from 0 up to `CHANGES`.
    pub(crate) fn changes_before(now: u64) -> usize {
        let days = Self::ALL
            .iter()
            .flat_map(|water| <[u64; 2]>::from(water.freezes_on()));
        days.filter(|day| now / DAY >= *day).count()
    }

    pub(crate) const CHANGES: usize = 2 * Self::ALL.len();

    /// Whom it bears so many steps after the first midnight.
    pub fn bears(self, now: u64) -> Ice {
        let (men, tanks) = self.freezes_on();
        match now / DAY {
            day if day >= tanks => Ice::Tanks,
            day if day >= men => Ice::Men,
            _ => Ice::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn ice_only_gets_thicker_and_bears_men_before_tanks(
            which in 0..3_usize, day in 0..150_u64, later in 0..150_u64,
        ) {
            let water = Water::ALL[which];
            prop_assert!(water.bears(day * DAY) <= water.bears((day + later) * DAY));
            prop_assert_eq!(water.bears(day * DAY), water.bears((day + 1) * DAY - 1));
            // The first day is open water, and by the end everything bears tanks.
            prop_assert_eq!(water.bears(0), Ice::None);
            prop_assert_eq!(water.bears(150 * DAY), Ice::Tanks);
            // No water goes from open to bearing tanks overnight.
            let (today, tomorrow) = (water.bears(day * DAY), water.bears((day + 1) * DAY));
            prop_assert!(today != Ice::None || tomorrow != Ice::Tanks);
        }

        /// The current keeps the Vuoksi open for longer than a lake, and the sea freezes last.
        #[test]
        fn the_sea_freezes_after_the_vuoksi_and_the_lakes(day in 0..150_u64) {
            let bears = Water::ALL.map(|water| water.bears(day * DAY));
            prop_assert!(bears[0] >= bears[1] && bears[1] >= bears[2]);
        }
    }
}
