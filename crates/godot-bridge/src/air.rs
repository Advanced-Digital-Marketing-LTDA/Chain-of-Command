//! The aircraft of the player's corps, who has asked for them, and everything that flies over the front.

use std::f32::consts::PI;

use godot::prelude::*;
use simulation::{
    AirAnswer, AirCover, AirMission, AirPlan, AirReport, Aircraft, CorpsCommand, CrewsTell, Deeds,
    Delivery, Fleet, Flight, FlyingWeather, GUARDS_WITHIN, InBadWeather, Mix, PlannedMission,
    Point, Railways, Refusal, Roll, SectorCommand, Side, Site, Station, Target, Toll, War,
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
        AirMission::CloseSupport => "close_support",
        AirMission::Interdiction => "interdiction",
        AirMission::AirfieldAttack => "airfield_attack",
        AirMission::Patrol => "air_patrol",
        AirMission::Interception => "interception",
        AirMission::Reconnaissance => "reconnaissance",
        AirMission::SupplyDrop => "supply_drop",
    }
}

pub(crate) fn aircraft_name(aircraft: Aircraft) -> &'static str {
    match aircraft {
        Aircraft::Bombers => "bombers",
        Aircraft::Fighters => "fighters",
        Aircraft::Scouts => "scouts",
        Aircraft::Transports => "transports",
    }
}

fn in_bad_weather_name(choice: InBadWeather) -> &'static str {
    match choice {
        InBadWeather::Waits => "waits",
        InBadWeather::StaysHome => "stays_home",
        InBadWeather::Flies => "flies",
    }
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::Depot => "depot",
        Target::Railway => "railway",
        Target::Houses(_) => "houses",
        Target::Airfield => "airfield",
        Target::Ground => "ground",
    }
}

pub(crate) fn refusal_name(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Weather => "weather",
        Refusal::Lost => "lost",
        Refusal::NoneLeft => "none_left",
        Refusal::InTheAir => "in_the_air",
        Refusal::OthersFirst => "others_first",
        Refusal::CorpsRefuses => "corps_refuses",
        Refusal::OnTheMove => "on_the_move",
        Refusal::Elsewhere => "elsewhere",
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
        destroyed,
        seen,
        dropped,
    } = &told.deeds;
    let mut all = vdict! {
        "finns" => &describe_toll(finns),
        "soviets" => &describe_toll(soviets),
        "burns" => *burns,
        "places" => count(seen.len()),
        "men" => count(seen.iter().map(|it| it.men).sum()),
        "tanks" => count(seen.iter().map(|it| it.tanks).sum()),
        "has_fought" => told.has_fought,
        "shot_down" => count(told.shot_down),
        "dropped" => dropped.all(),
        "reached" => dropped.reached,
        "taken" => dropped.taken,
    };
    if let Some(destroyed) = *destroyed {
        all.set("destroyed", destroyed);
    }
    all
}

#[godot_api(secondary)]
impl WarSession {
    /// Asks the corps for aircraft over a place, which wait for good weather or stay at home without it.
    #[func]
    fn ask_for_aircraft(&mut self, mission: GString, at: Vector2i, waits: bool) {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        let in_bad_weather = if waits {
            InBadWeather::Waits
        } else {
            InBadWeather::StaysHome
        };
        let command = SectorCommand::AskForAircraft(AirPlan {
            in_bad_weather,
            ..AirPlan::usual(mission, place(at))
        });
        self.session.command_sector(command);
    }

    /// What the corps has answered today: the `mission`, where it is to go, when the answer came, and when the
    /// aircraft are there, or else the `refusal`.
    #[func]
    fn air_answers(&self) -> Array<VarDictionary> {
        let answers = self.session.sector().air_answers().iter();
        answers.map(|it| self.describe_answer(it)).collect()
    }

    /// What a division can ask its corps for: each `mission`, the `aircraft` that fly it with how many of them the
    /// corps has, and whether the division can still ask today.
    #[func]
    fn air_support(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let Some(corps) = sector.roll().above.first().map(|it| it.leads.as_str()) else {
            return Array::new();
        };
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let describe = |mission: AirMission| {
            let aircraft = mission.aircraft();
            let mut fleet = describe_fleet(aircraft, others.fleet(corps, aircraft));
            fleet.set("mission", mission_name(mission));
            fleet.set("is_asked_for", sector.waits_for_aircraft(mission));
            fleet.set("can_be_asked_for", !sector.has_asked_for_aircraft(mission));
            fleet
        };
        AirMission::FOR_DIVISIONS
            .into_iter()
            .filter(|it| it.aircraft().is_there())
            .map(describe)
            .collect()
    }

