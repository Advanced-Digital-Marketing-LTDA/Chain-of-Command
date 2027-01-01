//! Roads, trenches and houses, kept by where they are, so that only those around a point are looked at.

use crate::terrain::is_near;
use crate::{Place, Point};

use super::is_in_square;
use super::region::Extent;

/// Side of the cells in metres.
const CELL: i32 = 200;
/// A cell knows the legs of lines up to this far outside of it.
const KNOWS_WITHIN: f32 = 60.0;

/// The numbers of what is in each cell.
#[derive(Debug)]
struct Cells {
    region: Extent,
    /// Where those of each cell begin.
    starts: Vec<u32>,
    numbers: Vec<u32>,
}

impl Cells {
    /// From pairs of a cell and a number.
    fn new(region: Extent, mut pairs: Vec<(u32, u32)>) -> Self {
        pairs.sort_unstable();
        let cells = (region.wide / CELL * (region.deep / CELL)) as u32;
        let mut starts = Vec::with_capacity(cells as usize + 1);
        let mut before = 0;
        for cell in 0..=cells {
            while pairs.get(before).is_some_and(|pair| pair.0 < cell) {
                before += 1;
            }
            starts.push(before as u32);
        }
        Self {
            region,
            starts,
            numbers: pairs.iter().map(|pair| pair.1).collect(),
        }
    }

    fn of(&self, cell: u32) -> impl Iterator<Item = usize> {
        let cell = cell as usize;
        let numbers = self.starts[cell] as usize..self.starts[cell + 1] as usize;
        self.numbers[numbers].iter().map(|number| *number as usize)
    }
}

fn cell_at(region: Extent, at: Point) -> u32 {
    let (column, row) = region.square(at, CELL);
    (row * (region.wide / CELL) + column) as u32
}

/// The cells of a rectangle by their columns and rows, or the nearest there are.
fn cells_between(region: Extent, from: Point, to: Point) -> impl Iterator<Item = (i32, i32)> {
    let (first, last) = (region.square(from, CELL), region.square(to, CELL));
    (first.1..=last.1).flat_map(move |row| (first.0..=last.0).map(move |column| (column, row)))
}

#[derive(Debug)]
pub struct Lines {
    all: Vec<Vec<Point>>,
    legs: Vec<[Point; 2]>,
    cells: Cells,
}

impl Lines {
    pub fn new(region: Extent, all: Vec<Vec<Point>>) -> Self {
        let legs = all.iter().flat_map(|line| line.windows(2));
        let legs: Vec<[Point; 2]> = legs.map(|leg| [leg[0], leg[1]]).collect();
        // From the middle of a cell to its corner, and then as far as it knows.
        let reach = CELL as f32 * std::f32::consts::FRAC_1_SQRT_2 + KNOWS_WITHIN;
        let mut pairs = Vec::new();
        for (number, [from, to]) in legs.iter().enumerate() {
            let low = Point {
                east: from.east.min(to.east) - KNOWS_WITHIN,
                north: from.north.min(to.north) - KNOWS_WITHIN,
            };
            let high = Point {
                east: from.east.max(to.east) + KNOWS_WITHIN,
                north: from.north.max(to.north) + KNOWS_WITHIN,
            };
            for (column, row) in cells_between(region, low, high) {
                let middle = Point {
                    east: region.corner.east as f32 + (column as f32 + 0.5) * CELL as f32,
                    north: region.corner.north as f32 + (row as f32 + 0.5) * CELL as f32,
                };
                if is_near(&[*from, *to], middle, reach) {
                    pairs.push((cell_at(region, middle), number as u32));
                }
            }
        }
        Self {
            all,
            legs,
            cells: Cells::new(region, pairs),
        }
    }

    pub fn all(&self) -> &[Vec<Point>] {
        &self.all
    }

    /// Every leg of a line that could be within 60 metres of here.
    pub fn legs_around(&self, at: Point) -> impl Iterator<Item = [Point; 2]> {
        let cell = cell_at(self.cells.region, at);
        self.cells.of(cell).map(|leg| self.legs[leg])
    }

    /// The corners of all lines within so many metres. Some are there more than once.
    pub fn corners_within(&self, at: Point, within: f32) -> impl Iterator<Item = Point> {
        let beside = |metres: f32| Point {
            east: at.east + metres,
            north: at.north + metres,
        };
        let region = self.cells.region;
        cells_between(region, beside(-within), beside(within))
            .flat_map(move |(column, row)| {
                self.cells.of((row * (region.wide / CELL) + column) as u32)
            })
            .flat_map(|leg| self.legs[leg])
            .filter(move |corner| corner.is_within(within, at))
    }

