//! The air war over the Isthmus. No general of the air force is played. Each corps has aircraft, and its general
//! decides where they fly. Whoever commands a division asks the corps for them. Each side flies as often as it
//! really did.
//! Where a flight is follows from when it left, so that every Sector knows all of them once it hears of them.

mod bases;
mod plans;
pub(crate) mod raids;
mod types;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::airfields::{Airfield, ENEMIES_WITHIN, Raid, Record};
use crate::calendar::Day;
use crate::corps::Desk;
use crate::day::{DAY, HOUR};
use crate::railways::Railways;
use crate::sector::SAME_ENEMIES;
use crate::supply::A_SHELL_WEIGHS;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit_battle::UnitBattle;
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Alert, Effort, Land, Place, Roll, Sector, SeededRandom, Side, Sighting, War};

pub use bases::{AirCover, OnTheWay, Station};
use bases::{Guests, Parked};
use plans::Planned;
pub use plans::{AirPlan, GUARDS_WITHIN, InBadWeather, PlannedMission};
pub use raids::{AirOutlook, FlyingWeather, Target};
pub(crate) use raids::{chance_in, destroyed, is_good_to_fly, never_flies_in, reach_of};
pub use types::{AircraftType, Delivery, Mix};

const FILE: &str = include_str!("../sectors/air.json");
/// So many bombs fall in so much time. A larger raid takes longer.
const BOMBS_AT_ONCE: usize = 60;
const BOMBS_FALL_FOR: u64 = steps_in(15);
/// Bombs on troops fall this far from the middle at most, in metres.
pub(crate) const BOMBS_REACH: f32 = 300.0;
/// In metres a second, each second.
const GRAVITY: f32 = 9.81;
/// Flights of both sides find each other this far apart, in metres.
const MEET_WITHIN: f32 = 5_000.0;
/// Standing with those above from which on nobody comes before this general.
const COMES_FIRST: i32 = 50;
/// How often the Soviets go for Finns in the line, and not for what is behind it.
const GO_FOR_THE_LINE: f32 = 0.4;
/// Soviet fighters set out this often, so many flights at a time, and go to where bombs have fallen this lately
/// first.
const SOVIETS_PATROL_EVERY: u64 = HOUR / 2;
const SOVIET_PATROLS: usize = 3;
const SOVIETS_GUARD_FOR: u64 = 6 * HOUR;
/// Soviet bombers that go for what is behind the line fly in so many nines at most.
const NINES: u64 = 3;
/// How often they go for an airfield instead.
const GO_FOR_AN_AIRFIELD: f32 = 1.0 / 300.0;
/// A corps that its player commands has this long to answer a division. Then the answer is no.
pub(crate) const ANSWERS_WITHIN: u64 = steps_in(15 * 60);
/// A Corps General of the AI thinks this often of where to send aircraft, sends fighters to where bombs have fallen
/// this lately, and the bombers that no division has asked for from this part of the daylight on.
const THINKS_EVERY: u64 = HOUR / 2;
const BOMBED_LATELY: u64 = HOUR;
const GOES_FOR_THE_REAR_FROM: f32 = 0.5;
/// A bomb cuts a railway this close to where it lands, in metres.
pub(crate) const CUTS_WITHIN: f32 = 5.0;
/// What an Air Mission did can be read for this long after it ended.
const IS_TOLD_FOR: u64 = DAY;
/// The War that these numbers are about had this many days.
const DAYS: u64 = 105;

/// A kind of aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Aircraft {
    Bombers,
    Fighters,
    Scouts,
    /// They carry Supply.
    Transports,
}

impl Aircraft {
    pub const ALL: [Self; 4] = [
        Self::Bombers,
        Self::Fighters,
        Self::Scouts,
        Self::Transports,
    ];

    /// Whether the Finns have any in this War.
    pub fn is_there(self) -> bool {
        AircraftType::of(self).any(AircraftType::is_there)
    }
}

/// What aircraft are sent for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AirMission {
    /// Bombs on troops, all around a place.
    CloseSupport,
    /// Bombs on one thing behind the front: a depot, a railway or a village.
    Interdiction,
    /// Bombs on a runway.
    AirfieldAttack,
    /// Fighters who wait over a place for enemy aircraft.
    Patrol,
    /// Fighters who wait on the ground, and take off against enemy aircraft that go to somewhere around a place.
    Interception,
    /// Someone who looks at the ground around a place.
    Reconnaissance,
    /// Supply for those around a place whom nothing else can reach.
    SupplyDrop,
}

impl AirMission {
    pub const ALL: [Self; 7] = [
        Self::CloseSupport,
        Self::Interdiction,
        Self::AirfieldAttack,
        Self::Patrol,
        Self::Interception,
        Self::Reconnaissance,
        Self::SupplyDrop,
    ];
    /// What a division can ask its corps for, if there are aircraft for it in this War.
    pub const FOR_DIVISIONS: [Self; 4] = [
        Self::CloseSupport,
        Self::Patrol,
        Self::Reconnaissance,
        Self::SupplyDrop,
    ];

    /// Who flies it.
    pub fn aircraft(self) -> Aircraft {
        match self {
            Self::CloseSupport | Self::Interdiction | Self::AirfieldAttack => Aircraft::Bombers,
            Self::Patrol | Self::Interception => Aircraft::Fighters,
            Self::Reconnaissance => Aircraft::Scouts,
            Self::SupplyDrop => Aircraft::Transports,
        }
    }

    /// Whether fighters can go along.
    pub fn can_have_an_escort(self) -> bool {
        self.aircraft() == Aircraft::Bombers
    }
}

/// Why no aircraft come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// Nobody flies in the weather that they would meet there, or nobody should.
    Weather,
    /// The corps has lost all of this kind, or never had any.
    Lost,
    /// All of this kind have flown as often as they can today.
    NoneLeft,
    /// All that could fly are in the air.
    InTheAir,
    /// The last ones are kept for generals of whom those above think more.
    OthersFirst,
    /// All of this kind are moving to another airfield.
    OnTheMove,
    /// They stand at other airfields, because theirs was closed when they landed.
    Elsewhere,
    /// The airfields that they belong to are closed, or have no fuel and bombs.
    NoAirfield,
    /// The Corps General said no, or nothing in time.
    CorpsRefuses,
}

/// What the corps has answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirAnswer {
    pub mission: AirMission,
    pub at: Place,
    pub answered_at: u64,
    /// When they are there, or why nobody comes.
    pub answer: Result<u64, Refusal>,
}

/// A request that nobody has answered yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Asked {
    pub plan: AirPlan,
    /// Of whoever asks.
    pub standing: i32,
    pub asked_at: u64,
    /// What the player has decided about it, as the general of the corps: whom they send, or that nobody goes.
    pub says: Option<Result<AirPlan, Refusal>>,
}

/// A request of a division that waits for the player, who commands the corps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirRequest {
    pub division: usize,
    pub plan: AirPlan,
    pub asked_at: u64,
}

/// What came of a request, or of what a Corps General wanted without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirOrder {
    /// The one that asked, or the one that is closest.
    pub division: usize,
    pub is_from_the_corps: bool,
    pub answer: AirAnswer,
}

/// What the bombs of a flight have cost one side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Toll {
    pub men: usize,
    /// Trucks and columns of sleds.
    pub trucks: usize,
    /// Supplies in depots, and fuel and bombs at airfields, in kilograms.
    pub goods: f32,
    /// How often its railways were cut.
    pub cuts: usize,
    /// Aircraft that were destroyed on the ground, and craters in the strip of an airfield.
    pub aircraft: usize,
    pub craters: usize,
}

/// What became of the Supply that aircraft have dropped, in kilograms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dropped {
    /// With those whom it was for.
    pub reached: f32,
    /// With the enemy.
    pub taken: f32,
    /// Where nobody finds it.
    pub lost: f32,
}

impl Dropped {
    pub fn all(&self) -> f32 {
        self.reached + self.taken + self.lost
    }
}

impl Toll {
    /// Whether nothing was hit.
    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }

    fn add(&mut self, other: Self) {
        self.men += other.men;
        self.trucks += other.trucks;
        self.goods += other.goods;
        self.cuts += other.cuts;
        self.aircraft += other.aircraft;
        self.craters += other.craters;
    }
}

/// What a flight has done on the ground, and whom its crews have seen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deeds {
    pub finns: Toll,
    pub soviets: Toll,
    /// Whether houses caught fire.
    pub burns: bool,
    /// Which part of the depot or the village that they went for is destroyed, from 0 to 1, if it was one.
    pub destroyed: Option<f32>,
    pub dropped: Dropped,
    /// Each of them once, as strong as they ever looked.
    pub seen: Vec<Sighting>,
}

impl Deeds {
    /// So many Finns and Soviets were hit where men fight one by one.
    pub(crate) fn of_men([finns, soviets]: [usize; 2]) -> Self {
        let mut deeds = Self::default();
        deeds.finns.men = finns;
        deeds.soviets.men = soviets;
        deeds
    }

    pub(crate) fn to(&mut self, side: Side) -> &mut Toll {
        match side {
            Side::Finns => &mut self.finns,
            Side::Soviets => &mut self.soviets,
        }
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.finns.add(other.finns);
        self.soviets.add(other.soviets);
        self.burns |= other.burns;
        let parts = self.destroyed.into_iter().chain(other.destroyed);
        self.destroyed = parts.reduce(f32::max);
        self.dropped.reached += other.dropped.reached;
        self.dropped.taken += other.dropped.taken;
        self.dropped.lost += other.dropped.lost;
        for seen in other.seen {
            self.sees(seen);
        }
    }

    pub(crate) fn sees(&mut self, seen: Sighting) {
        let mut before = self.seen.iter_mut();
        match before.find(|it| it.is_same_kind_near(seen, SAME_ENEMIES)) {
            Some(before) if seen.is_stronger_than(*before) => *before = seen,
            Some(_) => {}
            None => self.seen.push(seen),
        }
    }
}

/// What came of an Air Mission of the Finns, once it is over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirReport {
    /// The division that it flew for.
    pub division: usize,
    pub mission: AirMission,
    pub at: Place,
    /// When they landed, or when the last of them was shot down.
    pub ended_at: u64,
    pub sent: usize,
    pub came_back: usize,
    /// The fighters that went along.
    pub escort_sent: usize,
    pub escort_came_back: usize,
    /// Of which types all of them were.
    pub types: Mix,
    /// Nobody knows if none of them came back.
    pub told: Option<CrewsTell>,
}

/// What the crews tell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrewsTell {
    pub deeds: Deeds,
    /// Whether they met Soviet aircraft, and how many of those they shot down.
    pub has_fought: bool,
    pub shot_down: usize,
}

/// The aircraft of one kind that a corps has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fleet {
    /// Those in the air too.
    pub left: usize,
    /// The same, by their type.
    pub types: Mix,
    pub in_the_air: usize,
    /// Those that stand at another airfield until theirs is open.
    pub elsewhere: usize,
    /// Those that are set aside, on the ground, for an Air Mission to come.
    pub planned: usize,
    /// How many more can set out today, and how many could at midnight.
    pub can_fly: usize,
    pub today: usize,
    /// How many have set out today.
    pub flown: usize,
    /// Since the War began.
    pub lost: usize,
}

impl Fleet {
    /// How many can set out now, or why none can.
    fn ready(self) -> Result<usize, Refusal> {
        let away = self.in_the_air + self.elsewhere;
        let on_the_ground = self.left.saturating_sub(away);
        match () {
            () if self.left == 0 => Err(Refusal::Lost),
            () if self.can_fly == 0 => Err(Refusal::NoneLeft),
            () if on_the_ground == 0 && self.elsewhere > 0 => Err(Refusal::Elsewhere),
            () if on_the_ground == 0 => Err(Refusal::InTheAir),
            () => Ok(on_the_ground),
        }
    }

    /// Whether some can set out, and none of them are in the air.
    fn is_idle(self) -> bool {
        self.in_the_air == 0 && self.ready().is_ok()
    }
}

#[derive(Clone, Debug, Deserialize)]
struct Kind {
    aircraft: usize,
    /// For each of them.
    bombs: usize,
    bomb_kg: f32,
    #[serde(default)]
    load_kg: f32,
    /// In metres a second.
    speed: f32,
    height: f32,
    /// How often they circle over the place, and how far from its middle.
    turns: u32,
    radius: f32,
    /// How far their bombs fall from one thing that they aim at, in metres.
    aims_within: f32,
}

/// So many aircraft come on this day.
#[derive(Debug, Deserialize)]
struct Come {
    from: Day,
    aircraft: usize,
}

/// The Soviet aircraft that carry Supply.
#[derive(Debug, Deserialize)]
struct OfAKind {
    /// How often each of them flies on a day with flying weather.
    sorties_a_day: f64,
    come: Vec<Come>,
}

#[derive(Debug, Deserialize)]
struct FinnishAircraft {
    /// How often each of them that can fly does so on a day with flying weather.
    sorties_a_day: BTreeMap<Aircraft, f64>,
    all_fighters: types::Fights,
    types: BTreeMap<AircraftType, types::Record>,
}

/// How many of these Finnish aircraft can set out on that day.
fn sorties_on(day: Day, aircraft: Aircraft, all: Mix) -> usize {
    on_day(
        day,
        records().finnish_aircraft.sorties_a_day[&aircraft] * all.able_to_fly(),
    )
}

#[derive(Debug, Deserialize)]
struct SovietDays {
    from: Day,
    aircraft: usize,
    bombers: f64,
}

/// What one anti-aircraft gun of a kind can do.
#[derive(Debug, Deserialize)]
pub(crate) struct Gun {
    pub shots_for_each_kill: f32,
    pub shots_a_minute: usize,
    pub shells_a_day: usize,
    pub reach: f32,
}

#[derive(Debug, Deserialize)]
struct FinnishGuns {
    with: String,
    at: String,
    mm: u32,
    guns: usize,
    from: Day,
}

#[derive(Debug, Deserialize)]
struct GunsOfADivision {
    mm: u32,
    guns: usize,
    from: Day,
}

#[derive(Debug, Deserialize)]
struct SovietBatteries {
    mm: u32,
    guns: usize,
    /// Against each division.
    batteries: usize,
}

#[derive(Debug, Deserialize)]
struct Kinds {
    strike: Kind,
    fighters: Kind,
    interceptors: Kind,
    reconnaissance: Kind,
    bombers: Kind,
    transports: Kind,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Records {
    kinds: Kinds,
    pub airfields: Vec<Record>,
    finnish_aircraft: FinnishAircraft,
    soviet_days: Vec<SovietDays>,
    /// Bombers that carry Supply, and drop no bombs on the same day.
    soviet_supply_aircraft: OfAKind,
    soviets_lost_in_the_war: usize,
    fighters_for_each_kill: f32,
    finns_for_each_loss: f32,
    /// Bombers and scouts that enemy fighters get at, without an escort.
    bombers_for_each_loss: f32,
    guns: BTreeMap<String, Gun>,
    finnish_guns: Vec<FinnishGuns>,
    guns_of_every_division: GunsOfADivision,
    soviet_batteries: SovietBatteries,
}

pub(crate) fn records() -> &'static Records {
    static ALL: LazyLock<Records> = LazyLock::new(|| {
        serde_json::from_str(FILE).expect("the records of the air war are complete")
    });
    &ALL
}

/// Where anti-aircraft guns stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Emplacement {
    /// At a Strategic Point, for as long as the Finns hold it.
    Point(Place),
    Headquarters,
    /// At the Strategic Point of the Soviets that is so many places behind the one closest to the Finns.
    BehindTheSoviets(usize),
    /// At an airfield of this side, which counts them itself.
    Airfield(Side),
}

/// Anti-aircraft guns that stand together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Flak {
    pub at: Emplacement,
    pub mm: u32,
    pub guns: usize,
    /// Since when they can fire there, or from when on.
    pub from: u64,
    /// What is left for today.
    pub shells: usize,
}

impl Flak {
    pub fn new(at: Emplacement, mm: u32, guns: usize, from: Day) -> Self {
        let mut new = Self {
            at,
            mm,
            guns,
            from: from.0 * DAY,
            shells: 0,
        };
        new.gets_shells();
        new
    }

    /// Everything that protects this division, and the Soviets against it.
    pub fn of(land: Land) -> Vec<Self> {
        let records = records();
        let own = records.finnish_guns.iter();
        let own = own.filter(|it| it.with == land.division()).map(|it| {
            let mut points = land.setting().points.iter();
            let point = points.find(|point| point.name == it.at);
            let place = point.expect("the guns are at a Strategic Point").place;
            Self::new(Emplacement::Point(place), it.mm, it.guns, it.from)
        });
        let every = &records.guns_of_every_division;
        let every = Self::new(Emplacement::Headquarters, every.mm, every.guns, every.from);
        let theirs = &records.soviet_batteries;
        let soviets = (0..theirs.batteries).map(|number| {
            let at = Emplacement::BehindTheSoviets(number);
            Self::new(at, theirs.mm, theirs.guns, Day(0))
        });
        own.chain([every]).chain(soviets).collect()
    }

    pub fn gun(&self) -> &'static Gun {
        &records().guns[&self.mm.to_string()]
    }

    pub fn side(&self) -> Side {
        match self.at {
            Emplacement::BehindTheSoviets(_) => Side::Soviets,
            Emplacement::Airfield(side) => side,
            Emplacement::Point(_) | Emplacement::Headquarters => Side::Finns,
        }
    }

    pub fn is_there(&self, now: u64) -> bool {
        now >= self.from
    }

    /// The shells of a new day.
    pub fn gets_shells(&mut self) {
        self.shells = self.guns * self.gun().shells_a_day;
    }

    /// How many shots it fires at aircraft this far away on the ground and this high in one piece of time.
    pub fn fires(&mut self, away: f32, height: f32) -> usize {
        let gun = self.gun();
        if away.hypot(height) > gun.reach {
            return 0;
        }
        let shots = self.guns * gun.shots_a_minute * UnitBattle::SECONDS as usize / 60;
        let shots = shots.min(self.shells);
        self.shells -= shots;
        shots
    }

    /// The chance that so many shots bring an aircraft down.
    pub fn hits(&self, shots: usize) -> f32 {
        1.0 - (1.0 - 1.0 / self.gun().shots_for_each_kill).powi(shots as i32)
    }
}

/// Aircraft that fly together from their airfield to a place and back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flight {
    pub(crate) id: u32,
    pub side: Side,
    pub mission: AirMission,
    /// How many are left, without the fighters that go along with bombers.
    pub aircraft: usize,
    pub escort: usize,
    pub target: Place,
    /// How far from the target its bombs fall at most, in metres.
    pub(crate) reach: u32,
    pub(crate) aims_at: Target,
    /// How much of the chance to hit or to find something the light and the weather leave, in percent.
    pub chance: u32,
    /// The airfield that it leaves, and the one where it will land.
    pub(crate) from: Place,
    pub(crate) home: Place,
    /// When and where it turned to another airfield, on its way back.
    pub(crate) turned: Option<(u64, Place)>,
    pub leaves_at: u64,
    /// Whether it has met enemy aircraft.
    pub(crate) has_fought: bool,
    /// Of which types those are who are left, and of which those were who set out, with the escort. The Soviets don't
    /// say.
    pub types: Mix,
    pub(crate) types_sent: Mix,
    /// How many set out.
    pub(crate) sent: usize,
    pub(crate) escort_sent: usize,
    /// How many enemy aircraft it has shot down, and how often its bombs have cut railways of the Finns and of the
    /// Soviets.
    pub(crate) shot_down: usize,
    pub(crate) cuts: [usize; 2],
    /// How many aircraft it has destroyed on the ground, and its craters on the strip of an airfield.
    pub(crate) destroyed: usize,
    /// For how many aircraft it has destroyed the fuel and bombs there.
    pub(crate) burnt: usize,
    pub(crate) craters: usize,
    /// The division that it flies for, whose corps has sent it. The Soviets don't say.
    pub division: Option<usize>,
    /// The division on whose ground the Supply that it carries is needed.
    pub(crate) supplies: Option<usize>,
    /// In metres.
    pub(crate) height: u32,
    /// Whether that division has asked for it.
    pub(crate) was_asked_for: bool,
}

