//! What makes one Sector different from another: its ground, who fights for it, and with what. The rules
//! are the same everywhere. Each Sector has a file of its own in `sectors/`.

use std::collections::HashMap;
use std::fmt;
use std::ops::Deref;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::front_line::FrontLine;
use crate::isthmus_war::Arrival;
use crate::tactics::Mastery;
use crate::weather::Winter;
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
    /// No other Sector and no other line has this name.
    #[serde(skip)]
    pub(crate) name: String,
    /// Who holds it, and which line of theirs this is.
    #[serde(skip)]
    pub(crate) division: String,
    #[serde(skip)]
    pub(crate) line: Line,
    #[serde(skip)]
    pub(crate) line_name: String,
    /// When the division arrives and where, if it isn't there from the first day.
    #[serde(skip)]
    pub(crate) arrives: Option<Arrival>,
}

/// Where a division can make a stand, from the border to the rear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Line {
    /// Before the main line, where a covering group begins. The first one is closest to the border.
    Ahead(usize),
    #[default]
    Main,
    Intermediate,
    Rear,
    /// Beyond Viipuri: on the way to Helsinki, and around it at last.
    Behind(usize),
}

/// What the lines beyond Viipuri are called.
const BEHIND: [&str; 4] = [
    "the line at Luumäki",
    "the line on the Kymi",
    "the line at Porvoo",
    "the line around Helsinki",
];

impl fmt::Display for Line {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            Self::Ahead(number) => return write!(to, "covering line {}", number + 1),
            Self::Main => "the main line",
            Self::Intermediate => "the intermediate line",
            Self::Rear => "the rear line",
            Self::Behind(number) => BEHIND[*number],
        })
    }
}

/// A real general, and what they lead.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Commander {
    pub name: String,
    pub leads: String,
    pub(crate) skill: Mastery,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Finns {
    /// Where each company starts, battalion by battalion.
    pub companies: Vec<Place>,
    /// The names of the regiments. Each has as many companies as the next one.
    pub regiments: Vec<String>,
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
    /// Columns of horse sleds.
    pub sleds: usize,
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
    /// Who commands them, from the closest to the highest, and where they want to get, one place after the
    /// other.
    #[serde(default)]
    pub above: Vec<Commander>,
    #[serde(default)]
    pub goals: Vec<Place>,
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
    /// Columns of horse sleds.
    pub sleds: usize,
}

impl Setting {
    /// The middle of each part of the line that the Finns hold here, from the west to the east.
    pub fn course(&self) -> &[Place] {
        &self.front.parts
    }

    /// How many companies the general commands. Those that cover the main line come after them.
    pub fn companies(&self) -> usize {
        self.finns.companies.len() - self.finns.covering.len()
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

/// A Sector's setting and the winter that it is in. Neither ever changes, and both are kept once however
/// many need them. A save only holds its name and the seed of the winter.
#[derive(Clone, Copy)]
pub struct Land {
    setting: &'static Setting,
    winter: &'static Winter,
}

/// Between its name and the seed of its winter in a save. No Sector has it in its name.
const IN_THE_WINTER_OF: char = '#';

static LANDS: LazyLock<Mutex<HashMap<String, Land>>> = LazyLock::new(Mutex::default);

impl Land {
    pub fn summa() -> Self {
        static SUMMA: LazyLock<Land> =
            LazyLock::new(|| Land::named("summa").expect("it comes with the game"));
        *SUMMA
    }

    /// The Sector with this name.
    pub fn named(name: &str) -> Result<Self, String> {
        let known = || {
            LANDS
                .lock()
                .expect("nobody panics with it")
                .get(name)
                .copied()
        };
        if let Some(land) = known() {
            return Ok(land);
        }
        let file = FILES.iter().find(|(its, _)| *its == name);
        let Some((_, file)) = file else {
            let mut lines = Self::whole_war().iter().flat_map(|land| land.lines());
            let division = lines.find(|land| land.name() == name);
            return division.ok_or_else(|| format!("there is no Sector named {name}"));
        };
        let mut setting: Setting = serde_json::from_str(file).expect("its file is in order");
        setting.ground.survey();
        setting.name = name.to_owned();
        setting.division = name.to_owned();
        setting.line_name = "Summa".to_owned();
        Ok(Self::of(setting))
    }

    /// The Sector with this setting, or the one that already has its name.
    pub(crate) fn of(setting: Setting) -> Self {
        let mut lands = LANDS.lock().expect("nobody panics with it");
        let name = setting.name.clone();
        let new = || Self {
            setting: Box::leak(Box::new(setting)),
            winter: Winter::usual(),
        };
        *lands.entry(name).or_insert_with(new)
    }

    /// What it stands for, for as long as the game runs.
    pub fn setting(self) -> &'static Setting {
        self.setting
    }

    pub(crate) fn winter(self) -> &'static Winter {
        self.winter
    }

