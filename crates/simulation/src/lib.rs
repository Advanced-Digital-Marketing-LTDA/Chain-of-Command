//! Every rule of the War. This crate never references Godot.

mod battle;
mod battlefield;
mod clock;
mod dispatches;
mod random;
mod save;
mod session;
mod shelling;
mod war;

pub use battle::{Battle, Ending, Fighter, Role, Shot, Spot};
pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use dispatches::{Answer, Claim, Dispatches, News, Order, Report, Reserve, Task};
pub use random::SeededRandom;
pub use save::SaveError;
pub use session::Session;
pub use shelling::Crater;
pub use war::{Alert, Command, Post, War};
