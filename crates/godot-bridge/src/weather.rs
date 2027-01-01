//! The weather, what Headquarters expects of it, and the ice, for GDScript.

use godot::prelude::*;
use simulation::{Ice, War, Water};

use crate::WarSession;
use crate::causes::{bears, on_the};

/// What Headquarters is told ahead, in hours.
const AHEAD: u64 = 24;

fn hours(steps: u64) -> f32 {
    steps as f32 / (u64::from(War::STEPS_PER_SECOND) * 60 * 60) as f32
}

#[godot_api(secondary)]
impl WarSession {
    /// The weather where the player's division is: `temperature` in °C, `wind` in metres a second, `clouds`
    /// from 0 to 1, `snowfall` and `rain` in millimetres an hour, `snow` on the ground in centimetres,
    /// `visibility` in metres, and whether it `is_a_storm` or `is_foggy`.
    #[func]
    fn weather(&self) -> VarDictionary {
        let sector = self.session.sector();
        let weather = sector.land().weather_here(sector.steps());
        vdict! {
            "temperature" => weather.temperature,
            "wind" => weather.wind,
            "clouds" => weather.clouds,
            "snowfall" => weather.snowfall,
            "rain" => weather.rain,
            "snow" => weather.snow,
            "visibility" => weather.visibility,
            "is_a_storm" => weather.is_a_storm(),
            "is_foggy" => weather.is_foggy(),
        }
    }

    /// When the first light comes today, the sun rises and sets, and the last light goes, in hours.
    #[func]
    fn daylight(&self) -> PackedFloat32Array {
        let sector = self.session.sector();
        let light = sector.land().daylight(sector.steps());
        light.map(hours).into_iter().collect()
    }

    /// What Headquarters expects of the next day: `lowest` and `highest` temperature, and if it does, when
    /// something `falls_at`, when a storm is `storm_from` and `storm_until`, and whether there is `fog`.
    #[func]
    fn forecast(&self) -> VarDictionary {
        let sector = self.session.sector();
        let expected = sector.land().forecast(sector.steps(), AHEAD);
        let mut told = vdict! {
            "lowest" => expected.lowest,
            "highest" => expected.highest,
            "fog" => expected.fog,
        };
        if let Some(at) = expected.falls_at {
            told.set("falls_at", sector.unix_time_at(at));
        }
        if let Some((from, until)) = expected.storm {
            told.set("storm_from", sector.unix_time_at(from));
            told.set("storm_until", sector.unix_time_at(until));
        }
        told
    }

    /// The lakes, the Vuoksi and the sea: what each is called, how many `centimetres` of ice it has, whom
    /// that `bears`, from 0 for nobody to 2 for tanks, and in `days` it bears more, if the cold lasts.
    #[func]
    fn ice(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let (land, now) = (sector.land(), sector.steps());
        let waters = Water::ALL.into_iter().map(|water| {
            let ice = land.ice(now).bears(water);
            let mut told = vdict! {
                "name" => on_the(water),
                "centimetres" => land.ice_on(water, now),
                "bears" => ice as i32,
                "in_words" => bears(ice),
            };
            let next = match ice {
                Ice::None => Some(Ice::Men),
                Ice::Men => Some(Ice::Tanks),
                Ice::Tanks => None,
            };
            let days =
                next.and_then(|next| land.days_until_ice(water, next.from_centimetres(), now));
            if let Some(days) = days {
                told.set("days", i32::try_from(days).expect("no winter is that long"));
            }
            told
        });
        waters.collect()
    }
}
