//! The weather of a whole winter, day by day and hour by hour, and what comes of it: how far one sees,
//! how deep the snow is, and what the ice bears. The seed of a War decides it, within what each month was
//! really like. The rules and their sources are in docs/weather.md.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::fmt;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Serialize};

use crate::day::{DAY, HOUR};
use crate::terrain::{Mover, Point};
use crate::war::steps_in;
use crate::water::{Frozen, Water};
use crate::{Ground, Land, SeededRandom};

/// What it is like at one place at one time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// In °C.
    pub temperature: f32,
    /// In metres each second.
    pub wind: f32,
    /// How much of the sky they cover, from 0 to 1.
    pub clouds: f32,
    /// In millimetres of water an hour. A millimetre is about a centimetre of new snow.
    pub snowfall: f32,
    /// The same, where it is too warm for snow.
    pub rain: f32,
    /// How deep the snow lies, in centimetres.
    pub snow: f32,
    /// How far one can see through the air, in metres.
    pub visibility: f32,
}

/// How far someone sees at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sight {
    pub dark: bool,
    pub visibility: f32,
}

/// What Headquarters expects of the hours to come. It can be wrong.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forecast {
    pub lowest: f32,
    pub highest: f32,
    /// When snow or rain begins, in steps.
    pub falls_at: Option<u64>,
    /// When a snowstorm begins and ends, in steps.
    pub storm: Option<(u64, u64)>,
    pub fog: bool,
}

/// Every day of the war.
pub(crate) struct Winter {
    /// Nothing for the usual winter, where every day is the same.
    pub seed: Option<u64>,
    days: Vec<Day>,
}

/// Its weather is that of its noon where nothing else is said.
#[derive(Clone, Copy, Debug, Default)]
struct Day {
    /// Over the whole day, in °C, and how far the afternoon is above it.
    mean: f32,
    swing: f32,
    clouds: f32,
    wind: f32,
    /// All that falls, in millimetres, from this hour on and for so many hours.
    falls: f32,
    from: f32,
    lasts: f32,
    /// How far one sees through the fog of its morning, in metres.
    fog: Option<f32>,
    /// How deep the snow is at midnight, in centimetres.
    snow: f32,
    /// How far each water has frozen at midnight.
    waters: [Freezing; Water::ALL.len()],
    /// When the light comes and goes, in steps from midnight: the first of it, the sun, and the last.
    dawn: u64,
    sunrise: u64,
    sunset: u64,
    dusk: u64,
    /// How wrong the forecast for this day is, in °C and in hours, and whether it misses a snowfall.
    off_by: f32,
    late_by: f32,
    misses_snow: bool,
}

/// Cold that has gone into water, in degree-days, and the ice that has come of it, in centimetres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Freezing {
    cold: f32,
    pub ice: f32,
}

/// What a month was like in Leningrad from December 1939 on.
struct Month {
    days: usize,
    /// The mean of a day, how much it differs between days, and the coldest and the warmest day.
    mean: f32,
    differs: f32,
    coldest: f32,
    warmest: f32,
    /// How many of the days are wet, and how many millimetres fall on such a day.
    wet: f32,
    falls: f32,
}

const fn month(days: usize, [mean, differs, coldest, warmest, wet, falls]: [f32; 6]) -> Month {
    Month {
        days,
        mean,
        differs,
        coldest,
        warmest,
        wet,
        falls,
    }
}

/// Counted from the records of the weather station of Leningrad, from December 1939 to November 1940. The
/// first day of the war, 30 November, is taken as one of December.
const MONTHS: [Month; 12] = [
    month(32, [-6.1, 5.7, -16.8, 1.9, 0.39, 1.8]),
    month(31, [-14.6, 8.2, -32.5, 0.4, 0.48, 1.3]),
    month(29, [-14.5, 6.6, -24.8, 0.3, 0.38, 2.2]),
    month(31, [-8.4, 4.5, -17.6, 0.6, 0.32, 2.0]),
    month(30, [1.7, 2.5, -3.7, 7.3, 0.27, 1.8]),
    month(31, [11.6, 3.6, 5.1, 17.1, 0.19, 5.9]),
    month(30, [14.7, 5.8, 8.0, 26.6, 0.30, 3.2]),
    month(31, [19.2, 2.9, 14.7, 24.4, 0.42, 6.0]),
    month(31, [16.4, 2.3, 10.8, 21.7, 0.48, 5.8]),
    month(30, [11.2, 2.4, 3.8, 14.6, 0.67, 5.1]),
    month(31, [4.7, 3.3, -2.2, 9.0, 0.39, 2.9]),
    month(29, [1.1, 2.8, -5.4, 4.8, 0.50, 5.3]),
];
/// How many days are worked out. After them the last year comes again.
const YEAR: usize = 366;
const DAYS: usize = 2 * YEAR;
/// How much of what sets a day apart is still there on the next.
const LINGERS: f32 = 0.75;
/// A wet day is this much milder, and a dry one this much colder, in °C.
const MILDER_IF_WET: f32 = 1.5;
/// The most that falls in one day, in millimetres.
const FALLS_AT_MOST: f32 = 15.0;
/// How far the afternoon is above the mean of its day, under clouds and under a clear sky.
const SWINGS: [f32; 2] = [1.5, 9.0];
const WARMEST_AT: f32 = 14.0;
/// Below this it snows, and above it rains, in °C.
const SNOWS_BELOW: f32 = 0.5;
/// Fog comes on a dry and calm day, more often on a mild one, and lies between these hours.
const FOG_IF_MILD: f32 = 0.25;
const FOG_IF_COLD: f32 = 0.05;
const MILD: f32 = -6.0;
const FOG_LIES: [f32; 2] = [1.0, 12.0];
const SEEN_THROUGH_FOG: [f32; 2] = [60.0, 400.0];
/// The snow on the first day of the war, how much of it settles each day, and how much a degree-day of
/// thaw melts, in centimetres.
const FIRST_SNOW: f32 = 5.0;
const SETTLES: f32 = 0.01;
const SNOW_MELTS: f32 = 1.5;
/// The same for ice.
const ICE_MELTS: f32 = 1.5;
/// Weather moves from the west to the east at so many metres each second.
const MOVES_AT: f32 = 10.0;
/// Nobody sees further than this through clear air, in metres.
pub(crate) const CLEAR: f32 = 20_000.0;
/// How far one sees in snow or rain of a millimetre an hour, in metres.
const SEEN_THROUGH_SNOW: f32 = 900.0;
const SEEN_THROUGH_RAIN: f32 = 6_000.0;
/// Wind above this whirls up falling snow, which makes it this much harder to see through for each metre a
/// second, up to `DRIFTS_AT_MOST` times.
const DRIFTS_ABOVE: f32 = 8.0;
const DRIFTS: f32 = 1.0;
/// How much more wind there is for each millimetre that falls in an hour.
const WINDIER: f32 = 6.0;
const SEEN_AT_LEAST: f32 = 20.0;
/// Snow is a storm in this much wind, if one sees no further than this.
const STORM_WIND: f32 = 10.0;
const SEEN_IN_A_STORM: f32 = 500.0;
/// How far away everything is at night compared to by day.
pub(crate) const IN_THE_DARK: f32 = 0.4;
/// Snow this deep is what the usual paces are for, in centimetres.
const USUAL_SNOW: f32 = 30.0;
/// What a storm leaves of the pace of men and tanks.
const PACE_IN_A_STORM: f32 = 0.6;
/// Where the sun is measured, in degrees, and how far that is ahead of the clock's own meridian.
const LATITUDE: f32 = 60.5;
const EAST_OF_THE_CLOCK: f32 = 29.3 - 30.0;
/// How deep the sun stands below the horizon when the first and the last of the light are there, and when
/// its upper edge shows, in degrees.
const TWILIGHT: f32 = -6.0;
const SUN_SHOWS: f32 = -0.83;

