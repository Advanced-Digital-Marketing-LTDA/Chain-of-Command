//! What bombers can do to a target, and how much darkness and weather leave of it.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::{AirMission, AirPlan, BOMBS_REACH, kind};
use crate::day::HOUR;
use crate::terrain::Point;
use crate::weather::CLEAR;
use crate::{Land, Place, Railways, Side, Weather};

/// Flying weather is good under no more clouds than this part of the sky, where one sees at least this far, in
/// metres.
const CLOUDS: f32 = 0.5;
const SEES_AHEAD: f32 = 3_000.0;
/// Nobody flies where it is colder than this, in °C.
const COLDEST: f32 = -40.0;
/// What darkness and the worst visibility each leave of the chance to hit or to find something.
const IN_THE_DARK: f32 = 0.5;
const SEES_NOTHING: f32 = 0.5;
/// A bomb destroys the goods of a depot this close to where it lands, in metres, and sets houses on fire this close.
pub(crate) const DESTROYS_WITHIN: f32 = 15.0;
const BURNS_WITHIN: f32 = 30.0;
/// Nothing useful is left of a target once so much of it is destroyed.
const LEVELED: f32 = 0.9;
/// Bombers that go for a place aim at a depot or a railway this close to it, in metres.
const AIMS_AT: f32 = 150.0;
/// The next hours that Headquarters looks for good flying weather in.
const LOOKS_AHEAD: u64 = 72;
const LOOKS_EACH: u64 = HOUR / 2;

/// What bombs on one place are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    Depot,
    Railway,
    /// Houses, which reach so many metres from there.
    Houses(u32),
    /// A runway, with what stands beside it.
    Airfield,
    /// A warship, wherever it is when they come.
    Ship,
    /// Troops, or whatever else is around.
    Ground,
}

/// What Headquarters expects of an Air Mission before anyone is sent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirOutlook {
    pub arrives_at: u64,
    pub lands_at: u64,
    pub target: Target,
    /// Whether there are houses to go for instead.
    pub has_houses: bool,
    pub is_dark: bool,
    /// How much clouds, fog and snowfall leave of the chance to hit or to find something, and how much is left of it
    /// with the darkness too, both from 0 to 1.
    pub clear: f32,
    pub chance: f32,
    /// Whether the weather is expected to be good, and whether anyone could fly in it.
    pub is_good: bool,
    pub can_fly: bool,
    /// How many bombs should land where they are aimed.
    pub bombs: usize,
    /// How many of them should land on the runway, if it is an airfield.
    pub craters: Option<f32>,
    /// How many should hit the ship, if it is one, and how many more land close to it.
    pub on_the_ship: Option<(f32, f32)>,
    /// Which part of the depot or the village, or of the aircraft and the supplies at an airfield, would be destroyed
    /// if all bombers got there.
    pub destroys: Option<f32>,
    /// How many aircraft could go then, and how many fighters along with them.
    pub free: usize,
    pub free_escort: usize,
    /// The number of the airfield that they would start from.
    pub base: usize,
    /// For fighters that wait on the ground: how long they need to be at the place they guard ahead of bombers, from
    /// when those set out, and how long the bombers need from their closest airfield.
    pub race: Option<(u64, Option<u64>)>,
}

/// When it is good to fly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlyingWeather {
    /// Whether it is light and the weather is good.
    pub is_good: bool,
    pub is_dark: bool,
    /// The good hours that Headquarters expects next, or those that go on now.
    pub expected: Option<(u64, u64)>,
}

/// Whether nobody of either side can fly in this weather.
pub(crate) fn never_flies_in(weather: Weather) -> bool {
    weather.temperature < COLDEST || weather.is_a_storm()
}

/// Whether the weather takes little from those who fly in it.
pub(crate) fn is_good_to_fly(weather: Weather) -> bool {
    !never_flies_in(weather) && weather.clouds <= CLOUDS && weather.visibility >= SEES_AHEAD
}

/// How much of the chance to hit or to find something the weather leaves.
fn clear_in(weather: Weather) -> f32 {
    let hidden = 1.0 - weather.visibility / CLEAR;
    1.0 - (1.0 - SEES_NOTHING) * weather.clouds.max(hidden).clamp(0.0, 1.0)
}

/// The same with the light.
pub(crate) fn chance_in(weather: Weather, is_dark: bool) -> f32 {
    clear_in(weather) * if is_dark { IN_THE_DARK } else { 1.0 }
}

/// Which part of everything within `reach` metres so many bombs hit, if each does so within `each`. Those that fall on
/// what is destroyed already add nothing.
fn part_hit(bombs: f32, reach: f32, each: f32) -> f32 {
    let spared = (1.0 - (each / reach).powi(2)).max(0.0);
    1.0 - spared.powf(bombs)
}

