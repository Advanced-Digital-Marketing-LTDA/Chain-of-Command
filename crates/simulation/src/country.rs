//! The whole Isthmus as the rules see it: one kind of ground for each square of 100 metres, and what kind
//! of water lies under the ice. Every Sector of the war on the Isthmus shares it.

use std::sync::{Arc, LazyLock};

use crate::isthmus::{Isthmus, Surface};
use crate::terrain::{Joined, SQUARE, Squares, every_metres};
use crate::{Ground, Land, Place, Point, Water};

/// How much higher than the ground around it a hill is, and how far around it, in metres.
const HILLS_RISE: f32 = 6.0;
const AROUND_A_HILL: f32 = 300.0;

/// Any piece of land with fewer squares than this and water around it is an island.
const AN_ISLAND: usize = 1_000;

/// Where the Vuoksi is water with a current, by the corners of rectangles.
const VUOKSI: [[Place; 2]; 2] = [
    [at(60_000, 64_000), at(93_500, 92_000)],
    [at(91_000, 57_500), at(119_900, 74_500)],
];
/// One place in the Gulf of Finland, one in the Bay of Viipuri and one in Lake Ladoga.
const SEAS: [Place; 3] = [at(45_000, 6_000), at(16_000, 66_000), at(131_000, 70_000)];

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

#[derive(Clone, Debug)]
pub(crate) struct Country {
    pub grounds: Arc<[Ground]>,
    /// The water in each square, also under a bridge.
    pub waters: Arc<[Option<Water>]>,
    /// Whether one can get to a square without crossing water. Islands are left out.
    pub mainland: Arc<[bool]>,
    pub joined: Arc<Joined>,
}

impl Country {
    pub fn get() -> &'static Self {
        static COUNTRY: LazyLock<Country> = LazyLock::new(|| Country::of(Isthmus::get()));
        &COUNTRY
    }

    /// Which water this is. What is too small for a square of its own is a lake like any other.
    pub fn water_at(&self, at: Point) -> Water {
        let squares = Squares::whole(Isthmus::WIDTH, Isthmus::DEPTH);
        let here = squares.square_at(at);
        let beside = (-1..=1).flat_map(|east| (-1..=1).map(move |north| (east, north)));
        let beside = beside.map(|(east, north)| {
            squares.square_at(Point {
                east: at.east + (east * SQUARE) as f32,
                north: at.north + (north * SQUARE) as f32,
            })
        });
        let mut waters = std::iter::once(here).chain(beside);
        let found = waters.find_map(|square| self.waters[square]);
        found.unwrap_or(Water::Lake)
    }

    fn of(isthmus: &Isthmus) -> Self {
        let squares = Squares::whole(Isthmus::WIDTH, Isthmus::DEPTH);
        let mut grounds: Vec<Ground> = (0..squares.count())
            .map(|square| isthmus.mostly(squares.middle_of(square)))
            .collect();
        for strait in isthmus.straits() {
            for along in every_metres(&strait, 25.0) {
                grounds[squares.square_at(along)] = Ground::Ice;
            }
        }
        let waters = waters(squares, &grounds);
        // The trenches on a shore are dry, but only the Finns in them can come and go before it freezes.
        for trench in isthmus.trenches() {
            for along in every_metres(trench, 25.0) {
                let square = squares.square_at(along);
                if let Surface::Ground(dry) = isthmus.exactly(along)
                    && dry != Ground::Ice
                    && grounds[square] == Ground::Ice
                {
                    grounds[square] = dry;
                }
            }
        }
        for road in isthmus.roads() {
            for along in every_metres(road, 25.0) {
                let square = squares.square_at(along);
                if grounds[square] != Ground::Village {
                    grounds[square] = Ground::Road;
                }
            }
        }
        Self {
            joined: Arc::default(),
            mainland: mainland(squares, &grounds).into(),
            grounds: grounds.into(),
            waters: waters.into(),
        }
    }

    /// Whether this is a hill that one can see far from.
    pub fn is_on_a_hill(at: Point) -> bool {
        let isthmus = Isthmus::get();
        if let Some(there) = isthmus.in_summa(at) {
            return Land::summa().ground.is_on_a_hill(there);
        }
        let around = (0..8).map(|way| {
            let (sin, cos) = (way as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            isthmus.height(Isthmus::inside(Point {
                east: at.east + sin * AROUND_A_HILL,
                north: at.north + cos * AROUND_A_HILL,
            }))
        });
        isthmus.height(at) - around.sum::<f32>() / 8.0 >= HILLS_RISE
    }
}

fn mainland(squares: Squares, grounds: &[Ground]) -> Vec<bool> {
    let mut mainland = vec![false; grounds.len()];
    let mut is_known = vec![false; grounds.len()];
    for first in 0..grounds.len() {
        let mut together = Vec::new();
        let mut open = vec![first];
        while let Some(square) = open.pop() {
            if grounds[square] != Ground::Ice && !std::mem::replace(&mut is_known[square], true) {
                together.push(square);
                open.extend(squares.around(square).into_iter().flatten());
            }
        }
        if together.len() >= AN_ISLAND {
            for square in together {
                mainland[square] = true;
            }
        }
    }
    mainland
}

fn waters(squares: Squares, grounds: &[Ground]) -> Vec<Option<Water>> {
    let is_water = |square: usize| grounds[square] == Ground::Ice;
    let in_the_vuoksi = |square: usize| {
        let middle = Place::from(squares.middle_of(square));
        VUOKSI.iter().any(|[from, to]| {
            (from.east..to.east).contains(&middle.east)
                && (from.north..to.north).contains(&middle.north)
        })
    };
    let mut waters: Vec<Option<Water>> = (0..grounds.len())
        .map(|square| is_water(square).then_some(Water::Lake))
        .collect();
    // Whatever hangs together with these is the same water, also where it only does so at a corner.
    let mut fills = |from: Vec<usize>, water: Water, may: &dyn Fn(usize) -> bool| {
        let mut open = from;
        while let Some(square) = open.pop() {
            if waters[square] != Some(Water::Lake) || !may(square) {
                continue;
            }
            waters[square] = Some(water);
            let middle = squares.middle_of(square);
            open.extend((0..8).map(|way| {
                let (sin, cos) = (way as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                squares.square_at(Point {
                    east: middle.east + sin.round() * 100.0,
                    north: middle.north + cos.round() * 100.0,
                })
            }));
        }
    };
    let in_the_middle = [at(76_000, 68_000), at(100_500, 71_000)];
    let square_at = |place: &Place| squares.square_at((*place).into());
    let vuoksi = in_the_middle.iter().map(square_at).collect();
    fills(vuoksi, Water::Vuoksi, &in_the_vuoksi);
    fills(SEAS.iter().map(square_at).collect(), Water::Sea, &|_| true);
    waters
}
