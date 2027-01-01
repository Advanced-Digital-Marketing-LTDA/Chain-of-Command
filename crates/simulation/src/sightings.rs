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

/// The signs that these enemies add up to, none of them larger than this. Whoever is left over is a platoon.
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
        )
    });
    let mut signs = Vec::new();
    for size in Size::COUNTED.into_iter().filter(|it| *it <= largest) {
        while let Some(together) = the_strongest(&left, size) {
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
/// anywhere. It takes the closest ones first, and nobody any more once it is full.
fn the_strongest(found: &[Discovery], size: Size) -> Option<Vec<usize>> {
    let around = |middle: &Discovery| {
        let away = |it: &Discovery| Point::from(it.seen.at).distance(middle.seen.at.into());
        let near = found
            .iter()
            .enumerate()
            .map(|(index, it)| (away(it), index));
        let mut near: Vec<(f32, usize)> =
            near.filter(|(away, _)| *away <= size.spreads()).collect();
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
    for group in found.iter().map(around) {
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

    /// The enemies on the map as the units that they add up to, none of them larger than this.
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
