//! The land and the sea between the grounds of the war, which only the maps show. Nobody can go there.

use std::sync::LazyLock;

use super::region::Extent;
use crate::{Ground, Place, Point, Water};

/// What `art/finland/between.py` has packed.
pub const MAPPED: Extent = Extent {
    corner: Place {
        east: -420_000,
        north: -160_000,
    },
    wide: 860_000,
    deep: 1_400_000,
};
/// One cover for each square of so many metres.
const PIXEL: i32 = 250;

/// What covers the land here, or which water it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Land(Ground),
    Water(Water),
}

/// The covers by their number in the file.
const COVERS: [Cover; 6] = [
    Cover::Land(Ground::Woods),
    Cover::Land(Ground::Open),
    Cover::Land(Ground::Swamp),
    Cover::Water(Water::Lake),
    Cover::Water(Water::Sea),
    Cover::Water(Water::Ocean),
];

/// What is here, on any ground of the war or between them, unless no map reaches as far.
pub fn cover(at: Point) -> Option<Cover> {
    static COVER: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let packed = include_bytes!("../../isthmus/between.bin");
        miniz_oxide::inflate::decompress_to_vec(packed).expect("the land can be unpacked")
    });
    if !MAPPED.has(at) {
        return None;
    }
    let (column, row) = MAPPED.square(at, PIXEL);
    Some(COVERS[usize::from(COVER[(row * (MAPPED.wide / PIXEL) + column) as usize])])
}
