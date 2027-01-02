//! What is known of the enemy. Aircraft, Patrols and companies all find enemies in the same way, and what they have
//! found adds up to battalions, regiments and divisions. Nobody learns more from it than what was told.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::calendar::Roll;
use crate::dispatches::{Claim, Report};
use crate::sector::{FROM_CLOSE_BY, ON_THE_MAP_FOR, miscounts_by, the_newest_of};
use crate::terrain::Point;
use crate::unit::PLATOONS;
use crate::{Place, Sector, Sighting, Unit};

/// Riflemen of a Soviet battalion, regiment and division with full rolls.
const BATTALION: usize = 778;
/// A battalion has three companies of riflemen and one with machine guns.
const COMPANY: usize = BATTALION / 4;
const REGIMENT: usize = 3 * BATTALION;
const DIVISION: usize = 3 * REGIMENT;
/// A tank counts as much as so many men: a company has nearly 20.
const A_TANK: usize = 10;
/// Whoever is known is somewhere within the circle around a sign, and this far from its edge at least.
const AROUND: i32 = 250;
/// A company that still fights so close to the same place knows nothing new about whom it fights.
const SAME_FIGHT: f32 = 2_000.0;

/// Who has found enemies. Companies go by their number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Finder {
    Aircraft,
    Patrol(usize),
    Company(usize),
}

/// Enemies, as a division has been told of them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Discovery {
    pub seen: Sighting,
    pub by: Finder,
    /// The number of their division on the front.
    pub division: usize,
    /// When its Headquarters heard of it.
    pub told_at: u64,
    /// How far off the number of men can be, in percent, if nobody made a mistake or lied.
    pub off_by: u32,
}

/// Which Soviets someone has found out about, and whom they are under.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Enemy {
    pub division: String,
    /// Some divisions are straight under their army.
    pub corps: Option<String>,
    pub army: Option<String>,
}

/// The name of whoever is at a place, and when that was found out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Named {
    pub who: Enemy,
    pub at: Place,
    pub told_at: u64,
}

/// How large a unit is, as far as anyone can tell from the men who were seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Size {
    /// Or fewer.
    Platoon,
    Company,
    Battalion,
    Regiment,
    Division,
    Corps,
    Army,
}

impl Size {
    /// Those that men who were seen can add up to, the largest first.
    const COUNTED: [Self; 4] = [
        Self::Division,
        Self::Regiment,
        Self::Battalion,
        Self::Company,
    ];

    /// Its men with full rolls.
    fn men(self) -> usize {
        match self {
            Self::Platoon => 0,
            Self::Company => COMPANY,
            Self::Battalion => BATTALION,
            Self::Regiment => REGIMENT,
            Self::Division | Self::Corps | Self::Army => DIVISION,
        }
    }

    /// Fewer men than this could be a smaller unit as well.
    pub(crate) fn at_least(self) -> usize {
        self.men().div_ceil(2)
    }

    /// Its men are no further than this from one of them, in metres.
    pub(crate) fn spreads(self) -> f32 {
        match self {
            Self::Platoon => 0.0,
            Self::Company => 400.0,
            Self::Battalion => 750.0,
            Self::Regiment => 2_000.0,
            Self::Division | Self::Corps | Self::Army => 5_000.0,
        }
    }
}

/// Enemies who belong together, as far as anyone knows: the sign of a unit on a map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnemyUnit {
    pub size: Size,
    /// All of them were seen within so many metres of here.
    pub at: Place,
    pub reach: i32,
    pub men: usize,
    pub tanks: usize,
    /// When the last of them were seen.
    pub seen_at: u64,
    /// How far off the number of men can be, in percent.
    pub off_by: u32,
    /// Who found them, and the numbers of their divisions on the front.
    pub found_by: BTreeSet<(usize, Finder)>,
    /// Who they are or whom they are a part of, once that is known.
    pub who: Option<Enemy>,
    /// The divisions of a corps or an army that are known to be there.
    pub parts: BTreeSet<String>,
}