/// A fraction of the way from one to the other.
fn blend(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

/// Two numbers that belong to the start and to the end of a scale.
fn on([low, high]: [f32; 2], part: f32) -> f32 {
    blend(low, high, part)
}

/// Around 0, and rarely further than 2 from it.
fn normal(random: &mut SeededRandom) -> f32 {
    (0..12).map(|_| random.unit()).sum::<f32>() - 6.0
}

impl Month {
    /// What it is like so many days after the war began. Around the end of a month it goes over to the next
    /// one in a few days, so that no month begins with a leap.
    fn at(day: usize) -> Self {
        let day = day % YEAR;
        let mut begins = 0;
        let mut which = 0;
        while begins + MONTHS[which].days <= day {
            begins += MONTHS[which].days;
            which += 1;
        }
        const GOES_OVER_IN: f32 = 5.0;
        let (since, left) = (day - begins, begins + MONTHS[which].days - 1 - day);
        let beside = if since < left { MONTHS.len() - 1 } else { 1 };
        let edge = since.min(left) as f32;
        let part = (0.5 - (edge + 0.5) / (2.0 * GOES_OVER_IN)).max(0.0);
        // Before the first December there was a November much like that December.
        let beside = if day < MONTHS[0].days / 2 {
            which
        } else {
            (which + beside) % MONTHS.len()
        };
        let (its, other) = (&MONTHS[which], &MONTHS[beside]);
        let of = |what: fn(&Self) -> f32| blend(what(its), what(other), part);
        Self {
            days: its.days,
            mean: of(|it| it.mean),
            differs: of(|it| it.differs),
            coldest: of(|it| it.coldest),
            warmest: of(|it| it.warmest),
            wet: of(|it| it.wet),
            falls: of(|it| it.falls),
        }
    }
}

impl Day {
    /// The mean of the day, and what falls on it. `differs` is what sets the days before it apart.
    fn any(number: usize, differs: &mut f32, random: &mut SeededRandom) -> Self {
        let month = Month::at(number);
        *differs = *differs * LINGERS + normal(random) * (1.0 - LINGERS * LINGERS).sqrt();
        let is_wet = random.chance(month.wet);
        let wet = if is_wet {
            MILDER_IF_WET
        } else {
            -MILDER_IF_WET * month.wet / (1.0 - month.wet)
        };
        let mean = month.mean + *differs * month.differs + wet;
        let mean = mean.clamp(month.coldest, month.warmest);
        let clouds = if is_wet {
            random.between(0.8, 1.0)
        } else {
            random.between(0.0, 0.7)
        };
        let falls = -month.falls * (1.0 - random.unit()).ln();
        let wind = random.between(2.0, 9.0);
        let fog = if mean > MILD {
            FOG_IF_MILD
        } else {
            FOG_IF_COLD
        };
        let fog = random.chance(fog) && !is_wet;
        let through = on(SEEN_THROUGH_FOG, random.unit());
        Self {
            mean,
            swing: blend(SWINGS[1], SWINGS[0], clouds),
            clouds,
            // Fog lies only while the air is calm.
            wind: if fog { wind / 3.0 } else { wind },
            falls: if is_wet {
                falls.min(FALLS_AT_MOST)
            } else {
                0.0
            },
            from: random.between(0.0, 24.0),
            lasts: random.between(5.0, 14.0),
            fog: fog.then_some(through),
            off_by: random.between(-3.0, 3.0),
            late_by: random.between(-3.0, 3.0),
            misses_snow: random.chance(0.15),
            ..Self::default()
        }
    }

    /// When the sun is where on this day, so many days after 30 November.
    fn has_its_light(&mut self, number: usize) {
        let of_the_year = ((333 + number) % 365) as f32;
        let angle = TAU * (of_the_year - 80.0) / 365.0;
        let height = 23.44_f32.to_radians() * angle.sin();
        // How far the sun is behind the clock at noon, in minutes.
        let around = TAU * (of_the_year - 80.0) / 364.0;
        let ahead = 9.87 * (2.0 * around).sin() - 7.53 * around.cos() - 1.5 * around.sin();
        let noon = 12.0 - EAST_OF_THE_CLOCK / 15.0 - ahead / 60.0;
        let latitude = LATITUDE.to_radians();
        // How many hours before and after noon it stands this high.
        let away = |degrees: f32| {
            let high = degrees.to_radians().sin() - latitude.sin() * height.sin();
            let turned = high / (latitude.cos() * height.cos());
            turned.clamp(-1.0, 1.0).acos() / TAU * 24.0
        };
        let at = |hours: f32| (hours.clamp(0.0, 24.0) * HOUR as f32) as u64;
        let (light, sun) = (away(TWILIGHT), away(SUN_SHOWS));
        self.dawn = at(noon - light);
        self.sunrise = at(noon - sun);
        self.sunset = at(noon + sun);
        self.dusk = at(noon + light);
    }

    /// How much of the largest swing between day and night there is. It takes a high sun to warm the air by
    /// day, or a deep cold to lose its warmth at night.
    fn swings(&self) -> f32 {
        let light = (self.sunset - self.sunrise) as f32 / HOUR as f32;
        let by_the_sun = (light - 6.0) / 10.0;
        let by_the_cold = -self.mean / 25.0;
        by_the_sun.max(by_the_cold).clamp(0.25, 1.0)
    }

    /// How much falls each hour this many hours after its midnight, in millimetres.
    fn falls_at(&self, hours: f32) -> f32 {
        let part = (hours - self.from) / self.lasts;
        if self.falls > 0.0 && (0.0..1.0).contains(&part) {
            self.falls / self.lasts * PI / 2.0 * (part * PI).sin()
        } else {
            0.0
        }
    }

    /// The snow that is left at the next midnight.
    fn snow_after(&self) -> f32 {
        let new = if self.mean < SNOWS_BELOW {
            self.falls
        } else {
            0.0
        };
        let melts = SNOW_MELTS * self.mean.max(0.0);
        (self.snow * (1.0 - SETTLES) + new - melts).max(0.0)
    }
}

impl Freezing {
    /// After a day of this mean temperature. Deep water and a current have to give off much heat before any
    /// ice comes, and then it grows ever more slowly.
    #[must_use]
    fn after(self, mean: f32, water: Water) -> Self {
        let (grows, first) = water.freezes();
        if mean < 0.0 {
            let cold = self.cold - mean;
            let ice = grows * (cold - first).max(0.0).sqrt();
            Self { cold, ice }
        } else if self.ice > 0.0 {
            let ice = (self.ice - ICE_MELTS * mean).max(0.0);
            let cold = first + (ice / grows).powi(2);
            Self { cold, ice }
        } else {
            let cold = (self.cold - mean).max(0.0);
            Self { cold, ice: 0.0 }
        }
    }

    /// How many degree-days of frost are missing until there is this much ice.
    fn lacks(self, ice: f32, water: Water) -> f32 {
        let (grows, first) = water.freezes();
        first + (ice / grows).powi(2) - self.cold
    }
}

impl Winter {
    /// The winter that this seed leads to, which is worked out once and kept.
    pub(crate) fn of(seed: u64) -> &'static Self {
        static WINTERS: LazyLock<Mutex<HashMap<u64, &'static Winter>>> =
            LazyLock::new(Mutex::default);
        let mut winters = WINTERS.lock().expect("nobody panics with it");
        winters.entry(seed).or_insert_with(|| {
            // The same seed decides the battles, which have nothing to do with the weather.
            const OTHERS: u64 = 0x57EA_7AE2;
            let random = &mut SeededRandom::new(seed ^ OTHERS);
            let mut differs = normal(random);
            let days = (0..DAYS).map(|day| Day::any(day, &mut differs, random));
            Box::leak(Box::new(Self::from_days(Some(seed), days, FIRST_SNOW)))
        })
    }

    /// A winter whose days are all alike, for a Sector that is no part of a war: calm, clear and cold, with
    /// the usual snow.
    pub(crate) fn usual() -> &'static Self {
        static USUAL: LazyLock<Winter> = LazyLock::new(|| {
            let day = Day {
                mean: -10.0,
                ..Day::default()
            };
            let mut winter = Winter::from_days(None, std::iter::repeat_n(day, DAYS), USUAL_SNOW);
            for day in &mut winter.days {
                day.snow = USUAL_SNOW;
                day.dawn = 8 * HOUR + HOUR / 4;
                day.sunrise = 9 * HOUR + HOUR / 4;
                day.sunset = 15 * HOUR;
                day.dusk = 16 * HOUR;
            }
            winter
        });
        &USUAL
    }

    /// Works out what comes of the days before each day.
    fn from_days(seed: Option<u64>, days: impl Iterator<Item = Day>, snow: f32) -> Self {
        let mut before: Option<Day> = None;
        let days = days.enumerate().map(|(number, mut day)| {
            day.has_its_light(number);
            day.swing *= day.swings();
            day.snow = snow;
            if let Some(before) = before {
                day.snow = before.snow_after();
                day.waters = std::array::from_fn(|which| {
                    before.waters[which].after(before.mean, Water::ALL[which])
                });
            }
            before = Some(day);
            day
        });
        Self {
            seed,
            days: days.collect(),
        }
    }

    fn day(&self, day: u64) -> &Day {
        let day = day as usize;
        let known = if day < DAYS {
            day
        } else {
            YEAR + (day - YEAR) % YEAR
        };
        &self.days[known]
    }

    fn weather(&self, at: Point, now: u64) -> Weather {
        self.weather_if(at, now, true)
    }

    /// The same with or without the snow and rain that fall.
    fn weather_if(&self, at: Point, now: u64, falls: bool) -> Weather {
        // It has come from the west.
        let late = (at.east.max(0.0) / MOVES_AT) as u64 * steps_in(1);
        let then = now.saturating_sub(late);
        let (day, hours) = (then / DAY, (then % DAY) as f32 / HOUR as f32);
        // From the noon before to the one after.
        let (from, part) = if hours < 12.0 {
            (day.saturating_sub(1), hours / 24.0 + 0.5)
        } else {
            (day, hours / 24.0 - 0.5)
        };
        let (from, to) = (
            self.day(from),
            self.day(if hours < 12.0 { day } else { day + 1 }),
        );
        let of = |what: fn(&Day) -> f32| blend(what(from), what(to), part);
        let its = self.day(day);
        let falls = if falls {
            its.falls_at(hours)
                + (day.checked_sub(1)).map_or(0.0, |it| self.day(it).falls_at(hours + 24.0))
        } else {
            0.0
        };
        // The sun is the same everywhere.
        let clock = (now % DAY) as f32 / HOUR as f32;
        let warmer = ((clock - WARMEST_AT) / 24.0 * TAU).cos();
        let temperature = of(|it| it.mean) + of(|it| it.swing) * warmer;
        let (snowfall, rain) = if of(|it| it.mean) < SNOWS_BELOW {
            (falls, 0.0)
        } else {
            (0.0, falls)
        };
        // Where much falls, there is a low with more wind.
        let wind = of(|it| it.wind) + WINDIER * falls;
        let drifts = 1.0 + DRIFTS * (wind - DRIFTS_ABOVE).max(0.0);
        let through = |seen: f32, falls: f32| if falls > 0.0 { seen / falls } else { CLEAR };
        let fog = its.fog.map_or(CLEAR, |seen| {
            let part = (hours - FOG_LIES[0]) / (FOG_LIES[1] - FOG_LIES[0]);
            let thick = (part.clamp(0.0, 1.0) * PI).sin();
            seen / thick.max(seen / CLEAR)
        });
        let visibility = (through(SEEN_THROUGH_SNOW, snowfall) / drifts)
            .min(through(SEEN_THROUGH_RAIN, rain))
            .min(fog)
            .clamp(SEEN_AT_LEAST, CLEAR);
        Weather {
            temperature,
            wind,
            clouds: if falls > 0.0 { 1.0 } else { of(|it| it.clouds) },
            snowfall,
            rain,
            snow: blend(its.snow, self.day(day + 1).snow, hours / 24.0),
            visibility,
        }
    }

    /// How far anyone sees here now.
    pub(crate) fn sight(&self, at: Point, now: u64) -> Sight {
        Sight {
            dark: self.is_dark(now),
            visibility: self.weather(at, now).visibility,
        }
    }

    fn is_dark(&self, now: u64) -> bool {
        let day = self.day(now / DAY);
        !(day.dawn..day.dusk).contains(&(now % DAY))
    }

    /// The state of the ice on this day.
    fn ice(&self, now: u64) -> Frozen {
        Frozen::of(self.day(now / DAY).waters.map(|water| water.ice))
    }

    /// In how many days this water has so much ice if it stays as cold as in these days, if it ever does.
    fn days_until(&self, water: Water, ice: f32, now: u64) -> Option<u64> {
        const DAYS: u64 = 3;
        let today = now / DAY;
        let first = (today + 1).saturating_sub(DAYS);
        let cold: f32 = (first..=today).map(|it| -self.day(it).mean).sum();
        let cold = cold / (today - first + 1) as f32;
        let lacks = self.day(today).waters[water as usize].lacks(ice, water);
        (cold > 0.0 && lacks.is_finite()).then(|| (lacks / cold).ceil().max(0.0) as u64)
    }

    /// What Headquarters thinks now that the weather will be like then.
    fn expects(&self, at: Point, now: u64, then: u64) -> Weather {
        let its = self.day(now / DAY);
        let late = (its.late_by * HOUR as f32) as i64;
        let expected = self.weather_if(at, then.saturating_add_signed(-late), !its.misses_snow);
        Weather {
            temperature: expected.temperature + its.off_by,
            ..expected
        }
    }

    /// What Headquarters thinks of the hours from now on.
    fn forecast(&self, at: Point, now: u64, hours: u64) -> Forecast {
        const EACH: u64 = HOUR / 2;
        let times: Vec<(u64, Weather)> = (0..=hours * HOUR / EACH)
            .map(|step| now + step * EACH)
            .map(|then| (then, self.expects(at, now, then)))
            .collect();
        let felt = times.iter().map(|(_, it)| it.temperature);
        let first = |is: fn(&Weather) -> bool| times.iter().position(|(_, it)| is(it));
        let storm = first(Weather::is_a_storm).map(|begins| {
            let on = times[begins..].iter().take_while(|(_, it)| it.is_a_storm());
            let (ends, _) = on.last().expect("it has begun");
            (times[begins].0, ends + EACH)
        });
        Forecast {
            lowest: felt.clone().fold(f32::INFINITY, f32::min),
            highest: felt.fold(f32::NEG_INFINITY, f32::max),
            falls_at: first(|it| it.snowfall + it.rain > 0.0).map(|it| times[it].0),
            storm,
            fog: first(Weather::is_foggy).is_some(),
        }
    }
}

