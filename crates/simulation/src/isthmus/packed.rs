//! Woods, fields and heights, packed in square blocks that are unpacked when someone first comes near.

use std::sync::OnceLock;

use super::region::{BLOCK, Extent, REGIONS};
use crate::{Ground, Place, Point, relief};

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

/// The ground beyond the Isthmus is packed in squares this many times as wide.
const COARSER: i32 = 2;

/// A rectangle of ground that was packed in one go. A region can have several, side by side.
struct Packed {
    extent: Extent,
    covers: &'static [u8],
    overview: &'static [u8],
    heights: &'static [u8],
    is_coarse: bool,
}

macro_rules! packed {
    ($name:literal, $extent:expr) => {
        Packed {
            extent: $extent,
            covers: include_bytes!(concat!("../../isthmus/", $name, ".covers.bin")),
            overview: include_bytes!(concat!("../../isthmus/", $name, ".overview.bin")),
            heights: include_bytes!(concat!("../../isthmus/", $name, ".heights.bin")),
            is_coarse: true,
        }
    };
}

const fn extent(east: i32, north: i32, wide: i32, deep: i32) -> Extent {
    Extent {
        corner: Place { east, north },
        wide,
        deep,
    }
}

static PACKED: [Packed; 7] = [
    Packed {
        extent: extent(0, 0, 140_000, 92_000),
        covers: include_bytes!("../../isthmus/covers.bin"),
        overview: include_bytes!("../../isthmus/overview.bin"),
        heights: include_bytes!("../../isthmus/heights.bin"),
        is_coarse: false,
    },
    packed!("south", extent(-200_000, 0, 200_000, 104_000)),
    packed!("north-of-the-isthmus", extent(0, 92_000, 140_000, 12_000)),
    packed!("ladoga", REGIONS[1]),
    packed!("kainuu", REGIONS[2]),
    packed!("salla", REGIONS[3]),
    packed!("petsamo", REGIONS[4]),
];

/// The sheets that a region is made of.
fn sheets(region: Extent) -> impl Iterator<Item = &'static Packed> {
    let corner = move |sheet: &&Packed| region.has(sheet.extent.corner.into());
    PACKED.iter().filter(corner)
}

fn unpacked(bytes: &[u8]) -> Vec<u8> {
    miniz_oxide::inflate::decompress_to_vec(bytes).expect("the ground can be unpacked")
}

/// One block as it is in its file, and how it is unpacked there.
#[derive(Debug)]
struct Block<T> {
    packed: &'static [u8],
    unpack: Unpack<T>,
    values: OnceLock<Box<[T]>>,
}

/// Turns the bytes of a block into its values.
type Unpack<T> = fn(&[u8]) -> Box<[T]>;

/// Blocks of `side` by `side` values, `apart` metres from each other, from the south-west.
#[derive(Debug)]
struct Blocks<T> {
    blocks: Vec<Block<T>>,
    columns: i32,
    rows: i32,
    side: i32,
}

