//! Many Sectors next to each other. Between two meetings of theirs, each is calculated for itself, on
//! whichever core has nothing to do. They always meet at the same steps and in the same order, so the
//! same seed always gives the same War.

use std::num::NonZero;
use std::sync::{Arc, LazyLock};
use std::thread;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::bearings::Bearings;
use crate::border::{Beyond, Prey};
use crate::crew::{Crew, Look, Shared};
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Alert, General, Land, Sector, SeededRandom, Side, Terrain};

/// How often neighbours learn where the others are, and Soviets can go over from one to the other.
pub(crate) const MEETS_EVERY: u64 = steps_in(60);
/// Sectors are neighbours if there is less than this between them, in metres.
const TOUCHES: f32 = 100.0;

/// All cores but the one that draws the game and calculates the player's own Sector.
static CREW: LazyLock<Arc<Crew>> = LazyLock::new(|| {
    let cores = thread::available_parallelism().map_or(1, NonZero::get);
    Arc::new(Crew::of(cores.saturating_sub(1).max(1)))
});

/// A Sector that the AI commands on both sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Quarter {
    sector: Sector,
    general: General,
}

/// Every Sector of the front except the player's.
#[derive(Debug)]
pub struct WholeFront {
    /// Where each Sector lies, the player's too.
    line: Vec<Bearings>,
    /// The player's is missing.
    quarters: Vec<Option<Arc<Shared<Quarter>>>>,
    /// Which Sectors are next to each other, and where the second lies on the map of the first.
    borders: Vec<(usize, usize, Bearings)>,
    /// Up to where every Sector has been calculated, or is being calculated now.
    next_meeting: u64,
    /// How the other Sectors stood when they last met.
    tally: Tally,
    crew: Arc<Crew>,
}

/// What a save holds of it.
#[derive(Deserialize)]
struct Saved {
    line: Vec<Bearings>,
    next_meeting: u64,
    quarters: Vec<Option<Quarter>>,
}

/// How many of the other Sectors are still fought over, and how many each side has won.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub fought_over: usize,
    pub held: usize,
    pub lost: usize,
}

impl Tally {
    fn of<'a>(sectors: impl Iterator<Item = &'a Sector>) -> Self {
        let mut tally = Self::default();
        for sector in sectors {
            let count = match sector.winner() {
                None => &mut tally.fought_over,
                Some(Side::Finns) => &mut tally.held,
                Some(Side::Soviets) => &mut tally.lost,
            };
            *count += 1;
        }
        tally
    }
}

impl Quarter {
    fn new(land: Land, seed: u64) -> Self {
        let mut sector = Sector::at(land, seed);
        let general = General::new(&mut sector);
        Self { sector, general }
    }

    /// Goes on up to this step, and begins a new day first if the last one is over. A Sector that a side
    /// has won stands still.
    fn goes_on(&mut self, until: u64) {
        let is_over = self.sector.ending().is_some();
        if is_over && self.sector.next_day() {
            self.general.plan_the_day(&mut self.sector);
            self.sector.forgets_all_but_the_last_day();
        }
        while self.sector.steps() < until && self.sector.ending().is_none() {
            if self.sector.step().contains(&Alert::ReportArrived) {
                self.general.reads(&mut self.sector);
            }
        }
    }
}

/// Everywhere along the edge of a Sector, on its own map.
fn edge() -> impl Iterator<Item = Point> {
    const APART: usize = 100;
    let (wide, deep) = (Terrain::WIDTH, Terrain::DEPTH);
    let at = |east: i32, north: i32| Point {
        east: east as f32,
        north: north as f32,
    };
    let along = (0..=wide).step_by(APART);
    let along = along.flat_map(move |east| [at(east, 0), at(east, deep)]);
    let up = (0..=deep).step_by(APART);
    along.chain(up.flat_map(move |north| [at(0, north), at(wide, north)]))
}

/// Whether the second Sector begins where the first ends.
fn are_neighbours(one: Bearings, other: Bearings) -> bool {
    let reaches = |one: Bearings, other: Bearings| {
        let bearings = one.seen_from(other);
        edge().any(|at| {
            let there = bearings.here(at);
            Terrain::inside(there).distance(there) < TOUCHES
        })
    };
    reaches(one, other) || reaches(other, one)
}

fn borders_of(line: &[Bearings]) -> Vec<(usize, usize, Bearings)> {
    let both = (0..line.len()).flat_map(|one| (0..line.len()).map(move |other| (one, other)));
    let next_to_each_other =
        both.filter(|(one, other)| one != other && are_neighbours(line[*one], line[*other]));
    next_to_each_other
        .map(|(one, other)| (one, other, line[other].seen_from(line[one])))
        .collect()
}

