//! What changes on the Isthmus from day to day: divisions and tanks arrive, new men come for the fallen, and
//! a division that is broken goes behind the front until it can fight again. The real dates and numbers are
//! in the calendar.

use serde::{Deserialize, Serialize};

use crate::area::line_of;
use crate::army::Army;
use crate::calendar::{Calendar, Day, Roll};
use crate::day::DAY;
use crate::sector::Sector;
use crate::setting::Land;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit::{MEN, Unit};
use crate::{Feature, Goal, Place, Reason, SeededRandom, Side};

/// Companies that have just arrived, or that rest behind the front, are this far apart, in metres.
const CAMPS_APART: f32 = 400.0;
/// Whoever arrives needs troops of their side this close, in metres, and no enemies.
const TROOPS_WITHIN: f32 = 2_000.0;
/// A general wants their division to be pulled out if fewer than this part of the men are left in the
/// companies that it still has. It goes back to the front with this many.
const IS_BROKEN: f32 = 0.5;
pub(crate) const IS_READY: f32 = 0.75;
/// Whoever takes over the line of another division comes from no further away than this.
const RELIEVES_WITHIN: f32 = 60_000.0;
/// A company this close to its line is there, in metres.
const AT_THE_LINE: f32 = 3_000.0;
/// A division fills up at a station that is at least this far behind the front.
const BEHIND_THE_FRONT: f32 = 8_000.0;
/// Nobody who is worn out walks further than this to rest, in metres.
const RESTS_WITHIN: f32 = 60_000.0;
/// Nobody waits for a relief longer than this.
const RELIEVED_WITHIN: u64 = 4 * DAY;
/// A division that fills up gets so many new men for each one that another one gets.
const FILLS_UP_FASTER: usize = 3;

/// How far the exchange of two divisions has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Stage {
    /// The other one is on its way.
    Relieved,
    /// The broken one is behind the front, or goes there.
    Out(Place),
    /// It is on its way back.
    Returns,
}

/// A division that leaves the front for a time, and the one that takes over its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Refit {
    broken: usize,
    relief: usize,
    since: u64,
    stage: Stage,
}

/// The main effort of the army gets so many for each one that another corps gets.
pub(crate) const MAIN_EFFORT_GETS: usize = 2;

/// How many men someone lacks, and how much more each of them counts than usual.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lack {
    men: usize,
    weighs: usize,
}

/// Who gets how many of these men. Nobody gets more than they lack. Men are never cut into parts, so those left over
/// go to whoever missed the most of one.
fn shares(men: usize, lacks: &[Lack]) -> Vec<usize> {
    let mut given = vec![0; lacks.len()];
    let mut left = men;
    loop {
        let wants = |number: usize| (lacks[number].men - given[number]) * lacks[number].weighs;
        let wanted: Vec<usize> = (0..lacks.len()).map(wants).collect();
        let all: usize = wanted.iter().sum();
        if left == 0 || all == 0 {
            return given;
        }
        let now = left;
        let whole = |number: usize| now * wanted[number] / all;
        let over = now - (0..lacks.len()).map(whole).sum::<usize>();
        let mut order: Vec<usize> = (0..lacks.len()).collect();
        order.sort_by_key(|it| std::cmp::Reverse(now * wanted[*it] % all));
        for (place, number) in order.into_iter().enumerate() {
            let share = whole(number) + usize::from(place < over);
            let share = share.min(lacks[number].men - given[number]);
            given[number] += share;
            left -= share;
        }
    }
}

/// So many places around this one, the closest first, and nobody in the water.
pub(crate) fn camps(land: Land, at: Point, count: usize, now: u64) -> Vec<Place> {
    let side = (count as f32).sqrt().ceil() as i32;
    let along = || -side / 2..=side / 2;
    let mut all: Vec<(i32, i32)> = along()
        .flat_map(|east| along().map(move |north| (east, north)))
        .collect();
    all.sort_by_key(|(east, north)| (east * east + north * north, *east, *north));
    let place = |(east, north): (i32, i32)| {
        let there = Point {
            east: at.east + east as f32 * CAMPS_APART,
            north: at.north + north as f32 * CAMPS_APART,
        };
        Place::from(land.ground.shore(there, land.ice(now)))
    };
    all.into_iter().take(count).map(place).collect()
}

/// Everyone in the middle of these men.
pub(crate) fn middle(men: impl Iterator<Item = Point>) -> Option<Point> {
    let (mut all, mut count) = (
        Point {
            east: 0.0,
            north: 0.0,
        },
        0.0,
    );
    for at in men {
        all.east += at.east;
        all.north += at.north;
        count += 1.0;
    }
    (count > 0.0).then(|| Point {
        east: all.east / count,
        north: all.north / count,
    })
}

fn nearest(to: Point, all: impl Iterator<Item = Point>) -> Option<Point> {
    all.min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)))
}

impl Army {
    pub(crate) fn middle(&self) -> Option<Point> {
        let there = self.groups.iter().filter(|it| it.is_there());
        middle(there.map(|it| it.at))
    }
}