impl<T: Copy> Blocks<T> {
    /// From the files of each sheet, with how those are unpacked that are fine and those that are coarse.
    fn new(
        region: Extent,
        apart: i32,
        file: impl Fn(&'static Packed) -> &'static [u8],
        [fine, coarse]: [Unpack<T>; 2],
    ) -> Self {
        let (columns, rows) = (region.wide / BLOCK, region.deep / BLOCK);
        let blocks = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
        let blocks = blocks.map(|(column, row)| {
            let corner = Place {
                east: region.corner.east + column * BLOCK,
                north: region.corner.north + row * BLOCK,
            };
            let mut sheets = sheets(region);
            let sheet = sheets.find(|sheet| sheet.extent.has(corner.into()));
            let sheet = sheet.expect("the sheets cover all of it");
            let (column, row) = sheet.extent.square(corner.into(), BLOCK);
            let wide = sheet.extent.wide / BLOCK;
            let count = (wide * (sheet.extent.deep / BLOCK)) as usize;
            Block {
                packed: part_of(file(sheet), count, (row * wide + column) as usize),
                unpack: if sheet.is_coarse { coarse } else { fine },
                values: OnceLock::new(),
            }
        });
        Self {
            blocks: blocks.collect(),
            columns,
            rows,
            side: BLOCK / apart,
        }
    }

    /// The value in this column and row of the whole region, or the nearest one there is.
    fn get(&self, column: i32, row: i32) -> T {
        let side = self.side;
        let column = column.clamp(0, self.columns * side - 1);
        let row = row.clamp(0, self.rows * side - 1);
        let block = &self.blocks[(row / side * self.columns + column / side) as usize];
        let values = block
            .values
            .get_or_init(|| (block.unpack)(&unpacked(block.packed)));
        values[(row % side * side + column % side) as usize]
    }
}

/// The bytes of one block in a file with so many. Where each of them begins comes first.
fn part_of(packed: &[u8], count: usize, block: usize) -> &[u8] {
    let begins = |block: usize| {
        let bytes = packed[block * 4..][..4].try_into();
        let after_the_index = u32::from_le_bytes(bytes.expect("four bytes"));
        (count + 1) * 4 + after_the_index as usize
    };
    &packed[begins(block)..begins(block + 1)]
}

/// Each square as so many smaller ones.
fn finer(values: &[u8], wide: i32) -> Box<[u8]> {
    let wide = wide as usize;
    let many = COARSER as usize;
    let mut fine = Vec::with_capacity(values.len() * many * many);
    for row in values.chunks(wide) {
        let begins = fine.len();
        for value in row {
            fine.extend([*value; COARSER as usize]);
        }
        for _ in 1..many {
            fine.extend_from_within(begins..begins + row.len() * many);
        }
    }
    fine.into()
}

#[derive(Debug)]
pub struct Covers {
    region: Extent,
    blocks: Blocks<u8>,
    overview: Vec<u8>,
}

impl Covers {
    pub fn packed(region: Extent) -> Self {
        let coarse = |bytes: &[u8]| finer(bytes, BLOCK / PIXEL / COARSER);
        Self {
            region,
            blocks: Blocks::new(
                region,
                PIXEL,
                |it| it.covers,
                [|bytes| bytes.into(), coarse],
            ),
            overview: overview(region),
        }
    }

    /// What most of the four nearest squares are covered with, the closest counting the most. So the
    /// edges run smoothly.
    pub fn at(&self, at: Point) -> Ground {
        let corner = Point::from(self.region.corner);
        let square = |metres: f32, from: f32| (metres - from) / PIXEL as f32 - 0.5;
        let (x, y) = (square(at.east, corner.east), square(at.north, corner.north));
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

    /// How much of the small dips and mounds is left here.
    pub fn relief_left(&self, at: Point) -> f32 {
        let corner = Point::from(self.region.corner);
        let from_the_corner = (at.east - corner.east, at.north - corner.north);
        relief::left_between(from_the_corner, PIXEL as f32, |column, row| {
            relief::left_on(COVERS[usize::from(self.blocks.get(column, row))])
        })
    }

    /// What covers most of the wide square around here.
    pub fn mostly(&self, at: Point) -> Ground {
        let (column, row) = self.region.square(at, WIDE_PIXEL);
        let cover = self.overview[(row * (self.region.wide / WIDE_PIXEL) + column) as usize];
        COVERS[usize::from(cover)]
    }
}

/// The overviews of all sheets in a region as one.
fn overview(region: Extent) -> Vec<u8> {
    let wide = (region.wide / WIDE_PIXEL) as usize;
    let mut whole = vec![0; wide * (region.deep / WIDE_PIXEL) as usize];
    for sheet in sheets(region) {
        let its_wide = sheet.extent.wide / WIDE_PIXEL;
        let its_own = unpacked(sheet.overview);
        let its_own = if sheet.is_coarse {
            finer(&its_own, its_wide / COARSER)
        } else {
            its_own.into()
        };
        let (column, row) = region.square(sheet.extent.corner.into(), WIDE_PIXEL);
        let (column, row) = (column as usize, row as usize);
        for (up, its_row) in its_own.chunks(its_wide as usize).enumerate() {
            whole[(row + up) * wide + column..][..its_row.len()].copy_from_slice(its_row);
        }
    }
    whole
}

#[derive(Debug)]
pub struct Heights {
    region: Extent,
    /// In decimetres.
    blocks: Blocks<i16>,
}

impl Heights {
    pub fn packed(region: Extent) -> Self {
        const SIDE: usize = (BLOCK / NODE) as usize;
        let fine = |bytes: &[u8]| unpack_heights(bytes, SIDE);
        Self {
            region,
            blocks: Blocks::new(region, NODE, |it| it.heights, [fine, unpack_coarse_heights]),
        }
    }

