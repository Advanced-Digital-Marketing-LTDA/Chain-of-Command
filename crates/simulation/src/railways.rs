//! Supply comes by train. What reaches the national depots each day is what really did, and trains take it
//! from there to the station closest to each division, over single tracks that only hold so many of them.
//! Shells, raiders and whoever goes back cut the tracks and the roads, and repair crews mend them. Both sides
//! follow the same rules.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::air::CUTS_WITHIN;
use crate::closed_ways::{self, CLOSES_WITHIN};
use crate::convoys::weight;
use crate::day::{DAY, HOUR};
use crate::engineers::{Broken as WhatIsBroken, Progress, Repair, WaitsFor};
use crate::gang::{Conditions, Gang};
use crate::gun_positions::{LONG_GUNS_REACH, reaches};
use crate::isthmus::Isthmus;
use crate::points::Side;
use crate::sector::{Mission, Sector};
use crate::supply::{Books, Good, Goods, shared_out};
use crate::terrain::{Point, along};
use crate::unit::Unit;
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Land, Place, SeededRandom};

const FILE: &str = include_str!("../sectors/railways.json");

/// What a train takes, in kg, and how fast it goes, in metres a second. Lorries that go on from the last
/// station are slower.
const TRAIN_CARRIES: f32 = 300_000.0;
const TRAIN_GOES: f32 = 7.0;
const LORRIES_GO: f32 = 3.5;
/// How long it takes to load a train and to unload it. A station unloads one at a time.
const LOADS_FOR: u64 = 3 * HOUR;
const UNLOADS_FOR: u64 = 2 * HOUR;
/// How many trains each side has, Finns first: 24 and 40 for the Isthmus, and for the rest of the border as many
/// for each battalion there. It gets one a day for those that it lost.
const TRAINS: [usize; 2] = [34, 56];
/// Finland could send 44 trains a day to the Isthmus and back, and the Soviet Union 36. That is one this
/// often in each direction, on each of three Finnish and two Soviet lines.
const ONE_EVERY: [u64; 2] = [steps_in(98 * 60), steps_in(80 * 60)];
/// A train stops this far before a cut, in metres, and one this close to where the track is cut is lost.
const STOPS_BEFORE: f32 = 500.0;
const IS_HIT_WITHIN: f32 = 300.0;
/// A station holds as much as a division gets in so many days, which lasts longer without a great battle. The
/// rest waits at the national depot.
const DAYS_AT_A_STATION: f32 = 1.0;
/// A train goes once so much of any good that a division gets in a day is missing there, or if new men have
/// waited for a day.
const WORTH_A_TRAIN: f32 = 0.5;
/// A loaded train that waits for longer than this has to do so because the railway is full.
const IS_FULL_AFTER: u64 = 4 * HOUR;

/// The Staff has the supplies come elsewhere only if that is this much closer, in metres, or once the
/// railway has been cut for this long.
const WORTH_A_MOVE: f32 = 3_000.0;
/// How far from its men a station of another division may be.
const FETCHES_WITHIN: f32 = 60_000.0;
const WAITS_FOR_REPAIRS: u64 = DAY;

/// Repair crews of each division on each side, how fast they get around, in metres a second, and how far
/// away they work, in metres.
const CREWS: usize = 2;
/// How many men there are in each, and the chance that one of them falls when shells or bombs hit the place where
/// they work.
const CREW: usize = 50;
const FALLS: f32 = 0.05;
/// The general of a division hears of every cut this close to Headquarters, in metres.
const CONCERNS_WITHIN: f32 = 20_000.0;
const CREWS_GO: f32 = 4.0;
const WORK_WITHIN: f32 = 40_000.0;
/// They don't work this close to enemies.
const ENEMIES_WITHIN: f32 = 600.0;
/// Whoever orders a repair means the cut closest to that place, if it is this close.
const MEANT_WITHIN: f32 = 1_500.0;

/// There is only one cut within so many metres.
const CUTS_APART: f32 = 1_000.0;
/// Men this close to a track or a road of the enemy can cut it, with this chance for each minute.
const CUT_WITHIN: f32 = 200.0;
/// Lorries go straight from one stop to the next in the calculation, and by the roads this close to that line
/// in the War, in metres.
const LORRIES_WITHIN: f32 = 1_500.0;
const IS_BLOWN_UP: f32 = 0.1;
/// Chance that a shelling cuts the track that it is aimed at, for each minute.
const IS_SHELLED: f32 = 0.2;
/// Those who go back blow up the track this far from the station that they leave.
const BLOWN_UP_FROM: f32 = 600.0;
/// How often the long Soviet guns fire at a railway behind the front, how many shells they use, and how often that
/// cuts it.
const FIRE_AGAIN_AFTER: f32 = 16.0 * 60.0;
const SHELLS_AT_A_TRACK: u64 = 100;
const LONG_GUNS_HIT: f32 = 0.5;

/// What has cut a railway or a road.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Cut {
    Shells,
    Bombs,
    /// Men who have come close to it.
    Raiders,
    /// Whoever had it before has blown it up and left.
    Retreat,
    /// The enemy holds a station on the way.
    Taken,
}

impl Cut {
    /// How long a crew works on it.
    fn takes(self) -> u64 {
        match self {
            Self::Shells | Self::Bombs => 3 * HOUR,
            Self::Raiders => 8 * HOUR,
            Self::Retreat | Self::Taken => 24 * HOUR,
        }
    }
}

/// Where the supplies of a division don't get through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineCut {
    pub at: Place,
    pub by: Cut,
    pub since: u64,
    /// When the crew on its way to it, or at work there, should be done.
    pub mended_at: Option<u64>,
}

/// What a division hears about its trains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RailNews {
    /// Trains that have come since the last Supply Report, and those that were lost.
    pub came: usize,
    pub lost: usize,
    pub goods_lost: Goods,
    pub men_lost: usize,
    /// What trains are bringing now, and how many of them stand before a cut.
    pub on_the_way: Goods,
    pub men_on_the_way: usize,
    pub waiting: usize,
    /// Whether goods wait at the national depot because there is no room on the railway.
    pub is_full: bool,
    pub cut: Option<LineCut>,
}

#[derive(Deserialize)]
struct Drawn {
    stops: Vec<DrawnStop>,
    lines: Vec<DrawnLine>,
}

#[derive(Deserialize)]
struct DrawnStop {
    name: String,
    at: Place,
    always: Side,
    #[serde(default)]
    is_depot: bool,
}

#[derive(Deserialize)]
struct DrawnLine {
    /// Which of the railways on the maps of the Isthmus it is.
    track: Option<usize>,
    /// Where it runs from its first stop to its last one, if it only has two. Whatever has neither goes
    /// straight from one stop to the next.
    way: Option<Vec<Place>>,
    #[serde(default)]
    is_road: bool,
    stops: Vec<String>,
}

/// A station, or a place where lorries take the supplies of a division.
#[derive(Debug)]
struct Stop {
    name: String,
    at: Point,
    /// Whose it is, if nobody can take it.
    always: Option<Side>,
    is_depot: bool,
}

/// The track or road from one stop to the next.
#[derive(Debug)]
struct Section {
    ends: [usize; 2],
    way: Vec<Point>,
    long: f32,
    is_road: bool,
    /// The Strategic Points that it runs past, and from where to where, in metres along it. Whoever holds one of
    /// them closes this stretch to the other side.
    past: Vec<(Point, [f32; 2])>,
}

/// Every railway that brings supplies to the front.
#[derive(Debug)]
struct Network {
    stops: Vec<Stop>,
    sections: Vec<Section>,
    /// Which tracks are in or next to each square.
    squares: HashMap<(i32, i32), Vec<usize>>,
}

const SQUARE: f32 = 500.0;

fn square(at: Point) -> (i32, i32) {
    let square = |metres: f32| (metres / SQUARE).floor() as i32;
    (square(at.east), square(at.north))
}

/// From where to where a way is this close to a point, in metres along it.
fn stretch_by(way: &[Point], point: Point, within: f32) -> Option<[f32; 2]> {
    let (mut gone, mut stretch) = (0.0, None);
    for leg in way.windows(2) {
        let long = leg[0].distance(leg[1]);
        let (nearest, _) = along(leg, point);
        let away = point_on(leg, nearest).distance(point);
        if away <= within && long > 0.0 {
            // A leg goes into the circle and out of it at the same distance from where it is closest. That can be
            // one of its ends.
            let (east, north) = (
                (leg[1].east - leg[0].east) / long,
                (leg[1].north - leg[0].north) / long,
            );
            let foot = (point.east - leg[0].east) * east + (point.north - leg[0].north) * north;
            let aside = (point.north - leg[0].north) * east - (point.east - leg[0].east) * north;
            let half = (within * within - aside * aside).max(0.0).sqrt();
            let [first, last] = [foot - half, foot + half].map(|it| gone + it.clamp(0.0, long));
            let [from, to] = stretch.unwrap_or([first, last]);
            stretch = Some([from.min(first), to.max(last)]);
        }
        gone += long;
    }
    stretch
}

fn length(way: &[Point]) -> f32 {
    way.windows(2).map(|leg| leg[0].distance(leg[1])).sum()
}

/// So many metres along this way.
fn point_on(way: &[Point], metres: f32) -> Point {
    let mut left = metres;
    for leg in way.windows(2) {
        let long = leg[0].distance(leg[1]);
        if left <= long {
            return leg[0].towards(leg[1], (left / long.max(1.0)).clamp(0.0, 1.0));
        }
        left -= long;
    }
    way[way.len() - 1]
}

/// The part of a line from one of its points to another, in this direction.
fn part_of(line: &[Point], from: Point, to: Point) -> Vec<Point> {
    let (a, b) = (along(line, from).0, along(line, to).0);
    let (low, high) = (a.min(b), a.max(b));
    let mut gone = 0.0;
    let mut way = vec![point_on(line, low)];
    for leg in line.windows(2) {
        gone += leg[0].distance(leg[1]);
        if gone > low && gone < high {
            way.push(leg[1]);
        }
    }
    way.push(point_on(line, high));
    if a > b {
        way.reverse();
    }
    way
}

impl Network {
    /// Every stretch of each section that is closed to a side, one for each place that the enemy holds.
    fn closed_to(&self, side: Side, points: &[(Point, Side)]) -> Vec<Vec<[f32; 2]>> {
        let is_closed = |at: Point| points.contains(&(at, side.other()));
        let stretches = |section: &Section| {
            let past = section.past.iter().filter(|(at, _)| is_closed(*at));
            past.map(|(_, stretch)| *stretch).collect()
        };
        self.sections.iter().map(stretches).collect()
    }

