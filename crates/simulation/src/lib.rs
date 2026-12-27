//! Every rule of the War. This crate never references Godot.

mod battlefield;
mod random;

pub use battlefield::{Battlefield, Tree};
pub use random::SeededRandom;