/// The ground of this Sector, which reaches a little into that of its neighbours.
fn land_of(borders: &[(usize, usize, Bearings)], number: usize) -> Land {
    let neighbours = borders.iter().filter(|(one, ..)| *one == number);
    let neighbours: Vec<_> = neighbours
        .map(|(.., bearings)| (*bearings, Land::summa()))
        .collect();
    Land::summa().beside(&neighbours)
}

impl WholeFront {
    /// So many copies of Summa, each to the east of the one before.
    pub fn side_by_side(copies: usize) -> Vec<Bearings> {
        let place = |number| Bearings {
            east: number as i32 * Terrain::WIDTH,
            ..Bearings::default()
        };
        (0..copies).map(place).collect()
    }

    /// Sectors that lie like this. One of them can be the player's own, which isn't in here.
    pub fn new(seed: u64, line: &[Bearings], own: Option<usize>) -> Self {
        Self::with(seed, line, own, Arc::clone(&CREW))
    }

    fn with(seed: u64, line: &[Bearings], own: Option<usize>, crew: Arc<Crew>) -> Self {
        let borders = borders_of(line);
        let mut random = SeededRandom::new(seed);
        let quarters = (0..line.len()).map(|number| {
            let seed = random.next_u64();
            let is_there = Some(number) != own;
            is_there.then(|| Quarter::new(land_of(&borders, number), seed))
        });
        let quarters = quarters.collect();
        Self::of(line.to_vec(), 0, quarters, crew)
    }

    fn of(
        line: Vec<Bearings>,
        next_meeting: u64,
        quarters: Vec<Option<Quarter>>,
        crew: Arc<Crew>,
    ) -> Self {
        let shared = |quarter: Option<Quarter>| quarter.map(|it| Arc::new(Shared::new(it)));
        Self {
            borders: borders_of(&line),
            line,
            next_meeting,
            tally: Tally::of(quarters.iter().flatten().map(|quarter| &quarter.sector)),
            quarters: quarters.into_iter().map(shared).collect(),
            crew,
        }
    }

    pub(crate) fn land(&self, number: usize) -> Land {
        land_of(&self.borders, number)
    }

    /// How many Sectors there are, with the player's.
    pub fn sectors(&self) -> usize {
        self.line.len()
    }

    /// Follows the player's Sector, which has just taken a step. The others are always calculated up to
    /// the next meeting while it is still on its way there.
    pub(crate) fn go_along(&mut self, own: &mut Sector) {
        if own.steps() == self.next_meeting {
            self.meet(Some(own));
            self.set_out();
        }
    }

    /// Has every Sector go on up to this step or a little further, if none of them is the player's.
    pub fn go_on(&mut self, until: u64) {
        while self.next_meeting < until {
            self.meet(None);
            self.set_out();
        }
    }

    fn set_out(&mut self) {
        self.next_meeting += MEETS_EVERY;
        let until = self.next_meeting;
        for quarter in self.quarters.iter().flatten() {
            quarter.is_worked_on(&self.crew, move |quarter| quarter.goes_on(until));
        }
    }

    fn all(&self) -> Vec<Option<Look<'_, Quarter>>> {
        let quarters = self.quarters.iter();
        quarters.map(|it| it.as_deref().map(Shared::look)).collect()
    }

    /// Neighbours look at each other across their borders, and Soviets go over to where they belong.
    fn meet(&mut self, own: Option<&mut Sector>) {
        self.tally = self.meets(own);
    }

    /// Returns how the others stand now.
    fn meets(&self, own: Option<&mut Sector>) -> Tally {
        let mut quarters = self.all();
        let tally = Tally::of(quarters.iter().flatten().map(|quarter| &quarter.sector));
        let mut own = own;
        let mut sectors: Vec<&mut Sector> = quarters
            .iter_mut()
            .map(|quarter| match quarter {
                Some(quarter) => &mut quarter.sector,
                None => own.take().expect("only the player's Sector is missing"),
            })
            .collect();
        self.soviets_go_over(&mut sectors);
        let mut beyond = vec![Beyond::default(); sectors.len()];
        for (here, there, bearings) in &self.borders {
            // Whoever stands still doesn't look.
            if sectors[*here].winner().is_some() {
                continue;
            }
            let land = sectors[*here].land;
            sectors[*there].known_to(land, *bearings, &mut beyond[*here]);
        }
        for (sector, beyond) in sectors.into_iter().zip(beyond) {
            sector.beyond = beyond;
        }
        tally
    }

    fn soviets_go_over(&self, sectors: &mut [&mut Sector]) {
        let prey: Vec<Vec<Prey>> = sectors.iter().map(|sector| sector.prey()).collect();
        for (from, to, bearings) in &self.borders {
            // Whoever has won or lost stands still.
            if [from, to].iter().any(|it| sectors[**it].winner().is_some()) {
                continue;
            }
            let back = self.line[*from].seen_from(self.line[*to]);
            let going = sectors[*from].who_goes_over(&prey[*from], *bearings, &prey[*to]);
            for group in going {
                let gone = sectors[*from].goes_over(group, *to);
                sectors[*to].comes_over(*from, back, gone);
            }
        }
    }

    /// How the other Sectors stood when they last met, at most a minute ago.
    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// Shows one Sector to someone, unless it is the player's.
    pub fn look_at<T>(&self, number: usize, look: impl FnOnce(&Sector) -> T) -> Option<T> {
        let quarter = self.quarters[number].as_ref()?.look();
        Some(look(&quarter.sector))
    }
}

