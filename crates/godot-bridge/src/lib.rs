//! Hands the simulation to Godot. It holds no rules of its own.

use godot::prelude::*;
use simulation::Battlefield;

struct ChainOfCommand;

#[gdextension]
unsafe impl ExtensionLibrary for ChainOfCommand {}

/// A Battlefield as GDScript sees it.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct BattlefieldView {
    battlefield: Battlefield,
}

#[godot_api]
impl BattlefieldView {
    #[func]
    fn generate(seed: i64) -> Gd<Self> {
        Gd::from_object(Self {
            battlefield: Battlefield::generate(seed.cast_unsigned()),
        })
    }

    /// Length of each side in metres.
    #[func]
    fn side(&self) -> f32 {
        Battlefield::SIDE
    }

    /// One transform per tree, for a mesh one metre tall that stands on the origin.
    #[func]
    fn tree_transforms(&self) -> Array<Transform3D> {
        self.battlefield
            .trees()
            .iter()
            .map(|tree| {
                let size = Basis::from_scale(Vector3::splat(tree.height));
                Transform3D::new(size, Vector3::new(tree.x, 0.0, tree.z))
            })
            .collect()
    }
}
