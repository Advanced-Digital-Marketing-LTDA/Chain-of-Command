//! The ground of the whole sector as it is drawn: in metres, with north towards +z and east towards -x.

use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

use godot::prelude::*;
use simulation::{
    Extent, Ground, Isthmus, Land, LyingKind, Place, Point, Site, Spot, Terrain, Works,
};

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

/// The number of the region whose ground is drawn, or this for Summa.
static REGION: AtomicUsize = AtomicUsize::new(SUMMA);
const SUMMA: usize = usize::MAX;
/// The place that everything is measured from. Far from it, the numbers of the engine are too coarse.
static FROM_EAST: AtomicI32 = AtomicI32::new(0);
static FROM_NORTH: AtomicI32 = AtomicI32::new(0);

fn region() -> Option<usize> {
    let region = REGION.load(Ordering::Relaxed);
    (region != SUMMA).then_some(region)
}

/// The place on the map that everything is measured from.
fn from() -> Place {
    Place {
        east: FROM_EAST.load(Ordering::Relaxed),
        north: FROM_NORTH.load(Ordering::Relaxed),
    }
}

/// The ground that is drawn.
pub fn ground() -> &'static Terrain {
    region().map_or_else(|| &Land::summa().setting().ground, Terrain::of_region)
}

pub fn rectangle(extent: Extent) -> Rect2 {
    Rect2::new(
        Vector2::new(extent.corner.east as f32, extent.corner.north as f32),
        Vector2::new(extent.wide as f32, extent.deep as f32),
    )
}

/// How high the ground is drawn here.
fn height(point: Point) -> f32 {
    if region().is_some() {
        Isthmus::get().drawn_height(point.east.into(), point.north.into())
    } else {
        ground().height(point)
    }
}

/// Where something drawn at this x and z is on the map.
pub fn point_under(x: f32, z: f32) -> Point {
    let from = Point::from(from());
    Point {
        east: from.east - x,
        north: from.north + z,
    }
}

/// Where a point on the map is drawn, this far above the ground.
pub fn drawn(point: Point, above: f32) -> Vector3 {
    let from = Point::from(from());
    Vector3::new(
        from.east - point.east,
        height(point) + above,
        point.north - from.north,
    )
}

/// Where a spot on a piece of ground is drawn, as x and z.
pub fn shown(site: &Site, spot: Spot) -> Vector2 {
    crate::vector(site.drawn_from(from(), spot))
}

/// The spot on a piece of ground that is drawn at this x and z.
pub fn spot_under(site: &Site, drawn: Vector2) -> Spot {
    site.under_from(from(), crate::spot(drawn))
}

/// Turns a mesh that faces -z to look along a bearing in radians to the right of north.
pub fn facing(bearing: f32) -> Basis {
    Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI - bearing)
}

/// Every house of Summa. Those of the whole Isthmus come with their pieces of ground.
fn all_houses() -> Vec<Point> {
    let extent = ground().extent();
    ground().houses(extent.corner, extent.wide.max(extent.deep))
}

/// The boulders, the stumps and the fallen trunks that are drawn here, each as the buffer of a MultiMesh. A boulder
/// reaches as far as a metre around its middle in its mesh, and a trunk a metre to either side.
pub(crate) fn lying_by_kind(
    all: impl Iterator<Item = (Vector3, LyingKind)>,
) -> Array<PackedFloat32Array> {
    let mut kinds = [Vec::new(), Vec::new(), Vec::new()];
    for (at, kind) in all {
        let by_chance = own_number(at.x, at.z) * std::f32::consts::TAU;
        let (which, turned, size) = match kind {
            LyingKind::Boulder(reach) => (0, by_chance, Vector3::splat(reach)),
            LyingKind::Stump => (1, by_chance, Vector3::ONE),
            LyingKind::Trunk(half, bearing) => (2, bearing, Vector3::new(1.0, 1.0, half)),
        };
        let basis = Basis::from_axis_angle(Vector3::UP, -turned) * Basis::from_scale(size);
        kinds[which].push(Transform3D::new(basis, at));
    }
    kinds
        .into_iter()
        .map(|places| buffer(places.into_iter()))
        .collect()
}