    /// A smooth surface through the heights around here, in metres above the sea.
    pub fn at(&self, at: Point) -> f32 {
        let at = self.region.inside(at);
        let corner = Point::from(self.region.corner);
        let node = |metres: f32, from: f32| (metres - from) / NODE as f32;
        let (x, y) = (node(at.east, corner.east), node(at.north, corner.north));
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

/// Heights that are twice as far apart, with those at the far edges of the block, and the ones between them.
fn unpack_coarse_heights(bytes: &[u8]) -> Box<[i16]> {
    const SIDE: usize = (BLOCK / NODE) as usize;
    const MANY: usize = COARSER as usize;
    const WIDE: usize = SIDE / MANY + 1;
    let coarse = unpack_heights(bytes, WIDE);
    let fine = (0..SIDE * SIDE).map(|index| {
        let (east, north) = (index % SIDE, index / SIDE);
        let sum: i32 = (0..MANY * MANY)
            .map(|part| {
                let (column, row) = ((east + part % MANY) / MANY, (north + part / MANY) / MANY);
                i32::from(coarse[row * WIDE + column])
            })
            .sum();
        sum.div_euclid((MANY * MANY) as i32) as i16
    });
    fine.collect()
}

/// Each height is packed as how much it differs from what those to the west and to the south lead one to
/// expect, all low bytes before all high bytes.
fn unpack_heights(bytes: &[u8], side: usize) -> Box<[i16]> {
    let (low, high) = bytes.split_at(side * side);
    let mut heights = vec![0i16; side * side];
    for index in 0..heights.len() {
        let folded = u16::from_le_bytes([low[index], high[index]]);
        let differs = (folded >> 1).cast_signed() ^ -(folded & 1).cast_signed();
        let (east, north) = (index % side, index / side);
        let left = if east > 0 { heights[index - 1] } else { 0 };
        let below = if north > 0 { heights[index - side] } else { 0 };
        let both = if east > 0 && north > 0 {
            heights[index - side - 1]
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
    use std::sync::OnceLock;

    use proptest::prelude::*;

    use super::*;
    use crate::isthmus::tests::anywhere;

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
            prop_assert_eq!(&*unpack_heights(&packs_heights(&heights), SIDE), &heights[..]);
        }

        /// Halfway between two squares one ground gives way to the other.
        #[test]
        fn every_square_has_its_own_cover_up_to_its_edge(
            number in 0..REGIONS.len(), (column, row) in (0..1_000_000i32, 0..1_000_000i32),
            aside in -4i32..=4, to_the_east in any::<bool>(),
        ) {
            static COVERS_PACKED: [OnceLock<Covers>; REGIONS.len()] = [const { OnceLock::new() }; REGIONS.len()];
            let covers = COVERS_PACKED[number].get_or_init(|| Covers::packed(REGIONS[number]));
            let region = REGIONS[number];
            let (column, row) = (column % (region.wide / PIXEL), row % (region.deep / PIXEL));
            let its_own = COVERS[usize::from(covers.blocks.get(column, row))];
            let middle = |from: i32, square: i32| (from + square * PIXEL + PIXEL / 2) as f32;
            let (east, north) = if to_the_east { (aside, 0) } else { (0, aside) };
            let at = Point {
                east: middle(region.corner.east, column) + east as f32,
                north: middle(region.corner.north, row) + north as f32,
            };
            prop_assert_eq!(covers.at(at), its_own);
        }

        #[test]
        fn the_ground_lies_between_the_heights_around_it(
            at in anywhere(),
        ) {
            static HEIGHTS_PACKED: [OnceLock<Heights>; REGIONS.len()] = [const { OnceLock::new() }; REGIONS.len()];
            let number = Extent::of(at);
            let heights = HEIGHTS_PACKED[number].get_or_init(|| Heights::packed(REGIONS[number]));
            let Place { east, north } = at.into();
            let (east, north) = (east - REGIONS[number].corner.east, north - REGIONS[number].corner.north);
            let nearest = |metres: i32| (metres + NODE / 2) / NODE;
            let around = (0..9).map(|index| {
                let node = heights.blocks.get(nearest(east) + index % 3 - 1, nearest(north) + index / 3 - 1);
                f32::from(node) / 10.0
            });
            let around: Vec<f32> = around.collect();
            let low = around.iter().copied().fold(f32::INFINITY, f32::min);
            let high = around.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let height = heights.at(at);
            prop_assert!((low - 0.01..=high + 0.01).contains(&height), "{low} {height} {high}");
        }
    }
}