impl EnemyUnit {
    /// These together, around a place on a grid with so many metres from line to line.
    fn of(size: Size, all: &[Discovery], grid: i32) -> Self {
        let counts = |it: &Discovery| counts(it.seen) as f64;
        let parts = all.iter().map(|it| (it.seen.at, counts(it)));
        let at = middle(parts, grid);
        let men: usize = all.iter().map(|it| it.seen.men).sum();
        let off_by: usize = all
            .iter()
            .map(|it| it.off_by as usize * it.seen.men.max(1))
            .sum();
        Self {
            size,
            at,
            reach: reaches(at, all.iter().map(|it| (it.seen.at, 0))),
            men,
            tanks: all.iter().map(|it| it.seen.tanks).sum(),
            seen_at: all.iter().map(|it| it.seen.seen_at).max().unwrap_or(0),
            off_by: (off_by / all.iter().map(|it| it.seen.men.max(1)).sum::<usize>()) as u32,
            found_by: all.iter().map(|it| (it.division, it.by)).collect(),
            who: None,
            parts: BTreeSet::new(),
        }
    }

    /// The corps or army that these belong to, of which so much is known.
    pub(crate) fn together(size: Size, all: &[Self], grid: i32) -> Self {
        let parts = all.iter().map(|it| (it.at, it.men.max(1) as f64));
        let at = middle(parts, grid);
        let men: usize = all.iter().map(|it| it.men).sum();
        let off_by: usize = all.iter().map(|it| it.off_by as usize * it.men).sum();
        let divisions = all.iter().flat_map(|it| {
            let own = it.who.iter().map(|who| who.division.clone());
            own.filter(|_| it.parts.is_empty())
                .chain(it.parts.iter().cloned())
        });
        Self {
            size,
            at,
            reach: reaches(at, all.iter().map(|it| (it.at, it.reach))),
            men,
            tanks: all.iter().map(|it| it.tanks).sum(),
            seen_at: all.iter().map(|it| it.seen_at).max().unwrap_or(0),
            off_by: (off_by / men.max(1)) as u32,
            found_by: all.iter().flat_map(|it| it.found_by.clone()).collect(),
            who: all.iter().find_map(|it| it.who.clone()),
            parts: divisions.collect(),
        }
    }

    /// Whether this place is where they were seen.
    pub fn covers(&self, at: Place) -> bool {
        Point::from(self.at).distance(at.into()) <= self.reach as f32
    }

    /// What it is called, or the division that it is a part of.
    pub fn name(&self) -> Option<&str> {
        let who = self.who.as_ref()?;
        match self.size {
            Size::Army => who.army.as_deref(),
            Size::Corps => who.corps.as_deref(),
            _ => Some(&who.division),
        }
    }

    /// Whom that one is under, if it is known.
    pub fn under(&self) -> Option<&str> {
        let who = self.who.as_ref()?;
        match self.size {
            Size::Army => None,
            Size::Corps => who.army.as_deref(),
            _ => who.corps.as_deref().or(who.army.as_deref()),
        }
    }

    /// Each of them has the name that was found out closest to its middle. Only the strongest of several divisions
    /// can have the same one.
    pub(crate) fn are_named(all: &mut [Self], names: &[Named]) {
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|it| std::cmp::Reverse((all[*it].size, all[*it].men)));
        let mut taken: BTreeSet<&str> = BTreeSet::new();
        for index in order {
            let it = &mut all[index];
            let away = |name: &&Named| Point::from(it.at).distance(name.at.into());
            let is_free =
                |name: &&Named| it.size < Size::Division || !taken.contains(&*name.who.division);
            let near = names.iter().filter(|name| it.covers(name.at));
            let nearest = near
                .filter(is_free)
                .min_by(|a, b| away(a).total_cmp(&away(b)));
            if let Some(name) = nearest
                && it.size == Size::Division
            {
                taken.insert(&name.who.division);
            }
            it.who = nearest.map(|name| name.who.clone());
        }
    }
}