impl Clone for WholeFront {
    fn clone(&self) -> Self {
        let quarters = self.all().into_iter();
        let quarters = quarters.map(|it| it.map(|quarter| Quarter::clone(&quarter)));
        let crew = Arc::clone(&self.crew);
        Self::of(
            self.line.clone(),
            self.next_meeting,
            quarters.collect(),
            crew,
        )
    }
}

impl PartialEq for WholeFront {
    fn eq(&self, other: &Self) -> bool {
        let both = self.all().into_iter().zip(other.all());
        (&self.line, self.next_meeting) == (&other.line, other.next_meeting)
            && both
                .into_iter()
                .all(|(one, other)| one.as_deref() == other.as_deref())
    }
}

/// A save leaves out what has happened in the other Sectors, which would make it far too large. Everything
/// that goes on there now is in it.
impl Serialize for WholeFront {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut quarters = self.all();
        let histories: Vec<_> = quarters
            .iter_mut()
            .flatten()
            .map(|quarter| quarter.sector.trace.puts_away())
            .collect();
        let mut save = to.serialize_struct("WholeFront", 3)?;
        save.serialize_field("line", &self.line)?;
        save.serialize_field("next_meeting", &self.next_meeting)?;
        let plain: Vec<Option<&Quarter>> = quarters.iter().map(Option::as_deref).collect();
        let saved = save.serialize_field("quarters", &plain);
        for (quarter, history) in quarters.iter_mut().flatten().zip(histories) {
            quarter.sector.trace.takes_back(history);
        }
        saved?;
        save.end()
    }
}

