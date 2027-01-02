//! The map of the Isthmus as a picture, as close or as far as it is wanted.

use crate::country::Country;
use crate::{Ground, Isthmus, Point, Water};

use super::between::{Cover, cover};
use super::packed::WIDE_PIXEL;
use super::piece::{Paint, bytes, shade};
use super::region::{Extent, REGIONS};

/// What a map shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Its south-western corner, in metres.
    pub from: Point,
    /// How many metres each pixel is.
    pub metres: f32,
    pub width: usize,
    pub height: usize,
}

/// What it is drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Inks {
    /// Woods, open ground and swamp.
    pub covers: [Paint; 3],
    pub village: Paint,
    /// Each water in the order of `Water::ALL`, open or frozen.
    pub waters: [Paint; Water::ALL.len()],
    /// Beyond the edge of the map. Where nobody can go, the land fades into it.
    pub nothing: Paint,
    pub road: Paint,
    pub paved_road: Paint,
    /// Along both sides of a paved road, and a railway between its ties.
    pub dark: Paint,
    pub light: Paint,
    pub river: Paint,
    pub trench: Paint,
    pub border: Paint,
}

/// Roads get no wider on the map than this many pixels, and no thinner than a part of one.
const WIDEST: f32 = 3.0;
const ROAD: f32 = 24.0;
const THINNEST: f32 = 0.5;
/// However far away, a paved road and a railway are this wide.
const PAVED: f32 = 1.5;
const RAILWAY: f32 = 3.0;
/// What a paved road has on each side, in pixels for each pixel of a road.
const EDGE: f32 = 0.6;
/// The white parts of a railway are this long, and as far apart, in pixels for each pixel of its width.
const DASH: f32 = 2.5;
/// A trench has a tooth every so many pixels, this long, towards the enemy.
const TEETH_APART: f32 = 9.0;
const TOOTH: f32 = 5.0;
const TRENCH: f32 = 2.4;

/// How much of its color the land has where nobody can go.
const FADED: f32 = 0.5;

impl Inks {
    /// What a place between the grounds of the war looks like.
    fn between(&self, at: Point) -> Paint {
        let ink = match cover(at) {
            None => return self.nothing,
            Some(Cover::Land(ground)) => self.covers[cover_number(ground)],
            Some(Cover::Water(water)) => self.waters[water as usize],
        };
        std::array::from_fn(|part| ink[part] * FADED + self.nothing[part] * (1.0 - FADED))
    }
}

impl Sheet {
    /// Where the middle of a pixel is on the ground. The rows run from north to south.
    fn at(&self, column: usize, row: usize) -> Point {
        Point {
            east: self.from.east + (column as f32 + 0.5) * self.metres,
            north: self.from.north + ((self.height - row) as f32 - 0.5) * self.metres,
        }
    }

    /// Whether any of a region is on it.
    fn shows(&self, region: Extent) -> bool {
        let wide = |pixels: usize| pixels as f32 * self.metres;
        let corner = Point::from(region.corner);
        corner.east < self.from.east + wide(self.width)
            && corner.north < self.from.north + wide(self.height)
            && corner.east + region.wide as f32 > self.from.east
            && corner.north + region.deep as f32 > self.from.north
    }

    /// Where a place on the ground is on it, in pixels from its north-western corner.
    fn pixel(&self, at: Point) -> [f32; 2] {
        [
            (at.east - self.from.east) / self.metres,
            self.height as f32 - (at.north - self.from.north) / self.metres,
        ]
    }
}