/// How many men they are worth.
fn counts(seen: Sighting) -> usize {
    seen.men + A_TANK * seen.tanks
}

/// The middle of these places by their weight, on a grid.
fn middle(parts: impl Iterator<Item = (Place, f64)> + Clone, grid: i32) -> Place {
    let all: f64 = parts.clone().map(|(_, weight)| weight).sum();
    let mean = |of: fn(Place) -> i32| {
        let sum: f64 = parts
            .clone()
            .map(|(at, weight)| f64::from(of(at)) * weight)
            .sum();
        (sum / all / f64::from(grid)).round() as i32 * grid
    };
    Place {
        east: mean(|it| it.east),
        north: mean(|it| it.north),
    }
}

/// How far everyone around these places is from here at most.
fn reaches(from: Place, parts: impl Iterator<Item = (Place, i32)>) -> i32 {
    let away = parts.map(|(at, reach)| {
        let metres = Point::from(from).distance(at.into());
        metres.ceil() as i32 + reach
    });
    away.max().unwrap_or(0) + AROUND
}

/// The signs that these enemies add up to. Nobody is put together into anything larger than this. Whoever is left over is a platoon.
pub(crate) fn add_up(found: &[Discovery], largest: Size, grid: i32) -> Vec<EnemyUnit> {
    let mut left = found.to_vec();
    // Whoever is told the same in another order sees the same signs.
    left.sort_by_key(|it| {
        let Sighting {
            at,
            men,
            tanks,
            seen_at,
        } = it.seen;
        let place = (at.east, at.north);
        (
            std::cmp::Reverse((men, tanks, seen_at)),
            place,
            it.division,
            it.by,
            it.off_by,
        )
    });
    let mut signs = Vec::new();
    for size in Size::COUNTED {
        // Nobody divides those who were seen as one body, however many they are.
        let spreads = (size <= largest).then(|| size.spreads());
        while let Some(together) = the_strongest(&left, size, spreads) {
            let (its, others): (Vec<_>, Vec<_>) = left
                .iter()
                .enumerate()
                .partition(|(index, _)| together.contains(index));
            let its: Vec<Discovery> = its.into_iter().map(|(_, it)| *it).collect();
            left = others.into_iter().map(|(_, it)| *it).collect();
            signs.push(EnemyUnit::of(size, &its, grid));
        }
    }
    signs.extend(
        left.iter()
            .map(|it| EnemyUnit::of(Size::Platoon, &[*it], grid)),
    );
    signs
}

/// The numbers of those who are close enough together to be one unit of this size, if there are enough of them
/// anywhere. It takes the closest ones first, and nobody any more once it is full. Without a distance everyone is
/// alone, even if others were seen in the same place.
fn the_strongest(found: &[Discovery], size: Size, spreads: Option<f32>) -> Option<Vec<usize>> {
    let around = |(own, middle): (usize, &Discovery)| {
        let away = |it: &Discovery| Point::from(it.seen.at).distance(middle.seen.at.into());
        let near = found
            .iter()
            .enumerate()
            .map(|(index, it)| (away(it), index));
        let mut near: Vec<(f32, usize)> = near
            .filter(|(away, index)| spreads.map_or(*index == own, |spreads| *away <= spreads))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut men = 0;
        let its = near.into_iter().map(|(_, index)| index);
        let its = its.take_while(|index| {
            let has_room = men < size.men();
            men += if has_room {
                counts(found[*index].seen)
            } else {
                0
            };
            has_room
        });
        let its: Vec<usize> = its.collect();
        (men, its)
    };
    let mut best: Option<(usize, Vec<usize>)> = None;
    for group in found.iter().enumerate().map(around) {
        if best.as_ref().is_none_or(|(men, _)| group.0 > *men) {
            best = Some(group);
        }
    }
    best.filter(|(men, _)| *men >= size.at_least())
        .map(|(_, its)| its)
}

