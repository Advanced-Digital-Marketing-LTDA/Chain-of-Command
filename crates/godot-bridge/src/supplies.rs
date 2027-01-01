//! What the trucks and sleds carry, who gets it first and what is left.

use godot::prelude::*;
use simulation::{
    Cut, Good, Goods, Place, Point, Priority, RailNews, Railways, Sector, SectorCommand, Side,
    Site, Transport, UnitBattle, WholeFront,
};

use crate::land::{drawn, facing, point_under};
use crate::map::{place, vector};
use crate::{WarSession, buffer, by_name, count, side_name, whole};

/// A truck further than this from where one was a moment ago is another one.
const SAME_WITHIN: f32 = 150.0;
/// How many sleds go in a column, and how far each is behind the one before it, in metres.
const SLEDS: usize = 5;
const SLEDS_APART: f32 = 8.0;
/// How far sleds keep to the right, in metres, so that they don't stand in the trucks at the same depot.
const BESIDE_TRUCKS: f32 = 5.0;

/// A truck as it is drawn, or the first sled of a column.
#[derive(Clone, Copy)]
struct Drawn {
    side: Side,
    by: Transport,
    at: Point,
    faces: f32,
}

impl Drawn {
    /// Where the sled is that comes so many after the first one of its column.
    fn behind(self, sleds: usize) -> Self {
        let back = sleds as f32 * SLEDS_APART;
        let (sin, cos) = self.faces.sin_cos();
        let at = Point {
            east: self.at.east - back * sin + BESIDE_TRUCKS * cos,
            north: self.at.north - back * cos - BESIDE_TRUCKS * sin,
        };
        Self { at, ..self }
    }
}

/// The sector moves the trucks every few seconds. Until it does again, they are drawn on their way from
/// where they were before.
#[derive(Default)]
pub struct Trucks {
    moved_at: u64,
    were: Vec<Drawn>,
    are: Vec<Drawn>,
}

impl Trucks {
    pub fn follow(&mut self, sector: &Sector) {
        let moved_at = sector.steps() / UnitBattle::PIECE;
        if !self.are.is_empty() && moved_at == self.moved_at {
            return;
        }
        self.moved_at = moved_at;
        let trucks = sector.trucks().iter().map(|truck| {
            let (at, to) = (truck.at(), truck.goes_to());
            Drawn {
                side: truck.side(),
                by: truck.by(),
                at,
                faces: to.map_or(0.0, |to| Site::bearing(at, to)),
            }
        });
        self.were = std::mem::replace(&mut self.are, trucks.collect());
    }

    /// Everyone of a side where they are now. `part` is how much of the time until the next move is over.
    fn now(&self, side: Side, by: Transport, part: f32) -> impl Iterator<Item = Drawn> {
        self.are
            .iter()
            .filter(move |it| (it.side, it.by) == (side, by))
            .map(move |now| {
                let away = |was: &&Drawn| was.at.distance(now.at);
                let were = self
                    .were
                    .iter()
                    .filter(|was| (was.side, was.by) == (side, by));
                let was = were.min_by(|a, b| away(a).total_cmp(&away(b)));
                let from = was
                    .filter(|was| away(was) < SAME_WITHIN)
                    .map_or(now.at, |was| was.at);
                Drawn {
                    at: from.towards(now.at, part),
                    ..*now
                }
            })
    }
}

pub fn priority_name(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Normal => "normal",
        Priority::High => "high",
    }
}

pub fn good_name(good: Good) -> &'static str {
    match good {
        Good::Ammunition => "ammunition",
        Good::Food => "food",
        Good::Winter => "winter",
        Good::Fuel => "fuel",
        Good::Shells => "shells",
    }
}

pub fn good_names(goods: impl Iterator<Item = Good>) -> PackedStringArray {
    goods.map(|good| GString::from(good_name(good))).collect()
}

/// Whole kilograms of each good that there is any of, by its name.
fn weights(goods: Goods) -> VarDictionary {
    let mut weights = VarDictionary::new();
    for good in Good::ALL {
        let kg = goods[good].round() as i32;
        if kg > 0 {
            weights.set(good_name(good), kg);
        }
    }
    weights
}