impl Flight {
    /// One that has just left, for tests of what it does.
    #[cfg(test)]
    pub(crate) fn on_its_way(side: Side, mission: AirMission, target: Place) -> Self {
        let flight = AirForce::new(0).has_left(side, mission, target, 0);
        flight.expect("every airfield is open")
    }

    /// The same with aircraft of its kind and these fighters.
    #[cfg(test)]
    fn with_types(self, fighters: AircraftType) -> Self {
        let kind = self.mission.aircraft();
        let mut types = Mix::only(fighters, self.of(Aircraft::Fighters));
        if let Some(own) = AircraftType::of(kind).find(|it| it.kind() != Aircraft::Fighters) {
            types += Mix::only(own, self.aircraft);
        }
        Self {
            types,
            types_sent: types,
            ..self
        }
    }

    /// As many as usually fly together.
    fn new(
        id: u32,
        (side, mission, target): (Side, AirMission, Place),
        leaves_at: u64,
        from: Place,
    ) -> Self {
        let aircraft = kind(side, mission).aircraft;
        Self {
            id,
            side,
            mission,
            aircraft,
            escort: 0,
            target,
            reach: BOMBS_REACH as u32,
            aims_at: Target::Ground,
            chance: 100,
            from,
            home: from,
            turned: None,
            types: Mix::default(),
            types_sent: Mix::default(),
            leaves_at,
            has_fought: false,
            sent: aircraft,
            escort_sent: 0,
            shot_down: 0,
            cuts: [0; 2],
            destroyed: 0,
            burnt: 0,
            craters: 0,
            division: None,
            supplies: None,
            height: kind(side, mission).height as u32,
            was_asked_for: false,
        }
    }

    fn kind(&self) -> &'static Kind {
        kind(self.side, self.mission)
    }

    /// How many aircraft of this kind it has left.
    fn of(&self, aircraft: Aircraft) -> usize {
        let its = if self.mission.aircraft() == aircraft {
            self.aircraft
        } else {
            0
        };
        its + if aircraft == Aircraft::Fighters {
            self.escort
        } else {
            0
        }
    }

    /// Another aircraft takes the place of one that can't leave.
    fn trades(&mut self, model: AircraftType, other: AircraftType) {
        for types in [&mut self.types, &mut self.types_sent] {
            *types -= Mix::only(model, 1);
            *types += Mix::only(other, 1);
        }
    }

    /// Everyone who is left, with the escort.
    pub fn all(&self) -> usize {
        self.aircraft + self.escort
    }

    /// From 0 to 1.
    pub(crate) fn sees(&self) -> f32 {
        self.chance as f32 / 100.0
    }

    /// For how long its bombs fall.
    pub(crate) fn bombs_fall_for(&self) -> u64 {
        let bombs = self.sent * self.kind().bombs;
        BOMBS_FALL_FOR * bombs.div_ceil(BOMBS_AT_ONCE).max(1) as u64
    }

    /// How far it is to its target, in metres.
    fn way_there(&self) -> f32 {
        Point::from(self.from).distance(self.target.into())
    }

    /// In metres.
    pub fn height(&self) -> f32 {
        self.height as f32
    }

    /// How much Supply those who are left can carry, in kilograms.
    pub(crate) fn carries(&self) -> f32 {
        self.aircraft as f32 * self.kind().load_kg
    }

    /// How many metres it flies in one step.
    fn step(&self) -> f32 {
        self.kind().speed / War::STEPS_PER_SECOND as f32
    }

    /// When it is over its target.
    pub fn arrives_at(&self) -> u64 {
        self.leaves_at + (self.way_there() / self.step()) as u64
    }

    /// Which way it flies to its target, as a part of the way to the east and to the north.
    fn ahead(&self) -> Point {
        Point::from(self.from).heads_for(self.target.into())
    }

    /// A place so far ahead of its target and so far to the right of it, as seen on the way there.
    fn around_the_target(&self, forward: f32, aside: f32) -> Point {
        let (to, ahead) = (Point::from(self.target), self.ahead());
        Point {
            east: to.east + ahead.east * forward + ahead.north * aside,
            north: to.north + ahead.north * forward - ahead.east * aside,
        }
    }

    /// Where it leaves its circles for home.
    fn leaves_the_target_at(&self) -> Point {
        self.around_the_target(0.0, 2.0 * self.kind().radius)
    }

    /// How far it flies in circles over the place, and all in all.
    fn ways(&self) -> (f32, f32) {
        let kind = self.kind();
        let around = std::f32::consts::PI * kind.radius * (2 * kind.turns + 1) as f32;
        let back = self.leaves_the_target_at().distance(self.home.into());
        (around, self.way_there() + around + back)
    }

    /// Goes to another airfield instead, from wherever it is now.
    pub(crate) fn lands_elsewhere(&mut self, home: Place, now: u64) {
        if now >= self.turns_back_at() {
            self.turned = self.is_at(now).map(|at| (now, at.into()));
        }
        self.home = home;
    }

    /// When it turns back home.
    pub fn turns_back_at(&self) -> u64 {
        self.arrives_at() + (self.ways().0 / self.step()) as u64
    }

    /// When it has landed.
    pub fn lands_at(&self) -> u64 {
        if let Some((at, place)) = self.turned {
            let left = Point::from(place).distance(self.home.into());
            return at + (left / self.step()) as u64;
        }
        self.leaves_at + (self.ways().1 / self.step()) as u64
    }

    /// Whether all of its bombs have landed since the Sectors met before this time.
    fn has_just_bombed(&self, now: u64) -> bool {
        let last = self.arrives_at() + self.bombs_fall_for();
        last <= now && now < last + MEETS_EVERY
    }

    fn is_over(&self, now: u64) -> bool {
        self.all() == 0 || now >= self.lands_at()
    }

    /// How many bombs it has for its target.
    pub(crate) fn whole_bombs(&self) -> usize {
        self.aircraft * self.kind().bombs
    }

    /// Where each of its bombs has landed that didn't miss the target altogether, once all of them have.
    pub(crate) fn craters(&self) -> impl Iterator<Item = Point> {
        let falls = self.arrives_at()..self.arrives_at() + self.bombs_fall_for();
        let whole = falls.filter(|at| self.is_hit_by_a_whole_bomb(*at));
        let hits = whole.filter(|at| !self.aims(*at).0);
        hits.filter_map(|at| self.lands_a_bomb(at))
    }

    /// Where it is above the ground after so many steps, and which way it flies, as a part of the way to the
    /// east and to the north. Nobody sees it before it leaves or after it has landed.
    pub fn at(&self, now: u64, part_of_step: f32) -> Option<(Point, Point)> {
        if now < self.leaves_at || self.is_over(now) {
            return None;
        }
        let since = |began: u64| ((now - began) as f32 + part_of_step) * self.step();
        let straight = |from: Point, metres: f32| {
            let heading = from.heads_for(self.home.into());
            let at = Point {
                east: from.east + heading.east * metres,
                north: from.north + heading.north * metres,
            };
            (at, heading)
        };
        if let Some((at, place)) = self.turned
            && now >= at
        {
            return Some(straight(place.into(), since(at)));
        }
        let ahead = self.ahead();
        let right = Point {
            east: ahead.north,
            north: -ahead.east,
        };
        let there = |forward: f32, aside: f32| self.around_the_target(forward, aside);
        let radius = self.kind().radius;
        let (around, _) = self.ways();
        let beyond = since(self.leaves_at) - self.way_there();
        Some(if beyond < 0.0 {
            (there(beyond, 0.0), ahead)
        } else if beyond < around {
            let (sin, cos) = (beyond / radius).sin_cos();
            let heading = Point {
                east: ahead.east * cos + right.east * sin,
                north: ahead.north * cos + right.north * sin,
            };
            (there(radius * sin, radius * (1.0 - cos)), heading)
        } else {
            straight(self.leaves_the_target_at(), beyond - around)
        })
    }

    pub(crate) fn is_at(&self, now: u64) -> Option<Point> {
        self.at(now, 0.0).map(|(at, _)| at)
    }

    /// Whether its bombs are falling.
    pub(crate) fn is_bombing(&self, now: u64) -> bool {
        let begins_at = self.arrives_at();
        self.bombs() > 0.0 && (begins_at..begins_at + self.bombs_fall_for()).contains(&now)
    }

    /// As many shells of the usual weight kill on as much ground as its bombs do.
    pub(crate) fn bombs(&self) -> f32 {
        let kind = self.kind();
        let each = (kind.bomb_kg / A_SHELL_WEIGHS).powf(2.0 / 3.0);
        (self.aircraft * kind.bombs) as f32 * each
    }

    /// Where something as deadly as a shell lands on this step, if anything does.
    pub(crate) fn lands_a_bomb(&self, now: u64) -> Option<Point> {
        if !self.is_bombing(now) {
            return None;
        }
        let fallen = now - self.arrives_at();
        let all = self.bombs_fall_for() as f32;
        let by = |steps: u64| (self.bombs() * steps as f32 / all) as usize;
        (by(fallen + 1) > by(fallen)).then(|| {
            let (misses, mut random) = self.aims(now);
            let part = random.unit();
            let away = self.reach as f32 * if misses { 1.0 + part } else { part.sqrt() };
            let (sin, cos) = random.between(0.0, 2.0 * std::f32::consts::PI).sin_cos();
            let middle = Point::from(self.target);
            Point {
                east: middle.east + away * sin,
                north: middle.north + away * cos,
            }
        })
    }

    /// Whether what lands now falls far from the target, because the crew didn't see it well, and what decides where.
    /// Whoever watches a bomb fall sees it land where it does.
    fn aims(&self, lands_at: u64) -> (bool, SeededRandom) {
        let mut random =
            SeededRandom::new(u64::from(self.id) << 32 | (lands_at - self.arrives_at()));
        (random.unit() >= self.sees(), random)
    }

    /// The bombs that are in the air: where each will land, and how high above the ground it is, in metres.
    pub fn falling_bombs(&self, now: u64, part_of_step: f32) -> impl Iterator<Item = (Point, f32)> {
        let takes = (2.0 * self.height() / GRAVITY).sqrt();
        let latest = now + (takes * War::STEPS_PER_SECOND as f32) as u64;
        let landing = (now + 1..=latest).filter(|at| self.is_hit_by_a_whole_bomb(*at));
        let landing = landing.filter_map(|at| Some((at, self.lands_a_bomb(at)?)));
        landing.map(move |(lands_at, place)| {
            let left = (lands_at - now) as f32 - part_of_step;
            let fallen = takes - left / War::STEPS_PER_SECOND as f32;
            (place, self.height() - GRAVITY / 2.0 * fallen * fallen)
        })
    }

    /// Each bomb counts as several shells. Only one of them is seen to fall.
    fn is_hit_by_a_whole_bomb(&self, at: u64) -> bool {
        if !self.is_bombing(at) {
            return false;
        }
        let bombs = (self.aircraft * self.kind().bombs) as f32;
        let each = self.bombs() / bombs;
        let all = self.bombs_fall_for() as f32;
        let landed = |steps: u64| (self.bombs() * steps as f32 / all) as usize;
        let fallen = at - self.arrives_at();
        let whole = |shells: usize| ((shells as f32 / each).ceil()).min(bombs) as usize;
        whole(landed(fallen + 1)) > whole(landed(fallen))
    }
}

fn kind(side: Side, mission: AirMission) -> &'static Kind {
    let kinds = &records().kinds;
    match (side, mission.aircraft()) {
        (Side::Soviets, Aircraft::Bombers) => &kinds.bombers,
        (Side::Finns, Aircraft::Bombers) => &kinds.strike,
        (_, Aircraft::Fighters) if mission == AirMission::Interception => &kinds.interceptors,
        (_, Aircraft::Fighters) => &kinds.fighters,
        (_, Aircraft::Scouts) => &kinds.reconnaissance,
        (_, Aircraft::Transports) => &kinds.transports,
    }
}

/// Which part of the light of this day is over, from 0 to 1.
fn daylight_gone(land: Land, now: u64) -> f32 {
    let [dawn, _, _, dusk] = land.daylight(now);
    let now = (now % DAY).clamp(dawn, dusk);
    (now - dawn) as f32 / (dusk - dawn) as f32
}

/// So many aircraft can fly on this day if so many fly on an average one. Parts of one add up over the days.
fn on_day(day: Day, a_day: f64) -> usize {
    let by = |days: u64| (days as f64 * a_day) as usize;
    by(day.0 + 1) - by(day.0)
}

/// What the Soviets had in the air over Finland on that day.
fn soviets_on(day: Day) -> &'static SovietDays {
    let mut days = records().soviet_days.iter().rev();
    let now = days.find(|it| it.from <= day);
    now.expect("they fly from the first day")
}

/// Which part of its aircraft a side still has, if it has lost so many over the front. As many as were really
/// lost by then are missing in the numbers already.
fn still_there(aircraft: usize, lost: usize, lost_in_the_war: usize, day: Day) -> f64 {
    let expected = lost_in_the_war as f64 * day.0 as f64 / DAYS as f64;
    let more = lost as f64 - expected;
    (1.0 - more / aircraft as f64).clamp(0.0, 1.0)
}

/// Whether a general with this Standing gets aircraft if so many of the day's are left. Below the middle, the
/// last ones are kept for others.
fn is_served(standing: i32, left: usize, today: usize) -> bool {
    let kept = 1.0 - standing as f32 / COMES_FIRST as f32;
    left as f32 >= kept * today as f32
}

/// Aircraft of one kind that came with a division. They fly for the whole corps, and stay with the division if it goes
/// to another one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Squadron {
    types: Mix,
    lost: usize,
    /// Those of the days before too, if more flew than a day has.
    flown_today: usize,
    /// The number of the airfield that they fly from and come back to.
    base: usize,
    moves: Option<bases::Move>,
}

impl Squadron {
    fn left(&self) -> usize {
        self.types.all()
    }
}

/// Whoever decides where the aircraft of a division fly: the general right above it.
fn corps_of(roll: &Roll) -> Option<&str> {
    roll.above.first().map(|it| it.leads.as_str())
}

/// Everything that flies over the front, for both sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct AirForce {
    random: SeededRandom,
    flights: Vec<Flight>,
    next_id: u32,
    airfields: Vec<Airfield>,
    /// Of each division, and each kind.
    squadrons: Vec<[Squadron; Aircraft::ALL.len()]>,
    /// Those of them that stand at another airfield than theirs.
    guests: Vec<Guests>,
    /// Those that go to another corps.
    sent: Vec<OnTheWay>,
    /// The corps of each division when the Sectors last met.
    corps: Vec<Option<String>>,
    /// The last day whose new aircraft have come.
    came_until: Option<u64>,
    /// What is still to come, and fighters that wait on the ground.
    planned: Vec<Planned>,
    /// Where bombs have fallen on the Soviets lately, and when.
    soviets_bombed: Vec<(Place, u64)>,
    /// Whether it was good to fly when the Sectors last met, and the last day on which the player was told.
    was_good: bool,
    told_on: Option<u64>,
    /// What waits for the player.
    requests: Vec<AirRequest>,
    /// Since midnight, the last one at the end.
    orders: Vec<AirOrder>,
    /// Of the Air Missions that ended lately, the last one at the end.
    reports: Vec<AirReport>,
    bombers_flown: usize,
    /// Of the Soviet aircraft that carry Supply: how many have flown today, and were lost since the War began.
    supply_flown: usize,
    supply_lost: usize,
    /// Since the War began, in the air and on the ground.
    finns_lost: usize,
    soviets_lost: usize,
}