/// Soviets whom a company has fought or its Patrol has raided. What the fallen had with them says who they are, and
/// the next Report takes that along.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Contact {
    unit: usize,
    /// Only the Patrol itself can tell of whom it has raided.
    by_a_patrol: bool,
    at: Place,
    met_at: u64,
}

impl Contact {
    /// Whether this Report tells of it.
    fn is_told_by(&self, report: &Report) -> bool {
        let is_the_patrols = report.written.claim == Claim::PatrolRaided;
        report.written_at >= self.met_at && is_the_patrols == self.by_a_patrol
    }
}

impl Roll {
    /// Who is at this part of so many of the front. The Soviet divisions stand side by side.
    fn soviets_at(&self, part: usize, parts: usize) -> Option<Enemy> {
        let is_a_corps = |leads: &str| leads.ends_with("Corps");
        let divisions = self.soviet_generals_here().map(|it| &*it.leads);
        let divisions: Vec<&str> = divisions.filter(|it| !is_a_corps(it)).collect();
        let corps = self.soviets.as_ref().map(|it| &it.leads);
        Some(Enemy {
            division: (*divisions.get(part * divisions.len() / parts)?).to_owned(),
            corps: corps.filter(|it| is_a_corps(it)).cloned(),
            army: self.soviet_army().map(str::to_owned),
        })
    }
}

impl Sector {
    /// Everyone whom Headquarters has been told of in the last hour, one Report after the other.
    pub fn found(&self) -> Vec<Discovery> {
        let crews = self.seen_from_the_air().iter().map(|seen| Discovery {
            seen: *seen,
            by: Finder::Aircraft,
            division: self.number,
            told_at: seen.seen_at,
            off_by: miscounts_by(1.0),
        });
        let units = self.units().iter().enumerate();
        let reports = units.flat_map(|(number, unit)| self.found_by(number, unit));
        reports.chain(crews).collect()
    }