#[godot_api(secondary)]
impl WarSession {
    /// From now on, the ground of this War is the one that is drawn.
    #[func]
    fn is_drawn(&self) {
        let drawn = self.session.sector().land().setting().ground.region();
        REGION.store(drawn.unwrap_or(SUMMA), Ordering::Relaxed);
        Self::measure_from(Vector2i::ZERO);
    }

    /// Everything is drawn as far from zero as it is from this place on the map.
    #[func]
    fn measure_from(place: Vector2i) {
        FROM_EAST.store(place.x, Ordering::Relaxed);
        FROM_NORTH.store(place.y, Ordering::Relaxed);
    }

    /// The place on the map of something that is drawn at this x and z.
    #[func]
    fn place_under(at: Vector2) -> Vector2 {
        let point = point_under(at.x, at.y);
        Vector2::new(point.east, point.north)
    }

    /// Where a place on the map is drawn, as x and z.
    #[func]
    fn drawn_at(place: Vector2) -> Vector2 {
        let from = from();
        Vector2::new(from.east as f32 - place.x, place.y - from.north as f32)
    }

    /// The rectangle that the map reaches over, in metres.
    #[func]
    fn map_bounds() -> Rect2 {
        rectangle(ground().extent())
    }

    /// How high the ground is where something is drawn, by its x and z.
    #[func]
    fn ground_height(at: Vector2) -> f32 {
        height(point_under(at.x, at.y))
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
        let height = |place: Place| height(place.into());
        along()
            .flat_map(|north| along().map(move |east| (north, east)))
            .map(|(north, east)| height(place(north, east)))
            .collect()
    }

    /// The same square as a picture with one pixel for each metre, three bytes each, from the north-west
    /// to the south-east. The colors are for woods, open ground, swamp, ice, villages, roads and rivers.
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
                picture.extend([mixed.r8(), mixed.g8(), mixed.b8()]);
            }
        }
        picture.into()
    }

    /// The pines or the spruces in a square on the map, for a mesh one metre tall that stands on the
    /// origin. They are the buffer of a MultiMesh.
    #[func]
    fn trees(corner: Vector2i, side: i32, pines: bool) -> PackedFloat32Array {
        let trees = ground().trees(place(corner), side).into_iter();
        let wanted = trees.filter(|tree| tree.is_a_pine() == pines);
        buffer(wanted.map(|tree| standing_at(tree.x, tree.z, tree.height)))
    }

    /// The boulders, stumps and fallen trunks in the same square, as such buffers.
    #[func]
    fn lying(corner: Vector2i, side: i32) -> Array<PackedFloat32Array> {
        let lying = ground().lying(place(corner), side).into_iter();
        lying_by_kind(lying.map(|it| (drawn(it.at, 0.0), it.kind)))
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
        let houses = all_houses().into_iter();
        houses
            .map(|house| Transform3D::new(Basis::IDENTITY, drawn(house, 0.0)))
            .collect()
    }

    /// One transform for the ground of each platoon's part of the player's own trenches, from which its barbed
    /// wire is measured. The enemy is towards -z.
    #[func]
    fn strongpoints(&self) -> Array<Transform3D> {
        let transform = |(site, _): (&Site, &Works)| {
            let middle = shown(site, Spot::new(0.0, 0.0));
            let middle = Vector3::new(middle.x, 0.0, middle.y);
            Transform3D::new(Basis::from_axis_angle(Vector3::UP, site.turn()), middle)
        };
        self.session.front().strongpoints().map(transform).collect()
    }

    /// How long each of them is.
    #[func]
    fn strongpoint_widths(&self) -> PackedFloat32Array {
        let ground = &self.session.sector().land().setting().ground;
        let parts: Vec<_> = ground.strongpoints().collect();
        let width = |(site, _): (&Site, &Works)| {
            let here = site.point(Spot::new(0.0, 0.0));
            let away = |at: Point| at.distance(here);
            let nearest = parts
                .iter()
                .min_by(|a, b| away(a.at).total_cmp(&away(b.at)));
            nearest.expect("it is in a trench").width
        };
        self.session.front().strongpoints().map(width).collect()
    }

    /// Where the houses are on the map, in metres from its south-western corner.
    #[func]
    fn house_places() -> PackedVector2Array {
        let houses = all_houses().into_iter();
        houses.map(|at| Vector2::new(at.east, at.north)).collect()
    }
}