impl Isthmus {
    /// The map as three bytes for each pixel, from the north-west to the south-east.
    pub fn map(&self, sheet: Sheet, inks: &Inks) -> Vec<u8> {
        let mut picture = Vec::with_capacity(sheet.width * sheet.height * 3);
        for row in 0..sheet.height {
            for column in 0..sheet.width {
                let at = sheet.at(column, row);
                picture.extend(if Self::inside(at).distance(at) > 1.0 {
                    bytes(inks.between(at), 1.0)
                } else {
                    let covers = match self.on_a_map(at, sheet.metres) {
                        Ground::Ice => inks.waters[Country::water_at(at) as usize],
                        Ground::Village => inks.village,
                        ground => inks.covers[cover_number(ground)],
                    };
                    bytes(covers, self.relief(at, sheet.metres))
                });
            }
        }
        let mut drawing = Drawing { sheet, picture };
        let road = (ROAD / sheet.metres).clamp(THINNEST, WIDEST);
        // Close to the ground they are as wide as they are.
        let paved = (road * 1.3).max(PAVED);
        let cased = paved + (2.0 * EDGE * road).max(1.0);
        let rail = cased.max(RAILWAY);
        let dash = DASH * rail * sheet.metres;
        let (apart, long) = (TEETH_APART * sheet.metres, TOOTH * sheet.metres);
        for (number, extent) in REGIONS.into_iter().enumerate() {
            if !sheet.shows(extent) {
                continue;
            }
            let region = self.region_of(number);
            drawing.draws_all(region.rivers.all(), road, inks.river);
            drawing.draws_all(region.roads.all(), road, inks.road);
            drawing.draws_all(&region.paved, cased, inks.dark);
            drawing.draws_all(&region.paved, paved, inks.paved_road);
            let railways = region.railways.all();
            drawing.draws_all(railways, rail, inks.dark);
            for (from, to) in railways.iter().flat_map(|line| dashes(line, dash)) {
                drawing.draws(from, to, rail * 0.5, inks.light);
            }
            drawing.draws_all(&[self.border(number)], 2.0, inks.border);
            // Nothing may hide them.
            let trenches = region.trenches.all();
            drawing.draws_all(trenches, TRENCH, inks.trench);
            for (from, to) in (trenches.iter()).flat_map(|line| teeth(line, apart, long)) {
                drawing.draws(from, to, TRENCH * 0.8, inks.trench);
            }
        }
        drawing.picture
    }

    pub(super) fn on_a_map(&self, at: Point, metres: f32) -> Ground {
        let (there, outside) = self.on_summas_map(at);
        if metres >= 0.8 * WIDE_PIXEL as f32 {
            self.mostly(at)
        } else if outside == 0.0 {
            Self::summa().lies_here(there)
        } else {
            self.region(at).covers.at(at)
        }
    }

    /// Light and shade on the hills. The further away, the steeper they look.
    pub(super) fn relief(&self, at: Point, metres: f32) -> f32 {
        let apart = metres.max(20.0);
        let height = |east: f32, north: f32| {
            self.height_on_maps(Point {
                east: at.east + east,
                north: at.north + north,
            }) / apart
        };
        const STEEPER: f32 = 2.5;
        let here = height(0.0, 0.0) * STEEPER;
        shade(
            here,
            height(-apart, 0.0) * STEEPER,
            height(0.0, apart) * STEEPER,
        )
    }
}

pub(super) fn cover_number(ground: Ground) -> usize {
    match ground {
        Ground::Woods => 0,
        // The map draws its roads as lines.
        Ground::Open | Ground::Road => 1,
        Ground::Swamp => 2,
        Ground::Ice => 3,
        Ground::Village => 4,
    }
}

/// A point every so many metres along a line, each with the direction of the line there as a vector of one metre.
fn steps(line: &[Point], apart: f32) -> impl Iterator<Item = (Point, [f32; 2])> {
    // How far the next step is from the start of the leg.
    let mut next = 0.0;
    line.windows(2).flat_map(move |leg| {
        let long = leg[0].distance(leg[1]);
        let way = [
            (leg[1].east - leg[0].east) / long,
            (leg[1].north - leg[0].north) / long,
        ];
        let first = next;
        let count = ((long - first) / apart).ceil().max(0.0);
        next = first + count * apart - long;
        let (from, to) = (leg[0], leg[1]);
        (0..count as usize).map(move |step| {
            let part = (first + step as f32 * apart) / long;
            (from.towards(to, part), way)
        })
    })
}