    fn get() -> &'static Self {
        static NETWORK: LazyLock<Network> = LazyLock::new(Network::draw);
        &NETWORK
    }

    fn draw() -> Self {
        let drawn: Drawn = serde_json::from_str(FILE).expect("the railways can be read");
        let mut names: Vec<String> = Vec::new();
        let mut stops: Vec<Stop> = Vec::new();
        for stop in drawn.stops {
            names.push(stop.name.clone());
            stops.push(Stop {
                name: stop.name,
                at: stop.at.into(),
                always: Some(stop.always),
                is_depot: stop.is_depot,
            });
        }
        for name in drawn.lines.iter().flat_map(|line| &line.stops) {
            if names.contains(name) {
                continue;
            }
            let mut points = Land::whole_war().iter().flat_map(|it| &it.points);
            let point = points.find(|point| point.name == *name);
            names.push(name.clone());
            stops.push(Stop {
                name: name.clone(),
                at: point.expect("it is a Strategic Point").place.into(),
                always: None,
                is_depot: false,
            });
        }
        let number = |name: &String| {
            let mut all = names.iter();
            all.position(|it| it == name).expect("it was just added")
        };
        let lands = Land::whole_war().iter();
        let points = lands
            .flat_map(|land| land.lines())
            .flat_map(|it| &it.setting().points);
        let mut points: Vec<Place> = points.map(|it| it.place).collect();
        points.sort_unstable_by_key(|it| (it.east, it.north));
        points.dedup();
        let mut sections = Vec::new();
        for line in &drawn.lines {
            for two in line.stops.windows(2) {
                let ends = [number(&two[0]), number(&two[1])];
                let [from, to] = ends.map(|end| stops[end].at);
                let way = match (line.track, &line.way) {
                    (Some(track), _) => part_of(&Isthmus::get().railways_in(0)[track], from, to),
                    (None, Some(way)) => way.iter().map(|at| (*at).into()).collect(),
                    (None, None) => vec![from, to],
                };
                let past = points.iter().filter_map(|at| {
                    let at = Point::from(*at);
                    Some((at, stretch_by(&way, at, CLOSES_WITHIN)?))
                });
                sections.push(Section {
                    ends,
                    long: length(&way),
                    past: past.collect(),
                    way,
                    is_road: line.is_road,
                });
            }
        }
        let mut squares: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (number, section) in sections.iter().enumerate().filter(|(_, it)| !it.is_road) {
            for piece in 0..=(section.long / (SQUARE / 2.0)) as usize {
                let (east, north) = square(point_on(&section.way, piece as f32 * SQUARE / 2.0));
                for (e, n) in [-1, 0, 1]
                    .into_iter()
                    .flat_map(|e| [-1, 0, 1].map(|n| (e, n)))
                {
                    let near = squares.entry((east + e, north + n)).or_default();
                    if !near.contains(&number) {
                        near.push(number);
                    }
                }
            }
        }
        Self {
            stops,
            sections,
            squares,
        }
    }

    fn stop_at(&self, at: Point) -> Option<usize> {
        self.stops.iter().position(|stop| stop.at == at)
    }

    /// The track that is this close to a place, up to half a square, and how far along it that is.
    fn track_near(&self, at: Point, within: f32) -> Option<(usize, f32)> {
        let near = self.squares.get(&square(at))?.iter();
        let near = near.map(|section| (*section, along(&self.sections[*section].way, at)));
        let nearest = near.min_by(|(_, a), (_, b)| a.1.total_cmp(&b.1));
        let (section, (metres, away)) = nearest?;
        (away <= within).then_some((section, metres))
    }

    /// The lorries' way that goes by this place, and how far along it that is.
    fn lorries_by(&self, at: Point) -> Option<(usize, f32)> {
        let ways = self
            .sections
            .iter()
            .enumerate()
            .filter(|(_, it)| it.is_road);
        let ways = ways.map(|(number, it)| (number, along(&it.way, at)));
        let nearest = ways.min_by(|(_, a), (_, b)| a.1.total_cmp(&b.1));
        let (section, (metres, away)) = nearest?;
        (away <= LORRIES_WITHIN).then_some((section, metres))
    }
}

impl Section {
    fn other_end(&self, end: usize) -> usize {
        self.ends[usize::from(self.ends[0] == end)]
    }

    /// How far from this end a place is that is so far along the section.
    fn from(&self, end: usize, metres: f32) -> f32 {
        if self.ends[0] == end {
            metres
        } else {
            self.long - metres
        }
    }

    /// The stop that is closer to a place so far along it.
    fn nearest_end(&self, metres: f32) -> usize {
        self.ends[usize::from(metres > self.long / 2.0)]
    }

    fn pace(&self) -> f32 {
        if self.is_road { LORRIES_GO } else { TRAIN_GOES }
    }
}

/// A place where nothing gets through.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Broken {
    number: u64,
    at: Point,
    /// The railway or the lorries' way that it is on, and how far along it. Any other road, if none.
    on: Option<(usize, f32)>,
    is_road: bool,
    /// Who holds it.
    side: Side,
    by: Cut,
    since: u64,
    /// How many steps of work are left for a full crew.
    left: f32,
}

/// Men who mend railways and roads for a division.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Crew {
    side: Side,
    division: usize,
    at: Point,
    job: Option<u64>,
    gang: Gang,
    /// How many have fallen since their division last heard of them.
    fallen: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Where {
    At(usize),
    /// So many metres from the stop that it has left.
    On {
        section: usize,
        from: usize,
        gone: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Doing {
    Loading(u64),
    Travelling,
    Unloading(u64),
}

/// A train, or the lorries that take its cargo on from the last station.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Train {
    side: Side,
    /// Whom it is for. One that is empty goes back to a national depot.
    division: Option<usize>,
    goods: Goods,
    men: usize,
    place: Where,
    doing: Doing,
    /// Whether it stands before a cut.
    waits: bool,
}

/// How the supplies of a division come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Line {
    /// The stop where trains unload for it.
    railhead: Option<usize>,
    cut: Option<LineCut>,
    /// What waits at the national depot, and when the last train for it was loaded there.
    goods: Goods,
    men: usize,
    last_at: u64,
}

/// Everything on the railways, and what waits for a train.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Railways {
    random: SeededRandom,
    /// The minute that it is.
    now: u64,
    /// Who holds each Strategic Point, for each division.
    held: Vec<(Point, Side)>,
    /// Who holds each stop.
    holders: Vec<Side>,
    /// For each side and each section, from where to where a place that the enemy holds closes it, in metres from
    /// its first end.
    closed: [Vec<Vec<[f32; 2]>>; 2],
    broken: Vec<Broken>,
    next_number: u64,
    /// When the next train can enter each section, from its first end and from the other one.
    free_at: Vec<[u64; 2]>,
    trains: Vec<Train>,
    /// How many each side has now.
    has: [usize; 2],
    crews: Vec<Crew>,
    /// For each side, and each division.
    lines: [Vec<Line>; 2],
    /// Whether anything has changed since someone last looked for where the lines are cut.
    has_changed: bool,
    /// What the divisions haven't got yet, or never will.
    books: [Books; 2],
}

const SIDES: [Side; 2] = [Side::Finns, Side::Soviets];

/// Where everyone is who can cut a line or stop a repair crew, Finns first.
struct Everyone([Vec<Point>; 2]);

impl Everyone {
    fn of(sectors: &[&mut Sector]) -> Self {
        let units = sectors.iter().flat_map(|it| &it.units);
        let platoons = units.flat_map(Unit::platoons);
        let platoons = platoons.filter(|it| it.men > 0 && !it.flees);
        let groups = sectors.iter().flat_map(|it| &it.army.groups);
        let groups = groups.filter(|it| it.is_there() && !it.is_retreating());
        Self([
            platoons.map(|it| it.at).collect(),
            groups.map(|it| it.at).collect(),
        ])
    }

    fn has_enemies_of(&self, side: Side, at: Point) -> bool {
        let mut enemies = self.0[side.other() as usize].iter();
        enemies.any(|it| it.is_within(ENEMIES_WITHIN, at))
    }
}

impl Railways {
    pub(crate) fn new(seed: u64) -> Self {
        let network = Network::get();
        Self {
            random: SeededRandom::new(seed),
            now: 0,
            held: Vec::new(),
            holders: Vec::new(),
            closed: Default::default(),
            broken: Vec::new(),
            next_number: 0,
            free_at: vec![[0; 2]; network.sections.len()],
            trains: Vec::new(),
            has: TRAINS,
            crews: Vec::new(),
            lines: [Vec::new(), Vec::new()],
            has_changed: true,
            books: [Books::default(); 2],
        }
    }

    /// A minute goes by, at the end of which all Sectors have met.
    /// What comes for the Finns is shared out by how much each division `weighs`.
    pub(crate) fn go_on(
        &mut self,
        now: u64,
        sectors: &mut [&mut Sector],
        weighs: impl Fn(usize, Land) -> usize,
    ) {
        self.now = now;
        self.divisions_are_counted(sectors);
        let everyone = Everyone::of(sectors);
        self.stops_change_hands(sectors);
        self.lines_are_attacked(now, sectors, &everyone);
        self.crews_go_on(sectors, &everyone);
        if now.is_multiple_of(HOUR) {
            self.crews_get_men(sectors);
        }
        if now.is_multiple_of(DAY) {
            self.a_day_comes(sectors, weighs);
        }
        if now.is_multiple_of(HOUR) || self.has_changed {
            self.railheads_are_chosen(now, sectors);
            self.has_changed = false;
        }
        self.trains_go_on(now, sectors);
        self.trains_are_loaded(now, sectors);
        self.divisions_hear(now, sectors);
    }

    fn divisions_are_counted(&mut self, sectors: &[&mut Sector]) {
        for (division, sector) in sectors.iter().enumerate().skip(self.lines[0].len()) {
            for side in SIDES {
                let station = sector.convoys.station(side);
                self.lines[side as usize].push(Line {
                    railhead: station.and_then(|at| Network::get().stop_at(at)),
                    ..Line::default()
                });
                let crew = Crew {
                    side,
                    division,
                    at: sector.middle_of(side),
                    job: None,
                    gang: Gang::of(CREW, CREW),
                    fallen: 0,
                };
                self.crews.extend([crew; CREWS]);
            }
            self.has_changed = true;
        }
    }

    /// A stop belongs to whoever holds the nearest Strategic Point. Those who leave one cut the tracks to it.
    fn stops_change_hands(&mut self, sectors: &mut [&mut Sector]) {
        let network = Network::get();
        let points: Vec<(Point, Side)> = sectors
            .iter()
            .flat_map(|it| it.holders.each())
            .map(|(point, side)| (point.place.into(), side))
            .collect();
        if points == self.held {
            return;
        }
        let holder = |stop: &Stop| {
            let away = |(at, _): &&(Point, Side)| at.distance(stop.at);
            let nearest = points.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
            stop.always.unwrap_or(nearest.expect("there are some").1)
        };
        let holders: Vec<Side> = network.stops.iter().map(holder).collect();
        let closed = SIDES.map(|side| network.closed_to(side, &points));
        self.has_changed |= self.closed != closed;
        self.closed = closed;
        for sector in sectors.iter_mut() {
            let own: Vec<Point> = sector
                .holders
                .each()
                .map(|(it, _)| it.place.into())
                .collect();
            let ground = sector.land.setting().ground.extent();
            for side in SIDES {
                let others = points.iter().filter(|(at, holder)| {
                    *holder != side && !own.contains(at) && closed_ways::reaches(*at, ground)
                });
                let elsewhere: Vec<Point> = others.map(|(at, _)| *at).collect();
                sector.convoys.closed_elsewhere[side as usize] = elsewhere;
            }
        }
        self.held = points;
        let before = std::mem::replace(&mut self.holders, holders);
        let lost = before.iter().zip(&self.holders).enumerate();
        let lost = lost.filter(|(_, (before, now))| before != now);
        let lost: Vec<usize> = lost.map(|(stop, _)| stop).collect();
        self.has_changed |= !lost.is_empty() || before.is_empty();
        for stop in lost {
            for (number, section) in network.sections.iter().enumerate() {
                if section.ends.contains(&stop) && !section.is_road {
                    let from = BLOWN_UP_FROM.min(section.long / 2.0);
                    self.is_cut_at((number, section.from(stop, from)), Cut::Retreat);
                }
            }
        }
    }

    fn holder_on(&self, (section, metres): (usize, f32)) -> Side {
        self.holders[Network::get().sections[section].nearest_end(metres)]
    }

    /// Cuts a track, unless it is cut there already. Returns whether that is new.
    fn is_cut_at(&mut self, on: (usize, f32), by: Cut) -> bool {
        let (section, metres) = on;
        let at = point_on(&Network::get().sections[section].way, metres);
        if matches!(by, Cut::Shells | Cut::Bombs) {
            self.crews_are_hit(at);
        }
        self.breaks(at, Some(on), false, self.holder_on(on), by)
    }

