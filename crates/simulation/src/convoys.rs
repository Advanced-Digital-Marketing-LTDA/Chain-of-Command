//! The trucks and horse sleds of both sides, which take everything from the depots to whoever needs it.

mod drops;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::air::Deeds;
use crate::battle::PLATOON;
use crate::closed_ways::{NEEDS_A_ROAD_WITHIN, closes};
use crate::day::{DAY, HOUR};
use crate::points::{Holders, TAKEN_WITHIN};
use crate::railways::RailNews;
use crate::soviets::advance;
use crate::supply::{A_SHELL_WEIGHS, Books, Good, Goods, Priority, RUNS_SHORT_BELOW};
use crate::terrain::{Mover, Point};
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::{PLATOONS, Unit};
use crate::war::steps_in;
use crate::water::Frozen;
use crate::{Ground, Place, Sector, SeededRandom, Side, StrategicPoint, UnitBattle};

/// What a truck of the time carries, in kg, or a column of five sleds with 300 kg each, and what a man weighs
/// with everything he has on him.
const CARRIES: f32 = 1_500.0;
const A_MAN_WEIGHS: f32 = 75.0;
/// How long it takes to load a truck or a column of sleds by hand or to unload it, and how many of each a depot
/// can load at a time.
const LOADS_FOR: u64 = steps_in(40 * 60);
const LOADED_AT_A_TIME: usize = 6;
/// Fuel for each km, in kg, with what the engine burns while it stands.
const BURNS_A_KM: f32 = 1.0;
/// Oats for each km that a column of sleds goes, in kg. A horse at work gets 5.4 kg of them a day, and goes 30 km
/// for it. Those that rest eat hay from the farms around.
const EATS_A_KM: f32 = 0.9;
/// How far a horse can go in a day, in metres. Nobody is supplied from further away.
const HORSES_GO: f32 = 30_000.0;
/// A truck is unloaded this close to whoever needs it, in metres. They fetch it from there.
const UNLOADS_WITHIN: f32 = 500.0;
/// A truck doesn't set out with less than this, unless someone runs short.
const WORTH_A_TRIP: f32 = 400.0;

/// Once there is no way to someone, or not enough fuel for it, the Staff looks for one again after this long.
const LOOKS_AGAIN_AFTER: u64 = HOUR;
/// Trucks and sleds without a way back look for one this often, and whenever a place changes hands.
const STRANDED_LOOKS_EVERY: u64 = steps_in(15 * 60);
/// Trucks keep this far away from enemies that their Staff knows of, and from where others were lost for so
/// long after they should have been back.
const AVOIDS_WITHIN: f32 = 300.0;
/// In the great forests north of Lake Ladoga Soviet trucks can't get around whoever stands on their road: they
/// don't drive through woods or swamps this close to them, in metres. Only this far from either end of their way
/// do they have tracks.
const NO_WAY_AROUND: f32 = 2_000.0;
const FROM_THE_ROAD: f32 = 1_500.0;
const AVOIDS_FOR: u64 = DAY;
/// Enemies this close can stop one, with this chance for every minute.
const ATTACKED_WITHIN: f32 = 250.0;
const IS_STOPPED: f32 = 0.1;
/// Chance for one under the shells of the guns, for each piece of the battle.
const IS_SHELLED: f32 = 0.015;
/// Everyone else on the same stretch of a road slows a truck down by this much.
const CROWDED_WITHIN: f32 = 100.0;
const EACH_SLOWS: f32 = 0.5;
/// A road is full if trucks have been held up on it for so many minutes since the last Supply Report.
const FULL_AFTER: u64 = steps_in(30 * 60);
const ON_A_ROAD: f32 = 60.0;

/// When the Staff writes about its Supply, every day.
const WRITES_AT: u64 = 6 * HOUR;

/// Shells that the guns of each side keep beside them, Finns first.
const SHELLS_KEPT: [f32; 2] = [2_400.0, 4_000.0];
/// Fire rations for each man that come each midnight.
const FIRE_RATIONS_A_DAY: f32 = 2.0;
/// It takes so many nights to replace all trucks of a side.
const REPLACED_WITHIN: usize = 12;
/// Fuel for each truck that comes each midnight, in kg. One that is always on the long roads of the Isthmus
/// burns about as much.
const FUEL_FOR_A_TRUCK: f32 = 350.0;

/// What takes supplies to whoever needs them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transport {
    Truck,
    /// A column of five sleds, with a horse before each. It is slower on roads, but it needs no fuel, goes on in
    /// a snowstorm, and crosses deep snow and ice that bears no truck.
    Sleds,
}

impl Transport {
    /// The faster ones, which are loaded first, come first.
    pub const ALL: [Self; 2] = [Self::Truck, Self::Sleds];

    /// How many of them a side has as long as none are lost.
    pub(crate) fn of(self, land: Land, side: Side) -> usize {
        let (finns, soviets) = (&land.finns, &land.soviets);
        match (self, side) {
            (Self::Truck, Side::Finns) => finns.trucks,
            (Self::Truck, Side::Soviets) => soviets.trucks,
            (Self::Sleds, Side::Finns) => finns.sleds,
            (Self::Sleds, Side::Soviets) => soviets.sleds,
        }
    }

    fn mover(self, side: Side) -> Mover {
        match (self, side) {
            (Self::Truck, Side::Finns) => Mover::Trucks,
            (Self::Truck, Side::Soviets) => Mover::SovietTrucks,
            (Self::Sleds, Side::Finns) => Mover::Sleds,
            (Self::Sleds, Side::Soviets) => Mover::SovietSleds,
        }
    }

    /// What it uses up on a way this long and back.
    fn uses(self, metres: f32) -> Goods {
        let km = 2.0 * metres / 1_000.0;
        match self {
            Self::Truck => Goods::of(Good::Fuel, km * BURNS_A_KM),
            Self::Sleds => Goods::of(Good::Food, km * EATS_A_KM),
        }
    }

    /// The longest way that it goes to anyone, in metres.
    fn goes_up_to(self) -> f32 {
        match self {
            Self::Truck => f32::INFINITY,
            Self::Sleds => HORSES_GO,
        }
    }

    /// How long it takes from when it sets out on a way this long until it can set out again, at least. Horses
    /// rest after they are back.
    fn is_away_for(self, metres: f32) -> u64 {
        match self {
            Self::Truck => 0,
            Self::Sleds => (2.0 * metres / HORSES_GO * DAY as f32) as u64,
        }
    }

    /// What comes for it each midnight.
    fn needs_a_day(self) -> Goods {
        match self {
            Self::Truck => Goods::of(Good::Fuel, FUEL_FOR_A_TRUCK),
            Self::Sleds => self.uses(HORSES_GO / 2.0),
        }
    }

    /// What the Staff doesn't load at a depot, because its horses eat it on the way.
    fn leaves(self) -> Goods {
        match self {
            Self::Truck => Goods::default(),
            Self::Sleds => self.uses(self.goes_up_to()),
        }
    }
}

/// Where the goods of a side come in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Depot {
    at: Point,
    side: Side,
    goods: Goods,
    /// New men who wait for a ride.
    men: usize,
    /// Whether the side holds it, if it is a station of another division.
    lent: Option<bool>,
}

impl Depot {
    /// Whether its side still has it.
    fn is_held(&self, holders: &Holders) -> bool {
        self.lent
            .unwrap_or_else(|| holders.holder_at(self.at) == self.side)
    }
}

/// Whom a truck is for: a company of the Finns or a group of the Soviets, or the guns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum To {
    Unit(usize),
    Guns,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Doing {
    /// At its depot, with nothing to do.
    Waiting,
    Loading(u64),
    Driving,
    Unloading(u64),
    Returning,
}

/// Someone whom none of these from this depot could get to and back when the Staff last looked.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct NoWay {
    by: Transport,
    depot: usize,
    side: Side,
    to: To,
    until: u64,
}

/// A truck with its cargo, or a column of sleds, which makes its trips in the same way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Truck {
    by: Transport,
    side: Side,
    at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    depot: usize,
    to: To,
    /// Where they are, as far as the Staff knew.
    there: Point,
    doing: Doing,
    goods: Goods,
    men: usize,
    /// What it has delivered on this trip.
    brought: Goods,
    men_brought: usize,
    arrives_at: u64,
    /// When the Staff gives it up.
    due_back: u64,
    /// When it can set out again after this trip.
    is_rested_at: u64,
    is_lost: bool,
    /// Why it is on its way.
    event: Option<EventId>,
}

/// What was lost: whose it was, whom it was for, and why it was on its way.
pub(crate) type LostTruck = ((Side, Transport), Option<Who>, Option<EventId>);

impl Truck {
    fn waiting(by: Transport, depot: usize, side: Side, at: Point) -> Self {
        Self {
            by,
            side,
            at,
            way: Vec::new(),
            depot,
            to: To::Guns,
            there: at,
            doing: Doing::Waiting,
            goods: Goods::default(),
            men: 0,
            brought: Goods::default(),
            men_brought: 0,
            arrives_at: 0,
            due_back: 0,
            is_rested_at: 0,
            is_lost: false,
            event: None,
        }
    }

    /// Sets out on the way back to this depot, if its side still has one.
    fn leaves_for(&mut self, home: Option<(usize, Vec<Point>)>) {
        self.doing = Doing::Returning;
        self.way.clear();
        if let Some((depot, way)) = home {
            self.depot = depot;
            self.way = way;
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn by(&self) -> Transport {
        self.by
    }

    fn mover(&self) -> Mover {
        self.by.mover(self.side)
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    pub fn at(&self) -> Point {
        self.at
    }

    /// What it carries now, and how many new men.
    pub fn cargo(&self) -> (Goods, usize) {
        (self.goods, self.men)
    }

    /// When it should get there.
    pub fn arrives_at(&self) -> u64 {
        self.arrives_at
    }

    /// The next point on its way, if it is moving.
    pub fn goes_to(&self) -> Option<Point> {
        let moves = matches!(self.doing, Doing::Driving | Doing::Returning);
        self.way.last().copied().filter(|_| moves)
    }

    /// Whom it is for, or nobody if it is for the guns.
    fn is_for(&self) -> Option<Who> {
        match (self.to, self.side) {
            (To::Guns, _) => None,
            (To::Unit(unit), Side::Finns) => Some(Who::Company(unit)),
            (To::Unit(group), Side::Soviets) => Some(Who::Soviets(group)),
        }
    }

    /// Whether it is on its way to someone.
    fn is_underway(&self) -> bool {
        !matches!(self.doing, Doing::Waiting | Doing::Returning)
    }
}

pub(crate) fn weight(goods: Goods, men: usize) -> f32 {
    goods.weight() + men as f32 * A_MAN_WEIGHS
}

/// Someone who lacks something, as far as the Staff knows.
#[derive(Clone, Copy, Debug)]
struct Need {
    to: To,
    at: Point,
    wants: Goods,
    kept: Goods,
    men: usize,
    priority: Priority,
}

impl Need {
    /// How badly they need what this depot has, from 0 to 1.
    fn shortage(&self, depot: &Depot) -> f32 {
        let lacks = |good: &Good| self.kept[*good] > 0.0 && depot.goods[*good] > 0.0;
        let goods = Good::ALL.into_iter().filter(lacks);
        let goods = goods.map(|good| self.wants[good] / self.kept[good]);
        let men = if depot.men > 0 {
            self.men as f32 / (PLATOONS * PLATOON) as f32
        } else {
            0.0
        };
        goods.fold(men, f32::max)
    }
}

/// Where a truck was lost, and when the Staff misses it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Wreck {
    side: Side,
    at: Point,
    known_at: u64,
}

/// Something that was lost on the way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Loss {
    by: Transport,
    /// When the Staff finds out.
    known_at: u64,
    goods: Goods,
    men: usize,
}

/// What the Branch General regularly hears about their Supply. What the companies have is only what they
/// have written.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SupplyReport {
    pub written_at: u64,
    /// What reached the companies and the guns since the last one.
    pub came: Goods,
    pub men_came: usize,
    /// What was lost on the way.
    pub lost: Goods,
    pub men_lost: usize,
    pub trucks_lost: usize,
    /// Columns of sleds.
    pub sleds_lost: usize,
    /// Trucks and columns of sleds that are left, and what the depots have.
    pub trucks: usize,
    pub sleds: usize,
    pub depots: Goods,
    pub men_waiting: usize,
    /// The companies that run short, and of what.
    pub short: Vec<(usize, Good)>,
    /// The companies that neither trucks nor sleds can reach, and the place that the enemy has taken between them
    /// and their supplies, if that is why.
    pub cut_off: Vec<(usize, Option<Place>)>,
    /// Roads that are crowded and roads with enemies on them, by their number in the Sector.
    pub full_roads: Vec<usize>,
    pub cut_roads: Vec<usize>,
    /// What came by train, and why what is missing didn't.
    pub rail: RailNews,
}

/// Why nothing gets to a company.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct CutOff {
    /// The Strategic Point that the enemy holds on the way to it. There is none if other enemies or the ground
    /// are in the way.
    by: Option<Point>,
}

/// Everything that is on its way in the sector, and where it comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Convoys {
    depots: Vec<Depot>,
    trucks: Vec<Truck>,
    /// For each company of the Finns.
    priorities: Vec<Priority>,
    /// The companies that nothing could reach the last time that something was to go there, or that a place
    /// changed hands.
    cut_off: Vec<Option<CutOff>>,
    /// Every place that is closed to each side, because the enemy holds it, and those of them that belong to other
    /// divisions.
    closed: [Vec<Point>; 2],
    pub(crate) closed_elsewhere: [Vec<Point>; 2],
    /// What aircraft carry to those whom nothing else can reach, by the number of their flight.
    in_the_air: Vec<(u32, Side, Goods)>,
    /// The Staff doesn't look for a way to these again yet.
    no_way: Vec<NoWay>,
    /// What the Soviet guns have beside them, in kg.
    soviet_shells: f32,
    /// For how long trucks of the Finns have been held up on each road.
    held_up: Vec<u64>,
    losses: Vec<Loss>,
    wrecks: Vec<Wreck>,
    /// What the next Supply Report will say has arrived.
    came: Goods,
    men_came: usize,
    /// Where the supplies of each side come next, if they don't come to all of its stations.
    stations: [Option<Point>; 2],
    /// Where raiders have cut roads.
    pub(crate) cut_by_raiders: Vec<Point>,
    /// What the Finns here know of their trains.
    pub(crate) rail: RailNews,
    /// The cut that the general wants the repair crews to mend first.
    pub(crate) mend_first: Option<Place>,
    /// What has come for each side, and was used or lost, except by groups.
    books: [Books; 2],
    report: Option<SupplyReport>,
}

