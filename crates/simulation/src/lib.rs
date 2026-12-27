//! Every rule of the War. This crate never references Godot.

mod battlefield;
mod clock;
mod march;
mod random;
mod save;
mod session;
mod shelling;
mod war;

pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use march::{Kind, Mover, Place};
pub use random::SeededRandom;
pub use save::SaveError;
pub use session::Session;
pub use shelling::Crater;
pub use war::{Alert, War};