    pub(crate) fn in_winter(self, winter: &'static Winter) -> Self {
        Self { winter, ..self }
    }

    pub fn name(self) -> &'static str {
        &self.setting.name
    }

    /// Who holds it, whichever of their lines this is.
    pub fn division(self) -> &'static str {
        &self.setting.division
    }

    /// Which of the division's lines this is.
    pub fn line(self) -> Line {
        self.setting.line
    }

    /// What that line is called, such as "Summa". Only the same line of another division is called the same.
    pub fn line_name(self) -> &'static str {
        &self.setting.line_name
    }
}

impl Deref for Land {
    type Target = Setting;

    fn deref(&self) -> &'static Setting {
        self.setting
    }
}

/// Only its name, because its ground alone would fill a book.
impl fmt::Debug for Land {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Land({})", self.name())
    }
}

/// Whether it is the same Sector, whatever winter it is in.
impl PartialEq for Land {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.setting, other.setting)
    }
}

impl Eq for Land {}

impl Serialize for Land {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self.winter.seed {
            Some(seed) => to.collect_str(&format_args!("{}{IN_THE_WINTER_OF}{seed}", self.name())),
            None => to.serialize_str(self.name()),
        }
    }
}

impl<'de> Deserialize<'de> for Land {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        let Some((name, seed)) = text.split_once(IN_THE_WINTER_OF) else {
            return Self::named(&text).map_err(de::Error::custom);
        };
        let seed = seed.parse().map_err(de::Error::custom)?;
        let land = Self::named(name).map_err(de::Error::custom)?;
        Ok(land.in_the_winter_of(seed))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Every Sector that comes with the game.
    fn all() -> Vec<Land> {
        let files = FILES.iter();
        let files = files.map(|(name, _)| Land::named(name).expect("it comes with the game"));
        files
            .chain(Land::whole_war().iter().flat_map(|land| land.lines()))
            .collect()
    }

    fn any_land() -> impl Strategy<Value = Land> {
        prop::sample::select(all())
    }

    proptest! {
        #[test]
        fn a_sector_is_the_same_under_its_name_and_after_a_save(land in any_land(), other in any_land()) {
            prop_assert!(Land::named(land.name()) == Ok(land));
            prop_assert_eq!(land == other, land.name() == other.name());
            let saved = serde_json::to_string(&land).unwrap();
            prop_assert!(serde_json::from_str::<Land>(&saved).unwrap() == land);
            // What is told of it is short.
            let told = format!("{land:?}");
            prop_assert!(told.contains(land.name()) && told.len() < 100);
        }

        #[test]
        fn nothing_else_is_a_sector(
            land in any_land(), more in "[A-Za-z0-9 ;,@]{1,9}", other in "[A-Z]?[a-z]{0,8}",
        ) {
            for wrong in [format!("{}{more}", land.name()), format!("{more}{}", land.name()), other] {
                prop_assume!(all().iter().all(|it| it.name() != wrong));
                prop_assert!(Land::named(&wrong).is_err());
                let saved = serde_json::to_string(&wrong).unwrap();
                prop_assert!(serde_json::from_str::<Land>(&saved).is_err());
            }
        }
    }

    #[test]
    fn every_town_has_a_name() {
        for land in all() {
            for town in &land.ground.towns {
                let mut names = land.ground.names.iter();
                assert!(names.any(|(name, at)| at == town && !name.is_empty()));
            }
        }
    }
}
