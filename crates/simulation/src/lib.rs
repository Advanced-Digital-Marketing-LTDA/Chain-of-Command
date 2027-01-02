//! Every rule of the War. This crate never references Godot.

mod aim;
mod air;
mod airfields;
mod area;
mod armour;
mod arms;
mod army;
mod army_desk;
mod automation;
mod bands;
mod battle;
mod battlefield;
mod border;
mod bullet;
mod calendar;
mod causes;
mod clock;
mod close_by;
mod closed_ways;
mod commander;
mod convoys;
mod corps;
mod country;
mod covering;
mod crew;
mod day;
mod deserters;
mod directives;
mod dispatches;
#[cfg(test)]
mod drawn;
mod elsewhere;
mod engineers;
mod expected;
mod felled;
mod fieldworks;
mod flight;
mod footing;
mod footwork;
mod forts;
mod foxholes;
mod front;
mod front_line;
mod gang;
mod gathering;
mod general;
mod grenades;
mod ground;
mod gun_positions;
mod handling;
mod heavy_fire;
mod high_command;
mod holes;
mod in_charge;
mod intelligence;
mod isthmus;
mod isthmus_war;
mod jobs;
mod land;
mod links;
mod long_war;
#[cfg(test)]
mod monitored;
mod morale;
mod neighbours;
mod nerves;
mod outcome;
mod own_men;
mod patrol;
mod people;
mod platoon;
mod pocket;
mod points;
mod railways;
mod random;
mod ranks;
mod relations;
mod relief;
mod replacements;
mod runners;
mod save;
mod scene;
mod sector;
mod session;
mod setting;
mod shelling;
mod sight;
mod sightings;
mod site;
mod skill;
mod sky;
mod soldier;
mod soldier_tactics;
mod soviets;
mod squad;
mod squad_drill;
mod superiors;
mod supply;
mod suppression;
mod supreme;
mod tactics;
mod taking;
mod tank;
mod tank_gun;
mod temperament;
mod terrain;
mod trace;
mod unit;
mod unit_battle;
mod war;
mod war_causes;
mod water;
mod weather;
mod whole_front;
mod wounds;

pub use aim::{Hold, Look};
pub use air::{
    AirAnswer, AirCover, AirMission, AirOrder, AirOutlook, AirPlan, AirReport, AirRequest,
    Aircraft, AircraftType, CrewsTell, Deeds, Delivery, Fleet, Flight, FlyingWeather,
    GUARDS_WITHIN, GunsAt, InBadWeather, Mix, OnTheWay, PlannedMission, Refusal, Station, Target,
    Toll,
};
pub use airfields::Airfield;
pub use armour::TankCompany;
pub use arms::{Arm, Kit, Rounds};
pub use army_desk::{
    ArmyCommand, ArmyDesk, ArmyOrder, CorpsGeneral, CorpsReport, CorpsTold, Transfer,
};
pub use automation::{Automation, Chain, Leader, Mixture, Rung, Whom};
pub use bands::Band;
pub use battle::{Battle, Ending, Fighter, Role, Shot, Spot, Weapon};
pub use battlefield::{Battlefield, Tree};
pub use bullet::{Into, Landing};
pub use calendar::{Fort, Roll};
pub use clock::{Clock, Speed};
pub use convoys::{SupplyReport, Transport, Truck};
pub use corps::{
    ArmyAnswer, CorpsCommand, CorpsOrder, Desk, DivisionReport, FromAbove, Response, Subordinate,
    Told, Word,
};
pub use day::DAY;
pub use directives::{Directive, Goal, Judged, Reason};
pub use dispatches::{
    Answer, Claim, Detachment, Dispatches, Mistake, News, Order, Report, Sighting, Task,
};
pub use engineers::{Broken, Harm, Progress, Repair, WaitsFor};
pub use expected::{Expected, Level, Status, Times, expected, followed, unexpected};
pub use felled::Felled;
pub use fieldworks::{Dug, Fieldworks};
pub use footwork::Stance;
pub use foxholes::{DEEP, Foxhole};
pub use front::{Front, Seat};
pub use general::General;
pub use ground::{Bunker, Cover, Works};
pub use handling::{Handling, Turn};
pub use high_command::Effort;
pub use holes::{Hole, Holes};
pub use isthmus::{
    Extent, Far, Inks, Isthmus, Kind, Name, Paint, Piece, REGIONS, Sheet, Stands, Surface, Walk,
};
pub use jobs::Trade;
pub use land::{Lying, LyingKind};
pub use links::{Carrier, Location, RadioHelp, wire};
pub use morale::Mood;
pub use neighbours::Neighbour;
pub use patrol::Patrol;
pub use people::{Class, Event, Fault, KEPT, Owner, PIECE, Person, Sample, Seen, Watch};
pub use platoon::Platoon;
pub use points::{Feature, Side, StrategicPoint};
pub use railways::{Cut, LineCut, RailNews, Railways};
pub use random::SeededRandom;
pub use ranks::Others;
pub use relations::{Harshness, Officer, Punishment, Regard, Relations, Strength, Verdict};
pub use save::SaveError;
pub use scene::{Dead, Formation, Hit, SeenShot, Standing, Wire, Wreck};
pub use sector::{
    Arrivals, BATTALION, CALLED_OFF_AFTER, Guns, Mission, REGIMENT, Sector, SectorCommand, Victory,
};
pub use session::Session;
pub use setting::{Commander, Land, Line, Setting};
pub use shelling::Crater;
pub use sightings::{Discovery, Enemy, EnemyUnit, Finder, Size};
pub use site::Site;
pub use skill::{PlayerSkills, Seasoning};
pub use soldier::{Duty, Job, JobKind, SoldierDay, SoldierPost};
pub use soviets::Group;
pub use squad::{SquadOrder, SquadPost, SquadReport, SquadTask};
pub use squad_drill::{Judgement, SquadDrill};
pub use superiors::{Change, Leads, OfficerName, PassedOn, Superior};
pub use supply::{Books, Good, Goods, Priority, Tally};
pub use supreme::{
    Aim, Charged, Frontier, Objective, Sent, Share, Shares, SupremeCommand, SupremeDesk,
};
pub use taking::Found;
pub use tank::{CantHunt, Model, Tank, TankState};
pub use tank_gun::TankGun;
pub use temperament::Temperament;
pub use terrain::{Area, Ground, Place, Point, Strongpoint, Terrain};
pub use trace::{EventId, FightResult, Happening, Move, Shape, Trace, What, Who};
pub use unit::{PLATOONS, Unit, Whereabouts};
pub use unit_battle::UnitBattle;
pub use war::{Alert, Command, Deed, Post, RollCall, War};
pub use water::{Frozen, Ice, Water};
pub use weather::{Forecast, Weather};
pub use whole_front::{GunsToMove, Taken, WholeFront};
pub use wounds::{HitBy, Wounds};