impl Sector {
    /// Companies that still have men. One that is gone stays gone.
    fn companies_left(&self) -> impl Iterator<Item = &Unit> {
        self.units.iter().filter(|unit| unit.everyone() > 0)
    }

    /// How many of the men that they should have are left in the companies that the division still has, from
    /// 0 to 1.
    pub fn strength(&self) -> f32 {
        let (men, companies) = self
            .companies_left()
            .fold((0, 0), |(men, all), unit| (men + unit.everyone(), all + 1));
        men as f32 / (companies * MEN).max(1) as f32
    }

    /// Whether the division has lost so many that its general should ask to be pulled out.
    pub fn is_broken(&self) -> bool {
        self.has_generals_above() && self.strength() < IS_BROKEN
    }

    /// Whether its general has asked for that, and nothing has come of it yet.
    pub fn asks_for_relief(&self) -> bool {
        self.asks_for_relief
    }

    /// The general asks those above to pull the division out.
    pub(crate) fn asks_to_be_relieved(&mut self) {
        self.asks_for_relief = true;
        let id = self.decides(Who::General, What::AsksForRelief);
        self.trace.is_because(Thing::Relief, [id]);
    }

    pub(crate) fn companies_lack(&self) -> usize {
        let lacks = self
            .companies_left()
            .map(|unit| MEN.saturating_sub(unit.everyone()));
        lacks.sum()
    }

    /// How many new men it can still use for its companies, its engineers and its railway crews.
    pub(crate) fn lacks(&self) -> usize {
        let lacks = self.companies_lack() + self.engineers.lack() + self.replacements.crews_lack();
        let on_the_way = self.convoys.new_men() + self.convoys.rail.men_on_the_way;
        lacks.saturating_sub(self.replacements.waiting() + on_the_way)
    }

    pub(crate) fn companies_at(&self) -> impl Iterator<Item = Point> {
        self.companies_left().map(Unit::command_post)
    }

    /// Whether most of its companies are where this is true.
    fn is_mostly(&self, there: impl Fn(Point) -> bool) -> bool {
        let there = self.companies_at().filter(|at| there(*at)).count();
        2 * there > self.companies_at().count()
    }

    /// Whether most of its companies are at this line.
    pub(crate) fn is_at_the_line(&self, land: Land) -> bool {
        self.is_mostly(|at| land.away_from_the_line(at) <= AT_THE_LINE)
    }

    /// Whether most of its companies are around this place.
    pub(crate) fn is_at_the_camps(&self, place: Place) -> bool {
        self.is_mostly(|at| at.distance(place.into()) <= AT_THE_LINE)
    }

    /// Where the men of a side are, or where they come from if there are none.
    pub(crate) fn middle_of(&self, side: Side) -> Point {
        match side {
            Side::Finns => {
                middle(self.companies_at()).unwrap_or_else(|| self.land.ground.headquarters.into())
            }
            Side::Soviets => {
                (self.army.middle()).unwrap_or_else(|| self.land.soviets.bases[0].into())
            }
        }
    }

    /// Every station and road here by which supplies can come to a side, which holds it.
    pub(crate) fn railheads(&self, side: Side) -> impl Iterator<Item = Point> {
        let held = self.holders.each().filter(move |(point, holder)| {
            matches!(point.feature, Feature::Supplies | Feature::Road) && *holder == side
        });
        held.map(|(point, _)| point.place.into())
    }

    /// The stations and roads by which the supplies of a side came here at first, as long as it holds them.
    fn stations(&self, side: Side) -> impl Iterator<Item = Point> {
        let held = self.holders.each().filter(move |(point, holder)| {
            let brings = matches!(point.feature, Feature::Supplies | Feature::Road);
            brings && point.belongs_to == side && *holder == side
        });
        held.map(|(point, _)| point.place.into())
    }

    fn soviets_are_reinforced(&mut self, men: usize, tanks: usize) {
        self.army.arrive(men, tanks);
        let because = self.trace.why(Thing::Day);
        let id = self.happens(Who::SovietCommander, What::IsReinforced(men), because);
        self.trace.is_also_because(Thing::SovietDirective, id);
    }

    fn soviets_are_replaced(&mut self, men: usize) {
        if men > 0 {
            self.army.are_replaced(men);
            let because = self.trace.why(Thing::Day);
            self.happens(Who::SovietCommander, What::GetsNewMen(men), because);
        }
    }

    /// Someone who has just arrived finds everything as it is by now.
    fn finds(&mut self, holder: impl Fn(Point) -> Side) {
        self.holders.are_known_from(holder);
        self.known_holders = self.holders.clone();
    }
}

/// Everything that a new day brings to these divisions, at midnight.
pub(crate) fn a_day_begins(
    now: u64,
    sectors: &mut [&mut Sector],
    refits: &[Refit],
    weighs: impl Fn(usize, &Sector) -> usize,
) {
    let day = Day::at(now);
    soviets_arrive(day, sectors);
    tanks_arrive(day, sectors);
    let army = |sector: &Sector| {
        let roll = Roll::on(sector.land, day, sector.roll.served);
        roll.soviet_army().map(str::to_owned)
    };
    let armies: Vec<Option<String>> = sectors.iter().map(|it| army(it)).collect();
    finns_are_replaced(day, sectors, refits, weighs);
    soviets_are_replaced(day, sectors, &armies);
}

