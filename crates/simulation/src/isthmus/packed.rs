//! Woods, fields and heights, packed in square blocks that are unpacked when someone first comes near.

use std::fmt;
use std::sync::OnceLock;

use crate::{Ground, Isthmus, Point};

/// Side of a block in metres, and how many there are.
const BLOCK: i32 = 2_000;
const COLUMNS: i32 = Isthmus::WIDTH / BLOCK;
const ROWS: i32 = Isthmus::DEPTH / BLOCK;

/// The covers by their number in the file.
const COVERS: [Ground; 5] = [
    Ground::Woods,
    Ground::Open,
    Ground::Swamp,
    Ground::Ice,
    Ground::Village,
];
/// One cover for each square of so many metres.
const PIXEL: i32 = 10;
/// The same in the overview.
pub(super) const WIDE_PIXEL: i32 = 50;
/// One height for each square of so many metres.
const NODE: i32 = 40;

/// Blocks of `side` by `side` values, `apart` metres from each other, from the south-west.
struct Blocks<T> {
    packed: &'static [u8],
    blocks: Vec<OnceLock<Box<[T]>>>,
    unpack: fn(&[u8]) -> Box<[T]>,
    apart: i32,
}

impl<T> fmt::Debug for Blocks<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Blocks of {} bytes", self.packed.len())
    }
}

impl<T: Copy> Blocks<T> {
    fn new(packed: &'static [u8], apart: i32, unpack: fn(&[u8]) -> Box<[T]>) -> Self {
        let blocks = (0..COLUMNS * ROWS).map(|_| OnceLock::new()).collect();
        Self {
            packed,
            blocks,
            unpack,
            apart,
        }
    }

    /// Where a block begins in the file. Its index comes first.
    fn begins(&self, block: usize) -> usize {
        let bytes = self.packed[block * 4..][..4].try_into();
        let after_the_index = u32::from_le_bytes(bytes.expect("four bytes"));
        (self.blocks.len() + 1) * 4 + after_the_index as usize
    }

    /// The value in this column and row of the whole Isthmus, or the nearest one there is.
    fn get(&self, column: i32, row: i32) -> T {
        let side = BLOCK / self.apart;
        let column = column.clamp(0, COLUMNS * side - 1);
        let row = row.clamp(0, ROWS * side - 1);
        let block = (row / side * COLUMNS + column / side) as usize;
        let values = self.blocks[block].get_or_init(|| {
            let packed = &self.packed[self.begins(block)..self.begins(block + 1)];
            let bytes = miniz_oxide::inflate::decompress_to_vec(packed);
            (self.unpack)(&bytes.expect("the ground can be unpacked"))
        });
        values[(row % side * side + column % side) as usize]
    }
}

#[derive(Debug)]
pub struct Covers {
    blocks: Blocks<u8>,
    overview: Vec<u8>,
}

impl Covers {
    pub fn packed() -> Self {
        let packed = include_bytes!("../../isthmus/covers.bin");
        let overview = include_bytes!("../../isthmus/overview.bin");
        Self {
            blocks: Blocks::new(packed, PIXEL, |bytes| bytes.into()),
            overview: miniz_oxide::inflate::decompress_to_vec(overview)
                .expect("the overview can be unpacked"),
        }
    }

    /// What most of the four nearest squares are covered with, the closest counting the most. So the
    /// edges run smoothly.
    pub fn at(&self, at: Point) -> Ground {
        let (x, y) = (at.east / PIXEL as f32 - 0.5, at.north / PIXEL as f32 - 0.5);
        let (left, below) = (x.floor(), y.floor());
        let (right, above) = (x - left, y - below);
        let (column, row) = (left as i32, below as i32);
        let mut votes = [0.0; COVERS.len()];
        for (column, row, weight) in [
            (column, row, (1.0 - right) * (1.0 - above)),
            (column + 1, row, right * (1.0 - above)),
            (column, row + 1, (1.0 - right) * above),
            (column + 1, row + 1, right * above),
        ] {
            votes[usize::from(self.blocks.get(column, row))] += weight;
        }
        let most = (0..votes.len()).max_by(|a, b| votes[*a].total_cmp(&votes[*b]));
        COVERS[most.expect("there are covers")]
    }

    /// What covers most of the wide square around here.
    pub fn mostly(&self, at: Point) -> Ground {
        let at = Isthmus::inside(at);
        let column = at.east as i32 / WIDE_PIXEL;
        let row = at.north as i32 / WIDE_PIXEL;
        let cover = self.overview[(row * (Isthmus::WIDTH / WIDE_PIXEL) + column) as usize];
        COVERS[usize::from(cover)]
    }
}

#[derive(Debug)]
pub struct Heights {
    /// In decimetres.
    blocks: Blocks<i16>,
}

impl Heights {
    pub fn packed() -> Self {
        let packed = include_bytes!("../../isthmus/heights.bin");
        Self {
            blocks: Blocks::new(packed, NODE, unpack_heights),
        }
    }