    /// Everything about the aircraft of the player's corps: how many of each kind there are, the requests of the
    /// divisions that wait, every flight, where the player has just sent some, what is planned, and what was decided today, the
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
            .filter(|it| !desk.has_answered(it.division, it.plan.mission));
        let requests = waits.map(|it| {
            vdict! {
                "division" => count(it.division),
                "name" => rolls[it.division].name.as_str(),
                "mission" => mission_name(it.plan.mission),
                "at" => vector(it.plan.at),
                "plan" => &self.describe_plan(&it.plan),
                "asked_at" => self.time_at(it.asked_at),
            }
        });
        let flights = self.describe_flights(|roll| desk.commands(roll));
        let sent = desk.air_missions().iter();
        let sent = sent.map(|it| self.describe_plan(it));
        let planned = others.air_plans();
        let planned =
            planned.filter(|it| desk.commands(&rolls[it.division]) && !desk.has_called_off(it.id));
        let planned = planned.map(|it| self.describe_planned(it, &rolls[it.division].name));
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
            "planned" => &planned.collect::<Array<VarDictionary>>(),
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

    /// The aircraft that the Finns still get from abroad, the next ones first: the `name` of the type, how `many`, the
    /// `country` that they come from, and when they are there (`comes_at`).
    #[func]
    fn aircraft_from_abroad(&self) -> Array<VarDictionary> {
        let all = Delivery::after(self.steps()).into_iter();
        let describe = |it: Delivery| {
            vdict! {
                "name" => it.model.name(),
                "many" => count(it.aircraft),
                "country" => it.country,
                "comes_at" => self.time_at(it.comes_at),
            }
        };
        all.map(describe).collect()
    }

    /// A plan as most are: as many aircraft as usually fly together, at once and only in good weather. It has the
    /// `mission`, where it goes (`at`), whether bombers go for the `houses` there, how many `aircraft` go, the
    /// fighters that go along (`escort`), what they do `in_bad_weather` ("waits", "stays_home" or "flies"), and
    /// `over_at`, the time to be there, if it isn't at once.
    #[func]
    fn usual_air_plan(&self, mission: GString, at: Vector2i) -> VarDictionary {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        self.describe_plan(&AirPlan::usual(mission, place(at)))
    }

    /// What Headquarters expects if the player's corps sends aircraft with this plan: when they arrive, what they
    /// find there, the weather and the light, the chance that is left, which part of the target they destroy, and how
    /// many aircraft could go.
    #[func]
    fn air_outlook(&self, plan: VarDictionary) -> VarDictionary {
        let others = self.session.front().other_sectors();
        let plan = self.plan_from(&plan);
        let Some((others, it)) =
            others.and_then(|others| Some((others, others.air_outlook(plan)?)))
        else {
            return VarDictionary::new();
        };
        let mut all = vdict! {
            "arrives_at" => self.time_at(it.arrives_at),
            "target" => target_name(it.target),
            "has_houses" => it.has_houses,
            "is_dark" => it.is_dark,
            "clear" => it.clear,
            "chance" => it.chance,
            "is_good" => it.is_good,
            "can_fly" => it.can_fly,
            "bombs" => count(it.bombs),
            "from" => others.airfields()[it.base].name(),
            "free" => count(it.free),
            "free_escort" => count(it.free_escort),
            "can_have_an_escort" => plan.mission.can_have_an_escort(),
        };
        if let Some((ours, theirs)) = it.race {
            all.set("fighters_need", self.lasts(ours));
            if let Some(theirs) = theirs {
                all.set("bombers_need", self.lasts(theirs));
            }
        }
        if let Some(craters) = it.craters {
            all.set("craters", craters);
        }
        if let Some(destroys) = it.destroys {
            all.set("destroys", destroys);
        }
        all
    }