/// What comes for a side each midnight if it holds all its supply points.
fn a_day_for(land: Land, side: Side) -> Goods {
    let (mut goods, shells) = match side {
        Side::Finns => {
            let men = land.finns.companies.len() * PLATOONS * PLATOON;
            let goods = Goods::for_a_day(men, 0, FIRE_RATIONS_A_DAY);
            (goods, land.finns.shells_a_day as f32)
        }
        Side::Soviets => {
            let goods = {
                let forces = &land.soviets;
                Goods::for_a_day(forces.men_to_feed, forces.tanks_to_fuel, FIRE_RATIONS_A_DAY)
            };
            (goods, land.soviets.shells_a_day)
        }
    };
    for by in Transport::ALL {
        goods += by.needs_a_day().times(by.of(land, side) as f32);
    }
    goods[Good::Shells] = shells * A_SHELL_WEIGHS;
    goods
}

fn number(side: Side) -> usize {
    match side {
        Side::Finns => 0,
        Side::Soviets => 1,
    }
}

impl Convoys {
    /// Everyone has what they need, and the depots have enough for a day, except shells.
    pub fn at_first(land: Land) -> Self {
        let companies = land.finns.companies.len();
        let is_near = |it: &&StrategicPoint| it.is_a_depot() && !land.is_far_behind(it);
        let depots: Vec<Depot> = land
            .points
            .iter()
            .filter(is_near)
            .map(|point| {
                let own = |it: &&StrategicPoint| is_near(it) && it.belongs_to == point.belongs_to;
                let share = 1.0 / land.points.iter().filter(own).count() as f32;
                let mut goods = a_day_for(land, point.belongs_to).times(share);
                goods[Good::Shells] = 0.0;
                Depot {
                    at: point.place.into(),
                    side: point.belongs_to,
                    goods,
                    men: 0,
                    lent: None,
                }
            })
            .collect();
        let sides = [Side::Finns, Side::Soviets].into_iter();
        let all = sides.flat_map(|side| Transport::ALL.map(|by| (side, by)));
        let trucks = all.flat_map(|(side, by)| {
            let own: Vec<usize> = (0..depots.len())
                .filter(|index| depots[*index].side == side)
                .collect();
            let depots = &depots;
            (0..by.of(land, side)).map(move |truck| {
                let depot = own[truck % own.len()];
                Truck::waiting(by, depot, side, depots[depot].at)
            })
        });
        Self {
            trucks: trucks.collect(),
            depots,
            priorities: vec![Priority::default(); companies],
            cut_off: vec![None; companies],
            closed: Default::default(),
            closed_elsewhere: Default::default(),
            in_the_air: Vec::new(),
            no_way: Vec::new(),
            soviet_shells: land.soviets.shells_a_day * A_SHELL_WEIGHS,
            held_up: vec![0; land.ground.roads.len()],
            losses: Vec::new(),
            wrecks: Vec::new(),
            came: Goods::default(),
            men_came: 0,
            stations: [None; 2],
            cut_by_raiders: Vec::new(),
            rail: RailNews::default(),
            mend_first: None,
            books: [Books::default(); 2],
            report: None,
        }
    }

    /// Both sides use up these goods at their depots.
    #[cfg(test)]
    pub(crate) fn depots_use_up(&mut self, goods: &[Good]) {
        for depot in &mut self.depots {
            for good in goods {
                let used = std::mem::take(&mut depot.goods[*good]);
                self.books[number(depot.side)].used += Goods::of(*good, used);
            }
        }
    }

    /// The Finns have used this.
    pub(crate) fn finns_use(&mut self, goods: Goods) {
        self.books[number(Side::Finns)].used += goods;
    }

    /// New men who wait for a ride or are on their way.
    pub(crate) fn new_men(&self) -> usize {
        let waiting: usize = self.depots.iter().map(|it| it.men).sum();
        let finns = self.trucks.iter().filter(|it| it.side == Side::Finns);
        waiting + finns.map(|it| it.men).sum::<usize>()
    }

    pub(crate) fn places_held_by(&self, side: Side, holders: &Holders) -> Vec<Point> {
        let held = self.held_by(side, holders).into_iter();
        held.map(|depot| self.depots[depot].at).collect()
    }

    fn held_by(&self, side: Side, holders: &Holders) -> Vec<usize> {
        let holds = |index: &usize| {
            let depot = &self.depots[*index];
            depot.side == side && depot.is_held(holders)
        };
        (0..self.depots.len()).filter(holds).collect()
    }

    /// What the country sends to a side at midnight in a Sector that is played alone, as far as it gets
    /// through: goods, `men` and some trucks for those that were lost. Returns how many men and shells came.
    fn arrive(&mut self, side: Side, holders: &Holders, men: usize) -> (usize, usize) {
        let held = self.held_by(side, holders);
        if held.is_empty() {
            return (0, 0);
        }
        // It gets less the more of its own it has lost.
        let came = a_day_for(holders.land(), side).times(holders.supply(side));
        self.books[number(side)].came += came;
        for (place, &depot) in held.iter().enumerate() {
            let depot = &mut self.depots[depot];
            depot.goods += came.times(1.0 / held.len() as f32);
            depot.men += men / held.len() + usize::from(place < men % held.len());
        }
        self.gets_trucks(side, holders);
        (men, (came[Good::Shells] / A_SHELL_WEIGHS).round() as usize)
    }

    /// New trucks and sleds for some of those that were lost come to where the supplies of a side come, or to
    /// another depot of its own.
    pub(crate) fn gets_trucks(&mut self, side: Side, holders: &Holders) {
        let held = self.held_by(side, holders);
        let is_chosen =
            |depot: &&usize| Some(self.depots[**depot].at) == self.stations[number(side)];
        let Some(&depot) = held.iter().find(is_chosen).or(held.first()) else {
            return;
        };
        for by in Transport::ALL {
            let left = self
                .trucks
                .iter()
                .filter(|it| (it.side, it.by) == (side, by));
            let enough = by.of(holders.land(), side);
            let lacks = enough.saturating_sub(left.count());
            let come = lacks.min(enough.div_ceil(REPLACED_WITHIN));
            let new = Truck::waiting(by, depot, side, self.depots[depot].at);
            self.trucks.extend(std::iter::repeat_n(new, come));
        }
    }

    /// The supplies of a side come to this station from now on, or to its own ones if there is none.
    pub(crate) fn comes_to(&mut self, side: Side, station: Option<Point>) {
        self.stations[number(side)] = station;
        let Some(at) = station else { return };
        let mut own = self.depots.iter();
        if !own.any(|depot| depot.side == side && depot.at == at) {
            self.depots.push(Depot {
                at,
                side,
                goods: Goods::default(),
                men: 0,
                lent: Some(true),
            });
        }
    }

    /// Finns who have just arrived bring all their trucks and supplies with them to this station.
    pub(crate) fn arrive_at(&mut self, station: Point) {
        self.comes_to(Side::Finns, Some(station));
        let is_it = |depot: &Depot| depot.side == Side::Finns && depot.at == station;
        let there = self.depots.iter().position(is_it);
        let there = there.expect("supplies come there now");
        let mut brought = Goods::default();
        let own = self.depots.iter_mut().filter(|it| it.side == Side::Finns);
        for depot in own {
            brought += std::mem::take(&mut depot.goods);
        }
        self.depots[there].goods = brought;
        for truck in self.trucks.iter_mut().filter(|it| it.side == Side::Finns) {
            *truck = Truck::waiting(truck.by, there, Side::Finns, station);
        }
    }

    pub(crate) fn station(&self, side: Side) -> Option<Point> {
        self.stations[number(side)]
    }

    pub(crate) fn uses_other_stations(&self) -> bool {
        self.depots.iter().any(|depot| depot.lent.is_some())
    }

    /// Who holds the stations of other divisions by now.
    pub(crate) fn other_stations_are_held(&mut self, is_held: impl Fn(Side, Point) -> bool) {
        for depot in &mut self.depots {
            depot.lent = depot.lent.map(|_| is_held(depot.side, depot.at));
        }
    }

    /// Whether the Soviet guns have the shells for a barrage. They fire them if they do.
    pub fn fires_a_barrage(&mut self, shells: u64) -> bool {
        let weigh = shells as f32 * A_SHELL_WEIGHS;
        let has_them = self.soviet_shells >= weigh;
        if has_them {
            self.soviet_shells -= weigh;
            self.books[number(Side::Soviets)].used += Goods::of(Good::Shells, weigh);
        }
        has_them
    }

    /// Where the goods of either side come in.
    pub(crate) fn stations(&self) -> impl Iterator<Item = Point> {
        self.depots.iter().map(|it| it.at)
    }

    /// Shells land around a place.
    pub fn are_shelled(
        &mut self,
        within: impl Fn(Point) -> bool,
        random: &mut SeededRandom,
    ) -> Vec<LostTruck> {
        for truck in &mut self.trucks {
            if within(truck.at) && random.chance(IS_SHELLED) {
                truck.is_lost = true;
            }
        }
        self.miss_those_lost()
    }

    fn miss_those_lost(&mut self) -> Vec<LostTruck> {
        let lost = self.trucks.iter().filter(|truck| truck.is_lost);
        let lost = lost
            .map(|it| ((it.side, it.by), it.is_for(), it.event))
            .collect();
        let wrecks = self.trucks.iter().filter(|truck| truck.is_lost);
        self.wrecks.extend(wrecks.map(|truck| Wreck {
            side: truck.side,
            at: truck.at,
            known_at: truck.due_back,
        }));
        let (losses, books) = (&mut self.losses, &mut self.books);
        self.trucks.retain(|truck| {
            if truck.is_lost {
                books[number(truck.side)].lost += truck.goods;
            }
            if truck.is_lost && truck.side == Side::Finns {
                losses.push(Loss {
                    by: truck.by,
                    known_at: truck.due_back,
                    goods: truck.goods,
                    men: truck.men,
                });
            }
            !truck.is_lost
        });
        lost
    }

    /// What is on its way to them already.
    fn underway(&self, side: Side, need: &Need) -> (Goods, usize) {
        let mut on_the_way = (Goods::default(), 0);
        let for_them = |truck: &&Truck| {
            let is_near = side == Side::Soviets
                && need.to != To::Guns
                && truck.to != To::Guns
                && truck.there.distance(need.at) <= UNLOADS_WITHIN;
            truck.side == side && truck.is_underway() && (truck.to == need.to || is_near)
        };
        for truck in self.trucks.iter().filter(for_them) {
            on_the_way.0 += truck.goods;
            on_the_way.1 += truck.men;
        }
        on_the_way
    }
}

/// The part of this that fits on a truck or a column of sleds.
fn fits(goods: Goods, men: usize) -> (Goods, usize) {
    let part = (CARRIES / weight(goods, men)).min(1.0);
    (goods.times(part), (men as f32 * part) as usize)
}

impl Sector {
    /// The trucks and the columns of sleds of both sides.
    pub fn trucks(&self) -> &[Truck] {
        &self.convoys.trucks
    }

    /// The newest one, if there is any yet.
    pub fn supply_report(&self) -> Option<&SupplyReport> {
        self.convoys.report.as_ref()
    }

    /// How soon a company gets what it needs.
    pub fn priority(&self, unit: usize) -> Priority {
        self.convoys.priorities[unit]
    }

    pub(crate) fn prioritises(&mut self, unit: usize, priority: Priority) {
        self.convoys.priorities[unit] = priority;
    }

    /// Whatever gets through to both sides at midnight, with these new men for the Finns. Returns how
    /// many of them and how many shells came.
    pub(crate) fn depots_are_filled(&mut self, men: usize) -> (usize, usize) {
        self.convoys.arrive(Side::Soviets, &self.holders, 0);
        self.convoys.arrive(Side::Finns, &self.holders, men)
    }

    /// What comes for a side each day, whether it gets through or not.
    pub(crate) fn needs_a_day(&self, side: Side) -> Goods {
        a_day_for(self.land, side)
    }

    /// What a side has at the station where its supplies come now.
    pub(crate) fn at_the_station(&self, side: Side) -> Goods {
        let station = self.convoys.station(side);
        let mut depots = self.convoys.depots.iter();
        let depot = depots.find(|it| it.side == side && Some(it.at) == station);
        depot.map_or_else(Goods::default, |it| it.goods)
    }

    /// A train is unloaded at this station.
    pub(crate) fn train_comes(&mut self, side: Side, station: Point, goods: Goods, men: usize) {
        let mut depots = self.convoys.depots.iter_mut();
        let depot = depots.find(|it| it.side == side && it.at == station);
        let depot = depot.expect("supplies come there");
        depot.goods += goods;
        self.convoys.books[number(side)].came += goods;
        let to_engineers = if side == Side::Finns {
            self.engineers_get_some_of(men)
        } else {
            0
        };
        let mut depots = self.convoys.depots.iter_mut();
        let depot = depots.find(|it| it.side == side && it.at == station);
        depot.expect("it has just come").men += men - to_engineers;
        if side == Side::Finns {
            self.convoys.rail.came += 1;
            let shells = (goods[Good::Shells] / A_SHELL_WEIGHS).round() as usize;
            self.depots_get_more(shells, men);
            if self.convoys.rail.cut.is_none() {
                self.railway_works();
            }
        }
    }

    /// A train for them was lost with everything on it.
    pub(crate) fn train_is_lost(&mut self, side: Side, at: Point, goods: Goods, men: usize) {
        if side == Side::Finns {
            let rail = &mut self.convoys.rail;
            rail.lost += 1;
            rail.goods_lost += goods;
            rail.men_lost += men;
        }
        self.a_train_is_missed(side, at);
    }

