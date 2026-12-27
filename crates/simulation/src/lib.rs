//! Every rule of the War. This crate never references Godot.

mod battle;
mod battlefield;
mod clock;
mod dispatches;
mod links;
mod random;
mod save;
mod session;
mod shelling;
mod temperament;
mod war;

pub use battle::{Battle, Ending, Fighter, Role, Shot, Spot};
pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use dispatches::{Answer, Claim, Detachment, Dispatches, Mistake, News, Order, Report, Task};
pub use links::{Carrier, Location, wire};
pub use random::SeededRandom;
pub use save::SaveError;
pub use session::Session;
pub use shelling::Crater;
pub use temperament::Temperament;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