impl fmt::Debug for Winter {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Winter({:?})", self.seed)
    }
}

impl Forecast {
    /// Whether a storm is expected for so much of this day's light that nobody plans an attack.
    pub(crate) fn spoils_the_day(&self, land: Land, midnight: u64) -> bool {
        const SPOILS: u64 = 3 * HOUR;
        let [dawn, _, _, dusk] = land.daylight(midnight);
        self.storm.is_some_and(|(begins, ends)| {
            let light = ends
                .min(midnight + dusk)
                .saturating_sub(begins.max(midnight + dawn));
            light >= SPOILS
        })
    }
}

impl Weather {
    /// Whether nobody can attack or drive in it.
    pub fn is_a_storm(&self) -> bool {
        self.snowfall > 0.0 && self.wind >= STORM_WIND && self.visibility <= SEEN_IN_A_STORM
    }

    /// Whether the air itself hides whoever is a kilometre away, though nothing falls.
    pub fn is_foggy(&self) -> bool {
        self.snowfall + self.rain == 0.0 && self.visibility < 1_000.0
    }

    /// How cold it is to someone's skin, in °C.
    pub fn feels_like(&self) -> f32 {
        const COLDER_IN_THE_WIND: f32 = 0.7;
        self.temperature - COLDER_IN_THE_WIND * self.wind
    }

