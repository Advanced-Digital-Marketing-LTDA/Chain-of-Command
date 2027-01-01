use serde::{Deserialize, Serialize};

use crate::terrain::Point;
use crate::{Ground, Land, Place};

/// A point is taken once one side is this close to it and the other isn't, in metres.
pub(crate) const TAKEN_WITHIN: f32 = 300.0;
/// Whoever holds a crossroads moves this much faster on the roads this close to it.
const HASTE: f32 = 1.25;
const HASTENS_WITHIN: f32 = 1_500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash, PartialOrd, Ord)]
pub enum Side {
    Finns,
    Soviets,
}

impl Side {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Finns => Self::Soviets,
            Self::Soviets => Self::Finns,
        }
    }
}

/// What is there to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Feature {
    Village,
    Crossroads,
    Guns,
    Road,
    Hill,
    Supplies,
}

/// A place that both sides want.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct StrategicPoint {
    pub name: String,
    pub place: Place,
    pub feature: Feature,
    /// Whether losing all of these loses the battle.
    pub is_major: bool,
    /// Who holds it on the first day.
    pub belongs_to: Side,
    /// Whether it is a part of the city that the Soviets have to hold to win the War.
    #[serde(default)]
    pub is_in_the_city: bool,
}

impl StrategicPoint {
    /// Whether trucks are loaded here.
    pub(crate) fn is_a_depot(&self) -> bool {
        matches!(self.feature, Feature::Supplies | Feature::Road)
    }

    /// Whether the men and supplies of the side it belongs to come through here.
    pub fn brings_supplies(&self) -> bool {
        matches!(
            self.feature,
            Feature::Supplies | Feature::Road | Feature::Crossroads
        )
    }
}

impl Land {
    /// Where this point is among those of the Sector.
    pub(crate) fn number_of(self, point: &StrategicPoint) -> usize {
        let mut all = self.points.iter();
        all.position(|other| other.place == point.place)
            .expect("it is one of them")
    }

    /// Whether nobody can mistake this for another place: a prepared trench, a town or a supply point.
    pub(crate) fn is_known_to_all(self, at: Point) -> bool {
        let supplies = self.points.iter();
        let supplies = supplies.filter(|point| point.feature == Feature::Supplies);
        let towns = self.ground.towns.iter().copied();
        let mut towns = towns.chain(supplies.map(|point| point.place));
        self.ground.is_entrenched(at)
            || towns.any(|town| Point::from(town).distance(at) <= TAKEN_WITHIN)
    }
}

/// Who holds each of the Strategic Points of a Sector, in their order there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Holders {
    land: Land,
    sides: Vec<Side>,
}

impl Holders {
    pub fn at_first(land: Land) -> Self {
        let sides = land.points.iter().map(|point| point.belongs_to);
        Self {
            land,
            sides: sides.collect(),
        }
    }

    pub fn land(&self) -> Land {
        self.land
    }

    /// The Finns hold another of their lines. Its Strategic Points are the same.
    pub fn moves_to(&mut self, land: Land) {
        self.land = land;
    }

    pub fn each(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.land
            .setting()
            .points
            .iter()
            .zip(self.sides.iter().copied())
    }

    /// Who holds the Strategic Point here.
    pub fn holder_at(&self, place: Point) -> Side {
        let mut all = self.each();
        let there = all.find(|(point, _)| Point::from(point.place) == place);
        there.expect("it is a Strategic Point").1
    }

    /// Whether the Finns hold a Strategic Point of this division here. Those behind the next line of the Finns
    /// belong to others.
    pub fn is_finnish(&self, place: Point) -> bool {
        self.each()
            .any(|(point, side)| side == Side::Finns && Point::from(point.place) == place)
    }

    /// Each is held by whoever has the place.
    pub fn are_known_from(&mut self, holder: impl Fn(Point) -> Side) {
        for (point, side) in self.land.points.iter().zip(&mut self.sides) {
            *side = holder(point.place.into());
        }
    }

    /// Points change hands where only one side is near.
    pub fn change(&mut self, is_near: impl Fn(Side, Point, f32) -> bool) {
        for (point, holder) in self.land.points.iter().zip(&mut self.sides) {
            let near = |side| is_near(side, point.place.into(), TAKEN_WITHIN);
            match (near(Side::Finns), near(Side::Soviets)) {
                (true, false) => *holder = Side::Finns,
                (false, true) => *holder = Side::Soviets,
                _ => {}
            }
        }
    }

    /// The points that have changed hands, and who has them now.
    pub fn taken_since(
        &self,
        before: &Self,
    ) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        let changed = self.each().zip(&before.sides);
        changed
            .filter(|((_, now), before)| now != *before)
            .map(|(taken, _)| taken)
    }

    pub fn majors_of(&self, side: Side) -> usize {
        let majors = self.each().filter(|(point, _)| point.is_major);
        majors.filter(|(_, holder)| *holder == side).count()
    }

    /// Whether a side holds every major point that was its own.
    pub fn holds_its_majors(&self, side: Side) -> bool {
        self.each()
            .filter(|(point, _)| point.is_major && point.belongs_to == side)
            .all(|(_, holder)| holder == side)
    }

    /// Whether a side has lost every major point that was its own.
    pub fn has_lost_everything(&self, side: Side) -> bool {
        self.each()
            .filter(|(point, _)| point.is_major && point.belongs_to == side)
            .all(|(_, holder)| holder != side)
    }

    /// How many of its own supply points, supply roads and crossroads a side still holds, and how many
    /// it has. Those of the other side bring it nothing.
    pub fn supply_points(&self, side: Side) -> (usize, usize) {
        let own = self.each().filter(|(point, _)| {
            point.belongs_to == side && self.land.supplies_come_through(point)
        });
        own.fold((0, 0), |(held, all), (_, holder)| {
            (held + usize::from(holder == side), all + 1)
        })
    }

    /// How much of its men and supplies gets through to a side, from 0 to 1.
    pub fn supply(&self, side: Side) -> f32 {
        let (held, all) = self.supply_points(side);
        held as f32 / all.max(1) as f32
    }

    /// How much faster than usual this side moves here.
    pub fn haste(&self, side: Side, at: Point) -> f32 {
        let is_on_a_road = || matches!(self.land.ground.ground(at), Ground::Road | Ground::Village);
        let helps = |(point, holder): (&StrategicPoint, Side)| {
            point.feature == Feature::Crossroads
                && holder == side
                && at.distance(point.place.into()) <= HASTENS_WITHIN
        };
        if is_on_a_road() && self.each().any(helps) {
            HASTE
        } else {
            1.0
        }
    }
}
