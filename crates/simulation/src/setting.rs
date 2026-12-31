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
    use proptest::prelude::*;

    use super::*;
    use crate::terrain::{KNOWS_BEYOND, Point};

    /// Every Sector that comes with the game.
    fn all() -> impl Iterator<Item = Land> {
        FILES
            .iter()
            .map(|(name, _)| Land::named(name).expect("it comes with the game"))
    }

    fn any_land() -> impl Strategy<Value = Land> {
        prop::sample::select(all().collect::<Vec<_>>())
    }

    fn neighbours() -> impl Strategy<Value = Vec<(Bearings, Land)>> {
        let bearings =
            (-20_000..20_000, -20_000..20_000, -360..360).prop_map(|(east, north, turned)| {
                Bearings {
                    east,
                    north,
                    turned,
                }
            });
        prop::collection::vec((bearings, any_land()), 0..3)
    }

    /// What stands for no Sector and its neighbours, because something is missing, too much or wrong.
    fn wrong() -> impl Strategy<Value = String> {
        let numbers = |many| prop::collection::vec("-?[1-9][0-9]{0,3}", many);
        let (few, many) = (numbers(0..3), numbers(4..6));
        let no_number =
            (numbers(3..4), 0..3_usize, "[a-z]{0,3}").prop_map(|(mut it, which, no)| {
                it[which] = no;
                it
            });
        let bearings = prop_oneof![few, many, no_number].prop_map(|it| it.join(","));
        let unknown = "[A-Z][a-z]{0,8}";
        prop_oneof![
            unknown,
            bearings.prop_map(|it| format!("summa;summa@{it}")),
            unknown.prop_map(|it| format!("summa;{it}@1,2,3")),
            "[a-z0-9,]{0,9}".prop_map(|it| format!("summa;{it}")),
        ]
    }

    proptest! {
        // Every new land is kept for good and takes a lot of memory, so there are only a few.
        #![proptest_config(ProptestConfig::with_cases(ProptestConfig::default().cases.div_ceil(64)))]

        #[test]
        fn the_same_sector_with_the_same_neighbours_is_the_same_land(
            land in any_land(), neighbours in neighbours(), others in neighbours(),
        ) {
            let [beside, others_beside] = [&neighbours, &others].map(|it| land.beside(it));
            prop_assert!(beside == land.beside(&neighbours));
            prop_assert_eq!(beside == others_beside, neighbours == others);
            prop_assert_eq!(beside == land, neighbours.is_empty());
            prop_assert_eq!(beside.name(), land.name());
            let saved = serde_json::to_string(&beside).unwrap();
            prop_assert!(serde_json::from_str::<Land>(&saved).unwrap() == beside);
        }

        #[test]
        fn a_sector_knows_the_ground_of_its_neighbours_as_far_as_it_may(
            land in any_land(), theirs in any::<prop::sample::Index>(), asides in prop::array::uniform4(-20..20_i32),
            places in prop::collection::vec((0..4_usize, 0..=100_i32, prop_oneof![
                Just(0), Just(KNOWS_BEYOND - 1), Just(KNOWS_BEYOND), 0..KNOWS_BEYOND, 0..2 * KNOWS_BEYOND,
            ]), 1..200),
        ) {
            let (width, depth) = (Terrain::WIDTH, Terrain::DEPTH);
            let neighbour = *theirs.get(&all().collect::<Vec<_>>());
            // One on each side, shifted along the edge.
            let [right, left, above, below] = asides.map(|it| it * 100);
            let corners = [(width, right), (-width, left), (above, depth), (below, -depth)];
            let bearings = corners.map(|(east, north)| Bearings { east, north, turned: 0 });
            let beside = land.beside(&bearings.map(|it| (it, neighbour)));
            for (side, along, beyond) in places {
                let [across, up] = [width, depth].map(|long| ((long - 1) * along / 100) as f32);
                let far = beyond as f32;
                let at = [
                    Point { east: width as f32 + far, north: up },
                    Point { east: -1.0 - far, north: up },
                    Point { east: across, north: depth as f32 + far },
                    Point { east: across, north: -1.0 - far },
                ][side];
                let nearest = beside.ground.within(at);
                prop_assert_eq!(nearest.distance(at), (beyond - KNOWS_BEYOND + 1).max(0) as f32);
                // Without a neighbour, nothing is known there.
                prop_assert_eq!(land.ground.within(at), Terrain::inside(at));
                let there = bearings[side].there(at);
                if nearest == at && Terrain::inside(there) == there {
                    prop_assert_eq!(beside.ground.ground(at), neighbour.ground.ground(there));
                }
                // Its own ground stays what it was.
                let inside = Terrain::inside(at);
                prop_assert_eq!(beside.ground.lies_here(inside), land.ground.lies_here(inside));
            }
        }
    }

    proptest! {
        #[test]
        fn nothing_else_is_a_sector(wrong in wrong()) {
            prop_assert!(Land::named(&wrong).is_err());
            let saved = serde_json::to_string(&wrong).unwrap();
            prop_assert!(serde_json::from_str::<Land>(&saved).is_err());
        }

        #[test]
        fn they_cross_where_the_target_is(
            crossings in prop::collection::btree_map(0..7_000_i32, (0..5_usize, 0..5_usize), 1..5),
            target in 0..7_000_i32, is_at_a_limit in prop::option::of(any::<prop::sample::Index>()), further in 0..7_000_i32, north in 0..6_000_i32,
        ) {
            let limits: Vec<i32> = crossings.keys().copied().collect();
            let target = is_at_a_limit.map_or(target, |it| *it.get(&limits));
            let (last, _) = crossings.last_key_value().expect("there is one");
            let [target, further] = [target, target + further].map(|it| it.min(last - 1));
            let crossing = |(west_of, parts): (&i32, &(usize, usize))| Crossing {
                targets_west_of: *west_of,
                parts: (parts.0, parts.0 + parts.1),
            };
            let front = FrontLine {
                parts: 10, first_part: 0.0, line: 0.0, crossings: crossings.iter().map(crossing).collect(), main_line: 0.0,
            };
            let crosses = |east| front.crossings_to(Place { east, north });
            // The nearest limit to the east of the target counts.
            let (first, more) = crossings[crossings.keys().filter(|it| **it > target).min().expect("the last one")];
            prop_assert_eq!(crosses(target), first..=first + more);
            // The same goes for whoever is as far as that limit.
            let is_between = crossings.keys().any(|it| (target + 1..=further).contains(it));
            prop_assert!(is_between || crosses(further) == crosses(target));
        }

        #[test]
        fn every_target_of_every_sector_can_be_reached(
            land in any_land(), east in 0..Terrain::WIDTH, north in 0..Terrain::DEPTH,
        ) {
            let crossings = land.front.crossings_to(Place { east, north });
            prop_assert!(!crossings.is_empty() && *crossings.end() < land.front.parts);
        }
    }

    #[test]
    fn every_town_has_a_name() {
        for land in all() {
            assert!(!land.ground.towns.is_empty());
            for town in &land.ground.towns {
                let mut names = land.ground.names.iter();
                assert!(names.any(|(name, at)| at == town && !name.is_empty()));
            }
        }
    }
}