    /// How much of the usual pace is left. The snow hinders everyone away from the roads, and least of all
    /// those on skis, who need some of it.
    pub(crate) fn pace(&self, mover: Mover, ground: Ground) -> f32 {
        let is_cleared = matches!(ground, Ground::Road | Ground::Village);
        let snow = self.snow;
        let going = match mover {
            Mover::Skis => blend(0.65, 1.0, (snow / 10.0).min(1.0)),
            _ if is_cleared => 1.0,
            Mover::Foot => (1.3 - snow / 100.0).max(0.5),
            Mover::Tanks => (1.15 - snow / 200.0).max(0.6),
            Mover::Trucks | Mover::SovietTrucks => (1.5 - snow / 60.0).max(0.3),
            Mover::Sleds | Mover::SovietSleds => (1.1 - snow / 200.0).max(0.75),
        };
        let storm = if self.is_a_storm() {
            PACE_IN_A_STORM
        } else {
            1.0
        };
        going * storm
    }

    /// How much more men burn and wear out to keep warm than at -10 °C.
    pub(crate) fn needs_warmth(&self) -> f32 {
        ((5.0 - self.temperature) / 15.0).clamp(0.0, 2.5)
    }

    /// The part of the Soviets who lose fingers, toes or more to the frost in a day. Not every unit of
    /// theirs has winter clothes.
    pub(crate) fn frostbites(&self) -> f32 {
        const FROM: f32 = -15.0;
        const TEN_DEGREES_BELOW: f32 = 0.0006;
        let below = (FROM - self.feels_like()).max(0.0) / 10.0;
        TEN_DEGREES_BELOW * below * below
    }
}