    /// Sends aircraft of the player's corps as `usual_air_plan` describes it, now or later.
    #[func]
    fn corps_sends_aircraft(&mut self, plan: VarDictionary) {
        let plan = self.plan_from(&plan);
        self.session.command_corps(CorpsCommand::SendAircraft(plan));
    }

    /// Where the aircraft of the player's corps stand: the number and name of the `division` that they came with, how
    /// `many`, the name of the airfield `at` which they are, where they `can_go_to` and how many seconds that
    /// `takes`. Whoever moves has the name of the airfield that they go `to`, and when they are `ready_at` it.
    #[func]
    fn air_stations(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let Some(others) = front.other_sectors() else {
            return Array::new();
        };
        let (fields, rolls) = (others.airfields(), front.rolls());
        let describe = |it: Station| {
            let goes = others.air_moves_from(it.at).filter(|_| it.moves.is_none());
            let goes = goes.map(|(number, takes)| {
                vdict! {
                    "number" => count(number),
                    "name" => fields[number].name(),
                    "takes" => self.lasts(takes),
                }
            });
            let mut all = vdict! {
                "division" => count(it.division),
                "name" => rolls[it.division].name.as_str(),
                "aircraft" => aircraft_name(it.aircraft),
                "many" => count(it.many),
                "types" => &describe_types(it.types),
                "at" => fields[it.at].name(),
                "can_go_to" => &goes.collect::<Array<VarDictionary>>(),
            };
            if let Some((to, ready_at)) = it.moves {
                all.set("to", fields[to].name());
                all.set("ready_at", self.time_at(ready_at));
            }
            all
        };
        others.air_stations().into_iter().map(describe).collect()
    }

    /// Moves the aircraft of one kind that came with this division to another airfield.
    #[func]
    fn corps_moves_aircraft(&mut self, division: i32, aircraft: GString, airfield: i32) {
        let aircraft = by_name(&aircraft, &Aircraft::ALL, aircraft_name);
        self.session.command_corps(CorpsCommand::MoveAircraft(
            whole(division),
            aircraft,
            whole(airfield),
        ));
    }

