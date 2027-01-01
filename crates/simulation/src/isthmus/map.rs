//! The map of the Isthmus as a picture, as close or as far as it is wanted.

use crate::country::Country;
use crate::{Ground, Isthmus, Point, Water};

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
    /// Beyond the edge of the map.
    pub nothing: Paint,
    pub road: Paint,
    pub river: Paint,
    pub railway: Paint,
    pub trench: Paint,
    pub border: Paint,
}

/// Roads get no wider on the map than this many pixels, and no thinner than a part of one.
const WIDEST: f32 = 3.0;
const ROAD: f32 = 12.0;
const THINNEST: f32 = 0.45;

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
                    bytes(inks.nothing, 1.0)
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
        for (number, extent) in REGIONS.into_iter().enumerate() {
            if !sheet.shows(extent) {
                continue;
            }
            let region = self.region_of(number);
            let border = [self.border(number)];
            for (lines, wide, ink) in [
                (region.rivers.all(), road, inks.river),
                (region.roads.all(), road, inks.road),
                (region.railways.all(), road * 1.4, inks.railway),
                (&border, 2.0, inks.border),
                (region.trenches.all(), 2.4, inks.trench),
            ] {
                for leg in lines.iter().flat_map(|line| line.windows(2)) {
                    drawing.draws(leg[0], leg[1], wide, ink);
                }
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
            self.height(Point {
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

struct Drawing {
    sheet: Sheet,
    picture: Vec<u8>,
}

impl Drawing {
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

    proptest! {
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
