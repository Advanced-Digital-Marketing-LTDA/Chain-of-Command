//! The fastest way over the Isthmus for someone on skis.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::terrain::{Mover, every_metres};
use crate::{Ground, Isthmus, Place, Point};

use super::SQUARE;

const COLUMNS: usize = (Isthmus::WIDTH / SQUARE) as usize;
const ROWS: usize = (Isthmus::DEPTH / SQUARE) as usize;

fn square_at(at: Point) -> usize {
    let Place { east, north } = Isthmus::inside(at).into();
    (north / SQUARE) as usize * COLUMNS + (east / SQUARE) as usize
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

impl Isthmus {
    /// What each square is mostly covered with, or a road if one goes through it.
    fn squares(&self) -> &[Ground] {
        self.squares.get_or_init(|| {
            let mostly = |square| self.mostly(middle_of(square));
            let mut squares: Vec<Ground> = (0..COLUMNS * ROWS).map(mostly).collect();
            for road in self.roads.all() {
                for at in every_metres(road, 25.0) {
                    squares[square_at(at)] = Ground::Road;
                }
            }
            squares
        })
    }

    /// The fastest way there, along the roads where there are any, ending exactly at `to`.
    pub fn way(&self, from: Point, to: Point) -> Vec<Point> {
        let squares = self.squares();
        let to = Self::inside(to);
        let (start, goal) = (square_at(from), square_at(to));
        let fastest = pace(Ground::Road);
        let end = middle_of(goal);
        let left = |square| middle_of(square).distance(end) / fastest;
        // Times are never negative, and so their bits are in the same order as they are.
        let first = |takes: f32, square: usize| Reverse((takes.to_bits(), square));
        let mut takes = vec![f32::INFINITY; squares.len()];
        let mut before = vec![start; squares.len()];
        let mut open = BinaryHeap::from([first(left(start), start)]);
        let mut is_done = vec![false; squares.len()];
        takes[start] = 0.0;
        while let Some(Reverse((_, square))) = open.pop() {
            if square == goal {
                break;
            }
            if std::mem::replace(&mut is_done[square], true) {
                continue;
            }
            for next in beside(square) {
                let far = middle_of(square).distance(middle_of(next)) / 2.0;
                let step = far / pace(squares[square]) + far / pace(squares[next]);
                if takes[square] + step < takes[next] {
                    takes[next] = takes[square] + step;
                    before[next] = square;
                    open.push(first(takes[next] + left(next), next));
                }
            }
        }
        let mut way = vec![to];
        let mut square = goal;
        while square != start {
            square = before[square];
            if square != start {
                way.push(self.on_the_road(square));
            }
        }
        way.reverse();
        way
    }

    /// The middle of a square, or the road through it.
    fn on_the_road(&self, square: usize) -> Point {
        let middle = middle_of(square);
        if self.squares()[square] != Ground::Road {
            return middle;
        }
        let nearest = self.roads.nearest(middle);
        nearest
            .filter(|at| square_at(*at) == square)
            .unwrap_or(middle)
    }
}

fn beside(square: usize) -> impl Iterator<Item = usize> {
    let (column, row) = (square % COLUMNS, square / COLUMNS);
    let columns = column.saturating_sub(1)..=(column + 1).min(COLUMNS - 1);
    let rows = row.saturating_sub(1)..=(row + 1).min(ROWS - 1);
    rows.flat_map(move |row| columns.clone().map(move |column| row * COLUMNS + column))
        .filter(move |next| *next != square)
}
