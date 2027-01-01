//! Open water, and how much cold it takes to freeze.

use serde::{Deserialize, Serialize};

/// The waters of the war, which don't freeze at the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Water {
    Lake,
    /// The Vuoksi with Suvanto and the river Taipale, and the Kymi, where the current keeps it open for longer.
    Vuoksi,
    /// The Gulf of Finland, the Bay of Viipuri and Lake Ladoga.
    Sea,
    /// The Arctic Ocean with its fjords, which the Gulf Stream keeps open all winter.
    Ocean,
}

/// Whom the ice bears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ice {
    /// Nobody: the water is open.
    None,
    Men,
    /// Tanks and trucks too.
    Tanks,
}

/// Whom the ice of each water bears at one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frozen([Ice; Water::ALL.len()]);

impl Water {
    pub const ALL: [Self; 4] = [Self::Lake, Self::Vuoksi, Self::Sea, Self::Ocean];

    /// How fast its ice grows with the root of the cold, in centimetres, and how many degree-days it gives
    /// off before there is any. They come from the days on which it froze in the war and the temperatures
    /// until then, see docs/weather.md.
    pub(crate) fn freezes(self) -> (f32, f32) {
        match self {
            Self::Lake => (3.16, 40.0),
            Self::Vuoksi => (1.94, 81.5),
            Self::Sea => (1.54, 358.0),
            Self::Ocean => (0.0, f32::INFINITY),
        }
    }
}

impl Ice {
    const ALL: [Self; 3] = [Self::None, Self::Men, Self::Tanks];

    /// How thick it is at least, in centimetres.
    pub const fn from_centimetres(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Men => 10.0,
            Self::Tanks => 40.0,
        }
    }

    /// Whom so many centimetres bear.
    fn of(centimetres: f32) -> Self {
        let bears = |ice: &Self| centimetres >= ice.from_centimetres();
        let thickest = Self::ALL.into_iter().rfind(bears);
        thickest.expect("water needs no ice to be open")
    }
}

impl Frozen {
    /// All water is open.
    pub const OPEN: Self = Self([Ice::None; Water::ALL.len()]);
    /// In how many ways the waters can be frozen.
    pub(crate) const WAYS: usize = Ice::ALL.len().pow(Water::ALL.len() as u32);

    /// Whom this much ice bears, in centimetres.
    pub(crate) fn of(centimetres: [f32; Water::ALL.len()]) -> Self {
        Self(centimetres.map(Ice::of))
    }

    pub fn bears(self, water: Water) -> Ice {
        self.0[water as usize]
    }

    /// The same for men who have tanks with them: ice that bears only the men is no way for them.
    pub(crate) fn for_tanks(self) -> Self {
        Self(
            self.0
                .map(|ice| if ice == Ice::Tanks { ice } else { Ice::None }),
        )
    }

    /// Below `WAYS`, and different for each way.
    pub(crate) fn number(self) -> usize {
        let each = self.0.into_iter();
        each.fold(0, |number, ice| number * Ice::ALL.len() + ice as usize)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;

    fn any_ice() -> impl Strategy<Value = Ice> {
        prop::sample::select(Ice::ALL.to_vec())
    }

    pub(crate) fn any_frozen() -> impl Strategy<Value = Frozen> {
        [any_ice(), any_ice(), any_ice(), any_ice()].prop_map(Frozen)
    }

    /// Two states, of which the second one bears everyone that the first one does.
    pub(crate) fn ever_more_frozen() -> impl Strategy<Value = (Frozen, Frozen)> {
        (any_frozen(), any_frozen()).prop_map(|(one, other)| {
            let more = |which: usize| one.0[which].max(other.0[which]);
            (one, Frozen(std::array::from_fn(more)))
        })
    }

    proptest! {
        #[test]
        fn each_way_in_which_the_waters_are_frozen_has_a_number(
            one in any_frozen(), other in any_frozen(),
        ) {
            prop_assert!(one.number() < Frozen::WAYS);
            prop_assert_eq!(one == other, one.number() == other.number());
        }

        #[test]
        fn thicker_ice_bears_at_least_as_many(thick in 0.0..80.0_f32, more in 0.0..80.0_f32) {
            prop_assert!(Ice::of(thick) <= Ice::of(thick + more));
            let bears = Ice::of(thick);
            prop_assert!(thick >= bears.from_centimetres());
        }
    }
}
