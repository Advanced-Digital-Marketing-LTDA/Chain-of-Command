//! Hands the simulation to Godot. It holds no rules of its own.

use godot::prelude::*;
use simulation::{Kind, Session, Speed};

struct ChainOfCommand;

#[gdextension]
unsafe impl ExtensionLibrary for ChainOfCommand {}

/// The War being played, as GDScript sees it.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct WarSession {
    session: Session,
}

#[godot_api]
impl WarSession {
    #[func]
    fn start(seed: i64) -> Gd<Self> {
        Gd::from_object(Self {
            session: Session::new(seed.cast_unsigned()),
        })
    }

    /// Plays this much real time. Returns true if something now needs the player.
    #[func]
    fn advance(&mut self, real_seconds: f64) -> bool {
        self.session.advance(real_seconds).is_some()
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    #[func]
    fn unix_time(&self) -> i64 {
        self.session.war().unix_time()
    }

    #[func]
    fn is_paused(&self) -> bool {
        self.session.clock.paused()
    }

    #[func]
    fn set_paused(&mut self, paused: bool) {
        self.session.clock.set_paused(paused);
    }

    /// Seconds in the War for each real second, for every speed from slowest to fastest.
    #[func]
    fn speeds() -> PackedInt32Array {
        Speed::ALL
            .iter()
            .map(|speed| speed.multiplier().cast_signed())
            .collect()
    }

    #[func]
    fn speed(&self) -> i32 {
        self.session.clock.speed().multiplier().cast_signed()
    }

    /// Takes one of `speeds()`.
    #[func]
    fn set_speed(&mut self, multiplier: i32) {
        let speed = Speed::ALL
            .into_iter()
            .find(|speed| speed.multiplier().cast_signed() == multiplier)
            .unwrap_or_else(|| panic!("there is no {multiplier}x speed"));
        self.session.clock.set_speed(speed);
    }

    #[func]
    fn save(&self) -> GString {
        GString::from(&self.session.save())
    }

    /// Replaces this War with a saved one. Returns what went wrong, or nothing if it worked. After
    /// a problem, this War carries on untouched.
    #[func]
    fn load(&mut self, text: GString) -> GString {
        match Session::load(&text.to_string()) {
            Ok(session) => {
                self.session = session;
                GString::new()
            }
            Err(error) => GString::from(&error.to_string()),
        }
    }

    /// Length of each side of the Battlefield in metres.
    #[func]
    fn battlefield_side() -> f32 {
        simulation::Battlefield::SIDE
    }

    /// One transform per tree, for a mesh one metre tall that stands on the origin.
    #[func]
    fn tree_transforms(&self) -> Array<Transform3D> {
        let trees = self.session.war().battlefield().trees();
        trees
            .iter()
            .map(|tree| standing_at(tree.x, tree.z, tree.height))
            .collect()
    }

    #[func]
    fn finn_transforms(&self) -> Array<Transform3D> {
        self.transforms_of(Kind::Finn)
    }

    #[func]
    fn soviet_transforms(&self) -> Array<Transform3D> {
        self.transforms_of(Kind::Soviet)
    }

    #[func]
    fn tank_transforms(&self) -> Array<Transform3D> {
        self.transforms_of(Kind::Tank)
    }

    /// One transform per crater, for a mesh one metre in radius.
    #[func]
    fn crater_transforms(&self) -> Array<Transform3D> {
        let craters = self.session.war().craters();
        craters
            .iter()
            .map(|crater| standing_at(crater.x, crater.z, crater.radius))
            .collect()
    }
}

impl WarSession {
    /// One transform per man or tank of a kind, for a life-size mesh that faces -z.
    fn transforms_of(&self, wanted: Kind) -> Array<Transform3D> {
        self.session
            .places()
            .filter(|(kind, _)| *kind == wanted)
            .map(|(_, place)| {
                let facing = Basis::from_axis_angle(Vector3::UP, place.heading);
                Transform3D::new(facing, Vector3::new(place.x, 0.0, place.z))
            })
            .collect()
    }
}

fn standing_at(x: f32, z: f32, scale: f32) -> Transform3D {
    let size = Basis::from_scale(Vector3::splat(scale));
    Transform3D::new(size, Vector3::new(x, 0.0, z))
}