/// The same for a target that is of no use once most of it is gone.
fn part_destroyed(bombs: f32, reach: f32, each: f32) -> f32 {
    let destroyed = part_hit(bombs, reach, each);
    if destroyed >= LEVELED { 1.0 } else { destroyed }
}

/// Which part of the goods there, and which part of the houses, so many bombs destroy.
pub(crate) fn destroyed(bombs: f32, reach: f32) -> (f32, f32) {
    let part = |each| part_destroyed(bombs, reach, each);
    (part(DESTROYS_WITHIN), part(BURNS_WITHIN))
}

/// How far from the middle the bombs of this Air Mission fall, in metres.
pub(crate) fn reach_of(side: Side, mission: AirMission, target: Target) -> f32 {
    let aims_within = kind(side, mission).aims_within;
    match (mission, target) {
        (AirMission::Interdiction, Target::Depot | Target::Railway) => aims_within,
        (AirMission::Interdiction, Target::Houses(reach)) => aims_within.max(reach as f32),
        _ => BOMBS_REACH,
    }
}

impl Target {
    pub(super) fn of(land: Land, plan: AirPlan) -> Self {
        match plan.mission {
            AirMission::AirfieldAttack => Self::Airfield,
            AirMission::ShipAttack => Self::Ship,
            _ => Self::at(land, plan.at, plan.goes_for_houses),
        }
    }

    /// What bombers find at this place. Where there is a depot or a railway too, they go for the houses only if they
    /// are told to.
    pub(crate) fn at(land: Land, at: Place, goes_for_houses: bool) -> Self {
        let middle = Point::from(at);
        let houses = || Self::houses(land, at).unwrap_or(Self::Ground);
        if goes_for_houses {
            houses()
        } else if is_a_depot_within(AIMS_AT, middle) {
            Self::Depot
        } else if Railways::track_at(at, AIMS_AT).is_some() {
            Self::Railway
        } else {
            houses()
        }
    }

    pub(super) fn houses(land: Land, at: Place) -> Option<Self> {
        let reach = crate::fieldworks::village_around(land, at.into())?;
        Some(Self::Houses(reach as u32))
    }
}

/// Goods of either side come in at the places that bring supplies and at stations.
fn is_a_depot_within(metres: f32, at: Point) -> bool {
    static ALL: LazyLock<Vec<Point>> = LazyLock::new(|| {
        let points = Land::whole_war().iter().flat_map(|it| it.points.iter());
        let depots = points.filter(|it| it.brings_supplies());
        let depots = depots.map(|it| it.place.into());
        depots
            .chain(Railways::stations().map(|(_, at)| at))
            .collect()
    });
    ALL.iter().any(|it| it.is_within(metres, at))
}

/// Which part of this target so many bombs destroy, if it is something that can be.
pub(super) fn destroys(target: Target, bombs: f32, reach: f32) -> Option<f32> {
    let (goods, houses) = destroyed(bombs, reach);
    match target {
        Target::Depot => Some(goods),
        // Every aircraft and every store there is hit or spared for itself.
        Target::Airfield => Some(part_hit(bombs, reach, DESTROYS_WITHIN)),
        Target::Houses(_) => Some(houses),
        Target::Railway | Target::Ship | Target::Ground => None,
    }
}

impl FlyingWeather {
    /// Whether it is light and the weather is good in the middle of this division's ground.
    pub(super) fn is_good_now(land: Land, now: u64) -> bool {
        !land.is_dark(now) && is_good_to_fly(land.weather_here(now))
    }

