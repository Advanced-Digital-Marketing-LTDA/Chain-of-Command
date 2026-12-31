//! The fastest way over the Isthmus for someone on skis: along the roads, and over the ground between them.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::terrain::Mover;
use crate::{Ground, Isthmus, Place, Point, Surface};

/// Side of the squares that the ground between the roads is looked at in, in metres.
const SQUARE: i32 = 100;
/// How often the ground on a way is looked at, in metres.
const LOOKS_EVERY: f32 = 10.0;
const COLUMNS: usize = (Isthmus::WIDTH / SQUARE) as usize;
const ROWS: usize = (Isthmus::DEPTH / SQUARE) as usize;
const SQUARES: usize = COLUMNS * ROWS;

fn square_at(at: Point) -> usize {
    let Point { east, north } = Isthmus::inside(at);
    (north as i32 / SQUARE) as usize * COLUMNS + (east as i32 / SQUARE) as usize
}

fn middle_of(square: usize) -> Point {
    Point {
        east: ((square % COLUMNS) as f32 + 0.5) * SQUARE as f32,
        north: ((square / COLUMNS) as f32 + 0.5) * SQUARE as f32,
    }
}

/// Metres each second on skis.
pub(super) fn pace(ground: Ground) -> f32 {
    ground.pace(Mover::Skis).expect("skis go everywhere")
}

/// Where one can go from where. The squares come first, by their number, and then the points of the roads.
#[derive(Debug, Default)]
pub struct Ways {
    /// How fast one is in each square, off the roads.
    paces: Vec<f32>,
    roads: Vec<Point>,
    /// The next points on the road from each of its points.
    along: Vec<Vec<usize>>,
    /// The points in each square that has any.
    in_square: HashMap<usize, Vec<usize>>,
}

impl Ways {
    fn new(isthmus: &Isthmus) -> Self {
        let pace_in = |square| pace(isthmus.mostly(middle_of(square)));
        let mut ways = Self {
            paces: (0..SQUARES).map(pace_in).collect(),
            ..Self::default()
        };
        // Roads that meet have a point in common.
        let mut numbers = HashMap::new();
        let mut number = |ways: &mut Self, at: Point| {
            let its_own = Place::from(at);
            *numbers
                .entry((its_own.east, its_own.north))
                .or_insert_with(|| {
                    let number = SQUARES + ways.roads.len();
                    ways.roads.push(at);
                    ways.along.push(Vec::new());
                    ways.in_square
                        .entry(square_at(at))
                        .or_default()
                        .push(number);
                    number
                })
        };
        for road in isthmus.roads.all() {
            for leg in road.windows(2) {
                let count = (leg[0].distance(leg[1]) / SQUARE as f32).ceil().max(1.0);
                let mut before = number(&mut ways, leg[0]);
                for step in 1..=count as usize {
                    let next = number(&mut ways, leg[0].towards(leg[1], step as f32 / count));
                    ways.along[before - SQUARES].push(next);
                    ways.along[next - SQUARES].push(before);
                    before = next;
                }
            }
        }
        ways
    }

    fn at(&self, number: usize) -> Point {
        if number < SQUARES {
            middle_of(number)
        } else {
            self.roads[number - SQUARES]
        }
    }

    /// Everywhere one can go to from here at once, and how many seconds it takes.
    fn from(&self, here: usize) -> Vec<(usize, f32)> {
        let at = self.at(here);
        let away = |there: usize| at.distance(self.at(there));
        if here >= SQUARES {
            let square = square_at(at);
            let along = self.along[here - SQUARES].iter();
            let along = along.map(|next| (*next, away(*next) / pace(Ground::Road)));
            return along
                .chain([(square, away(square) / self.paces[square])])
                .collect();
        }
        let across = beside(here).map(|next| {
            let half = away(next) / 2.0;
            (next, half / self.paces[here] + half / self.paces[next])
        });
        let roads = self.in_square.get(&here).into_iter().flatten();
        let roads = roads.map(|road| (*road, away(*road) / self.paces[here]));
        across.chain(roads).collect()
    }
}