fn numbers(all: &[usize]) -> PackedInt32Array {
    all.iter().map(|number| count(*number)).collect()
}

fn cut_name(by: Cut) -> &'static str {
    match by {
        Cut::Shells => "shells",
        Cut::Bombs => "bombs",
        Cut::Raiders => "raiders",
        Cut::Retreat => "retreat",
        Cut::Taken => "taken",
    }
}

impl WarSession {
    /// Only the whole front has railways.
    fn railways(&self) -> Option<&Railways> {
        self.session
            .front()
            .other_sectors()
            .map(WholeFront::railways)
    }

    /// What a Supply Report says of the trains. `cut` is empty while they get through.
    fn rail_news(&self, news: &RailNews) -> VarDictionary {
        let mut cut = VarDictionary::new();
        if let Some(line) = news.cut {
            cut = vdict! {
                "at" => vector(line.at),
                "by" => cut_name(line.by),
                "since" => self.time_at(line.since),
            };
            if let Some(mended_at) = line.mended_at {
                cut.set("mended_at", self.time_at(mended_at));
            }
        }
        vdict! {
            "came" => count(news.came),
            "lost" => count(news.lost),
            "goods_lost" => &weights(news.goods_lost),
            "men_lost" => count(news.men_lost),
            "on_the_way" => &weights(news.on_the_way),
            "men_on_the_way" => count(news.men_on_the_way),
            "waiting" => count(news.waiting),
            "is_full" => news.is_full,
            "cut" => &cut,
        }
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// What the Finns know of their railways: where `trains` are and where those stand that wait before a cut,
    /// where repair `crews` are at work or on their way to it, and the `cuts` with what cut each.
    #[func]
    fn railway_map(&self) -> VarDictionary {
        let Some(railways) = self.railways() else {
            return VarDictionary::new();
        };
        let all = |places: &mut dyn Iterator<Item = Point>| -> Array<Vector2i> {
            places.map(|at| vector(at.into())).collect()
        };
        let trains = |waits: bool| {
            let its = railways.trains(Side::Finns).filter(move |it| it.1 == waits);
            all(&mut its.map(|(at, _)| at))
        };
        let crews = railways.crews(Side::Finns).filter(|(_, works)| *works);
        let cuts = || railways.cuts(Side::Finns);
        let by: PackedStringArray = cuts().map(|(_, by)| GString::from(cut_name(by))).collect();
        vdict! {
            "trains" => &trains(false),
            "waiting" => &trains(true),
            "crews" => &all(&mut crews.map(|(at, _)| at)),
            "cuts" => &all(&mut cuts().map(|(at, _)| at)),
            "cut_by" => &by,
        }
    }

    /// Where the trucks are that bring the division its supplies, without those that wait at the depot.
    #[func]
    fn trucks_on_the_way(&self) -> Array<Vector2i> {
        self.on_the_way(Transport::Truck)
    }

    /// The same for its columns of sleds.
    #[func]
    fn sleds_on_the_way(&self) -> Array<Vector2i> {
        self.on_the_way(Transport::Sleds)
    }

    /// Has the repair crews mend the cut closest to this place first.
    #[func]
    fn mend_first(&mut self, at: Vector2i) {
        self.session
            .command_sector(SectorCommand::MendFirst(place(at)));
    }

    /// Whether anything that the Finns hold is cut close enough to this place.
    #[func]
    fn can_mend_at(&self, at: Vector2i) -> bool {
        self.railways()
            .is_some_and(|railways| railways.is_cut_near(Side::Finns, place(at)))
    }

    /// The newest Supply Report, or nothing before the first one. Goods are in kg by name, companies are
    /// numbers in `units()`, and roads are numbers from 0 to 3. `short` has the names of what each company runs
    /// short of. `cut_off` has the place by which the enemy cuts off each company that nothing can reach, or no
    /// place if something else is in the way.
    #[func]
    fn supply_report(&self) -> VarDictionary {
        let Some(report) = self.session.sector().supply_report() else {
            return VarDictionary::new();
        };
        let mut short = VarDictionary::new();
        for unit in 0..self.session.sector().units().len() {
            let of_it = report.short.iter().filter(|(who, _)| *who == unit);
            let goods = good_names(of_it.map(|(_, good)| *good));
            if !goods.is_empty() {
                short.set(count(unit), &goods);
            }
        }
        let mut cut_off = VarDictionary::new();
        for (unit, by) in &report.cut_off {
            let by: Array<Vector2i> = by.iter().map(|at| vector(*at)).collect();
            cut_off.set(count(*unit), &by);
        }
        vdict! {
            "written_at" => self.time_at(report.written_at),
            "came" => &weights(report.came),
            "men_came" => count(report.men_came),
            "lost" => &weights(report.lost),
            "men_lost" => count(report.men_lost),
            "trucks_lost" => count(report.trucks_lost),
            "sleds_lost" => count(report.sleds_lost),
            "trucks" => count(report.trucks),
            "sleds" => count(report.sleds),
            "depots" => &weights(report.depots),
            "men_waiting" => count(report.men_waiting),
            "short" => &short,
            "cut_off" => &cut_off,
            "full_roads" => &numbers(&report.full_roads),
            "cut_roads" => &numbers(&report.cut_roads),
            "rail" => &self.rail_news(&report.rail),
        }
    }

    /// The Staff sends this company what it needs after the others, with them or before them: low, normal
    /// or high.
    #[func]
    fn prioritise(&mut self, unit: i32, priority: GString) {
        let all = [Priority::Low, Priority::Normal, Priority::High];
        let priority = by_name(&priority, &all, priority_name);
        self.session
            .command_sector(SectorCommand::Prioritise(whole(unit), priority));
    }

    /// The stretches of the roads that the trucks keep off, as pairs of places.
    #[func]
    fn cut_roads(&self) -> Array<Vector2i> {
        let cut = self.session.sector().cut_roads();
        let ends = cut.into_iter().flatten();
        ends.map(|end: Place| vector(end)).collect()
    }

    /// What the company of the player's platoon has with it: rifle rounds for each man, days of food, and
    /// what it runs `short` of.
    #[func]
    fn own_supplies(&self) -> VarDictionary {
        let (unit, _) = self.session.front().platoon();
        let company = &self.session.sector().units()[unit];
        let (goods, men) = (company.goods(), company.standing());
        if men == 0 {
            return VarDictionary::new();
        }
        vdict! {
            "rounds" => (goods.rounds() / men as f32) as i32,
            "days_of_food" => goods.days_of_food(men),
            "short" => &good_names(goods.runs_short(men)),
        }
    }

    /// The trucks of one side within so many metres of a drawn x and z, as the buffer of a MultiMesh.
    #[func]
    fn trucks(&self, side: GString, around: Vector2, within: f32) -> PackedFloat32Array {
        let near = self.transports(&side, Transport::Truck, around, within);
        buffer(near.map(|it| Transform3D::new(facing(it.faces), drawn(it.at, 0.0))))
    }

    /// The same for its sleds, each with its horse.
    #[func]
    fn sleds(&self, side: GString, around: Vector2, within: f32) -> PackedFloat32Array {
        let near = self.transports(&side, Transport::Sleds, around, within);
        let all = near.flat_map(|first| (0..SLEDS).map(move |sled| first.behind(sled)));
        buffer(all.map(|it| Transform3D::new(facing(it.faces), drawn(it.at, 0.0))))
    }
}

impl WarSession {
    fn on_the_way(&self, by: Transport) -> Array<Vector2i> {
        let own = self.session.sector().trucks().iter();
        let own = own.filter(|it| (it.side(), it.by()) == (Side::Finns, by));
        let own = own.filter(|it| it.goes_to().is_some());
        own.map(|it| vector(it.place())).collect()
    }

    fn transports(
        &self,
        side: &GString,
        by: Transport,
        around: Vector2,
        within: f32,
    ) -> impl Iterator<Item = Drawn> {
        let side = by_name(side, &[Side::Finns, Side::Soviets], side_name);
        let around = point_under(around.x, around.y);
        let steps = self.session.sector().steps() % UnitBattle::PIECE;
        let part = (steps as f32 + self.session.part_of_step()) / UnitBattle::PIECE as f32;
        let near = self.trucks.now(side, by, part);
        near.filter(move |it| it.at.distance(around) <= within)
    }
}