impl AirForce {
    pub fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            flights: Vec::new(),
            next_id: 0,
            airfields: Airfield::all(),
            squadrons: Vec::new(),
            guests: Vec::new(),
            sent: Vec::new(),
            corps: Vec::new(),
            came_until: None,
            planned: Vec::new(),
            soviets_bombed: Vec::new(),
            was_good: false,
            told_on: None,
            requests: Vec::new(),
            orders: Vec::new(),
            reports: Vec::new(),
            bombers_flown: 0,
            supply_flown: 0,
            supply_lost: 0,
            finns_lost: 0,
            soviets_lost: 0,
        }
    }

    /// The Sectors meet: the air force hears who was shot down, flies what each corps has decided, and tells
    /// everyone what is in the air now.
    pub fn goes_on(&mut self, now: u64, sectors: &mut [&mut Sector], desk: &mut Desk) {
        // Whoever fell did so for the corps that had them then.
        for sector in sectors.iter_mut() {
            for (flight, aircraft) in std::mem::take(&mut sector.sky.shot_down) {
                self.loses(flight, aircraft, false);
            }
        }
        let corps = sectors
            .iter()
            .map(|it| corps_of(&it.roll).map(str::to_owned));
        let before = std::mem::replace(&mut self.corps, corps.collect());
        self.squadrons.resize(sectors.len(), Default::default());
        if now.is_multiple_of(DAY) {
            self.day_begins(Day::at(now.saturating_sub(1)));
        }
        self.bases_are_chosen(sectors);
        self.aircraft_change_hands(&before, sectors);
        self.aircraft_come(Day::at(now), sectors);
        self.flights_meet(now);
        self.airfields_go_on(now, sectors, desk);
        self.flights_end(now, sectors);
        self.guests_fly_back(now, sectors);
        self.guns_are_moved(now, sectors, desk);
        for (division, aircraft, to) in desk.takes_aircraft_moves() {
            if sectors
                .get(division)
                .is_some_and(|it| desk.commands(&it.roll))
            {
                self.moves(division, aircraft, to, now);
            }
        }
        if now.is_multiple_of(HOUR) {
            self.staffs_choose_bases(sectors, now);
        }
        self.moves_go_on(now, sectors);
        for id in desk.takes_what_is_called_off() {
            self.is_called_off(id, |division| desk.commands(&sectors[division].roll));
        }
        for plan in desk.takes_air_missions() {
            if let Some(division) = self.nearest(plan.at, sectors, |roll| desk.commands(roll)) {
                sectors[division].trace.acts_as_the_player();
                self.corps_sends(division, plan, sectors, now);
            }
        }
        self.plans_go_on(sectors, now);
        let waited = std::mem::take(&mut self.requests);
        for division in 0..sectors.len() {
            self.corps_answers(division, sectors, now);
        }
        if self.requests.iter().any(|it| !waited.contains(it)) {
            desk.hears(Alert::AirSupportAskedFor);
        }
        if now.is_multiple_of(THINKS_EVERY) {
            self.corps_think(sectors, now);
        }
        self.says_when_it_is_good(now, sectors, desk);
        if now.is_multiple_of(THINKS_EVERY) {
            self.soviets_drop_supplies(now, sectors);
        }
        self.soviets_set_out(now, sectors);
        if now.is_multiple_of(SOVIETS_PATROL_EVERY) {
            self.soviets_patrol(now, sectors);
        }
        for (division, sector) in sectors.iter_mut().enumerate() {
            sector.sky.knows_of(&self.flights);
            sector.aircraft_are_loaded(division);
        }
    }

    /// A Corps General who decides about aircraft hears once a day that it has become good to fly, if they want to.
    fn says_when_it_is_good(&mut self, now: u64, sectors: &[&mut Sector], desk: &mut Desk) {
        let its = sectors.iter().find(|it| desk.commands(&it.roll));
        let Some(sector) = its.filter(|it| it.has_its_aircraft_from_the_player()) else {
            return;
        };
        let is_good = FlyingWeather::is_good_now(sector.land, now);
        let day = now / DAY;
        if is_good && !self.was_good && self.told_on != Some(day) && desk.hears_of_flying_weather()
        {
            self.told_on = Some(day);
            desk.hears(Alert::GoodToFly);
        }
        self.was_good = is_good;
    }

    /// Whoever has landed or was shot down tells what they did everywhere on the front.
    fn flights_end(&mut self, now: u64, sectors: &[&mut Sector]) {
        self.reports.retain(|it| now < it.ended_at + IS_TOLD_FOR);
        let (over, flying): (Vec<_>, Vec<_>) = std::mem::take(&mut self.flights)
            .into_iter()
            .partition(|it| it.is_over(now));
        self.flights = flying;
        for flight in over {
            let Some(division) = flight.division else {
                continue;
            };
            self.stays_where_it_landed(&flight);
            let tells = || {
                let mut deeds = Deeds::default();
                for sector in sectors {
                    deeds.add(sector.sky.deeds_of(flight.id));
                }
                for side in [Side::Finns, Side::Soviets] {
                    deeds.to(side).cuts += flight.cuts[side as usize];
                }
                let enemy = deeds.to(flight.side.other());
                enemy.aircraft += flight.destroyed;
                enemy.craters += flight.craters;
                enemy.goods += flight.burnt as f32 * crate::airfields::LOAD;
                CrewsTell {
                    deeds,
                    has_fought: flight.has_fought,
                    shot_down: flight.shot_down,
                }
            };
            self.reports.push(AirReport {
                division,
                mission: flight.mission,
                at: flight.target,
                ended_at: now.min(flight.lands_at()),
                sent: flight.sent,
                came_back: flight.aircraft,
                escort_sent: flight.escort_sent,
                escort_came_back: flight.escort,
                types: flight.types_sent,
                told: (flight.all() > 0).then(tells),
            });
        }
    }

    /// What came of the Air Missions that ended in the last day, the last one at the end.
    pub fn reports(&self) -> &[AirReport] {
        &self.reports
    }

    fn day_begins(&mut self, ended: Day) {
        self.is_rested(ended);
        self.orders.clear();
        self.bombers_flown = 0;
        self.supply_flown = 0;
        self.airfields.iter_mut().for_each(Airfield::day_begins);
    }

    /// How many Finnish and how many Soviet aircraft have been shot down.
    pub fn lost(&self) -> (usize, usize) {
        (self.finns_lost, self.soviets_lost)
    }

    /// Some of this flight are shot down, or of the fighters that go along with it. Returns how many of them there were
    /// to lose.
    fn loses(&mut self, flight: u32, aircraft: usize, of_the_escort: bool) -> usize {
        let Some(flight) = self.flights.iter_mut().find(|it| it.id == flight) else {
            return 0;
        };
        let (left, kind) = if of_the_escort {
            (&mut flight.escort, Aircraft::Fighters)
        } else {
            (&mut flight.aircraft, flight.mission.aircraft())
        };
        let lost = aircraft.min(*left);
        *left -= lost;
        let (division, from) = (flight.division, flight.from);
        let types = flight.types.of_kind(kind).draws(lost, &mut self.random);
        flight.types -= types;
        match flight.side {
            Side::Finns => self.finns_lost += lost,
            Side::Soviets => self.soviets_lost += lost,
        }
        if flight.side == Side::Soviets && kind == Aircraft::Transports {
            self.supply_lost += lost;
        }
        let Some(division) = division else {
            return lost;
        };
        self.corps_loses(division, from, types);
        lost
    }

    /// These fighters of a Finnish flight are shot down.
    fn fighters_fall(&mut self, flight: usize, lost: Mix) {
        let flight = &mut self.flights[flight];
        if flight.mission.aircraft() == Aircraft::Fighters {
            flight.aircraft -= lost.all();
        } else {
            flight.escort -= lost.all();
        }
        flight.types -= lost;
        let (division, from) = (flight.division, flight.from);
        self.finns_lost += lost.all();
        if let Some(division) = division {
            self.corps_loses(division, from, lost);
        }
    }

    /// The corps of this division has these aircraft less, of those that fly from there.
    fn corps_loses(&mut self, division: usize, from: Place, lost: Mix) {
        let each = lost
            .each()
            .flat_map(|(model, many)| std::iter::repeat_n(model, many));
        for model in each {
            let kind = model.kind() as usize;
            let all = 0..self.squadrons.len();
            // The division may have gone to another corps since, and left nobody there.
            let most = all.max_by_key(|it| {
                let Squadron { types, base, .. } = self.squadrons[*it][kind];
                let is_from_there = self.airfields[base].place() == from;
                let is_an_ally = self.corps[*it] == self.corps[division];
                let left = types.of(model);
                (left > 0, is_an_ally, is_from_there, left)
            });
            let most = most.expect("the division itself is one");
            self.squadrons[most][kind].types -= Mix::only(model, 1);
            self.squadrons[most][kind].lost += 1;
        }
    }

    /// Every division of the same corps, with this one.
    fn allies(&self, division: usize) -> impl Iterator<Item = usize> {
        let all = 0..self.corps.len();
        all.filter(move |it| self.corps[*it] == self.corps[division])
    }

    /// The aircraft of this kind that the corps with this name has.
    pub fn fleet(&self, corps: &str, aircraft: Aircraft, now: u64) -> Fleet {
        let its = |division: usize| {
            self.corps
                .get(division)
                .is_some_and(|it| it.as_deref() == Some(corps))
        };
        let squadrons = self.squadrons.iter().enumerate();
        let squadrons = squadrons.filter(|(division, _)| its(*division));
        let mut fleet = Fleet::default();
        for (_, all) in squadrons {
            let squadron = all[aircraft as usize];
            fleet.types += squadron.types;
            fleet.lost += squadron.lost;
            fleet.flown += squadron.flown_today;
        }
        fleet.left = fleet.types.all();
        let own = self
            .flights
            .iter()
            .filter(|it| it.division.is_some_and(its));
        fleet.in_the_air = own.map(|it| it.of(aircraft)).sum();
        let guests = self.guests.iter();
        let guests = guests.filter(|it| it.model.kind() == aircraft && its(it.division));
        fleet.elsewhere = guests.map(|it| it.many).sum();
        let plans = || self.planned.iter().filter(|it| its(it.it.division));
        fleet.planned = plans().map(|it| it.of(aircraft)).sum();
        let today = plans().filter(|it| Day::at(it.from) == Day::at(now));
        let set_aside: usize = today.map(|it| it.of(aircraft)).sum();
        fleet.today = sorties_on(Day::at(now), aircraft, fleet.types);
        fleet.can_fly = fleet.today.saturating_sub(fleet.flown + set_aside);
        fleet
    }

    /// What waits for the answer of the player.
    pub fn requests(&self) -> &[AirRequest] {
        &self.requests
    }

    /// What every corps has decided since midnight, the last one at the end.
    pub fn orders(&self) -> &[AirOrder] {
        &self.orders
    }

    /// The bombs of either side that have landed since the Sectors met before this time cut every track they hit.
    pub fn bombs_cut(&mut self, now: u64, railways: &mut Railways) {
        let all = self.flights.iter_mut();
        for flight in all.filter(|it| it.has_just_bombed(now)) {
            let craters: Vec<Point> = flight.craters().collect();
            for side in railways.are_bombed(&craters) {
                flight.cuts[side as usize] += 1;
            }
            if flight.side == Side::Finns {
                self.soviets_bombed.push((flight.target, now));
            }
        }
    }

    /// The divisions that fight under a corps.
    fn open(&self, sectors: &[&mut Sector]) -> Vec<usize> {
        let fights = |it: &usize| sectors[*it].winner().is_none() && self.corps[*it].is_some();
        (0..sectors.len()).filter(fights).collect()
    }

    /// What a division that is no more has had stays with its corps, or goes to another one if that is gone too.
    /// A division that goes to another corps takes along only aircraft that stand where they belong. Whoever has those
    /// in the air or at another airfield gets them back.
    fn aircraft_change_hands(&mut self, before: &[Option<String>], sectors: &[&mut Sector]) {
        let open = self.open(sectors);
        let left = |it: &Self, division: usize| -> usize {
            it.squadrons[division].iter().map(Squadron::left).sum()
        };
        // All that is left of a corps goes to the same division.
        let Some(another) = open.iter().copied().min_by_key(|it| left(self, *it)) else {
            return;
        };
        let heir = |division: usize| {
            let corps = before.get(division)?.as_ref()?;
            let is_open = open.contains(&division);
            if is_open && self.corps[division].as_ref() == Some(corps) {
                return None;
            }
            let mut allies = open.iter().copied();
            let ally = allies.find(|it| self.corps[*it].as_ref() == Some(corps));
            // If the whole corps is gone, one of its divisions keeps all of its flights.
            let mut once_with_it = open.iter().copied();
            let keeper = once_with_it.find(|it| before.get(*it) == before.get(division));
            let heir = ally.or(keeper).unwrap_or(another);
            (heir != division).then_some(heir)
        };
        // Divisions can change places with each other, so all of them go at once.
        let heirs: Vec<Option<usize>> = (0..self.corps.len()).map(heir).collect();
        for flight in &mut self.flights {
            let Some(division) = flight.division else {
                continue;
            };
            let Some(heir) = heirs[division] else {
                continue;
            };
            flight.division = Some(heir);
            // What they fly today counts for whoever has sent them.
            for aircraft in Aircraft::ALL {
                let flown = &mut self.squadrons[division][aircraft as usize].flown_today;
                let stays = flight.of(aircraft).min(*flown);
                *flown -= stays;
                self.squadrons[heir][aircraft as usize].flown_today += stays;
            }
        }
        for guests in &mut self.guests {
            if let Some(heir) = heirs[guests.division] {
                guests.division = heir;
            }
        }
        for planned in &mut self.planned {
            if let Some(heir) = heirs[planned.it.division] {
                planned.it.division = heir;
            }
        }
        for model in AircraftType::ALL {
            let kind = model.kind() as usize;
            let had: Vec<usize> = self
                .squadrons
                .iter()
                .map(|it| it[kind].types.of(model))
                .collect();
            // What a corps has for sure, whoever else comes to it.
            let mut stay = had.clone();
            for (division, _) in heirs.iter().enumerate().filter(|(_, it)| it.is_some()) {
                stay[division] = 0;
            }
            for (division, heir) in heirs.iter().enumerate() {
                let Some(heir) = *heir else { continue };
                let goes_along = if open.contains(&division) {
                    let there: usize = self.allies(heir).map(|it| stay[it]).sum();
                    (there + had[division]).saturating_sub(self.away(heir, model.kind()).of(model))
                } else {
                    0
                };
                let stays = had[division].saturating_sub(goes_along);
                self.squadrons[division][kind].types -= Mix::only(model, stays);
                self.squadrons[heir][kind].types += Mix::only(model, stays);
                stay[heir] += stays;
            }
        }
    }

    /// New aircraft go to the divisions with the fewest for their companies, and so do those of a division that is
    /// under no corps.
    fn aircraft_come(&mut self, today: Day, sectors: &[&mut Sector]) {
        let open = self.open(sectors);
        if open.is_empty() {
            return;
        }
        for model in AircraftType::ALL {
            let kind = model.kind() as usize;
            let mut coming = model.come(self.came_until, today);
            for division in (0..sectors.len()).filter(|it| !open.contains(it)) {
                let types = &mut self.squadrons[division][kind].types;
                let goes = types.of(model);
                *types -= Mix::only(model, goes);
                coming += goes;
            }
            for _ in 0..coming {
                // Counting half of the new one too keeps the shares closest to the companies.
                let would_have = |it: usize| 2 * self.squadrons[it][kind].left() + 1;
                let companies = |it: usize| sectors[it].land().companies();
                let fewest = open.iter().copied().min_by(|a, b| {
                    let (one, other) = (
                        would_have(*a) * companies(*b),
                        would_have(*b) * companies(*a),
                    );
                    one.cmp(&other)
                });
                self.squadrons[fewest.expect("one is open")][kind].types += Mix::only(model, 1);
            }
        }
        self.came_until = Some(today.0);
    }

    /// A usual flight sets out.
    #[cfg(test)]
    fn has_left(
        &mut self,
        side: Side,
        mission: AirMission,
        target: Place,
        leaves_at: u64,
    ) -> Option<Flight> {
        let what = (side, mission, target);
        let flight = self.route(what, leaves_at, kind(side, mission).aircraft)?;
        Some(Flight {
            id: self.takes_off(flight),
            ..flight
        })
    }

    /// So many aircraft would fly there like this, or as many as an airfield has fuel and bombs for. Nobody does if
    /// no airfield can send anyone.
    fn route(
        &self,
        what: (Side, AirMission, Place),
        leaves_at: u64,
        aircraft: usize,
    ) -> Option<Flight> {
        let from = &self.airfields[self.airfield_to_leave(what.0, what.2, aircraft)?];
        let aircraft = aircraft.min(from.loads());
        Some(Flight {
            aircraft,
            sent: aircraft,
            ..Flight::new(0, what, leaves_at, from.place())
        })
    }

    /// Everyone in it is fuelled and loaded. Returns the number that the flight gets.
    fn takes_off(&mut self, flight: Flight) -> u32 {
        let mut all = self.airfields.iter_mut();
        let from = all.find(|it| it.place() == flight.from);
        from.expect("it leaves from one of them")
            .sends(flight.all());
        self.next_id += 1;
        self.next_id - 1
    }

    fn departs(&mut self, flight: Flight) {
        let id = self.takes_off(flight);
        self.flights.push(Flight { id, ..flight });
    }

    fn bombers_today(&self, day: Day) -> usize {
        let (now, lost) = (soviets_on(day), records().soviets_lost_in_the_war);
        on_day(
            day,
            now.bombers * still_there(now.aircraft, self.soviets_lost, lost, day),
        )
    }

    /// The division of those that is closest to a place.
    fn nearest(
        &self,
        at: Place,
        sectors: &[&mut Sector],
        is_one: impl Fn(&Roll) -> bool,
    ) -> Option<usize> {
        let all = (0..sectors.len()).filter(|it| is_one(&sectors[*it].roll));
        let away = |it: &usize| sectors[*it].middle_of(Side::Finns).distance(at.into());
        all.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// The corps answers whatever this division has asked for. The player has some time for it, but only while
    /// there is anything to decide.
    fn corps_answers(&mut self, division: usize, sectors: &mut [&mut Sector], now: u64) {
        let sector = &mut *sectors[division];
        let is_the_players = sector.has_its_aircraft_from_the_player();
        for asked in std::mem::take(&mut sector.sky.asked) {
            let answer = match asked.says {
                _ if !is_the_players => self.takes_up(
                    (division, asked.plan, true),
                    Some(asked.standing),
                    sector,
                    now,
                ),
                Some(says) => {
                    says.and_then(|plan| self.takes_up((division, plan, true), None, sector, now))
                }
                None => match self.could_go(division, asked.plan, sector, now) {
                    Err(refusal) => Err(refusal),
                    Ok(()) if now >= asked.asked_at + ANSWERS_WITHIN => Err(Refusal::CorpsRefuses),
                    Ok(()) => {
                        self.requests.push(AirRequest {
                            division,
                            plan: asked.plan,
                            asked_at: asked.asked_at,
                        });
                        sector.sky.asked.push(asked);
                        continue;
                    }
                },
            };
            let answer = AirAnswer {
                mission: asked.plan.mission,
                at: asked.plan.at,
                answered_at: now,
                answer,
            };
            self.orders.push(AirOrder {
                division,
                is_from_the_corps: false,
                answer,
            });
            sector.hears_from_the_air_force(answer);
        }
    }

    /// Whether the corps of this division has anyone to send now, or why not.
    fn could_go(
        &self,
        division: usize,
        plan: AirPlan,
        sector: &Sector,
        now: u64,
    ) -> Result<(), Refusal> {
        let corps = self.corps[division].as_deref().ok_or(Refusal::Lost)?;
        let weather = sector.land.weather(plan.at.into(), now);
        if plan.in_bad_weather == InBadWeather::StaysHome && !is_good_to_fly(weather) {
            return Err(Refusal::Weather);
        }
        self.fleet(corps, plan.mission.aircraft(), now).ready()?;
        Ok(())
    }

    /// The general of its corps sends aircraft to a place near this division, without having been asked.
    fn corps_sends(
        &mut self,
        division: usize,
        plan: AirPlan,
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let (mission, at) = (plan.mission, plan.at);
        let sector = &mut *sectors[division];
        let thing = Thing::Aircraft(mission, at);
        let id = sector.decides(Who::Above(0), What::AsksForAircraft(mission, at));
        sector.trace.is_because(thing, [id]);
        sector.trace.has_acted();
        let answer = AirAnswer {
            mission,
            at,
            answered_at: now,
            answer: self.takes_up((division, plan, false), None, sector, now),
        };
        self.orders.push(AirOrder {
            division,
            is_from_the_corps: true,
            answer,
        });
        sector.aircraft_are_decided_on(answer);
    }

    /// Whoever was planned doesn't go after all.
    fn stays_at_home(
        &mut self,
        PlannedMission {
            division,
            plan,
            was_asked_for,
            ..
        }: PlannedMission,
        refusal: Refusal,
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let answer = AirAnswer {
            mission: plan.mission,
            at: plan.at,
            answered_at: now,
            answer: Err(refusal),
        };
        self.is_refused(division, was_asked_for, answer, sectors);
    }

    fn is_refused(
        &mut self,
        division: usize,
        was_asked_for: bool,
        answer: AirAnswer,
        sectors: &mut [&mut Sector],
    ) {
        self.orders.push(AirOrder {
            division,
            is_from_the_corps: !was_asked_for,
            answer,
        });
        if was_asked_for {
            sectors[division].hears_from_the_air_force(answer);
        } else {
            sectors[division].aircraft_are_decided_on(answer);
        }
    }

    /// Every Corps General of the AI guards what the Soviets bomb, and then goes for their supplies.
    fn corps_think(&mut self, sectors: &mut [&mut Sector], now: u64) {
        for first in 0..sectors.len() {
            let its: Vec<usize> = self.allies(first).collect();
            let Some(corps) = self.corps[first].clone().filter(|_| its[0] == first) else {
                continue;
            };
            if !sectors[first].has_its_aircraft_from_the_player() {
                self.guards_what_is_bombed(&corps, &its, sectors, now);
                self.waits_on_the_ground(&corps, &its, sectors, now);
                self.goes_for_supplies(&corps, &its, sectors, now);
            }
        }
    }

    /// Fighters go to where the Soviets have bombed last, as long as half of them are kept for the divisions.
    fn guards_what_is_bombed(
        &mut self,
        corps: &str,
        its: &[usize],
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let fighters = self.fleet(corps, Aircraft::Fighters, now);
        let bombed = its
            .iter()
            .filter_map(|it| Some((*it, sectors[*it].sky.bombed?)));
        let bombed = bombed.filter(|(_, (_, at))| now < at + BOMBED_LATELY);
        let last = bombed.max_by_key(|(_, (_, at))| *at);
        if let Some((division, (at, _))) = last
            && fighters.is_idle()
            && 2 * fighters.can_fly > fighters.today
            && is_flown_in(sectors[division].land, at, now)
        {
            let sector = &mut *sectors[division];
            sector
                .trace
                .acts_on(sector.trace.why(Thing::Bombed(Side::Finns)));
            let plan = AirPlan::usual(AirMission::Patrol, at);
            self.corps_sends(division, plan, sectors, now);
        }
    }

    /// A corps with many fighters keeps some ready on the ground, for whoever comes to where its supplies do.
    fn waits_on_the_ground(
        &mut self,
        corps: &str,
        its: &[usize],
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let fighters = self.fleet(corps, Aircraft::Fighters, now);
        let held = its.iter().flat_map(|it| {
            let held = sectors[*it].holders.each();
            held.map(move |(point, side)| (*it, point, side))
        });
        let mut own = held.filter(|(_, it, side)| *side == Side::Finns && it.brings_supplies());
        let first = own.next().map(|(it, point, _)| (it, point.place));
        drop(own);
        let Some((division, at)) = first else {
            return;
        };
        let plan = AirPlan::usual(AirMission::Interception, at);
        if fighters.planned == 0
            && 2 * fighters.can_fly > fighters.today
            && fighters.can_fly >= 2 * plan.aircraft
            && is_flown_in(sectors[division].land, plan.at, now)
        {
            let sector = &mut *sectors[division];
            sector.trace.acts_on(sector.trace.why(Thing::Day));
            self.corps_sends(division, plan, sectors, now);
        }
    }

    /// Bombers that no division has asked for go for a place that brings the Soviets supplies.
    fn goes_for_supplies(
        &mut self,
        corps: &str,
        its: &[usize],
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let bombers = self.fleet(corps, Aircraft::Bombers, now);
        if !bombers.is_idle() || daylight_gone(sectors[its[0]].land, now) < GOES_FOR_THE_REAR_FROM {
            return;
        }
        let held = its.iter().flat_map(|it| {
            let held = sectors[*it].holders.each();
            held.map(move |(point, side)| (*it, point, side))
        });
        let rear =
            held.filter(|(_, point, side)| *side == Side::Soviets && point.brings_supplies());
        let rear: Vec<(usize, Place)> = rear.map(|(it, point, _)| (it, point.place)).collect();
        let Some(last) = rear.len().checked_sub(1) else {
            return;
        };
        let (division, at) = rear[self.random.whole_between(0, last as u64) as usize];
        if is_flown_in(sectors[division].land, at, now) {
            let fighters = self.fleet(corps, Aircraft::Fighters, now);
            let sector = &mut *sectors[division];
            sector.trace.acts_on(sector.trace.why(Thing::Day));
            // All of them go, with a part of the fighters that no division is kept waiting for.
            let plan = AirPlan {
                aircraft: bombers.can_fly,
                escort: if 2 * fighters.can_fly > fighters.today {
                    fighters.can_fly / 2
                } else {
                    0
                },
                ..AirPlan::usual(AirMission::Interdiction, at)
            };
            self.corps_sends(division, plan, sectors, now);
        }
    }

    /// Finns who meet Soviet aircraft for the first time fight them, if there are any fighters. Those of the other side
    /// get at the bombers only if there are more of them than go along with those.
    fn flights_meet(&mut self, now: u64) {
        for finns in 0..self.flights.len() {
            let ours = self.flights[finns];
            let Some(at) = ours
                .is_at(now)
                .filter(|_| ours.side == Side::Finns && !ours.has_fought)
            else {
                continue;
            };
            let fighters = ours.of(Aircraft::Fighters);
            let is_met = |it: &Flight| {
                it.side == Side::Soviets
                    && it.all() > 0
                    && fighters + it.of(Aircraft::Fighters) > 0
                    && it
                        .is_at(now)
                        .is_some_and(|there| there.distance(at) <= MEET_WITHIN)
            };
            let Some(met) = self.flights.iter().position(is_met) else {
                continue;
            };
            let theirs = self.flights[met];
            self.flights[finns].has_fought = true;
            let sees = ours.sees().min(theirs.sees());
            let of_them = |random: &mut SeededRandom, all: usize, chance: f32| {
                (0..all).filter(|_| random.chance(chance * sees)).count()
            };
            let records = records();
            let (mut shot_down, mut lost) = (0, Mix::default());
            for (model, many) in ours.types.of_kind(Aircraft::Fighters).each() {
                let (shoots, falls) = model.fights();
                let each = shoots / records.fighters_for_each_kill;
                shot_down += of_them(&mut self.random, many, each);
                let each = falls / records.finns_for_each_loss;
                lost += Mix::only(model, of_them(&mut self.random, many, each));
            }
            self.flights[finns].shot_down = self.loses(theirs.id, shot_down, false);
            self.fighters_fall(finns, lost);
            let hunters = theirs.of(Aircraft::Fighters);
            if ours.mission.aircraft() != Aircraft::Fighters && hunters > 0 {
                let get_through = hunters.saturating_sub(fighters) as f32 / hunters as f32;
                let each = get_through / records.bombers_for_each_loss;
                let lost = of_them(&mut self.random, ours.aircraft, each);
                self.loses(ours.id, lost, false);
            }
        }
    }

    /// Soviet fighters wait over places where bombs have fallen lately, and over others that their supplies come
    /// through.
    fn soviets_patrol(&mut self, now: u64, sectors: &[&mut Sector]) {
        self.soviets_bombed
            .retain(|(_, at)| now < at + SOVIETS_GUARD_FOR);
        let open = sectors.iter().filter(|it| wanted(it) > 0);
        let held = open.flat_map(|it| {
            it.holders
                .each()
                .map(|(point, side)| (it.land, point, side))
        });
        let rear = held.filter(|(_, it, side)| *side == Side::Soviets && it.brings_supplies());
        let rear: Vec<(Land, Place)> = rear.map(|(land, point, _)| (land, point.place)).collect();
        let Some(last) = rear.len().checked_sub(1) else {
            return;
        };
        for number in 0..SOVIET_PATROLS {
            let (land, any) = rear[self.random.whole_between(0, last as u64) as usize];
            let bombed = self.soviets_bombed.iter().rev().nth(number);
            let target = bombed.map_or(any, |(place, _)| *place);
            let patrol = (Side::Soviets, AirMission::Patrol, target);
            let Some(flight) = self.route(patrol, now, kind(patrol.0, patrol.1).aircraft) else {
                return;
            };
            if is_flown_in(land, target, flight.arrives_at()) {
                let weather = land.weather(target.into(), flight.arrives_at());
                let chance = (100.0 * chance_in(weather, false)) as u32;
                self.departs(Flight { chance, ..flight });
            }
        }
    }

    /// Soviet bombers bring Supply to those who are surrounded, first to those who lack the most, as long as some
    /// haven't flown today.
    pub(crate) fn soviets_drop_supplies(&mut self, now: u64, sectors: &[&mut Sector]) {
        let all = &records().soviet_supply_aircraft;
        let come = all.come.iter().filter(|it| it.from <= Day::at(now));
        let left = come.map(|it| it.aircraft).sum::<usize>();
        let left = left.saturating_sub(self.supply_lost);
        let today = on_day(Day::at(now), all.sorties_a_day * left as f64);
        let is_served = |division: usize| {
            let mut flights = self.flights.iter();
            flights.any(|it| it.side == Side::Soviets && it.supplies == Some(division))
        };
        let wanted = sectors.iter().enumerate();
        let wanted = wanted.filter(|(division, _)| !is_served(*division));
        let mut wanted: Vec<_> = wanted
            .filter_map(|(division, it)| Some((division, it.wants_from_the_air(Side::Soviets)?)))
            .collect();
        wanted.sort_by(|(_, a), (_, b)| b.1.total_cmp(&a.1));
        for (division, (at, kg)) in wanted {
            let each = records().kinds.transports.load_kg;
            let aircraft =
                ((kg / each).ceil() as usize).min(today.saturating_sub(self.supply_flown));
            if aircraft == 0 {
                continue;
            }
            let what = (Side::Soviets, AirMission::SupplyDrop, at);
            let Some(flight) = self.route(what, now, aircraft) else {
                return;
            };
            let sector = &sectors[division];
            if !is_flown_in(sector.land, at, flight.arrives_at()) {
                continue;
            }
            self.supply_flown += flight.aircraft;
            self.bombers_flown += flight.aircraft;
            let weather = sector.land.weather(at.into(), flight.arrives_at());
            self.departs(Flight {
                supplies: Some(division),
                height: sector.height_for_a_drop(Side::Soviets),
                chance: (100.0 * chance_in(weather, false)) as u32,
                ..flight
            });
        }
    }

    /// The Soviets spread the flights of a day over its light, and fly most where they attack.
    fn soviets_set_out(&mut self, now: u64, sectors: &[&mut Sector]) {
        let today = self.bombers_today(Day::at(now));
        let size = records().kinds.bombers.aircraft;
        let Some(land) = sectors.first().map(|it| it.land) else {
            return;
        };
        while self.bombers_flown + size <= (today as f32 * daylight_gone(land, now)) as usize {
            let weights: Vec<u64> = sectors.iter().map(|sector| wanted(sector)).collect();
            let all: u64 = weights.iter().sum();
            if all == 0 {
                return;
            }
            let mut picked = self.random.whole_between(1, all);
            let to = weights.iter().position(|weight| {
                let is_it = picked <= *weight;
                picked = picked.saturating_sub(*weight);
                is_it
            });
            let sector = &sectors[to.expect("one of them is picked")];
            let picked = self.soviets_pick(sector, now);
            // A larger raid needs bombers that are due to fly by now.
            let due = (today as f32 * daylight_gone(land, now)) as usize - self.bombers_flown;
            let nines = if picked.is_some_and(|(mission, _)| mission == AirMission::Interdiction) {
                self.random.whole_between(1, NINES) as usize
            } else {
                1
            };
            let aircraft = size * nines.min(due / size);
            self.bombers_flown += aircraft;
            let Some((mission, target)) = picked else {
                continue;
            };
            let raid = (Side::Soviets, mission, target);
            let Some(flight) = self.route(raid, now, aircraft) else {
                return;
            };
            if is_flown_in(sector.land, target, flight.arrives_at()) {
                let weather = sector.land.weather(target.into(), flight.arrives_at());
                let aims_at = Target::of(sector.land, AirPlan::usual(mission, target));
                self.departs(Flight {
                    aims_at,
                    reach: reach_of(Side::Soviets, mission, aims_at) as u32,
                    chance: (100.0 * chance_in(weather, false)) as u32,
                    ..flight
                });
            }
        }
    }

    /// Finns whom the Soviet commander knows of, or a place that Finnish supplies come through. Sometimes an airfield.
    fn soviets_pick(&mut self, sector: &Sector, now: u64) -> Option<(AirMission, Place)> {
        if self.random.chance(GO_FOR_AN_AIRFIELD) {
            let at = sector.middle_of(Side::Finns);
            let airfield = self.open_airfield(Side::Finns, at)?;
            return Some((AirMission::AirfieldAttack, airfield.place()));
        }
        let line: Vec<Place> = sector.army.knows_of_finns_at(now).collect();
        let held = sector.holders.each();
        let held = held.filter(|(point, side)| *side == Side::Finns && point.brings_supplies());
        let rear: Vec<Place> = held.map(|(point, _)| point.place).collect();
        let goes_for_the_line = self.random.chance(GO_FOR_THE_LINE);
        let (mission, all) = if rear.is_empty() || goes_for_the_line && !line.is_empty() {
            (AirMission::CloseSupport, line)
        } else {
            (AirMission::Interdiction, rear)
        };
        let last = all.len().checked_sub(1)?;
        let picked = all[self.random.whole_between(0, last as u64) as usize];
        Some((mission, picked))
    }
}

