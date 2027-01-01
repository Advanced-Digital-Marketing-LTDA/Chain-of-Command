//! The aircraft of the player's corps, who has asked for them, and everything that flies over the front.

use std::f32::consts::PI;

use godot::prelude::*;
use simulation::{
    AirAnswer, AirMission, AirReport, CorpsCommand, CrewsTell, Deeds, Flight, Point, Railways,
    Refusal, Roll, SectorCommand, Side, Site, Toll,
};

use crate::land::{drawn, facing, point_under};
use crate::map::{place, vector};
use crate::{WarSession, buffer, by_name, count, side_name, whole};

/// Aircraft of a flight are this far behind and beside the one before, in metres.
const BEHIND: f32 = 28.0;
const BESIDE: f32 = 32.0;
/// So many of the last decisions of a corps are shown.
const NEWEST: usize = 8;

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
        Refusal::Lost => "lost",
        Refusal::NoneLeft => "none_left",
        Refusal::InTheAir => "in_the_air",
        Refusal::OthersFirst => "others_first",
        Refusal::CorpsRefuses => "corps_refuses",
        Refusal::NoAirfield => "no_airfield",
    }
}

/// What a flight is doing.
fn phase(flight: &Flight, now: u64) -> &'static str {
    match now {
        _ if now < flight.leaves_at => "gets_ready",
        _ if now < flight.arrives_at() => "flies_there",
        _ if now < flight.turns_back_at() => "is_there",
        _ => "flies_back",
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

fn describe_toll(toll: &Toll) -> VarDictionary {
    vdict! {
        "men" => count(toll.men),
        "trucks" => count(toll.trucks),
        "goods" => toll.goods,
        "cuts" => count(toll.cuts),
        "craters" => count(toll.craters),
        "aircraft" => count(toll.aircraft),
    }
}

/// What the crews tell: what they have hit on both sides, whom they saw, and how they fought.
fn describe_told(told: &CrewsTell) -> VarDictionary {
    let Deeds {
        finns,
        soviets,
        burns,
        seen,
    } = &told.deeds;
    vdict! {
        "finns" => &describe_toll(finns),
        "soviets" => &describe_toll(soviets),
        "burns" => *burns,
        "places" => count(seen.len()),
        "men" => count(seen.iter().map(|it| it.men).sum()),
        "tanks" => count(seen.iter().map(|it| it.tanks).sum()),
        "has_fought" => told.has_fought,
        "shot_down" => count(told.shot_down),
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// Asks the corps for aircraft over a place.
    #[func]
    fn ask_for_aircraft(&mut self, mission: GString, at: Vector2i) {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        let command = SectorCommand::AskForAircraft(mission, place(at));
        self.session.command_sector(command);
    }

    /// What the corps has answered today: the `mission`, where it is to go, when the answer came, and when the
    /// aircraft are there, or else the `refusal`.
    #[func]
    fn air_answers(&self) -> Array<VarDictionary> {
        let answers = self.session.sector().air_answers().iter();
        answers.map(|it| self.describe_answer(it)).collect()
    }

    /// The aircraft of each kind that the corps of the player's division has, and whether the division can still
    /// ask for them today.
    #[func]
    fn air_support(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let Some(corps) = sector.roll().above.first().map(|it| it.leads.as_str()) else {
            return Array::new();
        };
        let fleets = self.describe_fleets(corps);
        for (mut fleet, mission) in fleets.iter_shared().zip(AirMission::ALL) {
            fleet.set("is_asked_for", sector.waits_for_aircraft(mission));
            fleet.set("can_be_asked_for", !sector.has_asked_for_aircraft(mission));
        }
        fleets
    }

    /// Everything about the aircraft of the player's corps: how many of each kind there are, the requests of the
    /// divisions that wait, every flight, where the player has just sent some, and what was decided today, the
    /// last one first. Empty for anyone but a Corps General.
    #[func]
    fn corps_air(&self) -> VarDictionary {
        let front = self.session.front();
        let Some((others, corps)) = front
            .other_sectors()
            .and_then(|others| Some((others, others.desk().corps()?)))
        else {
            return VarDictionary::new();
        };
        let (desk, rolls) = (others.desk(), front.rolls());
        let waits = others
            .air_requests()
            .iter()
            .filter(|it| !desk.has_answered(it.division, it.mission));
        let requests = waits.map(|it| {
            vdict! {
                "division" => count(it.division),
                "name" => rolls[it.division].name.as_str(),
                "mission" => mission_name(it.mission),
                "at" => vector(it.at),
                "asked_at" => self.time_at(it.asked_at),
            }
        });
        let flights = self.describe_flights(|roll| desk.commands(roll));
        let sent = desk.air_missions().iter();
        let sent = sent.map(
            |(mission, at)| vdict! { "mission" => mission_name(*mission), "at" => vector(*at) },
        );
        let orders = others.air_orders().iter().rev();
        let orders = orders.filter(|it| desk.commands(&rolls[it.division]));
        let orders = orders.map(|it| {
            let mut order = self.describe_answer(&it.answer);
            order.set("name", rolls[it.division].name.as_str());
            order.set("is_from_the_corps", it.is_from_the_corps);
            order
        });
        vdict! {
            "fleets" => &self.describe_fleets(corps),
            "requests" => &requests.collect::<Array<VarDictionary>>(),
            "flights" => &flights,
            "sent" => &sent.collect::<Array<VarDictionary>>(),
            "reports" => &self.describe_air_reports(|roll| desk.commands(roll)),
            "orders" => &orders.take(NEWEST).collect::<Array<VarDictionary>>(),
        }
    }

    /// Every Finnish flight that gets ready or is on its way, whichever corps has sent it, for the generals who
    /// don't decide about them.
    #[func]
    fn air_missions(&self) -> Array<VarDictionary> {
        self.describe_flights(|_| true)
    }

    /// What came of every Finnish Air Mission that ended in the last day, the last one first, for the generals who
    /// don't decide about them.
    #[func]
    fn air_reports(&self) -> Array<VarDictionary> {
        self.describe_air_reports(|_| true)
    }

    /// The name of the corps that the player's division is under, or of the army if it is straight under that.
    #[func]
    fn own_corps(&self) -> GString {
        let above = &self.session.sector().roll().above;
        above
            .first()
            .map_or_else(GString::new, |it| (&it.leads).into())
    }

    /// The aircraft of each kind that fly for this corps, or for the divisions straight under the army if this
    /// is its name.
    #[func]
    fn aircraft_of(&self, corps: GString) -> Array<VarDictionary> {
        self.describe_fleets(&corps.to_string())
    }

    /// Sends aircraft of the player's corps to a place.
    #[func]
    fn corps_sends_aircraft(&mut self, mission: GString, at: Vector2i) {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        self.session
            .command_corps(CorpsCommand::SendAircraft(mission, place(at)));
    }

    /// Grants or refuses a division the aircraft that it has asked for.
    #[func]
    fn corps_answers_for_aircraft(&mut self, division: i32, mission: GString, is_allowed: bool) {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        let answer = CorpsCommand::AnswerForAircraft(whole(division), mission, is_allowed);
        self.session.command_corps(answer);
    }

    /// Leaves every Air Mission to the Staffs, whoever else is manual, or takes them back.
    #[func]
    fn automate_the_air(&mut self, is_automatic: bool) {
        self.session.automates_the_air(is_automatic);
    }

    #[func]
    fn is_air_automatic(&self) -> bool {
        let sector = self.session.sector();
        sector.automation().is_air_automatic()
    }

    /// The place on a railway that is this close to another place, if there is one.
    #[func]
    fn track_at(at: Vector2i, within: f32) -> Array<Vector2i> {
        let track = Railways::track_at(place(at), within);
        track.map(vector).into_iter().collect()
    }

    /// Every flight that is in the air over the front, for a map: whose it is, what it is for, how many aircraft
    /// are in it, where it is and where it points.
    #[func]
    fn flights_in_the_air(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let (now, part) = (sector.steps(), self.session.part_of_step());
        let all = sector.flights().iter().filter(|it| it.aircraft > 0);
        let here = all.filter_map(|flight| {
            let (at, ahead) = flight.at(now, part)?;
            Some(vdict! {
                "side" => side_name(flight.side),
                "mission" => mission_name(flight.mission),
                "aircraft" => count(flight.aircraft),
                "at" => Vector2::new(at.east, at.north),
                "ahead" => Vector2::new(ahead.east, ahead.north),
            })
        });
        here.collect()
    }

    /// The Finnish anti-aircraft guns of the division and of every airfield: where they stand, how large they are in millimetres, and how many.
    #[func]
    fn anti_aircraft_guns(&self) -> Array<VarDictionary> {
        let guns = self.session.sector().anti_aircraft_guns();
        let describe = |(at, mm, guns): (simulation::Place, u32, usize)| {
            vdict! { "at" => vector(at), "mm" => mm, "guns" => count(guns) }
        };
        let now = self.session.sector().steps();
        let others = self.session.front().other_sectors().into_iter();
        let fields = others.flat_map(|it| it.airfields());
        let fields = fields.filter(|it| it.side() == Side::Finns);
        let at_airfields = fields.flat_map(|field| {
            let there = field.guns().filter(|(_, _, from)| *from <= now);
            there.map(|(mm, guns, _)| (field.place(), mm, guns))
        });
        guns.chain(at_airfields).map(describe).collect()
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

impl WarSession {
    fn describe_answer(&self, it: &AirAnswer) -> VarDictionary {
        vdict! {
            "mission" => mission_name(it.mission),
            "at" => vector(it.at),
            "answered_at" => self.time_at(it.answered_at),
            "arrives_at" => it.answer.map_or(0, |arrives_at| self.time_at(arrives_at)),
            "refusal" => it.answer.err().map(refusal_name).unwrap_or_default(),
        }
    }

    /// The Finnish flights for these divisions.
    fn describe_flights(&self, whose: impl Fn(&Roll) -> bool) -> Array<VarDictionary> {
        let (rolls, now) = (self.session.front().rolls(), self.steps());
        let flights = self.session.sector().flights().iter().filter_map(|it| {
            let roll = &rolls[it.division?];
            whose(roll).then(|| {
                vdict! {
                    "division" => roll.name.as_str(),
                    "corps" => roll.above.first().map_or("", |it| it.leads.as_str()),
                    "mission" => mission_name(it.mission),
                    "at" => vector(it.target),
                    "aircraft" => count(it.aircraft),
                    "phase" => phase(it, now),
                    "arrives_at" => self.time_at(it.arrives_at()),
                    "lands_at" => self.time_at(it.lands_at()),
                }
            })
        });
        flights.collect()
    }

    /// What came of the Air Missions for these divisions, the last one first. `told` is empty if nobody came back.
    fn describe_air_reports(&self, whose: impl Fn(&Roll) -> bool) -> Array<VarDictionary> {
        let front = self.session.front();
        let Some(others) = front.other_sectors() else {
            return Array::new();
        };
        let (rolls, own) = (front.rolls(), others.own());
        let reports = others.air_reports().iter().rev();
        let reports = reports.filter(|it| whose(&rolls[it.division]));
        let describe = |it: &AirReport| {
            let roll = &rolls[it.division];
            vdict! {
                "corps" => roll.above.first().map_or("", |it| it.leads.as_str()),
                "is_for_the_player" => own == Some(it.division),
                "mission" => mission_name(it.mission),
                "at" => vector(it.at),
                "ended_at" => self.time_at(it.ended_at),
                "sent" => count(it.sent),
                "came_back" => count(it.came_back),
                "told" => &it.told.as_ref().map(describe_told).unwrap_or_default(),
            }
        };
        reports.map(describe).collect()
    }

    fn describe_fleets(&self, corps: &str) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let describe = |mission: AirMission| {
            let fleet = others.fleet(corps, mission);
            vdict! {
                "mission" => mission_name(mission),
                "left" => count(fleet.left),
                "in_the_air" => count(fleet.in_the_air),
                "can_fly" => count(fleet.can_fly),
                "lost" => count(fleet.lost),
            }
        };
        AirMission::ALL.into_iter().map(describe).collect()
    }
}