impl Sight {
    pub const ON_A_CLEAR_DAY: Self = Self {
        dark: false,
        visibility: CLEAR,
    };

    /// How far one sees something that is seen from this far on a clear day.
    pub fn of(self, far: f32) -> f32 {
        let far = if self.dark { far * IN_THE_DARK } else { far };
        far.min(self.visibility)
    }
}

impl Land {
    /// The same Sector in the winter of the war with this seed.
    #[must_use]
    pub fn in_the_winter_of(self, seed: u64) -> Self {
        self.in_winter(Winter::of(seed))
    }

    /// What it is like here at this time, in steps from the first midnight.
    pub fn weather(self, at: Point, now: u64) -> Weather {
        self.winter().weather(at, now)
    }

    /// The weather that the whole Sector goes by.
    pub fn weather_here(self, now: u64) -> Weather {
        self.weather(self.middle(), now)
    }

    /// What Headquarters expects of so many hours from now on. It can be wrong.
    pub fn forecast(self, now: u64, hours: u64) -> Forecast {
        self.winter().forecast(self.middle(), now, hours)
    }

    /// What Headquarters expects now of the weather at this place then. It can be wrong.
    pub(crate) fn expects(self, at: Point, now: u64, then: u64) -> Weather {
        self.winter().expects(at, now, then)
    }

    /// Which waters bear whom.
    pub fn ice(self, now: u64) -> Frozen {
        self.winter().ice(now)
    }

    /// How thick the ice is, in centimetres.
    pub fn ice_on(self, water: Water, now: u64) -> f32 {
        self.winter().day(now / DAY).waters[water as usize].ice
    }

    /// In how many days there is so much of it if the cold of these days lasts.
    pub fn days_until_ice(self, water: Water, ice: f32, now: u64) -> Option<u64> {
        self.winter().days_until(water, ice, now)
    }

    /// Whether the last of the light is gone, and the first of it hasn't come back.
    pub fn is_dark(self, now: u64) -> bool {
        self.winter().is_dark(now)
    }

    /// When the light comes, the sun rises and sets, and the light goes on this day, in steps from its
    /// midnight.
    pub fn daylight(self, now: u64) -> [u64; 4] {
        let day = self.winter().day(now / DAY);
        [day.dawn, day.sunrise, day.sunset, day.dusk]
    }

    /// How far everyone here sees now.
    pub(crate) fn sight(self, now: u64) -> Sight {
        self.winter().sight(self.middle(), now)
    }

    /// Metres each second over the ground here in this weather, or nothing where they can't go.
    pub(crate) fn pace(self, at: Point, mover: Mover, now: u64) -> Option<f32> {
        let ground = self.ground.ground(at);
        let usual = ground.pace(mover)?;
        Some(usual * self.weather(at, now).pace(mover, ground))
    }

    /// The same for tanks that find their way where men do. Only the snow hinders them as it does tanks.
    pub(crate) fn pace_of_tanks(self, at: Point, now: u64) -> Option<f32> {
        let ground = self.ground.ground(at);
        let usual = ground.pace(Mover::Foot)?;
        Some(usual * self.weather(at, now).pace(Mover::Tanks, ground))
    }