impl<'de> Deserialize<'de> for WholeFront {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let Saved {
            line,
            next_meeting,
            quarters,
        } = Saved::deserialize(from)?;
        Ok(Self::of(line, next_meeting, quarters, Arc::clone(&CREW)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::soviets::Doing;
    use crate::war::steps_in;
    use crate::{Front, Post, Unit, What, Who};

    fn crew(cores: usize) -> Arc<Crew> {
        Arc::new(Crew::of(cores))
    }

    fn front(seed: u64, copies: usize, cores: usize) -> WholeFront {
        WholeFront::with(seed, &WholeFront::side_by_side(copies), None, crew(cores))
    }

    fn change<T>(front: &WholeFront, number: usize, change: impl FnOnce(&mut Sector) -> T) -> T {
        change(&mut front.quarters[number].as_ref().unwrap().look().sector)
    }

    fn at(east: f32, north: f32) -> Point {
        Point { east, north }
    }

    /// Has a group of the first Sector attack at the border, with a platoon of the second just behind it.
    fn meet_at_the_border(front: &WholeFront) -> usize {
        change(front, 1, |sector| {
            sector.units[0].platoons[0].at = at(250.0, 2_500.0);
        });
        change(front, 0, |sector| {
            let group = &mut sector.army.groups[0];
            assert!(group.men > 0);
            group.at = at(Terrain::WIDTH as f32 - 50.0, 2_300.0);
            (group.doing, group.fights, group.is_busy) = (Doing::Attacking, false, false);
            group.men
        })
    }

    fn has(sector: &Sector, wanted: impl Fn(What) -> bool) -> bool {
        sector.trace().all().any(|(_, it)| wanted(it.what))
    }

    #[test]
    fn only_sectors_next_to_each_other_are_neighbours() {
        let pairs = |line: &[Bearings]| {
            let borders = borders_of(line).into_iter();
            borders
                .map(|(one, other, _)| (one, other))
                .collect::<Vec<_>>()
        };
        let mut line = WholeFront::side_by_side(3);
        assert_eq!(pairs(&line), [(0, 1), (1, 0), (1, 2), (2, 1)]);
        line[1].north += Terrain::DEPTH + 200;
        assert!(pairs(&line).is_empty());
        // One that faces east lies east of its south-western corner, and south of it.
        let faces_east = Bearings {
            east: Terrain::WIDTH,
            north: Terrain::DEPTH,
            turned: 90,
        };
        assert_eq!(pairs(&[line[0], faces_east]), [(0, 1), (1, 0)]);
        let faces_west = Bearings {
            turned: 270,
            east: Terrain::WIDTH + Terrain::DEPTH + 200,
            north: 0,
        };
        assert!(pairs(&[line[0], faces_west]).is_empty());
    }

    #[test]
    fn soviets_go_over_to_the_finns_of_the_next_sector_and_fight_there() {
        let mut front = front(5, 2, 2);
        let men = meet_at_the_border(&front);
        let before = change(&front, 1, |sector| sector.army.groups.len());
        front.go_on(1);
        assert!(change(&front, 0, |sector| has(sector, |it| it
            == What::GoesOver(1))));
        let new = change(&front, 1, |sector| {
            assert!(has(sector, |it| matches!(
                it,
                What::ComesOver { from: 0, .. }
            )));
            assert_eq!(sector.army.groups[before].men, men);
            before
        });
        front.go_on(steps_in(30 * 60));
        let fights =
            |it| matches!(it, What::IsAttacked { by, .. } | What::Attacks(by) if by == new);
        assert!(change(&front, 1, |sector| has(sector, fights)));
    }

    #[test]
    fn the_same_seed_gives_the_same_war_on_any_number_of_cores() {
        let played = |cores, seed| {
            let mut front = front(seed, 3, cores);
            meet_at_the_border(&front);
            front.go_on(steps_in(60 * 60));
            front
        };
        let one = played(1, 6);
        assert!(one == played(4, 6));
        assert!(one != played(1, 7));
    }

    #[test]
    fn a_saved_front_goes_on_as_it_was_without_its_history() {
        let mut front = front(8, 2, 2);
        meet_at_the_border(&front);
        front.go_on(steps_in(20 * 60));
        let known = change(&front, 0, |sector| sector.trace().all().count());
        let text = serde_json::to_string(&front).unwrap();
        assert_eq!(
            change(&front, 0, |sector| sector.trace().all().count()),
            known
        );
        assert!(known > 0);
        let mut loaded: WholeFront = serde_json::from_str(&text).unwrap();
        assert_eq!(change(&loaded, 0, |sector| sector.trace().all().count()), 0);
        for front in [&mut front, &mut loaded] {
            front.go_on(steps_in(60 * 60));
        }
        for number in 0..2 {
            // The numbers of new events differ. Where men are and what they do is the same.
            let now = |front: &WholeFront| {
                change(front, number, |sector| {
                    let platoons = sector.units.iter().flat_map(Unit::platoons).cloned();
                    (sector.army.clone(), platoons.collect::<Vec<_>>())
                })
            };
            assert!(now(&front) == now(&loaded));
        }
    }

    #[test]
    fn a_sector_that_is_won_stands_still() {
        let mut front = front(9, 2, 2);
        meet_at_the_border(&front);
        change(&front, 1, |sector| {
            sector.command(crate::SectorCommand::Surrender)
        });
        assert!(change(&front, 1, |sector| sector.winner().is_some()));
        let before = change(&front, 1, |sector| sector.clone());
        front.go_on(steps_in(10 * 60));
        assert!(before == change(&front, 1, |sector| sector.clone()));
        assert!(!change(&front, 0, |sector| has(sector, |it| matches!(
            it,
            What::GoesOver(_)
        ))));
        let tally = Tally {
            fought_over: 1,
            held: 0,
            lost: 1,
        };
        assert_eq!(front.tally(), tally);
    }

    #[test]
    fn the_others_keep_up_with_the_player() {
        let line = WholeFront::side_by_side(3);
        let mut front = Front::of_many(10, Post::BranchGeneral, &line, 1);
        let steps = |front: &Front, number| {
            let others = front.other_sectors().unwrap();
            others.look_at(number, Sector::steps)
        };
        assert_eq!(steps(&front, 1), None);
        for _ in 0..3 * MEETS_EVERY / 2 {
            front.step();
        }
        for number in [0, 2] {
            assert_eq!(steps(&front, number), Some(2 * MEETS_EVERY));
        }
        assert_eq!(front.other_sectors().unwrap().sectors(), 3);
        assert_eq!(front.other_sectors().unwrap().tally().fought_over, 2);
    }

    #[test]
    fn a_whole_front_remembers_its_last_day() {
        let mut sector = Sector::at(Land::summa(), 11);
        let day = steps_in(24 * 60 * 60);
        let because = sector.trace.happens(day - 1, Who::General, What::Plans, []);
        sector
            .trace
            .happens(day, Who::General, What::Plans, [because]);
        sector.steps = 2 * day;
        sector.forgets_all_but_the_last_day();
        assert_eq!(sector.trace().all().count(), 1);
    }
}
