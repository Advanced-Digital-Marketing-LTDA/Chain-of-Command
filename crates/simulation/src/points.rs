use serde::{Deserialize, Serialize};

use crate::terrain::Point;
use crate::{Ground, Place, Terrain};

/// A point is taken once one side is this close to it and the other isn't, in metres.
pub(crate) const TAKEN_WITHIN: f32 = 300.0;
/// Whoever holds a crossroads moves this much faster on the roads this close to it.
const HASTE: f32 = 1.25;
const HASTENS_WITHIN: f32 = 1_500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Finns,
    Soviets,
}

/// What is there to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    Village,
    Crossroads,
    Guns,
    Road,
    Hill,
    Supplies,
}

/// A place that both sides want.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrategicPoint {
    pub name: &'static str,
    pub place: Place,
    pub feature: Feature,
    /// Whether losing all of these loses the battle.
    pub is_major: bool,
    /// Who holds it on the first day.
    pub belongs_to: Side,
    /// Its part in the shells and men that reach whoever holds it.
    brings: u32,
}

const fn point(
    name: &'static str,
    (east, north): (i32, i32),
    feature: Feature,
    belongs_to: Side,
    brings: u32,
) -> StrategicPoint {
    StrategicPoint {
        name,
        place: Place { east, north },
        feature,
        is_major: false,
        belongs_to,
        brings,
    }
}

const fn major(point: StrategicPoint) -> StrategicPoint {
    StrategicPoint {
        is_major: true,
        ..point
    }
}

impl StrategicPoint {
    pub const ALL: [Self; 13] = [
        major(point(
            "Summa",
            (3_300, 2_650),
            Feature::Village,
            Side::Finns,
            2,
        )),
        major(point(
            "Lähde road junction",
            (4_700, 4_050),
            Feature::Crossroads,
            Side::Finns,
            2,
        )),
        major(point(
            "Soviet guns",
            (2_600, 640),
            Feature::Guns,
            Side::Soviets,
            2,
        )),
        major(point(
            "Soviet supply road",
            (5_880, 700),
            Feature::Road,
            Side::Soviets,
            3,
        )),
        point("Hill 65.5", (5_700, 2_400), Feature::Hill, Side::Finns, 0),
        point("West hill", (2_300, 2_700), Feature::Hill, Side::Finns, 0),
        point(
            "Summa crossroads",
            (2_900, 3_600),
            Feature::Crossroads,
            Side::Finns,
            2,
        ),
        point(
            "Rear crossroads",
            (2_300, 4_700),
            Feature::Crossroads,
            Side::Finns,
            1,
        ),
        point(
            "West supply point",
            (1_700, 5_900),
            Feature::Supplies,
            Side::Finns,
            3,
        ),
        point(
            "East supply point",
            (5_080, 5_900),
            Feature::Supplies,
            Side::Finns,
            3,
        ),
        point(
            "Soviet hill",
            (3_200, 1_100),
            Feature::Hill,
            Side::Soviets,
            0,
        ),
        point(
            "Soviet crossroads",
            (3_700, 700),
            Feature::Crossroads,
            Side::Soviets,
            2,
        ),
        point(
            "Soviet supply point",
            (3_890, 60),
            Feature::Supplies,
            Side::Soviets,
            3,
        ),
    ];
}

/// Who holds each of the Strategic Points, in the order of `StrategicPoint::ALL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Holders([Side; StrategicPoint::ALL.len()]);

impl Holders {
    pub fn at_first() -> Self {
        Self(StrategicPoint::ALL.map(|point| point.belongs_to))
    }

    pub fn each(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        StrategicPoint::ALL.iter().zip(self.0)
    }

    /// Points change hands where only one side is near.
    pub fn change(&mut self, is_near: impl Fn(Side, Point, f32) -> bool) {
        for (point, holder) in StrategicPoint::ALL.iter().zip(&mut self.0) {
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
        let changed = self.each().zip(before.0);
        changed
            .filter(|((_, now), before)| now != before)
            .map(|(taken, _)| taken)
    }

    pub fn majors_of(&self, side: Side) -> usize {
        let majors = self.each().filter(|(point, _)| point.is_major);
        majors.filter(|(_, holder)| *holder == side).count()
    }

    /// Whether a side has lost every major point that was its own.
    pub fn has_lost_everything(&self, side: Side) -> bool {
        self.each()
            .filter(|(point, _)| point.is_major && point.belongs_to == side)
            .all(|(_, holder)| holder != side)
    }

    /// How much gets through to a side, where 1 is as much as on the first day.
    pub fn supply(&self, side: Side) -> f32 {
        let holds = self.each().filter(|(_, holder)| *holder == side);
        let now: u32 = holds.map(|(point, _)| point.brings).sum();
        let first = StrategicPoint::ALL.iter();
        let first = first.filter(|point| point.belongs_to == side);
        now as f32 / first.map(|point| point.brings).sum::<u32>() as f32
    }

    /// How much faster than usual this side moves here.
    pub fn haste(&self, side: Side, at: Point) -> f32 {
        let is_on_a_road = || matches!(Terrain::summa().ground(at), Ground::Road | Ground::Village);
        let helps = |(point, holder): (&StrategicPoint, Side)| {
            point.feature == Feature::Crossroads
                && holder == side
                && at.distance(point.place.into()) <= HASTENS_WITHIN
        };
        if self.each().any(helps) && is_on_a_road() {
            HASTE
        } else {
            1.0
        }
    }
}
