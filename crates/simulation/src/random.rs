use serde::{Deserialize, Serialize};

/// A SplitMix64 generator. The same seed gives the same numbers on every platform and Rust version.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeededRandom {
    state: u64,
}

impl SeededRandom {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A number from 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        const STEPS: f32 = (1u32 << 24) as f32;
        (self.next_u64() >> 40) as f32 / STEPS
    }

    /// Whether something with this chance, from 0 to 1, happens.
    pub fn chance(&mut self, chance: f32) -> bool {
        self.unit() < chance
    }

    /// A number from `low` to `high`. Rounding can make it exactly `high`.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    pub fn pick(&mut self, range: std::ops::RangeInclusive<u64>) -> u64 {
        self.whole_between(*range.start(), *range.end())
    }

    /// A whole number from `low` up to and including `high`.
    pub fn whole_between(&mut self, low: u64, high: u64) -> u64 {
        low + self.next_u64() % (high - low + 1)
    }
}