    /// Counts what is here when the War begins, or when a division arrives.
    pub(crate) fn begins_its_books(&mut self) {
        for side in [Side::Finns, Side::Soviets] {
            let there = self.books(side).there;
            self.convoys.books[number(side)].came = there;
        }
        for group in &self.army.groups {
            self.convoys.books[number(Side::Soviets)].came -= group.stores.goods;
        }
    }

    /// What became of everything that a side has had here. What is still on a railway isn't in it, and what
    /// groups bring over from another Sector came in that one.
    pub fn books(&self, side: Side) -> Books {
        let mut books = self.convoys.books[number(side)];
        for depot in self.convoys.depots.iter().filter(|it| it.side == side) {
            books.there += depot.goods;
        }
        for truck in self.convoys.trucks.iter().filter(|it| it.side == side) {
            books.there += truck.goods;
        }
        for (.., goods) in self.convoys.in_the_air.iter().filter(|it| it.1 == side) {
            books.there += *goods;
        }
        match side {
            Side::Finns => {
                let shells = self.guns.shells() as f32 * A_SHELL_WEIGHS;
                books.there += Goods::of(Good::Shells, shells);
                for unit in &self.units {
                    let mut stores = unit.stores;
                    books.used += stores.counts();
                    if unit.everyone() > 0 {
                        books.there += stores.goods;
                    } else {
                        books.lost += stores.goods;
                    }
                }
            }
            Side::Soviets => {
                books.there += Goods::of(Good::Shells, self.convoys.soviet_shells);
                books += self.army.books();
            }
        }
        books
    }

    /// The general's Order of what to mend first, as long as there is something to mend.
    pub(crate) fn mends_first(&self, side: Side) -> Option<Place> {
        self.convoys.mend_first.filter(|_| side == Side::Finns)
    }

    /// Men who are out to cut roads and railways, and whose they are: Patrols that look around, and small
    /// groups of Soviets who go for the supplies of the Finns.
    pub(crate) fn raiders(&self) -> Vec<(Side, Point)> {
        let patrols = self.units.iter().flat_map(Unit::patrols);
        let patrols = patrols
            .filter(|it| it.is_looking())
            .map(|it| (Side::Finns, it.at()));
        let goes_for_supplies = |group: &&crate::Group| {
            let mut points = self.land.points.iter().filter(|it| it.is_a_depot());
            points.any(|it| it.place == group.aim.target)
        };
        let groups = self.army.groups.iter();
        let groups = groups.filter(|it| it.is_there() && !it.fights && !it.is_retreating());
        let groups = groups.filter(goes_for_supplies);
        patrols
            .chain(groups.map(|it| (Side::Soviets, it.at)))
            .collect()
    }

    /// The closest place on a road or railway by which the Soviets get their supplies, well in front of the
    /// line and within so many metres. Only on the Isthmus can anyone cut one.
    pub(crate) fn supply_way_near(&self, from: Point, within: f32) -> Option<Place> {
        const AHEAD: f32 = 800.0;
        if !self.has_generals_above() {
            return None;
        }
        let near = crate::Isthmus::get().ways_near(from, within);
        let is_theirs = |at: &Point| {
            !self.land.is_behind_the_line(*at) && self.land.away_from_the_line(*at) >= AHEAD
        };
        let all = near.filter(is_theirs);
        let nearest = all.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        nearest.map(Place::from)
    }

    /// Whether a road by which the enemies of this side get their supplies is this close.
    pub(crate) fn is_by_a_road_of_the_enemy(&self, side: Side, at: Point, within: f32) -> bool {
        let is_behind = self.land.is_behind_the_line(at);
        is_behind == (side == Side::Soviets) && self.land.ground.away_from_roads(at) <= within
    }

    /// Whoever takes a depot destroys what is there. The new men get away.
    pub(crate) fn depots_fall(&mut self) {
        for index in 0..self.convoys.depots.len() {
            let depot = &mut self.convoys.depots[index];
            if depot.is_held(&self.holders) {
                continue;
            }
            let had_any = depot.goods.weight() > 0.0 || depot.men > 0;
            let goods = std::mem::take(&mut depot.goods);
            let (at, side) = (depot.at, depot.side);
            self.convoys.books[number(side)].lost += goods;
            let men = std::mem::take(&mut depot.men);
            if side == Side::Finns {
                self.replacements.wait(men);
            }
            for truck in &mut self.convoys.trucks {
                let is_there = matches!(truck.doing, Doing::Waiting | Doing::Loading(_));
                let is_near = truck.at.distance(at) <= TAKEN_WITHIN;
                truck.is_lost |= truck.side == side && is_there && is_near;
            }
            let lost = self.convoys.miss_those_lost();
            if had_any || !lost.is_empty() {
                self.depot_is_lost(side, at, lost);
            }
        }
    }

    /// Bombs fall within `reach` metres of this place, and destroy this part of the goods there.
    pub(crate) fn depots_are_bombed(
        &mut self,
        middle: Point,
        reach: f32,
        part: f32,
        drops: EventId,
    ) -> Deeds {
        let mut deeds = Deeds::default();
        for index in 0..self.convoys.depots.len() {
            let depot = &mut self.convoys.depots[index];
            if !depot.at.is_within(reach, middle) || depot.goods.weight() == 0.0 || part == 0.0 {
                continue;
            }
            let goods = depot.goods.times(part);
            depot.goods -= goods;
            let (side, at) = (depot.side, depot.at);
            self.convoys.books[number(side)].lost += goods;
            deeds.to(side).goods += goods.weight();
            deeds.destroyed = Some(part);
            let what = What::DepotIsBombed(side, at.into());
            self.happens(Self::staff_of(side), what, [drops]);
        }
        deeds
    }

    /// One piece of the battle for every truck.
    pub(crate) fn convoys_go_on(&mut self) {
        let mut trucks = std::mem::take(&mut self.convoys.trucks);
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let platoons = platoons.filter(|it| it.is_on_the_way()).map(|it| it.at);
        let groups = self.army.groups.iter().filter(|it| it.is_there());
        let groups = groups.filter(|it| it.goes_to().is_some()).map(|it| it.at);
        let driving = trucks.iter().filter(|it| it.goes_to().is_some());
        let on_the_move: Vec<Point> = platoons
            .chain(groups)
            .chain(driving.map(|it| it.at))
            .collect();
        for truck in &mut trucks {
            self.truck_goes_on(truck, &on_the_move);
        }
        self.convoys.trucks = trucks;
    }

    fn truck_goes_on(&mut self, truck: &mut Truck, on_the_move: &[Point]) {
        let now = self.steps;
        match truck.doing {
            Doing::Waiting => {}
            Doing::Loading(until) if now < until => {}
            Doing::Loading(_) => truck.doing = Doing::Driving,
            Doing::Driving => {
                self.drives(truck, on_the_move);
                if truck.way.is_empty() {
                    self.truck_arrives(truck);
                }
            }
            Doing::Unloading(until) if now < until => {}
            Doing::Unloading(_) => {
                self.is_unloaded(truck);
                self.goes_home(truck);
            }
            Doing::Returning => {
                self.drives(truck, on_the_move);
                let depot = self.convoys.depots[truck.depot];
                let is_back = truck.at.distance(depot.at) < 1.0;
                if is_back && depot.is_held(&self.holders) {
                    self.is_back(truck);
                } else if truck.way.is_empty() && now.is_multiple_of(STRANDED_LOOKS_EVERY) {
                    // There was no way back until now.
                    self.goes_home(truck);
                }
            }
        }
    }

    fn drives(&mut self, truck: &mut Truck, on_the_move: &[Point]) {
        let from = truck.at;
        if truck.way.is_empty() || self.is_held_up_by_a_storm(truck) {
            return;
        }
        let is_on_a_road = self.land.ground.ground(from) == Ground::Road;
        // It is one of them itself.
        let near = |at: &&Point| at.distance(from) <= CROWDED_WITHIN;
        let others = on_the_move.iter().filter(near).count().saturating_sub(1);
        let slows = if is_on_a_road {
            1.0 + EACH_SLOWS * others as f32
        } else {
            1.0
        };
        if slows > 1.0 && truck.side == Side::Finns {
            for (road, held_up) in self.convoys.held_up.iter_mut().enumerate() {
                if self.land.ground.away_from_road(road, from) <= ON_A_ROAD {
                    *held_up += UnitBattle::PIECE;
                }
            }
        }
        let seconds = UnitBattle::SECONDS as f32 * self.holders.haste(truck.side, from) / slows;
        let mover = truck.mover();
        truck.at = advance(self.land, from, &mut truck.way, mover, self.steps, seconds);
    }

    /// Engines give up in a snowstorm, and horses go on slowly.
    fn is_held_up_by_a_storm(&self, truck: &Truck) -> bool {
        truck.by == Transport::Truck && self.land.weather(truck.at, self.steps).is_a_storm()
    }

    /// How many trucks of both sides stand still in a snowstorm.
    pub(crate) fn trucks_held_up(&self) -> usize {
        let trucks = self.convoys.trucks.iter();
        let waits = |truck: &&Truck| !truck.way.is_empty() && self.is_held_up_by_a_storm(truck);
        trucks.filter(waits).count()
    }

    /// Trucks and sleds whose way leads over ice that doesn't bear them any more stop on firm ground, and look
    /// for another way from there.
    pub(crate) fn trucks_plan_again(&mut self, (before, ice): (Frozen, Frozen)) {
        let ground = &self.land.ground;
        for truck in &mut self.convoys.trucks {
            let mover = truck.mover();
            let has_thawed = |way: &[Point]| ground.has_thawed(way, mover, before, ice);
            if has_thawed(&truck.way) || has_thawed(&[truck.at]) {
                truck.way = ground.way_ashore(truck.at, mover, ice);
            }
        }
    }

    /// Where they really are, if anyone is left.
    fn receivers_at(&self, truck: &Truck) -> Option<Point> {
        match (truck.to, truck.side) {
            (To::Guns, _) => Some(truck.there),
            (To::Unit(unit), Side::Finns) => {
                let unit = &self.units[unit];
                (unit.standing() > 0).then(|| unit.command_post())
            }
            (To::Unit(group), Side::Soviets) => {
                let group = &self.army.groups[group];
                group.is_there().then_some(group.at)
            }
        }
    }

    /// Whoever it is for may have moved on, and then it follows them.
    fn truck_arrives(&mut self, truck: &mut Truck) {
        let Some(at) = self.receivers_at(truck) else {
            self.goes_home(truck);
            return;
        };
        if at.distance(truck.at) <= UNLOADS_WITHIN {
            truck.doing = Doing::Unloading(self.steps + LOADS_FOR);
        } else if let Some(way) = self.way_for_a_truck((truck.side, truck.by), truck.at, at) {
            truck.there = at;
            truck.way = way;
        } else {
            self.goes_home(truck);
        }
    }

    /// The way to someone past every enemy that the Staff knows of, with the next point last. A truck
    /// stops as soon as it is close enough.
    pub(crate) fn way_for_a_truck(
        &self,
        (side, by): (Side, Transport),
        from: Point,
        to: Point,
    ) -> Option<Vec<Point>> {
        let is_avoided = self.trucks_avoid(side, from, to);
        let ground = &self.land.ground;
        let way = ground.route_around(
            from,
            to,
            by.mover(side),
            self.land.ice(self.steps),
            is_avoided,
        )?;
        let near = |at: &Point| at.distance(to) <= UNLOADS_WITHIN;
        let stops = way.iter().position(near).expect("it ends there");
        let mut way = way[..=stops].to_vec();
        way.reverse();
        Some(way)
    }

    /// Where no truck of a side goes: close to enemies that its Staff knows of, and where a road is cut.
    fn avoided_by(&self, side: Side) -> Vec<Point> {
        let mut all = self.enemies_known_to(side);
        all.extend(&self.convoys.cut_by_raiders);
        all
    }

    /// Whether there is such a way at all.
    pub(crate) fn is_there_a_way_for_a_truck(
        &self,
        (side, by): (Side, Transport),
        from: Point,
        to: Point,
    ) -> bool {
        let is_avoided = self.trucks_avoid(side, from, to);
        let ground = &self.land.ground;
        ground.is_there_a_way_around(
            from,
            to,
            by.mover(side),
            self.land.ice(self.steps),
            is_avoided,
        )
    }

    /// Whether anything that the side still has can get there, however far it is.
    fn can_anything_get_there(&self, side: Side, from: Point, to: Point) -> bool {
        let has = |by: &Transport| {
            let mut own = self.convoys.trucks.iter();
            own.any(|it| (it.side, it.by) == (side, *by))
        };
        // Sleds can go wherever trucks can, so most of the time the first look is enough.
        let mut all = Transport::ALL.into_iter().rev().filter(has);
        all.any(|by| self.is_there_a_way_for_a_truck((side, by), from, to))
    }

    /// The places close to enemies, except around both ends of the way.
    fn trucks_avoid(&self, side: Side, from: Point, to: Point) -> impl Fn(Point) -> bool {
        let ground = &self.land.ground;
        let all = self.avoided_by(side);
        let enemies = ground.squares_near(&all, AVOIDS_WITHIN);
        let is_closed = self.is_closed_to(side, (from, to));
        let keeps_to_the_road = side == Side::Soviets && self.land.is_without_a_front();
        move |at| {
            let is_within = |metres| at.distance(to) <= metres || at.distance(from) <= metres;
            if !is_within(AVOIDS_WITHIN) && ground.is_in_one_of(at, &enemies) || is_closed(at) {
                return true;
            }
            keeps_to_the_road
                && matches!(ground.ground(at), Ground::Woods | Ground::Swamp)
                && !is_within(FROM_THE_ROAD)
                && all.iter().any(|it| it.is_within(NO_WAY_AROUND, at))
        }
    }

    /// Every Strategic Point that is closed to a side now, its own or one of another division.
    pub(crate) fn closed_to(&self, side: Side) -> Vec<Point> {
        let here = self.holders.each().filter(|(_, holder)| *holder != side);
        let here = here.map(|(point, _)| Point::from(point.place));
        let elsewhere = &self.convoys.closed_elsewhere[number(side)];
        here.chain(elsewhere.iter().copied()).collect()
    }