    /// Cuts a road that this side holds, and with it the lorries' way that goes there.
    fn road_is_cut(&mut self, at: Point, side: Side) {
        let on = Network::get().lorries_by(at);
        let on = on.filter(|on| self.holder_on(*on) == side);
        self.breaks(at, on, true, side, Cut::Raiders);
    }

    /// Whoever works there takes the same shells and bombs as the track.
    fn crews_are_hit(&mut self, at: Point) {
        for crew in &mut self.crews {
            if crew.job.is_some() && crew.at.is_within(IS_HIT_WITHIN, at) {
                crew.fallen += crew.gang.is_hit(FALLS, &mut self.random);
            }
        }
    }

    /// Crews fill up with new men who wait for their division.
    fn crews_get_men(&mut self, sectors: &mut [&mut Sector]) {
        for (division, sector) in sectors.iter_mut().enumerate() {
            for side in SIDES {
                let its = |it: &&mut Crew| (it.side, it.division) == (side, division);
                let crews: Vec<&mut Crew> = self.crews.iter_mut().filter(its).collect();
                let replacements = match side {
                    Side::Finns => &mut sector.replacements,
                    Side::Soviets => &mut sector.army.replacements,
                };
                let mut men =
                    replacements.go_to_crews(crews.iter().map(|it| it.gang.lacks()).sum());
                for crew in crews {
                    men -= crew.gang.gets(men);
                }
            }
        }
    }

    fn breaks(
        &mut self,
        at: Point,
        on: Option<(usize, f32)>,
        is_road: bool,
        side: Side,
        by: Cut,
    ) -> bool {
        let section = |on: Option<(usize, f32)>| on.map(|(section, _)| section);
        let is_same =
            |it: &Broken| section(it.on) == section(on) && it.at.is_within(CUTS_APART, at);
        if self.broken.iter().any(is_same) {
            return false;
        }
        self.broken.push(Broken {
            number: self.next_number,
            at,
            on,
            is_road,
            side,
            by,
            since: self.now,
            left: by.takes() as f32,
        });
        self.next_number += 1;
        self.has_changed = true;
        true
    }

    fn lines_are_attacked(&mut self, now: u64, sectors: &mut [&mut Sector], everyone: &Everyone) {
        let network = Network::get();
        for side in SIDES {
            for at in &everyone.0[side.other() as usize] {
                let Some(on) = network.track_near(*at, CUT_WITHIN) else {
                    continue;
                };
                if self.holder_on(on) == side && self.random.chance(IS_BLOWN_UP) {
                    self.is_cut_at(on, Cut::Raiders);
                }
            }
        }
        for sector in sectors.iter_mut() {
            for (by, at) in sector.raiders() {
                if let Some(on) = network.track_near(at, CUT_WITHIN)
                    && self.holder_on(on) != by
                    && self.random.chance(IS_BLOWN_UP)
                {
                    self.is_cut_at(on, Cut::Raiders);
                }
                if sector.is_by_a_road_of_the_enemy(by, at, CUT_WITHIN)
                    && self.random.chance(IS_BLOWN_UP)
                {
                    self.road_is_cut(at, by.other());
                }
            }
            for mission in sector.guns.missions.iter().filter(|it| it.is_firing(now)) {
                if let Some(on) = network.track_near(mission.at.into(), Mission::REACH as f32)
                    && self.random.chance(IS_SHELLED)
                {
                    self.is_cut_at(on, Cut::Shells);
                }
            }
            if self.random.chance(1.0 / FIRE_AGAIN_AFTER) {
                self.long_guns_fire(sector);
            }
        }
    }

    /// Bombs have landed at these places, and cut every track that they hit. Returns whose was cut, once for each
    /// new cut.
    pub(crate) fn are_bombed(&mut self, craters: &[Point]) -> Vec<Side> {
        let mut cut = Vec::new();
        for at in craters {
            if let Some(on) = Network::get().track_near(*at, CUTS_WITHIN)
                && self.is_cut_at(on, Cut::Bombs)
            {
                cut.push(self.holder_on(on));
            }
        }
        cut
    }

    /// The long guns of the Soviets fire at a track of the Finns that they reach, if they have the shells.
    fn long_guns_fire(&mut self, sector: &mut Sector) {
        const APART: f32 = 500.0;
        let guns = sector.soviet_gun_positions();
        let tracks = Network::get().sections.iter().enumerate();
        let tracks = tracks.filter(|(_, it)| !it.is_road);
        let all = tracks.flat_map(|(number, section)| {
            let places = 0..=(section.long / APART) as usize;
            places.map(move |place| (number, place as f32 * APART))
        });
        let is_near = |(section, metres): &(usize, f32)| {
            let at = point_on(&Network::get().sections[*section].way, *metres);
            reaches(&guns, LONG_GUNS_REACH, at) && sector.land.is_behind_the_line(at)
        };
        let targets: Vec<(usize, f32)> = all
            .filter(|on| self.holder_on(*on) == Side::Finns)
            .filter(is_near)
            .collect();
        if targets.is_empty() || !sector.convoys.fires_a_barrage(SHELLS_AT_A_TRACK) {
            return;
        }
        let target = targets[self.random.pick(0..=targets.len() as u64 - 1) as usize];
        if self.random.chance(LONG_GUNS_HIT) {
            self.is_cut_at(target, Cut::Shells);
        }
    }

    /// Whose crews mend this.
    fn owner_of(&self, broken: &Broken, sectors: &[&mut Sector]) -> Side {
        broken.on.map_or_else(
            || {
                let points = sectors.iter().flat_map(|it| it.holders.each());
                let away = |place: Place| Point::from(place).distance(broken.at);
                let nearest =
                    points.min_by(|(a, _), (b, _)| away(a.place).total_cmp(&away(b.place)));
                nearest.expect("there are some").1
            },
            |on| self.holder_on(on),
        )
    }

    fn crews_go_on(&mut self, sectors: &mut [&mut Sector], everyone: &Everyone) {
        if self.broken.is_empty() {
            for crew in &mut self.crews {
                crew.job = None;
                crew.gang.rests(MEETS_EVERY);
            }
            return;
        }
        let owners = self.broken.iter().map(|it| self.owner_of(it, sectors));
        let owners: Vec<Side> = owners.collect();
        for (broken, owner) in self.broken.iter_mut().zip(owners) {
            broken.side = owner;
        }
        let can_work =
            |side: Side, it: &Broken| it.side == side && !everyone.has_enemies_of(side, it.at);
        let free: [Vec<bool>; 2] =
            SIDES.map(|side| self.broken.iter().map(|it| can_work(side, it)).collect());
        for number in 0..self.crews.len() {
            let crew = self.crews[number];
            let is_free = &free[crew.side as usize];
            let its = |job: u64| self.broken.iter().position(|it| it.number == job);
            let sector = &sectors[crew.division];
            let ordered = sector.mends_first(crew.side);
            let waits = crew.side == Side::Finns && sector.repairs_by_hand;
            let job = crew.job.and_then(its).filter(|it| is_free[*it]);
            let job = match (job, ordered) {
                // A new Order comes before what a crew has begun.
                (Some(job), None) => Some(job),
                _ => self.job_for(number, is_free, ordered),
            };
            let job = job.filter(|it| !waits || is_meant(ordered, &self.broken[*it]));
            self.crews[number].job = job.map(|it| self.broken[it].number);
            let Some(job) = job else {
                self.crews[number].gang.rests(MEETS_EVERY);
                continue;
            };
            let to = self.broken[job].at;
            let crew = &mut self.crews[number];
            let goes = CREWS_GO * (MEETS_EVERY / steps_in(1)) as f32;
            let away = crew.at.distance(to);
            if away > goes {
                crew.at = crew.at.towards(to, goes / away);
            } else {
                crew.at = to;
                let here = conditions(sector.land, to, self.now);
                self.broken[job].left -= crew.gang.works(MEETS_EVERY, here);
            }
        }
        let count = self.broken.len();
        for crew in &mut self.crews {
            let its = self.broken.iter().find(|it| Some(it.number) == crew.job);
            if its.is_some_and(|it| it.left <= 0.0) {
                crew.gang.craft.repairs_something();
            }
        }
        self.broken.retain(|it| it.left > 0.0);
        self.has_changed |= self.broken.len() < count;
    }

    /// The cut that a crew mends next: the one that its general means, or one on the way to its own
    /// division, or the closest one. No two crews go to the same.
    fn job_for(&self, number: usize, is_free: &[bool], ordered: Option<Place>) -> Option<usize> {
        let crew = &self.crews[number];
        let others = self.crews.iter().enumerate();
        let others = others.filter(|(other, it)| *other != number && it.side == crew.side);
        let taken: Vec<u64> = others.filter_map(|(_, it)| it.job).collect();
        let own = self.lines[crew.side as usize][crew.division].cut;
        let rank = |broken: &Broken| {
            let is_own = own.is_some_and(|it| it.at == Place::from(broken.at));
            match () {
                () if is_meant(ordered, broken) => 0,
                () if is_own => 1,
                () => 2,
            }
        };
        let all = self.broken.iter().enumerate();
        let all = all.filter(|(index, it)| {
            is_free[*index] && !taken.contains(&it.number) && crew.at.is_within(WORK_WITHIN, it.at)
        });
        let best = all.min_by(|(_, a), (_, b)| {
            let away = |it: &Broken| crew.at.distance(it.at);
            rank(a).cmp(&rank(b)).then(away(a).total_cmp(&away(b)))
        });
        best.map(|(index, _)| index)
    }

    /// The country sends what it really sent to each division, and new men, and trains for those that were
    /// lost. What the Finns get is split as the Supreme Commander wants it, and none of it is lost by that.
    fn a_day_comes(&mut self, sectors: &mut [&mut Sector], weighs: impl Fn(usize, Land) -> usize) {
        for side in SIDES {
            let has = &mut self.has[side as usize];
            *has = (*has + 1).min(TRAINS[side as usize]);
            let needs = sectors.iter().enumerate().map(|(number, sector)| {
                let weighs = match side {
                    Side::Finns => weighs(number, sector.land),
                    Side::Soviets => 1,
                };
                match sector.winner() {
                    Some(_) => (Goods::default(), 0),
                    None => (sector.needs_a_day(side), weighs),
                }
            });
            let gets = shared_out(&needs.collect::<Vec<_>>());
            let lines = self.lines[side as usize].iter_mut().zip(&mut *sectors);
            for ((line, sector), goods) in lines.zip(gets) {
                if sector.winner().is_some() {
                    continue;
                }
                line.goods += goods;
                self.books[side as usize].came += goods;
                if side == Side::Finns {
                    line.men += sector.replacements.those_sent();
                }
            }
        }
    }

    /// The fastest way for a train of this side, over stops that it holds and past nothing that the enemy holds, and
    /// how many seconds it takes. This
    /// says how much longer it takes over a section, or that nothing gets through there.
    fn way(
        &self,
        side: Side,
        from: usize,
        to: usize,
        delays: impl Fn(usize) -> Option<f32>,
    ) -> Option<(f32, Vec<usize>)> {
        let network = Network::get();
        let mut takes = vec![f32::INFINITY; network.stops.len()];
        let mut came_by: Vec<Option<usize>> = vec![None; network.stops.len()];
        let mut open: Vec<usize> = (0..network.stops.len())
            .filter(|stop| self.holders[*stop] == side || *stop == from)
            .collect();
        takes[from] = 0.0;
        loop {
            let nearest =
                (0..open.len()).min_by(|a, b| takes[open[*a]].total_cmp(&takes[open[*b]]));
            let here = open.swap_remove(nearest?);
            if takes[here].is_infinite() {
                return None;
            }
            if here == to {
                break;
            }
            for (number, section) in network.sections.iter().enumerate() {
                let next = section.other_end(here);
                let is_closed = !self.closed[side as usize][number].is_empty();
                if !section.ends.contains(&here) || !open.contains(&next) || is_closed {
                    continue;
                }
                let Some(delay) = delays(number) else {
                    continue;
                };
                let there = takes[here] + section.long / section.pace() + delay;
                if there < takes[next] {
                    takes[next] = there;
                    came_by[next] = Some(number);
                }
            }
        }
        let mut way = Vec::new();
        let mut at = to;
        while let Some(section) = came_by[at] {
            way.push(section);
            at = network.sections[section].other_end(at);
        }
        way.reverse();
        Some((takes[to], way))
    }

