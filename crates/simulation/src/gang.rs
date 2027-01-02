//! Men who repair things together. How fast they are depends on how many are left, on the frost and the snow, on the
//! light, and on how tired they are. They can only be in one place.

use serde::{Deserialize, Serialize};

use crate::day::HOUR;
use crate::jobs::Craft;
use crate::{SeededRandom, Weather};

/// Every time for a repair is for frost of so many °C and snow of so many centimetres. In more of either, it takes
/// twice as long after this much more.
const USUAL_COLD: f32 = -10.0;
const USUAL_SNOW: f32 = 40.0;
const COLD_DOUBLES: f32 = 40.0;
const SNOW_DOUBLES: f32 = 100.0;
/// How fast they are in a storm, in the dark without a good reason for it, and once they are worn out.
const IN_A_STORM: f32 = 0.5;
const IN_THE_DARK: f32 = 0.75;
const WORN_OUT: f32 = 0.5;
/// How long they can work until they are worn out, and how long they have to rest then.
const TIRES_IN: u64 = 24 * HOUR;
const RESTS_IN: u64 = 12 * HOUR;

/// What it is like where they work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Conditions {
    pub weather: Weather,
    /// Whether the dark holds them up. It doesn't for what can only be done in it.
    pub dark: bool,
}

impl Conditions {
    /// How fast anyone works, where 1 is usual for the winter.
    fn pace(&self) -> f32 {
        let weather = self.weather;
        let cold = (USUAL_COLD - weather.temperature).max(0.0) / COLD_DOUBLES;
        let snow = (weather.snow - USUAL_SNOW).max(0.0) / SNOW_DOUBLES;
        let storm = if weather.is_a_storm() {
            IN_A_STORM
        } else {
            1.0
        };
        let dark = if self.dark { IN_THE_DARK } else { 1.0 };
        storm * dark / ((1.0 + cold) * (1.0 + snow))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Gang {
    men: usize,
    /// How many there should be.
    full: usize,
    pub craft: Craft,
    /// From 0 for rested to 1 for worn out.
    tired: f32,
}

impl Gang {
    pub fn of(men: usize, full: usize) -> Self {
        Self {
            men,
            full,
            craft: Craft::TRAINED,
            tired: 0.0,
        }
    }

    pub fn men(&self) -> usize {
        self.men
    }

    pub fn lacks(&self) -> usize {
        self.full - self.men
    }

    /// Takes as many of these men as it lacks, and returns how many those are.
    pub fn gets(&mut self, men: usize) -> usize {
        let come = men.min(self.lacks());
        self.men += come;
        come
    }

    /// Each of them falls with this chance. Returns how many do.
    pub fn is_hit(&mut self, chance: f32, random: &mut SeededRandom) -> usize {
        let fallen = (0..self.men).filter(|_| random.chance(chance)).count();
        self.men -= fallen;
        fallen
    }

    /// How much they get done for each step, where 1 is a full and rested gang in the usual weather.
    fn pace(&self, here: Conditions) -> f32 {
        let many = self.men as f32 / self.full as f32;
        many * self.craft.does() * here.pace() * (1.0 - (1.0 - WORN_OUT) * self.tired)
    }

    /// They work for so many steps. Returns how much of the time that the repair takes is over then.
    pub fn works(&mut self, steps: u64, here: Conditions) -> f32 {
        let done = steps as f32 * self.pace(here);
        self.tired = (self.tired + steps as f32 / TIRES_IN as f32).min(1.0);
        done
    }

    pub fn rests(&mut self, steps: u64) {
        self.tired = (self.tired - steps as f32 / RESTS_IN as f32).max(0.0);
    }

    /// How many steps they need for what is left, if everything stays as it is. Nobody who has no men is ever done.
    pub fn needs(&self, left: f32, here: Conditions) -> Option<u64> {
        (self.men > 0).then(|| (left / self.pace(here)).ceil() as u64)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn conditions() -> impl Strategy<Value = Conditions> {
        let weather = (-45.0..5.0_f32, 0.0..25.0_f32, 0.0..5.0_f32, 0.0..150.0_f32);
        (weather, any::<bool>()).prop_map(|((temperature, wind, snowfall, snow), dark)| {
            let weather = Weather {
                temperature,
                wind,
                clouds: 0.5,
                snowfall,
                rain: 0.0,
                snow,
                visibility: 5_000.0,
            };
            Conditions { weather, dark }
        })
    }

    proptest! {
        /// Fewer men, more frost, deeper snow, the dark and tired men all make a repair take longer, and skill makes it
        /// shorter. Half as many men need twice as long.
        #[test]
        fn a_repair_takes_as_long_as_the_men_and_the_ground_make_it(
            men in 1..100_usize, here in conditions(), worked in 0..30_u64,
            colder in 1.0..30.0_f32, deeper in 1.0..80.0_f32,
        ) {
            let mut gang = Gang::of(2 * men, 200);
            gang.works(worked * HOUR, here);
            let done = |gang: Gang, here| gang.clone().works(HOUR, here);
            let usual = done(gang, here);
            prop_assert!(usual > 0.0);
            let half = Gang { men, ..gang };
            prop_assert!((done(half, here) * 2.0 / usual - 1.0).abs() < 1e-3);
            let with = |weather: Weather| done(gang, Conditions { weather, ..here });
            let frost = Weather { temperature: here.weather.temperature.min(USUAL_COLD) - colder, ..here.weather };
            let snow = Weather { snow: here.weather.snow.max(USUAL_SNOW) + deeper, ..here.weather };
            prop_assert!(with(snow) < usual && (here.weather.is_a_storm() || with(frost) < usual));
            let [light, dark] = [false, true].map(|dark| done(gang, Conditions { dark, ..here }));
            prop_assert!(dark < light);
            let mut skilled = gang;
            skilled.craft.repairs_something();
            prop_assert!(done(skilled, here) > usual);
            let mut rested = gang;
            rested.rests(HOUR);
            prop_assert!(done(rested, here) >= usual && (worked == 0 || done(rested, here) > usual));
            // They are done when they say so.
            let needs = gang.needs(usual, here).unwrap();
            prop_assert!(needs.abs_diff(HOUR) <= HOUR / 1_000, "{needs}");
            prop_assert_eq!(Gang { men: 0, ..gang }.needs(usual, here), None);
        }

        /// Nobody appears or disappears, and no gang has more men than it should.
        #[test]
        fn a_gang_has_everyone_who_came_and_did_not_fall(
            full in 1..200_usize, part in 0.0..=1.0_f32, new in 0..300_usize, chance in 0.0..=1.0_f32, seed: u64,
        ) {
            let men = (full as f32 * part) as usize;
            let mut gang = Gang::of(men, full);
            let fallen = gang.is_hit(chance, &mut SeededRandom::new(seed));
            prop_assert_eq!(gang.men() + fallen, men);
            prop_assert!(chance > 0.0 || fallen == 0);
            prop_assert!(chance < 1.0 || gang.men() == 0);
            let before = gang.men();
            let came = gang.gets(new);
            prop_assert_eq!(gang.men(), before + came);
            prop_assert_eq!(came, new.min(full - before));
        }
    }
}
