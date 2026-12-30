//! Roads, trenches and houses, kept by where they are, so that only those around a point are looked at.

use crate::terrain::{along, is_near};
use crate::{Isthmus, Place, Point};

use super::is_in_square;

/// Side of the cells in metres.
const CELL: i32 = 200;
const COLUMNS: i32 = Isthmus::WIDTH / CELL;
const ROWS: i32 = Isthmus::DEPTH / CELL;
/// A cell knows the legs of lines up to this far outside of it.
const KNOWS_WITHIN: f32 = 60.0;

/// The numbers of what is in each cell.
#[derive(Debug)]
struct Cells {
    /// Where those of each cell begin.
    starts: Vec<u32>,
    numbers: Vec<u32>,
}

impl Cells {
    /// From pairs of a cell and a number.
    fn new(mut pairs: Vec<(u32, u32)>) -> Self {
        pairs.sort_unstable();
        let cells = (COLUMNS * ROWS) as u32;
        let starts = (0..=cells).map(|cell| pairs.partition_point(|pair| pair.0 < cell) as u32);
        Self {
            starts: starts.collect(),
            numbers: pairs.iter().map(|pair| pair.1).collect(),
        }
    }

    fn of(&self, cell: u32) -> impl Iterator<Item = usize> {
        let cell = cell as usize;
        let numbers = self.starts[cell] as usize..self.starts[cell + 1] as usize;
        self.numbers[numbers].iter().map(|number| *number as usize)
    }
}

fn column(east: f32) -> i32 {
    (east as i32).div_euclid(CELL).clamp(0, COLUMNS - 1)
}

fn row(north: f32) -> i32 {
    (north as i32).div_euclid(CELL).clamp(0, ROWS - 1)
}

fn cell_at(at: Point) -> u32 {
    (row(at.north) * COLUMNS + column(at.east)) as u32
}

#[derive(Debug)]
pub struct Lines {
    all: Vec<Vec<Point>>,
    legs: Vec<[Point; 2]>,
    cells: Cells,
}

impl Lines {
    pub fn new(all: Vec<Vec<Point>>) -> Self {
        let legs = all.iter().flat_map(|line| line.windows(2));
        let legs: Vec<[Point; 2]> = legs.map(|leg| [leg[0], leg[1]]).collect();
        // From the middle of a cell to its corner, and then as far as it knows.
        let reach = CELL as f32 * std::f32::consts::FRAC_1_SQRT_2 + KNOWS_WITHIN;
        let mut pairs = Vec::new();
        for (number, [from, to]) in legs.iter().enumerate() {
            let columns = column(from.east.min(to.east) - KNOWS_WITHIN)
                ..=column(from.east.max(to.east) + KNOWS_WITHIN);
            for column in columns {
                let rows = row(from.north.min(to.north) - KNOWS_WITHIN)
                    ..=row(from.north.max(to.north) + KNOWS_WITHIN);
                for row in rows {
                    let middle = Point {
                        east: (column as f32 + 0.5) * CELL as f32,
                        north: (row as f32 + 0.5) * CELL as f32,
                    };
                    if is_near(&[*from, *to], middle, reach) {
                        pairs.push(((row * COLUMNS + column) as u32, number as u32));
                    }
                }
            }
        }
        Self {
            all,
            legs,
            cells: Cells::new(pairs),
        }
    }

    pub fn all(&self) -> &[Vec<Point>] {
        &self.all
    }

    /// Every leg of a line that could be within 60 metres of here.
    pub fn legs_around(&self, at: Point) -> impl Iterator<Item = [Point; 2]> {
        self.cells.of(cell_at(at)).map(|leg| self.legs[leg])
    }

    /// Whether a line is this close, up to 60 metres.
    pub fn is_near(&self, at: Point, within: f32) -> bool {
        self.legs_around(at).any(|leg| is_near(&leg, at, within))
    }

    /// The nearest point of a line, if one could be within 60 metres.
    pub fn nearest(&self, at: Point) -> Option<Point> {
        let on_them = self.legs_around(at).map(|leg| {
            let (metres, away) = along(&leg, at);
            let part = metres / leg[0].distance(leg[1]);
            (away, leg[0].towards(leg[1], part))
        });
        on_them
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, point)| point)
    }
}

#[derive(Debug)]
pub struct Places {
    all: Vec<Point>,
    cells: Cells,
}

impl Places {
    pub fn new(all: Vec<Point>) -> Self {
        let pairs = all.iter().enumerate();
        let pairs = pairs.map(|(number, at)| (cell_at(*at), number as u32));
        Self {
            cells: Cells::new(pairs.collect()),
            all,
        }
    }

    pub fn in_square(&self, corner: Place, side: i32) -> impl Iterator<Item = Point> {
        let columns = column(corner.east as f32)..=column((corner.east + side) as f32);
        let rows = row(corner.north as f32)..=row((corner.north + side) as f32);
        let cells = rows.flat_map(move |row| {
            let columns = columns.clone();
            columns.map(move |column| (row * COLUMNS + column) as u32)
        });
        cells
            .flat_map(|cell| self.cells.of(cell))
            .map(|number| self.all[number])
            .filter(move |at| is_in_square(*at, corner, side))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// A corner of the map or the middle of it, where cells have all their neighbours or lack some.
    fn regions() -> impl Strategy<Value = Point> {
        let far = Isthmus::inside(Point {
            east: f32::MAX,
            north: f32::MAX,
        });
        prop_oneof![
            Just(Point {
                east: 0.0,
                north: 0.0
            }),
            Just(Point {
                east: 70_000.0,
                north: 46_000.0
            }),
            Just(Point {
                east: far.east - 1_000.0,
                north: far.north - 1_000.0
            }),
        ]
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
            region in regions(), line in points(2..6), other in points(2..4), at in points(1..20),
            within in 1i32..=60,
        ) {
            // A line doesn't stay in one place.
            let apart = |line: &[Point]| line.windows(2).all(|leg| leg[0] != leg[1]);
            prop_assume!(apart(&line) && apart(&other));
            let all = vec![moved(&line, region), moved(&other, region)];
            let lines = Lines::new(all.clone());
            for at in moved(&at, region) {
                let away = |line: &Vec<Point>| along(line, at).1;
                let nearest = all.iter().map(away).fold(f32::INFINITY, f32::min);
                prop_assert_eq!(lines.is_near(at, within as f32), nearest <= within as f32);
                if nearest <= 60.0 {
                    let found = lines.nearest(at).expect("there is one").distance(at);
                    prop_assert!((found - nearest).abs() < 0.1, "{} {}", found, nearest);
                }
            }
        }

        #[test]
        fn a_square_has_exactly_the_places_in_it(
            region in regions(), all in points(0..60), east in 0i32..900, north in 0i32..900,
            side in 1i32..600,
        ) {
            let all = moved(&all, region);
            let corner = Place { east: region.east as i32 + east, north: region.north as i32 + north };
            let key = |at: &Point| (at.east as i32, at.north as i32);
            let is_in = |at: &&Point| {
                (corner.east..corner.east + side).contains(&(at.east as i32))
                    && (corner.north..corner.north + side).contains(&(at.north as i32))
            };
            let mut expected: Vec<_> = all.iter().filter(is_in).map(key).collect();
            let places = Places::new(all.clone());
            let mut found: Vec<_> = places.in_square(corner, side).map(|at| key(&at)).collect();
            expected.sort_unstable();
            found.sort_unstable();
            prop_assert_eq!(found, expected);
        }
    }
}
