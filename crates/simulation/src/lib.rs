//! Every rule of the War. This crate never references Godot.

mod army;
mod battle;
mod battlefield;
mod clock;
mod day;
mod dispatches;
mod front;
mod general;
mod ground;
mod in_charge;
mod links;
mod morale;
mod nerves;
mod platoon;
mod points;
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
pub use front::Front;
pub use general::General;
pub use ground::{Bunker, Cover, Works};
pub use links::{Carrier, Location, wire};
pub use morale::Mood;
pub use platoon::Platoon;
pub use points::{Feature, Side, StrategicPoint};
pub use random::SeededRandom;
pub use relations::{Harshness, Officer, Punishment, Relations, Verdict};
pub use save::SaveError;
pub use sector::{Arrivals, Guns, Mission, Sector, SectorCommand};
pub use session::Session;
pub use shelling::Crater;
pub use soviets::Group;
pub use tank::{Tank, TankState};
pub use temperament::Temperament;
pub use terrain::{Area, Ground, Place, Terrain};
pub use unit::{PLATOONS, Unit, Whereabouts};
pub use unit_battle::UnitBattle;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