    fn middle(self) -> Point {
        self.ground.headquarters.into()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::water::Ice;

    /// A time in the winter of this seed when a snowstorm blows here, and one before it when there is none.
    pub(crate) fn before_and_in_a_storm(seed: u64, at: Point) -> [u64; 2] {
        let land = Land::summa().in_the_winter_of(seed);
        let blows = |hour: u64| land.weather(at, hour * HOUR).is_a_storm();
        let mut hours = 1..DAYS as u64 * 24;
        let begins = hours.find(|hour| blows(*hour) && !blows(hour - 1));
        let begins = begins.expect("no two winters go by without one");
        [(begins - 1) * HOUR, begins * HOUR]
    }

    fn a_land() -> impl Strategy<Value = Land> {
        any::<u64>().prop_map(|seed| Land::on_the_first_day()[0].in_the_winter_of(seed))
    }

    /// At any time in two years.
    fn a_time() -> impl Strategy<Value = u64> {
        0..DAYS as u64 * DAY
    }

    fn a_place() -> impl Strategy<Value = Point> {
        (0..100_000_i32, 0..100_000_i32).prop_map(|(east, north)| Point {
            east: east as f32,
            north: north as f32,
        })
    }

    fn a_mover() -> impl Strategy<Value = Mover> {
        prop::sample::select(Mover::ALL.to_vec())
    }

    fn a_water() -> impl Strategy<Value = Water> {
        prop::sample::select(Water::ALL.to_vec())
    }

    /// Any weather in which the sky is dry.
    fn dry() -> impl Strategy<Value = Weather> {
        (-45.0..30.0_f32, 0.0..9.0_f32, 0.0..120.0_f32).prop_map(|(temperature, wind, snow)| {
            Weather {
                temperature,
                wind,
                clouds: 0.0,
                snowfall: 0.0,
                rain: 0.0,
                snow,
                visibility: CLEAR,
            }
        })
    }

    fn cold_days() -> impl Strategy<Value = Vec<f32>> {
        prop::collection::vec(-30.0..0.0_f32, 1..120)
    }

    fn after(days: &[f32], water: Water) -> Freezing {
        let none = Freezing::default();
        days.iter().fold(none, |ice, mean| ice.after(*mean, water))
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 128, ..Default::default() })]

        #[test]
        fn a_save_keeps_the_weather_of_its_war(
            land in a_land(), at in a_place(), now in a_time(), other: u64,
        ) {
            let saved = serde_json::to_string(&land).unwrap();
            let loaded: Land = serde_json::from_str(&saved).unwrap();
            prop_assert_eq!(loaded.weather(at, now), land.weather(at, now));
            prop_assert!(loaded == land);
            // All of its lines are in the same winter, and another war has another one.
            for line in land.lines() {
                prop_assert_eq!(line.weather(at, now), land.weather(at, now));
            }
            prop_assume!(Some(other) != land.winter().seed);
            prop_assert_ne!(land.in_the_winter_of(other).weather(at, now), land.weather(at, now));
        }

        /// Clouds, snow and fog come from the west.
        #[test]
        fn the_weather_moves_from_the_west_to_the_east(
            land in a_land(), at in a_place(), minutes in 1..120_u64, now in 3 * DAY..300 * DAY,
        ) {
            let seconds = minutes * 60;
            let further = Point { east: at.east + seconds as f32 * MOVES_AT, ..at };
            let (here, there) = (land.weather(at, now), land.weather(further, now + steps_in(1) * seconds));
            prop_assert!((here.clouds - there.clouds).abs() < 0.01);
            prop_assert!((here.snowfall - there.snowfall).abs() < 0.01);
            prop_assert!((here.wind - there.wind).abs() < 0.05);
            prop_assert!((here.snow - there.snow).abs() < 0.05);
        }

        #[test]
        fn every_hour_has_weather_that_can_be(land in a_land(), at in a_place(), now in a_time()) {
            let it = land.weather(at, now);
            prop_assert!((0.0..=1.0).contains(&it.clouds) && it.wind >= 0.0 && it.snow >= 0.0);
            prop_assert!(it.visibility > 0.0 && it.visibility <= CLEAR);
            prop_assert!(it.snowfall == 0.0 || it.rain == 0.0);
            // Nothing falls from a clear sky, and no fog lies in a storm.
            prop_assert!(it.snowfall + it.rain == 0.0 || it.clouds == 1.0);
            prop_assert!(!it.is_a_storm() || it.snowfall > 0.0 && !it.is_foggy());
            // It changes by and by.
            let soon = land.weather(at, now + HOUR / 60);
            prop_assert!((it.temperature - soon.temperature).abs() < 0.2);
            prop_assert!((it.snow - soon.snow).abs() < 0.5);
        }

        /// No day is colder or warmer than the month really was, whatever the seed.
        #[test]
        fn a_day_is_like_its_month(land in a_land(), day in 0..DAYS) {
            let its = land.winter().days[day];
            let near = [Month::at(day.saturating_sub(15)), Month::at(day), Month::at(day + 15)];
            let coldest = near.iter().map(|it| it.coldest).fold(f32::INFINITY, f32::min);
            let warmest = near.iter().map(|it| it.warmest).fold(f32::NEG_INFINITY, f32::max);
            prop_assert!((coldest..=warmest).contains(&its.mean));
            prop_assert!((0.0..=FALLS_AT_MOST).contains(&its.falls));
        }

        /// The more snow falls, the less one sees and the deeper it lies, and a storm stays one.
        #[test]
        fn more_snow_hides_more(
            land in a_land(), day in 0..120_usize, more in 1.1..4.0_f32, now in 0..2 * DAY,
        ) {
            let winter = land.winter();
            let snows = |times: f32| {
                let mut days = winter.days.clone();
                days[day].falls *= times;
                // Fog could hide even more.
                days.iter_mut().for_each(|it| it.fog = None);
                let days = days.into_iter();
                Winter::from_days(None, days, FIRST_SNOW)
            };
            let at = Point { east: 0.0, north: 0.0 };
            let now = day as u64 * DAY + now;
            let (less, more) = (snows(1.0).weather(at, now), snows(more).weather(at, now));
            prop_assert!(more.visibility <= less.visibility);
            prop_assert!(more.snow >= less.snow);
            prop_assert!(!less.is_a_storm() || more.is_a_storm());
            let shows = SEEN_AT_LEAST < less.visibility && less.visibility < CLEAR;
            let snows_more = more.snowfall > less.snowfall && shows;
            prop_assert!(!snows_more || more.visibility < less.visibility);
        }

        #[test]
        fn nobody_sees_further_in_the_dark_or_through_the_weather(
            far in 1.0..2_000.0_f32, visibility in 20.0..3_000.0_f32, less in 0.1..1.0_f32,
        ) {
            let see = |dark, visibility| Sight { dark, visibility }.of(far);
            for dark in [false, true] {
                prop_assert!(see(dark, visibility) <= far.min(visibility));
                prop_assert!(see(dark, visibility * less) <= see(dark, visibility));
            }
            prop_assert!(see(true, visibility) <= see(false, visibility));
            prop_assert_eq!(see(false, CLEAR), far);
            prop_assert!(see(true, CLEAR) < far);
        }

        #[test]
        fn cold_makes_ice_and_warmth_takes_it(
            days in cold_days(), colder in 0.1..10.0_f32, warm in 0.1..15.0_f32, water in a_water(),
        ) {
            let ice = after(&days, water);
            prop_assert!(ice.after(-colder, water).ice >= ice.ice);
            prop_assert!(ice.after(warm, water).ice <= ice.ice);
            prop_assert!(ice.ice == 0.0 || ice.after(warm, water).ice < ice.ice);
            let harder: Vec<f32> = days.iter().map(|it| it - colder).collect();
            prop_assert!(after(&harder, water).ice >= ice.ice);
            // The ice grows back as if it had never been thicker.
            let melted = ice.after(warm, water);
            prop_assume!(melted.ice > 0.0);
            prop_assert!(melted.after(-colder, water).ice > melted.ice);
            prop_assert!(melted.lacks(melted.ice, water).abs() < 0.5);
        }

        /// The current keeps the Vuoksi open for longer than a lake, and the Gulf of Finland freezes last.
        #[test]
        fn the_sea_freezes_after_the_vuoksi_and_the_lakes(days in cold_days()) {
            let [lake, vuoksi, sea, ocean] = Water::ALL.map(|water| after(&days, water).ice);
            prop_assert!(lake >= vuoksi && vuoksi >= sea && sea >= ocean);
            // The Gulf Stream keeps the Arctic Ocean open.
            prop_assert!(ocean == 0.0);
        }

        #[test]
        fn the_ice_bears_whom_it_is_thick_enough_for(
            land in a_land(), now in 0..365 * DAY, water in a_water(),
        ) {
            let (bears, thick) = (land.ice(now).bears(water), land.ice_on(water, now));
            prop_assert!(thick >= bears.from_centimetres());
            let next = [Ice::Men, Ice::Tanks].into_iter().find(|it| *it > bears);
            if let Some(next) = next {
                prop_assert!(thick < next.from_centimetres());
                // It is there after as many days as were promised if it stays as cold, and not before.
                if let Some(days) = land.days_until_ice(water, next.from_centimetres(), now) {
                    let today = now / DAY;
                    let first = (today + 1).saturating_sub(3);
                    let last: Vec<f32> = (first..=today).map(|it| land.winter().day(it).mean).collect();
                    let mean = last.iter().sum::<f32>() / last.len() as f32;
                    let in_days = |days: u64| {
                        let its = land.winter().day(today).waters[water as usize];
                        (0..days).fold(its, |ice, _| ice.after(mean, water)).ice
                    };
                    prop_assume!(days < 2_000);
                    prop_assert!(in_days(days) >= next.from_centimetres() - 0.01);
                    prop_assert!(days == 0 || in_days(days - 1) < next.from_centimetres() + 0.01);
                }
            }
        }

        #[test]
        fn snow_slows_whoever_goes_off_the_roads_and_a_storm_slows_everyone(
            weather in dry(), deeper in 1.0..60.0_f32, mover in a_mover(),
        ) {
            let deep = Weather { snow: weather.snow + deeper, ..weather };
            let pace = |weather: &Weather, ground| weather.pace(mover, ground);
            for ground in [Ground::Open, Ground::Woods, Ground::Swamp, Ground::Ice] {
                if mover == Mover::Skis {
                    prop_assert!(pace(&deep, ground) >= pace(&weather, ground));
                } else {
                    prop_assert!(pace(&deep, ground) <= pace(&weather, ground));
                }
            }
            prop_assert!(mover == Mover::Skis || pace(&deep, Ground::Road) == pace(&weather, Ground::Road));
            let storm = Weather { snowfall: 2.0, wind: 2.0 * STORM_WIND, visibility: 50.0, ..weather };
            prop_assert!(storm.is_a_storm());
            for ground in [Ground::Open, Ground::Road] {
                prop_assert!(pace(&storm, ground) < pace(&weather, ground) && pace(&storm, ground) > 0.0);
            }
        }

        /// Sleds keep more of their pace than trucks, and the deeper the snow the more they gain on them.
        #[test]
        fn snow_hinders_sleds_less_than_trucks(
            weather in dry(), deeper in 1.0..60.0_f32,
            ground in prop::sample::select(vec![Ground::Open, Ground::Woods, Ground::Swamp, Ground::Ice]),
        ) {
            let deep = Weather { snow: weather.snow + deeper, ..weather };
            let gains = |it: &Weather| it.pace(Mover::Sleds, ground) / it.pace(Mover::Trucks, ground);
            prop_assert!(gains(&deep) >= gains(&weather) - 1e-4);
        }

        #[test]
        fn cold_and_wind_cost_warmth_and_men(
            weather in dry(), colder in 0.1..20.0_f32, windier in 0.1..10.0_f32,
        ) {
            let cold = Weather { temperature: weather.temperature - colder, ..weather };
            let windy = Weather { wind: weather.wind + windier, ..weather };
            prop_assert!(cold.needs_warmth() >= weather.needs_warmth());
            prop_assert!(cold.feels_like() < weather.feels_like());
            prop_assert!(windy.feels_like() < weather.feels_like());
            for worse in [cold, windy] {
                prop_assert!(worse.frostbites() >= weather.frostbites());
                prop_assert!(weather.frostbites() == 0.0 || worse.frostbites() > weather.frostbites());
                prop_assert!((0.0..1.0).contains(&worse.frostbites()));
            }
            // Nobody freezes while water doesn't.
            prop_assert!(weather.feels_like() < 0.0 || weather.frostbites() == 0.0);
        }

        /// The days get shorter until the solstice in December, and longer until the one in June.
        #[test]
        fn daylight_follows_the_sun(land in a_land(), day in 0..364_u64) {
            const DECEMBER: u64 = 22;
            const JUNE: u64 = 204;
            let light = |day: u64| {
                let [dawn, sunrise, sunset, dusk] = land.daylight(day * DAY);
                assert!(dawn <= sunrise && sunrise < sunset && sunset <= dusk && dusk <= DAY);
                [dusk - dawn, sunset - sunrise]
            };
            // Close to a solstice, a day is as long as the next one.
            prop_assume!([DECEMBER, JUNE, DECEMBER + 365].iter().all(|it| it.abs_diff(day) > 5));
            let gets_longer = (DECEMBER..JUNE).contains(&day);
            let (today, tomorrow) = (light(day), light(day + 1));
            prop_assert_eq!(tomorrow[1] > today[1], gets_longer);
            // In June the light of one day meets that of the next.
            prop_assert!(today[0] > DAY * 9 / 10 || (tomorrow[0] > today[0]) == gets_longer);
            let [dawn, .., dusk] = land.daylight(day * DAY);
            prop_assert!(!land.is_dark(day * DAY + dawn) && land.is_dark(day * DAY + dusk));
            prop_assert!(land.is_dark(day * DAY + dawn - 1) && !land.is_dark(day * DAY + dusk - 1));
        }

        /// Headquarters can be wrong about when a storm comes and can miss one, but it never makes one up.
        /// Fog on a dry day is forecast, and nobody takes snow for fog, even snow that the forecast misses.
        #[test]
        fn a_forecast_says_fog_only_where_some_lies(
            land in a_land(), day in 1..130_usize, seen in 50.0..900.0_f32,
        ) {
            let told = |fog: Option<f32>, falls: f32| {
                let mut days = land.winter().days.clone();
                days.iter_mut().for_each(|it| (it.fog, it.falls) = (None, it.falls * falls));
                days[day].fog = fog;
                let winter = Winter::from_days(None, days.into_iter(), FIRST_SNOW);
                let at = Point { east: 0.0, north: 0.0 };
                winter.forecast(at, day as u64 * DAY, 24).fog
            };
            prop_assert!(told(Some(seen), 0.0));
            prop_assert!(!told(None, 1.0));
        }

        #[test]
        fn a_storm_that_is_forecast_comes_within_a_few_hours(land in a_land(), day in 1..130_u64) {
            let told = land.forecast(day * DAY, 24);
            prop_assert!(told.lowest <= told.highest);
            // The next one that is expected, from this day on.
            let mut days = (day..DAYS as u64).map(|day| (day * DAY, land.forecast(day * DAY, 24)));
            let expected = days.find_map(|(now, told)| Some((now, told.storm?, told.falls_at)));
            prop_assume!(expected.is_some());
            let (now, (begins, ends), falls_at) = expected.unwrap();
            prop_assert!(begins < ends && begins >= now);
            prop_assert!(falls_at.is_some_and(|it| it <= begins));
            let mut near = (0..=8 * 60).map(|minute| (begins + minute * HOUR / 60).saturating_sub(4 * HOUR));
            prop_assert!(near.any(|then| land.weather_here(then).is_a_storm()));
        }

        #[test]
        fn a_day_is_spoilt_by_a_long_storm_while_it_is_light(
            land in a_land(), day in 0..100_u64, begins in 0..24 * 60_u64, lasts in 1..10 * 60_u64,
        ) {
            let midnight = day * DAY;
            let minute = HOUR / 60;
            let begins = midnight + begins * minute;
            let spoils = |storm| {
                let told = Forecast { lowest: 0.0, highest: 0.0, falls_at: None, storm, fog: false };
                told.spoils_the_day(land, midnight)
            };
            let storm = (begins, begins + lasts * minute);
            prop_assert!(!spoils(None));
            // A longer one is no better, and one in the dark does no harm.
            prop_assert!(!spoils(Some(storm)) || spoils(Some((storm.0, storm.1 + HOUR))));
            let light = (0..lasts).filter(|it| !land.is_dark(begins + it * minute));
            let light = light.filter(|it| begins + it * minute < midnight + DAY).count();
            prop_assert!(light > 0 || !spoils(Some(storm)));
            prop_assert!(light < 300 || spoils(Some(storm)));
        }
    }
}