    fn cuts_on(&self, section: usize) -> impl Iterator<Item = &Broken> {
        let on = move |it: &&Broken| it.on.is_some_and(|(its, _)| its == section);
        self.broken.iter().filter(on)
    }

    fn whole_way(&self, side: Side, from: usize, to: usize) -> Option<(f32, Vec<usize>)> {
        self.way(side, from, to, |section| {
            self.cuts_on(section).next().is_none().then_some(0.0)
        })
    }

    /// The same, if every cut on the way is mended first. One that no crew goes to yet may take a day longer.
    fn way_through_cuts(&self, side: Side, from: usize, to: usize) -> Option<(f32, Vec<usize>)> {
        let seconds = |steps: u64| (steps / steps_in(1)) as f32;
        let has_crew = |broken: &Broken| self.crews.iter().any(|it| it.job == Some(broken.number));
        self.way(side, from, to, |section| {
            let takes = |it: &Broken| it.left as u64 + if has_crew(it) { HOUR } else { DAY };
            Some(self.cuts_on(section).map(|it| seconds(takes(it))).sum())
        })
    }

    /// The national depot that a stop is closest to, with the way from there.
    fn from_a_depot(
        side: Side,
        way: impl Fn(usize) -> Option<(f32, Vec<usize>)>,
    ) -> Option<(usize, f32, Vec<usize>)> {
        let stops = Network::get().stops.iter().enumerate();
        let depots = stops.filter(|(_, it)| it.is_depot && it.always == Some(side));
        let ways = depots.filter_map(|(depot, _)| {
            let (takes, way) = way(depot)?;
            Some((depot, takes, way))
        });
        ways.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Each division gets its supplies at the closest station that trains get to and that has an open way to its men,
    /// its own or one of another division nearby. The Staff waits a day for repairs before it moves everything.
    fn railheads_are_chosen(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let network = Network::get();
        for side in SIDES {
            let stations = sectors.iter().flat_map(|it| it.railheads(side));
            let mut stations: Vec<usize> = stations.filter_map(|at| network.stop_at(at)).collect();
            stations.sort_unstable();
            stations.dedup();
            let whole = |stop: &usize| {
                let way = Self::from_a_depot(side, |from| self.whole_way(side, from, *stop));
                way.is_some()
            };
            let whole: Vec<usize> = stations.iter().copied().filter(whole).collect();
            for (division, sector) in sectors.iter_mut().enumerate() {
                let men = sector.middle_of(side);
                let away = |stop: usize| network.stops[stop].at.distance(men);
                let line = self.lines[side as usize][division];
                let own: Vec<Point> = sector.railheads(side).collect();
                let is_near = |it: &usize| {
                    away(*it) <= FETCHES_WITHIN || own.contains(&network.stops[*it].at)
                };
                let mut near: Vec<usize> = whole.iter().copied().filter(is_near).collect();
                near.sort_by(|a, b| away(*a).total_cmp(&away(*b)));
                // The enemy can be between a station and the men. If that is so for all of them, trains unload at the
                // closest one, and the goods wait there until a way opens.
                let is_open = |stop: usize| sector.gets_supplies_from(side, network.stops[stop].at);
                let open = near.iter().copied().find(|it| is_open(*it));
                let nearest = open.or(near.first().copied());
                let cut = line
                    .railhead
                    .and_then(|it| self.cut_before(side, it, now, line.cut));
                let is_held = line.railhead.is_some_and(|it| stations.contains(&it));
                let stays = is_held
                    && match (cut, line.railhead, nearest) {
                        (Some(cut), ..) => {
                            nearest.is_none()
                                || cut.by != Cut::Taken && now < cut.since + WAITS_FOR_REPAIRS
                        }
                        (None, Some(at), Some(nearest)) => {
                            away(at) <= away(nearest) + WORTH_A_MOVE
                                && (open.is_none() || is_open(at))
                        }
                        (None, ..) => false,
                    };
                let railhead = if stays { line.railhead } else { nearest };
                let line = &mut self.lines[side as usize][division];
                if railhead != line.railhead {
                    let is_new = line.railhead.is_some();
                    line.railhead = railhead;
                    let station = railhead.map(|stop| network.stops[stop].at);
                    sector.convoys.comes_to(side, station);
                    if let Some(station) = station.filter(|_| is_new) {
                        sector.supplies_come_elsewhere_now(side, station);
                    }
                }
                // Whoever has no station left stays cut off until trains get to one again.
                let cut = match railhead {
                    Some(_) if !stays => None,
                    Some(_) => cut,
                    None => cut.or(line.cut),
                };
                let (was, is) = (line.cut, cut);
                line.cut = cut;
                match (was, is) {
                    (None, Some(cut)) => sector.line_is_cut(side, cut),
                    (Some(_), None) => sector.line_is_open(side),
                    _ => {}
                }
            }
        }
    }

    /// Where the way to this stop is cut, and since when. It can't be reached at all if the enemy holds a
    /// station on every way to it.
    fn cut_before(
        &self,
        side: Side,
        stop: usize,
        now: u64,
        before: Option<LineCut>,
    ) -> Option<LineCut> {
        let since = before.map_or(now, |it| it.since);
        let cut = |at: Point, by: Cut| LineCut {
            at: at.into(),
            by,
            since,
            mended_at: None,
        };
        let way = Self::from_a_depot(side, |from| self.way_through_cuts(side, from, stop));
        let Some((_, _, way)) = way else {
            return Some(cut(Network::get().stops[stop].at, Cut::Taken));
        };
        let mut cuts = way.iter().flat_map(|section| self.cuts_on(*section));
        cuts.next().map(|it| cut(it.at, it.by))
    }

    fn at(train: &Train) -> Point {
        let network = Network::get();
        match train.place {
            Where::At(stop) => network.stops[stop].at,
            Where::On {
                section,
                from,
                gone,
            } => {
                let section = &network.sections[section];
                point_on(&section.way, section.from(from, gone))
            }
        }
    }

    /// Whether the enemy has it, or the track is cut right under it.
    fn is_lost(&self, train: &Train) -> bool {
        match train.place {
            Where::At(stop) => self.holders[stop] != train.side,
            Where::On {
                section,
                from,
                gone,
            } => {
                let its = &Network::get().sections[section];
                let metres = its.from(from, gone);
                let mut cuts = self.cuts_on(section).filter_map(|it| it.on);
                let closed = &self.closed[train.side as usize][section];
                self.holder_on((section, metres)) != train.side
                    || closed
                        .iter()
                        .any(|[from, to]| (*from..=*to).contains(&metres))
                    || cuts.any(|(_, cut)| (cut - metres).abs() < IS_HIT_WITHIN)
            }
        }
    }

    fn trains_go_on(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let mut left = Vec::new();
        for number in 0..self.trains.len() {
            let mut train = self.trains[number];
            if self.is_lost(&train) {
                self.has[train.side as usize] -= 1;
                self.books[train.side as usize].lost += train.goods;
                if let Some(division) = train.division {
                    let at = Self::at(&train);
                    sectors[division].train_is_lost(train.side, at, train.goods, train.men);
                }
                continue;
            }
            if self.goes_on(number, &mut train, now, sectors) {
                left.push(train);
            }
            self.trains[number] = train;
        }
        self.trains = left;
    }

    /// Returns whether it is still under way.
    fn goes_on(
        &mut self,
        number: usize,
        train: &mut Train,
        now: u64,
        sectors: &mut [&mut Sector],
    ) -> bool {
        match (train.doing, train.place) {
            (Doing::Loading(until), Where::At(stop)) if now >= until => {
                return self.leaves(number, train, stop, now);
            }
            (Doing::Loading(_), _) => {}
            (Doing::Unloading(until), Where::At(stop)) if now >= until => {
                let division = train.division.take().expect("it is for someone");
                let (goods, men) = (
                    std::mem::take(&mut train.goods),
                    std::mem::take(&mut train.men),
                );
                self.books[train.side as usize].came -= goods;
                let at = Network::get().stops[stop].at;
                sectors[division].train_comes(train.side, at, goods, men);
                train.doing = Doing::Travelling;
            }
            (Doing::Unloading(_), _) => {}
            (Doing::Travelling, Where::At(stop)) => return self.leaves(number, train, stop, now),
            (
                Doing::Travelling,
                Where::On {
                    section,
                    from,
                    gone,
                },
            ) => self.travels(train, section, from, gone),
        }
        true
    }

    fn travels(&self, train: &mut Train, number: usize, from: usize, gone: f32) {
        let section = &Network::get().sections[number];
        let goes = section.pace() * (MEETS_EVERY / steps_in(1)) as f32;
        let cuts = self.cuts_on(number).filter_map(|it| it.on);
        let cuts = cuts.map(|(_, metres)| section.from(from, metres) - STOPS_BEFORE);
        let closed = self.closed[train.side as usize][number].iter();
        let closes_at = closed.map(|stretch| {
            let [a, b] = stretch.map(|metres| section.from(from, metres));
            a.min(b) - STOPS_BEFORE
        });
        let is_ahead = |stops: &f32| *stops + STOPS_BEFORE > gone;
        let closes_at: Vec<f32> = closes_at.filter(is_ahead).collect();
        let ahead = cuts.filter(is_ahead).chain(closes_at.iter().copied());
        let stops = ahead.fold(f32::INFINITY, f32::min).max(gone);
        let there = (gone + goes).min(stops);
        train.waits = there == stops;
        if train.waits && (!closes_at.is_empty() || self.turns_back(train, number, from)) {
            train.waits = false;
            train.place = Where::On {
                section: number,
                from: section.other_end(from),
                gone: section.long - there,
            };
            return;
        }
        train.place = if there >= section.long {
            Where::At(section.other_end(from))
        } else {
            Where::On {
                section: number,
                from,
                gone: there,
            }
        };
    }

    /// Where a train goes: to the station of its division, or back to a national depot.
    fn goal_of(&self, train: &Train, from: usize) -> Option<usize> {
        match train.division {
            Some(division) => self.lines[train.side as usize][division].railhead,
            None => self.nearest_depot(train.side, from),
        }
    }

    /// Whether a train that stands before a cut is there sooner if it goes back to the last stop and takes
    /// another way.
    fn turns_back(&self, train: &Train, section: usize, last: usize) -> bool {
        let to = self.goal_of(train, last);
        let way = to.and_then(|to| self.way_through_cuts(train.side, last, to));
        way.is_some_and(|(_, way)| way.first() != Some(&section))
    }

    /// Unloads where it is, or goes on to the next stop as soon as there is room on the track.
    /// Returns whether it is still under way.
    fn leaves(&mut self, number: usize, train: &mut Train, stop: usize, now: u64) -> bool {
        train.waits = false;
        let side = train.side;
        let network = Network::get();
        if train.division.is_none() && network.stops[stop].is_depot {
            return false;
        }
        let to = self.goal_of(train, stop);
        if to == Some(stop) {
            let is_busy = |(other, it): (usize, &Train)| {
                other != number
                    && it.place == Where::At(stop)
                    && matches!(it.doing, Doing::Unloading(_))
            };
            if !self.trains.iter().enumerate().any(is_busy) {
                train.doing = Doing::Unloading(now + UNLOADS_FOR);
            }
            return true;
        }
        let way = to.and_then(|to| self.way_through_cuts(side, stop, to));
        let Some(&next) = way.as_ref().and_then(|(_, way)| way.first()) else {
            train.waits = true;
            return true;
        };
        let section = &network.sections[next];
        let free_at = &mut self.free_at[next][usize::from(section.ends[0] != stop)];
        if now >= *free_at {
            if !section.is_road {
                *free_at = now + ONE_EVERY[side as usize];
            }
            train.doing = Doing::Travelling;
            train.place = Where::On {
                section: next,
                from: stop,
                gone: 0.0,
            };
        }
        true
    }

    fn nearest_depot(&self, side: Side, from: usize) -> Option<usize> {
        let depot = Self::from_a_depot(side, |depot| self.way_through_cuts(side, from, depot));
        depot.map(|(depot, ..)| depot)
    }

    /// Whoever has waited longest at a national depot gets the next train. While one stands before a cut,
    /// nobody sends another that would get to a cut as well.
    fn trains_are_loaded(&mut self, now: u64, sectors: &[&mut Sector]) {
        for side in SIDES {
            let mut waiting: Vec<usize> = (0..sectors.len()).collect();
            waiting.sort_by_key(|division| self.lines[side as usize][*division].last_at);
            for division in waiting {
                let line = self.lines[side as usize][division];
                let own = self.trains.iter().filter(|it| it.side == side);
                let is_out = own.clone().count() >= self.has[side as usize];
                let is_stuck = own
                    .clone()
                    .any(|it| it.division == Some(division) && it.waits);
                let sector = &sectors[division];
                let a_day = sector.needs_a_day(side);
                let mut has = sector.at_the_station(side);
                let its = own.filter(|it| it.division == Some(division) && !it.waits);
                for train in its {
                    has += train.goods;
                }
                let goods = a_day
                    .times(DAYS_AT_A_STATION)
                    .beyond(has)
                    .at_most(line.goods);
                let men_wait = line.men > 0 && now >= line.last_at + DAY;
                let runs_low = |good: &Good| {
                    goods[*good] > 0.0 && goods[*good] >= WORTH_A_TRAIN * a_day[*good]
                };
                if !Good::ALL.iter().any(runs_low) && !men_wait {
                    continue;
                }
                let weighs = weight(goods, line.men);
                let Some(railhead) = line.railhead.filter(|_| weighs > 0.0 && !is_out) else {
                    continue;
                };
                let depot =
                    Self::from_a_depot(side, |from| self.way_through_cuts(side, from, railhead));
                let Some((depot, _, way)) = depot else {
                    continue;
                };
                if is_stuck && way.iter().any(|it| self.cuts_on(*it).next().is_some()) {
                    continue;
                }
                let part = (TRAIN_CARRIES / weighs).min(1.0);
                let goods = goods.times(part);
                let men = (line.men as f32 * part) as usize;
                let line = &mut self.lines[side as usize][division];
                line.goods = line.goods.beyond(goods);
                line.men -= men;
                line.last_at = now;
                self.trains.push(Train {
                    side,
                    division: Some(division),
                    goods,
                    men,
                    place: Where::At(depot),
                    doing: Doing::Loading(now + LOADS_FOR),
                    waits: false,
                });
            }
        }
    }

    /// When the crew that has this job should be done.
    fn is_mended_at(&self, at: Place, land: Land) -> Option<u64> {
        let broken = self.broken.iter().find(|it| Place::from(it.at) == at)?;
        let crews = self.crews.iter().filter(|it| it.job == Some(broken.number));
        crews
            .filter_map(|crew| self.is_done_at(crew, broken, land))
            .min()
    }

    fn is_done_at(&self, crew: &Crew, broken: &Broken, land: Land) -> Option<u64> {
        let way = steps_in((crew.at.distance(broken.at) / CREWS_GO) as u64);
        let here = conditions(land, broken.at, self.now);
        Some(self.now + way + crew.gang.needs(broken.left, here)?)
    }

    /// Everything that is broken in this division, from bunkers to railways, with who works on it.
    pub fn all_repairs(&self, division: usize, sector: &Sector) -> Vec<Repair> {
        let mut all = sector.repairs();
        if division < self.lines[Side::Finns as usize].len() {
            all.extend(self.repairs(division, sector));
        }
        all
    }

    /// Every cut of the Finns that this division has to do with: on the way of its own trains, one that its crews
    /// work on, or one close by.
    fn repairs(&self, division: usize, sector: &Sector) -> Vec<Repair> {
        let own = self.lines[Side::Finns as usize][division].cut;
        let headquarters = sector.land.ground.headquarters.into();
        let is_automatic = !sector.repairs_by_hand;
        let ordered = sector.mends_first(Side::Finns);
        let all = self.broken.iter().filter(|it| it.side == Side::Finns);
        let all = all.filter_map(|broken| {
            let crew = self.crews.iter().find(|it| it.job == Some(broken.number));
            let concerns = broken.at.is_within(CONCERNS_WITHIN, headquarters)
                || own.is_some_and(|it| it.at == Place::from(broken.at))
                || crew.is_some_and(|it| it.division == division);
            let progress = match crew {
                Some(it) if it.at == broken.at => Progress::Works,
                Some(_) => Progress::Goes,
                None if sector.is_too_close_to_enemies(broken.at) => {
                    Progress::Waits(WaitsFor::Enemies)
                }
                None if !is_automatic && !is_meant(ordered, broken) => {
                    Progress::Waits(WaitsFor::AnOrder)
                }
                None => Progress::Waits(WaitsFor::ACrew),
            };
            concerns.then(|| Repair {
                what: if broken.is_road {
                    WhatIsBroken::Road(broken.by)
                } else {
                    WhatIsBroken::Railway(broken.by)
                },
                at: broken.at.into(),
                since: broken.since,
                progress,
                men: crew.map_or(0, |it| it.gang.men()),
                done_at: crew.and_then(|it| self.is_done_at(it, broken, sector.land)),
            })
        });
        all.collect()
    }

    fn divisions_hear(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        let roads = self.broken.iter().filter(|it| it.is_road);
        let roads: Vec<Point> = roads.map(|it| it.at).collect();
        for (division, sector) in sectors.iter_mut().enumerate() {
            if sector.convoys.cut_by_raiders != roads {
                sector.convoys.cut_by_raiders.clone_from(&roads);
            }
            let own = |it: &&mut Crew| it.side == Side::Finns && it.division == division;
            let crews = self.crews.iter_mut().filter(own);
            let fallen = crews.map(|it| std::mem::take(&mut it.fallen)).sum();
            if fallen > 0 {
                sector.repair_crews_fall(fallen);
            }
            let line = self.lines[Side::Finns as usize][division];
            let cut = line.cut.map(|cut| LineCut {
                mended_at: self.is_mended_at(cut.at, sector.land),
                ..cut
            });
            let news = &mut sector.convoys.rail;
            (news.on_the_way, news.men_on_the_way, news.waiting) = (line.goods, line.men, 0);
            let mut is_full = false;
            let is_its = |it: &&Train| it.side == Side::Finns && it.division == Some(division);
            for train in self.trains.iter().filter(is_its) {
                news.on_the_way += train.goods;
                news.men_on_the_way += train.men;
                news.waiting += usize::from(train.waits);
                let is_ready = |until: u64| now >= until + IS_FULL_AFTER;
                is_full |= matches!(train.doing, Doing::Loading(until) if is_ready(until));
            }
            news.is_full = is_full && cut.is_none();
            news.cut = cut;
        }
    }

    /// What became of everything that a side has sent and that no division has got.
    pub(crate) fn books(&self, side: Side) -> Books {
        let mut books = self.books[side as usize];
        for line in &self.lines[side as usize] {
            books.there += line.goods;
        }
        for train in self.trains.iter().filter(|it| it.side == side) {
            books.there += train.goods;
        }
        books
    }

    /// The place on a railway that is this close to another place.
    pub fn track_at(at: Place, within: f32) -> Option<Place> {
        let (section, metres) = Network::get().track_near(at.into(), within)?;
        Some(point_on(&Network::get().sections[section].way, metres).into())
    }

    /// Whether an Order to mend what is cut at this place means anything.
    pub fn is_cut_near(&self, side: Side, at: Place) -> bool {
        let mut cuts = self.cuts(side);
        cuts.any(|(cut, _)| cut.is_within(MEANT_WITHIN, at.into()))
    }

    /// The stations that trains stop at, with what they are called.
    pub fn stations() -> impl Iterator<Item = (&'static str, Point)> {
        let network = Network::get();
        let tracks = || network.sections.iter().filter(|it| !it.is_road);
        let stops = network.stops.iter().enumerate();
        let on_a_track = stops.filter(move |(stop, _)| tracks().any(|it| it.ends.contains(stop)));
        on_a_track.map(|(_, stop)| (stop.name.as_str(), stop.at))
    }

    /// Where the trains of a side are, and whether each stands before a cut.
    pub fn trains(&self, side: Side) -> impl Iterator<Item = (Point, bool)> {
        let own = self.trains.iter().filter(move |it| it.side == side);
        own.map(|it| (Self::at(it), it.waits))
    }

    /// Where the repair crews of a side are, and whether they have anything to do.
    pub fn crews(&self, side: Side) -> impl Iterator<Item = (Point, bool)> {
        let own = self.crews.iter().filter(move |it| it.side == side);
        own.map(|it| (it.at, it.job.is_some()))
    }

    /// Where railways and roads are cut that this side holds, and by what.
    pub fn cuts(&self, side: Side) -> impl Iterator<Item = (Point, Cut)> {
        let own = self.broken.iter().filter(move |it| it.side == side);
        own.map(|it| (it.at, it.by))
    }
}

/// Whether an Order to mend what is cut at that place is about this.
fn is_meant(ordered: Option<Place>, broken: &Broken) -> bool {
    ordered.is_some_and(|at| broken.at.is_within(MEANT_WITHIN, at.into()))
}

/// What it is like for a crew there. They work on through the night.
fn conditions(land: Land, at: Point, now: u64) -> Conditions {
    Conditions {
        weather: land.weather(at, now),
        dark: land.is_dark(now),
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Feature, Transport};

    const MINUTE: u64 = MEETS_EVERY;

    /// The divisions of the first day, with nobody and no shells to cut anything.
    fn front(seed: u64) -> (Railways, Vec<Sector>) {
        let lands = Land::on_the_first_day().iter();
        let sectors = lands.map(|land| {
            let mut sector = Sector::at(*land, seed);
            sector.army.groups.clear();
            while sector.convoys.fires_a_barrage(SHELLS_AT_A_TRACK) {}
            sector
        });
        (Railways::new(seed), sectors.collect())
    }

    /// Only the railways go on, from one minute to another.
    fn goes_on(rails: &mut Railways, sectors: &mut [Sector], minutes: std::ops::Range<u64>) {
        for minute in minutes {
            let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
            rails.go_on(minute * MINUTE, &mut all, |_, _| 1);
        }
    }

    /// A day before the trains that set out at midnight must be there, so that there is no doubt.
    const LONG_ENOUGH: u64 = 24 * 60;

    fn sides() -> impl Strategy<Value = Side> {
        prop_oneof![Just(Side::Finns), Just(Side::Soviets)]
    }

    /// So many divisions use up what is at their stations.
    fn stations_are_empty(sectors: &mut [Sector]) {
        for sector in sectors {
            sector.convoys.depots_use_up(&Good::ALL);
        }
    }

    /// What is in the books of a side that neither is there nor was used or lost.
    fn missing(rails: &Railways, sectors: &[Sector], side: Side) -> [f64; Good::ALL.len()] {
        let books = all_books(rails, sectors, side);
        Good::ALL.map(|it| books.came[it] - books.there[it] - books.used[it] - books.lost[it])
    }

    fn all_books(rails: &Railways, sectors: &[Sector], side: Side) -> Books {
        let mut books = rails.books(side);
        for sector in sectors {
            books += sector.books(side);
        }
        books
    }

    /// A track that trains for a division of this side use, by chance, and how far along it.
    fn on_the_way_of(
        rails: &Railways,
        side: Side,
        division: usize,
        part: f32,
    ) -> Option<(usize, f32)> {
        let railhead = rails.lines[side as usize][division].railhead?;
        let (_, _, way) =
            Railways::from_a_depot(side, |from| rails.whole_way(side, from, railhead))?;
        let tracks = way
            .into_iter()
            .filter(|it| !Network::get().sections[*it].is_road);
        let tracks: Vec<usize> = tracks.collect();
        let section = *tracks.get((part * tracks.len() as f32) as usize)?;
        Some((section, Network::get().sections[section].long * 0.5))
    }

    #[test]
    fn every_place_that_supplies_can_come_to_is_on_the_network() {
        for land in Land::whole_war() {
            for point in &land.points {
                if matches!(point.feature, Feature::Supplies | Feature::Road) {
                    let stop = Network::get().stop_at(point.place.into());
                    assert!(stop.is_some(), "{} has no trains", point.name);
                }
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Lorries stop at places without any railway, and no train gets there.
        #[test]
        fn a_station_is_where_a_track_ends(stop in 0..Network::get().stops.len()) {
            let network = Network::get();
            let has_a_track = network.sections.iter().any(|it| !it.is_road && it.ends.contains(&stop));
            let at = network.stops[stop].at;
            prop_assert_eq!(Railways::stations().any(|(_, there)| there == at), has_a_track);
        }

        /// Whoever holds what, supplies come to a station that their side holds and that trains get to. No
        /// other one is much closer. One of another division counts only if it is near.
        #[test]
        fn supplies_come_to_the_closest_station_that_trains_get_to(
            seed: u64, lost in prop::collection::vec(any::<bool>(), Land::on_the_first_day().len()),
            cuts in prop::collection::vec((any::<prop::sample::Index>(), 0..=4_u8), 0..4),
        ) {
            let (mut rails, mut sectors) = front(seed);
            for (sector, lost) in sectors.iter_mut().zip(&lost) {
                if *lost {
                    sector.holders.are_known_from(|_| Side::Soviets);
                }
            }
            rails.stops_change_hands(&mut sectors.iter_mut().collect::<Vec<_>>());
            for (section, part) in cuts {
                let section = section.index(Network::get().sections.len());
                let its = &Network::get().sections[section];
                if !its.is_road {
                    rails.is_cut_at((section, its.long * f32::from(part) / 4.0), Cut::Shells);
                }
            }
            goes_on(&mut rails, &mut sectors, 0..1);
            for side in SIDES {
                let held: Vec<usize> = sectors.iter().flat_map(|it| it.railheads(side))
                    .map(|at| Network::get().stop_at(at).unwrap()).collect();
                let gets_there = |stop: usize| {
                    Railways::from_a_depot(side, |from| rails.whole_way(side, from, stop)).is_some()
                };
                for (division, sector) in sectors.iter().enumerate() {
                    let men = sector.middle_of(side);
                    let away = |stop: usize| Network::get().stops[stop].at.distance(men);
                    let own: Vec<Point> = sector.railheads(side).collect();
                    let is_near = |stop: usize| {
                        away(stop) <= FETCHES_WITHIN || own.contains(&Network::get().stops[stop].at)
                    };
                    let held = held.iter().copied().filter(|it| is_near(*it));
                    let held: Vec<usize> = held.collect();
                    let railhead = rails.lines[side as usize][division].railhead;
                    let station = railhead.map(|it| Network::get().stops[it].at);
                    prop_assert_eq!(sector.convoys.station(side), station);
                    let Some(railhead) = railhead else {
                        prop_assert!(!held.iter().any(|it| gets_there(*it)));
                        continue;
                    };
                    prop_assert!(held.contains(&railhead) && gets_there(railhead));
                    for other in held.iter().copied().filter(|it| gets_there(*it)) {
                        prop_assert!(away(railhead) <= away(other) + WORTH_A_MOVE);
                    }
                }
            }
        }

        /// A bomb cuts the railway that it hits, and nothing if it lands beside it.
        #[test]
        fn bombs_cut_only_the_tracks_that_they_hit(
            seed: u64, section in any::<prop::sample::Index>(), part in 0.1..0.9_f32,
            east in -40.0..40.0_f32, north in -40.0..40.0_f32,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let tracks = Network::get().sections.iter().filter(|it| !it.is_road && it.long > 200.0);
            let tracks: Vec<_> = tracks.collect();
            let track = tracks[section.index(tracks.len())];
            let on = point_on(&track.way, track.long * part);
            let lands = Point { east: on.east + east, north: on.north + north };
            let is_hit = Network::get().track_near(lands, CUTS_WITHIN).is_some();
            prop_assert!(rails.are_bombed(&[]).is_empty());
            prop_assert!(rails.broken.is_empty());
            let cut = rails.are_bombed(&[lands, lands]);
            prop_assert_eq!(rails.broken.len(), usize::from(is_hit));
            // Whoever holds it is told of the cut, and of no second one at the same place.
            let whose: Vec<Side> = rails.broken.iter().map(|it| it.side).collect();
            prop_assert_eq!(cut, whose);
            prop_assert!(rails.broken.iter().all(|it| it.by == Cut::Bombs && it.at.distance(lands) <= CUTS_WITHIN + 1.0));
            rails.are_bombed(&[on]);
            prop_assert!(!rails.broken.is_empty());
            // Whoever points close to a track means the track.
            let snapped = Railways::track_at(lands.into(), 100.0).expect("it is close");
            prop_assert!(Network::get().track_near(snapped.into(), 2.0).is_some());
            prop_assert!(Point::from(snapped).distance(lands) <= east.hypot(north) + 3.0);
        }

        /// Nothing gets past a cut. A crew that mends it lets the trains through again, but they come later
        /// than without the cut.
        #[test]
        fn a_cut_keeps_supplies_from_those_behind_it_until_it_is_mended(
            seed: u64, side in sides(), which in any::<prop::sample::Index>(), part in 0..4_u8,
            has_crews: bool,
        ) {
            let (mut rails, mut sectors) = front(seed);
            // Nobody sends trains where no Soviets have to be fed.
            let fed = (0..sectors.len()).filter(|it| sectors[*it].needs_a_day(side).weight() > 0.0);
            let fed: Vec<usize> = fed.collect();
            goes_on(&mut rails, &mut sectors, 0..1);
            // Lorries alone go to some of those in the north.
            let fed: Vec<usize> = fed.into_iter().filter(|it| on_the_way_of(&rails, side, *it, 0.0).is_some()).collect();
            let division = fed[which.index(fed.len())];
            stations_are_empty(&mut sectors);
            let cut = on_the_way_of(&rails, side, division, f32::from(part) / 4.0);
            let cut = cut.expect("trains get there at first");
            let (mut whole, mut all) = (rails.clone(), sectors.clone());
            rails.is_cut_at(cut, Cut::Shells);
            if !has_crews {
                rails.crews.clear();
            }
            let railhead = rails.lines[side as usize][division].railhead;
            let got = |sectors: &[Sector]| sectors[division].at_the_station(side).weight();
            let (mut came_at, mut should_at) = (None, None);
            let way = |from| rails.whole_way(side, from, railhead.unwrap());
            let goes_around = Railways::from_a_depot(side, way).is_some();
            // The Staff doesn't look for another station within a day. Whatever goes around a cut may have to
            // wait for the next day's supplies.
            let days = if goes_around { 2 } else { 1 };
            for minute in 1..days * LONG_ENOUGH {
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                if minute >= LONG_ENOUGH {
                    came_at = came_at.or((got(&sectors) > 0.0).then_some(minute));
                    continue;
                }
                goes_on(&mut whole, &mut all, minute..minute + 1);
                came_at = came_at.or((got(&sectors) > 0.0).then_some(minute));
                should_at = should_at.or((got(&all) > 0.0).then_some(minute));
                let line = rails.lines[side as usize][division];
                prop_assert_eq!(line.railhead, railhead);
                if line.cut.is_none() {
                    let way = |from| rails.whole_way(side, from, railhead.unwrap());
                    prop_assert!(Railways::from_a_depot(side, way).is_some());
                }
            }
            let should_at = should_at.expect("a train comes within a day");
            match came_at {
                Some(came_at) => prop_assert!(came_at >= should_at && (has_crews || goes_around)),
                None => prop_assert!(!goes_around),
            }
            if side == Side::Finns && !has_crews && came_at.is_none() {
                let news = sectors[division].convoys.rail;
                prop_assert!(news.cut.is_some_and(|it| it.by == Cut::Shells && it.mended_at.is_none()));
            }
        }

        /// Whatever runs out at a station is brought there, even if there is enough of everything else.
        #[test]
        fn trains_bring_whatever_runs_out(
            seed: u64, side in sides(), which in any::<prop::sample::Index>(),
        ) {
            let (mut rails, mut sectors) = front(seed);
            let a_day = |division: usize| sectors[division].needs_a_day(side);
            let all = (0..sectors.len()).flat_map(|it| Good::ALL.map(|good| (it, good)));
            let all: Vec<_> = all.filter(|(it, good)| a_day(*it)[*good] > 0.0).collect();
            let (division, good) = all[which.index(all.len())];
            goes_on(&mut rails, &mut sectors, 0..LONG_ENOUGH);
            sectors[division].convoys.depots_use_up(&[good]);
            // Lorries take more than a day to the far north.
            goes_on(&mut rails, &mut sectors, LONG_ENOUGH..3 * LONG_ENOUGH);
            prop_assert!(sectors[division].at_the_station(side)[good] > 0.0);
        }

        /// Whatever happens to tracks, stations and trains, everything that came is there, used or lost.
        #[test]
        fn no_load_appears_or_disappears(
            seed: u64,
            events in prop::collection::vec(
                (1..600_u64, 0..Land::on_the_first_day().len(), any::<prop::sample::Index>(), 0..3_u8), 1..8,
            ),
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let before = SIDES.map(|side| missing(&rails, &sectors, side));
            let mut minute = 1;
            for (wait, division, which, kind) in events {
                goes_on(&mut rails, &mut sectors, minute..minute + wait);
                minute += wait;
                match kind {
                    0 => stations_are_empty(&mut sectors),
                    1 => {
                        let side = SIDES[which.index(2)];
                        sectors[division].holders.are_known_from(|_| side);
                        sectors[division].depots_fall();
                    }
                    _ if rails.trains.is_empty() => {}
                    _ => {
                        let train = rails.trains[which.index(rails.trains.len())];
                        if let Where::On { section, from, gone } = train.place {
                            let metres = Network::get().sections[section].from(from, gone);
                            rails.is_cut_at((section, metres), Cut::Shells);
                        }
                    }
                }
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                minute += 1;
                for side in SIDES {
                    let now = missing(&rails, &sectors, side);
                    for (now, before) in now.iter().zip(before[side as usize]) {
                        prop_assert!((now - before).abs() < 5.0, "{now} kg, not {before}");
                    }
                }
            }
        }

        /// A single track lets only so many trains through, and a station unloads one at a time.
        #[test]
        fn tracks_and_stations_only_hold_so_much(seed: u64, empty_every in 200..900_u64) {
            let (mut rails, mut sectors) = front(seed);
            let mut entered: HashMap<(usize, usize), u64> = HashMap::new();
            for minute in 0..2 * LONG_ENOUGH {
                if minute % empty_every == 1 {
                    stations_are_empty(&mut sectors);
                }
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                let mut unloading = Vec::new();
                for train in &rails.trains {
                    prop_assert!(weight(train.goods, train.men) <= TRAIN_CARRIES * 1.001);
                    match train.place {
                        Where::On { section, from, gone: 0.0 }
                            if !Network::get().sections[section].is_road =>
                        {
                            let often = ONE_EVERY[train.side as usize];
                            let last = entered.insert((section, from), minute);
                            prop_assert!(last.is_none_or(|it| (minute - it) * MINUTE >= often));
                        }
                        Where::At(stop) if matches!(train.doing, Doing::Unloading(_)) => {
                            prop_assert!(!unloading.contains(&stop));
                            unloading.push(stop);
                        }
                        _ => {}
                    }
                }
                for side in SIDES {
                    prop_assert!(rails.trains(side).count() <= TRAINS[side as usize]);
                }
            }
            prop_assert!(!entered.is_empty());
        }

        /// A train is lost if the track is cut right under it. Any other one never gets past the cut.
        #[test]
        fn a_train_stops_before_a_cut(
            seed: u64, side in sides(), division in 0..Land::on_the_first_day().len(), forwards: bool,
            at in 0..=20_u8, ahead in prop_oneof![Just(0.0), Just(IS_HIT_WITHIN - 1.0), Just(IS_HIT_WITHIN + 1.0), (-40..40_i32).prop_map(|it| it as f32 * 50.0)],
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            // Lorries alone go to some of those in the north.
            let on_rails = on_the_way_of(&rails, side, division, 0.0);
            prop_assume!(on_rails.is_some());
            let (section, _) = on_rails.unwrap();
            let its = &Network::get().sections[section];
            let from = its.ends[usize::from(forwards)];
            let middle = its.long * (0.4 + 0.01 * f32::from(at));
            let cut_at = middle + ahead;
            let cut = its.from(from, cut_at);
            rails.crews.clear();
            rails.trains = vec![Train {
                side,
                division: Some(division),
                goods: Goods::of(Good::Food, 1_000.0),
                men: 0,
                place: Where::On { section, from, gone: middle },
                doing: Doing::Travelling,
                waits: false,
            }];
            rails.is_cut_at((section, cut), Cut::Shells);
            let is_hit = ahead.abs() < IS_HIT_WITHIN;
            let is_on_it = |it: &&Train| it.goods == Goods::of(Good::Food, 1_000.0);
            for minute in 1..300 {
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                let train = rails.trains.iter().find(is_on_it);
                prop_assert_eq!(rails.books[side as usize].lost[Good::Food] > 0.0, is_hit);
                // It may turn back to take another way.
                if let (Some(Where::On { section: on, from: back, gone }), true) =
                    (train.map(|it| it.place), ahead > 0.0)
                    && on == section
                {
                    prop_assert!(its.from(from, its.from(back, gone)) < cut_at);
                }
            }
            if let Some(Where::On { section: on, from: last, .. }) =
                rails.trains.iter().find(is_on_it).map(|it| it.place)
                && ahead > 0.0
                && (on, last) == (section, from)
            {
                prop_assert!(rails.trains.iter().find(is_on_it).is_some_and(|it| it.waits));
            }
        }

        /// Whoever leaves a station cuts the tracks to it, whatever trains are there are lost, and supplies
        /// come somewhere else.
        #[test]
        fn a_station_that_is_taken_is_cut_off_and_its_trains_are_lost(
            seed: u64, side in sides(), division in 0..Land::on_the_first_day().len(),
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let station = rails.lines[side as usize][division].railhead.unwrap();
            let goods = Goods::of(Good::Food, 1_000.0);
            rails.trains = vec![Train {
                side,
                division: Some(division),
                goods,
                men: 0,
                place: Where::At(station),
                doing: Doing::Unloading(DAY),
                waits: false,
            }];
            let before = rails.books[side as usize].lost[Good::Food];
            let at = Network::get().stops[station].at;
            for sector in &mut sectors {
                let now = sector.holders.clone();
                let of = |place: Point| now.each().find(|(it, _)| Point::from(it.place) == place);
                sector.holders.are_known_from(|place| {
                    if place == at { side.other() } else { of(place).unwrap().1 }
                });
            }
            goes_on(&mut rails, &mut sectors, 1..2);
            prop_assert!(!rails.trains.iter().any(|it| it.place == Where::At(station)));
            let lost = rails.books[side as usize].lost[Good::Food] - before;
            prop_assert!((lost - f64::from(goods[Good::Food])).abs() < 1.0);
            for (number, section) in Network::get().sections.iter().enumerate() {
                if section.ends.contains(&station) && !section.is_road {
                    prop_assert!(rails.cuts_on(number).next().is_some());
                }
            }
            prop_assert_ne!(rails.lines[side as usize][division].railhead, Some(station));
        }

        /// No train has a way past a place that the enemy holds, and it has one again once the place is given back.
        /// Whoever is on the way there stops before it, and turns back.
        #[test]
        fn no_train_gets_past_a_place_that_the_enemy_holds(
            seed: u64, side in sides(), which in any::<prop::sample::Index>(), before in 600.0..3_000.0_f32,
            forwards: bool,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let network = Network::get();
            let own = |stop: usize| rails.holders[stop] == side;
            let points: Vec<Point> = sectors.iter().flat_map(|it| it.holders.each())
                .filter(|it| it.1 == side).map(|it| it.0.place.into()).collect();
            let places = network.sections.iter().enumerate().flat_map(|(number, it)| {
                let past = it.past.iter().filter(|(at, _)| points.contains(at));
                let past = past.filter(|(at, _)| it.ends.iter().all(|end| own(*end) && network.stops[*end].at != *at));
                past.map(move |past| (number, past.0, past.1))
            });
            let places: Vec<_> = places.collect();
            prop_assume!(!places.is_empty());
            let (section, place, stretch) = *which.get(&places);
            let its = &network.sections[section];
            let [from, to] = if forwards { its.ends } else { [its.ends[1], its.ends[0]] };
            let at_first = sectors.clone();
            let way = |rails: &Railways| rails.way(side, from, to, |it| Some(if it == section { 0.0 } else { 1e9 }));
            prop_assert_eq!(way(&rails).unwrap().1, vec![section]);
            for sector in &mut sectors {
                sector.holders.change(|who, at, _| who != side && at == place);
            }
            let metres = stretch.map(|it| its.from(from, it)).into_iter().fold(f32::INFINITY, f32::min);
            let starts = metres - before;
            rails.trains = vec![Train {
                side,
                division: None,
                goods: Goods::default(),
                men: 0,
                place: Where::On { section, from, gone: starts.max(0.0) },
                doing: Doing::Travelling,
                waits: false,
            }];
            goes_on(&mut rails, &mut sectors, 1..2);
            prop_assert!(way(&rails).is_none_or(|it| !it.1.contains(&section)));
            // The station at the other end can be so close to the place that the enemy has it as well.
            if starts > 0.0 && rails.holders[from] == side {
                for minute in 2..40 {
                    prop_assert!(!rails.trains.is_empty());
                    if let Where::On { section: on, from: last, gone } = rails.trains[0].place && on == section {
                        prop_assert!(its.from(from, its.from(last, gone)) < metres);
                    }
                    goes_on(&mut rails, &mut sectors, minute..minute + 1);
                }
                let Where::On { section: on, from: last, .. } = rails.trains[0].place else { return Ok(()) };
                prop_assert!((on, last) != (section, from));
            }
            let mut sectors = at_first;
            rails.broken.clear();
            goes_on(&mut rails, &mut sectors, 40..41);
            prop_assert_eq!(way(&rails).unwrap().1, vec![section]);
        }

        /// Trains go to a station from which trucks get to the men, as long as there is one. While the enemy is
        /// between the men and every station, they unload at the closest one.
        #[test]
        fn trains_go_where_trucks_get_to_the_men(
            seed: u64, division in any::<prop::sample::Index>(), parts in prop::collection::vec(0.6..0.95_f32, 0..12),
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let (side, division) = (Side::Finns, division.index(sectors.len()));
            let network = Network::get();
            let station = |rails: &Railways| {
                let railhead = rails.lines[side as usize][division].railhead;
                railhead.map(|it| network.stops[it].at)
            };
            let Some(first) = station(&rails) else { return Ok(()) };
            let sector = &mut sectors[division];
            let men = sector.middle_of(side);
            let company = sector.companies_at().min_by(|a, b| a.distance(men).total_cmp(&b.distance(men)));
            // The enemy takes places on the ways from there, close to it, so that they aren't on the ways from others.
            for part in parts {
                let sleds = (side, Transport::Sleds);
                let way = company.and_then(|it| sector.way_for_a_truck(sleds, first, it));
                if let Some(way) = way {
                    let at = way[(way.len() as f32 * part) as usize];
                    sector.convoys.closed_elsewhere[side as usize].push(at);
                }
            }
            // They look for another station each hour.
            goes_on(&mut rails, &mut sectors, 60..61);
            let sector = &sectors[division];
            let own: Vec<Point> = sector.railheads(side).collect();
            let all = sectors.iter().flat_map(|it| it.railheads(side));
            let near = all.filter(|at| at.distance(men) <= FETCHES_WITHIN || own.contains(at));
            let gets_there = |at: &Point| {
                let stop = network.stop_at(*at);
                stop.is_some_and(|stop| Railways::from_a_depot(side, |from| rails.whole_way(side, from, stop)).is_some())
            };
            let stations: Vec<Point> = near.filter(gets_there).collect();
            let is_open = |at: &Point| sector.gets_supplies_from(side, *at);
            let now = station(&rails).expect("no railway was cut");
            prop_assert!(is_open(&now) || !stations.iter().any(is_open));
            for other in stations.iter().filter(|it| it.distance(men) + WORTH_A_MOVE < now.distance(men)) {
                prop_assert!(is_open(&now) && !is_open(other));
            }
        }

        /// Each place closes its own stretch of a section and nothing else. So a train is lost exactly where
        /// one of the places closes the track, and never on the open track between two of them.
        #[test]
        fn a_place_closes_only_its_own_stretch(
            seed: u64, side in sides(), which in any::<prop::sample::Index>(),
            taken in prop::collection::vec(any::<bool>(), 8),
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let points: Vec<Point> = sectors.iter().flat_map(|it| it.holders.each())
                .map(|(it, _)| it.place.into()).collect();
            // The ground of some places is no part of the front yet.
            let past = |number: usize| {
                let past = Network::get().sections[number].past.iter().copied();
                past.filter(|(at, _)| points.contains(at)).collect::<Vec<_>>()
            };
            let all = 0..Network::get().sections.len();
            let all: Vec<usize> = all.filter(|it| past(*it).len() > 1).collect();
            let number = *which.get(&all);
            let section = &Network::get().sections[number];
            let taken: Vec<_> = past(number).into_iter().zip(&taken).filter(|it| *it.1).map(|it| it.0).collect();
            for sector in &mut sectors {
                sector.holders.are_known_from(|_| side);
                sector.holders.change(|who, at, _| who != side && taken.iter().any(|it| it.0 == at));
            }
            goes_on(&mut rails, &mut sectors, 1..2);
            prop_assert_eq!(rails.closed[side as usize][number].len(), taken.len());
            // Only the places count here, not who has the stations or what was blown up.
            rails.holders.fill(side);
            rails.broken.clear();
            for part in 0..=100_u8 {
                let metres = section.long * f32::from(part) / 100.0;
                let is_closed = taken.iter().any(|(_, [from, to])| (*from..=*to).contains(&metres));
                let train = Train {
                    side,
                    division: None,
                    goods: Goods::default(),
                    men: 0,
                    place: Where::On { section: number, from: section.ends[0], gone: metres },
                    doing: Doing::Travelling,
                    waits: false,
                };
                prop_assert_eq!(rails.is_lost(&train), is_closed);
            }
        }

        /// The stretch of a way close to a point begins and ends where the way enters and leaves the circle around
        /// it.
        #[test]
        fn a_stretch_is_what_lies_close_to_a_point(
            way in prop::collection::vec((0..9_000_i16, 0..9_000_i16), 2..6), at in (0..9_000_i16, 0..9_000_i16),
            within in 100.0..4_000.0_f32, part in 0.0..1.0_f32,
        ) {
            let point = |(east, north): (i16, i16)| Point { east: f32::from(east), north: f32::from(north) };
            let way: Vec<Point> = way.into_iter().map(point).collect();
            let at = point(at);
            let metres = length(&way) * part;
            let away = point_on(&way, metres).distance(at);
            match stretch_by(&way, at, within) {
                Some([from, to]) => {
                    prop_assert!(away > within - 2.0 || (from - 2.0..=to + 2.0).contains(&metres));
                    for end in [from, to] {
                        prop_assert!(point_on(&way, end).distance(at) <= within + 2.0);
                    }
                }
                None => prop_assert!(away > within - 2.0),
            }
        }

        /// Whatever stations a side loses or gets back, a division hears that its railway is cut exactly as long
        /// as no train gets to it, also when it has no station left. The report says since when.
        #[test]
        fn a_division_hears_of_a_cut_until_trains_get_through(
            seed: u64, side in sides(), lost in prop::collection::vec(prop_oneof![
                Just(vec![true; Land::on_the_first_day().len()]), Just(vec![false; Land::on_the_first_day().len()]), prop::collection::vec(any::<bool>(), Land::on_the_first_day().len()),
            ], 1..6),
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let at_first: Vec<_> = sectors.iter().map(|it| it.holders.clone()).collect();
            let mut before = rails.lines[side as usize].clone();
            for (minute, lost) in (1..).zip(lost) {
                for ((sector, lost), at_first) in sectors.iter_mut().zip(lost).zip(&at_first) {
                    sector.holders.clone_from(at_first);
                    if lost {
                        sector.holders.are_known_from(|_| side.other());
                    }
                }
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                let lines = rails.lines[side as usize].clone();
                for (line, before) in lines.iter().zip(before) {
                    let gets_there = line.railhead.is_some_and(|stop| {
                        Railways::from_a_depot(side, |from| rails.whole_way(side, from, stop)).is_some()
                    });
                    prop_assert_eq!(line.cut.is_none(), gets_there);
                    if let (Some(cut), Some(before)) = (line.cut, before.cut) {
                        prop_assert_eq!(cut.since, before.since);
                    }
                }
                before = lines;
            }
        }

        /// Crews mend only what their side holds, away from enemies, and no two go to the same place. The
        /// cut that the general means comes first.
        #[test]
        fn crews_mend_what_they_can_get_to(
            seed: u64, cuts in prop::collection::vec((any::<prop::sample::Index>(), 1..=7_u8, any::<bool>()), 1..8),
            ordered in any::<prop::sample::Index>(), division in 0..Land::on_the_first_day().len(), minutes in 1..900_u64,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let mut enemies = Vec::new();
            for (section, part, has_enemies) in cuts {
                let section = section.index(Network::get().sections.len());
                let its = &Network::get().sections[section];
                let on = (section, its.long * f32::from(part) / 8.0);
                if !its.is_road {
                    rails.is_cut_at(on, Cut::Retreat);
                    if has_enemies {
                        enemies.push(point_on(&its.way, on.1));
                    }
                }
            }
            for at in enemies {
                let land = sectors[0].land;
                sectors[0].army.groups.push(crate::Group::arriving(land, 50, 0, at));
            }
            let all = rails.broken.clone();
            if all.is_empty() {
                return Ok(());
            }
            let meant = all[ordered.index(all.len())];
            sectors[division].convoys.mend_first = Some(meant.at.into());
            for minute in 1..=minutes {
                let before = rails.broken.clone();
                goes_on(&mut rails, &mut sectors, minute..minute + 1);
                let everyone = Everyone::of(&sectors.iter_mut().collect::<Vec<_>>());
                let mut jobs: Vec<(usize, u64)> = rails.crews.iter().filter_map(|it| Some((it.side as usize, it.job?))).collect();
                let count = jobs.len();
                jobs.sort_unstable();
                jobs.dedup();
                prop_assert_eq!(jobs.len(), count);
                for old in &before {
                    let left = rails.broken.iter().find(|it| it.number == old.number).map_or(0.0, |it| it.left);
                    if left < old.left {
                        let owner = rails.holder_on(old.on.unwrap());
                        prop_assert!(!everyone.has_enemies_of(owner, old.at));
                        prop_assert!(rails.crews.iter().any(|it| it.side == owner && it.at == old.at));
                    }
                }
                let still = rails.broken.iter().find(|it| it.number == meant.number);
                let owner = rails.holder_on(meant.on.unwrap());
                let crews = || rails.crews.iter().filter(|it| it.side == Side::Finns);
                let own_can = crews().any(|it| it.division == division && it.at.is_within(WORK_WITHIN - 1_000.0, meant.at));
                if still.is_some() && owner == Side::Finns && own_can && !everyone.has_enemies_of(owner, meant.at) {
                    let goes_there = |job: u64| {
                        rails.broken.iter().any(|it| it.number == job && it.at.is_within(MEANT_WITHIN, meant.at))
                    };
                    prop_assert!(crews().any(|it| it.job.is_some_and(goes_there)));
                }
            }
        }

        /// The player's crews wait until they are sent, and everyone else's go by themselves.
        #[test]
        fn crews_wait_for_the_player_who_sends_them_by_hand(
            seed: u64, section in any::<prop::sample::Index>(), by_hand: bool, is_sent: bool,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let tracks = Network::get().sections.iter().enumerate().filter(|(_, it)| !it.is_road);
            let tracks: Vec<usize> = tracks.map(|(number, _)| number).collect();
            let section = *section.get(&tracks);
            rails.is_cut_at((section, Network::get().sections[section].long / 2.0), Cut::Bombs);
            prop_assume!(!rails.broken.is_empty());
            let at = rails.broken[0].at;
            for sector in &mut sectors {
                sector.repairs_by_hand = by_hand;
                sector.convoys.mend_first = is_sent.then(|| at.into());
            }
            let could = {
                let (mut rails, mut sectors) = (rails.clone(), sectors.clone());
                sectors.iter_mut().for_each(|it| it.repairs_by_hand = false);
                goes_on(&mut rails, &mut sectors, 1..2);
                rails.crews.iter().filter(|it| it.side == Side::Finns && it.job.is_some()).count()
            };
            goes_on(&mut rails, &mut sectors, 1..2);
            let go = rails.crews.iter().filter(|it| it.side == Side::Finns && it.job.is_some()).count();
            prop_assert_eq!(go, if by_hand && !is_sent { 0 } else { could });
        }

        /// Shells hit only the crews at work close to where they land. New men fill the gaps, as long as some wait.
        #[test]
        fn crews_lose_men_and_get_new_ones(
            seed: u64, away in 0.0..600.0_f32, works: bool, shellings in 1..40_usize, waiting in 0..200_usize,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            for sector in &mut sectors {
                sector.replacements.those_sent();
                sector.army.replacements.those_sent();
            }
            let crew = &mut rails.crews[0];
            crew.job = works.then_some(0);
            let (at, division) = (crew.at, crew.division);
            for _ in 0..shellings {
                rails.crews_are_hit(Point { east: at.east + away, ..at });
            }
            let crew = &rails.crews[0];
            prop_assert_eq!(crew.gang.men() + crew.fallen, CREW);
            prop_assert!(crew.fallen == 0 || works && away <= IS_HIT_WITHIN);
            prop_assert!(crew.fallen > 0 || !works || away > IS_HIT_WITHIN || shellings < 5);
            let lacks: usize = rails.crews.iter().filter(|it| it.division == division).map(|it| it.gang.lacks()).sum();
            let side = crew.side;
            let of_both = |sectors: &[Sector]| match side {
                Side::Finns => sectors[division].replacements.waiting(),
                Side::Soviets => sectors[division].army.replacements.waiting(),
            };
            match side {
                Side::Finns => sectors[division].replacements.wait(waiting),
                Side::Soviets => sectors[division].army.replacements.wait(waiting),
            }
            rails.crews_get_men(&mut sectors.iter_mut().collect::<Vec<_>>());
            let still: usize = rails.crews.iter().filter(|it| it.division == division).map(|it| it.gang.lacks()).sum();
            let came = lacks - still;
            prop_assert_eq!(came, lacks.min(waiting));
            // Whoever is still missing is asked for, with everyone else whom the division lacks.
            let of_all = |it: &Sector| match side {
                Side::Finns => it.lacks(),
                Side::Soviets => it.army.lacks(),
            };
            let asks = of_all(&sectors[division]);
            let replacements = match side {
                Side::Finns => &mut sectors[division].replacements,
                Side::Soviets => &mut sectors[division].army.replacements,
            };
            prop_assert_eq!(replacements.go_to_crews(0), 0);
            prop_assert_eq!(asks, if waiting > came { 0 } else { of_all(&sectors[division]) + still });
            prop_assert_eq!(of_both(&sectors), waiting - came);
        }

        /// A cut road stops the lorries that go by there. Its own side sees it and can mend it, and the other
        /// one can't.
        #[test]
        fn a_cut_road_stops_lorries(
            seed: u64, section in any::<prop::sample::Index>(), part in 0..=8_u8, east in -4..=4_i32,
        ) {
            let (mut rails, mut sectors) = front(seed);
            goes_on(&mut rails, &mut sectors, 0..1);
            let sections = &Network::get().sections;
            let roads = (0..sections.len()).filter(|it| sections[*it].is_road);
            let roads: Vec<usize> = roads.collect();
            let its = &sections[roads[section.index(roads.len())]];
            let mut at = point_on(&its.way, its.long * f32::from(part) / 8.0);
            at.east += east as f32 * 300.0;
            let (way, metres) = Network::get().lorries_by(at).expect("it is close");
            let side = rails.holder_on((way, metres));
            rails.road_is_cut(at, side);
            for delay in [0, 1] {
                // It stays so once the crews have looked who holds it.
                goes_on(&mut rails, &mut sectors, 1 + delay..2 + delay);
                prop_assert!(rails.cuts_on(way).any(|it| it.at == at));
                for sector in &sectors {
                    prop_assert!(sector.convoys.cut_by_raiders.contains(&at));
                }
                let owner = rails.broken[0].side;
                prop_assert!(rails.is_cut_near(owner, at.into()));
                prop_assert!(!rails.is_cut_near(owner.other(), at.into()));
            }
        }

        /// Men cut the tracks of their enemies where they stand, and never their own.
        #[test]
        fn men_cut_only_what_the_enemy_has(seed: u64, section in any::<prop::sample::Index>(), part in 1..8_u8) {
            let (mut rails, mut sectors) = front(seed);
            for unit in sectors.iter_mut().flat_map(|it| &mut it.units) {
                unit.platoons.iter_mut().for_each(|it| it.men = 0);
            }
            let tracks: Vec<usize> = (0..Network::get().sections.len())
                .filter(|it| !Network::get().sections[*it].is_road).collect();
            let section = tracks[section.index(tracks.len())];
            let its = &Network::get().sections[section];
            let on = (section, its.long * f32::from(part) / 8.0);
            let at = point_on(&its.way, on.1);
            let land = sectors[0].land;
            sectors[0].army.groups.push(crate::Group::arriving(land, 50, 0, at));
            rails.crews.clear();
            goes_on(&mut rails, &mut sectors, 0..300);
            rails.crews.clear();
            let is_theirs = rails.holder_on(on) == Side::Soviets;
            let mut cuts = rails.broken.iter().filter(|it| !it.is_road).peekable();
            prop_assert_eq!(cuts.peek().is_none(), is_theirs);
            prop_assert!(cuts.all(|it| it.by == Cut::Raiders && it.at.distance(at) <= CUTS_APART));
        }
    }
}