/// Every other piece of a line, each this long, in straight parts where the line bends.
fn dashes(line: &[Point], long: f32) -> impl Iterator<Item = (Point, Point)> {
    let mut far = 0.0;
    line.windows(2).flat_map(move |leg| {
        let (from, to) = (leg[0], leg[1]);
        let start = far;
        far += from.distance(to);
        let end = far;
        let numbers = (start / (2.0 * long)) as usize..=(end / (2.0 * long)) as usize;
        numbers.filter_map(move |number| {
            let dash = 2.0 * long * number as f32;
            let (first, last) = (dash.max(start), (dash + long).min(end));
            let at = |far: f32| from.towards(to, (far - start) / (end - start));
            (first < last).then(|| (at(first), at(last)))
        })
    })
}

/// Short lines to the right of a trench, which is where its enemies are.
fn teeth(trench: &[Point], apart: f32, long: f32) -> impl Iterator<Item = (Point, Point)> {
    steps(trench, apart).map(move |(at, way)| {
        let end = Point {
            east: at.east + way[1] * long,
            north: at.north - way[0] * long,
        };
        (at, end)
    })
}

struct Drawing {
    sheet: Sheet,
    picture: Vec<u8>,
}

impl Drawing {
    fn draws_all(&mut self, lines: &[Vec<Point>], wide: f32, ink: Paint) {
        for leg in lines.iter().flat_map(|line| line.windows(2)) {
            self.draws(leg[0], leg[1], wide, ink);
        }
    }

    /// A straight line this many pixels wide, with smooth edges.
    fn draws(&mut self, from: Point, to: Point, wide: f32, ink: Paint) {
        let (from, to) = (self.sheet.pixel(from), self.sheet.pixel(to));
        let reach = wide / 2.0 + 0.5;
        // The pixels around it, as far as they are on the sheet.
        let across = |axis: usize, end: usize| {
            let low = (from[axis].min(to[axis]) - reach).floor().max(0.0);
            let high = (from[axis].max(to[axis]) + reach).ceil().min(end as f32);
            low as usize..high.max(0.0) as usize
        };
        let (columns, rows) = (across(0, self.sheet.width), across(1, self.sheet.height));
        let way = [to[0] - from[0], to[1] - from[1]];
        let length = (way[0] * way[0] + way[1] * way[1]).max(1e-6);
        for row in rows {
            for column in columns.clone() {
                let there = [column as f32 + 0.5 - from[0], row as f32 + 0.5 - from[1]];
                let part = ((there[0] * way[0] + there[1] * way[1]) / length).clamp(0.0, 1.0);
                let away = (there[0] - part * way[0]).hypot(there[1] - part * way[1]);
                let covers = (reach - away).clamp(0.0, wide.min(1.0));
                if covers > 0.0 {
                    self.paints(row * self.sheet.width + column, ink, covers);
                }
            }
        }
    }

