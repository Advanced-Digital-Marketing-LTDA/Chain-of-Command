//! Every rule of the War. This crate never references Godot.

mod battle;
mod battlefield;
mod clock;
mod dispatches;
mod ground;
mod links;
mod random;
mod relations;
mod save;
mod session;
mod shelling;
mod tank;
mod temperament;
mod unit_battle;
mod war;

pub use battle::{Battle, Ending, Fighter, Role, Shot, Spot};
pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use dispatches::{Answer, Claim, Detachment, Dispatches, Mistake, News, Order, Report, Task};
pub use ground::{Bunker, Cover, Works};
pub use links::{Carrier, Location, wire};
pub use random::SeededRandom;
pub use relations::{Harshness, Officer, Punishment, Relations, Verdict};
pub use save::SaveError;
pub use session::Session;
pub use shelling::Crater;
pub use tank::{Tank, TankState};
pub use temperament::Temperament;
pub use unit_battle::UnitBattle;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