/// Whether the AI of either side sends anyone to this place to be there then: by day and in good weather.
pub(crate) fn is_flown_in(land: Land, at: Place, then: u64) -> bool {
    !land.is_dark(then) && is_good_to_fly(land.weather(at.into(), then))
}

/// What happens at the airfields.
impl AirForce {
    pub fn airfields(&self) -> &[Airfield] {
        &self.airfields
    }

    /// The airfield of this side that is closest to there and open.
    fn open_airfield(&self, side: Side, to: Point) -> Option<&Airfield> {
        let all = self.airfields.iter();
        let open = all.filter(|it| it.side() == side && it.is_open());
        open.min_by(|a, b| a.at().distance(to).total_cmp(&b.at().distance(to)))
    }

    /// The number of the closest one that has fuel and bombs for so many aircraft as well, or for most of them if none
    /// has enough.
    fn airfield_to_leave(&self, side: Side, to: Place, aircraft: usize) -> Option<usize> {
        let away = |it: &usize| self.airfields[*it].at().distance(to.into());
        let sends = |it: &usize| self.airfields[*it].loads().min(aircraft);
        let all = (0..self.airfields.len()).filter(|it| {
            let airfield = &self.airfields[*it];
            airfield.side() == side && airfield.can_send(1)
        });
        all.min_by(|a, b| {
            let most = sends(b).cmp(&sends(a));
            most.then(away(a).total_cmp(&away(b)))
        })
    }

    /// How many aircraft the Soviets have on the ground at one of their airfields. All of them have as many, without
    /// those who are in the air and those who were destroyed there today.
    fn soviets_parked(&self, number: usize, now: u64) -> usize {
        let day = Day::at(now);
        let airfield = &self.airfields[number];
        let today = soviets_on(day).aircraft;
        let all = self
            .airfields
            .iter()
            .filter(|it| it.side() == Side::Soviets);
        let (share, destroyed) =
            all.fold((0, 0), |(all, lost), it| (all + 1, lost + it.destroyed()));
        let before = self.soviets_lost - destroyed;
        let left = still_there(today, before, records().soviets_lost_in_the_war, day);
        let flies = |it: &&Flight| {
            it.side == Side::Soviets
                && it.from == airfield.place()
                && it.leaves_at <= now
                && !it.is_over(now)
        };
        let flying: usize = self.flights.iter().filter(flies).map(Flight::all).sum();
        let own = (today as f64 * left) as usize / share;
        own.saturating_sub(airfield.destroyed() + flying)
    }

    /// A minute goes by at every airfield: bombs land, guns fire, crews work, and flights turn to another one if
    /// theirs has closed.
    fn airfields_go_on(&mut self, now: u64, sectors: &mut [&mut Sector], desk: &mut Desk) {
        let Some(land) = sectors.first().map(|it| it.land) else {
            return;
        };
        for number in 0..self.airfields.len() {
            let (side, at) = (self.airfields[number].side(), self.airfields[number].at());
            let was_open = self.airfields[number].is_open();
            let parked = match side {
                Side::Finns => self.parked_at(number, now).iter().map(|it| it.many).sum(),
                Side::Soviets => self.soviets_parked(number, now),
            };
            self.airfields[number].has_parked(parked);
            self.airfield_fires(number, now, sectors);
            let destroyed = self.airfields[number].destroyed();
            self.airfield_is_bombed(number, now, sectors, desk);
            if side == Side::Finns && self.airfields[number].destroyed() > destroyed {
                for (flight, why) in self.fewer_leave(now) {
                    self.cannot_leave(flight, why, sectors, now);
                }
            }
            let is_close = |it: Point| it.is_within(ENEMIES_WITHIN, at);
            let enemies = sectors.iter().any(|sector| match side {
                Side::Finns => {
                    let mut groups = sector.army.groups.iter();
                    groups.any(|it| it.is_there() && !it.is_retreating() && is_close(it.at))
                }
                Side::Soviets => {
                    let mut platoons = sector.units.iter().flat_map(crate::Unit::platoons);
                    platoons.any(|it| it.men > 0 && !it.flees && is_close(it.at))
                }
            });
            let had_craters = self.airfields[number].craters() > 0;
            self.airfields[number].goes_on(now, land, &self.flights, enemies);
            let airfield = &self.airfields[number];
            if had_craters && airfield.craters() == 0 && side == Side::Finns {
                let place = airfield.place();
                let sector = &mut *sectors[closest(sectors, at)];
                let why = sector.trace.is_over(Thing::Airfield(number));
                sector.happens(Who::Above(0), What::AirfieldIsRepaired(place), why);
            }
            if was_open && !self.airfields[number].is_open() {
                for flight in self.flights_turn_elsewhere(number, now) {
                    self.cannot_leave(flight, Refusal::NoAirfield, sectors, now);
                }
            }
        }
    }

    /// Others of their corps at the same airfield take the place of aircraft that were destroyed while they waited for
    /// their takeoff. If there are none, fewer leave, the last flight first. Returns those that nobody is left for, and
    /// why.
    fn fewer_leave(&mut self, now: u64) -> Vec<(Flight, Refusal)> {
        let mut stay = Vec::new();
        for first in 0..self.squadrons.len() {
            if self.allies(first).next() != Some(first) {
                continue;
            }
            for (base, aircraft) in
                (0..self.airfields.len()).flat_map(|base| Aircraft::ALL.map(|it| (base, it)))
            {
                let left = self.belong_to(first, aircraft, base);
                loop {
                    let corps = self.corps[first].as_deref();
                    let missing = self.flying_from(corps, aircraft, base).without(left);
                    let mut missing = missing.each().filter_map(|(model, _)| {
                        Some((model, self.last_to_leave(first, model, base, now)?))
                    });
                    let Some((model, index)) = missing.next() else {
                        break;
                    };
                    let spare = self.on_the_ground(corps, aircraft, (base, left), |_| true);
                    if let Some((other, _)) = spare.each().next() {
                        self.flights[index].trades(model, other);
                        continue;
                    }
                    let why = if left.all() == 0 {
                        Refusal::Lost
                    } else {
                        self.why_all_are_away(self.corps[first].as_deref(), aircraft, base)
                    };
                    stay.extend(self.one_stays(index, model).map(|it| (it, why)));
                }
            }
        }
        stay
    }

    /// The flight with these aircraft of the division's corps that leaves last from this airfield, if any still waits.
    fn last_to_leave(
        &self,
        division: usize,
        model: AircraftType,
        base: usize,
        now: u64,
    ) -> Option<usize> {
        let from = self.airfields[base].place();
        let is_ours = |it: usize| self.corps[it] == self.corps[division];
        let waits = |it: &Flight| {
            it.from == from
                && now < it.leaves_at
                && it.types.of(model) > 0
                && it.division.is_some_and(is_ours)
        };
        let waiting = (0..self.flights.len()).filter(|it| waits(&self.flights[*it]));
        waiting.max_by_key(|it| (self.flights[*it].leaves_at, self.flights[*it].id))
    }

    /// One of these aircraft doesn't leave with its flight. Returns the flight if nobody is left to carry it out.
    fn one_stays(&mut self, index: usize, model: AircraftType) -> Option<Flight> {
        let before = self.flights[index];
        let mut after = before;
        after.types -= Mix::only(model, 1);
        after.types_sent -= Mix::only(model, 1);
        if before.mission.aircraft() == model.kind() {
            (after.aircraft, after.sent) = (after.aircraft - 1, after.sent - 1);
        } else {
            (after.escort, after.escort_sent) = (after.escort - 1, after.escort_sent - 1);
        }
        if after.aircraft > 0 {
            self.flights[index] = after;
            self.does_not_fly(before, after);
            return None;
        }
        self.does_not_fly(before, Flight { escort: 0, ..after });
        self.flights.remove(index);
        Some(before)
    }

    /// Only these of the flight still leave. The others haven't flown today, and their fuel and bombs stay here.
    fn does_not_fly(&mut self, before: Flight, after: Flight) {
        let mut airfields = self.airfields.iter_mut();
        let airfield = airfields.find(|it| it.place() == before.from);
        let airfield = airfield.expect("every flight leaves from an airfield");
        airfield.unloads(before.all() - after.all());
        self.have_not_flown(before, after);
    }

    fn have_not_flown(&mut self, before: Flight, after: Flight) {
        let Some(division) = before.division else {
            return;
        };
        for aircraft in Aircraft::ALL {
            let flown = &mut self.squadrons[division][aircraft as usize].flown_today;
            *flown = flown.saturating_sub(before.of(aircraft) - after.of(aircraft));
        }
    }

    /// This flight stays on the ground, because no airfield can send it or its aircraft were destroyed.
    fn cannot_leave(
        &mut self,
        flight: Flight,
        why: Refusal,
        sectors: &mut [&mut Sector],
        now: u64,
    ) {
        let Some(division) = flight.division else {
            return;
        };
        let answer = AirAnswer {
            mission: flight.mission,
            at: flight.target,
            answered_at: now,
            answer: Err(why),
        };
        self.is_refused(division, flight.was_asked_for, answer, sectors);
    }