    /// Whether the enemy holds something that closes a place to those who go from one of these to the other.
    fn is_closed_to(&self, side: Side, ends: (Point, Point)) -> impl Fn(Point) -> bool {
        let (ground, mut points) = (&self.land.ground, self.closed_to(side));
        // Every square of a long way asks this, so it only looks at the points close to it.
        points.sort_by(|a, b| a.north.total_cmp(&b.north));
        move |at| {
            let first = points.partition_point(|it| it.north < at.north - NEEDS_A_ROAD_WITHIN);
            let mut near = points[first..]
                .iter()
                .take_while(|it| it.north <= at.north + NEEDS_A_ROAD_WITHIN);
            near.any(|point| closes(*point, ends, at, |at| ground.ground(at)))
        }
    }

    /// As soon as a place changes hands, whoever can't go on past it turns back or takes another way, and the
    /// Staff finds out who is cut off.
    pub(crate) fn ways_are_closed(&mut self) {
        for side in [Side::Finns, Side::Soviets] {
            let closed = self.closed_to(side);
            if closed == self.convoys.closed[number(side)] {
                continue;
            }
            self.convoys.closed[number(side)] = closed;
            self.convoys.no_way.retain(|it| it.side != side);
            self.trucks_turn_back(side);
            if side == Side::Finns {
                self.companies_are_cut_off();
            }
        }
    }

    fn trucks_turn_back(&mut self, side: Side) {
        for index in 0..self.convoys.trucks.len() {
            let truck = &self.convoys.trucks[index];
            if truck.side != side {
                continue;
            }
            let depot = self.convoys.depots[truck.depot];
            let has_a_home = truck.doing != Doing::Returning || depot.is_held(&self.holders);
            let is_open = match truck.way.first() {
                Some(to) => {
                    let is_closed = self.is_closed_to(side, (truck.at, *to));
                    !truck.way.iter().any(|at| is_closed(*at))
                }
                None => truck.doing != Doing::Returning,
            };
            if is_open && has_a_home {
                continue;
            }
            let mut truck = truck.clone();
            let way = if truck.doing == Doing::Returning {
                None
            } else {
                self.way_for_a_truck((side, truck.by), truck.at, truck.there)
            };
            match way {
                Some(way) => truck.way = way,
                None => self.goes_home(&mut truck),
            }
            self.convoys.trucks[index] = truck;
        }
    }

    fn companies_are_cut_off(&mut self) {
        let before = self.convoys.cut_off.clone();
        for unit in 0..self.units.len() {
            if let Some(at) = self.units[unit].believed_at(self.steps).middle() {
                self.looks_whether_it_is_cut_off(unit, at.into());
            }
        }
        // The general hears of it at once.
        if self.convoys.cut_off != before {
            self.writes_a_supply_report();
        }
    }

    fn looks_whether_it_is_cut_off(&mut self, unit: usize, at: Point) {
        let depots = self.convoys.places_held_by(Side::Finns, &self.holders);
        let mut depots = depots.into_iter();
        let is_cut_off = !depots.any(|it| self.can_anything_get_there(Side::Finns, it, at));
        self.convoys.cut_off[unit] = is_cut_off.then(|| CutOff {
            by: self.what_cuts_off(Side::Finns, at),
        });
        self.is_cut_off_from_supply(unit, is_cut_off);
    }

    /// The place closest to these men that the enemy holds on the way to them from any depot of their side.
    fn what_cuts_off(&self, side: Side, at: Point) -> Option<Point> {
        let (ground, ice) = (&self.land.ground, self.land.ice(self.steps));
        let all = self.closed_to(side);
        let depots = self.convoys.places_held_by(side, &self.holders).into_iter();
        let on_the_ways = depots.flat_map(|depot| {
            let way = ground.route(depot, at, Transport::Sleds.mover(side), ice);
            let way = way.unwrap_or_default();
            let is_on_it = |point: &Point| {
                let mut way = way.iter();
                way.any(|it| closes(*point, (depot, at), *it, |at| ground.ground(at)))
            };
            all.iter().copied().filter(is_on_it).collect::<Vec<_>>()
        });
        on_the_ways.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    }