    /// A smooth surface through the heights around here, in metres above the sea.
    pub fn at(&self, at: Point) -> f32 {
        let at = Isthmus::inside(at);
        let (x, y) = (at.east / NODE as f32, at.north / NODE as f32);
        let (column, row) = (x.round(), y.round());
        // A quadratic B-spline.
        let weights = |past: f32| {
            [
                (0.5 - past).powi(2) / 2.0,
                0.75 - past * past,
                (0.5 + past).powi(2) / 2.0,
            ]
        };
        let (across, up) = (weights(x - column), weights(y - row));
        let height = |east: usize, north: usize| {
            let (east, north) = (east as i32 - 1, north as i32 - 1);
            f32::from(self.blocks.get(column as i32 + east, row as i32 + north))
        };
        let row =
            |north: usize| -> f32 { (0..3).map(|east| across[east] * height(east, north)).sum() };
        (0..3).map(|north| up[north] * row(north)).sum::<f32>() / 10.0
    }
}

/// Each height is packed as how much it differs from what those to the west and to the south lead one to
/// expect, all low bytes before all high bytes.
fn unpack_heights(bytes: &[u8]) -> Box<[i16]> {
    const SIDE: usize = (BLOCK / NODE) as usize;
    let (low, high) = bytes.split_at(SIDE * SIDE);
    let mut heights = vec![0i16; SIDE * SIDE];
    for index in 0..heights.len() {
        let folded = u16::from_le_bytes([low[index], high[index]]);
        let differs = (folded >> 1).cast_signed() ^ -(folded & 1).cast_signed();
        let (east, north) = (index % SIDE, index / SIDE);
        let left = if east > 0 { heights[index - 1] } else { 0 };
        let below = if north > 0 { heights[index - SIDE] } else { 0 };
        let both = if east > 0 && north > 0 {
            heights[index - SIDE - 1]
        } else {
            0
        };
        heights[index] = differs
            .wrapping_add(left)
            .wrapping_add(below)
            .wrapping_sub(both);
    }
    heights.into()
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;

    const SIDE: usize = (BLOCK / NODE) as usize;

    /// The same as `art/isthmus/pack.py` does.
    fn packs_heights(heights: &[i16]) -> Vec<u8> {
        let at = |east: Option<usize>, north: Option<usize>| match (east, north) {
            (Some(east), Some(north)) => i32::from(heights[north * SIDE + east]),
            _ => 0,
        };
        let folded = (0..heights.len()).map(|index| {
            let (east, north) = (Some(index % SIDE), Some(index / SIDE));
            let (west, south) = (east.unwrap().checked_sub(1), north.unwrap().checked_sub(1));
            let differs = at(east, north) - at(west, north) - at(east, south) + at(west, south);
            let folded = if differs < 0 {
                -2 * differs - 1
            } else {
                2 * differs
            };
            (folded as u16).to_le_bytes()
        });
        let folded: Vec<[u8; 2]> = folded.collect();
        let half = |byte: usize| folded.iter().map(move |both| both[byte]);
        half(0).chain(half(1)).collect()
    }

    proptest! {
        #[test]
        fn heights_come_out_as_they_were_packed(
            heights in prop::collection::vec(-300i16..=3_000, SIDE * SIDE),
        ) {
            prop_assert_eq!(&*unpack_heights(&packs_heights(&heights)), &heights[..]);
        }

        /// Halfway between two squares one ground gives way to the other.
        #[test]
        fn every_square_has_its_own_cover_up_to_its_edge(
            column in 0..Isthmus::WIDTH / PIXEL, row in 0..Isthmus::DEPTH / PIXEL,
            aside in -4i32..=4, to_the_east in any::<bool>(),
        ) {
            static COVERS_PACKED: LazyLock<Covers> = LazyLock::new(Covers::packed);
            let covers = &*COVERS_PACKED;
            let its_own = COVERS[usize::from(covers.blocks.get(column, row))];
            let middle = |square: i32| (square * PIXEL + PIXEL / 2) as f32;
            let (east, north) = if to_the_east { (aside, 0) } else { (0, aside) };
            let at = Point { east: middle(column) + east as f32, north: middle(row) + north as f32 };
            prop_assert_eq!(covers.at(at), its_own);
        }

        #[test]
        fn the_ground_lies_between_the_heights_around_it(
            east in 0..Isthmus::WIDTH, north in 0..Isthmus::DEPTH,
        ) {
            static HEIGHTS_PACKED: LazyLock<Heights> = LazyLock::new(Heights::packed);
            let heights = &*HEIGHTS_PACKED;
            let nearest = |metres: i32| (metres + NODE / 2) / NODE;
            let around = (0..9).map(|index| {
                let node = heights.blocks.get(nearest(east) + index % 3 - 1, nearest(north) + index / 3 - 1);
                f32::from(node) / 10.0
            });
            let around: Vec<f32> = around.collect();
            let low = around.iter().copied().fold(f32::INFINITY, f32::min);
            let high = around.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let height = heights.at(Point { east: east as f32, north: north as f32 });
            prop_assert!((low - 0.01..=high + 0.01).contains(&height), "{low} {height} {high}");
        }
    }
}
