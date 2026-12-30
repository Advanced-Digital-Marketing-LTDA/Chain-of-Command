//! The ground of the whole sector as it is drawn: in metres, with north towards +z and east towards -x.

use godot::prelude::*;
use simulation::{Ground, Land, Place, Point, Spot, Strongpoint, Terrain};

use crate::map::place;
use crate::{WarSession, buffer, own_number, standing_at};

/// The kinds of ground in the order of the colors for `ground_picture`. Rivers come after them.
const GROUNDS: [Ground; 6] = [
    Ground::Woods,
    Ground::Open,
    Ground::Swamp,
    Ground::Ice,
    Ground::Village,
    Ground::Road,
];

/// The ground that is drawn. Summa is the only Sector that can be played in so far.
pub fn ground() -> &'static Terrain {
    &Land::summa().setting().ground
}

/// Where something drawn at this x and z is on the map.
pub fn point_under(x: f32, z: f32) -> Point {
    Point { east: -x, north: z }
}

/// Where a point on the map is drawn, this far above the ground.
pub fn drawn(point: Point, above: f32) -> Vector3 {
    Vector3::new(-point.east, ground().height(point) + above, point.north)
}

/// Turns a mesh that faces -z to look along a bearing in radians to the right of north.
pub fn facing(bearing: f32) -> Basis {
    Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI - bearing)
}

/// How much steeper slopes look than they are.
const STEEPER: f32 = 3.0;

/// How light the ground is here for its slope, where 1 is flat ground.
fn slope_shade(east: i32, north: i32) -> f32 {
    let height = |east, north| ground().height(Place { east, north }.into());
    let here = height(east, north);
    let falls = (here - height(east - 1, north)) + (here - height(east, north + 1));
    (1.0 + STEEPER * falls).clamp(0.6, 1.1)
}

#[godot_api(secondary)]
impl WarSession {
    /// How far the map reaches east and north, in metres.
    #[func]
    fn map_size() -> Vector2i {
        Vector2i::new(Terrain::WIDTH, Terrain::DEPTH)
    }

    /// How high the ground is where something is drawn, by its x and z.
    #[func]
    fn ground_height(at: Vector2) -> f32 {
        ground().height(point_under(at.x, at.y))
    }

    /// The heights of a square on the map, by its south-western corner: so many from west to east,
    /// this many metres apart, and then the same further north.
    #[func]
    fn ground_heights(corner: Vector2i, apart: i32, count: i32) -> PackedFloat32Array {
        let along = || (0..count).map(move |index| index * apart);
        let place = |north: i32, east: i32| Place {
            east: corner.x + east,
            north: corner.y + north,
        };
        let height = |place: Place| ground().height(place.into());
        along()
            .flat_map(|north| along().map(move |east| (north, east)))
            .map(|(north, east)| height(place(north, east)))
            .collect()
    }

    /// The same square as a picture with one pixel for each metre, three bytes each, from the north-west
    /// to the south-east. The colors are for woods, open ground, swamp, ice, villages, roads and rivers,
    /// lighter on slopes that face the north-west and darker behind them, like hills on a map.
    #[func]
    fn ground_picture(corner: Vector2i, side: i32, colors: PackedColorArray) -> PackedByteArray {
        let color_at = |point: Point| {
            let kind_of_ground = ground().exactly(point);
            let kind = GROUNDS.iter().position(|it| *it == kind_of_ground);
            let kind = kind.expect("every kind of ground has a color");
            if kind_of_ground != Ground::Road && ground().is_in_a_river(point) {
                colors[GROUNDS.len()]
            } else {
                colors[kind]
            }
        };
        let mut picture = Vec::new();
        for north in (0..side).rev() {
            for east in 0..side {
                // The middle of what is at its four quarters, so that edges are smooth.
                let quarters = [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)];
                let mixed = quarters.into_iter().fold(Color::BLACK, |mixed, (x, z)| {
                    let point = Point {
                        east: (corner.x + east) as f32 + x,
                        north: (corner.y + north) as f32 + z,
                    };
                    mixed + color_at(point) * 0.25
                });
                let shaded = mixed * slope_shade(corner.x + east, corner.y + north);
                picture.extend([shaded.r8(), shaded.g8(), shaded.b8()]);
            }
        }
        picture.into()
    }

    /// The pines or the spruces in a square on the map, for a mesh one metre tall that stands on the
    /// origin. They are the buffer of a MultiMesh.
    #[func]
    fn trees(corner: Vector2i, side: i32, pines: bool) -> PackedFloat32Array {
        const ONE_PINE_IN: f32 = 0.3;
        let trees = ground().trees(place(corner), side).into_iter();
        let wanted = trees.filter(|tree| (own_number(tree.z, tree.x) < ONE_PINE_IN) == pines);
        buffer(wanted.map(|tree| standing_at(tree.x, tree.z, tree.height)))
    }

    /// The same trees on the map, in metres from its south-western corner.
    #[func]
    fn tree_places(corner: Vector2i, side: i32) -> PackedVector2Array {
        let trees = ground().trees(place(corner), side).into_iter();
        trees.map(|tree| Vector2::new(-tree.x, tree.z)).collect()
    }

    /// One transform per house of the villages.
    #[func]
    fn house_transforms() -> Array<Transform3D> {
        let houses = ground().houses().into_iter();
        houses
            .map(|house| Transform3D::new(Basis::IDENTITY, drawn(house, 0.0)))
            .collect()
    }

    /// One transform for the ground of each platoon's part of the trenches, from which its barbed wire is
    /// measured. The enemy is towards -z.
    #[func]
    fn strongpoints() -> Array<Transform3D> {
        let transform = |part: Strongpoint| {
            let middle = part.site(Land::summa()).drawn(Spot::new(0.0, 0.0));
            let middle = Vector3::new(middle.x, 0.0, middle.z);
            Transform3D::new(facing(part.faces), middle)
        };
        ground().strongpoints().map(transform).collect()
    }

    /// How long each of them is.
    #[func]
    fn strongpoint_widths() -> PackedFloat32Array {
        ground().strongpoints().map(|part| part.width).collect()
    }

    /// Where the houses are on the map, in metres from its south-western corner.
    #[func]
    fn house_places() -> PackedVector2Array {
        let houses = ground().houses().into_iter();
        houses.map(|at| Vector2::new(at.east, at.north)).collect()
    }
}
