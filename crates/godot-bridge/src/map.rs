//! The drawn map, in metres from its south-western corner.

use godot::prelude::*;
use simulation::{Area, Claim, Ground, Place, Point, Sighting};

use crate::land::ground;
use crate::{WarSession, count};

#[godot_api(secondary)]
impl WarSession {
    /// Everything on the map that never changes. Whatever isn't in an area is woods.
    #[func]
    fn terrain() -> VarDictionary {
        let area = |area: &Area| {
            vdict! {
                "ground" => ground_name(area.ground),
                "corners" => &line(&area.corners),
            }
        };
        let hill = |(top, reach): &(Place, i32)| {
            vdict! { "top" => vector(*top), "reach" => *reach }
        };
        let name = |(name, at): &(String, Place)| {
            vdict! { "name" => name.as_str(), "at" => vector(*at) }
        };
        let corners = |piece: &[Point; 4]| {
            let corner = |at: &Point| Vector2::new(at.east, at.north);
            piece.iter().map(corner).collect::<PackedVector2Array>()
        };
        vdict! {
            "areas" => &ground().areas.iter().map(area).collect::<Array<_>>(),
            "roads" => &lines(&ground().roads),
            "rivers" => &lines(&ground().rivers),
            "trenches" => &lines(&ground().trenches),
            "hills" => &ground().hills.iter().map(hill).collect::<Array<_>>(),
            "cleared" => &ground().cleared().iter().map(corners).collect::<Array<_>>(),
            "names" => &ground().names.iter().map(name).collect::<Array<_>>(),
        }
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// The kind of ground at a place on the map, exactly as it is drawn.
    #[func]
    fn ground_at(at: Vector2) -> GString {
        ground_name(ground().exactly(Point {
            east: at.x,
            north: at.y,
        }))
        .into()
    }
}

pub fn vector(place: Place) -> Vector2i {
    Vector2i::new(place.east, place.north)
}

pub fn place(vector: Vector2i) -> Place {
    Place {
        east: vector.x,
        north: vector.y,
    }
}

impl WarSession {
    pub fn describe_enemies(&self, seen: Sighting) -> VarDictionary {
        vdict! {
            "at" => vector(seen.at),
            "men" => count(seen.men),
            "tanks" => count(seen.tanks),
            "seen_at" => self.time_at(seen.seen_at),
            "is_surrounded" => self.session.sector().is_surrounded_at(seen.at),
        }
    }

    /// The enemies that a Report is about, or nothing.
    pub fn enemies_in(&self, claim: Claim) -> VarDictionary {
        let seen = claim.sighting();
        seen.map(|seen| self.describe_enemies(seen))
            .unwrap_or_default()
    }
}

fn ground_name(ground: Ground) -> &'static str {
    match ground {
        Ground::Open => "open",
        Ground::Woods => "woods",
        Ground::Swamp => "swamp",
        Ground::Ice => "ice",
        Ground::Road => "road",
        Ground::Village => "village",
    }
}

fn lines(all: &[Vec<Place>]) -> Array<PackedVector2Array> {
    all.iter().map(|places| line(places)).collect()
}

fn line(places: &[Place]) -> PackedVector2Array {
    let point = |place: &Place| vector(*place).to_vector2();
    places.iter().map(point).collect()
}