fn number_of(division: &str, sectors: &[&mut Sector]) -> Option<usize> {
    sectors.iter().position(|it| it.land.division() == division)
}

/// The closest of these to `from` that can be used, or itself.
fn closest_that(
    from: usize,
    sectors: &[&mut Sector],
    can_be_used: impl Fn(&Sector) -> bool,
) -> Option<usize> {
    let at = |number: usize| Point::from(sectors[number].land.soviets.bases[0]);
    let away = |number: &usize| at(*number).distance(at(from));
    let all = (0..sectors.len()).filter(|it| can_be_used(sectors[*it]));
    all.min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// Soviet divisions come at the Finnish one that they really fought. If the Finns hold the stations there,
/// they come at the nearest one where the Soviets still have one. If the Finns hold them all, they come over
/// the border at the one that they really fought.
fn soviets_arrive(day: Day, sectors: &mut [&mut Sector]) {
    let all = Calendar::get().soviet_arrivals.iter();
    for arrival in all.filter(|it| it.from == day) {
        let Some(against) = number_of(&arrival.against, sectors) else {
            continue;
        };
        let holds_one = |it: &Sector| it.stations(Side::Soviets).next().is_some();
        let there = closest_that(against, sectors, holds_one).unwrap_or(against);
        sectors[there].soviets_are_reinforced(arrival.men, arrival.tanks);
    }
}

fn tanks_arrive(day: Day, sectors: &mut [&mut Sector]) {
    let all = Calendar::get().finnish_tanks.iter();
    for arrival in all.filter(|it| it.from == day) {
        let Some(with) = number_of(&arrival.with, sectors) else {
            continue;
        };
        let sector = &mut *sectors[with];
        let place = sector.land.points.iter().find(|it| it.name == arrival.at);
        let place = Point::from(place.expect("it is a Strategic Point there").place);
        let held = sector
            .holders
            .each()
            .filter(|(_, side)| *side == Side::Finns);
        let held = nearest(place, held.map(|(point, _)| point.place.into()));
        let at = held.unwrap_or_else(|| sector.land.ground.headquarters.into());
        sector.is_lent_tanks(arrival.tanks, at.into());
    }
}

/// The new men of the day go to whoever lacks most, and none to a general who is out of favour.
fn finns_are_replaced(
    day: Day,
    sectors: &mut [&mut Sector],
    refits: &[Refit],
    weighs: impl Fn(usize, &Sector) -> usize,
) {
    let men = Calendar::get().replacements(Side::Finns, "", day);
    let fills_up = |number: usize| {
        let mut refits = refits.iter();
        refits.any(|it| it.broken == number && matches!(it.stage, Stage::Out(_)))
    };
    let lacks: Vec<Lack> = sectors
        .iter()
        .enumerate()
        .map(|(number, sector)| Lack {
            men: sector.lacks(),
            weighs: match sector.relations().has_a_reserve() {
                false => 0,
                true if fills_up(number) => FILLS_UP_FASTER,
                true => 1,
            } * weighs(number, sector),
        })
        .collect();
    for (sector, men) in sectors.iter_mut().zip(shares(men, &lacks)) {
        sector.replacements.wait(men);
    }
}

fn soviets_are_replaced(day: Day, sectors: &mut [&mut Sector], armies: &[Option<String>]) {
    let mut done: Vec<&str> = Vec::new();
    for army in armies.iter().flatten() {
        if done.contains(&army.as_str()) {
            continue;
        }
        done.push(army);
        let men = Calendar::get().replacements(Side::Soviets, army, day);
        let lack = |(sector, its): (&&mut Sector, &Option<String>)| Lack {
            men: sector.army.lacks(),
            weighs: usize::from(its.as_ref() == Some(army)),
        };
        let lacks: Vec<Lack> = sectors.iter().zip(armies).map(lack).collect();
        for (sector, men) in sectors.iter_mut().zip(shares(men, &lacks)) {
            sector.soviets_are_replaced(men);
        }
    }
}

/// Stations that another division's supplies come to can be lost at any time.
pub(crate) fn stations_are_watched(sectors: &mut [&mut Sector]) {
    if !sectors.iter().any(|it| it.convoys.uses_other_stations()) {
        return;
    }
    let held = |side| sectors.iter().flat_map(move |it| it.railheads(side));
    let finns: Vec<Point> = held(Side::Finns).collect();
    let soviets: Vec<Point> = held(Side::Soviets).collect();
    for sector in sectors.iter_mut() {
        sector
            .convoys
            .other_stations_are_held(|side, at| match side {
                Side::Finns => finns.contains(&at),
                Side::Soviets => soviets.contains(&at),
            });
    }
}

/// Divisions beside each other share the ground, so that a trench or a burnt house is there for all of them.
pub(crate) fn works_are_shared(sectors: &mut [&mut Sector]) {
    let differ = |two: &[&mut Sector]| !two[0].fieldworks.is_as(&two[1].fieldworks);
    if !sectors.windows(2).any(differ) {
        return;
    }
    let mut all = sectors[0].fieldworks.clone();
    for sector in sectors.iter() {
        all.hears_of(&sector.fieldworks);
    }
    for sector in sectors.iter_mut() {
        sector.fieldworks.hears_of(&all);
    }
}

/// The divisions that arrive this midnight, wherever they can. One that finds no place waits for the next.
pub(crate) fn who_arrives(now: u64, sectors: &[&Sector], random: &mut SeededRandom) -> Vec<Sector> {
    let is_there = |land: &Land| {
        sectors
            .iter()
            .any(|it| it.land.division() == land.division())
    };
    if !now.is_multiple_of(DAY) || !Land::on_the_first_day().iter().all(is_there) {
        return Vec::new();
    }
    let due = Land::whole_war().iter().filter(|land| !is_there(land));
    let due = due.filter_map(|land| Some((*land, land.arrives?)));
    let due = due.filter(|(_, arrives)| arrives.from <= Day::at(now));
    due.filter_map(|(land, arrives)| {
        let land = land.in_winter(sectors[0].land.winter());
        let at = arrives_at(arrives.at.into(), sectors)?;
        let starts = camps(land, at, land.finns.companies.len(), now);
        let mut sector = Sector::arriving(land, &starts, now, random.next_u64());
        sector.finds(|point| holder_near(point, sectors));
        let all = sectors.iter().copied().chain([&sector]);
        if let Some(station) = nearest(at, all.flat_map(|it| it.stations(Side::Finns))) {
            sector.convoys.arrive_at(station);
        }
        let goal = (Goal::Hold(land.line()), Reason::Arrives);
        sector.is_directed(0, goal, 0);
        Some(sector)
    })
    .collect()
}

/// Who holds the Strategic Point that is nearest to this place.
fn holder_near(at: Point, sectors: &[&Sector]) -> Side {
    let all = sectors.iter().flat_map(|it| it.holders.each());
    let away = |place: Place| Point::from(place).distance(at);
    let nearest = all.min_by(|(a, _), (b, _)| away(a.place).total_cmp(&away(b.place)));
    nearest.expect("every division has some").1
}

/// Where Finns who are to arrive here can arrive: here, or if the enemy has it, at the nearest town, station
/// or camp where the Finns have troops.
fn arrives_at(at: Point, sectors: &[&Sector]) -> Option<Point> {
    let has_enemies = |at: Point| {
        let mut groups = sectors.iter().flat_map(|it| &it.army.groups);
        groups.any(|it| it.is_there() && it.at.distance(at) <= TROOPS_WITHIN)
    };
    if holder_near(at, sectors) == Side::Finns && !has_enemies(at) {
        return Some(at);
    }
    let camps: Vec<Point> = sectors.iter().flat_map(|it| it.companies_at()).collect();
    let points = sectors.iter().flat_map(|it| it.holders.each());
    let held = points.filter(|(_, holder)| *holder == Side::Finns);
    let held = held.map(|(point, _)| Point::from(point.place));
    let held = held.filter(|at| camps.iter().any(|it| it.distance(*at) <= TROOPS_WITHIN));
    let all = held.chain(camps.iter().copied());
    nearest(at, all.filter(|at| !has_enemies(*at)))
}

/// What the generals above know of a division when they decide who relieves whom.
#[derive(Clone, Debug)]
pub(crate) struct Reserve {
    pub has_enemies: bool,
    /// Then only the player pulls it out or sends it to relieve another one.
    pub is_the_players: bool,
    /// Its corps, if the player commands the army. It relieves only divisions of that one then.
    pub helps: Option<String>,
}

/// Which exchanges begin, go on and end this evening.
pub(crate) fn refits_go_on(
    refits: &mut Vec<Refit>,
    now: u64,
    sectors: &mut [&mut Sector],
    reserves: &[Reserve],
) {
    refits.retain_mut(|it| it.goes_on(now, sectors));
    // Whoever has the fewest men left comes first.
    let mut weakest: Vec<usize> = (0..sectors.len()).collect();
    weakest.sort_by(|a, b| sectors[*a].strength().total_cmp(&sectors[*b].strength()));
    for broken in weakest {
        if !sectors[broken].is_broken() {
            sectors[broken].asks_for_relief = false;
        }
        let is_busy = |number: usize| {
            refits
                .iter()
                .any(|it| [it.broken, it.relief].contains(&number))
        };
        let is_left_there = reserves[broken].is_the_players || is_busy(broken);
        // Whoever has nowhere to rest stays at the front.
        let has_a_camp = || fills_up_at(&*sectors[broken], sectors).is_some();
        if !sectors[broken].asks_for_relief || is_left_there || !has_a_camp() {
            continue;
        }
        let Some(from) = middle(sectors[broken].companies_at()) else {
            continue;
        };
        let away = |number: usize| {
            let there = middle(sectors[number].companies_at())?;
            let away = there.distance(from);
            let can = number != broken
                && !is_busy(number)
                && !reserves[number].has_enemies
                && !reserves[number].is_the_players
                && reserves[number].helps == reserves[broken].helps
                && sectors[number].strength() >= IS_READY
                && sectors[number].winner().is_none();
            (can && away <= RELIEVES_WITHIN).then_some((number, away))
        };
        let all = (0..sectors.len()).filter_map(away);
        if let Some((relief, _)) = all.min_by(|(_, a), (_, b)| a.total_cmp(b)) {
            refits.push(Refit {
                broken,
                relief,
                since: now,
                stage: Stage::Relieved,
            });
            sectors[broken].asks_for_relief = false;
            let because = sectors[broken].trace.why(Thing::Relief);
            for id in because {
                sectors[broken].trace.is_also_because(Thing::Directive, id);
            }
        }
    }
}

impl Refit {
    pub(crate) fn of(since: u64, broken: usize, relief: usize) -> Self {
        Self {
            broken,
            relief,
            since,
            stage: Stage::Relieved,
        }
    }

    pub(crate) fn is_about(&self, division: usize) -> bool {
        [self.broken, self.relief].contains(&division)
    }

    /// Returns whether it does.
    fn goes_on(&mut self, now: u64, sectors: &mut [&mut Sector]) -> bool {
        let (broken, relief) = (&*sectors[self.broken], &*sectors[self.relief]);
        if broken.winner().is_some() || relief.winner().is_some() {
            return false;
        }
        match self.stage {
            Stage::Relieved if relief.is_at_the_line(broken.land) => {
                let Some(place) = fills_up_at(broken, sectors) else {
                    return false;
                };
                self.stage = Stage::Out(place);
            }
            Stage::Relieved => return now < self.since + RELIEVED_WITHIN,
            Stage::Out(_) => {
                let is_better = broken.strength() > relief.strength();
                if broken.strength() >= IS_READY || is_better && relief.strength() < IS_BROKEN {
                    self.stage = Stage::Returns;
                }
                // The front is where the other one holds it.
                let line = line_of(broken.land, &relief.companies_at().collect::<Vec<_>>());
                if line != broken.land {
                    sectors[self.broken].moves_to(line);
                }
            }
            Stage::Returns => return !broken.is_at_the_line(broken.land),
        }
        true
    }

    /// Whose men hold the line of this division now, if it isn't its own.
    pub(crate) fn holds_for(&self, division: usize) -> Option<usize> {
        let is_out = self.broken == division && self.stage != Stage::Relieved;
        is_out.then_some(self.relief)
    }

    /// What the two are told, if the line of the broken one should do this.
    pub(crate) fn orders(
        &self,
        sectors: &[&mut Sector],
        plans: &[(Goal, Reason)],
    ) -> [(usize, (Goal, Reason)); 2] {
        let (goal, reason) = plans[self.broken];
        let relieves = match goal {
            Goal::Hold(line) => (
                Goal::Relieve(sectors[self.broken].land.at_line(line)),
                Reason::OneIsBroken,
            ),
            _ => (goal, reason),
        };
        let its = match self.stage {
            Stage::Relieved | Stage::Returns => (goal, reason),
            Stage::Out(place) => (Goal::FillUp(place), Reason::IsBroken),
        };
        [(self.broken, its), (self.relief, relieves)]
    }
}

/// The nearest station of the Finns that is far enough behind the front, if there is one within reach.
pub(crate) fn fills_up_at(broken: &Sector, sectors: &[&mut Sector]) -> Option<Place> {
    let from = middle(broken.companies_at())?;
    let all = sectors.iter().flat_map(|it| it.stations(Side::Finns));
    let is_behind = |at: &Point| {
        broken.land.is_behind_the_line(*at)
            && broken.land.away_from_the_line(*at) >= BEHIND_THE_FRONT
            && at.distance(from) <= RESTS_WITHIN
    };
    nearest(from, all.filter(is_behind)).map(Place::from)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::soviets::Doing;

    fn front(seed: u64) -> Vec<Sector> {
        let lands = Land::on_the_first_day().iter();
        lands.map(|land| Sector::at(*land, seed)).collect()
    }

    fn everyone(sectors: &mut [Sector]) -> Vec<&mut Sector> {
        sectors.iter_mut().collect()
    }

    /// This part of the men in each platoon are left, in tenths.
    fn loses(sector: &mut Sector, left: usize) {
        for platoon in sector.units.iter_mut().flat_map(|it| &mut it.platoons) {
            platoon.men = platoon.men * left / 10;
        }
    }

    fn sectors_that_lost(seed: u64, left: usize) -> Vec<Sector> {
        let mut sectors = front(seed);
        sectors.iter_mut().for_each(|it| loses(it, left));
        sectors
    }

    fn goes_to(sector: &mut Sector, at: impl Fn(usize) -> Point) {
        for (number, unit) in sector.units.iter_mut().enumerate() {
            for platoon in &mut unit.platoons {
                platoon.at = at(number);
            }
        }
    }

    /// What each division looks like: how many tenths of its men are left, and whether its general asks and has enemies.
    fn states() -> impl Strategy<Value = Vec<(usize, bool, bool)>> {
        prop::collection::vec(
            (1..=10_usize, any::<bool>(), any::<bool>()),
            Land::on_the_first_day().len(),
        )
    }

    proptest! {
        /// Men are never made up or lost, and nobody gets more than they lack.
        #[test]
        fn new_men_go_to_those_who_lack_them(
            men in 0..5_000_usize, lacks in prop::collection::vec((0..2_000_usize, 0..4_usize), 0..10),
        ) {
            let all: Vec<Lack> = lacks.iter().map(|(men, weighs)| Lack { men: *men, weighs: *weighs }).collect();
            let given = shares(men, &all);
            let can: usize = all.iter().filter(|it| it.weighs > 0).map(|it| it.men).sum();
            prop_assert_eq!(given.iter().sum::<usize>(), men.min(can));
            for (it, given) in all.iter().zip(&given) {
                prop_assert!(*given <= it.men && (it.weighs > 0 || *given == 0));
            }
        }

        /// Where everyone counts the same, each gets their part of the men, whoever comes first.
        #[test]
        fn new_men_are_shared_fairly(men in 0..5_000_usize, lacks in prop::collection::vec(0..2_000_usize, 1..20)) {
            let all: Vec<Lack> = lacks.iter().map(|men| Lack { men: *men, weighs: 1 }).collect();
            let can: usize = lacks.iter().sum();
            for (lack, given) in lacks.iter().zip(shares(men, &all)) {
                let fair = (men.min(can) * lack) as f64 / can.max(1) as f64;
                prop_assert!((given as f64 - fair).abs() < 1.0, "{given} instead of {fair}");
            }
        }

        /// Whoever counts for more than another who lacks as many never gets fewer.
        #[test]
        fn whoever_counts_more_gets_more(
            men in 0..5_000_usize, lacks in 0..2_000_usize, others in 0..2_000_usize, more in 1..4_usize,
        ) {
            let given = shares(men, &[
                Lack { men: lacks, weighs: 1 + more },
                Lack { men: others, weighs: 1 },
                Lack { men: lacks, weighs: 1 },
            ]);
            prop_assert!(given[0] >= given[2]);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        /// Whoever arrives does so where no enemy is and their own side has troops. Nothing keeps them from
        /// their real place but the enemy.
        #[test]
        fn nobody_arrives_among_the_enemy(
            seed: u64, lost in prop::collection::vec(any::<bool>(), Land::on_the_first_day().len()),
            near in prop::collection::vec((0..Land::on_the_first_day().len(), any::<prop::sample::Index>()), 0..12),
            there in any::<prop::sample::Index>(),
        ) {
            let mut sectors = front(seed);
            for (sector, lost) in sectors.iter_mut().zip(lost) {
                if lost {
                    sector.holders.are_known_from(|_| Side::Soviets);
                }
            }
            for (number, point) in near {
                let at = point.get(&sectors[number].land.points).place;
                // Nobody comes at the reserve yet.
                let Some(group) = sectors[number].army.groups.first_mut() else { continue };
                (group.at, group.men, group.doing) = (at.into(), 100, Doing::Holding);
            }
            let sectors: Vec<&Sector> = sectors.iter().collect();
            let later = Land::whole_war().iter().filter_map(|it| it.arrives);
            let at = Point::from(there.get(&later.collect::<Vec<_>>()).at);
            let has_enemies = |at: Point| {
                let mut groups = sectors.iter().flat_map(|it| &it.army.groups);
                groups.any(|it| it.is_there() && it.at.distance(at) <= TROOPS_WITHIN)
            };
            let is_free = holder_near(at, &sectors) == Side::Finns && !has_enemies(at);
            let Some(arrives) = arrives_at(at, &sectors) else {
                let mut camps = sectors.iter().flat_map(|it| it.companies_at());
                prop_assert!(!is_free && camps.all(has_enemies));
                return Ok(());
            };
            prop_assert!(!has_enemies(arrives));
            prop_assert_eq!(arrives == at, is_free);
            let mut camps = sectors.iter().flat_map(|it| it.companies_at());
            prop_assert!(is_free || camps.any(|it| it.distance(arrives) <= TROOPS_WITHIN));
        }

        /// Every division comes once, at the first midnight from its date on.
        #[test]
        fn divisions_arrive_once_and_not_before_their_day(seed: u64, day in 0..105_u64, minute in 1..1_440_u64) {
            let mut sectors = front(seed);
            let mut random = SeededRandom::new(seed);
            let now = day * DAY;
            let mut arrive = |now: u64, sectors: &[Sector]| {
                who_arrives(now, &sectors.iter().collect::<Vec<_>>(), &mut random)
            };
            prop_assert!(arrive(now + minute * DAY / 1_440, &sectors).is_empty());
            let new = arrive(now, &sectors);
            let due = |land: &&Land| land.arrives.is_some_and(|it| it.from <= Day(day));
            let due: Vec<Land> = Land::whole_war().iter().filter(due).copied().collect();
            prop_assert_eq!(new.iter().map(|it| it.land).collect::<Vec<_>>(), due);
            for sector in &new {
                prop_assert_eq!(sector.steps, now);
                let station = sector.convoys.station(Side::Finns).unwrap();
                let all = sectors.iter().chain(&new);
                prop_assert!(all.flat_map(|it| it.stations(Side::Finns)).any(|it| it == station));
                let trucks: Vec<_> = sector.trucks().iter().filter(|it| it.side() == Side::Finns).collect();
                prop_assert_eq!(trucks.len(), sector.land.finns.trucks + sector.land.finns.sleds);
                prop_assert!(trucks.iter().all(|it| it.at() == station), "all of its trucks come along");
                prop_assert!(sector.companies_at().all(|at| !sector.land.ground.is_open_water(at, sector.land.ice(now))));
            }
            sectors.extend(new);
            prop_assert!(arrive(now, &sectors).is_empty());
        }

        /// No more men come in a day than really did, and none to those who have enough or are out of favour.
        #[test]
        fn new_men_are_those_who_really_came(seed: u64, day in 1..200_u64, states in states()) {
            let mut sectors = front(seed);
            for (sector, (left, _, _)) in sectors.iter_mut().zip(&states) {
                loses(sector, *left);
            }
            let lacked: Vec<usize> = sectors.iter().map(|it| it.lacks()).collect();
            finns_are_replaced(Day(day), &mut everyone(&mut sectors), &[], |_, _| 1);
            let got: Vec<usize> = sectors.iter().map(|it| it.replacements.waiting()).collect();
            let rate = Calendar::get().replacements(Side::Finns, "", Day(day));
            prop_assert_eq!(got.iter().sum::<usize>(), rate.min(lacked.iter().sum()));
            for (got, lacked) in got.iter().zip(&lacked) {
                prop_assert!(got <= lacked);
            }
        }

        /// The corps with the main effort gets more of the new men, and the others fewer.
        #[test]
        fn the_main_effort_gets_more_new_men(seed: u64, day in 1..200_u64, which in 0..Land::on_the_first_day().len(), left in 1..8_usize) {
            let men = |main: Option<usize>| {
                let mut sectors = sectors_that_lost(seed, left);
                for (number, sector) in sectors.iter_mut().enumerate() {
                    sector.number = number;
                }
                finns_are_replaced(Day(day), &mut everyone(&mut sectors), &[], |number, _| if Some(number) == main { MAIN_EFFORT_GETS } else { 1 });
                sectors.iter().map(|it| it.replacements.waiting()).collect::<Vec<usize>>()
            };
            let (before, after) = (men(None), men(Some(which)));
            let come = Calendar::get().replacements(Side::Finns, "", Day(day));
            let lacks: Vec<usize> = sectors_that_lost(seed, left).iter().map(Sector::lacks).collect();
            let all: usize = lacks.iter().sum();
            let part = |counts: usize| {
                (come * lacks[which] * counts) as f64 / (all + (counts - 1) * lacks[which]) as f64
            };
            // Nobody is cut into parts, so only two men more are more for sure.
            let is_more = part(MAIN_EFFORT_GETS) >= part(1) + 2.0 && before[which] < lacks[which];
            prop_assert!(!is_more || after[which] > before[which]);
            prop_assert!(after[which] + 1 >= before[which]);
            prop_assert_eq!(before.iter().sum::<usize>(), after.iter().sum::<usize>());
            for other in (0..before.len()).filter(|it| *it != which) {
                // One man more can go anywhere.
                prop_assert!(after[other] <= before[other] + 1);
            }
        }

        /// Men whom some divisions don't get go to the others, and none are lost by it.
        #[test]
        fn whoever_has_no_share_gets_no_new_men(
            seed: u64, day in 1..200_u64, left in 1..8_usize, shares in prop::collection::vec(0..4_usize, Land::on_the_first_day().len()),
        ) {
            let mut sectors = sectors_that_lost(seed, left);
            finns_are_replaced(Day(day), &mut everyone(&mut sectors), &[], |number, _| shares[number]);
            let (mut came, mut lacked) = (0, 0);
            for (sector, share) in sectors.iter().zip(&shares) {
                let gets = sector.replacements.waiting();
                prop_assert!(*share > 0 || gets == 0);
                came += gets;
                lacked += if *share > 0 { gets + sector.lacks() } else { 0 };
            }
            prop_assert_eq!(came, Calendar::get().replacements(Side::Finns, "", Day(day)).min(lacked));
        }

        /// Only broken divisions are pulled out, the weakest first, and only for one that is fit and free.
        #[test]
        fn a_broken_division_is_relieved_by_one_that_can(
            seed: u64, states in states(), players in prop::collection::vec(any::<bool>(), Land::on_the_first_day().len()),
        ) {
            let mut sectors = front(seed);
            for (sector, (left, asks, _)) in sectors.iter_mut().zip(&states) {
                loses(sector, *left);
                sector.asks_for_relief = *asks;
            }
            let reserves = states.iter().zip(&players);
            let reserves: Vec<Reserve> = reserves.map(|(it, is_the_players)| Reserve {
                has_enemies: it.2,
                is_the_players: *is_the_players,
                helps: None,
            }).collect();
            // The AI leaves the divisions of the player alone.
            let asked = sectors.iter().zip(&players);
            let asked: Vec<bool> = asked.map(|(it, is_theirs)| it.asks_for_relief && it.is_broken() && !is_theirs).collect();
            // Nor does anyone leave without a camp to go to.
            let camps: Vec<Option<Place>> = {
                let mut all = sectors.clone();
                let all = everyone(&mut all);
                all.iter().map(|it| fills_up_at(it, &all)).collect()
            };
            for (sector, camp) in sectors.iter().zip(&camps) {
                let from = middle(sector.companies_at()).unwrap();
                prop_assert!(camp.is_none_or(|it| from.distance(it.into()) <= RESTS_WITHIN));
            }
            let asked: Vec<bool> = asked.iter().zip(&camps).map(|(asks, camp)| *asks && camp.is_some()).collect();
            let mut refits = Vec::new();
            // Nobody helps a corps that they aren't in, if the player commands the army.
            let apart: Vec<Reserve> = reserves.iter().enumerate().map(|(number, it)| Reserve {
                helps: Some(number.to_string()),
                ..it.clone()
            }).collect();
            let mut none = Vec::new();
            refits_go_on(&mut none, 0, &mut everyone(&mut sectors.clone()), &apart);
            prop_assert!(none.is_empty());
            refits_go_on(&mut refits, 0, &mut everyone(&mut sectors), &reserves);
            let can = |relief: usize, broken: usize| {
                let middle = |number: usize| middle(sectors[number].companies_at()).unwrap();
                !states[relief].2 && !players[relief] && sectors[relief].strength() >= IS_READY
                    && middle(relief).distance(middle(broken)) <= RELIEVES_WITHIN
            };
            let mut busy: Vec<usize> = refits.iter().flat_map(|it| [it.broken, it.relief]).collect();
            for refit in &refits {
                prop_assert!(asked[refit.broken] && can(refit.relief, refit.broken));
            }
            for broken in (0..sectors.len()).filter(|it| asked[*it] && !busy.contains(it)) {
                for relief in (0..sectors.len()).filter(|it| *it != broken && can(*it, broken)) {
                    let served = refits.iter().find(|it| it.relief == relief);
                    let served = served.expect("nobody who could help stays idle").broken;
                    prop_assert!(sectors[served].strength() <= sectors[broken].strength());
                }
            }
            busy.sort_unstable();
            busy.dedup();
            prop_assert_eq!(busy.len(), 2 * refits.len(), "nobody does two things at once");
        }

        /// It leaves only once the other one holds the line, fills up far behind it, and comes back when it
        /// is strong again.
        #[test]
        fn a_line_is_never_left_empty_for_a_relief(seed: u64, left in 1..5_usize, evenings in 0..4_u64) {
            let mut sectors = front(seed);
            let (broken, relief) = (1, 2);
            let line = sectors[broken].land;
            loses(&mut sectors[broken], left);
            let mut refits = vec![Refit { broken, relief, since: 0, stage: Stage::Relieved }];
            let reserves = vec![Reserve { has_enemies: true, is_the_players: false, helps: None }; sectors.len()];
            let mut now = evenings * DAY;
            let goes_on = |now: u64, refits: &mut Vec<Refit>, sectors: &mut [Sector]| {
                refits_go_on(refits, now, &mut everyone(sectors), &reserves);
            };
            goes_on(now, &mut refits, &mut sectors);
            prop_assert_eq!(refits[0].holds_for(broken), None);
            let starts: Vec<Point> = sectors[broken].companies_at().collect();
            goes_to(&mut sectors[relief], |number| starts[number % starts.len()]);
            now += DAY / 2;
            goes_on(now, &mut refits, &mut sectors);
            let Stage::Out(camp) = refits[0].stage else {
                return Err(TestCaseError::fail("the other one is there"));
            };
            prop_assert_eq!(refits[0].holds_for(broken), Some(relief));
            prop_assert!(line.is_behind_the_line(camp.into()));
            prop_assert!(line.away_from_the_line(camp.into()) >= BEHIND_THE_FRONT);
            let plans = vec![(Goal::Hold(line.line()), Reason::StandFast); sectors.len()];
            let orders = refits[0].orders(&everyone(&mut sectors), &plans);
            prop_assert_eq!(orders[0], (broken, (Goal::FillUp(camp), Reason::IsBroken)));
            prop_assert_eq!(orders[1], (relief, (Goal::Relieve(line), Reason::OneIsBroken)));
            goes_to(&mut sectors[broken], |_| camp.into());
            goes_on(now + 9 * DAY, &mut refits, &mut sectors);
            prop_assert_eq!(refits[0].stage, Stage::Out(camp), "it takes as long as it takes");
            for platoon in sectors[broken].units.iter_mut().flat_map(|it| &mut it.platoons) {
                platoon.men = platoon.men * 10 / left + 1;
            }
            goes_on(now + 10 * DAY, &mut refits, &mut sectors);
            prop_assert_eq!(refits[0].stage, Stage::Returns);
            prop_assert_eq!(refits[0].holds_for(broken), Some(relief));
            goes_to(&mut sectors[broken], |number| starts[number]);
            goes_on(now + 11 * DAY, &mut refits, &mut sectors);
            prop_assert!(refits.is_empty());
        }
    }
}