    fn airfield_fires(&mut self, number: usize, now: u64, sectors: &mut [&mut Sector]) {
        for index in 0..self.flights.len() {
            let flight = self.flights[index];
            let airfield = &mut self.airfields[number];
            let fallen = airfield.fires_at(&flight, now, &mut self.random);
            let (side, at) = (airfield.side(), airfield.at());
            if self.loses(flight.id, fallen, false) > 0 {
                let sector = &mut *sectors[closest(sectors, at)];
                let why = sector.why_it_flies(flight);
                let what = What::ShootsDownAircraft(flight.side);
                for _ in 0..fallen {
                    sector.happens(Sector::staff_of(side), what, why.clone());
                }
            }
        }
    }

    fn airfield_is_bombed(
        &mut self,
        number: usize,
        now: u64,
        sectors: &mut [&mut Sector],
        desk: &mut Desk,
    ) {
        for index in 0..self.flights.len() {
            let flight = self.flights[index];
            if !flight.has_just_bombed(now) {
                continue;
            }
            let bombs: Vec<Point> = flight.craters().collect();
            let airfield = &mut self.airfields[number];
            let side = airfield.side();
            let raid = airfield.is_bombed(&bombs, now, &mut self.random);
            if raid == Raid::default() {
                continue;
            }
            let (place, at) = (airfield.place(), airfield.at());
            self.flights[index].destroyed += raid.aircraft;
            self.flights[index].craters += raid.craters;
            self.flights[index].burnt += raid.loads;
            match side {
                Side::Finns => {
                    let parked = self.parked_at(number, now);
                    self.finns_lose_on_the_ground(raid.aircraft, parked);
                }
                Side::Soviets => self.soviets_lost += raid.aircraft,
            }
            let sector = &mut *sectors[closest(sectors, at)];
            let why = [sector.drops_bombs(flight)];
            let what = What::AirfieldIsBombed {
                side,
                at: place,
                craters: raid.craters,
                aircraft: raid.aircraft,
                loads: raid.loads,
            };
            let who = match side {
                Side::Finns => Who::Above(0),
                Side::Soviets => Who::SovietCommander,
            };
            let id = sector.happens(who, what, why);
            if side == Side::Finns {
                sector.trace.is_also_because(Thing::Airfield(number), id);
                desk.hears(Alert::AirfieldBombed);
            }
        }
    }

    /// So many of those who stand there are destroyed, each as likely as any other.
    fn finns_lose_on_the_ground(&mut self, lost: usize, mut parked: Vec<Parked>) {
        for _ in 0..lost {
            let all: usize = parked.iter().map(|it| it.many).sum();
            let mut picked = self.random.whole_between(1, all as u64) as usize;
            let its = parked.iter_mut().find(|it| {
                let is_it = picked <= it.many;
                picked = picked.saturating_sub(it.many);
                is_it
            });
            self.one_is_destroyed(its.expect("no more are lost than stood there"));
            self.finns_lost += 1;
        }
        self.guests.retain(|it| it.many > 0);
    }

    /// Whoever wanted to land here goes to the closest one that is open. If none is, they land here beside the craters.
    /// Soviets who haven't left yet do so from another one that can send all of them. Finns can't leave the one where
    /// they stand. Returns those who can't go at all.
    fn flights_turn_elsewhere(&mut self, closed: usize, now: u64) -> Vec<Flight> {
        let (side, place) = (
            self.airfields[closed].side(),
            self.airfields[closed].place(),
        );
        let waits = |it: &Flight| it.side == side && it.from == place && now < it.leaves_at;
        let (waiting, left): (Vec<_>, Vec<_>) = std::mem::take(&mut self.flights)
            .into_iter()
            .partition(waits);
        self.flights = left;
        for index in 0..self.flights.len() {
            let flight = self.flights[index];
            if flight.side != side || flight.home != place {
                continue;
            }
            let here = flight.is_at(now).unwrap_or_else(|| place.into());
            if let Some(another) = self.open_airfield(side, here) {
                let another = another.place();
                self.flights[index].lands_elsewhere(another, now);
            }
        }
        let mut stay = Vec::new();
        for flight in waiting {
            self.airfields[closed].unloads(flight.all());
            let another = self.airfield_to_leave(side, flight.target, flight.all());
            let another = another
                .filter(|it| side == Side::Soviets && self.airfields[*it].can_send(flight.all()));
            if let Some(another) = another {
                let from = self.airfields[another].place();
                self.airfields[another].sends(flight.all());
                self.flights.push(Flight {
                    from,
                    home: from,
                    ..flight
                });
                continue;
            }
            let nobody = Flight {
                aircraft: 0,
                escort: 0,
                ..flight
            };
            self.have_not_flown(flight, nobody);
            stay.push(flight);
        }
        stay
    }

    /// Guns set out for where the Corps General wants them.
    fn guns_are_moved(&mut self, now: u64, sectors: &mut [&mut Sector], desk: &mut Desk) {
        for (from, number, to) in desk.takes_gun_moves() {
            let place = |it: GunsAt, all: &[Airfield]| match it {
                GunsAt::Division(division) => {
                    let sector = sectors.get(division)?;
                    let is_own = desk.commands(&sector.roll);
                    is_own.then(|| Point::from(sector.land.ground.headquarters))
                }
                GunsAt::Airfield(airfield) => {
                    let airfield = all.get(airfield)?;
                    (airfield.side() == Side::Finns).then(|| airfield.at())
                }
            };
            let Some(goal) = place(to, &self.airfields).filter(|_| from != to) else {
                continue;
            };
            let Some(mut start) = place(from, &self.airfields) else {
                continue;
            };
            let flak = match from {
                GunsAt::Division(division) => {
                    let Some((flak, at)) = sectors[division].gives_guns(number) else {
                        continue;
                    };
                    start = at;
                    flak
                }
                GunsAt::Airfield(airfield) => {
                    let Some(flak) = self.airfields[airfield].gives_guns(number, now) else {
                        continue;
                    };
                    flak
                }
            };
            let (place, sector) = match to {
                GunsAt::Division(division) => {
                    let metres = start.distance(goal);
                    let flak = flak.on_the_way(Emplacement::Headquarters, metres, now);
                    sectors[division].sky.flak.push(flak);
                    (Place::from(goal), division)
                }
                GunsAt::Airfield(airfield) => {
                    self.airfields[airfield].gets_guns(flak, start, now);
                    (Place::from(goal), closest(sectors, goal))
                }
            };
            let sector = &mut *sectors[sector];
            sector.trace.acts_as_the_player();
            sector.decides(Who::Above(0), What::MovesGuns(flak.mm, place));
            sector.trace.has_acted();
        }
    }
}

/// Where anti-aircraft guns are that someone moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GunsAt {
    Division(usize),
    Airfield(usize),
}

/// The division whose men are closest to there.
fn closest(sectors: &[&mut Sector], at: Point) -> usize {
    let away = |it: &usize| sectors[*it].middle_of(Side::Finns).distance(at);
    let nearest = (0..sectors.len()).min_by(|a, b| away(a).total_cmp(&away(b)));
    nearest.expect("there are some")
}

/// How much the Soviets want to fly here, compared with elsewhere.
fn wanted(sector: &Sector) -> u64 {
    if sector.winner().is_some() || sector.army.standing() == 0 {
        return 0;
    }
    match sector.soviet_effort() {
        Effort::Main => 4,
        Effort::Attack => 2,
        Effort::Hold | Effort::GoBack => 1,
    }
}

#[cfg(test)]
impl AirForce {
    pub(crate) fn soviet_supply_flights(&self) -> Vec<Flight> {
        let flights = self.flights.iter().copied();
        flights.filter(|it| it.supplies.is_some()).collect()
    }

    /// How many aircraft with Supply the Soviets have on this day without losses, and what each carries.
    pub(crate) fn soviet_supply_aircraft(day: Day) -> (usize, f32) {
        let come = records().soviet_supply_aircraft.come.iter();
        let come = come.filter(|it| it.from <= day).map(|it| it.aircraft);
        (come.sum(), records().kinds.transports.load_kg)
    }

    /// When Soviets with Supply would be here if they left now.
    pub(crate) fn would_drop_at(&self, at: Place, now: u64) -> u64 {
        let what = (Side::Soviets, AirMission::SupplyDrop, at);
        let flight = self.route(what, now, 1);
        flight.expect("the Soviets have airfields").arrives_at()
    }

    /// Where the bombs have landed that can cut railways now.
    pub(crate) fn craters(&self, now: u64) -> Vec<Point> {
        let all = self.flights.iter().filter(|it| it.has_just_bombed(now));
        all.flat_map(Flight::craters).collect()
    }

    /// Bombers that have just dropped everything here. Finnish ones fly for the first division.
    pub(crate) fn have_just_bombed(&mut self, side: Side, target: Place, now: u64) {
        let flight = self
            .has_left(side, AirMission::CloseSupport, target, 0)
            .unwrap();
        let leaves_at = now - flight.arrives_at() - flight.bombs_fall_for();
        self.flights.push(Flight {
            leaves_at,
            division: (side == Side::Finns).then_some(0),
            ..flight
        });
    }

