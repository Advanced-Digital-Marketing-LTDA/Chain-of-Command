//! Every rule of the War. This crate never references Godot.

mod battle;
mod battlefield;
mod clock;
mod dispatches;
mod ground;
mod in_charge;
mod links;
mod platoon;
mod random;
mod relations;
mod save;
mod sector;
mod session;
mod shelling;
mod soviets;
mod tank;
mod temperament;
mod terrain;
mod unit;
mod unit_battle;
mod war;

pub use battle::{Battle, Ending, Fighter, Role, Shot, Spot};
pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use dispatches::{
    Answer, Claim, Detachment, Dispatches, Mistake, News, Order, Report, Sighting, Task,
};
pub use ground::{Bunker, Cover, Works};
pub use links::{Carrier, Location, wire};
pub use platoon::Platoon;
pub use random::SeededRandom;
pub use relations::{Harshness, Officer, Punishment, Relations, Verdict};
pub use save::SaveError;
pub use sector::{Guns, Mission, Sector, SectorCommand};
pub use session::Session;
pub use shelling::Crater;
pub use soviets::Group;
pub use tank::{Tank, TankState};
pub use temperament::Temperament;
pub use terrain::{Area, Ground, Place, Terrain};
pub use unit::{PLATOONS, Unit, Whereabouts};
pub use unit_battle::UnitBattle;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
