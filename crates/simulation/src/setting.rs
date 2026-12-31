//! What makes one Sector different from another: its ground, who fights for it, and with what. The rules
//! are the same everywhere. Each Sector has a file of its own in `sectors/`.

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::front_line::FrontLine;
use crate::tactics::Mastery;
use crate::{Place, StrategicPoint, Terrain};

/// The Sectors that come with the game.
const FILES: [(&str, &str); 1] = [("summa", include_str!("../sectors/summa.json"))];

#[derive(Debug, Deserialize)]
pub struct Setting {
    /// Midnight at the start of its first day, in seconds from 1970.
    pub first_midnight: i64,
    /// Whether it is won or lost by itself. The Sectors of a whole front are not.
    pub(crate) can_be_won: bool,
    pub ground: Terrain,
    /// Everything that both sides want.
    pub points: Vec<StrategicPoint>,
    pub(crate) front: FrontLine,
    pub(crate) finns: Finns,
    pub(crate) soviets: Soviets,
    #[serde(skip)]
    pub(crate) name: String,
}

/// A real general, and what they lead.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Commander {
    pub name: String,
    pub leads: String,
    pub(crate) skill: Mastery,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Finns {
    /// Where each company starts, battalion by battalion.
    pub companies: Vec<Place>,
    /// Where a company stands each morning, from the most to the least important place.
    pub posts: Vec<Place>,
    /// So many of the first posts are behind the line, and so many are never left to help others.
    pub posts_behind_the_line: usize,
    pub posts_never_left: usize,
    /// The platoon that a Platoon Leader begins with, by its company and its number there.
    pub player: (usize, usize),
    /// Trenches of the support line, where a platoon goes that has lost its own.
    pub behind: Vec<Place>,
    pub general: Commander,
    /// Who commands the general, from the closest to the highest.
    #[serde(default)]
    pub above: Vec<Commander>,
    /// The last companies cover the ground before the main line. These are the places where each of them
    /// makes a stand, one after the other. The last one is behind the main line.
    #[serde(default)]
    pub covering: Vec<Vec<Place>>,
    #[serde(default)]
    pub covering_group: Option<String>,
    pub leaders_skill: Mastery,
    /// Shells that arrive each midnight if they hold as much as on the first day.
    pub shells_a_day: usize,
    pub trucks: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Soviets {
    /// Everyone, with those who guard their major points.
    pub men: usize,
    /// They attack in echelons, because the ground in front of the line holds no more than this many. The
    /// others wait behind the map until there is room.
    pub first_echelon: usize,
    /// With fewer men than this, they can neither attack nor defend, and give up.
    pub gives_up_below: usize,
    pub groups_at_each_major_point: usize,
    pub tanks: usize,
    pub more_tanks_the_first_night: f32,
    /// Those that arrive each midnight, if they hold all of their supply points.
    pub tanks_a_night: f32,
    /// Nobody, where there are no Soviets.
    pub commander: Option<Commander>,
    /// The generals under them.
    #[serde(default)]
    pub divisions: Vec<Commander>,
    pub leaders_skill: Mastery,
    /// Where they come from, and where those go back to who have had enough.
    pub bases: Vec<Place>,
    pub guns: Place,
    pub shells_a_day: f32,
    /// Men on the map and their tanks, as those who send them their supplies count them.
    pub men_to_feed: usize,
    pub tanks_to_fuel: usize,
    pub trucks: usize,
}

impl Soviets {
    /// Where nobody attacks yet.
    pub fn nobody() -> Self {
        Self {
            men: 0,
            first_echelon: 0,
            gives_up_below: 0,
            groups_at_each_major_point: 0,
            tanks: 0,
            more_tanks_the_first_night: 0.0,
            tanks_a_night: 0.0,
            commander: None,
            divisions: Vec::new(),
            leaders_skill: Mastery::default(),
            bases: Vec::new(),
            guns: Place::default(),
            shells_a_day: 0.0,
            men_to_feed: 0,
            tanks_to_fuel: 0,
            trucks: 0,
        }
    }
}

impl Setting {
    /// Who leads the Finns here.
    pub fn general(&self) -> &Commander {
        &self.finns.general
    }

    /// Who commands the general, from the closest to the highest.
    pub fn above(&self) -> &[Commander] {
        &self.finns.above
    }

    /// The Soviet generals here, the highest first.
    pub fn soviet_generals(&self) -> impl Iterator<Item = &Commander> {
        let soviets = &self.soviets;
        soviets.commander.iter().chain(&soviets.divisions)
    }

    /// The group that covers the ground before the main line, if there is one.
    pub fn covering_group(&self) -> Option<&str> {
        self.finns.covering_group.as_deref()
    }
}

impl Commander {
    /// In percent.
    pub fn skill(&self) -> u32 {
        self.skill.percent()
    }
}

/// A Sector's setting, which never changes and is kept once however many need it. A save only holds its
/// name.
#[derive(Clone, Copy, Debug)]
pub struct Land(&'static Setting);

static LANDS: LazyLock<Mutex<HashMap<String, Land>>> = LazyLock::new(Mutex::default);

impl Land {
    pub fn summa() -> Self {
        static SUMMA: LazyLock<Land> =
            LazyLock::new(|| Land::named("summa").expect("it comes with the game"));
        *SUMMA
    }

    /// The Sector with this name.
    pub fn named(name: &str) -> Result<Self, String> {
        let known = || LANDS.lock().expect("nobody panics with it").get(name).copied();
        if let Some(land) = known() {
            return Ok(land);
        }
        let file = FILES.iter().find(|(its, _)| *its == name);
        let Some((_, file)) = file else {
            let mut divisions = Self::isthmus().iter();
            let division = divisions.find(|land| land.name() == name).copied();
            return division.ok_or_else(|| format!("there is no Sector named {name}"));
        };
        let mut setting: Setting = serde_json::from_str(file).expect("its file is in order");
        setting.ground.survey();
        setting.name = name.to_owned();
        Ok(Self::of(setting))
    }

    /// The Sector with this setting, or the one that already has its name.
    pub(crate) fn of(setting: Setting) -> Self {
        let mut lands = LANDS.lock().expect("nobody panics with it");
        let name = setting.name.clone();
        let new = || Self(Box::leak(Box::new(setting)));
        *lands.entry(name).or_insert_with(new)
    }

    /// What it stands for, for as long as the game runs.
    pub fn setting(self) -> &'static Setting {
        self.0
    }

    pub fn name(self) -> &'static str {
        &self.0.name
    }
}