    fn paints(&mut self, pixel: usize, ink: Paint, covers: f32) {
        let bytes = &mut self.picture[pixel * 3..][..3];
        for (byte, part) in bytes.iter_mut().zip(ink) {
            let was = f32::from(*byte);
            *byte = (was + (part * 255.0 - was) * covers).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const SIDE: usize = 60;

    fn lines() -> impl Strategy<Value = Vec<Point>> {
        // No leg is so short that it has no direction.
        let leg = (-3i32..=3, 1i32..50, 1i32..50);
        prop::collection::vec(leg, 1..8).prop_map(|legs| {
            let mut line = vec![Point {
                east: 0.0,
                north: 0.0,
            }];
            for (turn, east, north) in legs {
                let last = line[line.len() - 1];
                line.push(Point {
                    east: last.east + east as f32,
                    north: last.north + (north * turn) as f32,
                });
            }
            line
        })
    }

    fn length(line: &[Point]) -> f32 {
        line.windows(2).map(|leg| leg[0].distance(leg[1])).sum()
    }

    proptest! {
        /// Around every bend too.
        #[test]
        fn the_signs_along_a_line_are_as_far_apart_as_they_should_be(line in lines(), apart in 2i32..60) {
            let apart = apart as f32;
            let places: Vec<f32> = steps(&line, apart)
                .map(|(at, _)| crate::terrain::along(&line, at))
                .map(|(far, away)| { assert!(away < 0.1); far })
                .collect();
            for (number, far) in places.iter().enumerate() {
                prop_assert!((far - number as f32 * apart).abs() < 0.2, "{number} at {far}");
            }
            let whole = length(&line);
            prop_assert!((places.len() as f32 * apart - whole) > -0.2 && places[places.len() - 1] < whole + 0.2);
        }

        /// A railway is black and white in equal parts, and the white never leaves it at a bend.
        #[test]
        fn dashes_stay_on_their_line(line in lines(), long in 1i32..60) {
            let long = long as f32;
            let mut white = 0.0;
            for (from, to) in dashes(&line, long) {
                let middle = from.towards(to, 0.5);
                let (far, away) = crate::terrain::along(&line, middle);
                prop_assert!(away < 0.1, "{away} m beside the line");
                prop_assert!(far % (2.0 * long) < long + 0.2, "{far} is between two dashes");
                prop_assert!(from != to);
                white += from.distance(to);
            }
            let whole = length(&line);
            let pairs = (whole / (2.0 * long)).floor();
            let should_be = pairs * long + (whole - pairs * 2.0 * long).min(long);
            prop_assert!((white - should_be).abs() < 0.2, "{white} m instead of {should_be}");
        }

        /// The Soviets come from the right of a trench that is written down from its western end.
        #[test]
        fn the_teeth_of_a_trench_point_at_its_enemies(line in lines(), long in 1i32..20) {
            let long = long as f32;
            for (foot, tip) in teeth(&line, 5.0, long) {
                let (_, way) = steps(&line, 5.0).find(|(at, _)| *at == foot).expect("a tooth stands on a step");
                let out = [tip.east - foot.east, tip.north - foot.north];
                prop_assert!((out[0].hypot(out[1]) - long).abs() < 0.01);
                // To the right is a negative cross product.
                prop_assert!(way[0] * out[1] - way[1] * out[0] < 0.0);
            }
        }

        /// Also when it is thinner than a pixel, and wherever it runs.
        #[test]
        fn a_line_is_as_wide_and_as_long_as_it_should_be(
            degrees in 0i32..360, long in 20i32..50, wide in 4i32..40, metres in 1i32..100,
        ) {
            let (metres, long, wide) = (metres as f32, long as f32, wide as f32 / 10.0);
            let from = Point { east: 70_000.0, north: 40_000.0 };
            let sheet = Sheet { from, metres, width: SIDE, height: SIDE };
            let bearing = (degrees as f32).to_radians();
            let end = |along: f32| Point {
                east: from.east + (30.0 + bearing.sin() * along) * metres,
                north: from.north + (30.0 + bearing.cos() * along) * metres,
            };
            let mut drawing = Drawing { sheet, picture: vec![0; SIDE * SIDE * 3] };
            drawing.draws(end(-long / 2.0), end(long / 2.0), wide, [1.0, 1.0, 1.0]);
            let painted: f32 = drawing.picture.iter().map(|byte| f32::from(*byte) / 255.0 / 3.0).sum();
            // A diagonal can run between the middles of the pixels, which costs or adds a third of a pixel.
            let unsure = long * wide.min(1.0) / 3.0;
            // Its ends are round.
            let (least, most) = (long * wide - unsure, (long + wide + 1.0) * wide + unsure);
            prop_assert!((least..=most).contains(&painted), "{least} {painted} {most}");
        }
    }
}
