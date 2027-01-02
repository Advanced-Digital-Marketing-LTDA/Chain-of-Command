//! How a bullet flies through the cold air: it slows down, falls, and takes its time to get there.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::Arm;

/// Nobody can hit anything on purpose beyond this, in metres, so no bullet is followed any further.
pub(crate) const FURTHEST: f32 = 1_000.0;
/// One notch of a rear sight, in metres.
pub(crate) const NOTCH: u32 = 100;
const GRAVITY: f64 = 9.81;
/// The density of the air at sea level and -20 °C, in kg/m³, and how fast sound is in it, in m/s.
const AIR: f64 = 1.395;
const SOUND: f64 = 319.0;
/// From pounds for each square inch to kg/m², which ballistic coefficients are given in.
const METRIC: f64 = 703.07;

/// How much air holds a bullet back at so many times the speed of sound. Standard drag curves, G7 for long
/// pointed bullets and G1 for short round ones.
type Curve = &'static [(f64, f64)];
const G7: Curve = &[
    (0.0, 0.1198),
    (0.7, 0.1197),
    (0.8, 0.1242),
    (0.9, 0.1464),
    (0.95, 0.2054),
    (1.0, 0.3803),
    (1.05, 0.4043),
    (1.1, 0.4014),
    (1.2, 0.3884),
    (1.4, 0.3580),
    (1.6, 0.3315),
    (1.8, 0.3117),
    (2.0, 0.2980),
    (2.5, 0.2697),
    (3.0, 0.2424),
];
const G1: Curve = &[
    (0.0, 0.2629),
    (0.5, 0.2032),
    (0.7, 0.2165),
    (0.8, 0.2546),
    (0.9, 0.3415),
    (1.0, 0.4805),
    (1.1, 0.5883),
    (1.2, 0.6393),
    (1.4, 0.6621),
];

/// What is in the cartridge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Load {
    /// The heavy Finnish D166 for rifles and light machine guns.
    Finnish,
    /// The Soviet light ball for the same weapons.
    Soviet,
    /// The 9 mm round of the Suomi.
    Pistol,
}

/// How far it has fallen and how long it has flown after each metre.
struct Flight {
    falls: Vec<f32>,
    takes: Vec<f32>,
}

impl Load {
    /// How fast it leaves the barrel in m/s, its ballistic coefficient and the curve that this is for.
    fn leaves(self) -> (f64, f64, Curve) {
        match self {
            Self::Finnish => (700.0, 0.224, G7),
            Self::Soviet => (865.0, 0.185, G7),
            Self::Pistol => (396.0, 0.145, G1),
        }
    }

    /// How much it pushes the weapon back as it leaves, in kg m/s.
    pub(crate) fn pushes(self) -> f32 {
        // In kg.
        let weighs = match self {
            Self::Finnish => 0.0130,
            Self::Soviet => 0.0096,
            Self::Pistol => 0.0075,
        };
        (weighs * self.leaves().0) as f32
    }

    fn flight(self) -> &'static Flight {
        static FLIGHTS: [OnceLock<Flight>; 3] = [const { OnceLock::new() }; 3];
        FLIGHTS[self as usize].get_or_init(|| Flight::of(self))
    }

    /// How far it is below the line of the barrel after so many metres.
    pub(crate) fn falls(self, metres: f32) -> f32 {
        between(&self.flight().falls, metres)
    }

    /// How long it takes for so many metres, in seconds.
    pub(crate) fn takes(self, metres: f32) -> f32 {
        between(&self.flight().takes, metres)
    }

    /// How many metres it has come after so many seconds.
    pub(crate) fn gets(self, seconds: f32) -> f32 {
        let takes = &self.flight().takes;
        let next = takes.partition_point(|taken| *taken <= seconds);
        if next == 0 || next == takes.len() {
            return if next == 0 { 0.0 } else { FURTHEST };
        }
        let (before, after) = (takes[next - 1], takes[next]);
        (next - 1) as f32 + (seconds - before) / (after - before)
    }

    /// How much a barrel points up, as a tangent, for the bullet to come back to the line of sight there.
    pub(crate) fn raised_for(self, metres: f32) -> f32 {
        self.falls(metres) / metres
    }
}

/// What a table with a row for each metre says there.
fn between(table: &[f32], metres: f32) -> f32 {
    let metres = metres.clamp(0.0, FURTHEST);
    let row = (metres as usize).min(table.len() - 2);
    table[row] + (table[row + 1] - table[row]) * (metres - row as f32)
}

impl Flight {
    fn of(load: Load) -> Self {
        /// Steps for each metre.
        const FINE: usize = 4;
        let (muzzle, coefficient, curve) = load.leaves();
        let brakes = std::f64::consts::FRAC_PI_8 * AIR / (coefficient * METRIC);
        let (mut fast, mut down, mut fallen, mut taken) = (muzzle, 0.0, 0.0, 0.0);
        let (mut falls, mut takes) = (vec![0.0], vec![0.0]);
        for _ in 0..FURTHEST as usize {
            for _ in 0..FINE {
                let time = 1.0 / (FINE as f64 * fast);
                let slows = brakes * fast * drag(curve, fast / SOUND) * time;
                fallen += (down + GRAVITY * time / 2.0) * time;
                down += GRAVITY * time - down * slows;
                fast -= fast * slows;
                taken += time;
            }
            falls.push(fallen as f32);
            takes.push(taken as f32);
        }
        Self { falls, takes }
    }
}

fn drag(curve: Curve, mach: f64) -> f64 {
    let next = curve.partition_point(|(at, _)| *at <= mach);
    let Some(after) = curve.get(next) else {
        return curve[curve.len() - 1].1;
    };
    let before = curve[next - 1];
    before.1 + (after.1 - before.1) * (mach - before.0) / (after.0 - before.0)
}

impl Arm {
    pub(crate) fn load(self) -> Load {
        match self {
            Self::M27 | Self::LahtiSaloranta => Load::Finnish,
            Self::Mosin | Self::Svt38 | Self::Degtyarev => Load::Soviet,
            Self::Suomi => Load::Pistol,
        }
    }

    /// The furthest that its rear sight can be set to, in metres.
    pub fn sights_up_to(self) -> u32 {
        if self == Self::Suomi { 500 } else { 1_000 }
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;

    pub(crate) fn any_load() -> impl Strategy<Value = Load> {
        prop::sample::select(vec![Load::Finnish, Load::Soviet, Load::Pistol])
    }

    proptest! {
        #[test]
        fn a_bullet_slows_down_and_falls_ever_faster(
            load in any_load(),
            metres in 1.0..900.0_f32,
            further in 5.0..50.0_f32,
        ) {
            let (next, last) = (metres + further, metres + 2.0 * further);
            for flies in [Load::takes, Load::falls] {
                let first = flies(load, next) - flies(load, metres);
                let second = flies(load, last) - flies(load, next);
                prop_assert!(first > 0.0 && second > first, "{first} {second}");
            }
            // In air it falls less than a stone would in the same time.
            let time = load.takes(metres);
            prop_assert!(load.falls(metres) <= 9.81 * time * time / 2.0 + 0.001);
        }

        #[test]
        fn where_a_bullet_gets_and_how_long_it_takes_are_the_same_thing(
            load in any_load(),
            metres in 0.0..FURTHEST,
        ) {
            prop_assert!((load.gets(load.takes(metres)) - metres).abs() < 0.1);
            prop_assert_eq!(load.gets(load.takes(FURTHEST) + 1.0), FURTHEST);
        }
    }
}