    /// Whether a line is this close, up to 60 metres.
    pub fn is_near(&self, at: Point, within: f32) -> bool {
        self.legs_around(at).any(|leg| is_near(&leg, at, within))
    }
}

#[derive(Debug)]
pub struct Places {
    all: Vec<Point>,
    cells: Cells,
}

impl Places {
    pub fn new(region: Extent, all: Vec<Point>) -> Self {
        let pairs = all.iter().enumerate();
        let pairs = pairs.map(|(number, at)| (cell_at(region, *at), number as u32));
        Self {
            cells: Cells::new(region, pairs.collect()),
            all,
        }
    }

    pub fn in_square(&self, corner: Place, side: i32) -> impl Iterator<Item = Point> {
        let far = Place {
            east: corner.east + side,
            north: corner.north + side,
        };
        let region = self.cells.region;
        cells_between(region, corner.into(), far.into())
            .flat_map(move |(column, row)| {
                self.cells.of((row * (region.wide / CELL) + column) as u32)
            })
            .map(|number| self.all[number])
            .filter(move |at| is_in_square(*at, corner, side))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::isthmus::tests::any_region;
    use crate::terrain::along;

    /// Somewhere on a ground, often at a corner of it, where cells lack some of their neighbours.
    fn somewhere() -> impl Strategy<Value = Point> {
        let part = || prop_oneof![Just(0), Just(1_000), 0i32..=1_000];
        (any_region(), part(), part()).prop_map(|(region, east, north)| {
            let along = |from: i32, far: i32, part: i32| from + (far - 1_000) / 1_000 * part;
            let east = along(region.corner.east, region.wide, east);
            Place {
                east,
                north: along(region.corner.north, region.deep, north),
            }
            .into()
        })
    }

    fn points(count: std::ops::Range<usize>) -> impl Strategy<Value = Vec<Point>> {
        let point = (0i32..1_000, 0i32..1_000);
        prop::collection::vec(point, count).prop_map(|points| {
            let point = |(east, north)| Place { east, north }.into();
            points.into_iter().map(point).collect()
        })
    }

    fn moved(points: &[Point], by: Point) -> Vec<Point> {
        let moved = |at: &Point| Point {
            east: at.east + by.east,
            north: at.north + by.north,
        };
        points.iter().map(moved).collect()
    }

    proptest! {
        #[test]
        fn the_cells_find_the_same_lines_as_a_look_at_all_of_them(
            corner_at in somewhere(), line in points(2..6), other in points(2..4), at in points(1..20),
            within in 1i32..=60,
        ) {
            // A line doesn't stay in one place.
            let apart = |line: &[Point]| line.windows(2).all(|leg| leg[0] != leg[1]);
            prop_assume!(apart(&line) && apart(&other));
            let all = vec![moved(&line, corner_at), moved(&other, corner_at)];
            let lines = Lines::new(Extent::around(corner_at), all.clone());
            for at in moved(&at, corner_at) {
                let away = |line: &Vec<Point>| along(line, at).1;
                let nearest = all.iter().map(away).fold(f32::INFINITY, f32::min);
                prop_assert_eq!(lines.is_near(at, within as f32), nearest <= within as f32);
            }
        }

        #[test]
        fn a_square_has_exactly_the_places_in_it(
            corner_at in somewhere(), all in points(0..60), east in 0i32..900, north in 0i32..900,
            side in 1i32..600,
        ) {
            let all = moved(&all, corner_at);
            let corner = Place { east: corner_at.east as i32 + east, north: corner_at.north as i32 + north };
            let key = |at: &Point| (at.east as i32, at.north as i32);
            let is_in = |at: &&Point| {
                (corner.east..corner.east + side).contains(&(at.east as i32))
                    && (corner.north..corner.north + side).contains(&(at.north as i32))
            };
            let mut expected: Vec<_> = all.iter().filter(is_in).map(key).collect();
            let places = Places::new(Extent::around(corner_at), all.clone());
            let mut found: Vec<_> = places.in_square(corner, side).map(|at| key(&at)).collect();
            expected.sort_unstable();
            found.sort_unstable();
            prop_assert_eq!(found, expected);
        }
    }
}