    /// What it is like here now, and what Headquarters expects, which can be wrong.
    pub fn of(land: Land, now: u64) -> Self {
        let (at, is_dark) = (land.ground.headquarters.into(), land.is_dark(now));
        // Now, and then every full and half hour.
        let next =
            (1..=LOOKS_AHEAD * HOUR / LOOKS_EACH).map(|it| (now / LOOKS_EACH + it) * LOOKS_EACH);
        let times = std::iter::once(now).chain(next);
        let is_good =
            |then: &u64| !land.is_dark(*then) && is_good_to_fly(land.expects(at, now, *then));
        let mut good = times.skip_while(|then| !is_good(then));
        let expected = good.next().map(|from| {
            let last = good.take_while(is_good).last().unwrap_or(from);
            (from, (last / LOOKS_EACH + 1) * LOOKS_EACH)
        });
        Self {
            is_good: Self::is_good_now(land, now),
            is_dark,
            expected,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;

    fn a_weather() -> impl Strategy<Value = Weather> {
        (-50.0..5.0_f32, 0.0..1.0_f32, 0.0..CLEAR).prop_map(|(temperature, clouds, visibility)| {
            Weather {
                temperature,
                wind: 0.0,
                clouds,
                snowfall: 0.0,
                rain: 0.0,
                snow: 30.0,
                visibility,
            }
        })
    }

    proptest! {
        /// Any weather that is worse in one way is no better to fly in and leaves no more of the chance to hit. Only a
        /// storm and deep cold keep everyone on the ground.
        #[test]
        fn worse_weather_never_helps(
            weather in a_weather(), colder in 0.0..20.0_f32, more in 0.0..1.0_f32, less in 0.0..1.0_f32,
            snowfall in 0.1..5.0_f32, wind in 15.0..25.0_f32,
        ) {
            let Weather { temperature, clouds, visibility, .. } = weather;
            let worse = [
                Weather { temperature: temperature - colder, ..weather },
                Weather { clouds: clouds + more * (1.0 - clouds), ..weather },
                Weather { visibility: visibility * less, ..weather },
            ];
            for it in worse {
                prop_assert!(!is_good_to_fly(it) || is_good_to_fly(weather));
                prop_assert!(never_flies_in(it) || !never_flies_in(weather));
                prop_assert!(chance_in(it, false) <= chance_in(weather, false));
            }
            prop_assert_eq!(never_flies_in(weather), temperature < COLDEST);
            let storm = Weather { snowfall, wind, visibility: 100.0 * less, temperature: -10.0, ..weather };
            prop_assert!(never_flies_in(storm) && !is_good_to_fly(storm));
        }

        /// The dark takes away half of the chance in any weather, and the weather up to half by day.
        #[test]
        fn the_dark_halves_the_chance(weather in a_weather()) {
            let by_day = chance_in(weather, false);
            prop_assert!((0.5..=1.0).contains(&by_day));
            prop_assert!((chance_in(weather, true) - by_day / 2.0).abs() < 1e-6);
            let clear = Weather { clouds: 0.0, visibility: CLEAR, ..weather };
            let worst = Weather { clouds: 1.0, ..weather };
            prop_assert!(chance_in(clear, false) == 1.0 && chance_in(worst, false) == 0.5);
        }

        /// More bombs destroy more, but each of them less than the one before, until nothing is left. A larger target
        /// suffers less from the same bombs.
        #[test]
        fn bombs_level_a_target_bit_by_bit(
            bombs in 1.0..400.0_f32, more in 20.0..100.0_f32, reach in 60.0..600.0_f32, larger in 1.05..4.0_f32,
        ) {
            for part in [|bombs, reach| destroyed(bombs, reach).0, |bombs, reach| destroyed(bombs, reach).1] {
                let (few, many, most) = (part(bombs, reach), part(bombs + more, reach), part(bombs + 2.0 * more, reach));
                prop_assert!(few > 0.0 && most <= 1.0);
                prop_assert!(many > few || few == 1.0);
                prop_assert!(most == 1.0 || most - many < many - few);
                prop_assert!(part(bombs, larger * reach) < few || few == 1.0);
                prop_assert!(part(1e6, reach) == 1.0 && part(0.0, reach) == 0.0);
            }
        }

        /// Only what an interdiction aims at is smaller or larger than the ground that other bombs fall on.
        #[test]
        fn bombers_aim_at_one_thing_only_behind_the_front(houses in 10..3_000_u32, soviets: bool) {
            let side = if soviets { Side::Soviets } else { Side::Finns };
            for target in [Target::Depot, Target::Railway, Target::Houses(houses), Target::Ground] {
                prop_assert_eq!(reach_of(side, AirMission::CloseSupport, target), BOMBS_REACH);
                let aimed = reach_of(side, AirMission::Interdiction, target);
                match target {
                    Target::Houses(reach) => prop_assert!(aimed >= reach as f32),
                    Target::Ground => prop_assert_eq!(aimed, BOMBS_REACH),
                    _ => prop_assert!(aimed <= BOMBS_REACH),
                }
            }
        }

        /// The hours that Headquarters expects are still to come, by day, and as good as it is told.
        #[test]
        fn good_hours_are_expected_by_day(seed: u64, number: prop::sample::Index, now in 0..100 * DAY) {
            let land = number.get(Land::on_the_first_day()).in_the_winter_of(seed);
            let told = FlyingWeather::of(land, now);
            prop_assert_eq!(told.is_dark, land.is_dark(now));
            prop_assert!(!told.is_good || !told.is_dark && is_good_to_fly(land.weather_here(now)));
            let is_expected = |then| {
                let at = land.ground.headquarters.into();
                !land.is_dark(then) && is_good_to_fly(land.expects(at, now, then))
            };
            // Now, or at a full or half hour.
            let next = (now + 1).next_multiple_of(LOOKS_EACH);
            let mut times = std::iter::once(now).chain((next..=now + 3 * DAY).step_by(LOOKS_EACH as usize));
            let first = times.find(|it| is_expected(*it));
            prop_assert_eq!(told.expected.map(|(from, _)| from), first);
            if let Some((from, until)) = told.expected {
                let next = (from + 1).next_multiple_of(LOOKS_EACH);
                prop_assert!((next..until).step_by(LOOKS_EACH as usize).all(is_expected));
                prop_assert!(until > now + 3 * DAY || !is_expected(until));
            }
        }
    }
}