    /// Every flight that is down by then tells what it did, without what the Sectors know.
    pub(crate) fn have_landed(&mut self, now: u64) {
        self.flights_end(now, &[]);
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::day::HOUR;
    use crate::{CorpsCommand, Sent};

    fn a_mission() -> impl Strategy<Value = AirMission> {
        prop::sample::select(AirMission::ALL.to_vec())
    }

    /// One that sets out without waiting for anyone to come.
    fn a_mission_at_once() -> impl Strategy<Value = AirMission> {
        a_mission().prop_filter("it waits", |it| *it != AirMission::Interception)
    }

    pub(super) fn a_fighter() -> impl Strategy<Value = AircraftType> {
        prop::sample::select(AircraftType::of(Aircraft::Fighters).collect::<Vec<_>>())
    }

    fn a_post() -> impl Strategy<Value = GunsAt> {
        prop_oneof![
            (0..40_usize).prop_map(GunsAt::Division),
            (0..9_usize).prop_map(GunsAt::Airfield)
        ]
    }

    fn a_side() -> impl Strategy<Value = Side> {
        prop_oneof![Just(Side::Finns), Just(Side::Soviets)]
    }

    pub(super) fn a_place() -> impl Strategy<Value = Place> {
        let all = (15_000..250_000_i32, 10_000..1_080_000_i32);
        all.prop_map(|(east, north)| Place { east, north })
    }

    fn a_flight() -> impl Strategy<Value = Flight> {
        (a_side(), a_mission(), a_place(), 0..DAY).prop_map(|(side, mission, target, leaves_at)| {
            AirForce::new(0)
                .has_left(side, mission, target, leaves_at)
                .unwrap()
        })
    }

    /// Any number of aircraft that see well or badly and aim at something small or large.
    fn a_raid() -> impl Strategy<Value = Flight> {
        (a_flight(), 1..90_usize, 0..=100_u32, 50..2_000_u32).prop_map(
            |(flight, aircraft, chance, reach)| Flight {
                aircraft,
                sent: aircraft,
                chance,
                reach,
                ..flight
            },
        )
    }

    /// In the winter of a war, or in calm and clear weather.
    pub(super) fn front(seed: u64, in_a_war: bool) -> Vec<Sector> {
        let lands = Land::on_the_first_day().iter();
        let lands = lands.map(|land| {
            if in_a_war {
                land.in_the_winter_of(seed)
            } else {
                *land
            }
        });
        lands.map(|land| Sector::at(land, seed)).collect()
    }

    /// The player commands no corps.
    fn meets(force: &mut AirForce, now: u64, sectors: &mut [Sector]) {
        meets_with(&mut Desk::new(0), force, now, sectors);
    }

    pub(super) fn meets_with(
        desk: &mut Desk,
        force: &mut AirForce,
        now: u64,
        sectors: &mut [Sector],
    ) {
        let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
        force.goes_on(now, &mut all, desk);
    }

    /// The player commands the corps of this division.
    pub(super) fn leads_the_corps_of(division: usize, sectors: &mut [Sector]) -> Desk {
        let corps = sectors[division].roll.above[0].leads.clone();
        let mut desk = Desk::new(0);
        desk.is_led(Some(corps), &mut sectors.iter_mut().collect::<Vec<_>>());
        desk
    }

    pub(super) fn air_is_automatic(sectors: &mut [Sector], is_automatic: bool) {
        for sector in sectors {
            let mut automation = crate::Automation::default();
            automation.leaves_the_air_to_the_staffs(is_automatic);
            sector.is_automated_as(&automation, sector.number);
        }
    }

    /// The numbers of the divisions that have a corps above them.
    fn in_a_corps(sectors: &[Sector]) -> Vec<usize> {
        let all = 0..sectors.len();
        all.filter(|it| sectors[*it].roll.above.len() > 1).collect()
    }

    fn is_asked(sector: &mut Sector, mission: AirMission, at: Place, standing: i32, now: u64) {
        sector.sky.asked.push(Asked {
            plan: AirPlan::usual(mission, at),
            standing,
            asked_at: now,
            says: None,
        });
    }

    fn fleets(
        force: &AirForce,
        sectors: &[Sector],
        now: u64,
    ) -> BTreeMap<(String, Aircraft), Fleet> {
        let corps = sectors.iter().map(|it| it.roll.above[0].leads.clone());
        let each = corps.flat_map(|it| Aircraft::ALL.map(|aircraft| (it.clone(), aircraft)));
        each.map(|it| (it.clone(), force.fleet(&it.0, it.1, now)))
            .collect()
    }

    /// The aircraft are there, and some of those of this division's corps can fly. A small corps has few.
    pub(super) fn can_fly(
        force: &mut AirForce,
        sectors: &mut [Sector],
        division: usize,
        mission: AirMission,
    ) -> bool {
        meets(force, 0, sectors);
        force
            .fleet(
                &sectors[division].roll.above[0].leads,
                mission.aircraft(),
                0,
            )
            .ready()
            .is_ok()
    }

    fn sent_by_a_corps(force: &AirForce, mission: AirMission) -> Vec<AirOrder> {
        let all = force.orders().iter().copied();
        all.filter(|it| {
            it.is_from_the_corps && it.answer.mission == mission && it.answer.answer.is_ok()
        })
        .collect()
    }

    /// How many aircraft each division has, and how many of both sides have been lost.
    fn aircraft(force: &AirForce) -> (usize, (usize, usize)) {
        let all = force.squadrons.iter().flatten();
        (all.map(Squadron::left).sum(), force.lost())
    }

    /// Where the guns of the Finns are, and how many of each kind.
    fn guns(force: &AirForce, sectors: &[Sector]) -> BTreeMap<u32, usize> {
        let with_divisions = sectors.iter().flat_map(|it| &it.sky.flak);
        let with_divisions = with_divisions.filter(|it| it.side() == Side::Finns);
        let of_airfields = force.airfields.iter().filter(|it| it.side() == Side::Finns);
        let of_airfields = of_airfields.flat_map(Airfield::guns);
        let mut all = BTreeMap::new();
        for (mm, guns) in with_divisions
            .map(|it| (it.mm, it.guns))
            .chain(of_airfields.map(|it| (it.0, it.1)))
        {
            *all.entry(mm).or_default() += guns;
        }
        all
    }

    proptest! {
        /// Whoever turns to another airfield flies on from where they are, and lands there.
        #[test]
        fn a_flight_that_turns_elsewhere_never_jumps(
            flight in a_flight(), other in a_place(), gone in 0.0..1.0_f32,
        ) {
            let mut flight = flight;
            let long = flight.lands_at() - flight.leaves_at;
            let now = flight.leaves_at + (gone * long as f32) as u64;
            prop_assume!(flight.is_at(now).is_some());
            let here = flight.is_at(now).unwrap();
            flight.lands_elsewhere(other, now);
            prop_assert!(flight.is_at(now).is_none_or(|it| it.distance(here) <= 2.0 * flight.step()));
            let second = steps_in(1);
            let mut then = now;
            while let (Some(a), Some(b)) = (flight.is_at(then), flight.is_at(then + second)) {
                prop_assert!(a.distance(b) <= 1.02 * flight.step() * second as f32 + 0.5);
                then += second;
            }
            let last = flight.is_at(then).unwrap_or(here);
            prop_assert!(last.distance(other.into()) <= 2.0 * flight.step() * second as f32);
        }

        /// Nobody takes off from an airfield with craters or plans to land on it, and with none open nobody flies.
        #[test]
        fn nobody_uses_a_closed_airfield(
            closed in vec(any::<bool>(), 9), side in a_side(), mission in a_mission(), target in a_place(),
            flying in vec((a_mission(), a_place(), -10..10_i64), 1..8), now in DAY..2 * DAY,
        ) {
            let mut force = AirForce::new(0);
            for (mission, target, later) in flying {
                let flight = force.has_left(side, mission, target, now.strict_add_signed(later));
                force.flights.extend(flight);
            }
            let waits = |it: &&Flight| now < it.leaves_at;
            let many = |all: &[Flight]| all.iter().filter(waits).map(Flight::all).sum::<usize>();
            let (all, waited) = (force.flights.len(), many(&force.flights));
            let mut stay = Vec::new();
            for (number, _) in closed.iter().enumerate().filter(|(_, it)| **it) {
                let at = force.airfields[number].at();
                force.airfields[number].is_bombed(&[at], now, &mut SeededRandom::new(0));
                stay.extend(force.flights_turn_elsewhere(number, now));
            }
            let leaves = force.has_left(side, mission, target, now);
            let is_open = |place: Place| force.airfields.iter().any(|it| it.place() == place && it.is_open());
            let any_open = force.airfields.iter().any(|it| it.side() == side && it.is_open());
            prop_assert_eq!(leaves.is_some(), any_open);
            prop_assert!(leaves.is_none_or(|it| is_open(it.from)));
            prop_assert!(!any_open || force.flights.iter().all(|it| is_open(it.home)));
            prop_assert!(force.flights.iter().filter(waits).all(|it| is_open(it.from)));
            prop_assert_eq!(force.flights.len() + stay.len(), all);
            prop_assert_eq!(many(&force.flights) + many(&stay), waited);
            prop_assert!(!any_open || side == Side::Finns || stay.is_empty());
            let was_open = |it: &Flight| is_open(it.from);
            prop_assert!(!stay.iter().any(was_open));
        }

    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Aircraft that are destroyed on the ground are gone, the flight that did it tells of them, and nobody
        /// loses one that isn't there.
        #[test]
        fn aircraft_on_the_ground_are_lost_only_once(
            number in 0..9_usize, raids in 1..6_usize, seed: u64,
        ) {
            let mut sectors = front(seed, false);
            let mut force = AirForce::new(seed);
            meets(&mut force, 0, &mut sectors);
            let (place, side) = (force.airfields[number].place(), force.airfields[number].side());
            force.flights.clear();
            let now = DAY;
            for _ in 0..raids {
                force.have_just_bombed(side.other(), place, now);
            }
            let (had, lost) = aircraft(&force);
            let mut desk = Desk::new(0);
            let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
            let finns = force.parked_at(number, now).iter().map(|it| it.many).sum();
            let soviets = |force: &AirForce| force.soviets_parked(number, now);
            let parked = if side == Side::Finns { finns } else { soviets(&force) };
            force.airfields[number].has_parked(parked);
            force.airfield_is_bombed(number, now, &mut all, &mut desk);
            if side == Side::Soviets {
                // A minute later, the same aircraft are still gone.
                let left = soviets(&force);
                force.airfields[number].has_parked(left);
                force.airfield_is_bombed(number, now, &mut all, &mut desk);
            }
            let (has, lost_now) = aircraft(&force);
            let told: usize = force.flights.iter().map(|it| it.destroyed).sum();
            let (finns, soviets) = (lost_now.0 - lost.0, lost_now.1 - lost.1);
            prop_assert_eq!(had - has, finns);
            prop_assert_eq!(finns + soviets, told);
            prop_assert_eq!(if side == Side::Finns { soviets } else { finns }, 0);
            prop_assert!(told <= parked);
            prop_assert_eq!(force.airfields[number].parked(), parked - told);
        }

        /// However often the Finns come back in a day, an airfield loses only the aircraft that stand there. The next
        /// day, every Soviet airfield has fewer.
        #[test]
        fn soviet_aircraft_are_destroyed_only_once(
            raids in vec((0..9_usize, 1..4_usize), 1..30), day in 0..104_u64, seed: u64,
        ) {
            let mut sectors = front(seed, false);
            let (mut force, mut desk) = (AirForce::new(seed), Desk::new(0));
            let mut now = day * DAY + 6 * HOUR;
            meets(&mut force, now, &mut sectors);
            let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
            let parked = |force: &AirForce| -> Vec<usize> {
                let all = force.airfields.iter().filter(|it| it.side() == Side::Soviets);
                all.map(Airfield::parked).collect()
            };
            force.flights.clear();
            force.airfields_go_on(now, &mut all, &mut desk);
            for (number, flights) in raids {
                now += MEETS_EVERY;
                let airfield = &force.airfields[number];
                let (place, side) = (airfield.place(), airfield.side());
                force.flights.clear();
                if side == Side::Soviets {
                    for _ in 0..flights {
                        force.have_just_bombed(Side::Finns, place, now);
                    }
                }
                let (stood, lost) = (parked(&force), force.soviets_lost);
                force.airfields_go_on(now, &mut all, &mut desk);
                let gone = force.soviets_lost - lost;
                prop_assert_eq!(stood.iter().sum::<usize>() - parked(&force).iter().sum::<usize>(), gone);
                prop_assert!(stood.iter().zip(parked(&force)).all(|(had, has)| has <= *had));
                let told: usize = force.flights.iter().map(|it| it.destroyed).sum();
                prop_assert_eq!(told, gone);
            }
            let tomorrow = (day + 1) * DAY;
            let soviet = (0..9).filter(|it| force.airfields[*it].side() == Side::Soviets);
            let new = AirForce::new(seed);
            let without: Vec<usize> = soviet.map(|it| new.soviets_parked(it, tomorrow)).collect();
            force.flights.clear();
            force.day_begins(Day(day));
            force.airfields_go_on(tomorrow, &mut all, &mut desk);
            // The numbers of each day already leave out those who were really lost by then.
            let is_more = force.soviets_lost >= records().soviets_lost_in_the_war + without.len();
            let mut both = parked(&force).into_iter().zip(without);
            prop_assert!(both.all(|(has, had)| has < had || !is_more && has == had));
        }

        /// Aircraft stand at their airfield until they leave, also those with an Order to fly. When some are destroyed,
        /// no more leave from there than are left, and those in the air fly on.
        #[test]
        fn aircraft_wait_for_their_takeoff_on_the_ground(
            bases in vec(any::<prop::sample::Index>(), 12 * 3), hit in any::<prop::sample::Index>(),
            flying in vec((0..40_usize, a_mission(), a_place(), 1..8_usize, 0..4_usize, any::<bool>()), 1..12),
            lost in 0..40_usize, seed: u64,
        ) {
            let mut sectors = front(seed, false);
            let mut force = AirForce::new(seed);
            meets(&mut force, 0, &mut sectors);
            force.flights.clear();
            let now = DAY;
            let own: Vec<usize> = (0..force.airfields.len()).filter(|it| force.airfields[*it].side() == Side::Finns).collect();
            let mut bases = bases.iter().cycle();
            for squadron in force.squadrons.iter_mut().flatten() {
                (squadron.base, squadron.moves) = (*bases.next().unwrap().get(&own), None);
            }
            let stand = |force: &AirForce, base, aircraft, now| -> usize {
                let parked = force.parked_at(base, now).into_iter();
                parked.filter(|it| it.model.kind() == aircraft).map(|it| it.many).sum()
            };
            let places: Vec<_> = own.iter().flat_map(|base| Aircraft::ALL.map(|it| (*base, it))).collect();
            let all: Vec<usize> = places.iter().map(|(base, it)| stand(&force, *base, *it, now)).collect();
            for (division, mission, target, aircraft, escort, waits) in flying {
                let division = division % force.squadrons.len();
                let base = force.squadrons[division][mission.aircraft() as usize].base;
                let has = |it: Aircraft| {
                    force.belong_to(division, it, base).all() - force.flying_from(force.corps[division].as_deref(), it, base).all()
                };
                let aircraft = aircraft.min(has(mission.aircraft()));
                let fights = mission.aircraft() == Aircraft::Fighters;
                let escort = if fights { 0 } else { escort.min(has(Aircraft::Fighters)) };
                if aircraft > 0 {
                    let leaves_at = if waits { now + 1 } else { now };
                    let from = force.airfields[base].place();
                    let flight = Flight::new(0, (Side::Finns, mission, target), leaves_at, from);
                    let (id, division) = (force.flights.len() as u32, Some(division));
                    let flight = Flight { id, aircraft, sent: aircraft, escort, escort_sent: escort, division, ..flight };
                    let flight = force.gets_aircraft(flight, flight.division.unwrap(), base);
                    force.flights.push(flight);
                }
            }
            for ((base, aircraft), all) in places.iter().zip(&all) {
                let from = force.airfields[*base].place();
                let gone = force.flights.iter().filter(|it| it.from == from && it.leaves_at <= now);
                let gone: usize = gone.map(|it| it.of(*aircraft)).sum();
                prop_assert_eq!(stand(&force, *base, *aircraft, now - 1), *all);
                prop_assert_eq!(stand(&force, *base, *aircraft, now) + gone, *all);
            }
            let hit = *hit.get(&own);
            let parked = force.parked_at(hit, now);
            let lost = lost.min(parked.iter().map(|it| it.many).sum());
            let before = force.flights.clone();
            force.finns_lose_on_the_ground(lost, parked);
            let stay = force.fewer_leave(now);
            for before in &before {
                let after = force.flights.iter().find(|it| it.id == before.id);
                if before.leaves_at <= now || lost == 0 || before.from != force.airfields[hit].place() {
                    prop_assert_eq!(after, Some(before));
                }
                prop_assert_eq!(after.is_none(), stay.iter().any(|(it, _)| it.id == before.id));
                prop_assert!(after.is_none_or(|it| it.aircraft > 0 && it.all() <= before.all()));
            }
            for division in 0..force.squadrons.len() {
                for (base, aircraft) in &places {
                    let left = force.belong_to(division, *aircraft, *base).all();
                    let leave = force.flying_from(force.corps[division].as_deref(), *aircraft, *base).all();
                    prop_assert!(leave <= left);
                    // Nobody stays at home as long as there is an aircraft for everyone.
                    let from = force.airfields[*base].place();
                    let is_ours = |it: &&Flight| it.from == from
                        && it.division.is_some_and(|it| force.corps[it] == force.corps[division]);
                    let wanted: usize = before.iter().filter(is_ours).map(|it| it.of(*aircraft)).sum();
                    prop_assert!(!stay.is_empty() || leave == wanted.min(left));
                }
            }
        }

        /// Whoever lands at another airfield, because theirs is closed, stands there and nowhere else. Only a raid there
        /// can hit them, and nobody can send them. They are back as soon as theirs is open and the weather lets them,
        /// or belong to the airfield that the others have moved to.
        #[test]
        fn aircraft_stand_where_they_have_landed(
            bases in vec(any::<prop::sample::Index>(), 12 * 4), closes in vec(any::<bool>(), 9),
            flying in vec((0..40_usize, a_mission(), a_place(), 1..8_usize, 0..4_usize), 1..12),
            (raid, lost) in (any::<prop::sample::Index>(), 0..20_usize), moves in vec(any::<Option<prop::sample::Index>>(), 12 * 4),
            day in 1..90_u64, seed: u64,
        ) {
            let mut sectors = front(seed, true);
            let mut force = AirForce::new(seed);
            meets(&mut force, 0, &mut sectors);
            force.flights.clear();
            let all: Vec<&mut Sector> = sectors.iter_mut().collect();
            let own: Vec<usize> = (0..force.airfields.len()).filter(|it| force.airfields[*it].side() == Side::Finns).collect();
            let mut bases = bases.iter().cycle();
            for squadron in force.squadrons.iter_mut().flatten() {
                (squadron.base, squadron.moves) = (*bases.next().unwrap().get(&own), None);
            }
            let stand = |force: &AirForce, division: usize, kind, base| -> usize {
                let parked = force.parked_at(base, u64::MAX).into_iter();
                let its = parked.filter(|it| it.model.kind() == kind && force.corps[it.division] == force.corps[division]);
                its.map(|it| it.many).sum()
            };
            let has = |force: &AirForce, division: usize, kind: Aircraft| -> usize {
                force.allies(division).map(|it| force.squadrons[it][kind as usize].left()).sum()
            };
            let everywhere: Vec<_> = (0..force.squadrons.len())
                .flat_map(|division| Aircraft::ALL.map(|kind| (division, kind)))
                .flat_map(|(division, kind)| own.iter().map(move |base| (division, kind, *base)))
                .collect();
            let at_home: Vec<usize> = everywhere.iter().map(|(it, kind, base)| stand(&force, *it, *kind, *base)).collect();
            let now = day * DAY;
            for (division, mission, target, aircraft, escort) in flying {
                let division = division % force.squadrons.len();
                let base = force.squadrons[division][mission.aircraft() as usize].base;
                let aircraft = aircraft.min(stand(&force, division, mission.aircraft(), base));
                let fights = mission.aircraft() == Aircraft::Fighters;
                let escort = if fights { 0 } else { escort.min(stand(&force, division, Aircraft::Fighters, base)) };
                if aircraft > 0 {
                    let flight = Flight::new(0, (Side::Finns, mission, target), now, force.airfields[base].place());
                    let division = Some(division);
                    let flight = Flight { aircraft, sent: aircraft, escort, escort_sent: escort, division, ..flight };
                    let flight = force.gets_aircraft(flight, flight.division.unwrap(), base);
                    force.flights.push(flight);
                }
            }
            let were_open = force.airfields.clone();
            for number in own.iter().copied().filter(|it| closes[*it]) {
                let at = force.airfields[number].at();
                force.airfields[number].is_bombed(&[at], now, &mut SeededRandom::new(seed));
                prop_assert!(force.flights_turn_elsewhere(number, now).is_empty());
            }
            let flights = force.flights.clone();
            let landed = flights.iter().map(Flight::lands_at).max().unwrap_or(now);
            force.flights_end(landed, &all);
            prop_assert!(force.flights.is_empty());
            // Everyone stands where they landed, and only there.
            let moved = |division: usize, kind, base: usize, of: fn(&Flight) -> (Place, Place)| -> usize {
                let place = were_open[base].place();
                let its = flights.iter().filter(|it| {
                    force.corps[it.division.unwrap()] == force.corps[division] && it.home != it.from && of(it).0 == place
                });
                its.map(|it| it.of(kind)).sum()
            };
            for ((division, kind, base), at_home) in everywhere.iter().zip(&at_home) {
                let came = moved(*division, *kind, *base, |it| (it.home, it.from));
                let left = moved(*division, *kind, *base, |it| (it.from, it.home));
                prop_assert_eq!(stand(&force, *division, *kind, *base) + left, at_home + came);
                let corps = force.corps[*division].clone().unwrap();
                let tomorrow = landed + DAY;
                let free = force.free(&corps, *kind, *base, (tomorrow, tomorrow + HOUR), None, landed);
                prop_assert!(free.unwrap_or(0) <= at_home - left);
                let fleet = force.fleet(&corps, *kind, landed);
                let on_the_ground = own.iter().map(|it| stand(&force, *division, *kind, *it)).sum::<usize>();
                prop_assert_eq!((fleet.left, fleet.in_the_air), (on_the_ground, 0));
                prop_assert!(fleet.ready().unwrap_or(0) <= fleet.left - fleet.elsewhere);
            }
            // A raid destroys only those who stand there.
            let hit = *raid.get(&own);
            let count = |force: &AirForce| -> Vec<usize> {
                own.iter().map(|it| force.parked_at(*it, landed).iter().map(|it| it.many).sum()).collect()
            };
            let (before, parked) = (count(&force), force.parked_at(hit, landed));
            let lost = lost.min(parked.iter().map(|it| it.many).sum());
            force.finns_lose_on_the_ground(lost, parked);
            for ((base, before), after) in own.iter().zip(before).zip(count(&force)) {
                prop_assert_eq!(after + if *base == hit { lost } else { 0 }, before);
            }
            // The others may move on without them.
            let left = aircraft(&force).0;
            let mut moves = moves.iter().cycle();
            for (division, kind) in (0..force.squadrons.len()).flat_map(|it| Aircraft::ALL.map(|kind| (it, kind))) {
                let old = force.squadrons[division][kind as usize].base;
                let to = moves.next().unwrap().map(|it| *it.get(&own));
                if let Some(to) = to.filter(|it| *it != old) {
                    force.squadrons[division][kind as usize].base = to;
                    force.guests_go_along(division, kind, (old, to));
                }
            }
            prop_assert_eq!(count(&force).iter().sum::<usize>(), left);
            for hour in 0..48 {
                let is_repaired = hour >= 24;
                if is_repaired {
                    force.airfields.clone_from(&were_open);
                }
                let waited = force.guests.clone();
                force.guests_fly_back(landed + hour * HOUR, &all);
                for it in &waited {
                    let field = |place: Place| force.airfields.iter().find(|it| it.place() == place).unwrap();
                    let (from, at) = (field(it.from), field(it.at));
                    let is_bad = |field: &Airfield| {
                        raids::never_flies_in(all[it.division].land.weather(field.at(), landed + hour * HOUR))
                    };
                    let can_go = from.is_open() && at.can_be_left() && !is_bad(from) && !is_bad(at);
                    let is_home = force.belong_to(it.division, it.model.kind(), force.airfield_at(it.from)).of(it.model) > 0;
                    if is_home {
                        prop_assert_eq!(force.guests.contains(it), !can_go && it.from != it.at);
                    }
                }
                prop_assert_eq!(count(&force).iter().sum::<usize>(), left);
                prop_assert!(everywhere.iter().all(|(it, kind, _)| force.away(*it, *kind).all() <= has(&force, *it, *kind)));
            }
        }

        /// Guns go where the Corps General sends them, and there are never more or fewer of them. Nobody moves those
        /// of another corps or of the enemy.
        #[test]
        fn moving_guns_takes_them_from_somewhere_else(
            division in 0..12_usize, moves in vec((a_post(), 0..4_usize, a_post()), 1..8), seed: u64,
        ) {
            let mut sectors = front(seed, false);
            let division = division % sectors.len();
            let mut desk = leads_the_corps_of(division, &mut sectors);
            let mut force = AirForce::new(seed);
            let all = guns(&force, &sectors);
            let posts = |it| match it {
                GunsAt::Division(it) => GunsAt::Division(it % sectors.len()),
                at @ GunsAt::Airfield(_) => at,
            };
            let moves: Vec<_> = moves.into_iter().map(|(from, number, to)| (posts(from), number, posts(to))).collect();
            let may = |sectors: &[Sector], desk: &Desk, at| match at {
                GunsAt::Division(it) => desk.commands(&sectors[it].roll),
                GunsAt::Airfield(it) => Airfield::all()[it].side() == Side::Finns,
            };
            let count = |force: &AirForce, sectors: &[Sector], at| match at {
                GunsAt::Division(it) => sectors[it].sky.flak.iter().filter(|it| it.side() == Side::Finns).count(),
                GunsAt::Airfield(it) => force.airfields[it].guns().count(),
            };
            for (from, number, to) in moves {
                let before = (count(&force, &sectors, from), count(&force, &sectors, to));
                let is_there = match from {
                    GunsAt::Division(it) => sectors[it].guns_to_move().any(|it| it.0 == number),
                    GunsAt::Airfield(it) => force.airfields[it].guns().nth(number).is_some_and(|it| it.2 <= DAY),
                };
                let is_allowed = may(&sectors, &desk, from) && may(&sectors, &desk, to);
                let moved = usize::from(is_there && is_allowed && from != to);
                desk.command(CorpsCommand::MoveGuns { from, number, to }, DAY);
                force.guns_are_moved(DAY, &mut sectors.iter_mut().collect::<Vec<_>>(), &mut desk);
                let after = (count(&force, &sectors, from), count(&force, &sectors, to));
                prop_assert_eq!(after.0, before.0 - moved);
                prop_assert!(from == to || after.1 == before.1 + moved);
                prop_assert_eq!(&guns(&force, &sectors), &all);
            }
        }
    }

    proptest! {
        /// A flight never jumps, points where it flies, is over its target when it says so, and lands where it
        /// began.
        #[test]
        fn a_flight_goes_to_its_target_and_back(flight in a_flight(), part in 0.0..1.0_f32) {
            prop_assert!(flight.leaves_at == 0 || flight.is_at(flight.leaves_at - 1).is_none());
            let home = Point::from(flight.home);
            let all = Airfield::all();
            let own = || all.iter().filter(|it| it.side() == flight.side && it.is_open());
            let target = Point::from(flight.target);
            let is_closer = |it: &Airfield| target.distance(it.at()) < target.distance(home);
            prop_assert!(own().any(|it| it.place() == flight.from) && !own().any(is_closer));
            prop_assert!(flight.is_at(flight.leaves_at).unwrap().distance(home) <= 1.0);
            let over_it = flight.is_at(flight.arrives_at()).unwrap();
            prop_assert!(over_it.distance(flight.target.into()) <= 2.0 * flight.step());
            let second = steps_in(1);
            let mut now = flight.leaves_at;
            while let (Some((here, heading)), Some((there, _))) =
                (flight.at(now, part), flight.at(now + second, part))
            {
                let flown = flight.step() * second as f32;
                let away = here.distance(there);
                prop_assert!(away <= 1.02 * flown + 0.5, "{away} of {flown}");
                let ahead = (there.east - here.east) * heading.east
                    + (there.north - here.north) * heading.north;
                // Close to home, it has a sharp turn to take once it leaves its circles.
                let turns = (now..=now + second).contains(&flight.turns_back_at());
                prop_assert!(turns || away >= 0.98 * flown - 0.5, "{away} of {flown}");
                prop_assert!(turns || ahead > 0.9 * flown, "it flies where it points");
                now += second;
            }
            let last = flight.at(now, part).or_else(|| flight.at(now - second, part)).unwrap().0;
            prop_assert!(last.distance(home) <= 2.0 * flight.step() * second as f32);
        }

        /// All of its bombs land, while it says so and nowhere else. Fewer aircraft drop fewer, and the worse they see,
        /// the more of them miss. Only those that don't leave a crater that counts.
        #[test]
        fn a_flight_drops_all_of_its_bombs_around_its_target(
            flight in a_raid(), lost in 0..60_usize, worse in 0..100_u32,
        ) {
            let mut flight = flight;
            let all = flight.bombs();
            flight.aircraft = flight.aircraft.saturating_sub(lost);
            prop_assert!(flight.bombs() <= all);
            prop_assert!(lost == 0 || all == 0.0 || flight.bombs() < all);
            let reach = flight.reach as f32;
            let (mut landed, mut hits) = (0, 0);
            for now in flight.arrives_at() - 50..flight.arrives_at() + flight.bombs_fall_for() + 50 {
                if let Some(at) = flight.lands_a_bomb(now) {
                    prop_assert!(flight.is_bombing(now));
                    let away = at.distance(flight.target.into());
                    prop_assert!(away <= 2.0 * reach + 0.1);
                    landed += 1;
                    hits += usize::from(away <= reach);
                }
            }
            prop_assert!((landed as f32 - flight.bombs()).abs() <= 1.0);
            // Chance can take a few more or fewer.
            let expected = landed as f32 * flight.sees();
            prop_assert!((hits as f32 - expected).abs() <= 5.0 * expected.sqrt() + 1.0, "{hits} of {landed}");
            let craters: Vec<Point> = flight.craters().collect();
            prop_assert!(craters.iter().all(|it| it.distance(flight.target.into()) <= reach + 0.1));
            let blinder = Flight { chance: flight.chance * worse / 100, ..flight };
            prop_assert!(blinder.craters().count() <= craters.len());
            prop_assert_eq!(Flight { chance: 100, ..flight }.craters().count(), flight.whole_bombs());
            prop_assert_eq!(Flight { chance: 0, ..flight }.craters().count(), 0);
        }

        /// A bomb that is seen in the air only falls, faster and faster, and is at the ground where and when it
        /// lands.
        #[test]
        fn a_bomb_is_seen_to_fall_to_where_it_lands(flight in a_raid(), part in 0.0..1.0_f32) {
            let mut lands = BTreeMap::new();
            for now in flight.arrives_at()..flight.arrives_at() + flight.bombs_fall_for() {
                if let Some(at) = flight.lands_a_bomb(now) {
                    lands.insert(now, at);
                }
            }
            let mut whole = 0;
            for (now, at) in &lands {
                let height = |before: u64| {
                    let mut falling = flight.falling_bombs(now - before, 0.0);
                    falling.find(|(place, _)| place == at).map(|(_, height)| height)
                };
                let Some(now_is) = height(1) else { continue };
                whole += 1;
                let heights = [height(41).unwrap(), height(21).unwrap(), now_is];
                prop_assert!(heights[2] >= 0.0 && heights[2] < 0.1 * heights[0], "{heights:?}");
                prop_assert!(heights[0] - heights[1] < heights[1] - heights[2], "{heights:?}");
                prop_assert!(flight.falling_bombs(*now, part).all(|(place, _)| place != *at));
                for (place, height) in flight.falling_bombs(now - 60, part) {
                    prop_assert!((0.0..=flight.height()).contains(&height));
                    prop_assert!(lands.values().any(|landed| *landed == place));
                }
            }
            prop_assert_eq!(whole, flight.aircraft * flight.kind().bombs);
        }

        /// Over many days as many fly as the average says, however small it is.
        #[test]
        fn parts_of_a_flight_add_up(a_day in 0.0..50.0_f64, days in 1..120_u64) {
            let flown: usize = (0..days).map(|day| on_day(Day(day), a_day)).sum();
            prop_assert!((flown as f64 - a_day * days as f64).abs() <= 1.0);
            for day in 0..days {
                prop_assert!((on_day(Day(day), a_day) as f64 - a_day).abs() <= 1.0);
            }
        }

        /// Only who loses more than in the real war flies less, and nobody flies more.
        #[test]
        fn losses_ground_a_side(
            aircraft in 1..3_000_usize, lost in 0..3_000_usize, more in 1..500_usize,
            real in 0..500_usize, day in 0..105_u64,
        ) {
            let left = |lost| still_there(aircraft, lost, real, Day(day));
            prop_assert!((0.0..=1.0).contains(&left(lost)));
            prop_assert!(left(lost + more) <= left(lost));
            prop_assert!(left(lost + more + aircraft + real) == 0.0);
            let as_many_as_really = (real as u64 * day / DAYS) as usize;
            prop_assert_eq!(left(as_many_as_really.min(lost)), 1.0);
        }

        /// A better Standing never loses a general any aircraft. From the middle on, they get the last ones,
        /// and nobody is refused the first of the day.
        #[test]
        fn standing_decides_who_gets_the_last_ones(
            standing in 0..100_i32, more in 0..50_i32, today in 1..60_usize, flown in 0..60_usize,
        ) {
            let left = today.saturating_sub(flown);
            prop_assert!(!is_served(standing, left, today) || is_served(standing + more, left, today));
            prop_assert!(is_served(standing, today, today));
            prop_assert!(standing < COMES_FIRST || is_served(standing, left, today));
            prop_assert!(is_served(0, left, today) == (left == today));
        }

        /// Guns never fire more than they have or farther than they reach, and bring down one aircraft for as
        /// many shots as the real ones needed.
        #[test]
        fn guns_hit_as_often_as_the_real_ones(
            sector in any::<prop::sample::Index>(), number in any::<prop::sample::Index>(),
            passes in prop::collection::vec((0.0..8_000.0_f32, 500.0..4_000.0_f32), 1..80),
        ) {
            let mut all = Flak::of(*sector.get(Land::on_the_first_day()));
            let flak = number.get_mut(&mut all);
            let had = flak.shells;
            prop_assert_eq!(had, flak.guns * flak.gun().shells_a_day);
            let mut fired = 0;
            for (away, height) in passes {
                let left = flak.shells;
                let shots = flak.fires(away, height);
                prop_assert_eq!(flak.shells + shots, left);
                let reaches = away.hypot(height) <= flak.gun().reach;
                prop_assert_eq!(shots > 0, reaches && left > 0);
                let (chance, each) = (flak.hits(shots), 1.0 / flak.gun().shots_for_each_kill);
                let expected = shots as f32 * each;
                prop_assert!(chance <= expected * 1.001 && chance >= expected * (1.0 - expected));
                fired += shots;
            }
            prop_assert!(fired <= had);
            flak.gets_shells();
            prop_assert_eq!(flak.shells, had);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Everyone who asks is answered. Nobody is sent after the day's aircraft have all flown, and whoever is refused is told the real reason.
        #[test]
        fn every_request_is_granted_or_refused_for_a_reason(
            seed: u64, in_a_war: bool, day in 0..104_u64,
            asks in prop::collection::vec((0..Land::on_the_first_day().len(), a_mission_at_once(), a_place(), 0..100_i32, 1..180_u64), 1..30),
        ) {
            let (mut sectors, mut force) = (front(seed, in_a_war), AirForce::new(seed));
            let mut now = day * DAY + 6 * HOUR;
            for (number, mission, at, standing, minutes) in asks {
                now += steps_in(60 * minutes);
                // Whoever leaves after midnight is one of the next day's.
                if now >= (day + 1) * DAY - HOUR {
                    break;
                }
                meets(&mut force, now, &mut sectors);
                let corps = sectors[number].roll.above[0].leads.clone();
                let fleet = force.fleet(&corps, mission.aircraft(), now);
                let (left, today) = (fleet.can_fly, fleet.today);
                let sent = force.next_id;
                is_asked(&mut sectors[number], mission, at, standing, now);
                meets(&mut force, now, &mut sectors);
                prop_assert!(sectors[number].sky.asked.is_empty());
                let answer = *sectors[number].air_answers().last().unwrap();
                prop_assert_eq!((answer.mission, answer.at, answer.answered_at), (mission, at, now));
                let order = force.orders().iter().rfind(|it| !it.is_from_the_corps).unwrap();
                prop_assert_eq!((order.division, order.answer), (number, answer));
                match answer.answer {
                    Ok(arrives_at) => {
                        prop_assert!(is_good_to_fly(sectors[number].land.weather(at.into(), arrives_at)) && arrives_at > now);
                        prop_assert!(left > 0 && is_served(standing, left, today));
                        let new = force.flights.iter().find(|it| {
                            it.id >= sent && it.division == Some(number) && it.target == at
                        });
                        let new = new.expect("they set out");
                        prop_assert_eq!(new.arrives_at(), arrives_at);
                        prop_assert!(new.aircraft > 0);
                        prop_assert!(new.aircraft + fleet.in_the_air <= fleet.left);
                        let then = force.fleet(&corps, mission.aircraft(), now);
                        prop_assert_eq!(then.can_fly, left.saturating_sub(new.aircraft));
                        // Others of the corps may leave at the same time, but only those that were set aside for a plan.
                        let others = force.flights.iter().filter(|it| it.id >= sent && it.id != new.id);
                        let others = others.filter(|it| it.division.is_some_and(|it| force.corps[it].as_ref() == Some(&corps)));
                        let others: usize = others.map(|it| it.of(mission.aircraft())).sum();
                        prop_assert_eq!(then.in_the_air, fleet.in_the_air + new.aircraft + others);
                        prop_assert_eq!(then.planned + others, fleet.planned);
                        prop_assert!(sectors.iter().all(|it| it.flights() == force.flights));
                    }
                    Err(Refusal::Lost) => prop_assert_eq!(fleet.left, 0),
                    Err(Refusal::NoneLeft) => prop_assert!(fleet.left > 0 && left == 0),
                    Err(Refusal::InTheAir) => prop_assert!(left > 0 && fleet.in_the_air + fleet.planned > 0),
                    Err(Refusal::OnTheMove) => {
                        let its = force.stations(&corps);
                        prop_assert!(its.iter().any(|it| it.aircraft == mission.aircraft() && it.moves.is_some()));
                    }
                    Err(Refusal::CorpsRefuses) => prop_assert!(false, "nobody has to wait for the player"),
                    Err(Refusal::NoAirfield | Refusal::Elsewhere) => prop_assert!(false, "nobody has bombed them"),
                    Err(Refusal::OthersFirst) => {
                        prop_assert!(left > 0 && !is_served(standing, left, today));
                    }
                    Err(Refusal::Weather) => prop_assert!(in_a_war),
                }
                if answer.answer.is_err() {
                    let is_new = |it: &Flight| it.id >= sent && it.target == at;
                    prop_assert!(!force.flights.iter().any(is_new));
                }
            }
        }

        /// A single battalion gets no more aircraft than a whole division.
        #[test]
        fn larger_divisions_never_get_fewer_aircraft(seed: u64, day in 0..104_u64) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            meets(&mut force, day * DAY, &mut sectors);
            for (larger, other) in (0..sectors.len()).flat_map(|it| (0..sectors.len()).map(move |other| (it, other))) {
                if sectors[larger].land.companies() > sectors[other].land.companies() {
                    for kind in Aircraft::ALL.map(|it| it as usize) {
                        prop_assert!(force.squadrons[larger][kind].left() >= force.squadrons[other][kind].left());
                    }
                }
            }
        }

        /// No aircraft appears but on a day when some came, and none is gone without being counted as lost. No
        /// more are in the air than there are.
        #[test]
        fn every_aircraft_is_there_or_was_lost(
            seed: u64, days in prop::collection::btree_set(0..104_u64, 1..6),
            asks in prop::collection::vec((0..Land::on_the_first_day().len(), a_mission(), a_place(), 0..6_usize), 1..12),
            (over, over_at) in (0..5_usize, 1..30_usize),
            (moves, to, moves_at) in (0..Land::on_the_first_day().len(), 0..Land::on_the_first_day().len(), 1..30_usize),
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            let (mut shot_down, mut met) = (0, 0);
            for day in &days {
                for (minute, (division, mission, at, falls)) in asks.iter().enumerate() {
                    if met == over_at {
                        for sector in &mut sectors[..over] {
                            sector.won = Some((Side::Soviets, crate::Victory::WipedOut));
                        }
                    }
                    if met == moves_at {
                        sectors[moves].roll.above = sectors[to].roll.above.clone();
                    }
                    met += 1;
                    let now = day * DAY + 11 * HOUR + steps_in(60 * minute as u64);
                    is_asked(&mut sectors[*division], *mission, *at, 100, now);
                    let mut ours = force.flights.iter().filter(|it| it.side == Side::Finns);
                    if let Some(flight) = ours.next_back().filter(|it| it.aircraft > 0) {
                        sectors[*division].sky.shot_down.push((flight.id, *falls));
                        shot_down += (*falls).min(flight.aircraft);
                    }
                    meets(&mut force, now, &mut sectors);
                    prop_assert!(force.lost().0 >= shot_down);
                    for mission in Aircraft::ALL {
                        let its = force.squadrons.iter().map(|it| it[mission as usize]);
                        let all: usize = its.map(|it| it.left() + it.lost).sum();
                        let come = AircraftType::of(mission).map(|it| it.come(None, Day(*day)));
                        prop_assert_eq!(all, come.sum::<usize>());
                        prop_assert!(met <= over_at || force.squadrons[..over].iter().all(|it| it[mission as usize].left() == 0));
                    }
                    let lost: usize = force.squadrons.iter().flatten().map(|it| it.lost).sum();
                    prop_assert_eq!(lost, force.lost().0);
                    for fleet in fleets(&force, &sectors, now).values() {
                        prop_assert!(fleet.in_the_air <= fleet.left, "{fleet:?}");
                        prop_assert!(fleet.can_fly <= fleet.today);
                    }
                    for it in AircraftType::ALL {
                        let all = force.squadrons.iter().flatten().map(|all| all.types.of(it));
                        prop_assert!(all.sum::<usize>() <= it.come(None, Day(*day)));
                    }
                    for flight in force.flights.iter().filter(|it| it.side == Side::Finns) {
                        for kind in Aircraft::ALL {
                            prop_assert_eq!(flight.types.of_kind(kind).all(), flight.of(kind));
                        }
                        let division = flight.division.unwrap();
                        for kind in Aircraft::ALL {
                            let has: Mix = force.allies(division).map(|it| force.squadrons[it][kind as usize].types).sum();
                            prop_assert!(force.away(division, kind).is_in(has));
                        }
                    }
                    let flying = force.flights.iter().filter(|it| it.side == Side::Finns);
                    let flying: usize = flying.map(Flight::all).sum();
                    let known: usize = fleets(&force, &sectors, now).values().map(|it| it.in_the_air).sum();
                    prop_assert_eq!(known, flying);
                }
            }
        }

        /// Aircraft that go to another corps are gone from the old one at once, and are there only once they have
        /// arrived. None appears or is gone, and whoever flies goes nowhere.
        #[test]
        fn aircraft_sent_elsewhere_are_never_in_two_places(
            seed: u64, from: prop::sample::Index, to: prop::sample::Index, aircraft in prop::sample::select(Aircraft::ALL.to_vec()),
            many in 0..40_usize, asks in prop::collection::vec((0..Land::on_the_first_day().len(), a_mission(), a_place()), 0..8),
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            meets(&mut force, 0, &mut sectors);
            let now = 11 * HOUR;
            for (division, mission, at) in asks {
                is_asked(&mut sectors[division], mission, at, 100, now);
            }
            meets(&mut force, now, &mut sectors);
            let before = fleets(&force, &sectors, now);
            let corps: Vec<String> = before.keys().map(|(corps, _)| corps.clone()).collect();
            let (from, to) = (from.get(&corps).clone(), to.get(&corps).clone());
            force.sends_elsewhere(vec![Sent { from: from.clone(), to: to.clone(), aircraft, many }], now);
            let goes: usize = force.on_the_way().iter().map(OnTheWay::many).sum();
            let old = before[&(from.clone(), aircraft)];
            prop_assert!(goes <= many.min(old.left - old.in_the_air));
            prop_assert!(from != to || goes == 0);
            prop_assert!(from == to || old.in_the_air + old.planned + old.elsewhere > 0 || goes == many.min(old.left));
            let there = |force: &AirForce, now, has_arrived: bool| {
                fleets(force, &sectors, now).into_iter().all(|((corps, kind), fleet)| {
                    let is_it = |other: &String| corps == *other && kind == aircraft;
                    let left = before[&(corps.clone(), kind)].left;
                    let gone = if is_it(&from) { goes } else { 0 };
                    let came = if is_it(&to) && has_arrived { goes } else { 0 };
                    fleet.left + gone == left + came
                })
            };
            prop_assert!(there(&force, now, false));
            let arrives_at = force.on_the_way().iter().map(|it| it.arrives_at).max().unwrap_or(now + 1);
            prop_assert!(arrives_at > now);
            force.sends_elsewhere(Vec::new(), arrives_at - 1);
            prop_assert!(goes == 0 || !force.on_the_way().is_empty());
            force.sends_elsewhere(Vec::new(), arrives_at);
            prop_assert!(force.on_the_way().is_empty() && there(&force, arrives_at, true));
        }

        /// However many divisions change places at once, a flight stays with the corps that sent it, which still has
        /// those aircraft and has used them today. None appears or is gone.
        #[test]
        fn a_corps_keeps_its_flights_when_divisions_change_places(
            seed: u64, asks in prop::collection::vec((0..Land::on_the_first_day().len(), a_mission(), a_place()), 1..12),
            from in prop::collection::vec(0..Land::on_the_first_day().len(), Land::on_the_first_day().len()),
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            let now = 11 * HOUR;
            for (division, mission, at) in asks {
                is_asked(&mut sectors[division], mission, at, 100, now);
            }
            meets(&mut force, now, &mut sectors);
            let sent_by = |force: &AirForce| -> BTreeMap<u32, String> {
                let ours = force.flights.iter().filter_map(|it| Some((it.id, force.corps[it.division?].clone()?)));
                ours.collect()
            };
            let all = |force: &AirForce| Aircraft::ALL.map(|mission| {
                force.squadrons.iter().map(|it| it[mission as usize].left()).sum::<usize>()
            });
            let flown = |force: &AirForce| -> usize { force.squadrons.iter().flatten().map(|it| it.flown_today).sum() };
            let (before, had, have_flown) = (sent_by(&force), all(&force), flown(&force));
            let above: Vec<_> = from.iter().map(|it| sectors[*it].roll.above.clone()).collect();
            for (sector, above) in sectors.iter_mut().zip(above) {
                sector.roll.above = above;
            }
            meets(&mut force, now + MEETS_EVERY, &mut sectors);
            let after = sent_by(&force);
            for (id, corps) in before {
                let is_still_there = force.corps.iter().flatten().any(|it| *it == corps);
                prop_assert!(!is_still_there || after[&id] == corps);
            }
            prop_assert_eq!(all(&force), had);
            prop_assert_eq!(flown(&force), have_flown);
            for division in 0..force.corps.len() {
                for mission in Aircraft::ALL {
                    let its = force.allies(division).map(|it| force.squadrons[it][mission as usize].flown_today);
                    prop_assert!(its.sum::<usize>() >= force.away(division, mission).all());
                }
            }
            for fleet in fleets(&force, &sectors, now).values() {
                prop_assert!(fleet.in_the_air <= fleet.left, "{fleet:?}");
            }
            // Nobody who is in the air stands at an airfield or can be sent once more, wherever the others stand.
            let then = now + MEETS_EVERY;
            for division in 0..force.corps.len() {
                let Some(corps) = force.corps[division].clone() else { continue };
                for kind in Aircraft::ALL {
                    let left: usize = force.allies(division).map(|it| force.squadrons[it][kind as usize].left()).sum();
                    let on_the_ground = left - force.away(division, kind).all();
                    for base in 0..force.airfields.len() {
                        let stand = force.parked_at(base, u64::MAX).into_iter();
                        let its = stand.filter(|it| it.model.kind() == kind && force.corps[it.division].as_ref() == Some(&corps));
                        prop_assert!(its.map(|it| it.many).sum::<usize>() <= on_the_ground);
                        let free = force.free(&corps, kind, base, (then, then + HOUR), None, then);
                        prop_assert!(free.unwrap_or(0) <= on_the_ground);
                    }
                }
            }
        }

        /// Whoever is shot down is missing from the corps that sent them, and from no other one.
        #[test]
        fn a_corps_loses_its_own_aircraft(
            seed: u64, number in 0..Land::on_the_first_day().len(), mission in a_mission_at_once(), at in a_place(), falls in 0..6_usize,
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            prop_assume!(can_fly(&mut force, &mut sectors, number, mission));
            let now = 12 * HOUR;
            is_asked(&mut sectors[number], mission, at, 100, now);
            meets(&mut force, now, &mut sectors);
            let flight = *force.flights.iter().find(|it| it.division == Some(number)).expect("it is noon");
            let before = fleets(&force, &sectors, now);
            force.loses(flight.id, falls, false);
            let own = (sectors[number].roll.above[0].leads.clone(), mission.aircraft());
            let fell = falls.min(flight.aircraft);
            for (corps, fleet) in fleets(&force, &sectors, now) {
                let gone = if corps == own { fell } else { 0 };
                prop_assert_eq!(fleet.left + gone, before[&corps].left);
                prop_assert_eq!(fleet.lost, before[&corps].lost + gone);
                prop_assert_eq!(fleet.in_the_air + gone, before[&corps].in_the_air);
            }
        }

        /// Each Finnish flight is reported on once, when it is over, and the Soviet ones never. The report adds up
        /// what it did in every Sector. If nobody came back, nobody knows that. After a day it is gone.
        #[test]
        fn every_finnish_flight_is_reported_on_once(
            seed: u64, flights in prop::collection::vec((a_side(), a_mission(), a_place(), 0..HOUR, 0..6_usize), 1..6),
            men in prop::collection::vec((0..3_usize, 0..6_u32, 0..50_usize, 0..50_usize), 0..12), later in 0..2 * IS_TOLD_FOR,
        ) {
            let lands = Land::on_the_first_day().iter().take(3);
            let mut sectors: Vec<Sector> = lands.map(|land| Sector::at(*land, seed)).collect();
            let mut force = AirForce::new(seed);
            for (side, mission, target, leaves_at, falls) in flights {
                let flight = force.has_left(side, mission, target, leaves_at).unwrap();
                let aircraft = flight.aircraft.saturating_sub(falls);
                let division = (side == Side::Finns).then_some(0);
                force.flights.push(Flight { aircraft, division, ..flight });
            }
            let flights = force.flights.clone();
            for (sector, flight, finns, soviets) in &men {
                sectors[*sector].sky.has_done(*flight, Deeds::of_men([*finns, *soviets]));
            }
            let sectors: Vec<&mut Sector> = sectors.iter_mut().collect();
            let mut reports = Vec::new();
            for now in (0..8 * HOUR).step_by(HOUR as usize / 4) {
                let flying = force.flights.clone();
                force.flights_end(now, &sectors);
                let over = flying.iter().filter(|it| it.side == Side::Finns && it.is_over(now));
                let new = &force.reports[reports.len()..];
                prop_assert_eq!(new.len(), over.clone().count());
                for (flight, report) in over.zip(new) {
                    prop_assert_eq!((report.mission, report.at), (flight.mission, flight.target));
                    prop_assert_eq!((report.sent, report.came_back), (flight.sent, flight.aircraft));
                    prop_assert_eq!(report.types, flight.types_sent);
                    prop_assert!(report.ended_at <= now);
                    prop_assert_eq!(report.told.is_some(), flight.aircraft > 0);
                    let its = men.iter().filter(|it| it.1 == flight.id);
                    let hit = its.fold((0, 0), |all, it| (all.0 + it.2, all.1 + it.3));
                    if let Some(told) = &report.told {
                        prop_assert_eq!((told.deeds.finns.men, told.deeds.soviets.men), hit);
                    }
                }
                reports.clone_from(&force.reports);
            }
            prop_assert!(flights.iter().filter(|it| it.side == Side::Finns).count() == reports.len());
            let now = 8 * HOUR + later;
            force.flights_end(now, &sectors);
            reports.retain(|it| now - it.ended_at < IS_TOLD_FOR);
            prop_assert_eq!(force.reports, reports);
        }

        /// The same enemies count once however often they are seen, as strong as they ever looked, and others far
        /// away count for themselves.
        #[test]
        fn enemies_are_told_of_once(
            at in a_place(), strengths in prop::collection::vec((1..500_usize, 0..20_usize), 1..6), away in 1_000..50_000_i32,
        ) {
            let sighting = |at, (men, tanks)| Sighting { at, men, tanks, seen_at: 0 };
            let mut deeds = Deeds::default();
            for strength in &strengths {
                deeds.sees(sighting(at, *strength));
            }
            prop_assert_eq!(&deeds.seen, &vec![sighting(at, *strengths.iter().max().unwrap())]);
            let mut others = Deeds::default();
            others.sees(sighting(Place { east: at.east + away, ..at }, strengths[0]));
            others.add(deeds.clone());
            others.add(deeds);
            prop_assert_eq!(others.seen.len(), 2);
        }

        /// Whoever falls just as a division goes to another corps is missing where he would be, had he fallen
        /// before.
        #[test]
        fn losses_come_before_a_division_changes_its_corps(
            seed: u64, asks in prop::collection::vec((0..6_usize, a_mission_at_once(), a_place()), 1..8),
            (moves, to) in (0..6_usize, 0..6_usize), falls in 1..6_usize, which in any::<prop::sample::Index>(),
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            let now = 11 * HOUR;
            for (division, mission, at) in asks {
                is_asked(&mut sectors[division], mission, at, 100, now);
            }
            meets(&mut force, now, &mut sectors);
            let ours = force.flights.iter().filter(|it| it.side == Side::Finns);
            let ours: Vec<_> = ours.map(|it| it.id).collect();
            // Nobody flies if they only asked for drops, for which the Finns have no aircraft.
            prop_assume!(!ours.is_empty());
            let flight = ours[which.index(ours.len())];
            let mut before = force.clone();
            before.loses(flight, falls, false);
            let above = sectors[to].roll.above.clone();
            sectors[moves].roll.above = above;
            let mut others = sectors.clone();
            sectors[0].sky.shot_down.push((flight, falls));
            meets(&mut force, now + MEETS_EVERY, &mut sectors);
            meets(&mut before, now + MEETS_EVERY, &mut others);
            prop_assert_eq!(force.squadrons, before.squadrons);
            prop_assert_eq!(force.flights, before.flights);
        }

        /// A division waits only for a player who commands its corps and hasn't left the aircraft to the Staff,
        /// and only as long as they have time to answer. What they say is done.
        #[test]
        fn the_player_decides_for_their_own_corps(
            seed: u64, which in any::<prop::sample::Index>(), asks in 0..6_usize, mission in a_mission(),
            at in a_place(), is_automatic: bool, says in any::<Option<bool>>(), after in 0..15_u64,
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            prop_assume!(can_fly(&mut force, &mut sectors, asks, mission));
            let led = in_a_corps(&sectors);
            let mut desk = leads_the_corps_of(led[which.index(led.len())], &mut sectors);
            air_is_automatic(&mut sectors, is_automatic);
            let is_the_players = desk.commands(&sectors[asks].roll) && !is_automatic;
            let start = 11 * HOUR;
            is_asked(&mut sectors[asks], mission, at, 100, start);
            let mut heard = Vec::new();
            for minute in 0..=20 {
                let now = start + minute * MEETS_EVERY;
                if let Some(is_allowed) = says.filter(|_| minute == after) {
                    let plan = AirPlan::usual(mission, at);
                    sectors[asks].is_answered_for_aircraft(mission, is_allowed.then_some(plan));
                }
                meets_with(&mut desk, &mut force, now, &mut sectors);
                heard.extend(desk.takes_news());
                let answer = sectors[asks].air_answers().last().map(|it| it.answer);
                let waits = force.requests().len();
                prop_assert_eq!(waits, usize::from(answer.is_none()));
                prop_assert_eq!(sectors[asks].waits_for_aircraft(mission), answer.is_none());
                let is_answered = !is_the_players
                    || says.is_some() && minute >= after
                    || now >= start + ANSWERS_WITHIN;
                prop_assert_eq!(answer.is_some(), is_answered);
                match answer {
                    None => {}
                    Some(Ok(_)) => prop_assert!(!is_the_players || says == Some(true)),
                    Some(Err(why)) => {
                        prop_assert!(is_the_players && says != Some(true));
                        prop_assert_eq!(why, Refusal::CorpsRefuses);
                    }
                }
            }
            let is_heard = is_the_players && (says.is_none() || after > 0);
            let asked = heard.iter().filter(|it| **it == Alert::AirSupportAskedFor).count();
            prop_assert_eq!(asked, usize::from(is_heard), "they hear of it once");
        }

        /// The player sends aircraft wherever they like, and they are those of their own corps.
        #[test]
        fn a_corps_general_sends_their_own_aircraft(
            seed: u64, which in any::<prop::sample::Index>(), mission in a_mission_at_once(), at in a_place(),
            is_automatic: bool,
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            let led = in_a_corps(&sectors);
            let led = led[which.index(led.len())];
            prop_assume!(can_fly(&mut force, &mut sectors, led, mission));
            let mut desk = leads_the_corps_of(led, &mut sectors);
            air_is_automatic(&mut sectors, is_automatic);
            desk.command(crate::CorpsCommand::SendAircraft(AirPlan::usual(mission, at)), 0);
            meets_with(&mut desk, &mut force, 11 * HOUR, &mut sectors);
            let flights = force.flights.iter().filter(|it| it.target == at && it.mission == mission);
            let flights: Vec<_> = flights.filter(|it| it.side == Side::Finns).collect();
            prop_assert_eq!(flights.len(), 1);
            let sent_by = flights[0].division.unwrap();
            prop_assert!(desk.commands(&sectors[sent_by].roll));
            prop_assert!(desk.air_missions().is_empty());
            let fleet = force.fleet(desk.corps().unwrap(), mission.aircraft(), 11 * HOUR);
            prop_assert_eq!(fleet.in_the_air, flights[0].aircraft);
        }

        /// Nobody but the Staff thinks for a corps. It sends fighters only to where bombs have just fallen, and
        /// bombers only to where the supplies of the Soviets come in.
        #[test]
        fn the_staff_guards_what_is_bombed_and_goes_for_supplies(
            seed: u64, which in any::<prop::sample::Index>(), is_automatic: bool, at in a_place(),
            bombed in any::<Option<prop::sample::Index>>(), ago in 0..3 * HOUR, hour in 10..14_u64,
            lost in prop::collection::vec(any::<bool>(), Land::on_the_first_day().len()),
        ) {
            let (mut sectors, mut force) = (front(seed, false), AirForce::new(seed));
            let now = hour * HOUR;
            for (sector, lost) in sectors.iter_mut().zip(&lost) {
                sector.sky.bombed = None;
                if *lost {
                    sector.holders.are_known_from(|_| Side::Soviets);
                }
            }
            let led = in_a_corps(&sectors);
            let mut desk = leads_the_corps_of(led[which.index(led.len())], &mut sectors);
            air_is_automatic(&mut sectors, is_automatic);
            let bombed = bombed.map(|it| it.index(sectors.len()));
            if let Some(it) = bombed {
                sectors[it].sky.bombed = Some((at, now - ago));
            }
            meets_with(&mut desk, &mut force, now, &mut sectors);
            let thinks_for = |division: usize| is_automatic || !desk.commands(&sectors[division].roll);
            let guards = sent_by_a_corps(&force, AirMission::Patrol);
            // A small corps has few, and none can fly on some days.
            let has_fighters = |it: usize| {
                force.fleet(&sectors[it].roll.above[0].leads, Aircraft::Fighters, now).today > 0
            };
            let should = bombed.filter(|it| thinks_for(*it) && ago < BOMBED_LATELY && has_fighters(*it));
            prop_assert_eq!(guards.first().map(|it| (it.division, it.answer.at)), should.map(|it| (it, at)));
            let raids = sent_by_a_corps(&force, AirMission::Interdiction);
            let is_late = daylight_gone(sectors[0].land, now) >= GOES_FOR_THE_REAR_FROM;
            prop_assert!(raids.is_empty() || is_late);
            for raid in &raids {
                prop_assert!(thinks_for(raid.division));
                let mut held = sectors[raid.division].holders.each();
                let is_one = held.any(|(point, side)| {
                    side == Side::Soviets && point.brings_supplies() && point.place == raid.answer.at
                });
                prop_assert!(is_one);
            }
            let has_bombers: Vec<bool> = (0..sectors.len()).map(|it| {
                let its = force.fleet(&sectors[it].roll.above[0].leads, Aircraft::Bombers, now);
                its.in_the_air > 0 || its.ready().is_ok()
            }).collect();
            let all: std::collections::BTreeSet<_> = (0..sectors.len())
                .filter(|it| thinks_for(*it) && lost[*it] && has_bombers[*it])
                .map(|it| sectors[it].roll.above[0].leads.clone())
                .collect();
            prop_assert!(!is_late || raids.len() >= all.len(), "a corps without requests goes for the rear");
        }

    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        /// The Soviets fly as many bombers as they had that day, only while it is light, and never to a place
        /// where nobody fights any more.
        #[test]
        fn the_soviets_fly_by_day_where_there_is_a_war(
            seed: u64, in_a_war: bool, day in 0..104_u64, over in 0..Land::on_the_first_day().len(),
        ) {
            let land = front(seed, in_a_war)[0].land;
            let (mut sectors, mut force) = (front(seed, in_a_war), AirForce::new(seed));
            for sector in &mut sectors[..over] {
                sector.won = Some((Side::Finns, crate::Victory::WipedOut));
            }
            let finnish_airfields = Airfield::all();
            let finnish_airfields = finnish_airfields.iter().filter(|it| it.side() == Side::Finns);
            let finnish_airfields: Vec<Place> = finnish_airfields.map(Airfield::place).collect();
            let mut seen = 0;
            for minute in 0..24 * 60 {
                let now = day * DAY + steps_in(60 * minute);
                let before = force.next_id;
                meets(&mut force, now, &mut sectors);
                let new = force.flights.iter().filter(|it| it.id >= before);
                for flight in new.filter(|it| it.side == Side::Soviets) {
                    prop_assert!(is_flown_in(land, flight.target, flight.arrives_at()));
                    let is_wanted = sectors[over..].iter().any(|sector| {
                        sector.land.points.iter().any(|point| point.place == flight.target)
                    }) || finnish_airfields.contains(&flight.target);
                    prop_assert!(is_wanted);
                    if flight.mission.aircraft() == Aircraft::Bombers {
                        seen += flight.aircraft;
                    }
                }
            }
            let today = force.bombers_today(Day(day));
            let size = records().kinds.bombers.aircraft;
            prop_assert_eq!(force.bombers_flown, today / size * size);
            // Those who would have arrived after dusk or in bad weather stay at home.
            prop_assert!(seen <= today, "{seen} of {today}");
            prop_assert!(in_a_war || seen * 10 >= today * 8, "{seen} of {today}");
        }

    }

    proptest! {
        /// Every whole bomb leaves one crater close to its target, known in one minute and no other one.
        #[test]
        fn each_bomb_leaves_one_crater(
            side in a_side(), mission in a_mission(), target in a_place(), lost in 0..9_usize,
            off in 0..MEETS_EVERY,
        ) {
            let mut force = AirForce::new(0);
            let mut flight = force.has_left(side, mission, target, DAY + off).unwrap();
            flight.aircraft = flight.aircraft.saturating_sub(lost);
            force.flights.push(flight);
            let from = flight.arrives_at() / MEETS_EVERY;
            let until = (flight.arrives_at() + flight.bombs_fall_for()) / MEETS_EVERY + 3;
            let mut all = Vec::new();
            for minute in from..until {
                let new = force.craters(minute * MEETS_EVERY);
                prop_assert!(new.is_empty() || minute * MEETS_EVERY >= flight.arrives_at() + flight.bombs_fall_for());
                all.extend(new);
            }
            prop_assert_eq!(all.len(), flight.whole_bombs());
            prop_assert_eq!(all.len(), flight.aircraft * flight.kind().bombs);
            prop_assert!(all.iter().all(|it| it.distance(target.into()) <= BOMBS_REACH + 0.1));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        /// Flights fight only where they meet and only if there are fighters, each Finnish one once. Whoever is shot down
        /// is missing from his flight and counted, and only fighters shoot anyone down.
        #[test]
        fn flights_fight_where_they_meet(
            seed: u64, mission in a_mission(), escort in 0..9_usize, hunters: bool, target in a_place(),
            off_by in 0..20_000_i32, fighters in a_fighter(),
        ) {
            let mut force = AirForce::new(seed);
            let escort = if mission.can_have_an_escort() { escort } else { 0 };
            let ours = Flight { escort, ..force.has_left(Side::Finns, mission, target, 0).unwrap() };
            let ours = ours.with_types(fighters);
            let there = Place { east: target.east + off_by, ..target };
            let theirs = if hunters { AirMission::Patrol } else { AirMission::CloseSupport };
            let theirs = force.has_left(Side::Soviets, theirs, there, 0).unwrap();
            // Both are over their targets at the same time.
            let now = ours.arrives_at().max(theirs.arrives_at());
            let at_once = |flight: Flight| Flight { leaves_at: now - flight.arrives_at(), ..flight };
            force.flights = vec![at_once(ours), at_once(theirs)];
            let away = force.flights[0].is_at(now).unwrap().distance(force.flights[1].is_at(now).unwrap());
            for round in 0..40 {
                force.flights[0].has_fought = false;
                let before = force.flights.clone();
                let lost = force.lost();
                force.flights_meet(now);
                let fighters = before[0].of(Aircraft::Fighters);
                let meet = away <= MEET_WITHIN && before.iter().all(|it| it.all() > 0)
                    && (fighters > 0 || hunters);
                prop_assert_eq!(force.flights[0].has_fought, meet, "round {}", round);
                let gone = |which: usize| before[which].all() - force.flights[which].all();
                if meet {
                    prop_assert_eq!(force.flights[0].shot_down, gone(1), "they tell of whom they shot down");
                }
                prop_assert_eq!(force.lost(), (lost.0 + gone(0), lost.1 + gone(1)));
                prop_assert_eq!(force.flights[0].types.all(), force.flights[0].all());
                prop_assert!(meet || (gone(0), gone(1)) == (0, 0));
                prop_assert!(fighters > 0 || gone(1) == 0);
                let bombers_gone = before[0].aircraft - force.flights[0].aircraft;
                let is_covered = !hunters || fighters >= before[1].aircraft;
                prop_assert!(mission.aircraft() == Aircraft::Fighters || !is_covered || bombers_gone == 0);
                let after = force.clone();
                force.flights_meet(now);
                prop_assert!(!meet || force == after, "they fight once");
            }
        }

        /// Over many fights, more fighters along with the bombers never cost more bombers, and they shoot down more.
        /// The worse everyone sees, the less happens.
        #[test]
        fn an_escort_protects_the_bombers(
            seed: u64, target in a_place(), bombers in 5..30_usize, hunters in 2..12_usize, blind in 10..60_u32,
            fighters in a_fighter(),
        ) {
            let lost = |escort: usize, chance: u32| {
                let mut force = AirForce::new(seed);
                let ours = force.has_left(Side::Finns, AirMission::Interdiction, target, 0).unwrap();
                let theirs = force.has_left(Side::Soviets, AirMission::Patrol, target, 0).unwrap();
                let now = ours.arrives_at().max(theirs.arrives_at());
                let at_once = |flight: Flight| Flight { leaves_at: now - flight.arrives_at(), chance, ..flight };
                let (ours, theirs) = (at_once(ours), at_once(theirs));
                let (mut finns, mut soviets) = (0, 0);
                for _ in 0..600 {
                    let ours = Flight { aircraft: bombers, escort, ..ours }.with_types(fighters);
                    force.flights = vec![ours, Flight { aircraft: hunters, ..theirs }];
                    force.flights_meet(now);
                    finns += bombers - force.flights[0].aircraft;
                    soviets += hunters - force.flights[1].aircraft;
                }
                (finns, soviets)
            };
            let (alone, half, covered) = (lost(0, 100), lost(hunters / 2, 100), lost(hunters, 100));
            prop_assert!(alone.0 > half.0 && half.0 > covered.0, "{alone:?} {half:?} {covered:?}");
            prop_assert!(covered.0 == 0 && alone.1 == 0 && covered.1 > half.1, "{half:?} {covered:?}");
            let in_fog = lost(0, blind);
            prop_assert!(in_fog.0 < alone.0, "{in_fog:?} {alone:?}");
        }
    }
}
