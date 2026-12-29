//! Every rule of the War. This crate never references Godot.

mod aim;
mod army;
mod battle;
mod battlefield;
mod bullet;
mod clock;
mod commander;
mod day;
mod dispatches;
mod footing;
mod front;
mod general;
mod ground;
mod in_charge;
mod land;
mod links;
mod morale;
mod nerves;
mod patrol;
mod platoon;
mod points;
mod random;
mod relations;
mod replacements;
mod save;
mod scene;
mod sector;
mod session;
mod shelling;
mod site;
mod skill;
mod soviets;
mod squad;
mod tactics;
mod tank;
mod temperament;
mod terrain;
mod unit;
mod unit_battle;
mod war;

pub use aim::Look;
pub use battle::{Battle, Ending, Fighter, MAGAZINE, Role, Shot, Spot, Weapon};
pub use battlefield::{Battlefield, Tree};
pub use clock::{Clock, Speed};
pub use dispatches::{
    Answer, Claim, Detachment, Dispatches, Mistake, News, Order, Report, Sighting, Task,
};
pub use front::{Front, Seat};
pub use general::General;
pub use ground::{Bunker, Cover, Works};
pub use links::{Carrier, Location, RadioHelp, wire};
pub use morale::Mood;
pub use patrol::Patrol;
pub use platoon::Platoon;
pub use points::{Feature, Side, StrategicPoint};
pub use random::SeededRandom;
pub use relations::{Harshness, Officer, Punishment, Regard, Relations, Strength, Verdict};
pub use save::SaveError;
pub use scene::{Dead, Formation, Hit, SeenShot, Wire};
pub use sector::{
    Arrivals, BATTALION, CALLED_OFF_AFTER, Guns, Mission, Sector, SectorCommand, Victory,
};
pub use session::Session;
pub use shelling::Crater;
pub use site::Site;
pub use skill::Seasoning;
pub use soviets::Group;
pub use squad::{SquadOrder, SquadPost, SquadReport, SquadTask};
pub use tank::{Model, Tank, TankState};
pub use temperament::Temperament;
pub use terrain::{Area, Ground, Place, Point, Strongpoint, Terrain};
pub use unit::{PLATOONS, Unit, Whereabouts};
pub use unit_battle::UnitBattle;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
