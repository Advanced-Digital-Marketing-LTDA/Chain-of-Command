//! What makes one Sector different from another: its ground, who fights for it, and with what. The rules
//! are the same everywhere. Each Sector has a file of its own in `sectors/`.

use std::collections::HashMap;
use std::ops::{Deref, RangeInclusive};
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::bearings::Bearings;
use crate::tactics::Mastery;
use crate::{Place, StrategicPoint, Terrain};

/// The Sectors that come with the game.
const FILES: [(&str, &str); 1] = [("summa", include_str!("../sectors/summa.json"))];

#[derive(Debug, Deserialize)]
pub struct Setting {
    pub ground: Terrain,
    /// Everything that both sides want.
    pub points: Vec<StrategicPoint>,
    pub(crate) front: FrontLine,
    pub(crate) finns: Finns,
    pub(crate) soviets: Soviets,
    /// Its name, and where its neighbours are.
    #[serde(skip)]
    text: String,
}

/// How the Soviet commander thinks of the front: in parts of the same width, from west to east.
#[derive(Debug, Deserialize)]
pub(crate) struct FrontLine {
    pub parts: usize,
    /// The middle of the first part, in metres east, and of all of them, in metres north.
    pub first_part: f32,
    pub line: f32,
    /// Between which parts they cross it on the way to a target this far in the west.
    pub crossings: Vec<Crossing>,
    /// Whatever is north of this is behind the main line of the Finns.
    pub main_line: f32,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Crossing {
    pub targets_west_of: i32,
    pub parts: (usize, usize),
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
    pub general_skill: Mastery,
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
    pub commander_skill: Mastery,
    pub leaders_skill: Mastery,
    /// How far north they appear, and where they gather before an attack, in metres.
    pub arrive_between: (f32, f32),
    pub gather_between: (f32, f32),
    pub guns: Place,
    pub shells_a_day: f32,
    /// Men on the map and their tanks, as those who send them their supplies count them.
    pub men_to_feed: usize,
    pub tanks_to_fuel: usize,
    pub trucks: usize,
}

impl FrontLine {
    /// The parts between which they cross the front on the way to a target here.
    pub fn crossings_to(&self, target: Place) -> RangeInclusive<usize> {
        let mut crossings = self.crossings.iter();
        let crossing = crossings.find(|it| target.east < it.targets_west_of);
        let (first, last) = crossing.expect("the front reaches to the east").parts;
        first..=last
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

    /// The Sector with this name. The name of one with neighbours also says who they are and where, as in
    /// `summa;summa@7000,0,0`.
    pub fn named(text: &str) -> Result<Self, String> {
        let known = LANDS
            .lock()
            .expect("nobody panics with it")
            .get(text)
            .copied();
        if let Some(land) = known {
            return Ok(land);
        }
        let mut parts = text.split(';');
        let name = parts.next().unwrap_or_default();
        let file = FILES.iter().find(|(its, _)| *its == name);
        let (_, file) = file.ok_or_else(|| format!("there is no Sector named {name}"))?;
        let neighbours: Result<Vec<_>, String> = parts.map(neighbour).collect();
        Ok(Self::surveyed(text, file, neighbours?))
    }

    fn surveyed(text: &str, file: &str, neighbours: Vec<(Bearings, Self)>) -> Self {
        let mut setting: Setting = serde_json::from_str(file).expect("its file is in order");
        setting.ground.survey(neighbours);
        setting.text = text.to_owned();
        let mut lands = LANDS.lock().expect("nobody panics with it");
        let new = || Self(Box::leak(Box::new(setting)));
        *lands.entry(text.to_owned()).or_insert_with(new)
    }

    /// The same Sector with these neighbours.
    pub(crate) fn beside(self, neighbours: &[(Bearings, Self)]) -> Self {
        let mut text = self.text.clone();
        for (bearings, land) in neighbours {
            let Bearings {
                east,
                north,
                turned,
            } = bearings;
            text += &format!(";{}@{east},{north},{turned}", land.name());
        }
        Self::named(&text).expect("both come with the game")
    }

    /// What it stands for, for as long as the game runs.
    pub fn setting(self) -> &'static Setting {
        self.0
    }

    pub fn name(self) -> &'static str {
        let name = self.0.text.split(';').next();
        name.expect("it has a name")
    }
}

fn neighbour(text: &str) -> Result<(Bearings, Land), String> {
    let wrong = || format!("{text} is no neighbour");
    let (name, bearings) = text.split_once('@').ok_or_else(wrong)?;
    let bearings: Result<Vec<i32>, _> = bearings.split(',').map(str::parse).collect();
    let [east, north, turned] = bearings.map_err(|_| wrong())?[..] else {
        return Err(wrong());
    };
    let bearings = Bearings {
        east,
        north,
        turned,
    };
    Ok((bearings, Land::named(name)?))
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
        to.serialize_str(&self.0.text)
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
