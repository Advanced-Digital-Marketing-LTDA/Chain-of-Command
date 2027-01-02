//! A whole region as the rules see it: one kind of ground for each square of 100 metres, and what kind of
//! water lies under the ice. Every Sector in the region shares it.

use std::sync::{Arc, OnceLock};

use crate::isthmus::{Extent, Isthmus, REGIONS, Surface};
use crate::terrain::{Joined, SQUARE, Squares, every_metres};
use crate::{Ground, Land, Place, Point, Water};

/// How much higher than the ground around it a hill is, and how far around it, in metres.
const HILLS_RISE: f32 = 6.0;
const AROUND_A_HILL: f32 = 300.0;

/// Any piece of land with fewer squares than this and water around it is an island.
const AN_ISLAND: usize = 1_000;

/// The rivers of the south that have a current: the Vuoksi with Suvanto, and the Kymi. Each has a place in
/// the middle of it, and the rectangles that it is in, by their corners.
const RIVERS: [(Place, &[[Place; 2]]); 3] = [
    (at(76_000, 68_000), &VUOKSI),
    (at(100_500, 71_000), &VUOKSI),
    (KYMI_AT, &[[at(-117_000, 52_000), at(-79_000, 94_000)]]),
];
const VUOKSI: [[Place; 2]; 2] = [
    [at(60_000, 64_000), at(93_500, 104_000)],
    [at(91_000, 57_500), at(119_900, 74_500)],
];
const KYMI_AT: Place = at(-86_000, 90_000);
/// In each region, places in the sea and the great lake: in the Gulf of Finland, in the Bay of Viipuri, in
/// Lake Ladoga, and in the Arctic Ocean.
const SEAS: [&[(Place, Water)]; REGIONS.len()] = [
    &[
        (at(45_000, 6_000), Water::Sea),
        (at(16_000, 66_000), Water::Sea),
        (at(131_000, 70_000), Water::Sea),
    ],
    &[(at(150_000, 145_000), Water::Sea)],
    &[],
    &[],
    &[(at(130_000, 1_090_000), Water::Ocean)],
];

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
    pub fn get(region: usize) -> &'static Self {
        static COUNTRIES: [OnceLock<Country>; REGIONS.len()] =
            [const { OnceLock::new() }; REGIONS.len()];
        COUNTRIES[region].get_or_init(|| Country::of(Isthmus::get(), region))
    }

    /// Which water this is. What is too small for a square of its own is a lake like any other.
    pub fn water_at(at: Point) -> Water {
        let region = Extent::of(at);
        let squares = Squares::of(REGIONS[region]);
        let here = squares.square_at(at);
        let beside = (-1..=1).flat_map(|east| (-1..=1).map(move |north| (east, north)));
        let beside = beside.map(|(east, north)| {
            squares.square_at(Point {
                east: at.east + (east * SQUARE) as f32,
                north: at.north + (north * SQUARE) as f32,
            })
        });
        let mut waters = std::iter::once(here).chain(beside);
        let found = waters.find_map(|square| Self::get(region).waters[square]);
        found.unwrap_or(Water::Lake)
    }

    fn of(isthmus: &Isthmus, region: usize) -> Self {
        let squares = Squares::of(REGIONS[region]);
        let mut grounds: Vec<Ground> = (0..squares.count())
            .map(|square| isthmus.mostly(squares.middle_of(square)))
            .collect();
        let is_here = |line: &[Point]| Extent::of(line[0]) == region;
        for strait in isthmus.straits().filter(|line| is_here(line)) {
            for along in every_metres(&strait, 25.0) {
                grounds[squares.square_at(along)] = Ground::Ice;
            }
        }
        let waters = waters(region, squares, &grounds);
        // The trenches on a shore are dry, but only the Finns in them can come and go before it freezes.
        for trench in isthmus.trenches().iter().filter(|line| is_here(line)) {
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
        for road in isthmus.roads_in(region) {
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
            isthmus.height_on_maps(Isthmus::inside(Point {
                east: at.east + sin * AROUND_A_HILL,
                north: at.north + cos * AROUND_A_HILL,
            }))
        });
        isthmus.height_on_maps(at) - around.sum::<f32>() / 8.0 >= HILLS_RISE
    }
}

fn mainland(squares: Squares, grounds: &[Ground]) -> Vec<bool> {
    let mut mainland = vec![false; grounds.len()];
    let mut is_known = vec![false; grounds.len()];
    for first in 0..grounds.len() {
        if is_known[first] || grounds[first] == Ground::Ice {
            continue;
        }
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

fn waters(region: usize, squares: Squares, grounds: &[Ground]) -> Vec<Option<Water>> {
    let is_water = |square: usize| grounds[square] == Ground::Ice;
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
    let square_at = |place: Place| squares.square_at(place.into());
    if region == 0 {
        for (place, parts) in RIVERS {
            fills(vec![square_at(place)], Water::Vuoksi, &|square| {
                let middle = Place::from(squares.middle_of(square));
                parts.iter().any(|[from, to]| {
                    (from.east..to.east).contains(&middle.east)
                        && (from.north..to.north).contains(&middle.north)
                })
            });
        }
    }
    for (place, water) in SEAS[region] {
        fills(vec![square_at(*place)], *water, &|_| true);
    }
    waters
}