    /// Whether trucks or sleds have an open way from a station to the men in the middle of this side.
    pub(crate) fn gets_supplies_from(&self, side: Side, station: Point) -> bool {
        let middle = self.middle_of(side);
        let nearest = |men: &mut dyn Iterator<Item = Point>| {
            men.min_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle)))
        };
        let men = match side {
            Side::Finns => nearest(&mut self.companies_at()),
            Side::Soviets => {
                let groups = self.army.groups.iter().filter(|it| it.is_there());
                nearest(&mut groups.map(|it| it.at))
            }
        };
        men.is_none_or(|at| self.can_anything_get_there(side, station, at))
    }

    /// Every place of this division by which the enemy cuts off one of its companies, as far as the Staff knows.
    pub(crate) fn places_that_cut_off(&self) -> Vec<Place> {
        let all = self.convoys.cut_off.iter().flatten();
        let by: Vec<Place> = all.filter_map(|it| Some(it.by?.into())).collect();
        let own = self.holders.each().map(|(point, _)| point.place);
        own.filter(|it| by.contains(it)).collect()
    }

    /// Why the general wants this place back: what happened there, and the companies that it cuts off.
    pub(crate) fn why_it_is_taken_back(&self, place: Place) -> Vec<EventId> {
        let is_by_it =
            |it: &Option<CutOff>| it.is_some_and(|it| it.by.map(Place::from) == Some(place));
        let all = self.convoys.cut_off.iter().enumerate();
        let cut_off = all
            .filter(|(_, it)| is_by_it(it))
            .map(|(unit, _)| Thing::CutOff(unit));
        self.trace
            .why_all(std::iter::once(crate::causes::at(place)).chain(cut_off))
    }

    /// This company finds out that nothing gets to it because of the enemy at this place.
    #[cfg(test)]
    pub(crate) fn cuts_off(&mut self, unit: usize, by: Place) {
        self.convoys.cut_off[unit] = Some(CutOff {
            by: Some(by.into()),
        });
        self.is_cut_off_from_supply(unit, true);
    }

    /// Where the Staff of a side thinks that enemies are, also because trucks don't come back from there.
    pub(crate) fn enemies_known_to(&self, side: Side) -> Vec<Point> {
        let points = self.known_holders();
        let points = points.filter(|(point, holder)| point.belongs_to == side && *holder != side);
        let mut enemies: Vec<Point> = points.map(|(point, _)| point.place.into()).collect();
        let wrecks = self.convoys.wrecks.iter().filter(|it| it.side == side);
        let known = wrecks.filter(|it| it.known_at <= self.steps);
        enemies.extend(known.map(|it| it.at));
        match side {
            Side::Finns => enemies.extend(self.known_enemies().iter().map(|it| Point::from(it.at))),
            Side::Soviets => {
                let finns = self.units.iter().flat_map(Unit::platoons);
                let finns = finns.filter(|it| it.men > 0 && self.any_soviet_sees(it.at));
                enemies.extend(finns.map(|it| it.at));
            }
        }
        enemies
    }

    fn goes_home(&self, truck: &mut Truck) {
        let home = self.way_home((truck.side, truck.by), truck.at);
        truck.leaves_for(home);
    }

    /// The depot that trucks of a side go back to from here, and the way there. There is no way if enemies or
    /// the ground are between them.
    fn way_home(&self, (side, by): (Side, Transport), from: Point) -> Option<(usize, Vec<Point>)> {
        let mut held = self.convoys.held_by(side, &self.holders);
        // There is nothing at the others.
        let chosen = self.convoys.stations[number(side)];
        let order = |index: &usize| {
            let at = self.convoys.depots[*index].at;
            (Some(at) != chosen, at.distance(from))
        };
        held.sort_by(|a, b| {
            let (a, b) = (order(a), order(b));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
        let ground = &self.land.ground;
        let enemies = ground.squares_near(&self.avoided_by(side), AVOIDS_WITHIN);
        let ice = self.land.ice(self.steps);
        let mover = by.mover(side);
        let way_to = |depot: usize| {
            let to = self.convoys.depots[depot].at;
            let is_closed = self.is_closed_to(side, (from, to));
            let is_avoided = |at: Point| {
                at.distance(from) > AVOIDS_WITHIN && ground.is_in_one_of(at, &enemies)
                    || is_closed(at)
            };
            ground.route_around(from, to, mover, ice, is_avoided)
        };
        let open = held.iter().find_map(|it| Some((*it, way_to(*it)?)));
        let (depot, mut way) = match open {
            Some(open) => open,
            // They wait where they are.
            None => (*held.first()?, Vec::new()),
        };
        way.reverse();
        Some((depot, way))
    }

    /// Whatever it still has goes back into the depot, and the Staff hears what it has delivered.
    fn is_back(&mut self, truck: &mut Truck) {
        let depot = &mut self.convoys.depots[truck.depot];
        depot.goods += std::mem::take(&mut truck.goods);
        depot.men += std::mem::take(&mut truck.men);
        if truck.side == Side::Finns {
            self.convoys.came += truck.brought;
            self.convoys.men_came += truck.men_brought;
        }
        *truck = Truck {
            is_rested_at: truck.is_rested_at,
            ..Truck::waiting(truck.by, truck.depot, truck.side, depot.at)
        };
    }

    fn is_unloaded(&mut self, truck: &mut Truck) {
        let before = truck.goods;
        let mut for_whom = vec![truck.is_for()];
        match (truck.to, truck.side) {
            (To::Guns, Side::Finns) => {
                // Half a shell goes back.
                let shells = (truck.goods[Good::Shells] / A_SHELL_WEIGHS).floor();
                self.guns.get(shells as usize);
                truck.goods[Good::Shells] -= shells * A_SHELL_WEIGHS;
            }
            (To::Guns, Side::Soviets) => {
                self.convoys.soviet_shells += truck.goods[Good::Shells];
                truck.goods[Good::Shells] = 0.0;
            }
            (To::Unit(unit), Side::Finns) => {
                let company = &mut self.units[unit];
                company
                    .stores
                    .takes_from(&mut truck.goods, company.standing(), 0);
                let shells = truck.goods[Good::Shells];
                self.tank_guns_take(unit, &mut truck.goods[Good::Shells]);
                let taken = shells - truck.goods[Good::Shells];
                self.convoys.finns_use(Goods::of(Good::Shells, taken));
                let men = truck.men;
                while truck.men > 0 && self.man_joins(unit) {
                    truck.men -= 1;
                }
                truck.men_brought = men - truck.men;
            }
            (To::Unit(_), Side::Soviets) => {
                let near = |at: Point| at.distance(truck.at) <= UNLOADS_WITHIN;
                for_whom.clear();
                let groups = self.army.groups.iter_mut().enumerate();
                for (number, group) in groups.filter(|(_, it)| it.is_there() && near(it.at)) {
                    let (men, tanks) = (group.men, group.tanks);
                    let left = truck.goods;
                    group.stores.takes_from(&mut truck.goods, men, tanks);
                    if truck.goods != left {
                        for_whom.push(Some(Who::Soviets(number)));
                    }
                }
            }
        }
        truck.brought = before.beyond(truck.goods);
        for whom in for_whom {
            self.truck_is_unloaded(truck.side, whom, truck.men_brought, truck.event);
        }
    }

    /// Every minute: trucks set out, and enemies close to them may stop them.
    pub(crate) fn runs_the_convoys(&mut self) {
        self.trucks_are_attacked();
        self.ways_are_closed();
        let now = self.steps;
        self.convoys.no_way.retain(|it| now < it.until);
        let wrecks = &mut self.convoys.wrecks;
        wrecks.retain(|it| now < it.known_at + AVOIDS_FOR);
        for side in [Side::Finns, Side::Soviets] {
            self.sends_trucks(side);
        }
        if self.steps % DAY == WRITES_AT {
            self.writes_a_supply_report();
        }
    }

    fn trucks_are_attacked(&mut self) {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let finns = platoons.filter(|it| it.men > 0 && !it.flees && !it.is_fighting());
        let patrols = self.units.iter().flat_map(Unit::patrols);
        let patrols = patrols.filter(|it| it.men() > 0).map(|it| it.at());
        let finns: Vec<Point> = finns.map(|it| it.at).chain(patrols).collect();
        let groups = self.army.groups.iter();
        let soviets = groups.filter(|it| it.is_there() && !it.fights && !it.is_retreating());
        let soviets: Vec<Point> = soviets.map(|it| it.at).collect();
        for truck in &mut self.convoys.trucks {
            let enemies = match truck.side {
                Side::Finns => &soviets,
                Side::Soviets => &finns,
            };
            let mut near = enemies.iter();
            if near.any(|it| it.distance(truck.at) <= ATTACKED_WITHIN)
                && self.random.chance(IS_STOPPED)
            {
                truck.is_lost = true;
            }
        }
        self.trucks_are_stopped();
    }

    fn trucks_are_stopped(&mut self) {
        let trucks = self.convoys.trucks.iter().filter(|truck| truck.is_lost);
        let places: Vec<Point> = trucks.map(|truck| truck.at).collect();
        let lost = self.convoys.miss_those_lost();
        for (lost, at) in lost.into_iter().zip(places) {
            let because = match lost.0.0 {
                Side::Finns => self.soviets_there(at),
                Side::Soviets => self.finns_there(at),
            };
            self.trucks_are_lost(vec![lost], &because);
        }
    }

    /// The Staff loads everything that waits for whoever needs it most, and trucks first.
    fn sends_trucks(&mut self, side: Side) {
        for by in Transport::ALL {
            self.sends_all(side, by);
        }
    }

    fn sends_all(&mut self, side: Side, by: Transport) {
        // Whoever has nothing to send from a depot now has nothing for the next truck there either.
        let mut has_nothing = vec![false; self.convoys.depots.len()];
        let mut homes = Vec::new();
        for truck in 0..self.convoys.trucks.len() {
            let trucks = &self.convoys.trucks;
            if (trucks[truck].side, trucks[truck].by) != (side, by) {
                continue;
            }
            let from = trucks[truck].depot;
            let loads = |it: &&Truck| {
                (it.depot, it.by) == (from, by) && matches!(it.doing, Doing::Loading(_))
            };
            let has_room = trucks.iter().filter(loads).count() < LOADED_AT_A_TIME;
            let is_rested = trucks[truck].is_rested_at <= self.steps;
            let waits = is_rested && trucks[truck].doing == Doing::Waiting;
            let is_held = self.convoys.depots[from].is_held(&self.holders);
            if waits && has_room && is_held && !has_nothing[from] {
                if self.sends_truck(truck, side) {
                    has_nothing.fill(false);
                } else {
                    has_nothing[from] = true;
                }
            }
            if waits && has_nothing[from] && self.supplies_come_elsewhere(side, from) {
                // All who leave together take the same way, which takes long to find.
                let at = self.convoys.trucks[truck].at;
                let known = homes.iter().position(|(from, _)| *from == at);
                let known = known.unwrap_or_else(|| {
                    homes.push((at, self.way_home((side, by), at)));
                    homes.len() - 1
                });
                self.convoys.trucks[truck].leaves_for(homes[known].1.clone());
            }
        }
    }

    /// Whether the supplies of the side now come to another station that it holds.
    fn supplies_come_elsewhere(&self, side: Side, depot: usize) -> bool {
        let chosen = self.convoys.stations[number(side)];
        let mut held = self.convoys.held_by(side, &self.holders).into_iter();
        Some(self.convoys.depots[depot].at) != chosen
            && held.any(|it| Some(self.convoys.depots[it].at) == chosen)
    }

    /// Returns whether there was anything to send.
    fn sends_truck(&mut self, truck: usize, side: Side) -> bool {
        let (from, by) = (
            self.convoys.trucks[truck].depot,
            self.convoys.trucks[truck].by,
        );
        let mut depot = self.convoys.depots[from];
        let stock = depot.goods;
        depot.goods = stock.beyond(by.leaves());
        let mut needs = self.needs_of(side);
        for need in &mut needs {
            let (goods, men) = self.convoys.underway(side, need);
            need.wants = need.wants.beyond(goods);
            need.men = need.men.saturating_sub(men);
        }
        let urgency = |need: &Need| need.shortage(&depot) * need.priority.weighs();
        needs.sort_by(|a, b| urgency(b).total_cmp(&urgency(a)));
        for need in needs {
            let shortage = need.shortage(&depot);
            let (goods, men) = fits(need.wants.at_most(depot.goods), need.men.min(depot.men));
            let load = weight(goods, men);
            if load < 1.0 || load < WORTH_A_TRIP && shortage <= 1.0 - RUNS_SHORT_BELOW {
                continue;
            }
            let had_no_way =
                |it: &NoWay| (it.depot, it.side, it.by, it.to) == (from, side, by, need.to);
            if self.convoys.no_way.iter().any(had_no_way) {
                continue;
            }
            let can_go = |metres| {
                let (uses, left) = (by.uses(metres), stock.beyond(goods));
                let has_enough = Good::ALL.iter().all(|good| uses[*good] <= left[*good]);
                has_enough && metres <= by.goes_up_to()
            };
            // The fastest way takes long to find, and most of the time the Staff of a depot with hardly any fuel
            // needs only the map to see that it is too far.
            let way = if can_go(at_least_metres(depot.at, need.at)) {
                self.way_for_a_truck((side, by), depot.at, need.at)
            } else {
                None
            };
            let looks_again = NoWay {
                by,
                depot: from,
                side,
                to: need.to,
                until: self.steps + LOOKS_AGAIN_AFTER,
            };
            if way.is_none() {
                self.convoys.no_way.push(looks_again);
            }
            if let (To::Unit(unit), Side::Finns) = (need.to, side) {
                // Nobody asks the Soviets who is cut off.
                if way.is_none() {
                    self.looks_whether_it_is_cut_off(unit, need.at);
                } else {
                    self.convoys.cut_off[unit] = None;
                    self.is_cut_off_from_supply(unit, false);
                }
            }
            let Some(way) = way else {
                continue;
            };
            let takes = steps_in(seconds_for(self.land, by, depot.at, &way) as u64);
            let metres = takes_metres(depot.at, &way);
            if !can_go(metres) {
                // It may be enough for someone closer.
                self.convoys.no_way.push(looks_again);
                continue;
            }
            let depot = &mut self.convoys.depots[from];
            depot.goods -= goods;
            depot.goods -= by.uses(metres);
            depot.men -= men;
            self.convoys.books[number(side)].used += by.uses(metres);
            let now = self.steps;
            let number = truck;
            let truck = &mut self.convoys.trucks[number];
            *truck = Truck {
                way,
                to: need.to,
                there: need.at,
                doing: Doing::Loading(now + LOADS_FOR),
                goods,
                men,
                arrives_at: now + LOADS_FOR + takes,
                // Nobody misses it before it has had half as long again.
                due_back: now + 3 * (LOADS_FOR + takes),
                is_rested_at: now + by.is_away_for(metres),
                ..truck.clone()
            };
            let (men, for_whom) = (truck.men, truck.is_for());
            let id = self.truck_is_loaded((side, by), for_whom, men);
            self.convoys.trucks[number].event = Some(id);
            return true;
        }
        false
    }

    /// What everyone on a side lacks, as far as their Staff knows.
    fn needs_of(&self, side: Side) -> Vec<Need> {
        let mut needs = match side {
            Side::Finns => self.needs_of_the_finns(),
            Side::Soviets => self.needs_of_the_soviets(),
        };
        let (at, shells) = match side {
            Side::Finns => (self.land.ground.headquarters, self.guns.shells() as f32),
            Side::Soviets => (
                self.land.soviets.guns,
                self.convoys.soviet_shells / A_SHELL_WEIGHS,
            ),
        };
        let keeps = SHELLS_KEPT[number(side)];
        let of_shells = |shells: f32| Goods::of(Good::Shells, shells.max(0.0) * A_SHELL_WEIGHS);
        if side == Side::Finns || !self.holders.is_finnish(at.into()) {
            needs.push(Need {
                to: To::Guns,
                at: at.into(),
                wants: of_shells(keeps - shells),
                kept: of_shells(keeps),
                men: 0,
                priority: Priority::Normal,
            });
        }
        needs
    }

    fn needs_of_the_finns(&self) -> Vec<Need> {
        let companies = self.units.iter().enumerate();
        let needs = companies.filter_map(|(index, unit)| {
            let told = unit.believed_at(self.steps);
            let at = told.middle()?;
            let mut kept = Goods::kept_by(told.men, 0);
            let mut wants = kept.beyond(told.goods);
            (wants[Good::Shells], kept[Good::Shells]) = self.tank_guns_lack(index);
            Some(Need {
                to: To::Unit(index),
                at: at.into(),
                wants,
                kept,
                men: (PLATOONS * PLATOON).saturating_sub(told.men),
                priority: self.convoys.priorities[index],
            })
        });
        needs.collect()
    }

    /// Groups close to each other share a truck. Those who guard a place can wait.
    fn needs_of_the_soviets(&self) -> Vec<Need> {
        let all = self.army.groups.iter().enumerate();
        let all = all.filter(|(_, group)| group.is_there());
        let all: Vec<_> = all
            .map(|(index, group)| {
                let keeps = Goods::kept_by(group.men, group.tanks);
                (index, group, keeps.beyond(group.stores.goods), keeps)
            })
            .collect();
        let needs = all.iter().map(|(index, group, ..)| {
            let (mut wants, mut kept) = (Goods::default(), Goods::default());
            for (_, other, lacks, keeps) in &all {
                if other.at.is_within(UNLOADS_WITHIN, group.at) {
                    wants += *lacks;
                    kept += *keeps;
                }
            }
            Need {
                to: To::Unit(*index),
                at: group.at,
                wants,
                kept,
                men: 0,
                priority: if group.guards {
                    Priority::Low
                } else {
                    Priority::Normal
                },
            }
        });
        needs.collect()
    }

    /// The stretches of the roads that trucks of the Finns keep off, because enemies were reported there.
    pub fn cut_roads(&self) -> Vec<[Place; 2]> {
        let enemies = self.avoided_by(Side::Finns);
        let roads = 0..self.land.ground.roads.len();
        let stretches = roads.map(|road| self.stretches_near(road, &enemies));
        stretches.flatten().collect()
    }

    fn stretches_near(&self, road: usize, enemies: &[Point]) -> Vec<[Place; 2]> {
        let ground = &self.land.ground;
        let is_behind = |at| self.land.is_behind_the_line(at);
        ground.stretches_near(road, enemies, is_behind, AVOIDS_WITHIN)
    }

    fn writes_a_supply_report(&mut self) {
        let now = self.steps;
        let short = self.units.iter().enumerate().flat_map(|(index, unit)| {
            let told = unit.believed_at(now);
            told.goods.runs_short(told.men).map(move |it| (index, it))
        });
        let short = short.collect();
        let enemies = self.avoided_by(Side::Finns);
        let cut_roads = (0..self.land.ground.roads.len())
            .filter(|road| !self.stretches_near(*road, &enemies).is_empty())
            .collect();
        let known = |loss: &mut Loss| loss.known_at <= now;
        let lost: Vec<Loss> = self.convoys.losses.extract_if(.., known).collect();
        let lost_by = |by: Transport| lost.iter().filter(|it| it.by == by).count();
        let mut report = SupplyReport {
            written_at: now,
            came: std::mem::take(&mut self.convoys.came),
            men_came: std::mem::take(&mut self.convoys.men_came),
            trucks_lost: lost_by(Transport::Truck),
            sleds_lost: lost_by(Transport::Sleds),
            short,
            cut_roads,
            rail: self.convoys.rail,
            ..SupplyReport::default()
        };
        let rail = &mut self.convoys.rail;
        (rail.came, rail.lost, rail.goods_lost, rail.men_lost) = Default::default();
        for loss in lost {
            report.lost += loss.goods;
            report.men_lost += loss.men;
        }
        // Those that nobody misses yet are still counted.
        let counted = |by: Transport| {
            let own = self.convoys.trucks.iter();
            let own = own.filter(|it| (it.side, it.by) == (Side::Finns, by));
            let lost = self.convoys.losses.iter().filter(|it| it.by == by);
            own.count() + lost.count()
        };
        report.trucks = counted(Transport::Truck);
        report.sleds = counted(Transport::Sleds);
        for depot in self
            .convoys
            .depots
            .iter()
            .filter(|it| it.side == Side::Finns)
        {
            report.depots += depot.goods;
            report.men_waiting += depot.men;
        }
        let cut_off = self.convoys.cut_off.iter().enumerate();
        let cut_off = cut_off.filter_map(|(unit, it)| Some((unit, (*it)?.by.map(Place::from))));
        report.cut_off = cut_off.collect();
        let held_up = self.convoys.held_up.iter_mut().map(std::mem::take);
        let full = held_up
            .enumerate()
            .filter(|(_, steps)| *steps >= FULL_AFTER);
        report.full_roads = full.map(|(road, _)| road).collect();
        self.convoys.report = Some(report);
    }
}

fn seconds_for(land: Land, by: Transport, mut from: Point, way: &[Point]) -> f32 {
    let mut seconds = 0.0;
    for &to in way.iter().rev() {
        // Both sides are as fast.
        let pace = land.ground.ground(from).pace(by.mover(Side::Finns));
        seconds += from.distance(to) / pace.expect("trucks and sleds can go anywhere");
        from = to;
    }
    seconds
}

/// No way from a depot to someone is shorter than this, because a truck stops close to them.
fn at_least_metres(from: Point, to: Point) -> f32 {
    /// Long ways are added up from many short legs, which are rounded.
    const ROUNDED: f32 = 10.0;
    (from.distance(to) - UNLOADS_WITHIN - ROUNDED).max(0.0)
}

fn takes_metres(mut from: Point, way: &[Point]) -> f32 {
    let mut metres = 0.0;
    for &to in way.iter().rev() {
        metres += from.distance(to);
        from = to;
    }
    metres
}

#[cfg(test)]
impl Convoys {
    /// Where each depot is, and how much lies there in kg.
    pub(crate) fn depots_hold(&self) -> Vec<(Point, f32)> {
        let depots = self.depots.iter();
        depots.map(|it| (it.at, it.goods.weight())).collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::closed_ways::CLOSES_WITHIN;
    use crate::terrain::along;
    use crate::terrain::tests::{a_land_at, bears_them, on_the_water};
    use crate::trace::What;
    use crate::water::tests::ever_more_frozen;
    use crate::weather::tests::before_and_in_a_storm;
    use crate::{Claim, Group, SectorCommand, Sighting};

    const RIGHT: usize = 7;
    const RESERVE: usize = 8;
    const MINUTE: u64 = steps_in(60);

    /// A quiet night without Soviets, except this group where it is told to be.
    fn quiet(at: Option<Point>) -> Sector {
        let mut sector = Sector::new(1);
        sector.army.groups.clear();
        sector
            .army
            .groups
            .extend(at.map(|at| Group::arriving(Land::summa(), 50, 0, at)));
        sector
    }

    /// The trucks of the Finns go on alone, and nobody eats.
    fn drive_on(sector: &mut Sector, minutes: u64) {
        for _ in 0..minutes * MINUTE / UnitBattle::PIECE {
            sector.steps += UnitBattle::PIECE;
            sector.convoys_go_on();
            if sector.steps.is_multiple_of(MINUTE) {
                sector.runs_the_convoys();
            }
        }
    }

    fn in_the_depots(sector: &Sector, side: Side) -> Goods {
        let mut all = Goods::default();
        for depot in sector.convoys.depots.iter().filter(|it| it.side == side) {
            all += depot.goods;
        }
        all
    }

    fn own_trucks(sector: &Sector) -> Vec<&Truck> {
        let trucks = sector.trucks().iter();
        trucks
            .filter(|it| it.side() == Side::Finns && it.by() == Transport::Truck)
            .collect()
    }

    /// This company has nothing left, and the Staff knows it.
    fn has_nothing(sector: &mut Sector, unit: usize) {
        sector.units[unit].stores.goods = Goods::default();
        sector.units[unit].everyone_knows_what_it_has();
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// Bombs destroy a part of what lies in a depot, and whatever they destroy is in the
        /// books. Depots farther away have everything left.
        #[test]
        fn bombs_destroy_goods_where_they_fall(
            which in any::<prop::sample::Index>(), away in 0.0..600.0_f32, angle in 0.0..6.3_f32,
            reach in 50.0..1_000.0_f32, part in prop_oneof![Just(0.0), 0.01..0.5_f32], more in 0.01..0.4_f32,
        ) {
            let whole = quiet(None);
            let at = which.get(&whole.convoys.depots).at;
            let (north, east) = angle.sin_cos();
            let middle = Point { east: at.east + away * east, north: at.north + away * north };
            let after = |part: f32| {
                let mut sector = whole.clone();
                let drops = sector.decides(Who::Above(0), What::Begins);
                let deeds = sector.depots_are_bombed(middle, reach, part, drops);
                for side in [Side::Finns, Side::Soviets] {
                    let all = |sector: &Sector| -> f32 {
                        let its = sector.convoys.depots.iter().filter(|it| it.side == side);
                        its.map(|it| it.goods.weight()).sum()
                    };
                    let (had, gone) = (all(&whole), all(&whole) - all(&sector));
                    assert!((deeds.clone().to(side).goods - gone).abs() <= had * 1e-4, "{deeds:?}");
                }
                sector
            };
            let (few, many) = (after(part), after(part + more));
            for (number, depot) in whole.convoys.depots.iter().enumerate() {
                let left = |sector: &Sector| sector.convoys.depots[number].goods.weight();
                let is_hit = depot.at.is_within(reach, middle) && depot.goods.weight() > 0.0;
                prop_assert_eq!(left(&few) < left(&whole), is_hit && part > 1e-6);
                prop_assert_eq!(left(&many) < left(&few), is_hit);
                prop_assert!(!is_hit || left(&many) > 0.0);
            }
            for side in [Side::Finns, Side::Soviets] {
                let gone = in_the_depots(&whole, side).beyond(in_the_depots(&few, side));
                let (before, then) = (whole.books(side), few.books(side));
                for good in Good::ALL {
                    let lost = then.lost[good] - before.lost[good];
                    prop_assert!((lost - f64::from(gone[good])).abs() <= 0.01 * f64::from(gone[good]) + 0.1, "{lost} {gone:?}");
                }
            }
        }
    }

    #[test]
    fn a_company_that_runs_short_writes_and_a_truck_brings_what_it_lacks() {
        let mut sector = Sector::new(1);
        let all = sector.units[RESERVE].goods();
        sector.units[RESERVE].stores.goods = all.times(0.1);
        while own_trucks(&sector)
            .iter()
            .all(|it| it.doing == Doing::Waiting)
        {
            sector.step();
        }
        let mut reports = sector.units[RESERVE].dispatches().reports().iter();
        assert!(reports.any(|it| it.written.claim == Claim::NeedSupplies
            && it.has_arrived(sector.steps())));
        let left = sector.steps();
        let truck = own_trucks(&sector)[0].clone();
        assert_eq!(truck.to, To::Unit(RESERVE));
        assert!(truck.cargo().0.weight() <= CARRIES + 1.0 && truck.goes_to().is_none());
        while sector.units[RESERVE].goods()[Good::Ammunition] < all[Good::Ammunition] * 0.5 {
            sector.step();
        }
        let took = sector.steps() - left;
        assert!(took > 2 * LOADS_FOR && sector.steps() < truck.due_back);
        let off = sector.steps().abs_diff(truck.arrives_at() + LOADS_FOR);
        assert!(off < 10 * MINUTE, "{off}");
    }

    #[test]
    fn whatever_leaves_a_depot_reaches_the_company_or_comes_back() {
        let mut sector = quiet(None);
        has_nothing(&mut sector, RESERVE);
        let before = in_the_depots(&sector, Side::Finns);
        drive_on(&mut sector, 1);
        let trucks = own_trucks(&sector);
        let sent = trucks.iter().filter(|it| it.is_underway()).count();
        // Two trips: 1,254 kg of rounds, 684 of food and 137 of winter equipment.
        assert_eq!(sent, 2);
        while sector.units[RESERVE].goods().weight() < 2_000.0 {
            drive_on(&mut sector, 1);
        }
        sector.units[RESERVE].everyone_knows_what_it_has();
        drive_on(&mut sector, 200);
        assert!(
            own_trucks(&sector)
                .iter()
                .all(|it| it.doing == Doing::Waiting)
        );
        let has = sector.units[RESERVE].goods();
        assert!((has.weight() - 2_074.8).abs() < 1.0, "{has:?}");
        let gone = before.beyond(in_the_depots(&sector, Side::Finns));
        for good in [Good::Ammunition, Good::Food, Good::Winter] {
            assert!((gone[good] - has[good]).abs() < 1.0, "{good:?}");
        }
        // Two kg of fuel for each km between them, there and back.
        assert!((2.0..40.0).contains(&gone[Good::Fuel]), "{gone:?}");
        sector.writes_a_supply_report();
        let report = sector.supply_report().unwrap();
        assert!((report.came.weight() - has.weight()).abs() < 1.0);
        assert_eq!((report.trucks, report.trucks_lost), (12, 0));
        sector.writes_a_supply_report();
        assert_eq!(sector.supply_report().unwrap().came.weight(), 0.0);
    }

    #[test]
    fn the_company_that_goes_first_gets_the_only_truck() {
        for [first, last] in [[2, RESERVE], [RESERVE, 2]] {
            let mut sector = quiet(None);
            let mut kept = 0;
            sector.convoys.trucks.retain(|it| {
                kept += usize::from(it.side == Side::Finns);
                it.side == Side::Finns && kept == 1
            });
            has_nothing(&mut sector, 2);
            has_nothing(&mut sector, RESERVE);
            sector.command(SectorCommand::Prioritise(first, Priority::High));
            sector.command(SectorCommand::Prioritise(last, Priority::Low));
            assert_eq!(
                [first, last].map(|it| sector.priority(it)),
                [Priority::High, Priority::Low]
            );
            drive_on(&mut sector, 1);
            assert_eq!(sector.trucks()[0].to, To::Unit(first));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// From firm ground it looks for another way.
        #[test]
        fn a_truck_leaves_ice_that_thaws(
            at in on_the_water(), which in any::<prop::sample::Index>(), goes: bool,
            (ice, before) in ever_more_frozen(),
        ) {
            let mut sector = Sector::at(a_land_at(at), 1);
            let truck = which.index(sector.convoys.trucks.len());
            let truck = &mut sector.convoys.trucks[truck];
            (truck.at, truck.way) = (at, if goes { vec![at] } else { Vec::new() });
            let (mover, way) = (truck.mover(), truck.way.clone());
            let thaws = bears_them(at, mover, before) && !bears_them(at, mover, ice);
            let number = which.index(sector.convoys.trucks.len());
            sector.everyone_plans_again((before, ice));
            let now = &sector.convoys.trucks[number].way;
            prop_assert_eq!(*now == way, !thaws);
            prop_assert!(!thaws || now.len() == 1 && bears_them(now[0], mover, ice));
        }

        /// Horses go on, but not as fast as in calm weather.
        #[test]
        fn a_snowstorm_stops_trucks_and_slows_sleds(
            seed: u64, which in any::<prop::sample::Index>(), on_the_move: bool,
        ) {
            let mut sector = Sector::at(Land::summa().in_the_winter_of(seed), seed);
            let index = which.index(sector.convoys.trucks.len());
            let truck = &mut sector.convoys.trucks[index];
            let (at, by) = (truck.at, truck.by);
            if on_the_move {
                truck.way = vec![Point { north: at.north + 2_000.0, ..at }];
            }
            let mut goes = |now: u64| {
                sector.steps = now;
                let mut truck = sector.convoys.trucks[index].clone();
                let held_up = sector.trucks_held_up();
                sector.drives(&mut truck, &[]);
                (truck.at.distance(at), held_up)
            };
            let [(calm, before), (storm, held_up)] = before_and_in_a_storm(seed, at).map(&mut goes);
            prop_assert_eq!((calm > 0.0, before), (on_the_move, 0));
            prop_assert!(storm < calm || !on_the_move);
            prop_assert_eq!(storm > 0.0, on_the_move && by == Transport::Sleds);
            prop_assert_eq!(held_up, usize::from(on_the_move && by == Transport::Truck));
        }

        /// Trucks or sleds alone bring a company what it lacks. Each uses up only what it runs on, and every
        /// load adds up.
        #[test]
        fn trucks_and_sleds_each_supply_a_company_on_their_own(
            unit in 0..RESERVE, by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            let mut sector = quiet(None);
            sector.convoys.trucks.retain(|it| (it.side, it.by) == (Side::Finns, by));
            let runs_on = by.uses(1_000.0);
            for depot in &mut sector.convoys.depots {
                // Sleds need no fuel. Trucks only bring food, and eat none.
                if by == Transport::Sleds { depot.goods[Good::Fuel] = 0.0; }
            }
            sector.begins_its_books();
            has_nothing(&mut sector, unit);
            sector.begins_its_books();
            let mut minutes = 0;
            while sector.units[unit].goods()[Good::Food] == 0.0 {
                drive_on(&mut sector, 10);
                minutes += 10;
                prop_assert!(minutes < 24 * 60, "nobody gets there within a day");
            }
            let books = sector.books(Side::Finns);
            for good in Good::ALL {
                let all = books.there[good] + books.used[good] + books.lost[good];
                prop_assert!((books.came[good] - all).abs() < 1.0, "{good:?}");
                prop_assert_eq!(books.used[good] > 0.0, runs_on[good] > 0.0, "{:?}", good);
            }
        }

        /// Horses never go further in a day than they can, and trucks leave again at once.
        #[test]
        fn horses_rest_after_a_trip(
            unit in 0..RESERVE, by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            let mut sector = quiet(None);
            let mut first = true;
            sector.convoys.trucks.retain(|it| {
                (it.side, it.by) == (Side::Finns, by) && std::mem::take(&mut first)
            });
            let stock = in_the_depots(&sector, Side::Finns);
            has_nothing(&mut sector, unit);
            let mut trips = Vec::new();
            for _ in 0..24 * 60 {
                let loads = |sector: &Sector| matches!(sector.trucks()[0].doing, Doing::Loading(_));
                let loaded_before = loads(&sector);
                drive_on(&mut sector, 1);
                let truck = &sector.trucks()[0];
                if !loaded_before && loads(&sector) {
                    trips.push((sector.steps, takes_metres(truck.at, &truck.way)));
                }
                // There is always more to bring, and somebody who needs it.
                sector.convoys.depots.iter_mut().for_each(|it| it.goods = stock);
                has_nothing(&mut sector, unit);
            }
            prop_assert!(!trips.is_empty());
            for next in trips.windows(2) {
                let [(left, metres), (again, _)] = [next[0], next[1]];
                let days = (again - left) as f32 / DAY as f32;
                let is_within_a_day = 2.0 * metres <= days * HORSES_GO + 1.0;
                prop_assert!(by == Transport::Truck || is_within_a_day, "{metres} {days}");
            }
            // Trucks would be too fast for that.
            prop_assert!(by == Transport::Sleds || trips.len() > 1);
        }

        /// The Staff misses each of them only once it should have been back.
        #[test]
        fn a_supply_report_counts_trucks_and_sleds_apart(
            lost in prop::collection::vec(any::<prop::sample::Index>(), 0..12), late in 1..DAY,
        ) {
            let mut sector = quiet(None);
            sector.convoys.trucks.retain(|it| it.side == Side::Finns);
            let now = sector.steps;
            for which in lost {
                let truck = which.index(sector.convoys.trucks.len());
                let truck = &mut sector.convoys.trucks[truck];
                (truck.is_lost, truck.due_back) = (true, now + late);
            }
            let count = |sector: &Sector, is_lost: bool| Transport::ALL.map(|by| {
                let its = sector.trucks().iter().filter(|it| it.by == by && it.is_lost == is_lost);
                its.count()
            });
            let (left, gone) = (count(&sector, false), count(&sector, true));
            sector.convoys.miss_those_lost();
            let mut writes = |now: u64| {
                sector.steps = now;
                sector.writes_a_supply_report();
                let it = sector.supply_report().unwrap();
                ([it.trucks, it.sleds], [it.trucks_lost, it.sleds_lost])
            };
            let all = [left[0] + gone[0], left[1] + gone[1]];
            prop_assert_eq!(writes(now + late - 1), (all, [0, 0]));
            prop_assert_eq!(writes(now + late), (left, gone));
            prop_assert_eq!(writes(now + late), (left, [0, 0]));
        }

        /// What is left at the old one doesn't keep them there, if nobody needs it.
        #[test]
        fn trucks_go_where_the_supplies_come_once_their_depot_has_nothing_to_send(
            unit in 0..RESERVE, rounds in 0.0..50_000.0_f32, food in 5_000.0..50_000.0_f32,
        ) {
            let mut sector = quiet(None);
            sector.convoys.trucks.retain(|it| it.side == Side::Finns);
            let old = sector.convoys.trucks[0].depot;
            let held = sector.convoys.held_by(Side::Finns, &sector.holders);
            let new = held.into_iter().find(|it| *it != old).expect("there are others");
            for truck in &mut sector.convoys.trucks {
                *truck = Truck::waiting(truck.by, old, Side::Finns, sector.convoys.depots[old].at);
            }
            for depot in &mut sector.convoys.depots {
                depot.goods = Goods::of(Good::Fuel, 1_000.0);
            }
            sector.convoys.depots[old].goods += Goods::of(Good::Ammunition, rounds);
            sector.convoys.depots[new].goods += Goods::of(Good::Food, food);
            let station = sector.convoys.depots[new].at;
            sector.convoys.comes_to(Side::Finns, Some(station));
            sector.units[unit].stores.goods[Good::Food] = 0.0;
            sector.units[unit].everyone_knows_what_it_has();
            let mut minutes = 0;
            while sector.units[unit].goods()[Good::Food] == 0.0 {
                drive_on(&mut sector, 10);
                minutes += 10;
                prop_assert!(minutes < 24 * 60, "nobody gets there within a day");
            }
        }

        /// Lost trucks are replaced over some nights, and a side never gets more than it began with.
        #[test]
        fn lost_trucks_are_replaced_little_by_little(
            division in 0..Land::on_the_first_day().len(), left in 0..40_usize, more in 0..40_usize, is_finnish: bool,
            by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            let land = Land::on_the_first_day()[division];
            let side = if is_finnish { Side::Finns } else { Side::Soviets };
            let holders = Holders::at_first(land);
            let all = by.of(land, side);
            let is_one = |it: &Truck| (it.side, it.by) == (side, by);
            let after = |left: usize, nights: usize| {
                let mut convoys = Convoys::at_first(land);
                let mut kept = 0;
                convoys.trucks.retain(|it| {
                    kept += usize::from(is_one(it));
                    is_one(it) && kept <= left
                });
                for _ in 0..nights {
                    convoys.arrive(side, &holders, 0);
                }
                convoys.trucks.iter().filter(|it| is_one(it)).count()
            };
            let left = left.min(all);
            let night = after(left, 1);
            prop_assert_eq!(night > left, left < all);
            prop_assert!(night <= all);
            prop_assert!(after((left + more).min(all), 1) >= night);
            prop_assert!(after(0, 1) < all || all == 0);
            prop_assert_eq!(after(left, all), all);
        }

        /// The Staff doesn't know before it misses the truck, and tries the way again later.
        #[test]
        fn trucks_keep_away_from_where_others_were_lost_for_a_while(
            unit in 0..RESERVE, part in 0.0..1.0_f32, late in 1..DAY, after in 0..AVOIDS_FOR,
        ) {
            let mut sector = quiet(None);
            let truck = own_trucks(&sector)[0].clone();
            let (from, to) = (truck.at, sector.units[unit].command_post());
            let way = |sector: &Sector| sector.way_for_a_truck((Side::Finns, Transport::Truck), from, to);
            let before = way(&sector).expect("there is one");
            let wreck = before[(part * before.len() as f32) as usize];
            let keeps_away = |way: &[Point]| !way.iter().any(|at| at.distance(wreck) <= AVOIDS_WITHIN);
            prop_assume!([from, to].iter().all(|end| end.distance(wreck) > 2.0 * AVOIDS_WITHIN));
            let due_back = sector.steps + late;
            let lost = Truck { at: wreck, due_back, is_lost: true, ..truck };
            sector.convoys.trucks = vec![lost];
            sector.convoys.miss_those_lost();
            prop_assert_eq!(way(&sector), Some(before.clone()));
            sector.steps = due_back + after;
            sector.runs_the_convoys();
            let around = way(&sector);
            prop_assert!(around.is_none_or(|way| keeps_away(&way)));
            sector.steps = due_back + AVOIDS_FOR;
            sector.runs_the_convoys();
            prop_assert_eq!(way(&sector), Some(before));
        }

        /// Whom one depot can't get to can still be supplied from another one.
        #[test]
        fn a_depot_without_fuel_does_not_hold_up_another_one(unit in 0..RESERVE) {
            let mut sector = quiet(None);
            let truck = own_trucks(&sector)[0].clone();
            let mut other = sector.convoys.depots[truck.depot];
            other.goods[Good::Fuel] += 100.0;
            sector.convoys.depots[truck.depot].goods[Good::Fuel] = 0.0;
            sector.convoys.depots.push(other);
            let from = sector.convoys.depots.len() - 1;
            sector.convoys.trucks = vec![truck.clone(), Truck { depot: from, ..truck }];
            has_nothing(&mut sector, unit);
            sector.runs_the_convoys();
            let went = [0, 1].map(|it| sector.convoys.trucks[it].doing != Doing::Waiting);
            prop_assert_eq!(went, [false, true]);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// The map tells at once who is too far away for the fuel, and that is never too much.
        #[test]
        fn no_way_is_shorter_than_the_map_says(
            from in 0..RESERVE, unit in 0..RESERVE, side in prop::sample::select(vec![Side::Finns, Side::Soviets]),
            by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            let sector = quiet(None);
            let ends = [
                sector.convoys.depots[from % sector.convoys.depots.len()].at,
                sector.units[unit].command_post(),
            ];
            for [from, to] in [ends, [ends[1], ends[0]]] {
                let way = sector.way_for_a_truck((side, by), from, to);
                prop_assert_eq!(way.is_some(), sector.is_there_a_way_for_a_truck((side, by), from, to));
                let Some(way) = way else { continue };
                let least = at_least_metres(from, to);
                prop_assert!(least <= takes_metres(from, &way));
                // It isn't useless either.
                prop_assert!(least >= from.distance(to) - 2.0 * UNLOADS_WITHIN);
            }
        }

        /// The Staff knows who is cut off by enemies, whether or not it has the fuel to send anyone, or they are
        /// too far for horses.
        #[test]
        fn enemies_cut_a_company_off_and_a_lack_of_fuel_does_not(
            unit in 0..RESERVE, fuel in prop::sample::select(vec![0.0, 1.0, 10_000.0_f32]),
            around in prop_oneof![0..16_usize, Just(16)], away in 1_050.0..1_200.0_f32,
            by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            const ALL_AROUND: usize = 16;
            let mut sector = quiet(None);
            let mut truck = own_trucks(&sector)[0].clone();
            truck.by = by;
            let depot = truck.depot;
            // Where its Headquarters thinks that it is.
            let needs = sector.needs_of(Side::Finns).into_iter();
            let to = needs.filter(|it| it.to == To::Unit(unit)).map(|it| it.at).next().unwrap();
            let from = sector.convoys.depots[depot].at;
            sector.convoys.trucks = vec![truck];
            for number in 0..around {
                let bearing = std::f32::consts::TAU * number as f32 / ALL_AROUND as f32;
                let at = Point { east: to.east + away * bearing.sin(), north: to.north + away * bearing.cos() };
                let seen = Sighting { at: at.into(), men: 50, tanks: 0, seen_at: sector.steps };
                // The others write, because whoever writes tells what it has too.
                let writes = (unit + 1 + number % (RESERVE - 1)) % RESERVE;
                sector.report(writes, Claim::Spotted(seen), &[]);
            }
            let reports = sector.units.iter().flat_map(|unit| unit.dispatches().reports());
            let arrive = reports.filter(|it| !it.is_lost()).map(|it| it.arrives_at);
            sector.steps = arrive.max().unwrap_or(0);
            has_nothing(&mut sector, unit);
            sector.command(SectorCommand::Prioritise(unit, Priority::High));
            sector.convoys.depots[depot].goods[Good::Fuel] = fuel;
            let is_cut_off = sector.way_for_a_truck((Side::Finns, by), from, to).is_none();
            sector.runs_the_convoys();
            // Nobody looks any further once the only truck has left for someone else.
            let truck = &sector.convoys.trucks[0];
            prop_assume!(truck.doing == Doing::Waiting || truck.to == To::Unit(unit));
            prop_assert_eq!(sector.convoys.cut_off[unit].is_some(), is_cut_off);
        }
    }

    #[test]
    fn a_depot_with_little_fuel_supplies_whoever_is_close() {
        let mut sector = quiet(None);
        let depot = own_trucks(&sector)[0].depot;
        let at = sector.convoys.depots[depot].at;
        let kept = &mut 0;
        sector.convoys.trucks.retain(|it| {
            *kept += usize::from(it.depot == depot && it.side == Side::Finns);
            it.depot == depot && it.side == Side::Finns && *kept == 1
        });
        let away = |unit: &usize| sector.units[*unit].command_post().distance(at);
        let units = || 0..sector.units.len();
        let near = units().min_by(|a, b| away(a).total_cmp(&away(b))).unwrap();
        let far = units().max_by(|a, b| away(a).total_cmp(&away(b))).unwrap();
        let metres = away(&near);
        has_nothing(&mut sector, near);
        has_nothing(&mut sector, far);
        sector.command(SectorCommand::Prioritise(far, Priority::High));
        // Enough for the way there and back, with a few bends.
        sector.convoys.depots[depot].goods[Good::Fuel] = 2.6 * metres / 1_000.0;
        drive_on(&mut sector, 1);
        assert_eq!(sector.trucks()[0].to, To::Unit(near));
    }

    #[test]
    fn anti_tank_guns_get_the_shells_that_a_truck_has_lost() {
        let mut sector = quiet(None);
        let has_a_gun = |unit: &usize| sector.tank_guns_of(*unit).next().is_some();
        let unit = (0..sector.units.len()).find(has_a_gun).unwrap();
        let mut truck = own_trucks(&sector)[0].clone();
        truck.to = To::Unit(unit);
        truck.goods = Goods::of(Good::Shells, 1_000.0);
        // It is full, so it takes nothing.
        assert_eq!(sector.tank_guns_lack(unit).0, 0.0);
        sector.is_unloaded(&mut truck);
        assert_eq!(truck.goods[Good::Shells], 1_000.0);
        sector.tank_guns_are_empty();
        let (lacks, kept) = sector.tank_guns_lack(unit);
        assert_eq!(lacks, kept);
        sector.is_unloaded(&mut truck);
        assert_eq!(sector.tank_guns_lack(unit).0, 0.0);
        assert_eq!(truck.goods[Good::Shells], 1_000.0 - lacks);
        assert_eq!(truck.brought[Good::Shells], lacks);
    }

    #[test]
    fn new_men_ride_with_the_goods() {
        let mut sector = quiet(None);
        sector.units[RESERVE].platoons[0].men = 0;
        sector.units[RESERVE].everyone_knows_what_it_has();
        assert_eq!(sector.depots_are_filled(30).0, 30);
        let waiting =
            |sector: &Sector| sector.convoys.depots.iter().map(|it| it.men).sum::<usize>();
        assert_eq!(waiting(&sector), 30);
        drive_on(&mut sector, 1);
        // At most twenty men fit on a truck.
        assert!(own_trucks(&sector).iter().all(|it| it.cargo().1 <= 20));
        drive_on(&mut sector, 300);
        assert_eq!(sector.units[RESERVE].platoons[0].men, 30);
        assert_eq!(waiting(&sector), 0);
        sector.writes_a_supply_report();
        assert_eq!(sector.supply_report().unwrap().men_came, 30);
    }

    #[test]
    fn enemies_close_to_the_road_stop_trucks_and_the_staff_finds_out_later() {
        let lost = |away: f32| {
            let mut sector = quiet(None);
            has_nothing(&mut sector, RESERVE);
            drive_on(&mut sector, 60);
            let at = own_trucks(&sector)
                .iter()
                .find(|it| it.is_underway())
                .unwrap()
                .at;
            sector.army.groups = vec![Group::arriving(
                Land::summa(),
                50,
                0,
                Point {
                    north: at.north + away,
                    ..at
                },
            )];
            for _ in 0..60 {
                sector.trucks_are_attacked();
            }
            sector
        };
        assert_eq!(own_trucks(&lost(400.0)).len(), 12);
        let mut sector = lost(100.0);
        let left = own_trucks(&sector).len();
        assert!(left < 12, "{left}");
        sector.writes_a_supply_report();
        assert_eq!(
            (
                sector.supply_report().unwrap().trucks,
                sector.supply_report().unwrap().trucks_lost
            ),
            (12, 0)
        );
        sector.steps += 12 * HOUR;
        sector.writes_a_supply_report();
        let report = sector.supply_report().unwrap();
        assert_eq!((report.trucks, report.trucks_lost), (left, 12 - left));
        assert!(report.lost.weight() > 500.0);
        // One new truck comes each midnight.
        sector.depots_are_filled(0);
        assert_eq!(own_trucks(&sector).len(), left + 1);
    }

    #[test]
    fn a_finnish_platoon_stops_trucks_of_the_soviets() {
        let mut sector = quiet(None);
        let at = sector.units[RIGHT].platoons[0].at;
        let before = sector.trucks().len();
        let theirs = |it: &&mut Truck| it.side == Side::Soviets;
        sector.convoys.trucks.iter_mut().find(theirs).unwrap().at = at;
        for _ in 0..60 {
            sector.trucks_are_attacked();
        }
        assert_eq!(sector.trucks().len(), before - 1);
        assert!(sector.convoys.losses.is_empty());
    }

    #[test]
    fn shells_destroy_trucks_that_drive_under_them() {
        let mut sector = quiet(None);
        let at = sector.trucks()[0].at;
        let random = &mut SeededRandom::new(1);
        for _ in 0..400 {
            sector
                .convoys
                .are_shelled(|it| it.distance(at) < 50.0, random);
        }
        assert!(sector.trucks().iter().all(|it| it.at.distance(at) >= 50.0));
        assert!(!sector.trucks().is_empty());
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Whatever places the enemy takes, nobody is sent past one of them, and giving them back opens the same
        /// ways again. Taking one more never opens a way. Whoever is cut off is so at once, and the general hears
        /// by which place.
        #[test]
        fn nothing_gets_past_a_place_that_the_enemy_holds(
            side in prop::sample::select(vec![Side::Finns, Side::Soviets]),
            by in prop::sample::select(Transport::ALL.to_vec()),
            places in prop::collection::vec(any::<prop::sample::Index>(), 1..4),
            unit in 0..=RESERVE, which in any::<prop::sample::Index>(),
        ) {
            let mut sector = quiet(None);
            sector.ways_are_closed();
            let own = |sector: &Sector| sector.convoys.places_held_by(side, &sector.holders);
            let from = *which.get(&own(&sector));
            let to = sector.units[unit].command_post();
            let way = |sector: &Sector| sector.way_for_a_truck((side, by), from, to);
            let before = way(&sector);
            let all: Vec<Point> = sector.holders.each().map(|(it, _)| it.place.into()).collect();
            let mut is_open = before.is_some();
            for place in places {
                let at = *place.get(&all);
                sector.holders.change(|who, there, _| who != side && there == at);
                let now = way(&sector);
                prop_assert!(is_open || now.is_none());
                is_open = now.is_some();
                let ends = |it: &&Point| {
                    it.distance(from) > CLOSES_WITHIN && it.distance(to) > CLOSES_WITHIN
                };
                let closed = sector.closed_to(side);
                for closed in closed.iter().filter(ends) {
                    for leg in now.iter().flat_map(|it| it.windows(2)) {
                        // Between two squares outside the circle, a leg can cut off a bit of its edge.
                        let long = leg[0].distance(leg[1]);
                        prop_assert!(long < CLOSES_WITHIN / 2.0);
                        let edge = long * long / (4.0 * CLOSES_WITHIN) + 1.0;
                        prop_assert!(along(leg, *closed).1 > CLOSES_WITHIN - edge);
                    }
                }
                sector.ways_are_closed();
                let depots = own(&sector);
                let sleds = (Side::Finns, Transport::Sleds);
                let is_cut_off = !depots.iter().any(|it| sector.is_there_a_way_for_a_truck(sleds, *it, to));
                if side == Side::Finns {
                    prop_assert_eq!(sector.convoys.cut_off[unit].is_some(), is_cut_off);
                    let report = sector.supply_report();
                    let told = report.and_then(|it| it.cut_off.iter().find(|it| it.0 == unit));
                    prop_assert_eq!(told.is_some(), is_cut_off);
                    let by = told.and_then(|it| it.1).map(Point::from);
                    prop_assert!(by.is_none_or(|it| closed.contains(&it)));
                    let mover = Transport::Sleds.mover(side);
                    let ice = sector.land.ice(sector.steps);
                    let ways = depots.iter().filter_map(|it| Some((*it, sector.land.ground.route(*it, to, mover, ice)?)));
                    let ways: Vec<_> = ways.collect();
                    prop_assert_eq!(by.is_some(), is_cut_off && !ways.is_empty());
                    // No closer place closes the way from any depot.
                    for (from, way) in ways.iter().filter(|_| is_cut_off) {
                        let ends = [from, &to];
                        let apart = closed.iter().filter(|at| ends.iter().all(|it| it.distance(**at) > CLOSES_WITHIN));
                        for at in apart.filter(|at| way.iter().any(|it| it.distance(**at) < CLOSES_WITHIN - 1.0)) {
                            prop_assert!(by.is_some_and(|it| it.distance(to) <= at.distance(to)));
                        }
                    }
                }
            }
            let whole = Holders::at_first(sector.land);
            sector.holders.are_known_from(|at| whole.holder_at(at));
            prop_assert_eq!(way(&sector), before);
            sector.ways_are_closed();
            prop_assert!(side == Side::Soviets || sector.convoys.cut_off[unit].is_none());
        }

        /// Of all places on the ways from any depot, the one closest to the men is what cuts them off.
        #[test]
        fn the_closest_place_on_any_way_cuts_men_off(
            land in prop::sample::select(Land::on_the_first_day().to_vec()), unit in any::<prop::sample::Index>(),
            places in prop::collection::vec((any::<prop::sample::Index>(), 0.1..0.9_f32), 1..4),
        ) {
            let mut sector = Sector::at(land, 1);
            let (side, by) = (Side::Finns, Transport::Sleds);
            let to = sector.units[unit.index(sector.units.len())].command_post();
            // The depots can be anywhere around the company, and the enemy has a place on the way from each.
            let own: Vec<Point> = sector.holders.each().filter(|it| it.1 == side).map(|(it, _)| it.place.into()).collect();
            let mut depot = *sector.convoys.depots.iter().find(|it| it.side == side).expect("there is one");
            sector.convoys.depots.clear();
            let mut ways = Vec::new();
            for (place, part) in places {
                let from = *place.get(&own);
                let way = sector.land.ground.route(from, to, by.mover(side), sector.land.ice(sector.steps));
                let Some(way) = way else { continue };
                depot.at = from;
                sector.convoys.depots.push(depot);
                sector.convoys.closed_elsewhere[number(side)].push(way[(way.len() as f32 * part) as usize]);
                ways.push((from, way));
            }
            let closed = sector.closed_to(side);
            let by = sector.what_cuts_off(side, to);
            prop_assert!(by.is_none_or(|it| closed.contains(&it)));
            for (from, way) in ways {
                let apart = |at: &&Point| [from, to].iter().all(|it| it.distance(**at) > CLOSES_WITHIN);
                for at in closed.iter().filter(apart) {
                    if way.iter().any(|it| it.distance(*at) < CLOSES_WITHIN - 1.0) {
                        prop_assert!(by.is_some_and(|it| it.distance(to) <= at.distance(to)));
                    }
                }
            }
        }

        /// Trucks on their way when a place falls don't go on past it, and nothing that they carry is lost in the
        /// books.
        #[test]
        fn trucks_on_their_way_turn_back_when_a_place_falls(
            place in any::<prop::sample::Index>(), minutes in 0..90_u64, later in 1..90_u64,
        ) {
            let mut sector = quiet(None);
            for unit in 0..=RESERVE {
                has_nothing(&mut sector, unit);
            }
            drive_on(&mut sector, minutes);
            let all: Vec<Point> = sector.holders.each().map(|(it, _)| it.place.into()).collect();
            let at = *place.get(&all);
            sector.holders.change(|who, there, _| who == Side::Soviets && there == at);
            let goods = |sector: &Sector| {
                let books = sector.books(Side::Finns);
                Good::ALL.map(|it| books.there[it] + books.used[it] + books.lost[it])
            };
            let before = goods(&sector);
            sector.ways_are_closed();
            for truck in sector.trucks().iter().filter(|it| it.side == Side::Finns) {
                let Some(to) = truck.way.first() else { continue };
                let is_closed = sector.is_closed_to(Side::Finns, (truck.at, *to));
                prop_assert!(!truck.way.iter().any(|it| is_closed(*it)));
            }
            drive_on(&mut sector, later);
            for (now, before) in goods(&sector).iter().zip(before) {
                prop_assert!((now - before).abs() < 1.0);
            }
        }
    }

    #[test]
    fn trucks_go_around_enemies_that_were_reported_and_the_road_there_is_cut() {
        let mut sector = quiet(None);
        let depot = sector.convoys.held_by(Side::Finns, &sector.holders)[0];
        let from = sector.convoys.depots[depot].at;
        let to = sector.units[RESERVE].command_post();
        let way = sector
            .way_for_a_truck((Side::Finns, Transport::Truck), from, to)
            .unwrap();
        assert!(way[0].distance(to) <= UNLOADS_WITHIN);
        assert!(sector.cut_roads().is_empty());
        // They hold a supply point of ours, as everybody has known since midnight.
        let held = sector
            .known_holders()
            .filter(|(point, _)| point.is_a_depot());
        let own: Vec<Point> = held
            .filter(|(point, _)| point.belongs_to == Side::Finns)
            .map(|(point, _)| point.place.into())
            .collect();
        sector.everyone_knows_the_soviets_hold(own[0]);
        assert_eq!(sector.enemies_known_to(Side::Finns), [own[0]]);
        let near = |at: &Point| at.distance(own[0]) <= AVOIDS_WITHIN;
        for unit in 0..sector.units.len() {
            let to = sector.units[unit].command_post();
            let way = sector
                .way_for_a_truck((Side::Finns, Transport::Truck), own[1], to)
                .unwrap();
            assert!(!way.iter().any(near));
        }
        assert!(!sector.cut_roads().is_empty());
        let ends = sector.cut_roads().into_iter().flatten();
        assert!(ends.map(Point::from).all(|end| near(&end)));
        sector.writes_a_supply_report();
        assert!(!sector.supply_report().unwrap().cut_roads.is_empty());
    }

    #[test]
    fn whoever_takes_a_depot_destroys_what_is_there() {
        let mut sector = quiet(None);
        sector.depots_are_filled(41);
        let depot = sector.convoys.held_by(Side::Finns, &sector.holders)[0];
        let (at, men) = (
            sector.convoys.depots[depot].at,
            sector.convoys.depots[depot].men,
        );
        let there = |sector: &Sector| {
            own_trucks(sector)
                .iter()
                .filter(|it| it.at.distance(at) < 1.0)
                .count()
        };
        assert!(there(&sector) > 0 && men > 0);
        sector
            .holders
            .change(|side, point, _| side == Side::Soviets && point == at);
        assert_eq!(sector.holders.holder_at(at), Side::Soviets);
        sector.depots_fall();
        assert_eq!(
            (sector.convoys.depots[depot].goods, there(&sector)),
            (Goods::default(), 0)
        );
        // The new men come another night.
        assert_eq!(sector.replacements.tonight(0, 1.0), men);
        let before = in_the_depots(&sector, Side::Finns);
        let supply = sector.supply();
        assert!(supply < 1.0);
        let (_, shells) = sector.depots_are_filled(0);
        assert_eq!(
            shells,
            (sector.land.finns.shells_a_day as f32 * supply).round() as usize
        );
        assert_eq!(sector.convoys.depots[depot].goods, Goods::default());
        let came = in_the_depots(&sector, Side::Finns).beyond(before);
        assert!((came[Good::Shells] - shells as f32 * A_SHELL_WEIGHS).abs() < 10.0);
    }

    #[test]
    fn nothing_comes_for_a_side_without_depots() {
        let mut sector = quiet(None);
        sector.holders.change(|side, point, _| {
            let own = Land::summa()
                .setting()
                .points
                .iter()
                .find(|it| Point::from(it.place) == point);
            side == Side::Soviets && own.unwrap().belongs_to == Side::Finns
        });
        let before = in_the_depots(&sector, Side::Finns);
        assert_eq!(sector.depots_are_filled(100), (0, 0));
        assert_eq!(in_the_depots(&sector, Side::Finns), before);
    }

    #[test]
    fn soviet_guns_fire_barrages_as_long_as_they_have_shells() {
        let mut sector = quiet(None);
        let fires = (0..100)
            .filter(|_| sector.convoys.fires_a_barrage(300))
            .count();
        assert_eq!(fires, 3);
        drive_on(&mut sector, 1);
        assert!(
            sector
                .trucks()
                .iter()
                .all(|it| it.side == Side::Finns || !it.is_underway())
        );
        sector.depots_are_filled(0);
        drive_on(&mut sector, 300);
        assert!(sector.convoys.fires_a_barrage(300));
    }

    #[test]
    fn a_truck_supplies_every_group_of_soviets_around_it() {
        let at = Point {
            east: 3_700.0,
            north: 900.0,
        };
        let mut sector = quiet(Some(at));
        sector.army.groups.push(Group::arriving(
            Land::summa(),
            0,
            2,
            Point {
                east: 3_800.0,
                ..at
            },
        ));
        sector.army.groups.push(Group::arriving(
            Land::summa(),
            50,
            0,
            Point {
                east: 5_800.0,
                ..at
            },
        ));
        for group in &mut sector.army.groups {
            group.stores.goods = Goods::default();
        }
        sector.convoys.trucks.retain(|it| it.side == Side::Soviets);
        sector.convoys.trucks.truncate(1);
        sector
            .units
            .iter_mut()
            .flat_map(|it| &mut it.platoons)
            .for_each(|it| it.men = 0);
        drive_on(&mut sector, 150);
        let [men, tanks, others] =
            [0, 1, 2].map(|group: usize| sector.army.groups[group].stores.goods);
        let near = [men[Good::Ammunition] > 0.0, tanks[Good::Fuel] > 0.0];
        let far = others[Good::Ammunition] > 0.0;
        assert!(
            near == [true; 2] && !far || near == [false; 2] && far,
            "{men:?} {tanks:?} {others:?}"
        );
        let is_noted = [0, 1, 2].map(|group| {
            let is_supplied = (Who::Soviets(group), What::IsSupplied { men: 0 });
            let mut events = sector.trace.all();
            events.any(|(_, it)| (it.who, it.what) == is_supplied)
        });
        assert_eq!(is_noted, [men, tanks, others].map(|it| it.weight() > 0.0));
        assert!(is_noted.contains(&true));
        assert_eq!((men[Good::Fuel], tanks[Good::Ammunition]), (0.0, 0.0));
    }

    #[test]
    fn everyone_on_a_road_slows_the_trucks_there() {
        let sector = quiet(None);
        let road = Point {
            east: 2_300.0,
            north: 4_700.0,
        };
        let goes = |others: usize| {
            let mut sector = sector.clone();
            let mut truck = Truck::waiting(Transport::Truck, 0, Side::Finns, road);
            truck.way = vec![Point {
                north: 5_700.0,
                ..road
            }];
            sector.drives(&mut truck, &vec![road; others + 1]);
            (
                truck.at.distance(road),
                sector.convoys.held_up.iter().any(|it| *it > 0),
            )
        };
        let ((alone, free), (crowded, held_up)) = (goes(0), goes(2));
        assert!(
            alone > 5.0 && (crowded - alone / 2.0).abs() < 0.5,
            "{alone} {crowded}"
        );
        assert!(!free && held_up);
        let mut full = sector;
        full.convoys.held_up = vec![FULL_AFTER - 1, FULL_AFTER, 0, 0];
        full.writes_a_supply_report();
        assert_eq!(full.supply_report().unwrap().full_roads, [1]);
        assert_eq!(full.convoys.held_up, [0; 4]);
    }

    #[test]
    fn the_report_names_companies_that_run_short_or_are_cut_off() {
        let mut sector = quiet(None);
        has_nothing(&mut sector, 4);
        sector.convoys.cut_off[3] = Some(CutOff { by: None });
        sector.writes_a_supply_report();
        let report = sector.supply_report().unwrap();
        assert_eq!(
            report.short,
            [Good::Ammunition, Good::Food, Good::Winter].map(|good| (4, good))
        );
        assert_eq!(report.cut_off, [(3, None)]);
        assert_eq!(report.depots, in_the_depots(&sector, Side::Finns));
        assert_eq!(report.written_at, sector.steps());
    }

    #[test]
    fn only_stretches_of_a_road_behind_the_line_are_cut() {
        let bend = Point {
            east: 2_300.0,
            north: 4_700.0,
        };
        let near = Land::summa().ground.stretches_near(
            0,
            &[bend],
            |at| Land::summa().is_behind_the_line(at),
            300.0,
        );
        // It passes within 300 m of it for 600 m, in pieces of 50 m.
        assert!((9..=12).contains(&near.len()), "{}", near.len());
        assert!(
            near.iter()
                .flatten()
                .all(|end| Point::from(*end).distance(bend) <= 301.0)
        );
        assert!(Land::summa().ground.away_from_road(0, bend) < 1.0);
        let in_front = Point {
            east: 3_650.0,
            north: 900.0,
        };
        assert!(
            Land::summa()
                .ground
                .stretches_near(
                    0,
                    &[in_front],
                    |at| Land::summa().is_behind_the_line(at),
                    300.0
                )
                .is_empty()
        );
        assert!(
            Land::summa()
                .ground
                .stretches_near(0, &[], |at| Land::summa().is_behind_the_line(at), 300.0)
                .is_empty()
        );
    }
}

#[cfg(test)]
mod rules;