    fn found_by<'a>(
        &'a self,
        number: usize,
        unit: &'a Unit,
    ) -> impl Iterator<Item = Discovery> + 'a {
        let care = unit.care();
        self.reports_about_enemies(unit).filter_map(move |report| {
            let (seen, by, care) = match report.read.claim {
                Claim::Spotted(seen) => (seen, Finder::Company(number), care),
                Claim::PatrolSaw(seen) => (seen, Finder::Patrol(number), care * FROM_CLOSE_BY),
                _ => return None,
            };
            Some(Discovery {
                seen,
                by,
                division: self.number,
                told_at: report.arrives_at,
                off_by: miscounts_by(care),
            })
        })
    }

    /// The enemies on the map as the units that they add up to, put together up to this size.
    pub fn enemy_units(&self, largest: Size) -> Vec<EnemyUnit> {
        let found = the_newest_of(self.found(), |it| it.seen);
        // Those who are surrounded have a sign of their own.
        let free = found
            .into_iter()
            .filter(|it| !self.is_surrounded_at(it.seen.at));
        let mut signs = add_up(&free.collect::<Vec<_>>(), largest, 1);
        EnemyUnit::are_named(&mut signs, &self.names_found());
        signs
    }

    /// The names of the enemies that Reports have told.
    pub(crate) fn names_found(&self) -> Vec<Named> {
        let parts = self.land().course().len();
        let names = self.contacts.iter().filter_map(|contact| {
            let reports = self.units()[contact.unit].dispatches().reports().iter();
            let told = reports
                .filter(|it| it.has_arrived(self.steps()) && contact.is_told_by(it))
                .map(|it| it.arrives_at);
            Some(Named {
                told_at: told.min()?,
                who: self
                    .roll
                    .soviets_at(self.land().part_at(contact.at.into()), parts)?,
                at: contact.at,
            })
        });
        names.collect()
    }

    /// Whoever fights looks at what the fallen Soviets had with them.
    pub(crate) fn companies_learn_whom_they_fight(&mut self) {
        let now = self.steps();
        self.contacts.retain(|it| now < it.met_at + ON_THE_MAP_FOR);
        for unit in 0..self.units().len() {
            let fights = (0..PLATOONS).find(|it| self.units()[unit].platoons[*it].is_fighting());
            if let Some(platoon) = fights {
                let group = self.whom_it_fights((unit, platoon));
                let at = self.army.groups[group].at;
                self.is_in_contact(unit, at.into(), false);
            }
        }
    }

    /// A Patrol has raided Soviets here.
    pub(crate) fn a_patrol_meets(&mut self, unit: usize, at: Point) {
        self.is_in_contact(unit, at.into(), true);
    }

    fn is_in_contact(&mut self, unit: usize, at: Place, by_a_patrol: bool) {
        let is_the_same = |it: &Contact| {
            (it.unit, it.by_a_patrol) == (unit, by_a_patrol)
                && Point::from(it.at).distance(at.into()) <= SAME_FIGHT
        };
        if !self.contacts.iter().any(is_the_same) {
            self.contacts.push(Contact {
                unit,
                by_a_patrol,
                at,
                met_at: self.steps(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Land;

    const SIZES: [Size; 5] = [
        Size::Platoon,
        Size::Company,
        Size::Battalion,
        Size::Regiment,
        Size::Division,
    ];
    /// Further than any unit reaches, in metres.
    const FAR: i32 = 30_000;

    fn a_place() -> impl Strategy<Value = Place> {
        (0..20_000, 0..20_000).prop_map(|(east, north)| Place { east, north })
    }

    fn a_discovery() -> impl Strategy<Value = Discovery> {
        let enemies = (0..4_000_usize, 0..60_usize).prop_filter("someone", |it| it.0 + it.1 > 0);
        let finder = prop_oneof![
            Just(Finder::Aircraft),
            (0..30_usize).prop_map(Finder::Patrol),
            (0..30_usize).prop_map(Finder::Company),
        ];
        (
            a_place(),
            enemies,
            0..50_000_u64,
            finder,
            0..4_usize,
            0..100_u32,
        )
            .prop_map(
                |(at, (men, tanks), seen_at, by, division, off_by)| Discovery {
                    seen: Sighting {
                        at,
                        men,
                        tanks,
                        seen_at,
                    },
                    by,
                    division,
                    told_at: seen_at,
                    off_by,
                },
            )
    }

    fn a_size() -> impl Strategy<Value = Size> {
        prop::sample::select(&SIZES[..])
    }

    fn strength(signs: &[EnemyUnit]) -> (usize, usize) {
        (
            signs.iter().map(|it| it.men).sum(),
            signs.iter().map(|it| it.tanks).sum(),
        )
    }

    fn largest(signs: &[EnemyUnit]) -> Option<Size> {
        signs.iter().map(|it| it.size).max()
    }

    fn named(at: Place, division: usize, corps: Option<usize>) -> Named {
        Named {
            who: Enemy {
                division: format!("Division {division}"),
                corps: corps.map(|it| format!("Corps {it}")),
                army: Some("Army".to_owned()),
            },
            at,
            told_at: 0,
        }
    }

    proptest! {
        /// Everyone who was seen is in one sign and nobody else is, inside of its area, whoever tells of them first.
        #[test]
        fn signs_hold_whoever_was_seen(
            (found, shuffled) in prop::collection::vec(a_discovery(), 0..12).prop_flat_map(|it| (Just(it.clone()), Just(it).prop_shuffle())),
            size in a_size(), grid in prop::sample::select(vec![1, 1_000]),
        ) {
            let signs = add_up(&found, size, grid);
            let men = found.iter().map(|it| it.seen.men).sum();
            let tanks = found.iter().map(|it| it.seen.tanks).sum();
            prop_assert_eq!(strength(&signs), (men, tanks));
            for it in &found {
                let is_in = |sign: &&EnemyUnit| {
                    sign.covers(it.seen.at) && sign.found_by.contains(&(it.division, it.by))
                        && sign.seen_at >= it.seen.seen_at
                };
                prop_assert!(signs.iter().any(|sign| is_in(&sign)));
            }
            let newest = found.iter().map(|it| it.seen.seen_at).max();
            prop_assert_eq!(signs.iter().map(|it| it.seen_at).max(), newest);
            let off_by = || found.iter().map(|it| it.off_by);
            for sign in &signs {
                prop_assert!(sign.men + A_TANK * sign.tanks >= sign.size.at_least());
                prop_assert_eq!((sign.at.east % grid, sign.at.north % grid), (0, 0));
                prop_assert!(off_by().min() <= Some(sign.off_by) && Some(sign.off_by) <= off_by().max());
            }
            prop_assert_eq!(add_up(&shuffled, size, grid), signs);
        }

        /// Two halves of what it takes are a unit together if they are close enough, whether they are men or tanks.
        #[test]
        fn only_those_who_are_close_add_up(
            size in prop::sample::select(&SIZES[1..]), at in a_place(), (one, other) in (a_discovery(), a_discovery()),
            away in prop_oneof![1 => Just(0), 4 => 0..12_000], in_tanks: bool,
        ) {
            let half = size.at_least().div_ceil(2).next_multiple_of(A_TANK);
            let (men, tanks) = if in_tanks { (0, half / A_TANK) } else { (half, 0) };
            let there = Place { east: at.east + away, north: at.north };
            let found = [(one, at), (other, there)].map(|(it, at)| Discovery {
                seen: Sighting { at, men, tanks, seen_at: 0 },
                ..it
            });
            let signs = add_up(&found, size, 1);
            prop_assert_eq!(signs.iter().any(|it| it.size == size), away as f32 <= size.spreads());
            let smaller = SIZES[SIZES.iter().position(|it| *it == size).unwrap() - 1];
            prop_assert!(add_up(&found, smaller, 1).iter().all(|it| it.size < size));
        }

        /// Whoever was seen as one body is as large as they are, in whatever units the general thinks.
        #[test]
        fn one_body_is_as_large_as_it_is(found in a_discovery(), more in a_discovery(), (one, other) in (a_size(), a_size())) {
            let size = |found, largest| add_up(&[found], largest, 1)[0].size;
            prop_assert_eq!(size(found, one), size(found, other));
            let mut larger = found;
            larger.seen.men += more.seen.men;
            larger.seen.tanks += more.seen.tanks;
            prop_assert!(size(larger, one) >= size(found, one));
        }

        /// Nobody makes the largest unit smaller by being seen too.
        #[test]
        fn more_enemies_are_never_less(found in prop::collection::vec(a_discovery(), 0..10), another in a_discovery(), size in a_size()) {
            let before = largest(&add_up(&found, size, 1));
            let all: Vec<Discovery> = found.into_iter().chain([another]).collect();
            prop_assert!(largest(&add_up(&all, size, 1)) >= before);
        }

        /// A sign has a name only if it was found out inside of its area, and no two divisions share one.
        #[test]
        fn names_come_from_the_place(
            found in prop::collection::vec(a_discovery(), 1..8), size in a_size(),
            names in prop::collection::vec((a_place(), 0..3_usize), 0..6),
        ) {
            let mut signs = add_up(&found, size, 1);
            let names: Vec<Named> = names.into_iter().map(|(at, division)| named(at, division, None)).collect();
            EnemyUnit::are_named(&mut signs, &names);
            let taken: Vec<&Enemy> = signs.iter().filter(|it| it.size == Size::Division).filter_map(|it| it.who.as_ref()).collect();
            prop_assert_eq!(taken.iter().collect::<BTreeSet<_>>().len(), taken.len());
            for sign in &signs {
                let inside: Vec<&Named> = names.iter().filter(|it| sign.covers(it.at)).collect();
                match &sign.who {
                    Some(who) => {
                        let away = |it: &Named| Point::from(sign.at).distance(it.at.into());
                        let its = inside.iter().filter(|it| it.who == *who).map(|it| away(it));
                        let its = its.min_by(f32::total_cmp);
                        prop_assert!(its.is_some());
                        let is_closer = |it: &&Named| Some(away(it)) < its && (sign.size < Size::Division || !taken.contains(&&it.who));
                        prop_assert!(!inside.iter().any(is_closer));
                    }
                    None if sign.size == Size::Division => prop_assert!(inside.iter().all(|it| taken.contains(&&it.who))),
                    None => prop_assert!(inside.is_empty()),
                }
            }
        }

        /// The sign of the whole has the name of the whole, and tells whom that is under.
        #[test]
        fn each_size_has_its_own_name(found in a_discovery(), corps in prop::option::of(0..3_usize), size in a_size()) {
            let mut signs = add_up(&[found], size, 1);
            prop_assert!(signs[0].name().is_none() && signs[0].under().is_none());
            EnemyUnit::are_named(&mut signs, &[named(found.seen.at, 0, corps)]);
            let who = signs[0].who.clone().unwrap();
            prop_assert_eq!(signs[0].name(), Some(&*who.division));
            prop_assert_eq!(signs[0].under(), who.corps.as_deref().or(who.army.as_deref()));
            let (its_corps, its_army) = (EnemyUnit::together(Size::Corps, &signs, 1), EnemyUnit::together(Size::Army, &signs, 1));
            prop_assert_eq!(its_corps.name(), who.corps.as_deref());
            prop_assert_eq!(its_corps.under(), who.army.as_deref());
            prop_assert_eq!(its_army.name(), who.army.as_deref());
            prop_assert_eq!(its_army.under(), None);
        }

        /// A whole is all of its parts, and reaches around all of them.
        #[test]
        fn a_whole_is_its_parts(found in prop::collection::vec(a_discovery(), 1..6), size in a_size()) {
            let parts = add_up(&found, size, 1);
            let whole = EnemyUnit::together(Size::Corps, &parts, 1_000);
            prop_assert_eq!((whole.men, whole.tanks), strength(&parts));
            prop_assert_eq!(Some(whole.seen_at), parts.iter().map(|it| it.seen_at).max());
            prop_assert!(found.iter().all(|it| whole.covers(it.seen.at) && whole.found_by.contains(&(it.division, it.by))));
            let off_by = || parts.iter().filter(|it| it.men > 0).map(|it| it.off_by);
            prop_assert!(whole.men == 0 || off_by().min() <= Some(whole.off_by) && Some(whole.off_by) <= off_by().max());
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// The Soviet divisions stand side by side, and every one of them is somewhere.
        #[test]
        fn soviet_divisions_stand_side_by_side(which in 0..Land::on_the_first_day().len(), parts in 12..40_usize) {
            let sector = Sector::at(Land::on_the_first_day()[which], 0);
            let all: Vec<Enemy> = (0..parts).filter_map(|it| sector.roll.soviets_at(it, parts)).collect();
            let has_any = sector.roll.soviet_generals_here().any(|it| !it.leads.ends_with("Corps"));
            prop_assert_eq!(all.len(), if has_any { parts } else { 0 });
            let mut each = all.clone();
            each.dedup();
            let different: BTreeSet<&Enemy> = each.iter().collect();
            prop_assert_eq!(different.len(), each.len());
            let names: Vec<&str> = sector.roll.soviet_generals_here().map(|it| &*it.leads).collect();
            for it in &each {
                prop_assert!(names.contains(&&*it.division) && !it.division.ends_with("Corps"));
                prop_assert!(it.corps.as_ref().is_none_or(|corps| corps.ends_with("Corps") && names.contains(&&**corps)));
                prop_assert_eq!(it.army.as_deref(), sector.roll.soviet_army());
            }
            prop_assert!(names.iter().filter(|it| !it.ends_with("Corps")).all(|name| each.iter().any(|it| it.division == *name)));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

            /// Only a Report that was written after a raid, and by whoever was there, tells whom it was against. It is
            /// forgotten after as long as any Sighting.
            #[test]
            fn names_come_with_reports(
                which in 0..Land::on_the_first_day().len(), seed: u64, (unit, other) in (0..3_usize, 0..3_usize),
                is_the_patrol: bool, before in 1..1_000_u64, far: bool,
            ) {
                let mut sector = Sector::at(Land::on_the_first_day()[which], seed);
                let at = Point::from(sector.land().course()[0]);
                let claim = if is_the_patrol { Claim::PatrolRaided } else { Claim::Holding };
                sector.report(unit, claim, &[]);
                sector.steps += before;
                sector.a_patrol_meets(unit, at);
                // The same fight isn't told twice, and another one is.
    let away = if far { SAME_FIGHT + 1.0 } else { SAME_FIGHT / 2.0 };
                sector.a_patrol_meets(unit, Point { east: at.east + away, ..at });
                prop_assert_eq!(sector.contacts.len(), if far { 2 } else { 1 });
                sector.report(other, claim, &[]);
                let wrote = *sector.units()[other].dispatches().reports().last().unwrap();
                sector.steps = wrote.arrives_at - 1;
                prop_assert!(sector.names_found().is_empty());
                sector.steps = wrote.arrives_at;
                let told = sector.names_found();
                // Some divisions have nobody in front of them on the first day.
            let is_anyone_there = sector.roll.soviets_at(0, 1).is_some();
            prop_assert_eq!(!told.is_empty(), is_anyone_there && unit == other && is_the_patrol && !wrote.is_lost());
                prop_assert!(told.iter().all(|it| it.told_at == wrote.arrives_at));
                let met_at = sector.contacts[0].met_at;
                sector.steps = met_at + ON_THE_MAP_FOR - 1;
                sector.companies_learn_whom_they_fight();
                prop_assert!(sector.contacts.iter().any(|it| it.met_at == met_at));
                sector.steps += 1;
                sector.companies_learn_whom_they_fight();
                prop_assert!(sector.contacts.iter().all(|it| it.met_at != met_at));
            }

            /// Aircraft, Patrols and companies all go through the same list, with who it was, and every map is made from it.
            #[test]
            fn there_is_one_list(
                which in 0..Land::on_the_first_day().len(), seed: u64, unit in 0..3_usize, size in a_size(),
                crews in a_discovery(), company in a_discovery(), patrol in a_discovery(),
            ) {
                let mut sector = Sector::at(Land::on_the_first_day()[which], seed);
                // Far from each other, so that nobody is taken for someone else.
                let at = |it: Discovery, times| Sighting { at: Place { east: it.seen.at.east + times * FAR, ..it.seen.at }, seen_at: sector.steps, ..it.seen };
                let (from_above, by_others) = (at(crews, 0), [Claim::Spotted(at(company, 1)), Claim::PatrolSaw(at(patrol, 2))]);
                sector.sky.seen = vec![from_above];
                by_others.into_iter().for_each(|claim| sector.report(unit, claim, &[]));
                let arrived = |sector: &Sector| sector.reports_about_enemies(&sector.units()[unit]).copied().collect::<Vec<_>>();
                prop_assert_eq!(sector.found().len(), 1 + arrived(&sector).len());
                sector.steps += ON_THE_MAP_FOR / 2;
                let found = sector.found();
                prop_assert_eq!(found.len(), 1 + arrived(&sector).len());
                prop_assert!(found.iter().any(|it| it.by == Finder::Aircraft && it.seen == from_above));
                for report in arrived(&sector) {
                    let by = if matches!(report.read.claim, Claim::PatrolSaw(_)) { Finder::Patrol(unit) } else { Finder::Company(unit) };
                    prop_assert!(found.iter().any(|it| it.by == by && Some(it.seen) == report.read.claim.sighting() && it.told_at == report.arrives_at));
                }
                let men: usize = sector.known_enemies().iter().map(|it| it.men).sum();
                let signs = sector.enemy_units(size);
                let free = sector.known_enemies().iter().all(|it| !sector.is_surrounded_at(it.at));
                prop_assert!(!free || strength(&signs).0 == men);
            }
        }
}
