//! What the air force does for the player's division, and the aircraft that fly over it.

use std::f32::consts::PI;

use godot::prelude::*;
use simulation::{AirAnswer, AirMission, Flight, Point, Refusal, SectorCommand, Side, Site};

use crate::land::{drawn, facing, point_under};
use crate::map::{place, vector};
use crate::{WarSession, buffer, by_name, count, side_name};

const MISSIONS: [AirMission; 3] = [
    AirMission::Strike,
    AirMission::Fighters,
    AirMission::Reconnaissance,
];
/// Aircraft of a flight are this far behind and beside the one before, in metres.
const BEHIND: f32 = 28.0;
const BESIDE: f32 = 32.0;

pub(crate) fn mission_name(mission: AirMission) -> &'static str {
    match mission {
        AirMission::Strike => "strike",
        AirMission::Fighters => "fighters",
        AirMission::Reconnaissance => "reconnaissance",
    }
}

pub(crate) fn refusal_name(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Dark => "dark",
        Refusal::Weather => "weather",
        Refusal::NoneLeft => "none_left",
        Refusal::OthersFirst => "others_first",
    }
}

/// Where each aircraft of a flight is: one in front, and the others behind it to the left and right.
fn formation(flight: &Flight, at: Point, ahead: Point) -> impl Iterator<Item = Point> {
    (0..flight.aircraft).map(move |number| {
        let row = number.div_ceil(2) as f32;
        let side = if number.is_multiple_of(2) { row } else { -row };
        let (back, aside) = (-BEHIND * row, BESIDE * side);
        Point {
            east: at.east + ahead.east * back + ahead.north * aside,
            north: at.north + ahead.north * back - ahead.east * aside,
        }
    })
}

#[godot_api(secondary)]
impl WarSession {
    /// Asks the air force for aircraft over a place.
    #[func]
    fn ask_for_aircraft(&mut self, mission: GString, at: Vector2i) {
        let mission = by_name(&mission, &MISSIONS, mission_name);
        let command = SectorCommand::AskForAircraft(mission, place(at));
        self.session.command_sector(command);
    }

    /// What the air force has answered today: the `mission`, where it is to go, when the answer came, and when
    /// the aircraft are there, or else the `refusal`.
    #[func]
    fn air_answers(&self) -> Array<VarDictionary> {
        let answers = self.session.sector().air_answers().iter();
        let describe = |it: &AirAnswer| {
            vdict! {
                "mission" => mission_name(it.mission),
                "at" => vector(it.at),
                "answered_at" => self.time_at(it.answered_at),
                "arrives_at" => it.answer.map_or(0, |arrives_at| self.time_at(arrives_at)),
                "refusal" => it.answer.err().map(refusal_name).unwrap_or_default(),
            }
        };
        answers.map(describe).collect()
    }

    /// The Finnish anti-aircraft guns around: where they stand, how large they are in millimetres, and how many.
    #[func]
    fn anti_aircraft_guns(&self) -> Array<VarDictionary> {
        let guns = self.session.sector().anti_aircraft_guns();
        let describe = |(at, mm, guns): (simulation::Place, u32, usize)| {
            vdict! { "at" => vector(at), "mm" => mm, "guns" => count(guns) }
        };
        guns.map(describe).collect()
    }

    /// The aircraft of one side within so many metres of a drawn x and z, as the buffer of a MultiMesh, either
    /// the fighters and scouts or the bombers. They are drawn `highest` metres above the ground at most, so that
    /// a camera above it sees them.
    #[func]
    fn aircraft(
        &self,
        side: GString,
        bombers: bool,
        around: Vector2,
        within: f32,
        highest: f32,
    ) -> PackedFloat32Array {
        let side = by_name(&side, &[Side::Finns, Side::Soviets], side_name);
        let around = point_under(around.x, around.y);
        let sector = self.session.sector();
        let (now, part) = (sector.steps(), self.session.part_of_step());
        let flights = sector
            .flights()
            .iter()
            .filter(|it| it.side == side && (it.mission == AirMission::Strike) == bombers);
        let near = flights.filter_map(|flight| {
            let (at, ahead) = flight.at(now, part)?;
            (at.distance(around) <= within).then_some((flight, at, ahead))
        });
        buffer(near.flat_map(|(flight, at, ahead)| {
            let to = Point {
                east: at.east + 1000.0 * ahead.east,
                north: at.north + 1000.0 * ahead.north,
            };
            let faces = facing(Site::bearing(at, to));
            let height = flight.height().min(highest);
            formation(flight, at, ahead).map(move |it| Transform3D::new(faces, drawn(it, height)))
        }))
    }

    /// The bombs that fall near a drawn x and z, as the buffer of a MultiMesh. They point to the ground.
    #[func]
    fn falling_bombs(&self, around: Vector2, within: f32, highest: f32) -> PackedFloat32Array {
        let around = point_under(around.x, around.y);
        let sector = self.session.sector();
        let (now, part) = (sector.steps(), self.session.part_of_step());
        let falling = sector
            .flights()
            .iter()
            .flat_map(|it| it.falling_bombs(now, part));
        let near =
            falling.filter(|(at, height)| at.distance(around) <= within && *height <= highest);
        let down = Basis::from_axis_angle(Vector3::RIGHT, -PI / 2.0);
        buffer(near.map(|(at, height)| Transform3D::new(down, drawn(at, height))))
    }
}