    /// The ground that the fighters of the player's corps cover from each airfield where some stand: its name, where
    /// it is `at`, and the `edge` of the ground around it. Inside it, they are there before Soviet bombers.
    #[func]
    fn air_covers(&self) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let describe = |it: AirCover| {
            let field = &others.airfields()[it.airfield];
            let edge = it.edge.iter().map(|it| Vector2::new(it.east, it.north));
            vdict! {
                "name" => field.name(),
                "at" => vector(field.place()),
                "edge" => &edge.collect::<PackedVector2Array>(),
            }
        };
        others.air_covers().into_iter().map(describe).collect()
    }

    /// Fighters that wait on the ground go for bombers whose target is this close to what they guard, in metres.
    #[func]
    fn interceptors_guard_within(&self) -> f32 {
        GUARDS_WITHIN
    }

    /// Calls off an Air Mission that hasn't set out yet.
    #[func]
    fn corps_calls_off_aircraft(&mut self, id: i64) {
        let id = u32::try_from(id).expect("it is one of corps_air()");
        self.session
            .command_corps(CorpsCommand::CallOffAircraft(id));
    }

    /// Grants a division the aircraft that it has asked for, with the plan for them, or refuses them with an empty
    /// one.
    #[func]
    fn corps_answers_for_aircraft(&mut self, division: i32, mission: GString, plan: VarDictionary) {
        let mission = by_name(&mission, &AirMission::ALL, mission_name);
        let plan = (!plan.is_empty()).then(|| self.plan_from(&plan));
        let answer = CorpsCommand::AnswerForAircraft(whole(division), mission, plan);
        self.session.command_corps(answer);
    }

    /// Whether it `is_good` to fly where the player is, whether it `is_dark`, and the good hours that Headquarters
    /// expects next in the coming three days, `from` and `until`, if it expects any.
    #[func]
    fn flying_weather(&self) -> VarDictionary {
        let sector = self.session.sector();
        // Headquarters looks at it once a minute.
        let minute = u64::from(War::STEPS_PER_SECOND) * 60;
        let it = FlyingWeather::of(sector.land(), sector.steps() / minute * minute);
        let mut told = vdict! { "is_good" => it.is_good, "is_dark" => it.is_dark };
        if let Some((from, until)) = it.expected {
            told.set("from", sector.unix_time_at(from));
            told.set("until", sector.unix_time_at(until));
        }
        told
    }

    /// Whether the player, as a Corps General, hears when it becomes good to fly.
    #[func]
    fn hears_of_flying_weather(&self) -> bool {
        let others = self.session.front().other_sectors();
        others.is_some_and(|it| it.desk().hears_of_flying_weather())
    }

    #[func]
    fn hear_of_flying_weather(&mut self, wants: bool) {
        self.session
            .command_corps(CorpsCommand::HearOfFlyingWeather(wants));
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
                "escort" => count(flight.escort),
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
        let flights = sector.flights().iter().filter(|it| {
            it.side == side && (it.mission.aircraft() == Aircraft::Bombers) == bombers
        });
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

/// The `name` of each type that there is some of, and how `many`.
fn describe_types(types: Mix) -> Array<VarDictionary> {
    let each = types.each();
    each.map(|(model, many)| vdict! { "name" => model.name(), "many" => count(many) })
        .collect()
}

fn describe_fleet(aircraft: Aircraft, fleet: Fleet) -> VarDictionary {
    vdict! {
        "aircraft" => aircraft_name(aircraft),
        "left" => count(fleet.left),
        "types" => &describe_types(fleet.types),
        "in_the_air" => count(fleet.in_the_air),
        "elsewhere" => count(fleet.elsewhere),
        "planned" => count(fleet.planned),
        "can_fly" => count(fleet.can_fly),
        "lost" => count(fleet.lost),
    }
}

impl WarSession {
    fn describe_plan(&self, it: &AirPlan) -> VarDictionary {
        let mut plan = vdict! {
            "mission" => mission_name(it.mission),
            "at" => vector(it.at),
            "houses" => it.goes_for_houses,
            "aircraft" => count(it.aircraft),
            "escort" => count(it.escort),
            "in_bad_weather" => in_bad_weather_name(it.in_bad_weather),
        };
        if let Some(over_at) = it.over_at {
            plan.set("over_at", self.time_at(over_at));
        }
        plan
    }

    /// How long so many steps are.
    fn lasts(&self, steps: u64) -> i64 {
        self.time_at(steps) - self.time_at(0)
    }

    /// The other way round, from a plan that `describe_plan` made and the player has changed.
    fn plan_from(&self, plan: &VarDictionary) -> AirPlan {
        let name = |key: &str| plan.at(key).to::<GString>();
        let number = |key: &str| whole(plan.at(key).to::<i32>());
        let over_at = plan.get("over_at").map(|it| {
            let seconds = it.to::<i64>() - self.time_at(0);
            u64::try_from(seconds).map_or(0, |it| it * u64::from(War::STEPS_PER_SECOND))
        });
        AirPlan {
            mission: by_name(&name("mission"), &AirMission::ALL, mission_name),
            at: place(plan.at("at").to::<Vector2i>()),
            goes_for_houses: plan.at("houses").to::<bool>(),
            aircraft: number("aircraft"),
            escort: number("escort"),
            over_at,
            in_bad_weather: by_name(
                &name("in_bad_weather"),
                &InBadWeather::ALL,
                in_bad_weather_name,
            ),
        }
    }

    /// An Air Mission that hasn't set out, with the division that it is for.
    fn describe_planned(&self, it: &PlannedMission, division: &str) -> VarDictionary {
        let mut planned = self.describe_plan(&it.plan);
        planned.set("id", i64::from(it.id));
        planned.set("name", division);
        planned.set("was_asked_for", it.was_asked_for);
        planned.set("over_at", self.time_at(it.over_at));
        planned.set("put_off", i64::from(it.put_off));
        planned
    }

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
                    "escort" => count(it.escort),
                    "types" => &describe_types(it.types),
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
                "escort_sent" => count(it.escort_sent),
                "escort_came_back" => count(it.escort_came_back),
                "types" => &describe_types(it.types),
                "told" => &it.told.as_ref().map(describe_told).unwrap_or_default(),
            }
        };
        reports.map(describe).collect()
    }

    pub(crate) fn describe_fleets(&self, corps: &str) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let all = Aircraft::ALL.into_iter().filter(|it| it.is_there());
        all.map(|it| describe_fleet(it, others.fleet(corps, it)))
            .collect()
    }
}