impl Isthmus {
    /// The fastest way there, along the roads where that is faster, ending exactly at `to`.
    pub fn way(&self, from: Point, to: Point) -> Vec<Point> {
        let from = Self::inside(from);
        let ways = self.ways.get_or_init(|| Ways::new(self));
        let to = Self::inside(to);
        let (start, goal) = (square_at(from), square_at(to));
        let end = middle_of(goal);
        let left = |here| ways.at(here).distance(end) / pace(Ground::Road);
        // Times are never negative, and so their bits are in the same order as they are.
        let first = |takes: f32, here: usize| Reverse((takes.to_bits(), here));
        let count = SQUARES + ways.roads.len();
        let mut takes = vec![f32::INFINITY; count];
        let mut before = vec![start; count];
        let mut open = BinaryHeap::from([first(left(start), start)]);
        let mut is_done = vec![false; count];
        takes[start] = 0.0;
        while let Some(Reverse((_, here))) = open.pop() {
            if here == goal {
                break;
            }
            if std::mem::replace(&mut is_done[here], true) {
                continue;
            }
            for (next, step) in ways.from(here) {
                if takes[here] + step < takes[next] {
                    takes[next] = takes[here] + step;
                    before[next] = here;
                    open.push(first(takes[next] + left(next), next));
                }
            }
        }
        // From the middle of one square to another, without those of the first and the last.
        let mut way = vec![to];
        let mut here = goal;
        while here != start {
            here = before[here];
            if here != start {
                way.push(ways.at(here));
            }
        }
        way.reverse();
        // The squares are coarse, so that going straight there can be faster after all.
        if self.takes(from, &[to]) < self.takes(from, &way) {
            return vec![to];
        }
        way
    }

    /// Metres each second on skis at this place.
    pub(super) fn pace_at(&self, at: Point) -> f32 {
        pace(match self.exactly(at) {
            Surface::Ground(ground) => ground,
            Surface::River => Ground::Ice,
            Surface::Railway => Ground::Road,
        })
    }

    /// How many seconds a way from here takes, if nothing stands in it.
    fn takes(&self, from: Point, way: &[Point]) -> f32 {
        let mut seconds = 0.0;
        let mut before = from;
        for next in way {
            let far = before.distance(*next);
            let count = (far / LOOKS_EVERY).ceil();
            for part in 0..count as usize {
                let at = before.towards(*next, (part as f32 + 0.5) / count);
                seconds += far / count / self.pace_at(at);
            }
            before = *next;
        }
        seconds
    }
}

fn beside(square: usize) -> impl Iterator<Item = usize> {
    let (column, row) = (square % COLUMNS, square / COLUMNS);
    let columns = column.saturating_sub(1)..=(column + 1).min(COLUMNS - 1);
    let rows = row.saturating_sub(1)..=(row + 1).min(ROWS - 1);
    rows.flat_map(move |row| columns.clone().map(move |column| row * COLUMNS + column))
        .filter(move |next| *next != square)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #![proptest_config(ProptestConfig { cases: 400, ..Default::default() })]

        /// So no way is faster than a road in a straight line, which the search counts on.
        #[test]
        fn every_step_can_be_taken_back_and_none_is_faster_than_a_road(
            on_a_road in any::<bool>(), which in any::<prop::sample::Index>(),
        ) {
            let isthmus = Isthmus::get();
            let ways = isthmus.ways.get_or_init(|| Ways::new(isthmus));
            let here = if on_a_road { SQUARES + which.index(ways.roads.len()) } else { which.index(SQUARES) };
            let steps = ways.from(here);
            // Every square has at least three others beside it, and every point of a road a next one.
            let fewest = if on_a_road { 2 } else { 3 };
            prop_assert!(steps.len() >= fewest);
            for (there, seconds) in steps {
                let away = ways.at(here).distance(ways.at(there));
                prop_assert!(away <= 1.5 * SQUARE as f32, "{away}");
                prop_assert!(seconds >= 0.999 * away / pace(Ground::Road));
                let is_back = |(next, takes): &(usize, f32)| *next == here && (takes - seconds).abs() < 0.01;
                prop_assert!(ways.from(there).iter().any(is_back));
            }
        }

        /// Mostly close by, where the squares of the search are too coarse to find the fastest way.
        #[test]
        fn no_way_is_slower_than_going_straight(
            east in 0..Isthmus::WIDTH, north in 0..Isthmus::DEPTH,
            to_the_east in -2_000..=2_000_i32, to_the_north in -2_000..=2_000_i32,
        ) {
            let isthmus = Isthmus::get();
            let from = Point { east: east as f32, north: north as f32 };
            let to = Isthmus::inside(Point {
                east: (east + to_the_east) as f32,
                north: (north + to_the_north) as f32,
            });
            let way = isthmus.way(from, to);
            let (on_the_way, straight) = (isthmus.takes(from, &way), isthmus.takes(from, &[to]));
            prop_assert!(on_the_way <= straight, "{on_the_way} {straight}");
        }
    }
}