impl Deref for Land {
    type Target = Setting;

    fn deref(&self) -> &'static Setting {
        self.0
    }
}

impl PartialEq for Land {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Serialize for Land {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Land {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        Self::named(&text).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Point;

    fn beside(east: i32, north: i32, turned: i32) -> Bearings {
        Bearings {
            east,
            north,
            turned,
        }
    }

    #[test]
    fn the_same_sector_with_the_same_neighbours_is_the_same_land() {
        let neighbours = [
            (beside(7_000, 0, 0), Land::summa()),
            (beside(-6_000, 6_000, 90), Land::summa()),
        ];
        let land = Land::summa().beside(&neighbours);
        assert!(land == Land::summa().beside(&neighbours) && land != Land::summa());
        let saved = serde_json::to_string(&land).unwrap();
        assert!(serde_json::from_str::<Land>(&saved).unwrap() == land);
        for wrong in [
            "\"Atlantis\"",
            "\"summa;summa\"",
            "\"summa;summa@1,2\"",
            "\"summa;summa@1,2,x\"",
        ] {
            assert!(serde_json::from_str::<Land>(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_sector_knows_the_ground_of_its_neighbour_up_to_two_kilometres_deep() {
        let land = Land::summa().beside(&[(beside(7_000, 0, 0), Land::summa())]);
        let at = |east: f32| Point {
            east,
            north: 2_600.0,
        };
        for east in [50.0, 700.0, 1_900.0] {
            let there = land.ground.ground(at(7_000.0 + east));
            assert_eq!(there, Land::summa().ground.ground(at(east)));
        }
        assert_eq!(land.ground.within(at(8_900.0)), at(8_900.0));
        assert!(land.ground.within(at(9_200.0)).east < 9_100.0);
        assert!(Land::summa().ground.within(at(7_100.0)).east < 7_000.0);
    }

    #[test]
    fn the_towns_of_summa_are_the_village_and_the_junction() {
        let ground = &Land::summa().ground;
        for (town, wanted) in ground.towns.iter().zip(["Summa", "Lähde"]) {
            let name = ground.names.iter().find(|(_, place)| place == town);
            assert_eq!(name.expect("it has a name").0, wanted);
        }
    }
}
