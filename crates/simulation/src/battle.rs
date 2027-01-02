use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::arms::{Arm, Kit};
use crate::bullet::{Body, Bullet, Landing, Muzzle, ON_HIS_FEET, OwnHit};
use crate::footwork::{Stance, cover_near, own, way_around};
use crate::grenades::FUSE;
use crate::ground::{BARBED_WIRE, LINE};
use crate::jobs::Craft;
use crate::morale::Morale;
use crate::neighbours::Crossfire;
use crate::nerves::Nerves;
use crate::own_men::OwnMan;
use crate::people::Person;
use crate::platoon::Attackers;
use crate::ranks::Departed;
use crate::runners::{Delivery, Message, RUN};
use crate::sight::{Eyes, Shown, Sights};
use crate::skill::{
    self, A_DAY_TEACHES, FINNS_ARE_BETTER_BY, FINNS_SHOOT, LEAST_NERVE, PlayerSkills,
    SOVIETS_SHOOT, Seasoning, Skills, an_attack_teaches, grown,
};
use crate::soldier_tactics::{HARD_TO_FIND, SoldierTactics};
use crate::squad_drill::{Leads, SquadDay, SquadDrill};
use crate::supply::Rations;
use crate::tank::{STAYS_ENGAGED, TANKS, THROWS_WITHIN};
use crate::terrain::Point;
use crate::unit_battle::Odds;
use crate::war::steps_in;
use crate::weather::{CLEAR, IN_THE_DARK, Sight, Winter};
use crate::wounds::{HitBy, Wounds};
use crate::{
    Battlefield, Cover, Formation, Hit, Holes, SeededRandom, Side, Site, Tank, TankState, War,
    Works, wire,
};

/// Men in each squad: seven around a light machine gun, or ten with a submachine gun.
const SQUAD_SIZES: [usize; 4] = [7, 10, 7, 10];
/// Who is where on the ground of a battle.
pub(crate) type Spotted = (Person, Spot);

/// Squads in a platoon before a reserve has come.
pub(crate) const SQUADS: usize = SQUAD_SIZES.len();
const IN_THE_SQUADS: usize = {
    let [first, second, third, fourth] = SQUAD_SIZES;
    first + second + third + fourth
};
/// Men in a squad on average.
pub(crate) const A_SQUAD: usize = IN_THE_SQUADS.div_ceil(SQUADS);
const RUNNERS: usize = 2;
/// The Platoon Leader, the sergeant, the runners and the squads.
pub(crate) const PLATOON: usize = 2 + RUNNERS + IN_THE_SQUADS;
/// With no more men than this in any squad, the sergeant and the runners have to fight in one.
const NEEDS_EVERYONE: usize = 3;
/// How far the middles of two squads are apart, in metres.
const BETWEEN_SQUADS: f32 = 27.0;
/// The player isn't told again to hold a place this close to the one they know, in metres.
const SAME_PLACE: f32 = 10.0;
/// Where the sergeant and the runners stand, to the right of the Platoon Leader.
const SERGEANT: f32 = -2.0;
const FIRST_RUNNER: f32 = 2.0;
const NEXT_RUNNER: f32 = 1.5;
pub(crate) const MEN_IN_THE_RESERVE: usize = 12;
const ENGINEERS: usize = 2;
/// Carries the radio, in the middle of his squad.
const RADIO_MAN: usize = 5;
/// The squad he belongs to at first.
const HAS_THE_RADIO: usize = 1;
pub(crate) const MEN_IN_A_WAVE: usize = 50;
/// How wide and deep a Soviet squad is that bunches up, in metres.
const BUNCH: f32 = 8.0;
/// Men in a Soviet squad.
pub(crate) const MEN_IN_A_SECTION: usize = 12;
pub(crate) const WAVES: usize = 3;
pub(crate) const FIRST_WAVE: RangeInclusive<u64> = steps_in(20 * 60)..=steps_in(40 * 60);
pub(crate) const BETWEEN_WAVES: RangeInclusive<u64> = steps_in(60 * 60)..=steps_in(100 * 60);
/// Attackers start between the edge and here.
pub(crate) const NEAREST_START: f32 = -75.0;
/// A wave turns back once this many of its men have fallen.
pub(crate) const WAVE_BREAKS_AT: usize = 30;
/// Squads that keep down open fire at infantry this close to the line.
pub(crate) const SQUADS_OPEN_FIRE_WITHIN: f32 = 45.0;
/// The line is lost once this many Soviets are past it.
pub(crate) const BREAKTHROUGH: usize = 15;

pub(crate) const FIELD_EDGE: f32 = Battlefield::FIELD_WIDTH / 2.0;
/// Anyone further back than this has left the line.
pub(crate) const BEHIND_THE_LINE: f32 = LINE + 15.0;
pub(crate) const REAR: f32 = 85.0;
/// Where the squads of a platoon on the move are: how far to the right of its leader and behind them.
const FOLLOW_AT: [(f32, f32); 5] = [
    (-15.0, 4.0),
    (15.0, 8.0),
    (-18.0, 19.0),
    (13.0, 24.0),
    (-3.0, 36.0),
];
/// A squad follows once its leader is this far from where it was told to stay, in metres.
const LEAVES_BEHIND: f32 = 300.0;
pub(crate) const EDGE: f32 = Battlefield::SIDE / 2.0 - 3.0;

pub(crate) const FURTHEST_SHOT: f32 = 110.0;
/// How long others know at night where a shot has flashed.
pub(crate) const FLASHES: u64 = steps_in(3);
/// Chance to hit someone in the open at no distance, for someone new on either side who shoots as well as
/// most of them do.
pub(crate) const FINNISH_AIM: f32 = 0.11;
pub(crate) const SOVIET_AIM: f32 = 0.045;
/// The Platoon Leader is played by hand, so their shots count for more.
const LEADER_AIM: f32 = 0.5;
const LEADER_AIM_RADIUS: f32 = 4.0;
pub(crate) const MACHINE_GUN_RELOAD: RangeInclusive<u64> = steps_in(1)..=steps_in(2);
/// How much of the chance to be hit is left for men who keep down.
const KEEPING_DOWN: f32 = 0.3;
/// Attackers can't see men who keep down until they are this close.
pub(crate) const FINDS_HIDDEN_WITHIN: f32 = 25.0;
/// How much of the chance to be hit is left behind a tank, and how close to it that is.
const BEHIND_A_TANK: f32 = 0.4;
/// No squad that shoots before it goes in gets closer to the enemy than this, in metres.
pub(crate) const CLOSES_IN_TO: f32 = 25.0;
/// The same for an attacker who lies down to shoot while others run.
pub(crate) const LIES_DOWN: f32 = 0.6;
/// How much closer attackers start who follow their own shells.
const BEHIND_THE_SHELLS: f32 = 25.0;
/// Chance for each step that an attacker with charges this close to a bunker blows it up.
const REACHES_A_BUNKER_WITHIN: f32 = 8.0;
const BLOWS_UP_A_BUNKER: f32 = 0.01;
const BEHIND: f32 = 10.0;
/// How long someone takes to work the bolt and aim again.
pub(crate) const NEXT_ROUND: RangeInclusive<u64> = steps_in(3)..=steps_in(7);
/// How long someone waits who has a friend in the way, until he looks again.
const LOOKS_AGAIN: u64 = steps_in(1) / 2;
/// A round from a rifle takes this long on average, with the time for new clips and to find the
/// next target. That comes close to the 10 a minute of the Soviet manual.
pub(crate) const RIFLE_TAKES: RangeInclusive<u64> = steps_in(4)..=steps_in(43) / 5;
/// How much more often a round from a rifle hits than one of a machine gun, because each is aimed.
/// Attackers load while they run, so they fire about as often as they could with any rifle.
pub(crate) const AIMED: f32 = 1.4;
/// How fast the player works the bolt.
pub(crate) const BOLT: u64 = steps_in(2);
/// How often men in a trench win hand to hand against men as good as they are.
pub(crate) const TRENCH_WINS: f32 = 0.6;
/// Rounds in a burst from a machine gun. Each one is aimed at someone this close to the target, and hits
/// this much less often than a rifle.
pub(crate) const BURST: usize = 6;
pub(crate) const SWEPT: f32 = 4.0;
pub(crate) const SPRAYED: f32 = 0.25;
/// Attackers take turns running and shooting, each for this long.
pub(crate) const BOUND: u64 = steps_in(6);
/// How much later the next squad starts, so that they don't all stop together.
const BETWEEN_SECTIONS: u64 = steps_in(5);
/// Sets where an attacker lies down, and which half of his squad he belongs to.
const RHYTHMS: RangeInclusive<u64> = 0..=2 * BOUND - 1;
/// How much of their pace attackers keep in barbed wire.
const TANGLED: f32 = 0.25;
/// Attackers cut the barbed wire here, by x, with this many men in each place.
pub(crate) const CUTS_AT: [f32; 2] = [-25.0, 25.0];
pub(crate) const CUTTERS: usize = 3;
/// They don't cut it where there is a gap this close already.
const CLOSE_TO_A_GAP: f32 = 15.0;
/// How far in front of the barbed wire someone stands who cuts it.
const IN_FRONT_OF_IT: f32 = 1.0;
/// The others lie down between here and this much further back until there is a gap, and shoot.
pub(crate) const COVERS_FROM: f32 = -4.0;
const COVERS_DEPTH: u64 = 12;
/// From here on they make for the gap.
const SEES_THE_GAP_FROM: f32 = -25.0;
/// How much of the chance to be hit is left for whoever runs while the other half of his squad shoots.
const COVERED: f32 = 0.75;
/// How well attackers aim at a trench in which they can't see anyone.
pub(crate) const BLINDLY: f32 = 0.5;
/// Attackers who are past the barbed wire go for any Finn this close.
pub(crate) const STORMS_WITHIN: f32 = 30.0;
/// Two enemies this close fight hand to hand, and each step has this chance to end it for one.
pub(crate) const HAND_TO_HAND: f32 = 2.5;
pub(crate) const ONE_FALLS: f32 = 0.02;
/// Charges against tanks that each man carries.
const CHARGES: u32 = 1;
const LEADER_CHARGES: u32 = 3;

pub(crate) const MARCH: f32 = pace(1.6);
pub(crate) const ATTACK: f32 = pace(1.4);
/// The last metres to the trench.
pub(crate) const STORM: f32 = pace(2.5);
const LEADER_RUN: f32 = pace(3.5);
const HUNT: f32 = pace(3.0);
/// Whoever is further from the Platoon Leader than this isn't with the platoon, in metres.
const STAYS_WITHIN: f32 = 300.0;
const FLEES: f32 = pace(3.0);
/// Whoever is faster than this loses their breath, and gets it back otherwise.
pub(crate) const TIRES_FROM: f32 = pace(2.0);
/// How long someone new can run until they have none left, and how long it takes to get all of it back.
const BREATH_LASTS: f32 = steps_in(60) as f32;
const BREATH_COMES_BACK: f32 = steps_in(90) as f32;
/// With less than this left, they get slower.
const SHORT_OF_BREATH: f32 = 0.2;

pub(crate) const fn pace(metres_per_second: f32) -> f32 {
    metres_per_second / War::STEPS_PER_SECOND as f32
}

/// A point on the ground, in metres from the middle of the Battlefield. The Soviets come from -z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub x: f32,
    pub z: f32,
}

impl Spot {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn distance(self, other: Self) -> f32 {
        // This is asked all day long, and `hypot` is many times slower. Working in `f64` gives the same result.
        let (x, z) = (f64::from(self.x - other.x), f64::from(self.z - other.z));
        (x * x + z * z).sqrt() as f32
    }

    pub(crate) fn among_trees(self) -> bool {
        self.z.abs() > FIELD_EDGE
    }

    fn on_the_battlefield(self) -> Self {
        Self::new(self.x.clamp(-EDGE, EDGE), self.z.clamp(-EDGE, EDGE))
    }

    /// The way someone here faces to look at `other`, in radians turned left from -z.
    pub(crate) fn heading_to(self, other: Self) -> f32 {
        (self.x - other.x).atan2(self.z - other.z)
    }

    pub(crate) fn between(self, other: Self, part: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * part,
            self.z + (other.z - self.z) * part,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Leader,
    /// A Finn in this squad, counted from 0. The reserve is the last squad.
    Finn(usize),
    /// Stays with the Platoon Leader, and takes their place if they fall.
    Sergeant,
    /// Stays with the Platoon Leader, and carries Orders and Reports.
    PlatoonRunner,
    /// Sent from Headquarters to repair the wire. He doesn't fight.
    Engineer,
    /// Brings an Order from Headquarters. He doesn't fight either.
    Runner,
    /// A Soviet in this wave, counted from 0.
    Soviet(usize),
}

impl Role {
    pub fn is_soviet(self) -> bool {
        matches!(self, Self::Soviet(_))
    }

    pub(crate) fn is_in_the_platoon(self) -> bool {
        self == Self::Leader || self.is_led()
    }

    /// Whether the Platoon Leader commands him.
    pub(crate) fn is_led(self) -> bool {
        matches!(self, Self::Finn(_) | Self::Sergeant | Self::PlatoonRunner)
    }

    /// The Finnish squad this one belongs to.
    pub(crate) fn squad(self) -> Option<usize> {
        match self {
            Self::Finn(squad) => Some(squad),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub(crate) person: Person,
    pub role: Role,
    pub fallen: bool,
    pub spot: Spot,
    /// Where they were a step ago, so that they can be drawn between steps.
    pub was: Spot,
    /// Radians turned left from -z.
    pub heading: f32,
    pub(crate) goal: Spot,
    pub(crate) ready_at: u64,
    /// Until when others see at night where he has just fired.
    pub(crate) flashes_until: u64,
    pub kit: Kit,
    pub wounds: Wounds,
    /// From 1 down to 0 for someone who can't run any more.
    pub(crate) breath: f32,
    /// Which squad of its wave a Soviet belongs to, counted from 0.
    pub(crate) section: usize,
    /// Sets where an attacker lies down, and which half of his squad he belongs to.
    pub(crate) rhythm: u64,
    pub radio_man: bool,
    /// Where an attacker cuts the barbed wire, by x.
    pub(crate) cuts: Option<f32>,
    errand: Option<Errand>,
    pub(crate) delivery: Option<Delivery>,
    /// Charges they still carry against tanks.
    pub charges: u32,
    pub(crate) next_throw_at: u64,
    /// The tank they have been sent after, counted from 0.
    pub(crate) hunts: Option<usize>,
    pub(crate) morale: Morale,
    pub(crate) skills: Skills,
    pub(crate) leads: Leads,
    /// What his squad does well, thanks to whoever leads it now.
    pub(crate) drill: SquadDrill,
    /// Whether they run to the rear against their Orders.
    pub flees: bool,
    /// Whether this is a Soviet whose attack has been beaten.
    pub(crate) goes_home: bool,
    /// Whether the player is him.
    pub by_hand: bool,
    /// When those who saw him run shouted at him to stop.
    pub(crate) halted_at: Option<u64>,
    /// Whether he has been sent off on his own.
    pub(crate) on_a_job: bool,
    /// Whether those around them have noticed that they fell.
    pub(crate) is_missed: bool,
    /// How he keeps himself where he stops.
    pub(crate) stops: Stance,
    /// Someone in nobody's fight sets off then, and gets so far in one step.
    pub(crate) sets_off_at: u64,
    pub(crate) strides: f32,
    /// The next place on his way, and when he looks for another one.
    heads_for: Spot,
    pub(crate) picks_at: u64,
    /// How far to the side of their place a very good soldier keeps after firing, and until when they
    /// are on the way there.
    pub(crate) aside: f32,
    pub(crate) moves_until: u64,
    /// How good he is at the job he has: the radio, a machine gun or repairs.
    pub(crate) craft: Craft,
    /// Whether he helps his squad's machine gunner, and takes over from him.
    pub assists: bool,
    /// How many men of his own side he has been seen to hit today, and whether that was murder.
    pub(crate) own_men_hit: u32,
    pub(crate) has_murdered: bool,
    /// How much bullets and shells that only just missed him trouble him, from 0 to 1.
    pub(crate) startled: f32,
    /// For how many more steps he hides from shells.
    pub(crate) ducks_for: u64,
    /// What he hides behind, and how.
    pub(crate) cover: Option<(Spot, Stance)>,
}

/// A run to Headquarters and back with a Report.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Errand {
    /// Which Report, counted from 0.
    report: usize,
    /// Whether he is killed beyond the Battlefield, which nobody knows until he is overdue.
    killed: bool,
    back_at: u64,
    /// Whether he has left the Battlefield.
    gone: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub from: Spot,
    pub to: Spot,
    pub weapon: Weapon,
    pub(crate) at: u64,
    /// How high above the ground it ends, in metres.
    pub ends_above: f32,
}

impl Shot {
    /// Where shots end that aren't aimed by the player's eyes.
    pub(crate) const AT_THE_BELT: f32 = 0.6;

    /// How many steps ago it was fired.
    pub fn age(&self, now: u64) -> u64 {
        now - self.at
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weapon {
    Rifle,
    /// A burst from a bunker or a tank.
    MachineGun,
    Cannon,
    /// Thrown at a tank.
    Charge,
    /// Thrown at men. It bursts where it ends once its fuse has burned down.
    Grenade,
}

impl Weapon {
    /// For how many steps a shot can be seen.
    pub fn shows_for(self) -> u64 {
        match self {
            Self::Rifle => 4,
            Self::Charge => 10,
            Self::MachineGun => 14,
            Self::Cannon => 20,
            Self::Grenade => FUSE + steps_in(1),
        }
    }
}

/// What a squad has been told to do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Task {
    Hold(Spot),
    /// Go there in turns, while the others shoot.
    Attack(Spot),
    Follow,
}

impl Task {
    /// Where the squad is to be, unless it follows someone.
    pub(crate) fn place(self) -> Option<Spot> {
        match self {
            Self::Hold(spot) | Self::Attack(spot) => Some(spot),
            Self::Follow => None,
        }
    }

    pub(crate) fn is_measured_from(self, from: &Site, to: &Site) -> Self {
        match self {
            Self::Hold(spot) => Self::Hold(from.moved(spot, to)),
            Self::Attack(spot) => Self::Attack(from.moved(spot, to)),
            Self::Follow => Self::Follow,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    /// The platoon still held the line at dark.
    Held,
    /// The Soviets broke through a line that was still defended.
    Overrun,
    /// The platoon left the line.
    GivenUp,
}

/// Something that happened in the fight during one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    AttackBegan,
    AttackBeaten,
    /// The Platoon Leader, whoever plays them.
    LeaderFell,
    /// The player, while they are in a squad.
    PlayerFell,
    /// Someone has been told to stop running.
    Halted,
    /// So has the player.
    PlayerHalted,
    /// A runner fell on the Battlefield with this Report, which would have got through.
    RunnerFell(usize),
    RunnerPresumedDead,
    /// A Runner has brought this to whom it was for.
    Delivered(Message),
    /// He fell or ran away before that.
    MessageLost(Message),
    TankDestroyed,
    BunkerLost,
    TankGunLost,
    /// The first men run, against their Orders.
    MenRan,
    SquadRan,
    /// Someone has been seen to hit a man of his own side.
    OwnManHit {
        by_the_player: bool,
        role: Role,
        what: OwnMan,
    },
}

/// The fight for the platoon's strongpoint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    /// The Platoon Leader comes first.
    pub(crate) fighters: Vec<Fighter>,
    pub(crate) tanks: Vec<Tank>,
    pub(crate) works: Works,
    pub(crate) tasks: Vec<Task>,
    /// Which squads keep down instead of shooting.
    pub(crate) down: Vec<bool>,
    /// Which squads stay ready but don't shoot.
    pub(crate) holds_fire: Vec<bool>,
    pub(crate) days: Vec<SquadDay>,
    /// The squad that the player leads in person, if they aren't the Platoon Leader.
    pub(crate) led: Option<usize>,
    /// The squad that the player is a soldier of, under its own Squad Leader.
    pub(crate) serves: Option<usize>,
    /// What the Platoon Leader wants that squad to do.
    pub(crate) wanted: Task,
    /// Whether they have changed their mind about that since the player was last told.
    wants_something_else: bool,
    /// Whether the player crouches, and whether the enemy hardly sees them for it.
    crouches: bool,
    pub(crate) is_hidden: bool,
    /// Whether the Platoon Leader keeps down too. They do while every squad does, unless they shoot.
    leader_down: bool,
    /// When the platoon last fired, which gives it away to the tanks.
    pub(crate) last_fire_at: u64,
    /// How many destroyed tanks the player has been told of.
    destroyed_told: usize,
    /// Which way the Platoon Leader goes, and the player if they lead a squad.
    walk: Spot,
    walk_by_hand: Spot,
    waves_sent: usize,
    pub(crate) next_wave_at: u64,
    /// The wave that comes next, or that is here.
    wave: Attackers,
    /// Finns who had fallen before it came.
    lost_before: usize,
    /// Tanks destroyed before this wave came.
    destroyed_before: usize,
    /// Soviets of this wave who fell on the days before.
    fallen_before: usize,
    /// Wrecks from the days before.
    pub(crate) old_wrecks: usize,
    /// Whether the waves come from the sector instead of by themselves.
    pub(crate) in_the_sector: bool,
    /// Which step it is while it is dark.
    dark: Option<u64>,
    /// How far one sees through the air now, in metres.
    visibility: f32,
    /// Where the Soviets of this wave wait for the platoon, if they don't come to it.
    they_stay_at: Option<Spot>,
    /// How far men get on skis in one step here, while the platoon is on its way over the country.
    pub(crate) on_the_way: Option<f32>,
    /// The same for a player who marches without the platoon, and for the squad that they lead.
    pub(crate) marches_by_hand: Option<f32>,
    pub(crate) wave_fighting: bool,
    past_the_line: usize,
    /// The line is lost once this many are past it.
    breakthrough: usize,
    pub(crate) shots: Vec<Shot>,
    /// What is in the air, and where bullets have just struck.
    pub(crate) bullets: Vec<Bullet>,
    pub(crate) landings: Vec<Landing>,
    /// Everyone near who is in nobody's fight, while a bullet of the player's flies, and whom of them it has
    /// hit.
    #[serde(skip)]
    pub(crate) others: Vec<Formation>,
    #[serde(skip)]
    pub(crate) hits_away: Vec<Hit>,
    /// Who has just hit a man of his own side.
    #[serde(skip)]
    pub(crate) own_hits: Vec<OwnHit>,
    /// What decides who runs. In a battle on its own, without the sector, nobody does.
    pub(crate) nerves: Option<Nerves>,
    /// Rounds that those behind the fight can still bring, and those they have brought since that was last
    /// counted.
    pub(crate) rations: Rations,
    brought: Rations,
    /// The part of their rounds that the Soviets of the next wave come with.
    soviets_bring: f32,
    #[serde(skip)]
    pub(crate) crossfire: Crossfire,
    /// Where the men of the next wave already are, if they were close before it began.
    pub(crate) comes_from: Vec<Spotted>,
    pub(crate) tanks_come_from: Vec<Spotted>,
    /// Where shells have left holes, on the map.
    pub(crate) holes: Holes,
    #[serde(skip)]
    pub(crate) sights: Sights,
    /// Soviets who have gone out of this battle in its last step.
    #[serde(skip)]
    pub(crate) departed: Departed,
    /// Who has just gone from here for good, or to where nobody follows them.
    #[serde(skip)]
    pub(crate) left: Vec<Person>,
}

impl Battle {
    pub(crate) fn new(random: &mut SeededRandom) -> Self {
        let tasks: Vec<Task> = (0..SQUADS)
            .map(|squad| Task::Hold(Spot::new(along_the_line(squad, SQUADS), LINE)))
            .collect();
        let mut battle = Self {
            fighters: vec![Fighter::new(Role::Leader, Spot::new(0.0, LINE + 2.0), 0)],
            tanks: Vec::new(),
            works: Works::new(),
            tasks,
            down: vec![false; SQUADS],
            holds_fire: vec![false; SQUADS],
            days: vec![SquadDay::default(); SQUADS],
            led: None,
            serves: None,
            wanted: Task::Follow,
            wants_something_else: false,
            crouches: false,
            is_hidden: false,
            leader_down: false,
            last_fire_at: 0,
            destroyed_told: 0,
            walk: Spot::new(0.0, 0.0),
            walk_by_hand: Spot::new(0.0, 0.0),
            waves_sent: 0,
            next_wave_at: random.pick(FIRST_WAVE),
            wave: Attackers::new(MEN_IN_A_WAVE, TANKS[0]),
            lost_before: 0,
            destroyed_before: 0,
            fallen_before: 0,
            old_wrecks: 0,
            in_the_sector: false,
            dark: None,
            visibility: CLEAR,
            they_stay_at: None,
            on_the_way: None,
            marches_by_hand: None,
            wave_fighting: false,
            past_the_line: 0,
            breakthrough: BREAKTHROUGH,
            shots: Vec::new(),
            bullets: Vec::new(),
            landings: Vec::new(),
            others: Vec::new(),
            hits_away: Vec::new(),
            own_hits: Vec::new(),
            nerves: None,
            rations: Rations::PLENTY,
            brought: Rations::default(),
            soviets_bring: 1.0,
            crossfire: Crossfire::default(),
            comes_from: Vec::new(),
            tanks_come_from: Vec::new(),
            holes: Holes::default(),
            sights: Sights::default(),
            departed: Departed::default(),
            left: Vec::new(),
        };
        for squad in 0..SQUADS {
            for man in 0..size_of(squad) {
                let spot = battle.post_of(squad, man);
                let mut finn = Fighter::new(Role::Finn(squad), spot, 0);
                finn.radio_man = (squad, man) == (HAS_THE_RADIO, RADIO_MAN);
                battle.fighters.push(finn);
            }
        }
        let with_the_leader = [Role::Sergeant].into_iter();
        for role in with_the_leader.chain([Role::PlatoonRunner; RUNNERS]) {
            let spot = battle.next_post_of(role);
            battle.fighters.push(Fighter::new(role, spot, 0));
        }
        battle.is_equipped();
        battle.knows_its_jobs(Craft::TRAINED, Craft::TRAINED);
        battle
    }

    /// A platoon of this many men, whose attackers come from the sector. Their Morale is about this
    /// much.
    pub(crate) fn in_the_sector(
        men: usize,
        morale: Morale,
        nerves: Nerves,
        random: &mut SeededRandom,
    ) -> Self {
        let mut battle = Self::new(random);
        battle.nerves = Some(nerves);
        for man in &mut battle.fighters {
            man.is_a_finn(morale.of_one(random), random);
        }
        battle.in_the_sector = true;
        battle.next_wave_at = u64::MAX;
        while battle.alive() > men {
            battle.loses_a_place();
        }
        while battle.alive() < men {
            let role = battle.is_missing();
            let spot = battle.next_post_of(role);
            let morale = morale.of_one(random);
            battle.man_joins(role, spot, morale, random);
        }
        battle.is_equipped();
        battle
    }

    /// The Platoon Leader has these Skills, and has been through this much, from 0 to 1.
    pub(crate) fn leader_is(&mut self, who: (Skills, f32)) {
        let leader = &mut self.fighters[0];
        leader.morale = leader.morale.with_nerve(1.0);
        leader.is(who);
    }

    /// A lost attack teaches the Platoon Leader as much as one that was beaten.
    pub(crate) fn leader_learns_from_defeat(&mut self) {
        if self.wave_fighting {
            let losses = self.part_lost();
            self.fighters[0].morale.learns(an_attack_teaches(losses));
        }
    }

    /// The part of the platoon that this attack has cost.
    fn part_lost(&self) -> f32 {
        let lost = self.losses() - self.lost_before;
        lost as f32 / (self.alive() + lost) as f32
    }

    /// How well the Platoon Leader leads, where 1 is someone new.
    pub(crate) fn leading(&self) -> f32 {
        grown(self.leader().morale.experience())
    }

    /// Squads make up their minds faster if someone experienced leads them.
    pub(crate) fn shortens(&self, hesitation: u64) -> u64 {
        (hesitation as f32 / self.leading()).round() as u64
    }

    fn loses_a_place(&mut self) -> Fighter {
        let goes = self.is_spared();
        self.fighters.remove(goes)
    }

    /// The first to go if there are fewer men: the last of the squad with the most for its size, or
    /// someone with the Platoon Leader if the squads need everyone.
    fn is_spared(&self) -> usize {
        let last = |role: Role| {
            let is_left = |man: &Fighter| man.role == role && !man.fallen && !man.by_hand;
            self.fighters.iter().rposition(is_left)
        };
        let squads = 0..self.squads();
        let with_the_leader = if squads.clone().all(|it| self.men_in(it) <= NEEDS_EVERYONE) {
            last(Role::PlatoonRunner).or_else(|| last(Role::Sergeant))
        } else {
            None
        };
        let strongest = squads.max_by(|a, b| self.part_of(*a).total_cmp(&self.part_of(*b)));
        let strongest = Role::Finn(strongest.expect("there are squads"));
        with_the_leader
            .or_else(|| last(strongest))
            .expect("the strongest squad has men")
    }

    /// Where a new man is needed most.
    fn is_missing(&self) -> Role {
        let weakest = self.weakest_squad();
        let there = |role: Role| self.count(|man| man.role == role && !man.fallen);
        if self.men_in(weakest) < NEEDS_EVERYONE {
            Role::Finn(weakest)
        } else if there(Role::Sergeant) == 0 {
            Role::Sergeant
        } else if there(Role::PlatoonRunner) < RUNNERS {
            Role::PlatoonRunner
        } else {
            Role::Finn(weakest)
        }
    }

    /// Where the next man in this role belongs.
    fn next_post_of(&self, role: Role) -> Spot {
        match role {
            Role::Finn(squad) => self.post_of(squad, self.strength(squad)),
            _ => self.beside_the_leader(role, self.count(|man| man.role == role && !man.fallen)),
        }
    }

    /// Where the sergeant stands, or this runner, counted from 0.
    /// Once the Platoon Leader has fallen, they stay with a squad.
    fn beside_the_leader(&self, role: Role, man: usize) -> Spot {
        let leader = if self.leader().fallen {
            self.middle_post_of(Role::Finn(HAS_THE_RADIO))
        } else {
            self.leader().spot
        };
        let aside = match role {
            Role::Sergeant => SERGEANT,
            _ => FIRST_RUNNER + NEXT_RUNNER * man as f32,
        };
        self.on_the_ground(Spot::new(leader.x + aside, leader.z))
    }

    /// Finns of the platoon who haven't fallen, wherever they are.
    pub(crate) fn alive(&self) -> usize {
        self.count(|man| man.role.is_in_the_platoon() && !man.fallen)
    }

    /// How many of both sides have not fallen.
    pub(crate) fn standing(&self) -> usize {
        self.count(|man| !man.fallen)
    }

    /// Soviets from the sector attack at this time.
    pub(crate) fn will_be_attacked(&mut self, at: u64, attackers: Attackers) {
        self.next_wave_at = at;
        self.wave = attackers;
        self.they_stay_at = None;
        self.past_the_line = 0;
        self.breakthrough = (attackers.men * BREAKTHROUGH).div_ceil(MEN_IN_A_WAVE);
    }

    /// So many are left of those who will attack.
    pub(crate) fn expects(&mut self, (men, tanks): (usize, usize)) {
        (self.wave.men, self.wave.tanks) = (men, tanks);
        self.breakthrough = (men * BREAKTHROUGH).div_ceil(MEN_IN_A_WAVE);
    }

    /// How much closer behind their own shells the next wave sets out.
    pub(crate) fn wave_starts_ahead(&self) -> f32 {
        if self.wave.drill.follows_the_barrage {
            BEHIND_THE_SHELLS
        } else {
            0.0
        }
    }

    /// Someone who had already left this battle has fallen.
    pub(crate) fn loses_one_who_left(&mut self) {
        self.fallen_before += 1;
    }

    /// Has each man and tank named who has no name yet.
    pub(crate) fn names(&mut self, mut name: impl FnMut(&mut Person)) {
        for man in &mut self.fighters {
            name(&mut man.person);
        }
        for tank in &mut self.tanks {
            name(&mut tank.person);
        }
    }

    /// Everyone is where they were before this fight, and goes on from there.
    pub(crate) fn begins_from(&mut self, side: Side, (men, tanks): (&[Spotted], &[Spotted])) {
        let is_soviet = side == Side::Soviets;
        let waits = self.they_stay_at.is_some();
        let its = self
            .fighters
            .iter_mut()
            .filter(|man| man.role.is_soviet() == is_soviet && !matches!(man.role, Role::Runner));
        for (man, (person, spot)) in its.zip(men) {
            man.person = *person;
            (man.spot, man.was) = (*spot, *spot);
            if is_soviet {
                man.goal = if waits {
                    *spot
                } else {
                    Spot::new(spot.x, EDGE)
                };
            }
        }
        for (tank, (person, spot)) in self.tanks.iter_mut().zip(tanks) {
            tank.person = *person;
            *tank = tank.from(Some(spot));
        }
    }

    /// The platoon goes for Soviets who stay where they are.
    pub(crate) fn will_meet(&mut self, at: u64, soviets: Attackers, there: Spot) {
        self.will_be_attacked(at, soviets);
        self.they_stay_at = Some(there);
    }

    /// The Soviets have gone on or been left behind, and the platoon is alone again.
    pub(crate) fn is_left_alone(&mut self) {
        let departed = &mut self.departed;
        self.fighters.retain(|fighter| {
            let stays = fighter.fallen || !fighter.role.is_soviet();
            if !stays {
                departed
                    .men
                    .push((fighter.person, fighter.spot, fighter.goes_home));
            }
            stays
        });
        for tank in self.tanks.iter_mut().filter(|tank| tank.runs()) {
            departed
                .tanks
                .push((tank.person, tank.spot, tank.returns()));
            tank.leaves();
        }
        if self.next_wave_at != u64::MAX {
            // They never got here.
            self.waves_sent += 1;
            (self.fallen_before, self.destroyed_before) = (0, self.wrecks());
        }
        self.wave_fighting = false;
        self.next_wave_at = u64::MAX;
        self.past_the_line = 0;
    }

    /// Whether the Platoon Leader has left the ground that is fought over, on any side, with most of the
    /// men.
    pub(crate) fn has_got_away(&self) -> bool {
        const FAR: f32 = 60.0;
        let is_ours = |man: &Fighter| man.role.is_in_the_platoon();
        let is_far = |spot: Spot| spot.x.abs() > FAR || spot.z.abs() > FAR;
        let away = self.count(|man| is_ours(man) && !man.fallen && is_far(man.spot));
        let leader = self.leader().spot;
        self.is_attacked() && leader.x.abs().max(leader.z.abs()) >= EDGE && away * 2 >= self.alive()
    }

    /// Everyone who can be led stays within the map.
    pub(crate) fn stays_within(&mut self, nearest: impl Fn(Spot) -> Spot) {
        for man in &mut self.fighters {
            if man.role.is_in_the_platoon() {
                man.spot = nearest(man.spot);
            }
        }
    }

    /// Only a battle outside the sector has an end to its ground.
    pub(crate) fn on_the_ground(&self, spot: Spot) -> Spot {
        if self.in_the_sector {
            spot
        } else {
            spot.on_the_battlefield()
        }
    }

    /// Whether he is the player, or a man of the squad that they lead.
    fn goes_with_the_player(&self, man: &Fighter) -> bool {
        man.by_hand || self.led.is_some_and(|squad| man.role == Role::Finn(squad))
    }

    /// Where the platoon is: the middle of everyone who is left. Whoever marches off with the player isn't
    /// with it.
    pub(crate) fn middle(&self) -> Spot {
        let leader = self.leader().spot;
        let is_off = |man: &&Fighter| {
            self.goes_with_the_player(man) && man.spot.distance(leader) > STAYS_WITHIN
        };
        let men = self.fighters.iter().filter(|man| !is_off(man));
        let men = men.filter(|man| man.role.is_in_the_platoon() && !man.fallen && man.is_here());
        let (mut x, mut z, mut count) = (0.0, 0.0, 0);
        for man in men {
            x += man.spot.x;
            z += man.spot.z;
            count += 1;
        }
        let count = count.max(1) as f32;
        Spot::new(x / count, z / count)
    }

    /// Goes on in the same place, measured from another piece of ground. Whoever would be too far
    /// off comes along, and squads whose post is too far off follow their leader.
    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        let turn = from.turn() - to.turn();
        for man in &mut self.fighters {
            man.was = from.moved(man.was, to);
            man.spot = from.moved(man.spot, to);
            man.goal = from.moved(man.goal, to);
            man.cover = (man.cover).map(|(spot, stance)| (from.moved(spot, to), stance));
            man.picks_at = 0;
            man.heading += turn;
        }
        for tank in &mut self.tanks {
            tank.is_measured_from(from, to);
        }
        let leader = self.leader().spot;
        for (squad, task) in self.tasks.iter_mut().enumerate() {
            let is_with_the_player = self.led == Some(squad);
            let moved = task.is_measured_from(from, to);
            *task = match moved.place() {
                Some(there) if !is_with_the_player && there.distance(leader) > LEAVES_BEHIND => {
                    Task::Follow
                }
                _ => moved,
            };
        }
        self.wanted = self.wanted.is_measured_from(from, to);
        self.shots.retain(|shot| shot.weapon == Weapon::Grenade);
        for grenade in &mut self.shots {
            grenade.from = from.moved(grenade.from, to);
            grenade.to = from.moved(grenade.to, to);
        }
        for bullet in &mut self.bullets {
            bullet.is_measured_from(from, to);
        }
        for landing in &mut self.landings {
            landing.is_measured_from(from, to);
        }
        let here = from.moved(Spot::new(0.0, 0.0), to);
        for walk in [&mut self.walk, &mut self.walk_by_hand] {
            let there = from.moved(*walk, to);
            *walk = Spot::new(there.x - here.x, there.z - here.z);
        }
    }

    /// Where the Soviets of this wave wait, if they don't come to the platoon.
    pub(crate) fn waits_at(&self) -> Option<Spot> {
        self.they_stay_at
    }

    /// This attack began earlier, so its men have come this much closer and only so many of them and
    /// their tanks are left.
    pub(crate) fn has_gone_on(&mut self, (men, tanks): (usize, usize), closer: f32) {
        self.fallen_before = self.wave.men - men;
        let mut soviets = 0;
        self.fighters.retain(|man| {
            soviets += usize::from(man.role.is_soviet());
            !man.role.is_soviet() || soviets <= men
        });
        self.wave.tanks = tanks;
        self.tanks.truncate(tanks);
        let soviets = self.fighters.iter_mut();
        for man in soviets.filter(|man| man.role.is_soviet()) {
            man.spot.z += closer;
            man.was = man.spot;
        }
        for tank in &mut self.tanks {
            tank.spot.z += closer;
            tank.was = tank.spot;
        }
    }

    /// The Platoon Leader goes this way, and the squads do what they were told.
    pub(crate) fn leader_walks(&mut self, direction: Spot) {
        self.walk = direction;
    }

    /// Whether an attack is on its way or underway.
    pub fn is_attacked(&self) -> bool {
        self.wave_fighting || self.next_wave_at != u64::MAX
    }

    /// The men and tanks that this wave has left.
    pub(crate) fn wave_left(&self) -> (usize, usize) {
        let Attackers { men, tanks, .. } = self.wave;
        if self.next_wave_at != u64::MAX {
            return (men, tanks);
        }
        let destroyed = self.wrecks() - self.destroyed_before;
        (men - self.fallen_in_this_wave(), tanks - destroyed)
    }

    fn fallen_in_this_wave(&self) -> usize {
        let wave = Role::Soviet(self.waves_sent - 1);
        self.fallen_before + self.count(|fighter| fighter.fallen && fighter.role == wave)
    }

    /// Everyone is back in the line at midnight. The fallen have been carried away, new men fill the
    /// squads up to this many, and a Replacement leads if the Platoon Leader has fallen.
    pub(crate) fn new_day(&mut self, men: usize, nerves: Nerves, random: &mut SeededRandom) {
        let usual = nerves.usual;
        self.nerves = Some(nerves);
        let leader_fell = self.leader().fallen;
        self.squad_leaders_answer();
        if self.wave_fighting {
            self.fallen_before = self.fallen_in_this_wave();
        }
        let is_gone = |fighter: &Fighter| fighter.fallen || fighter.role == Role::Runner;
        let carried = self.fighters.iter().filter(|fighter| is_gone(fighter));
        self.left.extend(carried.map(|fighter| fighter.person));
        self.fighters.retain(|fighter| !is_gone(fighter));
        self.lost_before = 0;
        let gone = self
            .tanks
            .iter()
            .filter(|tank| tank.state == TankState::Gone);
        self.left.extend(gone.map(|tank| tank.person));
        self.tanks.retain(|tank| tank.state != TankState::Gone);
        self.old_wrecks = self.wrecks();
        for fighter in &mut self.fighters {
            (fighter.errand, fighter.delivery) = (None, None);
            // By the next day everyone who ran is back with the platoon, though he can soon run again.
            (fighter.flees, fighter.hunts) = (false, None);
            fighter.morale.learns(A_DAY_TEACHES);
            fighter.charges = fighter.charges.max(charges_of(fighter.role));
            // Whoever has been hit gets a bandage, but not his health back.
            fighter.wounds = fighter.wounds.bandaged();
        }
        self.fill_their_pockets();
        for fighter in &mut self.fighters {
            // Nothing is left to do before the day begins.
            let left = fighter.kit.rounds_left(0, 0);
            fighter.kit.loads(left);
        }
        if leader_fell {
            let leader = Fighter::new(Role::Leader, Spot::new(0.0, LINE + 2.0), 0);
            self.fighters.insert(
                0,
                Fighter {
                    morale: usual,
                    ..leader
                },
            );
        }
        self.own_men_are_dealt_with();
        while self.alive() > men {
            let gone = self.loses_a_place();
            self.left.push(gone.person);
        }
        while self.alive() < men {
            self.man_comes(usual, random);
        }
        self.is_equipped();
        if !self.wave_fighting {
            self.works.mend_the_wire();
        }
    }

    /// The player leads the platoon again, which has gone on without them. Whoever it has lost
    /// meanwhile has fallen, and new men have come.
    pub(crate) fn is_led_again(
        &mut self,
        men: usize,
        morale: Morale,
        nerves: Nerves,
        random: &mut SeededRandom,
    ) {
        self.is_left_alone();
        while self.alive() > men {
            let falls = self.is_spared();
            self.fighters[falls].fallen = true;
        }
        for man in &mut self.fighters {
            if man.role.is_led() && !man.fallen {
                man.morale = morale.of_one(random);
            }
        }
        while self.alive() < men {
            let role = self.is_missing();
            let spot = self.next_post_of(role);
            self.man_joins(role, spot, morale.of_one(random), random);
        }
        self.is_equipped();
        self.nerves = Some(nerves);
    }

    /// The Platoon Leader stops here and sends every squad to its first post on this piece of ground.
    pub(crate) fn takes_up_the_line(&mut self, manual: &[bool]) {
        self.walk = Spot::new(0.0, 0.0);
        for squad in 0..self.squads() {
            if manual.get(squad) == Some(&true) {
                continue;
            }
            let x = along_the_line(squad, self.squads());
            self.wants(squad, Task::Hold(Spot::new(x, LINE)));
        }
    }

    /// The Platoon Leader wants a squad to do this. It does, unless the player leads it.
    pub(crate) fn wants(&mut self, squad: usize, task: Task) {
        if self.led != Some(squad) {
            self.tasks[squad] = task;
            return;
        }
        let is_the_same = match (self.wanted.place(), task.place()) {
            (Some(before), Some(now)) => before.distance(now) <= SAME_PLACE,
            (before, now) => before == now,
        };
        if !is_the_same {
            (self.wanted, self.wants_something_else) = (task, true);
        }
        if self.player().fallen {
            self.tasks[squad] = task;
        }
    }

    /// Whether the player still has to be told what the Platoon Leader wants from their squad.
    pub(crate) fn wants_something_else(&mut self) -> bool {
        std::mem::take(&mut self.wants_something_else)
    }

    /// The player has the squad do what the Platoon Leader wants.
    pub(crate) fn passes_on(&mut self, task: Task) {
        if let Some(squad) = self.led {
            self.tasks[squad] = task;
        }
    }

    /// How many of a squad have fallen.
    pub(crate) fn fallen_in(&self, squad: usize) -> usize {
        self.count(|man| man.role == Role::Finn(squad) && man.fallen)
    }

    /// Whether more of a squad are running than fighting.
    pub(crate) fn squad_has_run(&self, squad: usize) -> bool {
        let its = |man: &Fighter| man.role == Role::Finn(squad) && !man.fallen;
        let run = self.count(|man| its(man) && man.flees);
        run * 2 > self.count(its)
    }

    /// The Platoon Leader goes this way, and has every squad follow.
    pub(crate) fn leader_goes(&mut self, direction: Spot) {
        self.walk = direction;
        for squad in 0..self.squads() {
            self.wants(squad, Task::Follow);
        }
    }

    /// Whether someone in this squad can lead it.
    pub(crate) fn can_be_led(&self, squad: usize) -> bool {
        self.first_to_lead(squad).is_some()
    }

    fn first_to_lead(&self, squad: usize) -> Option<usize> {
        let its =
            |man: &Fighter| man.role == Role::Finn(squad) && man.can_fight() && !man.radio_man;
        let mut men = self.fighters.iter();
        let before = men.position(|man| its(man) && man.by_hand && self.led.is_some());
        before.or_else(|| self.fighters.iter().position(its))
    }

    /// The player is the leader of this squad from now on, and shoots as well as he does. If they have
    /// led it before, they are who they were then.
    pub(crate) fn is_led_in_person(&mut self, squad: usize, before: Option<(Skills, f32)>) {
        let first = self.first_to_lead(squad).expect("someone can lead it");
        self.is_led_by_the_ai();
        let man = &mut self.fighters[first];
        (man.by_hand, man.hunts) = (true, None);
        if let Some(who) = before {
            man.is(who);
        }
        (self.led, self.wanted) = (Some(squad), self.tasks[squad]);
        self.wants_something_else = false;
    }

    /// The squad with the most men whom someone can lead.
    pub(crate) fn strongest_squad(&self) -> Option<usize> {
        let squads = (0..self.squads()).filter(|squad| self.can_be_led(*squad));
        squads.max_by_key(|squad| self.strength(*squad))
    }

    /// What the Platoon Leader has learned.
    pub(crate) fn leader_brings(&self) -> (Skills, f32) {
        let leader = self.leader();
        (leader.skills, leader.morale.experience())
    }

    /// Who the player is, for when they come back.
    pub(crate) fn player_brings(&self) -> (Skills, f32) {
        let player = self.player();
        (player.skills, player.morale.experience())
    }

    /// The player leaves whomever they were.
    pub(crate) fn is_led_by_the_ai(&mut self) {
        for man in &mut self.fighters {
            if man.by_hand {
                (man.by_hand, man.on_a_job, man.halted_at) = (false, false, None);
            }
        }
        (self.led, self.serves) = (None, None);
        self.the_squads_runners_are_free();
        (self.crouches, self.is_hidden) = (false, false);
        self.walk = Spot::new(0.0, 0.0);
        self.walk_by_hand = Spot::new(0.0, 0.0);
    }

    /// The sergeant takes the place of a Platoon Leader who has fallen, or else the nearest man. Returns whether there was one.
    pub(crate) fn a_sergeant_takes_over(&mut self) -> bool {
        let leader = self.leader().spot;
        let free =
            |man: &Fighter| man.role.is_led() && man.can_fight() && !man.by_hand && !man.radio_man;
        let from_another = |man: &Fighter| free(man) && man.role.squad() != self.led;
        let sergeant = |man: &Fighter| free(man) && man.role == Role::Sergeant;
        let next = self
            .nearest_of(leader, sergeant)
            .or_else(|| self.nearest_of(leader, from_another))
            .or_else(|| self.nearest_of(leader, free));
        let Some(next) = next else {
            return false;
        };
        let role = self.fighters[next].role;
        self.fighters.swap(0, next);
        self.fighters[next].role = role;
        self.fighters[0].role = Role::Leader;
        self.fighters[0].hunts = None;
        self.walk = Spot::new(0.0, 0.0);
        true
    }

    /// Up to three men join this squad from the one with the most left, if that has more to spare. Returns how many.
    pub(crate) fn is_helped(&mut self, squad: usize) -> usize {
        const HELPERS: usize = 3;
        let part = |men: usize, squad: usize| men as f32 / size_of(squad) as f32;
        let left = |squad: &usize| part(self.strength(*squad), *squad);
        let others = (0..self.squads()).filter(|other| *other != squad);
        let Some(strongest) = others.max_by(|a, b| left(a).total_cmp(&left(b))) else {
            return 0;
        };
        // It keeps at least as large a part of its men as the squad then has.
        let (has, needs) = (self.strength(strongest), self.strength(squad));
        let spare = (1..=HELPERS.min(has))
            .take_while(|men| part(has - men, strongest) >= part(needs + men, squad))
            .count();
        let role = Role::Finn(strongest);
        let men = self.fighters.iter_mut().rev();
        let men = men.filter(|man| man.role == role && man.can_run() && man.hunts.is_none());
        let mut came = 0;
        for man in men.take(spare) {
            man.role = Role::Finn(squad);
            came += 1;
        }
        came
    }

    /// Everyone goes to their first post on this piece of ground, and nobody follows or hunts any more.
    pub(crate) fn forms_up(&mut self) {
        self.takes_up_the_line(&[]);
        let mut men_seen = vec![0; self.squads()];
        let mut runners = 0;
        for index in 0..self.fighters.len() {
            let man = &self.fighters[index];
            let to = match man.role {
                Role::Leader => Spot::new(0.0, LINE + 2.0),
                Role::Finn(squad) if !man.fallen && man.errand.is_none() => {
                    men_seen[squad] += 1;
                    self.post_of(squad, men_seen[squad] - 1)
                }
                role if role.is_led() && !man.fallen && man.errand.is_none() => {
                    let spot = self.beside_the_leader(role, runners);
                    runners += usize::from(role == Role::PlatoonRunner);
                    spot
                }
                _ => continue,
            };
            let man = &mut self.fighters[index];
            (man.spot, man.was, man.goal) = (to, to, to);
            (man.flees, man.hunts, man.heading) = (false, None, 0.0);
            man.breath = 1.0;
        }
    }

    /// Where new men are needed most.
    fn weakest_squad(&self) -> usize {
        let squads = 0..self.squads();
        let weakest = squads.min_by(|a, b| self.part_of(*a).total_cmp(&self.part_of(*b)));
        weakest.expect("there are squads")
    }

    /// The part of a squad that is left.
    fn part_of(&self, squad: usize) -> f32 {
        self.men_in(squad) as f32 / size_of(squad) as f32
    }

    /// Men of a squad who haven't fallen, even if they have run.
    fn men_in(&self, squad: usize) -> usize {
        self.count(|fighter| !fighter.fallen && fighter.role == Role::Finn(squad))
    }

    /// A new man comes from behind the line to where he is needed most.
    fn man_comes(&mut self, morale: Morale, random: &mut SeededRandom) {
        let role = self.is_missing();
        let spot = Spot::new(self.middle_post_of(role).x, EDGE);
        self.man_joins(role, spot, morale, random);
    }

    fn man_joins(&mut self, role: Role, spot: Spot, morale: Morale, random: &mut SeededRandom) {
        let mut man = Fighter::new(role, spot, 0);
        man.is_a_finn(morale, random);
        self.fighters.push(man);
    }

    /// Whoever is here and still stands.
    pub fn men_left(&self) -> impl Iterator<Item = &Fighter> {
        let men = self.fighters.iter();
        men.filter(|man| !man.fallen && man.is_here())
    }

    /// The tanks that still run.
    pub fn tanks_left(&self) -> impl Iterator<Item = &Tank> {
        self.tanks.iter().filter(|tank| tank.runs())
    }

    pub fn fighters(&self) -> &[Fighter] {
        &self.fighters
    }

    pub fn leader(&self) -> &Fighter {
        &self.fighters[0]
    }

    /// The player, who is the Platoon Leader or leads a squad.
    pub fn player(&self) -> &Fighter {
        &self.fighters[self.player_index()]
    }

    pub(crate) fn player_index(&self) -> usize {
        if self.plays_the_leader() {
            return 0;
        }
        let mut fighters = self.fighters.iter();
        let player = fighters.position(|man| man.by_hand);
        player.expect("the player is in a squad")
    }

    pub(crate) fn plays_the_leader(&self) -> bool {
        self.led.is_none() && self.serves.is_none()
    }

    /// The squad that the player is in, as its leader or one of its men.
    pub(crate) fn players_squad(&self) -> Option<usize> {
        self.led.or(self.serves)
    }

    pub(crate) fn task_of(&self, squad: usize) -> Task {
        self.tasks[squad]
    }

    /// The squad that the player is a soldier of.
    pub fn served_in(&self) -> Option<usize> {
        self.serves
    }

    /// Where the men of a squad are among the fighters, fallen ones included.
    pub(crate) fn men_of(&self, squad: usize) -> impl Iterator<Item = usize> {
        let men = self.fighters.iter().enumerate();
        let its = men.filter(move |(_, man)| man.role == Role::Finn(squad));
        its.map(|(index, _)| index)
    }

    /// Whether the player can be this man of a squad, counted from 0. Its leader is someone else.
    pub(crate) fn can_be_a_soldier(&self, squad: usize, number: usize) -> bool {
        let leader = self.squad_leader(squad);
        self.men_of(squad).nth(number).is_some_and(|index| {
            let man = &self.fighters[index];
            Some(index) != leader && man.can_fight() && !man.radio_man
        })
    }

    /// Which man of their squad the player is, counted from 0.
    pub(crate) fn number_in_the_squad(&self) -> Option<usize> {
        let mut men = self.men_of(self.serves?);
        men.position(|index| self.fighters[index].by_hand)
    }

    /// This man is executed.
    pub(crate) fn loses_to_the_court(&mut self, person: Person) {
        for man in &mut self.fighters {
            man.fallen |= man.person == person;
        }
    }

    /// The squad of this man and his number in it, if he hasn't fallen.
    pub(crate) fn place_of(&self, person: Person) -> Option<(usize, usize)> {
        let index = self
            .fighters
            .iter()
            .position(|man| man.person == person && !man.fallen)?;
        let squad = self.fighters[index].role.squad()?;
        let number = self.men_of(squad).position(|other| other == index)?;
        Some((squad, number))
    }

    /// The player is this man of a squad from now on. If they have been him before, they are who they
    /// were then.
    pub(crate) fn is_a_soldier(
        &mut self,
        squad: usize,
        number: usize,
        before: Option<(Skills, f32)>,
    ) {
        assert!(self.can_be_a_soldier(squad, number), "there is such a man");
        self.is_led_by_the_ai();
        let index = self.men_of(squad).nth(number).expect("there is such a man");
        let man = &mut self.fighters[index];
        (man.by_hand, man.hunts, man.flees) = (true, None, false);
        if let Some(who) = before {
            man.is(who);
        }
        self.serves = Some(squad);
    }

    /// The squad that the player leads in person, counted from 0.
    pub fn led_in_person(&self) -> Option<usize> {
        self.led
    }

    /// What the player's character is good at by now.
    pub fn player_skills(&self) -> PlayerSkills {
        let (skills, experience) = self.player_brings();
        PlayerSkills::of(skills, experience)
    }

    /// How much breath the player has left, from 0 to 1.
    pub fn player_breath(&self) -> f32 {
        self.player().breath
    }

    /// How much the player has been through.
    pub fn player_seasoning(&self) -> Seasoning {
        Seasoning::of(self.player().morale.experience())
    }

    /// Shots fired in the last moment, for drawing.
    pub fn shots(&self) -> &[Shot] {
        &self.shots
    }

    pub fn works(&self) -> &Works {
        &self.works
    }

    /// Whether this squad keeps down instead of shooting.
    pub fn is_down(&self, squad: usize) -> bool {
        self.down[squad]
    }

    /// Whether this fighter keeps down, where the enemy hardly sees them.
    pub fn keeps_down(&self, fighter: &Fighter) -> bool {
        match fighter.role {
            _ if self.hides_from_shells(fighter) => true,
            Role::Leader => self.leader_down || self.plays_the_leader() && self.is_hidden,
            Role::Finn(_) if fighter.by_hand => self.is_hidden,
            Role::Finn(squad) => {
                self.down[squad] && self.runs_at(fighter).is_none() && !fighter.flees
            }
            Role::Sergeant | Role::PlatoonRunner => {
                let is_quiet = self.leader_down || self.down.iter().all(|down| *down);
                is_quiet && !fighter.flees
            }
            Role::Engineer | Role::Runner | Role::Soviet(_) => false,
        }
    }

    /// Squads present, with the reserve last once it has arrived.
    pub fn squads(&self) -> usize {
        self.tasks.len()
    }

    /// How much a squad has been through, or nothing if none of it is left.
    pub fn seasoning(&self, squad: usize) -> Option<Seasoning> {
        let men = self.fighters.iter();
        let its_men = men.filter(|man| man.role == Role::Finn(squad) && !man.fallen);
        let average = Morale::of_all(its_men.map(|man| man.morale))?;
        Some(Seasoning::of(average.experience()))
    }

    /// Men in a squad who can still fight.
    pub fn strength(&self, squad: usize) -> usize {
        self.count(|fighter| fighter.can_fight() && fighter.role == Role::Finn(squad))
    }

    /// How many of these can still fight: sergeants or runners.
    pub fn with_the_leader(&self, role: Role) -> usize {
        self.count(|fighter| fighter.can_fight() && fighter.role == role)
    }

    /// Finns who have fallen.
    pub fn losses(&self) -> usize {
        self.count(|fighter| fighter.fallen && fighter.is_of_the_platoon())
    }

    pub fn soviet_losses(&self) -> usize {
        self.count(|fighter| fighter.fallen && fighter.role.is_soviet())
    }

    /// Finns who can still fight and haven't left the line.
    pub fn holding(&self) -> usize {
        self.count(Fighter::holds)
    }

    pub(crate) fn anyone_holds(&self) -> bool {
        self.fighters.iter().any(Fighter::holds)
    }

    /// Whether any of the platoon who are here are left, even if they have run.
    pub(crate) fn anyone_left(&self) -> bool {
        self.fighters.iter().any(|fighter| {
            let runs = fighter.flees && !fighter.fallen;
            (fighter.can_fight() || runs) && !fighter.role.is_soviet()
        })
    }

    /// Runners who haven't come back and aren't presumed dead yet.
    pub fn runners_out(&self) -> usize {
        self.count(|fighter| fighter.errand.is_some() && !fighter.fallen)
    }

    /// Whether one of the men who can work the radio is still standing.
    pub fn radio_man_stands(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.radio_man && !fighter.fallen && !fighter.flees)
    }

    /// Men who could carry a Report.
    pub fn possible_runners(&self) -> usize {
        self.count(Fighter::can_run)
    }

    pub(crate) fn attack_underway(&self) -> bool {
        self.wave_fighting
    }

    pub(crate) fn count(&self, test: impl Fn(&Fighter) -> bool) -> usize {
        self.fighters.iter().filter(|fighter| test(fighter)).count()
    }

    /// Which way the player runs from now on. Only the direction counts.
    pub(crate) fn walk(&mut self, direction: Spot) {
        if self.plays_the_leader() {
            self.walk = direction;
        } else {
            self.walk_by_hand = direction;
        }
    }

    /// The player loads their weapon.
    pub(crate) fn reload(&mut self, now: u64) {
        let player = self.player_index();
        let player = &mut self.fighters[player];
        let left = player.rounds_left(now);
        let is_free = !player.fallen && now >= player.ready_at;
        if is_free && left < player.kit.arm.magazine() {
            player.ready_at = now + player.kit.loads(left);
        }
    }

    /// Those behind the fight bring so many rounds, if they have them.
    fn are_brought(&mut self, is_soviet: bool, rounds: u32) -> bool {
        let left = self.rations.of(is_soviet);
        let has_them = *left >= rounds;
        if has_them {
            *left -= rounds;
            *self.brought.of(is_soviet) += rounds;
        }
        has_them
    }

    /// The rounds that were brought since this was last asked.
    pub(crate) fn takes_stock(&mut self) -> Rations {
        std::mem::take(&mut self.brought)
    }

    /// Everyone who is here and the Soviets who come next have only this part of their rounds.
    pub(crate) fn has_only(&mut self, part: Odds) {
        for man in &mut self.fighters {
            man.kit.is_down_to(part.ours);
        }
        self.soviets_come_with(part.theirs);
    }

    pub(crate) fn soviets_come_with(&mut self, part: f32) {
        self.soviets_bring = part;
    }

    /// The men of the player's squad fill their pockets with what one of them has fetched.
    pub(crate) fn squad_fills_its_pockets(&mut self) {
        let Some(squad) = self.players_squad() else {
            return;
        };
        for index in self.men_of(squad).collect::<Vec<_>>() {
            self.fills_his_pockets(index);
        }
    }

    fn fills_his_pockets(&mut self, index: usize) {
        let man = &self.fighters[index];
        let lacks = man.kit.lacks();
        if !man.fallen && lacks > 0 && self.are_brought(false, lacks) {
            self.fighters[index].kit.gets(lacks);
        }
    }

    /// The Finns fill their pockets again, as far as their company has the rounds.
    pub(crate) fn fill_their_pockets(&mut self) {
        for index in 0..self.fighters.len() {
            if !self.fighters[index].role.is_soviet() {
                self.fills_his_pockets(index);
            }
        }
    }

    /// Whether the AI has a round for his weapon. Others bring him more once his pockets are empty.
    pub(crate) fn has_a_round(&mut self, index: usize, now: u64) -> bool {
        self.fighters[index].rounds_left(now) > 0 || self.is_resupplied(index)
    }

    fn is_resupplied(&mut self, index: usize) -> bool {
        let man = &self.fighters[index];
        let gets_them = self.are_brought(man.role.is_soviet(), man.kit.had());
        if gets_them {
            self.fighters[index].kit.is_supplied();
        }
        gets_them
    }

    /// Whether he has the rounds for a burst, which he fires.
    pub(crate) fn has_a_burst(&mut self, index: usize) -> bool {
        const ROUNDS: u32 = BURST as u32;
        self.fighters[index].kit.spends(ROUNDS)
            || self.is_resupplied(index) && self.fighters[index].kit.spends(ROUNDS)
    }

    /// A round leaves someone's weapon, and the next one can this much later, or as soon as the weapon
    /// allows.
    pub(crate) fn fires(&mut self, index: usize, now: u64, aims: Option<u64>) {
        let man = &mut self.fighters[index];
        man.wounds.bandaged_at = None;
        let left = man.rounds_left(now);
        man.ready_at = now + man.kit.fires(left, aims);
        man.flashes_until = now + FLASHES;
    }

    /// From now on it is dark or not.
    pub(crate) fn sees_the_clock(&mut self, now: u64) {
        let sight = self.sight(now);
        self.dark = sight.dark.then_some(now);
        self.visibility = sight.visibility;
    }

    /// How far anyone here sees now. Ground that is in no Sector has the usual weather.
    pub(crate) fn sight(&self, now: u64) -> Sight {
        const NOWHERE: Point = Point {
            east: 0.0,
            north: 0.0,
        };
        let usual = || Winter::usual().sight(NOWHERE, now);
        let site = self.works.site();
        site.map_or_else(usual, |site| site.land().sight(now))
    }

    /// How far off this man can be seen, if nothing hides him. At night that is no further than the player can
    /// see, unless he has just fired. Snow and fog hide him all the same.
    pub(crate) fn is_seen_within(&self, man: &Fighter) -> f32 {
        match self.dark {
            Some(now) if man.flashes_until <= now => FURTHEST_SHOT * IN_THE_DARK,
            _ => f32::INFINITY,
        }
        .min(self.visibility)
    }

    /// How many steps are left until the player's rifle can fire.
    pub fn is_ready_in(&self, now: u64) -> u64 {
        self.player().ready_at.saturating_sub(now)
    }

    /// Whether the player pushes rounds into their weapon.
    pub fn is_loading(&self, now: u64) -> bool {
        let player = self.player();
        player.kit.is_loading(player.ready_at, now)
    }

    /// Whether the player's rifle can't fire yet.
    pub fn is_reloading(&self, now: u64) -> bool {
        self.player().ready_at > now
    }

    /// Whether the player crouches from now on. It hides them until they shoot, and slows them down.
    pub(crate) fn crouch(&mut self, crouches: bool) {
        self.crouches = crouches;
    }

    pub fn crouches(&self) -> bool {
        self.crouches
    }

    pub(crate) fn send(&mut self, squad: usize, spot: Spot) {
        let spot = self.on_the_ground(spot);
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Hold(spot);
            self.end_hunts(squad);
        }
    }

    /// Has a squad take a place, and shoot on the way there.
    pub(crate) fn attack(&mut self, squad: usize, spot: Spot) {
        let spot = self.on_the_ground(spot);
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Attack(spot);
            (self.down[squad], self.holds_fire[squad]) = (false, false);
            self.end_hunts(squad);
        }
    }

    /// Whether a squad only shoots once it is told to.
    pub(crate) fn hold_fire(&mut self, squad: usize, holds: bool) {
        if let Some(squad) = self.holds_fire.get_mut(squad) {
            *squad = holds;
        }
    }

    pub fn is_holding_fire(&self, squad: usize) -> bool {
        self.holds_fire[squad]
    }

    pub(crate) fn follow(&mut self, squad: usize) {
        if let Some(task) = self.tasks.get_mut(squad) {
            *task = Task::Follow;
            self.end_hunts(squad);
        }
    }

    /// A squad that is sent somewhere takes its hunters along.
    fn end_hunts(&mut self, squad: usize) {
        for fighter in &mut self.fighters {
            if fighter.role == Role::Finn(squad) {
                fighter.hunts = None;
            }
        }
    }

    /// Has a squad keep down, or open fire again.
    pub(crate) fn keep_down(&mut self, squad: usize, down: bool) {
        if let Some(squad) = self.down.get_mut(squad) {
            *squad = down;
        }
    }

    pub(crate) fn next_wave_at(&self) -> u64 {
        self.next_wave_at
    }

    /// The whole platoon goes to the rear, its leader included.
    pub(crate) fn withdraw(&mut self) {
        for squad in 0..self.squads() {
            if self.led != Some(squad) {
                (self.down[squad], self.holds_fire[squad]) = (false, false);
                self.end_hunts(squad);
            }
            self.wants(
                squad,
                Task::Hold(Spot::new(along_the_line(squad, SQUADS), REAR)),
            );
        }
        self.walk = Spot::new(0.0, 1.0);
    }

    /// The reserve comes, or fills up again if it came on an earlier day. Returns how many men came.
    pub(crate) fn reserve_arrives(&mut self, random: &mut SeededRandom) -> usize {
        if self.squads() == SQUADS {
            self.tasks.push(Task::Hold(Spot::new(0.0, LINE + 4.0)));
            self.down.push(false);
            self.holds_fire.push(false);
            self.days.push(SquadDay::default());
        }
        let there = self.count(|man| man.role == Role::Finn(SQUADS));
        let before = self.fighters.len();
        for man in there..MEN_IN_THE_RESERVE {
            let spot = Spot::new(self.post_of(SQUADS, man).x, EDGE);
            let mut finn = Fighter::new(Role::Finn(SQUADS), spot, 0);
            finn.radio_man = man == RADIO_MAN;
            if let Some(nerves) = &self.nerves {
                finn.is_a_finn(nerves.usual, random);
            }
            self.fighters.push(finn);
        }
        self.is_equipped();
        self.were_trained(before);
        MEN_IN_THE_RESERVE.saturating_sub(there)
    }

    /// New men come from the company and fill the platoon up.
    pub(crate) fn new_men_arrive(&mut self, men: usize, random: &mut SeededRandom) {
        let usual = self
            .nerves
            .as_ref()
            .expect("the platoon is in the sector")
            .usual;
        for _ in 0..men {
            self.man_comes(usual, random);
        }
        self.is_equipped();
    }

    /// Headquarters sends another radio man.
    pub(crate) fn radio_man_arrives(&mut self, random: &mut SeededRandom) {
        let squad = self.weakest_squad();
        let spot = Spot::new(self.middle_post_of(Role::Finn(squad)).x, EDGE);
        let mut man = Fighter::new(Role::Finn(squad), spot, 0);
        man.radio_man = true;
        if let Some(nerves) = &self.nerves {
            man.is_a_finn(nerves.usual, random);
        }
        self.fighters.push(man);
    }

    /// Whether one of the men who can work the radio hasn't fallen, even if he has run.
    pub(crate) fn radio_man_is_alive(&self) -> bool {
        let mut fighters = self.fighters.iter();
        fighters.any(|fighter| fighter.radio_man && !fighter.fallen)
    }

    /// Sends one man for each of these out with a Report. Each says whether he will be killed.
    pub(crate) fn send_runners(&mut self, report: usize, killed: &[bool], back_at: u64) {
        for killed in killed {
            let runner = self.next_runner();
            self.fighters[runner].hunts = None;
            self.fighters[runner].errand = Some(Errand {
                report,
                killed: *killed,
                back_at,
                gone: false,
            });
        }
    }

    /// A runner, or else the last man of the strongest squad.
    fn next_runner(&self) -> usize {
        let runners = (0..self.fighters.len()).filter(|index| self.fighters[*index].can_run());
        runners
            .max_by_key(|index| match self.fighters[*index].role {
                Role::Finn(squad) => self.strength(squad),
                _ => usize::MAX,
            })
            .expect("there is someone to send")
    }

    /// Two men come along the wire from the rear.
    pub(crate) fn engineers_arrive(&mut self) {
        let [_, rear] = wire();
        for man in 0..ENGINEERS {
            let spot = Spot::new(rear.x + man as f32 * 1.5, rear.z);
            let mut engineer = Fighter::new(Role::Engineer, spot, 0);
            engineer.craft = Craft::TRAINED;
            self.fighters.push(engineer);
        }
    }

    /// Sends the engineers to a cut in the wire, or back to where they came from. Returns how good the best
    /// of those is who are at work.
    pub(crate) fn engineers_work(&mut self, cut_at: Option<Spot>) -> Option<Craft> {
        let [_, rear] = wire();
        let mut at_work: Option<Craft> = None;
        for fighter in &mut self.fighters {
            if fighter.role == Role::Engineer {
                fighter.goal.z = cut_at.unwrap_or(rear).z;
                if cut_at.is_some() && !fighter.fallen && fighter.spot == fighter.goal {
                    at_work = at_work
                        .filter(|it| *it >= fighter.craft)
                        .or(Some(fighter.craft));
                }
            }
        }
        at_work
    }

    /// Those who were there have learned from it.
    pub(crate) fn engineers_have_repaired_it(&mut self) {
        for fighter in &mut self.fighters {
            if fighter.role == Role::Engineer && fighter.spot == fighter.goal {
                fighter.craft.repairs_something();
            }
        }
    }

    /// With the wire whole, engineers who are back at the edge of the Battlefield go on to Headquarters.
    /// Returns whether anyone has left.
    pub(crate) fn engineers_go_back(&mut self) -> bool {
        let before = self.fighters.len();
        let [_, rear] = wire();
        let has_left =
            |man: &Fighter| man.role == Role::Engineer && !man.fallen && man.spot.z >= rear.z;
        let gone = self.fighters.iter().filter(|man| has_left(man));
        self.left.extend(gone.map(|man| man.person));
        self.fighters.retain(|man| !has_left(man));
        self.fighters.len() < before
    }

    /// Whether an engineer who has come can still work.
    pub(crate) fn engineer_stands(&self) -> bool {
        self.fighters
            .iter()
            .any(|fighter| fighter.role == Role::Engineer && !fighter.fallen)
    }

    /// The day is over, so runners who were killed out of sight are counted too.
    pub(crate) fn count_the_missing(&mut self) {
        for fighter in &mut self.fighters {
            fighter.fallen |= fighter.errand.is_some_and(|errand| errand.killed);
        }
    }

    /// The player throws a charge at a tank close by, or shoots at the Soviet nearest to
    /// where they aim, also at one of these others who fight someone else.
    pub(crate) fn player_shoots(
        &mut self,
        aim: Spot,
        others: &[Formation],
        now: u64,
        random: &mut SeededRandom,
    ) {
        let player = self.player_index();
        let leader = self.fighters[player];
        if leader.fallen || leader.ready_at > now {
            return;
        }
        let aimed_at = |tank: &usize| self.tanks[*tank].spot.distance(aim) <= LEADER_AIM_RADIUS;
        let tank =
            (0..self.tanks.len()).find(|tank| aimed_at(tank) && self.can_throw(player, *tank, now));
        if let Some(tank) = tank {
            self.throw(player, tank, now, random);
            return;
        }
        if leader.rounds_left(now) == 0 {
            return;
        }
        let target = self
            .nearest_enemy(leader.role, aim)
            .filter(|target| self.fighters[*target].spot.distance(aim) <= LEADER_AIM_RADIUS);
        self.fires(player, now, None);
        self.fighters[player].heading = leader.spot.heading_to(aim);
        let nerves = if self.nerves.is_some() {
            leader.morale.steadiness()
        } else {
            1.0
        };
        let muzzle = self.players_muzzle();
        let hits = LEADER_AIM / leader.kit.arm.kicks() * leader.shoots() * nerves;
        if let Some(target) = target {
            self.shoot(&muzzle, target, hits, now, random);
            return;
        }
        let stranger = self.nearest_soviet_stranger(aim);
        if let Some(stranger) = stranger.filter(|(_, away)| *away <= LEADER_AIM_RADIUS) {
            self.shoots_at_a_stranger(&muzzle, stranger.0, hits, now, random);
            return;
        }
        let other = self.nearest_of_the_others(aim, others);
        let other = other.filter(|(body, _)| body.spot.distance(aim) <= LEADER_AIM_RADIUS);
        self.shots.push(Shot {
            from: leader.spot,
            to: other.map_or(aim, |(body, _)| body.spot),
            weapon: Weapon::Rifle,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        let Some((body, group)) = other else {
            let ground = self.height_of(aim);
            let nobody = Body {
                spot: aim,
                moves: Spot::new(0.0, 0.0),
                reaches: (ground, ground),
            };
            self.lets_fly(&muzzle, &nobody, 0.0, now, random);
            return;
        };
        let closeness = closeness(leader.spot.distance(body.spot));
        let exposed = if group.lies_down { LIES_DOWN } else { 1.0 };
        self.lets_fly(&muzzle, &body, hits * closeness * exposed, now, random);
    }

    /// Whoever is close to where a shell lands may be hit, above all if he is on his feet.
    pub(crate) fn shell_lands(&mut self, spot: Spot, random: &mut SeededRandom) -> Vec<Event> {
        let stood = self.leaders_stand();
        self.works.shell_lands(spot);
        if let Some(nerves) = &mut self.nerves {
            nerves.shell_lands(spot);
        }
        for fighter in &mut self.fighters {
            if fighter.fallen || !fighter.is_here() {
                continue;
            }
            let on_his_feet = fighter.spot != fighter.was;
            let cover = self.works.cover_at(fighter.spot);
            let chance = cover.hit_by_a_shell(fighter.spot.distance(spot), on_his_feet);
            fighter.may_fall(chance, HitBy::Shell, random);
        }
        self.bursts_beside_them(spot, 1.0);
        self.leaders_who_fell(stood)
    }

    /// Whether the Platoon Leader stands, and the player.
    fn leaders_stand(&self) -> (bool, bool) {
        (!self.leader().fallen, !self.player().fallen)
    }

    /// Which of them have fallen since they stood like this.
    fn leaders_who_fell(&self, (leader, player): (bool, bool)) -> Vec<Event> {
        let (leader_stands, player_stands) = self.leaders_stand();
        let mut events = Vec::new();
        if leader && !leader_stands {
            events.push(Event::LeaderFell);
        }
        if !self.plays_the_leader() && player && !player_stands {
            events.push(Event::PlayerFell);
        }
        events
    }

    pub(crate) fn shots_fade(&mut self, now: u64) {
        self.shots
            .retain(|shot| now.saturating_sub(shot.at) < shot.weapon.shows_for());
    }

    pub(crate) fn step(&mut self, now: u64, random: &mut SeededRandom) -> Vec<Event> {
        let mut events = Vec::new();
        let stood = self.leaders_stand();
        if self.in_the_sector {
            self.sees_the_clock(now);
        }
        self.everyone_calms_down();
        self.is_hit_from_other_fights(random);
        self.is_struck(random, &mut events);
        self.bullets_fly(now, random);
        self.own_men_were_hit(&mut events);
        self.shots_fade(now);
        if now == self.next_wave_at {
            self.send_wave(now, random);
            events.push(Event::AttackBegan);
        }
        let leader_was_quiet = now >= self.leader().ready_at + STAYS_ENGAGED;
        self.leader_down = leader_was_quiet && self.down.iter().all(|down| *down);
        self.is_hidden = self.crouches && now >= self.player().ready_at + STAYS_ENGAGED;
        self.answer_the_trench(now);
        self.drive_tanks(now, random);
        self.cut_the_wire();
        self.move_everyone(now);
        self.everyone_digs(now);
        self.halts_those_who_run(now, random, &mut events);
        self.check_runners(now, &mut events);
        self.messages_arrive(now, &mut events);
        if self.wave_fighting {
            self.everyone_shoots(now, random);
            self.bunkers_shoot(now, random);
            self.tank_gun_fires(now, random);
            self.tanks_shoot(now, random, &mut events);
            self.fight_hand_to_hand(now, random);
            self.fight_strangers_hand_to_hand(1, now, random);
            self.blow_up_bunkers(random, &mut events);
            self.throw_charges(now, random);
            self.squad_leaders_throw(now, random);
            self.settle_wave(&mut events);
        } else if !self.crossfire.strangers.is_empty() || !self.crossfire.hard.is_empty() {
            self.everyone_shoots(now, random);
            self.bunkers_shoot(now, random);
            self.tank_gun_fires(now, random);
            self.squad_leaders_throw(now, random);
        }
        self.grenades_burst(now, random);
        self.tend_the_wounded(now);
        if now.is_multiple_of(steps_in(1)) {
            self.squads_are_led();
            self.guns_are_taken_over();
            self.gunners_get_assistants();
        }
        self.feel(now, random, &mut events);
        if events.contains(&Event::AttackBeaten) {
            self.squads_have_stood();
            self.everyone_wins(self.part_lost());
        }
        let destroyed = self.wrecks();
        events.extend((self.destroyed_told..destroyed).map(|_| Event::TankDestroyed));
        self.destroyed_told = destroyed;
        events.extend(self.leaders_who_fell(stood));
        events
    }

    /// How the fight has ended, once the Soviets are through or it is dark.
    pub(crate) fn ending(&self, dark: bool) -> Option<Ending> {
        if self.is_broken_through() {
            let left = !self.anyone_holds() && self.anyone_left();
            Some(if left {
                Ending::GivenUp
            } else {
                Ending::Overrun
            })
        } else if dark {
            Some(if self.anyone_holds() {
                Ending::Held
            } else {
                Ending::GivenUp
            })
        } else {
            None
        }
    }

    /// Whether enough Soviets are past the line for the platoon to lose it.
    pub(crate) fn is_broken_through(&self) -> bool {
        self.past_the_line >= self.breakthrough
    }

    /// Finns who have taken part, fallen or not.
    pub fn finns(&self) -> usize {
        self.count(Fighter::is_of_the_platoon)
    }

    /// Where the middle of a squad belongs, or whoever else has this role.
    fn middle_post_of(&self, role: Role) -> Spot {
        match role {
            Role::Finn(squad) => self.post_of(squad, size_of(squad) / 2),
            _ => self.next_post_of(role),
        }
    }

    /// Where a man of a squad belongs right now. A squad spreads out in a line along the front.
    pub(crate) fn post_of(&self, squad: usize, man: usize) -> Spot {
        let apart = self.drill_of(squad).metres_apart();
        let along = (man as f32 - (size_of(squad) - 1) as f32 / 2.0) * apart;
        let centre = match self.tasks[squad] {
            Task::Hold(spot) | Task::Attack(spot) => spot,
            Task::Follow => {
                let is_with_the_player = self.led == Some(squad);
                let leader = if is_with_the_player {
                    self.player().spot
                } else {
                    self.leader().spot
                };
                // Without a trench, squads go beside and behind each other, each by itself.
                let keeps_apart = self.works.are_missing() && !is_with_the_player;
                let (right, back) = if keeps_apart {
                    FOLLOW_AT[squad.min(FOLLOW_AT.len() - 1)]
                } else {
                    (0.0, 3.0)
                };
                Spot::new(leader.x + right, leader.z + back)
            }
        };
        // Every other man stands a little further back, so the line isn't ruler-straight. On the move,
        // nobody keeps in line at all. In an attack they do, so that they all see what they shoot at.
        let is_led = matches!(self.tasks[squad], Task::Follow);
        let (right, back) = if self.works.are_missing() && is_led {
            let differs = |what: usize| own(squad * 8 + what, man);
            (along + differs(1) - 0.5, 4.5 * differs(2))
        } else {
            (along, (man % 2) as f32 * 1.5)
        };
        self.on_the_ground(Spot::new(centre.x + right, centre.z + back))
    }

    fn send_wave(&mut self, now: u64, random: &mut SeededRandom) {
        let role = Role::Soviet(self.waves_sent);
        let Attackers {
            men,
            tanks,
            experience,
            gunners,
            ..
        } = self.wave;
        let ahead = self.wave_starts_ahead();
        self.lost_before = self.losses();
        self.destroyed_before = self.wrecks();
        self.fallen_before = 0;
        let sections = men.div_ceil(MEN_IN_A_SECTION).max(1);
        let front = 100.0 / sections as f32;
        let comes_from = std::mem::take(&mut self.comes_from);
        let tanks_come_from = std::mem::take(&mut self.tanks_come_from);
        let (mut led, mut corner) = (Leads::WELL, Spot::new(0.0, 0.0));
        for man in 0..men {
            let section = man / MEN_IN_A_SECTION;
            let is_the_leader = man.is_multiple_of(MEN_IN_A_SECTION);
            let leads = Leads::of_a_soviet_who_leads(is_the_leader, random);
            if is_the_leader {
                led = leads;
            }
            let drill = led.drill(experience);
            // Those who bunch up start somewhere on their squad's part of the front.
            let (wide, deep) = if drill.spreads_out {
                (front, NEAREST_START + EDGE)
            } else {
                (BUNCH.min(front), BUNCH)
            };
            if is_the_leader {
                corner = Spot::new(
                    -50.0 + front * section as f32 + random.between(0.0, front - wide),
                    random.between(-EDGE, NEAREST_START - deep),
                );
            }
            let x = corner.x + random.between(0.0, wide);
            let z = corner.z + random.between(0.0, deep);
            let (spot, goal) = match self.they_stay_at {
                Some(there) => {
                    let back = (z + EDGE) / (NEAREST_START + EDGE);
                    let spot = Spot::new(there.x + x, there.z - 8.0 + 16.0 * back);
                    let spot = spot.on_the_battlefield();
                    (spot, spot)
                }
                None => (Spot::new(x, z + ahead), Spot::new(x, EDGE)),
            };
            let came = comes_from.get(man);
            let (spot, goal) = match came {
                // They were here before, so nobody jumps anywhere.
                Some((_, here)) if self.they_stay_at.is_some() => (*here, *here),
                Some((_, here)) => (*here, Spot::new(here.x, EDGE)),
                None => (spot, goal),
            };
            let mut soviet = Fighter::new(role, spot, now);
            soviet.goal = goal;
            soviet.person = came.map(|it| it.0).unwrap_or_default();
            soviet.is_a_soviet(man, (leads, drill), experience, random);
            soviet.kit.is_down_to(self.soviets_bring);
            if soviet.kit.arm.is_automatic() {
                soviet.craft = gunners;
            }
            self.fighters.push(soviet);
        }
        for tank in 0..tanks {
            let x = random.between(-45.0, 45.0);
            let came = tanks_come_from.get(tank);
            let mut tank = match self.they_stay_at {
                Some(there) => {
                    let there = Spot::new(there.x + x, there.z);
                    Tank::that_stays(came.map_or(there, |it| it.1), now)
                }
                None => Tank::new(x, now).from(came.map(|it| &it.1)),
            };
            tank.person = came.map(|it| it.0).unwrap_or_default();
            self.tanks
                .push(tank.is_any_model(random).still_loads(now, random));
        }
        self.waves_sent += 1;
        self.wave_fighting = true;
        self.next_wave_at = if self.waves_sent < WAVES && !self.in_the_sector {
            now + random.pick(BETWEEN_WAVES)
        } else {
            u64::MAX
        };
    }

    pub(crate) fn move_everyone(&mut self, now: u64) {
        // Whoever follows can catch up.
        let march = self.on_the_way.map_or(MARCH, |pace| pace * 1.2);
        let mut men_seen = vec![0; self.tasks.len()];
        // Whether a squad sees enemies, found out before the first of its men moves.
        let mut sees = vec![None; self.tasks.len()];
        let mut runners = 0;
        for index in 0..self.fighters.len() {
            let fighter = &mut self.fighters[index];
            fighter.was = fighter.spot;
            if fighter.fallen {
                if let Role::Finn(squad) = fighter.role {
                    men_seen[squad] += 1;
                }
                continue;
            }
            let mut fighter = *fighter;
            let (goal, pace) = match fighter.role {
                Role::Leader => {
                    let walk = self.walk;
                    let ahead = Spot::new(fighter.spot.x + walk.x, fighter.spot.z + walk.z);
                    let pace = self.on_the_way.unwrap_or(LEADER_RUN);
                    let slow = if self.plays_the_leader() {
                        self.slowed()
                    } else {
                        1.0
                    };
                    (self.on_the_ground(ahead), pace * slow)
                }
                Role::Finn(squad) if fighter.by_hand => {
                    men_seen[squad] += 1;
                    let walk = self.walk_by_hand;
                    let ahead = Spot::new(fighter.spot.x + walk.x, fighter.spot.z + walk.z);
                    let pace = self.marches_by_hand.or(self.on_the_way);
                    let pace = pace.unwrap_or(LEADER_RUN);
                    (self.on_the_ground(ahead), pace * self.slowed())
                }
                Role::Finn(squad) => {
                    let march = match self.marches_by_hand {
                        Some(pace) if self.led == Some(squad) => pace * 1.2,
                        _ => march,
                    };
                    let man = men_seen[squad];
                    men_seen[squad] += 1;
                    let goal = if fighter.errand.is_some() {
                        Spot::new(fighter.spot.x, EDGE)
                    } else {
                        let post = self.post_of(squad, man);
                        let post = self.beside_the_gunner(&fighter, post).unwrap_or(post);
                        Spot::new(post.x + fighter.aside, post.z)
                    };
                    let to_the_rear = Spot::new(fighter.spot.x, REAR);
                    match self.runs_at(&fighter) {
                        _ if fighter.flees => (to_the_rear, FLEES),
                        _ if fighter.is_led_away() => (to_the_rear, march),
                        _ if let Some(delivery) = fighter.delivery => {
                            (self.runners_way(&fighter, delivery), RUN)
                        }
                        Some(tank) => (self.goes_after(tank, &fighter), HUNT),
                        None if let Some(way) = self.goes_under_fire(&fighter, (goal, march)) => {
                            way
                        }
                        None if self.may_cover(&fighter, goal)
                            && *sees[squad].get_or_insert_with(|| self.sees_enemies(squad))
                            && Self::is_his_turn(&fighter, man, now) =>
                        {
                            (fighter.spot, march)
                        }
                        None if matches!(self.tasks[squad], Task::Attack(_)) => (goal, HUNT),
                        None => (goal, march),
                    }
                }
                Role::Sergeant | Role::PlatoonRunner => {
                    let beside = self.beside_the_leader(fighter.role, runners);
                    runners += usize::from(fighter.role == Role::PlatoonRunner);
                    match fighter.delivery {
                        _ if fighter.flees => (Spot::new(fighter.spot.x, REAR), FLEES),
                        _ if fighter.is_led_away() => (Spot::new(fighter.spot.x, REAR), march),
                        _ if fighter.errand.is_some() => (Spot::new(fighter.spot.x, EDGE), march),
                        Some(delivery) => (self.runners_way(&fighter, delivery), RUN),
                        None => (beside, march.max(HUNT)),
                    }
                }
                Role::Engineer => (fighter.goal, MARCH),
                Role::Runner => {
                    let delivery = fighter.delivery.expect("he has an Order");
                    (self.runners_way(&fighter, delivery), RUN)
                }
                Role::Soviet(_) if now < fighter.moves_until && fighter.stops_to_shoot(now) => {
                    let aside = Spot::new(fighter.spot.x + fighter.aside, fighter.spot.z);
                    (aside, march)
                }
                Role::Soviet(_) => {
                    let (goal, pace) = self.attackers_way(&fighter);
                    if let Some(way) = self.goes_under_fire(&fighter, (goal, pace)) {
                        way
                    } else if pace == ATTACK && !fighter.stops_to_shoot(now) {
                        self.finds_a_way(&mut fighter, goal, pace, now)
                    } else {
                        (goal, pace)
                    }
                }
            };
            let stops = fighter.stops_to_shoot(now) && now >= fighter.moves_until;
            let stands = fighter.spot == goal || stops;
            if fighter.role.is_soviet() {
                fighter.stops = match () {
                    () if !stops || fighter.tactics() == SoldierTactics::Poor => Stance::Up,
                    () if self.wave.drill.rushes => Stance::Lies,
                    () => Stance::Kneels,
                };
            } else {
                let is_in_the_open =
                    self.is_on_its_way(&fighter) || self.goes_at_the_enemy(&fighter);
                let shoots = goal == fighter.spot && is_in_the_open;
                fighter.stops = if shoots { Stance::Kneels } else { Stance::Up };
            }
            // Nobody runs on the march.
            let marches = self.on_the_way.is_some()
                || self.marches_by_hand.is_some() && self.goes_with_the_player(&fighter);
            let runs = !marches && pace > MARCH && !stands;
            let pace = if runs {
                fighter.out_of_breath(pace)
            } else {
                pace
            };
            fighter.breathes(runs && pace > TIRES_FROM);
            if !stands {
                fighter.move_towards(goal, pace);
            }
            self.fighters[index] = fighter;
        }
    }

    /// Whether a man's squad goes somewhere where he isn't yet.
    fn is_on_its_way(&self, fighter: &Fighter) -> bool {
        const FAR: f32 = 5.0;
        let Role::Finn(squad) = fighter.role else {
            return false;
        };
        self.is_attacked() && self.post_of(squad, 0).distance(fighter.spot) > FAR
    }

    fn goes_at_the_enemy(&self, fighter: &Fighter) -> bool {
        let Role::Finn(squad) = fighter.role else {
            return false;
        };
        matches!(self.tasks[squad], Task::Attack(_))
    }

    /// Nobody runs straight at the enemy. He goes from one place to the next, a little to either side, and
    /// for a shell hole or a tree if there is one. The faster he has to go for that, the faster he goes.
    pub(crate) fn finds_a_way(
        &self,
        fighter: &mut Fighter,
        goal: Spot,
        pace: f32,
        now: u64,
    ) -> (Spot, f32) {
        /// How far he looks ahead, and how far to either side he goes on the way there, in metres.
        const AHEAD: f32 = 8.0;
        const ASIDE: f32 = 3.5;
        const COVER_WITHIN: f32 = 3.5;
        const FASTER: f32 = 1.35;
        let metres = fighter.spot.distance(goal);
        if metres <= AHEAD {
            return (goal, pace);
        }
        let ahead = Spot::new(
            (goal.x - fighter.spot.x) / metres,
            (goal.z - fighter.spot.z) / metres,
        );
        let gets_ahead =
            |to: Spot| (to.x - fighter.spot.x) * ahead.x + (to.z - fighter.spot.z) * ahead.z;
        if now >= fighter.picks_at || gets_ahead(fighter.heads_for) < 0.3 {
            let who = own(fighter.rhythm as usize, fighter.section);
            let turn = own(fighter.rhythm as usize, (now / BOUND) as usize);
            let aside = ASIDE * (2.0 * turn - 1.0);
            let wants = Spot::new(
                fighter.spot.x + ahead.x * AHEAD - ahead.z * aside,
                fighter.spot.z + ahead.z * AHEAD + ahead.x * aside,
            );
            let there = self.works.site().map_or(wants, |site| {
                let (from, to) = (site.point(fighter.spot), site.point(wants));
                let enemy = Site::bearing(from, site.point(goal));
                let ground = &site.land().ground;
                // A poor soldier stays in the open.
                let cover = cover_near(ground, to, enemy, COVER_WITHIN, &self.holes, who)
                    .filter(|_| fighter.tactics() != SoldierTactics::Poor);
                site.spot(way_around(ground, from, cover.map_or(to, |it| it.0)))
            });
            // Nobody leaves the ground in front of the barbed wire, or runs into it.
            let is_in_front = |spot: Spot| !self.works.wire_is_ahead(spot);
            let stays = is_in_front(fighter.spot)
                || !is_in_front(there) && there.z < BARBED_WIRE.start() - IN_FRONT_OF_IT;
            fighter.heads_for = if stays { there } else { goal };
            fighter.picks_at = now + BOUND;
        }
        let there = fighter.heads_for;
        let straight = gets_ahead(there) / fighter.spot.distance(there).max(0.01);
        let faster = if straight > 0.0 {
            (1.0 / straight).min(FASTER)
        } else {
            1.0
        };
        (there, pace * faster)
    }

    /// How much of their pace the player keeps.
    fn slowed(&self) -> f32 {
        const CROUCHING: f32 = 0.4;
        if self.crouches { CROUCHING } else { 1.0 }
    }

    /// Once one of a squad sees enemies, every other man stops to shoot at them while the rest go on, unless they
    /// are about to be where they were ordered to hold.
    fn may_cover(&self, fighter: &Fighter, goal: Spot) -> bool {
        /// Closer than this, they run for their trench, in metres.
        const NEARLY_THERE: f32 = 50.0;
        let Role::Finn(squad) = fighter.role else {
            return false;
        };
        let stops = match self.tasks[squad] {
            Task::Attack(_) | Task::Follow => true,
            Task::Hold(_) => goal.distance(fighter.spot) > NEARLY_THERE,
        };
        stops && fighter.can_fight()
    }

    fn is_his_turn(fighter: &Fighter, man: usize, now: u64) -> bool {
        let half = if fighter.drill.takes_turns {
            man as u64
        } else {
            0
        };
        (now / BOUND + half).is_multiple_of(2)
    }

    /// Squads that have got where they were to shoot from go on towards the enemy for as long as most of their men
    /// see nobody from there.
    pub(crate) fn squads_close_in(&mut self, enemy: f32) {
        /// How far they go on at a time, in metres.
        const FURTHER: f32 = 3.0;
        for squad in 0..self.squads() {
            let Task::Attack(there) = self.tasks[squad] else {
                continue;
            };
            let closer = Spot::new(there.x, there.z - FURTHER);
            let men = self.fighters.iter();
            let men = men.filter(|man| man.role == Role::Finn(squad) && man.can_fight());
            let men: Vec<&Fighter> = men.collect();
            let are_there = men.iter().filter(|man| man.spot.z <= there.z + FURTHER);
            if closer.z < enemy + CLOSES_IN_TO || 2 * are_there.count() < men.len() {
                continue;
            }
            let see = men.iter().filter(|man| self.sees_an_enemy(man));
            if 2 * see.count() < men.len() {
                self.attack(squad, closer);
            }
        }
    }

    /// Whether any man of a squad who can fight sees an enemy.
    fn sees_enemies(&self, squad: usize) -> bool {
        let men = self.fighters.iter();
        let mut men = men.filter(|man| man.role == Role::Finn(squad) && man.can_fight());
        men.any(|man| self.sees_an_enemy(man))
    }

    /// Whether he sees an enemy whom he could hit, in this fight or in another.
    fn sees_an_enemy(&self, man: &Fighter) -> bool {
        let is_close = |enemy: usize| self.fighters[enemy].spot.distance(man.spot) < FURTHEST_SHOT;
        self.nearest_stranger(man.role.is_soviet(), self.eyes_of(man), |_| true)
            .is_some()
            || self
                .nearest_enemy(man.role, self.eyes_of(man))
                .is_some_and(is_close)
    }

    /// Where an attacker goes next and how fast. They stop in front of barbed wire until there is a gap,
    /// and go for the men in the trench once they are through.
    fn attackers_way(&self, soviet: &Fighter) -> (Spot, f32) {
        let (spot, goal) = (soviet.spot, soviet.goal);
        let waits = self.they_stay_at.is_some() && !soviet.goes_home;
        if self.works.tangles(spot) {
            (goal, ATTACK * TANGLED)
        } else if (waits || soviet.attacks())
            && let Some(finn) = self.finn_beside(soviet)
        {
            (finn, STORM)
        } else if !soviet.attacks() {
            (goal, ATTACK)
        } else if self.works.wire_is_ahead(spot) {
            (self.way_through_the_wire(soviet), ATTACK)
        } else {
            let finn = self.nearest_of(spot, |man| man.holds());
            let finn = finn.map(|index| self.fighters[index].spot);
            match finn.filter(|finn| finn.distance(spot) <= STORMS_WITHIN) {
                Some(finn) => (finn, STORM),
                None => (goal, ATTACK),
            }
        }
    }

    /// The nearest Finn whom he sees close by, if no barbed wire is between them.
    fn finn_beside(&self, soviet: &Fighter) -> Option<Spot> {
        let is_close = |there: Spot| there.distance(soviet.spot) <= STORMS_WITHIN;
        let finn = self.nearest_enemy_in(soviet.role, self.eyes_of(soviet), is_close)?;
        let there = self.fighters[finn].spot;
        let can_get_there =
            self.works.wire_is_ahead(soviet.spot) == self.works.wire_is_ahead(there);
        can_get_there.then_some(there)
    }

    fn way_through_the_wire(&self, soviet: &Fighter) -> Spot {
        let spot = soviet.spot;
        let in_front = BARBED_WIRE.start() - IN_FRONT_OF_IT;
        if let Some(x) = soviet.cuts {
            // They kneel side by side.
            let beside = (soviet.rhythm % CUTTERS as u64) as f32 - 1.0;
            return Spot::new(x + beside, in_front);
        }
        match self.works.nearest_gap(spot.x) {
            Some(gap) if spot.z >= SEES_THE_GAP_FROM => {
                let sideways = (gap - spot.x).abs();
                if sideways < Works::GAP_WIDTH / 2.0 - 1.0 {
                    Spot::new(spot.x, EDGE)
                } else {
                    Spot::new(gap, (spot.z + sideways).min(in_front.max(spot.z)))
                }
            }
            Some(_) => soviet.goal,
            None => Spot::new(spot.x, soviet.covers_from().max(spot.z)),
        }
    }

    /// Soviets who stay where they are come at a strongpoint that fires at them.
    fn answer_the_trench(&mut self, now: u64) {
        let is_fired_on = self.wave_fighting && now < self.last_fire_at + STAYS_ENGAGED;
        if !is_fired_on || self.works.are_missing() || self.they_stay_at.take().is_none() {
            return;
        }
        for fighter in &mut self.fighters {
            if fighter.role.is_soviet() {
                fighter.goal = Spot::new(fighter.spot.x, EDGE);
            }
        }
        self.tanks.iter_mut().for_each(Tank::sets_off);
    }

    /// A few of the attackers cut gaps in the barbed wire, and others take over from those who fall.
    fn cut_the_wire(&mut self) {
        for x in CUTS_AT {
            let is_close = |gap: f32| (gap - x).abs() <= CLOSE_TO_A_GAP;
            let there = Spot::new(x, BARBED_WIRE.start() - IN_FRONT_OF_IT);
            if self.works.are_missing() || self.works.nearest_gap(x).is_some_and(is_close) {
                for man in &mut self.fighters {
                    man.cuts = man.cuts.filter(|at| *at != x);
                }
                continue;
            }
            let cuts = |man: &Fighter| man.attacks() && man.cuts == Some(x);
            for _ in self.count(cuts)..CUTTERS {
                let free =
                    |man: &Fighter| man.attacks() && man.cuts.is_none() && man.spot.z <= there.z;
                let Some(next) = self.nearest_of(there, free) else {
                    break;
                };
                self.fighters[next].cuts = Some(x);
            }
            let at_work = |man: &Fighter| cuts(man) && man.spot.distance(there) <= CUTTERS as f32;
            for _ in 0..self.count(at_work) {
                self.works.is_cut(x);
            }
        }
    }

    /// Men who meet in the trench or in front of it fight until one of them falls.
    fn fight_hand_to_hand(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.fighters.len() {
            let soviet = self.fighters[index];
            if !soviet.role.is_soviet() || soviet.fallen {
                continue;
            }
            let Some(other) = self.nearest_of(soviet.spot, Fighter::holds) else {
                continue;
            };
            let finn = self.fighters[other];
            if finn.spot.distance(soviet.spot) > HAND_TO_HAND || !random.chance(ONE_FALLS) {
                continue;
            }
            let in_a_trench = matches!(
                self.works.cover_at(finn.spot),
                Cover::Trench | Cover::Bunker
            );
            let better_placed = if in_a_trench { TRENCH_WINS } else { 0.5 };
            let ours = finn.wrestles() * better_placed;
            let theirs = soviet.wrestles() * (1.0 - better_placed);
            let finn_wins = random.chance(ours / (ours + theirs));
            let (winner, loser) = if finn_wins {
                (other, index)
            } else {
                (index, other)
            };
            self.shots.push(Shot {
                from: self.fighters[winner].spot,
                to: self.fighters[loser].spot,
                weapon: Weapon::Rifle,
                at: now,
                ends_above: Shot::AT_THE_BELT,
            });
            self.fighters[loser].loses_hand_to_hand();
        }
    }

    /// Whoever of these is closest to a spot.
    pub(crate) fn nearest_of(
        &self,
        spot: Spot,
        wanted: impl Fn(&Fighter) -> bool,
    ) -> Option<usize> {
        let men = self.fighters.iter().enumerate();
        men.filter(|(_, man)| wanted(man))
            .min_by(|(_, a), (_, b)| a.spot.distance(spot).total_cmp(&b.spot.distance(spot)))
            .map(|(index, _)| index)
    }

    /// Whether an attacker lies in front of the barbed wire, where others are cutting it.
    pub fn lies_down(&self, fighter: &Fighter) -> bool {
        fighter.attacks()
            && fighter.spot == fighter.was
            && fighter.spot.z >= COVERS_FROM - COVERS_DEPTH as f32
            && self.works.wire_is_ahead(fighter.spot)
            && fighter.tactics() != SoldierTactics::Poor
    }

    /// How someone keeps himself now, outside a trench.
    pub fn stance(&self, fighter: &Fighter) -> Stance {
        if self.lies_down(fighter) {
            Stance::Lies
        } else if fighter.spot != fighter.was || self.works.is_dug_in(fighter.spot) {
            Stance::Up
        } else {
            self.gets_low(fighter).unwrap_or(fighter.stops)
        }
    }

    /// A spot close enough to a tank to use a charge, on this side of it.
    pub(crate) fn beside(&self, tank: usize, from: Spot) -> Spot {
        let tank = self.tanks[tank].spot;
        let distance = tank.distance(from);
        let close = THROWS_WITHIN - 2.0;
        if distance <= close {
            from
        } else {
            tank.between(from, close / distance)
        }
    }

    /// Notices runners who have fallen, left the Battlefield, come back or stayed away too long.
    fn check_runners(&mut self, now: u64, events: &mut Vec<Event>) {
        for fighter in &mut self.fighters {
            let Some(errand) = &mut fighter.errand else {
                continue;
            };
            if !errand.gone && fighter.fallen {
                if !errand.killed {
                    events.push(Event::RunnerFell(errand.report));
                }
                fighter.errand = None;
            } else if !errand.gone {
                errand.gone = fighter.spot.z >= EDGE;
            } else if now >= errand.back_at && !fighter.fallen {
                if errand.killed {
                    fighter.fallen = true;
                    events.push(Event::RunnerPresumedDead);
                } else {
                    fighter.errand = None;
                }
            }
        }
    }

    pub(crate) fn everyone_shoots(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.fighters.len() {
            let fighter = self.fighters[index];
            let moving = fighter.spot != fighter.was;
            let by_hand = fighter.role == Role::Leader || fighter.by_hand;
            let busy = by_hand
                || self.keeps_down(&fighter) && !self.is_found(&fighter)
                || self.waits_to_fire(&fighter)
                || fighter.wounds.bandaged_at.is_some();
            if !fighter.can_fight() || moving || busy || fighter.ready_at > now {
                continue;
            }
            let tactics = fighter.tactics();
            let reach = if fighter.kit.arm.is_automatic() {
                FURTHEST_SHOT
            } else {
                tactics.opens_fire_within()
            };
            let reach = reach * fighter.sees_under_fire();
            let muzzle = self.muzzle_of(index);
            let in_reach =
                |target: &usize| self.fighters[*target].spot.distance(fighter.spot) < reach;
            let enemy = self.nearest_enemy(fighter.role, self.eyes_of(&fighter));
            let seen = enemy.filter(in_reach);
            let blocked = |target: &usize| {
                let there = self.fighters[*target].spot;
                !self.has_a_clear_shot(&muzzle, there)
            };
            let (enemy, seen) = if seen.as_ref().is_some_and(blocked) {
                // Someone of his own side is in the way, so he looks for another enemy.
                let is_clear = |spot| {
                    fighter.spot.distance(spot) < reach && self.has_a_clear_shot(&muzzle, spot)
                };
                let other = self.nearest_enemy_in(fighter.role, self.eyes_of(&fighter), is_clear);
                if other.is_none() {
                    // Only someone in another fight can be left to shoot at.
                    if let Some((stranger, _)) = self.stranger_before(&fighter, None, &muzzle) {
                        self.fires_at_a_stranger(index, stranger, now, random);
                    } else {
                        self.fighters[index].ready_at = now + LOOKS_AGAIN;
                    }
                    continue;
                }
                (other, other)
            } else {
                (enemy, seen)
            };
            let seen = seen.map(|target| (target, 1.0));
            if let Some(runaway) = self.runaway_before(index, enemy, now) {
                self.shoots_at_a_runaway(index, runaway, now, random);
                continue;
            }
            if let Some((stranger, _)) = self.stranger_before(&fighter, enemy, &muzzle) {
                self.fires_at_a_stranger(index, stranger, now, random);
                continue;
            }
            let target = seen.or_else(|| {
                let waits = tactics == SoldierTactics::VeryGood;
                let shoots_blindly = fighter.role.is_soviet() && !waits;
                let away = |index: usize| self.fighters[index].spot.distance(fighter.spot);
                let may_be_there = |index: &usize| {
                    let man = &self.fighters[*index];
                    shoots_blindly
                        && man.holds()
                        && away(*index) <= self.is_seen_within(man)
                        && self.is_known_to_be_there(man, now)
                };
                let eyes = self.eyes_of(&fighter);
                // Nobody shoots into the woods, or at the back of a hill.
                let sees_the_place = |index: &usize| {
                    let on_his_feet = Shown {
                        tall: ON_HIS_FEET,
                        ..self.shows(&self.fighters[*index])
                    };
                    self.sees(eyes, on_his_feet)
                };
                let all = (0..self.fighters.len()).filter(may_be_there);
                let hidden = nearest_where(all, away, sees_the_place);
                let hidden = hidden.filter(in_reach).filter(|target| !blocked(target));
                hidden.map(|target| (target, BLINDLY))
            });
            if let Some((target, sees)) = target {
                self.shoots_at_an_enemy(index, target, sees, now, random);
            } else {
                self.fighters[index].ready_at = now + LOOKS_AGAIN;
            }
        }
    }

    /// Whether enemies know where he is even when they don't see him: they know where the trench is, and where shots
    /// have just come from.
    fn is_known_to_be_there(&self, man: &Fighter, now: u64) -> bool {
        let has_fired = man.flashes_until > 0 && now < man.flashes_until + STAYS_ENGAGED;
        has_fired || self.works.is_dug_in(man.spot)
    }

    /// He shoots at an enemy whom he sees this well, if he has the rounds for it.
    fn shoots_at_an_enemy(
        &mut self,
        index: usize,
        target: usize,
        sees: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let fighter = self.fighters[index];
        let muzzle = self.muzzle_of(index);
        let there = self.fighters[target].spot;
        if fighter.kit.arm.is_automatic()
            && there.distance(fighter.spot) <= fighter.drill.bursts_reach()
        {
            if !self.has_a_burst(index) {
                return;
            }
            self.fighters[index].ready_at = now + random.pick(MACHINE_GUN_RELOAD);
            self.fighters[index].flashes_until = now + FLASHES;
            self.fighters[index].heading = fighter.spot.heading_to(there);
            let aim = FINNISH_AIM / FINNS_SHOOT * fighter.fires_bursts();
            self.gunner_learns(index);
            self.fire_a_burst(&muzzle, target, aim, now, random);
            self.changes_place(index, now);
            return;
        }
        if !self.has_a_round(index, now) {
            return;
        }
        let next = random.pick(NEXT_ROUND) as f32 * fighter.kit.arm.takes();
        self.fires(index, now, Some(next as u64));
        self.fighters[index].heading = fighter.spot.heading_to(there);
        let aim = if fighter.role.is_soviet() {
            SOVIET_AIM / SOVIETS_SHOOT
        } else {
            FINNISH_AIM / FINNS_SHOOT * AIMED
        };
        self.shoot(&muzzle, target, aim * sees * fighter.shoots(), now, random);
        self.changes_place(index, now);
    }

    /// Whether an enemy is close enough to see him even though he keeps down.
    fn is_found(&self, man: &Fighter) -> bool {
        let own = self.nearest_enemy(man.role, self.eyes_of(man));
        let own = own.map(|enemy| self.fighters[enemy].spot.distance(man.spot));
        let stranger = self.nearest_stranger(man.role.is_soviet(), self.eyes_of(man), |_| true);
        let mut near = own.into_iter().chain(stranger.map(|(_, away)| away));
        near.any(|away| away <= FINDS_HIDDEN_WITHIN)
    }

    /// Whether his squad only shoots once it is told to.
    fn waits_to_fire(&self, fighter: &Fighter) -> bool {
        match fighter.role {
            Role::Finn(squad) => self.holds_fire[squad],
            Role::Sergeant | Role::PlatoonRunner => self.holds_fire.iter().all(|holds| *holds),
            _ => false,
        }
    }

    /// Attackers with charges go for the bunkers they reach.
    fn blow_up_bunkers(&mut self, random: &mut SeededRandom, events: &mut Vec<Event>) {
        if !self.wave.drill.blows_up_bunkers {
            return;
        }
        for index in 0..self.works.bunkers().len() {
            let bunker = self.works.bunkers()[index];
            let close = self.count(|man| {
                man.role.is_soviet()
                    && !man.fallen
                    && man.spot.distance(bunker.spot) <= REACHES_A_BUNKER_WITHIN
            });
            if !bunker.destroyed && (0..close).any(|_| random.chance(BLOWS_UP_A_BUNKER)) {
                self.lose_a_bunker(index, random, events);
                self.works.bunkers_mut()[index].is_blown_up = true;
            }
        }
    }

    /// Each bunker's machine gun fires to the front while someone in there can work it.
    pub(crate) fn bunkers_shoot(&mut self, now: u64, random: &mut SeededRandom) {
        for index in 0..self.works.bunkers().len() {
            let bunker = self.works.bunkers()[index];
            let crew = |man: &Fighter| {
                man.role.is_led()
                    && man.can_fight()
                    && !self.keeps_down(man)
                    && !self.waits_to_fire(man)
                    && bunker.holds(man.spot)
            };
            if bunker.ready_at > now || !self.fighters.iter().any(crew) {
                continue;
            }
            let muzzle = self.muzzle_of_a_bunker(bunker.spot);
            let is_ahead = |spot: Spot| {
                spot.z < bunker.spot.z
                    && spot.distance(bunker.spot) < FURTHEST_SHOT
                    && self.has_a_clear_shot(&muzzle, spot)
            };
            let target = self.nearest_enemy_in(Role::Leader, bunker.spot, is_ahead);
            let away = |target: usize| self.fighters[target].spot.distance(bunker.spot);
            let stranger = self.nearest_stranger(false, bunker.spot, is_ahead);
            let stranger = stranger.filter(|(_, it)| target.is_none_or(|own| *it < away(own)));
            if target.is_none() && stranger.is_none() || !self.are_brought(false, BURST as u32) {
                continue;
            }
            let firing = &mut self.works.bunkers_mut()[index];
            firing.ready_at = now + random.pick(MACHINE_GUN_RELOAD);
            firing.seen_until = now + STAYS_ENGAGED;
            for man in &mut self.fighters {
                if man.role.is_led() && man.is_here() && bunker.holds(man.spot) {
                    man.flashes_until = now + FLASHES;
                }
            }
            if let Some((stranger, _)) = stranger {
                self.fires_a_burst_at_strangers(&muzzle, stranger, FINNISH_AIM, now, random);
            } else if let Some(target) = target {
                self.fire_a_burst(&muzzle, target, FINNISH_AIM, now, random);
            }
        }
    }

    pub(crate) fn nearest_enemy(&self, role: Role, from: impl Into<Eyes>) -> Option<usize> {
        self.nearest_enemy_in(role, from, |_| true)
    }

    /// The nearest enemy whom someone there sees, among those who stand where they can be hit.
    fn nearest_enemy_in(
        &self,
        role: Role,
        from: impl Into<Eyes>,
        in_reach: impl Fn(Spot) -> bool,
    ) -> Option<usize> {
        let eyes = from.into();
        let spot = eyes.spot;
        let enemies = self.fighters.iter().enumerate().filter(|(_, other)| {
            !other.fallen
                && other.is_here()
                && other.role.is_soviet() != role.is_soviet()
                && other.spot.distance(spot) <= self.is_seen_within(other)
                && (!self.keeps_down(other) || other.spot.distance(spot) <= FINDS_HIDDEN_WITHIN)
        });
        let away = |index: usize| self.fighters[index].spot.distance(spot);
        let is_seen = |index: &usize| {
            let other = &self.fighters[*index];
            in_reach(other.spot) && self.sees(eyes, self.shows(other))
        };
        nearest_where(enemies.map(|(index, _)| index), away, is_seen)
    }

    pub(crate) fn shoot(
        &mut self,
        from: &Muzzle,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        self.is_seen_firing(from.spot, at, Weapon::Rifle, now);
        self.may_hit(from, at, aim, now, random);
    }

    /// A machine gun sweeps the target and whoever is close to it.
    pub(crate) fn fire_a_burst(
        &mut self,
        from: &Muzzle,
        at: usize,
        aim: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        self.is_seen_firing(from.spot, at, Weapon::MachineGun, now);
        let target = self.fighters[at];
        let swept = |man: &Fighter| {
            man.is_here()
                && man.role.is_soviet() == target.role.is_soviet()
                && man.spot.distance(target.spot) <= SWEPT
                && (man.spot == target.spot || self.has_a_clear_shot(from, man.spot))
        };
        let men = 0..self.fighters.len();
        let swept: Vec<usize> = men.filter(|man| swept(&self.fighters[*man])).collect();
        for _ in 0..BURST {
            let man = swept[random.pick(0..=swept.len() as u64 - 1) as usize];
            self.may_hit(from, man, aim * SPRAYED, now, random);
        }
    }

    fn is_seen_firing(&mut self, from: Spot, at: usize, weapon: Weapon, now: u64) {
        let target = self.fighters[at];
        self.shots.push(Shot {
            from,
            to: target.spot,
            weapon,
            at: now,
            ends_above: Shot::AT_THE_BELT,
        });
        if target.role.is_soviet() {
            self.last_fire_at = now;
        }
    }

    fn may_hit(&mut self, from: &Muzzle, at: usize, aim: f32, now: u64, random: &mut SeededRandom) {
        let target = self.fighters[at];
        let falls = aim * closeness(from.spot.distance(target.spot)) * self.exposed(&target, now);
        self.lets_fly(from, &self.body_of(at), falls, now, random);
    }

    /// How much of the chance to be hit someone's cover leaves.
    pub(crate) fn exposed(&self, target: &Fighter, now: u64) -> f32 {
        let behind_a_tank = |tank: &Tank| {
            tank.state == TankState::Attacking
                && tank.spot.z > target.spot.z
                && tank.spot.distance(target.spot) <= BEHIND
        };
        let cover = self.works.cover_at(target.spot);
        // Attackers don't know the trench, so it is only good for the platoon. A foxhole hides anyone.
        let knows_it = !target.role.is_soviet() || self.works.is_in_a_foxhole(target.spot);
        let cover = if !knows_it && cover == Cover::Trench {
            Cover::Trees
        } else {
            cover
        };
        let hidden = if self.keeps_down(target) {
            KEEPING_DOWN
        } else if target.role.is_soviet() && self.tanks.iter().any(behind_a_tank) {
            BEHIND_A_TANK
        } else if self.lies_down(target)
            || self.gets_low(target).is_some()
            || self.wave.drill.rushes
                && target.stops_to_shoot(now)
                && target.tactics() != SoldierTactics::Poor
        {
            LIES_DOWN
        } else {
            1.0
        };
        let covered = if target.drill.takes_turns && self.runs_forward(target) {
            COVERED
        } else {
            1.0
        };
        let lost = if now < target.moves_until {
            HARD_TO_FIND
        } else {
            1.0
        };
        cover.chance_left() * hidden * covered * lost / target.hides()
    }

    /// Whether he is on his way to the enemy, with his squad.
    fn runs_forward(&self, man: &Fighter) -> bool {
        self.is_attacking(man) && man.spot != man.was
    }

    pub(crate) fn is_attacking(&self, man: &Fighter) -> bool {
        match man.role {
            Role::Finn(squad) => matches!(self.tasks[squad], Task::Attack(_)),
            _ => man.attacks(),
        }
    }

    /// Whether his squad has been told to leave the line.
    pub(crate) fn is_withdrawing(&self, man: &Fighter) -> bool {
        let Role::Finn(squad) = man.role else {
            return false;
        };
        self.tasks[squad].place().is_some_and(|to| to.z >= REAR)
    }

    /// Lets Soviets through the line, turns a beaten wave back, and notices when it is gone.
    fn settle_wave(&mut self, events: &mut Vec<Event>) {
        let fallen = self.fallen_in_this_wave();
        if fallen * MEN_IN_A_WAVE >= self.wave.men * WAVE_BREAKS_AT {
            self.turn_the_wave_back();
        }
        let past = |fighter: &Fighter| {
            fighter.role.is_soviet() && !fighter.fallen && fighter.spot.z > BEHIND_THE_LINE
        };
        self.past_the_line += self.count(past);
        let (departed, in_the_sector) = (&mut self.departed, self.in_the_sector);
        self.fighters.retain(|fighter| {
            let home = fighter.goes_home && fighter.spot.z <= -EDGE;
            let stays = fighter.fallen || !(home || past(fighter));
            if !stays && in_the_sector {
                departed
                    .men
                    .push((fighter.person, fighter.spot, fighter.goes_home));
            }
            stays
        });
        let infantry_left = self.count(|fighter| fighter.role.is_soviet() && !fighter.fallen) > 0;
        if !infantry_left {
            self.turn_the_wave_back();
        }
        if !infantry_left && !self.tanks_run() {
            self.wave_fighting = false;
            if !self.in_the_sector && self.waves_sent < WAVES {
                self.wave = Attackers::new(MEN_IN_A_WAVE, TANKS[self.waves_sent]);
            }
            events.push(Event::AttackBeaten);
        }
    }

    fn turn_the_wave_back(&mut self) {
        for fighter in &mut self.fighters {
            if fighter.role.is_soviet() {
                fighter.goes_home = true;
                fighter.goal = Spot::new(fighter.spot.x, fighter.spot.z.min(-EDGE));
            }
        }
        for tank in &mut self.tanks {
            tank.turn_back();
        }
    }
}

/// The nearest of these for which something holds that takes long to find out.
pub(crate) fn nearest_where(
    all: impl Iterator<Item = usize>,
    away: impl Fn(usize) -> f32,
    holds: impl Fn(&usize) -> bool,
) -> Option<usize> {
    let mut all: Vec<(f32, usize)> = all.map(|it| (away(it), it)).collect();
    let nearer = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
    // Mostly it is the very first.
    let (_, nearest) = all.iter().copied().min_by(nearer)?;
    if holds(&nearest) {
        return Some(nearest);
    }
    all.sort_unstable_by(nearer);
    all.into_iter().skip(1).map(|(_, it)| it).find(holds)
}

/// How much of the chance to hit is left this far away.
pub(crate) fn closeness(metres: f32) -> f32 {
    (1.0 - metres / FURTHEST_SHOT).max(0.0)
}

/// Whether a platoon that nobody has seen fight has such a man, whom the player can become. Its radio man
/// stays with the radio.
pub(crate) fn can_be_a_man_of(squad: usize, number: usize) -> bool {
    number < size_of(squad) && (squad, number) != (HAS_THE_RADIO, RADIO_MAN)
}

pub(crate) fn size_of(squad: usize) -> usize {
    let size = SQUAD_SIZES.get(squad).copied();
    size.unwrap_or(MEN_IN_THE_RESERVE)
}

/// Where the middle of a squad stands on the line, with this many side by side.
pub(crate) fn along_the_line(squad: usize, squads: usize) -> f32 {
    (squad as f32 - (squads - 1) as f32 / 2.0) * BETWEEN_SQUADS
}

/// What someone starts a day with.
fn charges_of(role: Role) -> u32 {
    match role {
        Role::Leader => LEADER_CHARGES,
        Role::Finn(_) | Role::Sergeant | Role::PlatoonRunner => CHARGES,
        Role::Engineer | Role::Runner | Role::Soviet(_) => 0,
    }
}

impl Fighter {
    pub(crate) fn new(role: Role, spot: Spot, ready_at: u64) -> Self {
        Self {
            person: Person::default(),
            role,
            fallen: false,
            spot,
            was: spot,
            heading: 0.0,
            goal: spot,
            ready_at,
            flashes_until: 0,
            kit: Kit::with(if role.is_soviet() {
                Arm::Mosin
            } else {
                Arm::M27
            }),
            wounds: Wounds::default(),
            breath: 1.0,
            section: 0,
            rhythm: 0,
            radio_man: false,
            cuts: None,
            errand: None,
            delivery: None,
            charges: charges_of(role),
            next_throw_at: 0,
            hunts: None,
            morale: Morale::usual(0, 0.0),
            skills: Skills::AVERAGE,
            leads: Leads::WELL,
            drill: Leads::WELL.drill(0.0),
            flees: false,
            goes_home: false,
            by_hand: false,
            halted_at: None,
            on_a_job: false,
            is_missed: false,
            stops: Stance::Up,
            sets_off_at: 0,
            strides: MARCH,
            heads_for: spot,
            picks_at: 0,
            aside: 0.0,
            moves_until: 0,
            craft: Craft::NEW,
            assists: false,
            own_men_hit: 0,
            has_murdered: false,
            startled: 0.0,
            ducks_for: 0,
            cover: None,
        }
    }

    /// Gives him this much Morale, and Skills of his own.
    fn is_a_finn(&mut self, morale: Morale, random: &mut SeededRandom) {
        self.skills = Skills::of_a_finn(random);
        self.leads = Leads::of_a_finn(random);
        self.morale = morale.with_nerve(skill::any(random) + FINNS_ARE_BETTER_BY);
    }

    /// Makes him this man of a group of Soviets, counted from 0, with Skills of his own.
    pub(crate) fn is_a_soviet(
        &mut self,
        man: usize,
        (leads, drill): (Leads, SquadDrill),
        experience: f32,
        random: &mut SeededRandom,
    ) {
        self.rhythm = random.pick(RHYTHMS);
        self.skills = Skills::of_a_soviet(random);
        (self.leads, self.drill) = (leads, drill);
        self.section = man / MEN_IN_A_SECTION;
        self.kit = Kit::of_a_soviet(man % MEN_IN_A_SECTION, random);
        self.morale = self.morale.with_experience(experience);
    }

    /// Whether he belongs to the platoon or was sent to help it.
    fn is_of_the_platoon(&self) -> bool {
        !matches!(self.role, Role::Soviet(_) | Role::Runner)
    }

    /// Rounds in his weapon.
    pub fn rounds_left(&self, now: u64) -> u32 {
        self.kit.rounds_left(self.ready_at, now)
    }

    /// Whether he belongs to the same squad.
    pub(crate) fn is_with(&self, other: &Self) -> bool {
        self.role == other.role && self.section == other.section
    }

    /// How well they shoot, where 1 is average for both sides and new.
    pub(crate) fn shoots(&self) -> f32 {
        let knows_how = self.skills.shooting * self.skills.with(self.morale.experience());
        knows_how * self.wounds.aim_left() * self.aims_under_fire()
    }

    /// The same with a machine gun, which takes more than a good eye.
    pub(crate) fn fires_bursts(&self) -> f32 {
        self.shoots() * self.craft.does()
    }

    /// How good they are hand to hand, where 1 is new. How well they shoot is no help there.
    pub(crate) fn wrestles(&self) -> f32 {
        grown(self.morale.experience())
    }

    /// How well they hide and use cover, where 1 is average and new.
    fn hides(&self) -> f32 {
        self.skills.fieldcraft * self.skills.with(self.morale.experience())
    }

    /// He is someone with these Skills who has been through this much, from 0 to 1.
    fn is(&mut self, (skills, experience): (Skills, f32)) {
        self.skills = skills;
        self.morale = self.morale.with_experience(experience);
        if skills.is_untrained {
            self.morale = self.morale.with_nerve(LEAST_NERVE);
        }
    }

    /// How fast someone still is who wants to run this fast.
    pub(crate) fn out_of_breath(&self, pace: f32) -> f32 {
        MARCH + (pace - MARCH) * (self.breath / SHORT_OF_BREATH).min(1.0)
    }

    /// Those with more stamina can run for longer.
    pub(crate) fn breathes(&mut self, runs: bool) {
        let by = if runs {
            -1.0 / (BREATH_LASTS * self.skills.with(self.morale.experience()))
        } else {
            1.0 / BREATH_COMES_BACK
        };
        self.breath = (self.breath + by).clamp(0.0, 1.0);
    }

    /// Nobody can see him, and he does nothing.
    pub(crate) fn is_nobody(&mut self) {
        self.fallen = true;
        self.errand = Some(Errand {
            report: 0,
            killed: true,
            back_at: u64::MAX,
            gone: true,
        });
    }

    /// He leaves everything and runs to the rear.
    pub(crate) fn runs(&mut self) {
        self.flees = true;
        self.hunts = None;
    }

    /// Whether they are on the Battlefield. A runner who has left it isn't, dead or alive.
    pub fn is_here(&self) -> bool {
        self.errand.is_none_or(|errand| !errand.gone)
    }

    fn is_free_to_fight(&self) -> bool {
        let doesnt_fight = matches!(self.role, Role::Engineer | Role::Runner);
        self.errand.is_none() && self.delivery.is_none() && !doesnt_fight
    }

    /// Whether he carries an Order or a Report, or comes back from that.
    pub fn is_a_runner(&self) -> bool {
        self.errand.is_some() || self.delivery.is_some()
    }

    /// Whether they are still with the others, also while they are on an errand.
    pub(crate) fn has_stayed(&self) -> bool {
        !self.fallen && !self.flees && !self.is_led_away()
    }

    /// Whether they are standing and free to fight.
    pub fn can_fight(&self) -> bool {
        self.has_stayed() && self.is_free_to_fight()
    }

    /// Whether the others have taken his weapon and lead him to the rear. Nobody does that to the Platoon
    /// Leader or the player, who are judged once the day is over.
    pub(crate) fn is_led_away(&self) -> bool {
        self.has_murdered && !self.by_hand && self.role != Role::Leader
    }

    pub(crate) fn goes_back_home(&mut self) {
        self.goes_home = true;
    }

    pub(crate) fn holds(&self) -> bool {
        self.can_fight() && !self.role.is_soviet() && self.spot.z < BEHIND_THE_LINE
    }

    /// Nobody sends a man who limps.
    pub(crate) fn can_run(&self) -> bool {
        let is_free = self.can_fight() && !self.radio_man && !self.by_hand;
        is_free
            && matches!(self.role, Role::Finn(_) | Role::PlatoonRunner)
            && self.wounds.pace_left() >= 1.0
    }

    /// Where they are this far into the next step.
    pub fn drawn_at(&self, part_of_step: f32) -> Spot {
        self.was.between(self.spot, part_of_step)
    }

    /// Whether this is a Soviet who comes at the platoon and hasn't been turned back.
    fn attacks(&self) -> bool {
        self.role.is_soviet() && !self.fallen && self.goal.z > 0.0
    }

    /// Where he lies down to shoot while others cut the barbed wire.
    fn covers_from(&self) -> f32 {
        COVERS_FROM - (self.rhythm % COVERS_DEPTH) as f32
    }

    /// Where he is in the pattern of running and shooting. One half of a squad is on when the other is
    /// off, or all of it is on together.
    pub(crate) fn turn(&self) -> u64 {
        let half = if self.drill.takes_turns {
            self.rhythm % 2 * BOUND
        } else {
            0
        };
        self.section as u64 * BETWEEN_SECTIONS + half
    }

    /// Nobody stops who cuts the barbed wire or is past it.
    fn stops_to_shoot(&self, now: u64) -> bool {
        self.attacks()
            && self.cuts.is_none()
            && (-FIELD_EDGE - 20.0..*BARBED_WIRE.start()).contains(&self.spot.z)
            && ((now + self.turn()) / BOUND).is_multiple_of(2)
    }

    pub(crate) fn move_towards(&mut self, goal: Spot, pace: f32) {
        if self.spot != goal {
            let pace = pace * self.wounds.pace_left();
            let distance = self.spot.distance(goal);
            self.heading = self.spot.heading_to(goal);
            self.spot = self.spot.between(goal, (pace / distance).min(1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Land;
    use crate::footwork::FASTEST;

    #[test]
    fn a_squad_is_as_seasoned_as_its_own_men() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        for man in &mut battle.fighters {
            if man.role == Role::Finn(1) {
                man.morale = man.morale.with_experience(1.0);
            }
        }
        assert_eq!(battle.seasoning(0), Some(Seasoning::Green));
        assert_eq!(battle.seasoning(1), Some(Seasoning::Veteran));
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Finn(1);
        }
        assert_eq!(battle.seasoning(1), None);
    }

    #[test]
    fn a_man_shoots_and_hides_as_well_as_his_skills_and_experience_allow() {
        let mut man = Battle::new(&mut SeededRandom::new(1)).fighters[1];
        man.skills = Skills {
            shooting: 0.8,
            fieldcraft: 1.2,
            is_untrained: false,
        };
        for (experience, shoots, hides) in [(0.0, 0.8, 1.2), (1.0, 1.2, 1.8)] {
            man.morale = man.morale.with_experience(experience);
            assert!((man.shoots() - shoots).abs() < 1e-5 && (man.hides() - hides).abs() < 1e-5);
        }
    }

    /// How many metres the Platoon Leader runs in this many seconds.
    fn runs(battle: &mut Battle, seconds: u64) -> f32 {
        let start = battle.leader().spot;
        let mut metres = 0.0;
        for step in 0..steps_in(seconds) {
            // Back and forth, so that they never reach the edge.
            let way = if step / 200 % 2 == 0 { 1.0 } else { -1.0 };
            battle.walk(Spot::new(way, 0.0));
            battle.move_everyone(step);
            metres += battle.leader().spot.distance(battle.leader().was);
        }
        battle.walk(Spot::new(0.0, 0.0));
        assert!(battle.leader().spot.distance(start) < 40.0);
        metres
    }

    #[test]
    fn whoever_runs_for_too_long_gets_slower_until_they_have_rested() {
        let after_a_minute = |who| {
            let mut battle = Battle::new(&mut SeededRandom::new(1));
            battle.leader_is(who);
            let metres = runs(&mut battle, 60);
            (battle, metres)
        };
        let (_, untrained) = after_a_minute((Skills::NONE, 0.0));
        let (mut battle, new) = after_a_minute((Skills::OF_A_NEW_FINN, 0.0));
        let (_, veteran) = after_a_minute((Skills::OF_A_NEW_FINN, 1.0));
        assert!(
            untrained < new - 20.0 && new < veteran,
            "{untrained} {new} {veteran}"
        );
        assert!((veteran - 210.0).abs() < 1.0, "{veteran}");
        assert!(battle.player_breath() < SHORT_OF_BREATH);
        let tired = runs(&mut battle, 10);
        assert!(tired < 25.0, "{tired}");
        for step in 0..steps_in(90) {
            battle.move_everyone(step);
        }
        assert!(battle.player_breath() > 0.99);
        assert!((runs(&mut battle, 10) - 35.0).abs() < 0.5);
    }

    #[test]
    fn attackers_get_their_breath_back_while_they_stop_to_shoot() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        let line = crate::Point {
            east: 2_000.0,
            north: 2_000.0,
        };
        battle.works = Works::on(Site::in_the_country(Land::summa(), line, 0.0));
        let mut stopped = 0;
        for now in 0..steps_in(120) {
            let before = battle.fighters.clone();
            battle.step(now, random);
            for (man, before) in battle.fighters.iter().zip(&before) {
                let is_he = man.rhythm == before.rhythm;
                if is_he && man.role.is_soviet() && !man.fallen && man.spot == before.spot {
                    assert!(man.breath >= before.breath);
                    stopped += usize::from(before.breath < 1.0);
                }
            }
        }
        assert!(stopped > 0);
    }

    #[test]
    fn nobody_loses_their_breath_on_the_march() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.on_the_way = Some(pace(3.0));
        runs(&mut battle, 60);
        assert_eq!(battle.player_breath(), 1.0);
    }

    fn men_of(battle: &Battle, role: Role) -> Vec<&Fighter> {
        let its = |man: &&Fighter| man.role == role && !man.fallen;
        battle.fighters.iter().filter(its).collect()
    }

    /// How many of each squad there are, then sergeants and runners.
    fn everyone(battle: &Battle) -> Vec<usize> {
        let squads = (0..battle.squads()).map(Role::Finn);
        let roles = squads.chain([Role::Sergeant, Role::PlatoonRunner]);
        roles.map(|role| men_of(battle, role).len()).collect()
    }

    #[test]
    fn a_platoon_has_the_men_and_weapons_of_1939() {
        let battle = Battle::new(&mut SeededRandom::new(1));
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 1, 2]);
        assert_eq!((battle.alive(), PLATOON), (38, 38));
        let gun = |squad| {
            let men = men_of(&battle, Role::Finn(squad));
            let mut arms = men.iter().map(|man| man.kit.arm);
            arms.find(|arm| arm.is_automatic())
        };
        let (light, submachine) = (Some(Arm::LahtiSaloranta), Some(Arm::Suomi));
        assert_eq!(
            [0, 1, 2, 3].map(gun),
            [light, submachine, light, submachine]
        );
        assert_eq!(battle.count(|man| man.radio_man), 1);
    }

    #[test]
    fn squads_stand_side_by_side_across_the_line() {
        let battle = Battle::new(&mut SeededRandom::new(1));
        let ends = |squad| {
            let men = men_of(&battle, Role::Finn(squad));
            let along = || men.iter().map(|man| man.spot.x);
            let left = along().fold(f32::INFINITY, f32::min);
            (left, along().fold(f32::NEG_INFINITY, f32::max))
        };
        for squad in 0..3 {
            assert!(ends(squad).1 + 3.0 < ends(squad + 1).0);
        }
        // All of them are in the trench.
        let ends = battle.fighters.iter().filter(|man| man.spot.x.abs() > 40.0);
        assert!(ends.clone().count() > 5);
        assert!(
            ends.clone()
                .all(|man| battle.works.cover_at(man.spot) != Cover::None)
        );
    }

    #[test]
    fn losses_and_new_men_are_shared_out_by_the_size_of_a_squad() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(21, Morale::usual(50, 1.0), nerves(), random);
        assert_eq!(everyone(&battle), [4, 5, 3, 5, 1, 2]);
        battle.new_day(PLATOON, nerves(), random);
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 1, 2]);
        // With so few left, the runners and the sergeant fight in a squad.
        battle.new_day(10, nerves(), random);
        assert_eq!(everyone(&battle)[4..], [0, 0]);
        battle.new_day(PLATOON, nerves(), random);
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 1, 2]);
        battle.reserve_arrives(random);
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 12, 1, 2]);
    }

    #[test]
    fn the_sergeant_takes_over_and_another_comes_at_midnight() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(PLATOON, Morale::usual(50, 1.0), nerves(), random);
        let sergeant = men_of(&battle, Role::Sergeant)[0].skills;
        // Someone else is nearer.
        battle.fighters[1].spot = battle.leader().spot;
        battle.fighters[0].fallen = true;
        assert!(battle.a_sergeant_takes_over());
        assert_eq!(battle.leader().skills, sergeant);
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 0, 2]);
        // The next time it is the nearest man.
        battle.fighters[1].spot = battle.leader().spot;
        battle.fighters[0].fallen = true;
        assert!(battle.a_sergeant_takes_over());
        assert_eq!(everyone(&battle), [6, 10, 7, 10, 0, 2]);
        battle.new_day(PLATOON, nerves(), random);
        assert_eq!(everyone(&battle), [7, 10, 7, 10, 1, 2]);
    }

    #[test]
    fn runners_and_the_sergeant_stay_with_the_platoon_leader() {
        let random = &mut SeededRandom::new(1);
        let mut battle = Battle::new(random);
        battle.next_wave_at = u64::MAX;
        battle.leader_walks(Spot::new(-1.0, 0.0));
        for now in 0..400 {
            battle.step(now, random);
        }
        let leader = battle.leader().spot;
        assert!(leader.x < -40.0);
        battle.leader_walks(Spot::new(0.0, 0.0));
        for now in 400..600 {
            battle.step(now, random);
        }
        for role in [Role::Sergeant, Role::PlatoonRunner] {
            let men = men_of(&battle, role);
            assert!(men.iter().all(|man| man.spot.distance(leader) < 5.0));
        }
        let [one, other] = men_of(&battle, Role::PlatoonRunner)[..] else {
            panic!("there are two runners");
        };
        assert!(one.spot.distance(other.spot) > 1.0);
    }

    #[test]
    fn they_leave_with_the_squads_if_the_platoon_leader_has_fallen() {
        let random = &mut SeededRandom::new(1);
        let mut battle = Battle::new(random);
        battle.next_wave_at = u64::MAX;
        battle.fighters[0].fallen = true;
        battle.withdraw();
        for now in 0..2_400 {
            battle.step(now, random);
        }
        assert_eq!((battle.holding(), battle.alive()), (0, PLATOON - 1));
    }

    #[test]
    fn nobody_turns_back_from_a_gap_to_cut_the_wire_elsewhere() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.works.flatten(Spot::new(-42.0, 6.5));
        for z in [6.5, 4.0] {
            let mut soviet = Fighter::new(Role::Soviet(0), Spot::new(-42.0, z), 0);
            soviet.goal = Spot::new(-42.0, EDGE);
            battle.fighters.push(soviet);
        }
        battle.cut_the_wire();
        let cuts: Vec<bool> = battle.fighters[PLATOON..]
            .iter()
            .map(|man| man.cuts.is_some())
            .collect();
        assert_eq!(cuts, [false, true]);
    }

    #[test]
    fn a_squad_that_has_lost_men_is_helped_and_a_small_one_is_not() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        assert_eq!([0, 1].map(|squad| battle.is_helped(squad)), [0, 0]);
        for men in &mut battle.fighters[1..6] {
            men.fallen = true;
        }
        // Two of seven are left. With a third man, the other would have a smaller part left.
        assert_eq!(battle.is_helped(0), 2);
        assert_eq!(everyone(&battle), [4, 10, 7, 8, 1, 2]);
    }

    #[test]
    fn the_player_hears_nothing_new_when_their_place_moves_by_a_few_metres() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.is_led_in_person(3, None);
        let place = battle.wanted.place().unwrap();
        for (metres, is_new) in [(9.0, false), (11.0, true)] {
            battle.wants(3, Task::Hold(Spot::new(place.x, place.z + metres)));
            assert_eq!(battle.wants_something_else(), is_new);
        }
    }

    #[test]
    fn those_with_the_platoon_leader_keep_down_and_hold_fire_once_every_squad_does() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        let quiet = |battle: &Battle| {
            let sergeant = men_of(battle, Role::Sergeant)[0];
            (battle.keeps_down(sergeant), battle.waits_to_fire(sergeant))
        };
        for squad in 0..SQUADS {
            assert_eq!(quiet(&battle), (false, false));
            battle.down[squad] = true;
            battle.holds_fire[squad] = true;
        }
        assert_eq!(quiet(&battle), (true, true));
        battle.down[0] = false;
        assert_eq!(quiet(&battle), (false, true));
        battle.leader_down = true;
        assert!(quiet(&battle).0);
    }

    #[test]
    fn a_runner_goes_to_headquarters_before_any_man_of_a_squad() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.send_runners(0, &[false; 3], 1_000);
        let sent = battle.fighters.iter().filter(|man| man.errand.is_some());
        let sent: Vec<Role> = sent.map(|man| man.role).collect();
        assert_eq!(
            sent.iter().filter(|it| **it == Role::PlatoonRunner).count(),
            2
        );
        assert!(!sent.contains(&Role::Sergeant));
    }

    #[test]
    fn a_platoon_takes_all_its_men_to_a_new_line() {
        let random = &mut SeededRandom::new(1);
        let usual = Morale::usual(50, 1.0);
        for men in [2, 8, PLATOON, 52] {
            let battle = Battle::in_the_sector(men, usual, Nerves::new(usual, 0), random);
            assert_eq!(battle.alive(), men);
            assert!(battle.fighters().iter().all(|man| man.spot.z < EDGE));
        }
    }

    #[test]
    fn new_men_come_up_from_behind_and_have_the_usual_morale() {
        let random = &mut SeededRandom::new(1);
        let usual = Morale::usual(50, 1.0);
        let nerves = || Nerves::new(usual, 0);
        let mut battle = Battle::in_the_sector(PLATOON, Morale::usual(0, 0.0), nerves(), random);
        battle.new_day(45, nerves(), random);
        assert_eq!(battle.alive(), 45);
        let new = &battle.fighters()[PLATOON..];
        assert!(
            new.iter()
                .all(|man| man.spot.z == EDGE && man.morale.left() == usual.left())
        );
    }

    #[test]
    fn a_new_leader_takes_the_place_of_a_man_who_ran() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(PLATOON, Morale::usual(50, 1.0), nerves(), random);
        let last = Role::Finn(battle.squads() - 1);
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Leader || man.role == last;
            man.runs();
        }
        let men = battle.alive();
        battle.new_day(men, nerves(), random);
        assert_eq!(battle.alive(), men);
        assert!(!battle.leader().flees);
        assert_eq!(battle.leader().spot, Spot::new(0.0, LINE + 2.0));
    }

    #[test]
    fn nobody_is_left_once_those_who_ran_have_fallen() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.iter_mut().for_each(Fighter::runs);
        assert!(battle.anyone_left());
        for man in &mut battle.fighters {
            man.fallen = true;
        }
        assert!(!battle.anyone_left());
    }

    #[test]
    fn soviets_who_fell_before_midnight_stay_dead_in_an_attack_that_goes_on() {
        let random = &mut SeededRandom::new(1);
        let nerves = || Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(PLATOON, Morale::usual(50, 1.0), nerves(), random);
        battle.will_be_attacked(0, Attackers::new(40, 0));
        let mut now = 0;
        while battle.wave_left().0 > 30 {
            battle.step(now, random);
            now += 1;
        }
        battle.new_day(PLATOON, nerves(), random);
        assert_eq!(battle.wave_left(), (30, 0));
        for _ in 0..200 {
            battle.step(now, random);
            now += 1;
            assert!(battle.wave_left().0 <= 30);
        }
    }

    #[test]
    fn a_beaten_soviet_past_the_line_goes_home() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(40, 0, random);
        battle.step(0, random);
        let its = battle.fighters.iter_mut();
        let mut its = its.filter(|man| man.role.is_soviet());
        let past = Spot::new(0.0, BEHIND_THE_LINE + 1.0);
        for goes_home in [true, false] {
            let man = its.next().expect("40 of them attack");
            (man.spot, man.goes_home) = (past, goes_home);
        }
        battle.settle_wave(&mut Vec::new());
        let nobody = Person::default();
        assert_eq!(
            battle.departed.men,
            [(nobody, past, true), (nobody, past, false)]
        );
    }

    /// A strongpoint whose men keep down while this many attack it.
    fn attacked(men: usize, tanks: usize, random: &mut SeededRandom) -> Battle {
        let nerves = Nerves::new(Morale::usual(50, 1.0), 0);
        let mut battle = Battle::in_the_sector(PLATOON, Morale::usual(50, 1.0), nerves, random);
        // Nobody shoots, not even once they are found.
        (0..battle.squads()).for_each(|squad| battle.keep_down(squad, true));
        battle.holds_fire.fill(true);
        battle.will_be_attacked(0, Attackers::new(men, tanks));
        battle
    }

    fn soviets(battle: &Battle) -> impl Iterator<Item = &Fighter> + Clone {
        battle
            .fighters
            .iter()
            .filter(|man| man.role.is_soviet() && !man.fallen)
    }

    /// Steps until this is so, and says which step it was then.
    fn until(
        battle: &mut Battle,
        random: &mut SeededRandom,
        done: impl Fn(&Battle) -> bool,
    ) -> u64 {
        for now in 0..steps_in(300) {
            battle.step(now, random);
            if done(battle) {
                return now;
            }
        }
        panic!("it never happens");
    }

    #[test]
    fn a_few_men_cut_the_wire_while_the_others_lie_down_and_shoot() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        let mut blind = 0;
        for now in 0..steps_in(300) {
            battle.step(now, random);
            if !battle.works.gaps().is_empty() {
                break;
            }
            let cutters = |x| soviets(&battle).filter(|man| man.cuts == Some(x)).count();
            assert_eq!(CUTS_AT.map(cutters), [CUTTERS; 2]);
            assert!(soviets(&battle).all(|man| man.spot.z <= 5.0));
            let others = soviets(&battle).filter(|man| man.cuts.is_none());
            assert!(others.clone().all(|man| man.spot.z <= COVERS_FROM));
            for man in others.filter(|man| battle.lies_down(man)) {
                blind += battle
                    .shots
                    .iter()
                    .filter(|shot| shot.at == now && shot.from == man.spot)
                    .count();
            }
        }
        assert!(blind > 5, "{blind}");
        let mut gaps = battle.works.gaps().to_vec();
        gaps.sort_by(f32::total_cmp);
        assert!(gaps.iter().all(|gap| CUTS_AT.contains(gap)));
    }

    #[test]
    fn others_take_over_from_wire_cutters_who_fall() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.step(0, random);
        for man in battle.fighters.iter_mut().filter(|man| man.cuts.is_some()) {
            man.fallen = true;
        }
        until(&mut battle, random, |battle| battle.works.gaps().len() == 2);
        let cutting = soviets(&battle).filter(|man| man.cuts.is_some());
        assert!(cutting.count() <= CUTTERS);
        battle.step(steps_in(300), random);
        assert!(soviets(&battle).all(|man| man.cuts.is_none()));
    }

    #[test]
    fn nobody_cuts_wire_next_to_a_gap_or_where_there_is_none() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.works.flatten(Spot::new(-15.0, 7.0));
        battle.works.flatten(Spot::new(45.0, 7.0));
        battle.step(0, random);
        assert!(soviets(&battle).all(|man| man.cuts != Some(-25.0)));
        let right = soviets(&battle).filter(|man| man.cuts == Some(25.0));
        assert_eq!(right.count(), CUTTERS);
        let mut in_the_country = attacked(50, 0, random);
        let line = crate::terrain::Point {
            east: 3_000.0,
            north: 2_300.0,
        };
        in_the_country.works = Works::on(Site::in_the_country(Land::summa(), line, 0.0));
        in_the_country.step(0, random);
        assert!(soviets(&in_the_country).all(|man| man.cuts.is_none()));
    }

    #[test]
    fn attackers_dont_all_run_straight_ahead_and_none_lags_behind() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.step(0, random);
        let spots = |battle: &Battle| -> Vec<(usize, Spot)> {
            let all = battle.fighters.iter().enumerate();
            let its = all.filter(|(_, man)| man.role.is_soviet() && !man.fallen);
            its.map(|(index, man)| (index, man.spot)).collect()
        };
        let start = spots(&battle);
        for now in 1..=steps_in(12) {
            battle.step(now, random);
            for man in soviets(&battle) {
                assert!(man.spot.distance(man.was) <= pace(FASTEST) + 0.001);
            }
        }
        let end = spots(&battle);
        let went = end.iter().filter_map(|(index, now)| {
            let (_, was) = start.iter().find(|(it, _)| it == index)?;
            Some((now.x - was.x, now.z - was.z))
        });
        let went: Vec<(f32, f32)> = went.collect();
        assert!(went.len() > 30);
        let aside = went.iter().filter(|(x, _)| x.abs() > 0.5).count();
        assert!(aside * 2 > went.len(), "{aside} of {}", went.len());
        let mean = went.iter().map(|(_, z)| z).sum::<f32>() / went.len() as f32;
        // Some stop to shoot on the way.
        assert!(mean > 5.0 && mean <= 12.0 * 1.45, "{mean}");
    }

    #[test]
    fn whoever_goes_around_something_gets_ahead_as_fast_as_the_others() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(50, 0, random);
        battle.step(0, random);
        let mut man = *soviets(&battle).next().expect("they attack");
        man.spot = Spot::new(0.0, -200.0);
        let goal = Spot::new(0.0, 0.0);
        for now in (0..40).map(|turn| turn * BOUND) {
            man.picks_at = 0;
            let (there, faster) = battle.finds_a_way(&mut man, goal, 0.1, now);
            assert!(there.z > man.spot.z && there.x.abs() <= 7.1, "{there:?}");
            let part = (there.z - man.spot.z) / there.distance(man.spot);
            assert!((0.1..=0.1351).contains(&faster));
            assert!((faster * part - 0.1).abs() < 0.001 || faster > 0.1349);
            assert_eq!((man.heads_for, man.picks_at), (there, now + BOUND));
            // He keeps to it until it is time for another one.
            let again = battle.finds_a_way(&mut man, goal, 0.1, now + BOUND - 1);
            assert_eq!(again.0, there);
        }
        // Close to where he wants to be, he goes right there.
        man.spot = Spot::new(1.0, -7.0);
        assert_eq!(battle.finds_a_way(&mut man, goal, 0.1, 1), (goal, 0.1));
        // In front of the barbed wire nobody is led into it.
        man.spot = Spot::new(0.0, BARBED_WIRE.start() - 6.0);
        for turn in 0..20 {
            man.picks_at = 0;
            let (there, _) = battle.finds_a_way(&mut man, goal, 0.1, turn * BOUND);
            assert!(
                there == goal
                    || !battle.works.wire_is_ahead(man.spot)
                    || there.z < BARBED_WIRE.start() - IN_FRONT_OF_IT
            );
        }
    }

    #[test]
    fn whoever_stops_to_shoot_gets_down_and_whoever_goes_on_gets_up() {
        let random = &mut SeededRandom::new(2);
        let mut battle = attacked(50, 0, random);
        let mut seen = [0; 2];
        let shoots = |battle: &Battle| soviets(battle).any(|man| man.stops_to_shoot(0));
        let begins = until(&mut battle, random, shoots);
        for now in begins + 1..begins + steps_in(30) {
            battle.step(now, random);
            for man in soviets(&battle).filter(|man| !battle.lies_down(man)) {
                let goes = man.spot != man.was;
                let stance = battle.stance(man);
                assert!(!goes || stance == Stance::Up);
                // A poor soldier stays on their feet, and whoever changes place is on the move.
                let gets_down = man.tactics() != SoldierTactics::Poor && now >= man.moves_until;
                if !goes && gets_down && man.stops_to_shoot(now) {
                    assert_ne!(stance, Stance::Up);
                }
                seen[usize::from(goes)] += 1;
            }
        }
        assert!(seen.iter().all(|count| *count > 100), "{seen:?}");
    }

    #[test]
    fn squads_on_the_move_go_apart_from_each_other_and_keep_no_line() {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        let line = crate::terrain::Point {
            east: 3_000.0,
            north: 2_300.0,
        };
        battle.works = Works::on(Site::in_the_country(Land::summa(), line, 0.0));
        battle.led = None;
        battle.tasks.fill(Task::Follow);
        let posts = |squad: usize| (0..size_of(squad)).map(move |man| (squad, man));
        let all: Vec<Spot> = (0..4)
            .flat_map(posts)
            .map(|it| battle.post_of(it.0, it.1))
            .collect();
        for (index, one) in all.iter().enumerate() {
            assert!(all[..index].iter().all(|it| it.distance(*one) > 0.8));
        }
        let middle = |squad: usize| battle.post_of(squad, size_of(squad) / 2);
        for (one, other) in [(0, 1), (0, 2), (1, 3), (2, 3)] {
            assert!(middle(one).distance(middle(other)) > 9.0, "{one} {other}");
        }
        // In an attack every other man is a little further back, so that all of them see as far.
        battle.tasks.fill(Task::Attack(Spot::new(0.0, -20.0)));
        let first = battle.post_of(1, 0);
        for man in 0..size_of(1) {
            let back = battle.post_of(1, man).z - first.z;
            assert!((back - (man % 2) as f32 * 1.5).abs() < 0.001);
        }
    }

    #[test]
    fn attackers_storm_the_trench_and_fight_there_hand_to_hand() {
        let (mut finns, mut fallen) = (0, 0);
        for seed in 0..6 {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(50, 0, random);
            let in_the_trench = |battle: &Battle| {
                let near = |man: &Fighter| {
                    let enemy = battle.nearest_of(man.spot, Fighter::holds);
                    enemy.is_some_and(|it| battle.fighters[it].spot.distance(man.spot) < 1.0)
                };
                soviets(battle).any(near)
            };
            let now = until(&mut battle, random, in_the_trench);
            let (before, standing) = (battle.losses(), battle.soviet_losses());
            for later in 1..=steps_in(30) {
                battle.step(now + later, random);
            }
            finns += battle.losses() - before;
            // Everyone keeps down, so only men who are fought hand to hand can hit anyone.
            fallen += battle.soviet_losses() - standing;
        }
        assert!(finns > 30 && fallen > 30, "{finns} {fallen}");
    }

    #[test]
    fn soviets_who_wait_near_a_strongpoint_come_at_it_once_it_fires() {
        let random = &mut SeededRandom::new(1);
        let mut battle = attacked(20, 1, random);
        battle.will_meet(1_000, Attackers::new(20, 1), Spot::new(0.0, -40.0));
        for now in 1_000..1_400 {
            battle.step(now, random);
        }
        assert!(soviets(&battle).all(|man| man.spot.z < -30.0 && man.spot == man.was));
        battle.last_fire_at = 1_400;
        battle.step(1_400, random);
        assert!(soviets(&battle).all(Fighter::attacks));
        assert!(battle.tanks[0].spot.z > -40.0);
    }

    #[test]
    fn a_platoon_mends_its_wire_at_midnight_unless_it_is_attacked() {
        let random = &mut SeededRandom::new(1);
        for (is_attacked, gaps) in [(true, 1), (false, 0)] {
            let mut battle = attacked(50, 0, random);
            if is_attacked {
                battle.step(0, random);
            }
            battle.shell_lands(Spot::new(10.0, 7.0), random);
            assert_eq!(battle.works.gaps(), [10.0]);
            battle.new_day(40, Nerves::new(Morale::usual(50, 1.0), 0), random);
            assert_eq!(battle.works.gaps().len(), gaps);
        }
    }

    fn quiet_platoon(random: &mut SeededRandom) -> Battle {
        let nerves = Nerves::new(Morale::usual(50, 1.0), 0);
        Battle::in_the_sector(PLATOON, Morale::usual(50, 1.0), nerves, random)
    }

    #[test]
    fn men_fill_their_pockets_only_with_what_their_company_has() {
        let battle = &mut quiet_platoon(&mut SeededRandom::new(1));
        let all = |battle: &Battle| battle.fighters.iter().map(|it| it.kit.spare()).sum::<u32>();
        let full = all(battle);
        battle.fill_their_pockets();
        assert_eq!(battle.takes_stock(), Rations::default());
        battle.has_only(Odds {
            ours: 0.0,
            theirs: 0.5,
        });
        assert_eq!((all(battle), battle.soviets_bring), (0, 0.5));
        battle.rations = Rations {
            ours: 500,
            theirs: 0,
        };
        battle.fill_their_pockets();
        let brought = battle.takes_stock();
        assert_eq!(
            (brought.ours + battle.rations.ours, brought.theirs),
            (500, 0)
        );
        assert_eq!(all(battle), brought.ours);
        assert!(brought.ours > 400);
        assert_eq!(battle.takes_stock(), Rations::default());
        battle.rations = Rations::PLENTY;
        battle.fill_their_pockets();
        assert_eq!(all(battle), full);
    }

    #[test]
    fn nobody_fires_without_rounds() {
        let random = &mut SeededRandom::new(1);
        for (ours, theirs) in [(false, true), (true, false)] {
            let mut battle = attacked(50, 0, random);
            for squad in 0..battle.squads() {
                battle.keep_down(squad, false);
            }
            battle.holds_fire.fill(false);
            let part = |has: bool| if has { 1.0 } else { 0.0 };
            let rounds = |has: bool| if has { u32::MAX } else { 0 };
            battle.has_only(Odds {
                ours: part(ours),
                theirs: part(theirs),
            });
            battle.rations = Rations {
                ours: rounds(ours),
                theirs: rounds(theirs),
            };
            let mut fired = [0; 2];
            for now in 0..steps_in(120) {
                battle.step(now, random);
                for shot in battle.shots.iter().filter(|shot| shot.at == now) {
                    // Hand to hand and with grenades they fight on.
                    let is_close = shot.from.distance(shot.to) < 3.0;
                    if is_close || shot.weapon == Weapon::Grenade {
                        continue;
                    }
                    let near = |man: &&Fighter| man.spot == shot.from;
                    let from = battle.fighters.iter().find(near);
                    let is_soviet =
                        from.map_or(shot.from.z < LINE - 1.0, |man| man.role.is_soviet());
                    fired[usize::from(is_soviet)] += 1;
                }
            }
            assert_eq!(fired.map(|it| it > 0), [ours, theirs], "{fired:?}");
        }
    }

    #[test]
    fn others_bring_whoever_has_emptied_his_pockets_all_he_had() {
        let battle = &mut quiet_platoon(&mut SeededRandom::new(1));
        battle.has_only(Odds {
            ours: 0.0,
            theirs: 1.0,
        });
        let had = battle.fighters[1].kit.had();
        battle.rations.ours = had - 1;
        assert!(!battle.has_a_round(1, 0) && !battle.has_a_burst(1));
        battle.rations.ours = had;
        assert!(battle.has_a_round(1, 0) && battle.has_a_round(1, 0));
        assert_eq!((battle.rations.ours, battle.takes_stock().ours), (0, had));
        let spare = battle.fighters[1].kit.spare();
        assert!(battle.has_a_burst(1));
        assert_eq!(battle.fighters[1].kit.spare(), spare - BURST as u32);
    }

    #[test]
    fn new_men_fill_up_the_weakest_squads() {
        let random = &mut SeededRandom::new(1);
        let mut battle = quiet_platoon(random);
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Finn(2);
        }
        let (men, squad) = (battle.alive(), battle.strength(2));
        assert_eq!(squad, 0);
        battle.new_men_arrive(5, random);
        assert_eq!((battle.alive(), battle.strength(2)), (men + 5, 5));
    }

    /// Attackers who stand on open ground in front of the platoon, which keeps down.
    fn attackers_in_the_open(seed: u64, away: f32) -> Battle {
        let random = &mut SeededRandom::new(seed);
        let mut battle = attacked(20, 0, random);
        battle.step(0, random);
        let line = crate::Point {
            east: 2_000.0,
            north: 2_000.0,
        };
        battle.works = Works::on(Site::in_the_country(Land::summa(), line, 0.0));
        for man in &mut battle.fighters {
            if man.role.is_soviet() {
                man.spot.z = LINE - away;
            }
            man.was = man.spot;
        }
        battle
    }

    proptest::proptest! {
        #[test]
        fn attackers_only_shoot_blindly_in_the_open_where_there_has_just_been_fire(
            seed in 0..64_u64,
            away in 50.0..70.0_f32,
            ago in 0..2 * STAYS_ENGAGED,
        ) {
            let mut battle = attackers_in_the_open(seed, away);
            let now = steps_in(3_600);
            // It is broad daylight.
            battle.dark = None;
            battle.leader_down = true;
            for man in battle.fighters.iter_mut().filter(|man| !man.role.is_soviet()) {
                man.flashes_until = now - ago;
            }
            battle.everyone_shoots(now, &mut SeededRandom::new(seed));
            let shoots = soviets(&battle).any(|man| man.flashes_until > now);
            proptest::prop_assert_eq!(shoots, ago < STAYS_ENGAGED);
        }

        #[test]
        fn attackers_shoot_at_nobody_whose_place_the_woods_or_a_hill_hide(
            seed in 0..64_u64,
            away in 30.0..90.0_f32,
            (east, north) in (1_000.0..6_000.0_f32, 1_000.0..5_000.0_f32),
        ) {
            let mut battle = attackers_in_the_open(seed, away);
            battle.works = Works::on(Site::in_the_country(Land::summa(), crate::Point { east, north }, 0.0));
            battle.dark = None;
            let now = steps_in(3_600);
            for man in &mut battle.fighters {
                man.flashes_until = if man.role.is_soviet() { 0 } else { now - 1 };
            }
            let before = battle.clone();
            battle.everyone_shoots(now, &mut SeededRandom::new(seed));
            let sees_a_place = |soviet: &Fighter| {
                let mut finns = before.fighters.iter().filter(|man| man.holds());
                finns.any(|man| {
                    let on_his_feet = Shown { tall: ON_HIS_FEET, ..before.shows(man) };
                    before.sees(before.eyes_of(soviet), on_his_feet) || before.sees(before.eyes_of(soviet), before.shows(man))
                })
            };
            let fired = soviets(&battle).filter(|man| man.flashes_until > now);
            for man in fired.copied().collect::<Vec<_>>() {
                proptest::prop_assert!(sees_a_place(&man), "{:?}", man.spot);
            }
        }

        #[test]
        fn a_squad_that_attacks_goes_closer_as_long_as_most_of_it_sees_nobody(
            seed in 0..64_u64,
            away in 20.0..90.0_f32,
            (east, north) in (1_000.0..6_000.0_f32, 1_000.0..5_000.0_f32),
        ) {
            let mut battle = attackers_in_the_open(seed, away);
            battle.works = Works::on(Site::in_the_country(Land::summa(), crate::Point { east, north }, 0.0));
            battle.dark = None;
            let enemy = LINE - away;
            for squad in 0..battle.squads() {
                battle.attack(squad, battle.post_of(squad, 0));
            }
            let before = battle.clone();
            battle.squads_close_in(enemy);
            for squad in 0..battle.squads() {
                let goal = |battle: &Battle| battle.tasks[squad].place().expect("it attacks").z;
                let men = before.fighters.iter().filter(|man| man.role == Role::Finn(squad) && man.can_fight());
                let (see, blind): (Vec<&Fighter>, Vec<&Fighter>) = men.partition(|man| before.sees_an_enemy(man));
                let goes = goal(&battle) < goal(&before);
                proptest::prop_assert!(goal(&battle) <= goal(&before));
                proptest::prop_assert!(!goes || goal(&battle) >= enemy + CLOSES_IN_TO);
                let has_room = goal(&before) > enemy + CLOSES_IN_TO + 10.0;
                proptest::prop_assert!(goes || !has_room || see.len() >= blind.len());
                proptest::prop_assert!(!goes || see.len() < blind.len());
            }
        }

        /// He goes there until his time is over. Then he gets down to shoot, as low as his side has
        /// learned, while those whose turn it is go on upright.
        #[test]
        fn squads_that_keep_down_hold_their_fire_until_someone_is_close_enough_to_find_them(
            seed in 0..64_u64,
            down in proptest::collection::vec(proptest::prelude::any::<bool>(), SQUADS),
            is_found: bool,
        ) {
            // The men of a squad are up to a few metres before or behind the line.
            let away = if is_found { FINDS_HIDDEN_WITHIN - 10.0 } else { FINDS_HIDDEN_WITHIN + 10.0 };
            let mut battle = attackers_in_the_open(seed, away);
            battle.dark = None;
            battle.leader_down = true;
            battle.holds_fire.fill(false);
            battle.down = down.clone();
            for (index, man) in battle.fighters.iter_mut().enumerate() {
                (man.ready_at, man.flashes_until) = (0, 0);
                if man.role.is_soviet() {
                    // They are spread out before all of the squads.
                    man.spot.x = -45.0 + 5.0 * (index % 19) as f32;
                    man.was = man.spot;
                }
            }
            let now = steps_in(3_600);
            battle.everyone_shoots(now, &mut SeededRandom::new(seed));
            for (squad, down) in down.into_iter().enumerate() {
                let mut men = men_of(&battle, Role::Finn(squad)).into_iter();
                let shoots = men.any(|man| man.flashes_until > now);
                proptest::prop_assert_eq!(shoots, !down || is_found, "{} {}", squad, down);
            }
        }

        #[test]
        fn telling_a_squad_that_isnt_there_to_keep_down_changes_nothing(
            seed in 0..64_u64, beyond in 0..1_000_usize, before: bool, down: bool,
        ) {
            let mut battle = Battle::new(&mut SeededRandom::new(seed));
            battle.down.fill(before);
            let same = battle.clone();
            battle.keep_down(battle.squads() + beyond, down);
            proptest::prop_assert_eq!(battle, same);
        }

        #[test]
        fn an_attacker_who_changes_his_place_goes_to_the_side_he_chose(
            seed in 0..64_u64,
            away in 50.0..70.0_f32,
            now in 1_000..2_000_u64,
            (metres, left) in (1.0..5.0_f32, proptest::prelude::any::<bool>()),
            (steps_left, rushes) in (0..2_u64, proptest::prelude::any::<bool>()),
        ) {
            let mut battle = attackers_in_the_open(seed, away);
            battle.wave.drill.rushes = rushes;
            let aside = if left { -metres } else { metres };
            for man in &mut battle.fighters {
                (man.aside, man.moves_until) = (aside, now + steps_left);
            }
            let before = battle.fighters.clone();
            battle.move_everyone(now);
            let men = battle.fighters.iter().zip(&before);
            for (man, before) in men.filter(|(man, _)| man.role.is_soviet()) {
                if !before.stops_to_shoot(now) {
                    proptest::prop_assert!(man.spot.z > before.spot.z);
                    proptest::prop_assert_eq!(man.stops, Stance::Up);
                } else if steps_left > 0 {
                    proptest::prop_assert!((man.spot.x - before.spot.x) * aside > 0.0);
                    proptest::prop_assert_eq!(man.spot.z, before.spot.z);
                    proptest::prop_assert_eq!(man.stops, Stance::Up);
                } else {
                    let is_poor = before.tactics() == SoldierTactics::Poor;
                    proptest::prop_assert_eq!(man.spot, before.spot);
                    proptest::prop_assert_eq!(man.stops == Stance::Up, is_poor);
                    proptest::prop_assert_eq!(man.stops == Stance::Lies, rushes && !is_poor);
                }
            }
        }

        /// Whoever of the Soviets is left goes on from where he is once a platoon is left alone, and is in
        /// its battle no more.
        #[test]
        fn a_platoon_that_is_left_alone_has_no_soviets_and_loses_none_of_them(
            (seed, men, tanks) in (0..64_u64, 1..40_usize, 0..4_usize),
            fallen in proptest::collection::vec(proptest::bool::weighted(0.3), 44),
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(men, tanks, random);
            battle.step(0, random);
            let its = battle.fighters.iter_mut().filter(|man| man.role.is_soviet());
            for (man, fallen) in its.zip(&fallen) {
                man.fallen = *fallen;
            }
            for (tank, fallen) in battle.tanks.iter_mut().zip(&fallen[40..]) {
                if *fallen {
                    tank.state = TankState::Destroyed;
                }
            }
            let men: Vec<Spot> = soviets(&battle).filter(|man| !man.fallen).map(|man| man.spot).collect();
            let tanks: Vec<Spot> = battle.tanks_left().map(|tank| tank.spot).collect();
            battle.is_left_alone();
            proptest::prop_assert!(soviets(&battle).all(|man| man.fallen));
            proptest::prop_assert_eq!(battle.tanks_left().count(), 0);
            let spots = |all: &[(Person, Spot, bool)]| all.iter().map(|it| it.1).collect::<Vec<_>>();
            proptest::prop_assert_eq!(spots(&battle.departed.men), men);
            proptest::prop_assert_eq!(spots(&battle.departed.tanks), tanks);
        }

        /// Those who go on or never got here are as many as before, however many fell in earlier attacks.
        #[test]
        fn whoever_leaves_a_platoon_alone_is_still_as_strong(
            seed in 0..64_u64,
            attacks in proptest::collection::vec(
                ((1..40_usize, 0..4_usize), 0..40_usize, 0..4_usize, proptest::prelude::any::<bool>()), 1..4,
            ),
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(1, 0, random);
            for (now, ((men, tanks), fall, burn, gets_here)) in (0..).zip(attacks) {
                battle.will_be_attacked(now, Attackers::new(men, tanks));
                if gets_here {
                    battle.step(now, random);
                    let its = battle.fighters.iter_mut();
                    let its = its.filter(|man| man.role.is_soviet() && !man.fallen);
                    its.take(fall).for_each(|man| man.fallen = true);
                    let its = battle.tanks.iter_mut().filter(|tank| tank.runs());
                    its.take(burn).for_each(Tank::is_stopped);
                }
                let left = battle.wave_left();
                battle.is_left_alone();
                proptest::prop_assert_eq!(battle.wave_left(), left);
                proptest::prop_assert!(!battle.is_attacked());
            }
        }

        /// Soviets leave the battle behind the line or back in their woods, and nobody else does. They all
        /// turn back once too many have fallen or nobody on foot is left, and the attack is beaten once
        /// their tanks are gone too. Outside the sector a new wave comes then, until the last one has come.
        #[test]
        fn an_attack_goes_on_until_it_is_beaten_and_everyone_who_leaves_goes_on_elsewhere(
            (seed, sent) in (0..64_u64, 1..WAVES + 1),
            (men, tanks) in (1..30_usize, 0..3_usize),
            all in proptest::collection::vec(
                (proptest::prop_oneof![
                    -EDGE - 5.0..-EDGE + 5.0,
                    -EDGE..BEHIND_THE_LINE,
                    BEHIND_THE_LINE - 5.0..BEHIND_THE_LINE + 10.0,
                ], 0.0..1.0_f32, proptest::prelude::any::<bool>()),
                100,
            ),
            falls in proptest::prop_oneof![0.0..1.0_f32, proptest::prelude::Just(1.0)],
            tanks_are_gone in proptest::prelude::any::<bool>(),
            in_the_sector in proptest::prelude::any::<bool>(),
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(men, tanks, random);
            battle.step(0, random);
            (battle.in_the_sector, battle.waves_sent) = (in_the_sector, sent);
            for (number, (man, (z, luck, goes_home))) in battle.fighters.iter_mut().zip(&all).enumerate() {
                man.person = Person::of(number as u64);
                man.spot.z = *z;
                if man.role.is_soviet() {
                    man.role = Role::Soviet(sent - 1);
                    (man.fallen, man.goes_home) = (*luck < falls, *goes_home);
                }
            }
            if tanks_are_gone {
                battle.tanks.iter_mut().for_each(Tank::leaves);
            }
            let before = battle.clone();
            let mut events = Vec::new();
            battle.settle_wave(&mut events);

            let its = before.fighters.iter().filter(|man| man.role.is_soviet());
            let fallen = its.clone().filter(|man| man.fallen).count();
            let is_broken = fallen * MEN_IN_A_WAVE >= men * WAVE_BREAKS_AT;
            let is_past = |man: &Fighter| man.spot.z > BEHIND_THE_LINE;
            let leaves = |man: &&Fighter| {
                let is_home = (man.goes_home || is_broken) && man.spot.z <= -EDGE;
                man.role.is_soviet() && !man.fallen && (is_past(man) || is_home)
            };
            let who = |man: &Fighter| (man.person, man.spot);
            let stay = before.fighters.iter().filter(|man| !leaves(man)).map(who);
            proptest::prop_assert!(battle.fighters.iter().map(who).eq(stay));
            let left = before.fighters.iter().filter(leaves);
            let left: Vec<_> = left
                .filter(|_| in_the_sector)
                .map(|man| (man.person, man.spot, man.goes_home || is_broken))
                .collect();
            proptest::prop_assert_eq!(&battle.departed.men, &left);
            let past = its.filter(|man| !man.fallen && is_past(man)).count();
            proptest::prop_assert_eq!(battle.past_the_line, past);

            let nobody_is_left = soviets(&battle).count() == 0;
            let turns_back = is_broken || nobody_is_left;
            proptest::prop_assert!(!turns_back || soviets(&battle).all(|man| man.goes_home));
            let running = battle.tanks.iter().filter(|tank| tank.runs());
            proptest::prop_assert!(running.clone().all(|tank| tank.returns() == turns_back));
            let is_beaten = nobody_is_left && running.count() == 0;
            proptest::prop_assert_eq!(battle.wave_fighting, !is_beaten);
            proptest::prop_assert_eq!(events.contains(&Event::AttackBeaten), is_beaten);
            let is_next = is_beaten && !in_the_sector && sent < WAVES;
            let next = if is_next { (MEN_IN_A_WAVE, TANKS[sent]) } else { (men, tanks) };
            proptest::prop_assert_eq!((battle.wave.men, battle.wave.tanks), next);
        }

        /// A man goes straight to where he wants to be, no further, and a wound in his leg slows him down.
        #[test]
        fn a_man_goes_straight_to_his_goal_and_more_slowly_with_a_wounded_leg(
            (x, z) in (-50.0..50.0_f32, -50.0..50.0_f32),
            pace in 0.01..5.0_f32,
        ) {
            let (start, goal) = (Spot::new(10.0, 10.0), Spot::new(x, z));
            let goes = |leg: bool| {
                let mut man = Fighter::new(Role::Finn(0), start, 0);
                man.wounds.leg = leg;
                man.move_towards(goal, pace);
                let metres = man.spot.distance(start);
                let left = man.spot.distance(goal);
                assert!((metres + left - start.distance(goal)).abs() < 1e-3);
                assert!(left < 1e-3 || man.heading == start.heading_to(goal));
                (metres, left)
            };
            let ((metres, left), (wounded, _)) = (goes(false), goes(true));
            proptest::prop_assert!((metres - pace.min(start.distance(goal))).abs() < 1e-3);
            proptest::prop_assert!(wounded < metres || left < 1e-3 && wounded <= metres + 1e-3);
        }

        /// A man who joins the platoon is one more, and is where he comes from.
        #[test]
        fn a_man_joins_the_platoon_as_one_more(
            (seed, squad) in (0..64_u64, 0..3_usize),
            (x, z) in (-40.0..40.0_f32, 0.0..60.0_f32),
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = quiet_platoon(random);
            let before: Vec<Spot> = battle.fighters.iter().map(|man| man.spot).collect();
            battle.man_joins(Role::Finn(squad), Spot::new(x, z), Morale::usual(50, 1.0), random);
            let (new, others) = battle.fighters.split_last().expect("he is there");
            proptest::prop_assert!(others.iter().map(|man| man.spot).eq(before));
            proptest::prop_assert_eq!((new.role, new.spot), (Role::Finn(squad), Spot::new(x, z)));
        }

        /// Whoever attacks and is further on already has come closer by just as much, men and tanks alike,
        /// and only those who are left still come.
        #[test]
        fn an_attack_that_has_gone_on_is_closer_and_only_those_who_are_left_come(
            (seed, closer) in (0..64_u64, 1.0..60.0_f32),
            (men, tanks) in (1..40_usize, 0..4_usize),
            (men_lost, tanks_lost) in (0..40_usize, 0..4_usize),
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = attacked(men, tanks, random);
            battle.step(0, random);
            let (left, tanks_left) = (men - men_lost.min(men), tanks - tanks_lost.min(tanks));
            let before = battle.clone();
            battle.has_gone_on((left, tanks_left), closer);
            let spots = |battle: &Battle| -> Vec<Spot> {
                let tanks = battle.tanks.iter().map(|tank| tank.spot);
                soviets(battle).map(|man| man.spot).chain(tanks).collect()
            };
            let (now, all) = (spots(&battle), spots(&before));
            proptest::prop_assert_eq!(now.len(), left + tanks_left);
            proptest::prop_assert_eq!(battle.tanks.len(), tanks_left);
            let stay = all[..left].iter().chain(&all[men..]);
            for (now, before) in now.iter().zip(stay) {
                proptest::prop_assert_eq!(*now, Spot::new(before.x, before.z + closer));
            }
            let was = soviets(&battle).map(|man| man.was);
            proptest::prop_assert!(was.chain(battle.tanks.iter().map(|it| it.was)).eq(now));
            let finns = |battle: &Battle| -> Vec<Spot> {
                let all = battle.fighters.iter().filter(|man| !man.role.is_soviet());
                all.map(|man| man.spot).collect()
            };
            proptest::prop_assert_eq!(finns(&battle), finns(&before));
        }

        /// Whoever the player is goes where they walk, more slowly if they crouch, and goes through the
        /// country no faster than the platoon marches.
        #[test]
        fn the_player_goes_the_way_they_walk(
            seed in 0..64_u64,
            who in 0..20_usize,
            way in 0.0..std::f32::consts::TAU,
            march in proptest::option::of(0.5..1.5_f32),
        ) {
            let mut battle = quiet_platoon(&mut SeededRandom::new(seed));
            battle.on_the_way = march.map(pace);
            let walks = Spot::new(way.sin(), way.cos());
            // The first after the Platoon Leader are the sergeant and the runners.
            let who = if who == 0 { 0 } else { who + RUNNERS + 1 };
            if who == 0 {
                battle.walk(walks);
            } else {
                battle.fighters[who].by_hand = true;
                battle.walk_by_hand = walks;
            }
            let goes = |crouches: bool| {
                let mut battle = battle.clone();
                battle.crouches = crouches;
                battle.move_everyone(0);
                let (now, was) = (battle.fighters[who].spot, battle.fighters[who].was);
                Spot::new(now.x - was.x, now.z - was.z)
            };
            let (upright, crouching) = (goes(false), goes(true));
            let far = |it: Spot| it.distance(Spot::new(0.0, 0.0));
            let along = |it: Spot| it.x * way.sin() + it.z * way.cos();
            for it in [upright, crouching] {
                proptest::prop_assert!((along(it) - far(it)).abs() < 1e-3);
            }
            proptest::prop_assert!(0.0 < far(crouching) && far(crouching) < 0.9 * far(upright));
            if let Some(march) = march {
                proptest::prop_assert!((far(upright) - pace(march)).abs() < 1e-3);
            }
        }

        /// The squad of a player who marches without the platoon can catch up with them, but doesn't leave
        /// them behind. Every other squad goes as it would without that march.
        #[test]
        fn a_squad_keeps_up_with_the_player_who_leads_it_on_a_march(
            (seed, led) in (0..64_u64, 0..3_usize),
            strayed in proptest::collection::vec((20.0..40.0_f32, 20.0..40.0_f32), 60),
            march in 0.5..1.5_f32,
            breath in 0.1..0.9_f32,
        ) {
            let mut stays = quiet_platoon(&mut SeededRandom::new(seed));
            stays.led = Some(led);
            for (man, (x, z)) in stays.fighters[1..].iter_mut().zip(&strayed) {
                man.spot = Spot::new(man.spot.x + x, man.spot.z + z);
                man.breath = breath;
            }
            let mut marches = stays.clone();
            marches.marches_by_hand = Some(pace(march));
            for battle in [&mut stays, &mut marches] {
                battle.move_everyone(0);
            }
            for (man, other) in marches.fighters.iter().zip(&stays.fighters) {
                let metres = man.spot.distance(man.was);
                if man.role != Role::Finn(led) {
                    proptest::prop_assert_eq!((man.spot, man.breath), (other.spot, other.breath));
                } else if !man.assists {
                    proptest::prop_assert!(metres > pace(march) && metres < 2.0 * pace(march), "{metres}");
                }
            }
        }

        /// In an attack under fire every man either goes or covers the others from one knee, and they
        /// change over. They go faster than on the march.
        #[test]
        fn men_who_attack_take_turns_to_go_and_to_cover(
            (seed, bound) in (0..64_u64, 0..50_u64),
            (x, away) in (-20.0..20.0_f32, 45.0..60.0_f32),
        ) {
            let mut battle = attackers_in_the_open(seed, 70.0);
            battle.dark = None;
            battle.tasks.fill(Task::Attack(Spot::new(x, LINE - away)));
            for man in &mut battle.fighters {
                man.drill.takes_turns = true;
            }
            let who_goes = |now: u64| -> Vec<(usize, bool)> {
                let mut battle = battle.clone();
                battle.move_everyone(now);
                let men = battle.fighters.iter().filter_map(|man| match man.role {
                    Role::Finn(squad) => Some((squad, man)),
                    _ => None,
                });
                men.map(|(squad, man)| {
                    let goes = man.spot != man.was;
                    assert_eq!(man.stops, if goes { Stance::Up } else { Stance::Kneels });
                    assert!(!goes || man.spot.distance(man.was) > MARCH);
                    (squad, goes)
                })
                .collect()
            };
            let (now, next) = (who_goes(bound * BOUND), who_goes((bound + 1) * BOUND));
            for squad in 0..battle.tasks.len() {
                let of_the_squad = |all: &[(usize, bool)]| -> Vec<bool> {
                    all.iter().filter(|(its, _)| *its == squad).map(|(_, goes)| *goes).collect()
                };
                let (now, next) = (of_the_squad(&now), of_the_squad(&next));
                if battle.sees_enemies(squad) {
                    proptest::prop_assert!(now.contains(&true) && next.contains(&true));
                    proptest::prop_assert!(now.iter().zip(&next).all(|(now, next)| now != next));
                }
            }
            // Without an enemy they all go on.
            battle.fighters.retain(|man| !man.role.is_soviet());
            let mut men = battle.fighters.clone();
            battle.move_everyone(bound * BOUND);
            men.retain(|man| matches!(man.role, Role::Finn(_)));
            let went = battle.fighters.iter().filter(|man| matches!(man.role, Role::Finn(_)));
            proptest::prop_assert!(went.zip(&men).all(|(man, was)| man.spot != was.spot));
        }

        /// Everyone goes for his own place in the platoon, except for whoever runs or is led away to the
        /// rear and whoever takes a Report there. The fallen stay where they are, and nobody else takes
        /// their places.
        #[test]
        fn everyone_goes_to_his_own_place_or_to_the_rear(
            seed in 0..64_u64,
            does in proptest::collection::vec(0..9_u8, 60),
            strayed in proptest::collection::vec((-20.0..20.0_f32, -20.0..20.0_f32), 60),
            march in proptest::option::of(0.5..1.5_f32),
            breath in 0.0..1.0_f32,
        ) {
            const FALLS: u8 = 0;
            const FLED: u8 = 1;
            const MURDERED: u8 = 2;
            const REPORTS: u8 = 3;
            const IS_THE_PLAYER: u8 = 4;
            let mut battle = quiet_platoon(&mut SeededRandom::new(seed));
            battle.on_the_way = march.map(pace);
            for ((man, does), (x, z)) in battle.fighters[1..].iter_mut().zip(&does).zip(&strayed) {
                man.spot = Spot::new(man.spot.x + x, man.spot.z + z);
                man.breath = breath;
                man.fallen = *does == FALLS;
                man.flees = *does == FLED;
                man.has_murdered = *does == MURDERED;
                man.by_hand = *does == IS_THE_PLAYER && matches!(man.role, Role::Finn(_));
                man.aside = x / 10.0;
                man.errand = (*does == REPORTS).then_some(Errand {
                    report: 0,
                    killed: false,
                    back_at: u64::MAX,
                    gone: false,
                });
            }
            let mut before = battle.clone();
            battle.move_everyone(0);
            // The others follow the Platoon Leader from where they are now.
            before.fighters[0].spot = battle.fighters[0].spot;
            let mut men_seen = vec![0; before.tasks.len()];
            let mut runners = 0;
            let everyone = battle.fighters.iter().zip(&before.fighters).skip(1).zip(&does);
            for ((man, was), does) in everyone {
                let place = match was.role {
                    Role::Finn(squad) => {
                        men_seen[squad] += 1;
                        let post = before.post_of(squad, men_seen[squad] - 1);
                        Spot::new(post.x + was.aside, post.z)
                    }
                    role => {
                        let place = before.beside_the_leader(role, runners);
                        runners += usize::from(role == Role::PlatoonRunner && !was.fallen);
                        place
                    }
                };
                proptest::prop_assert_eq!(man.was, was.spot);
                let metres = man.spot.distance(was.spot);
                if *does == FALLS {
                    proptest::prop_assert_eq!(man.spot, was.spot);
                    continue;
                }
                proptest::prop_assert!(metres <= pace(FASTEST));
                // Nobody attacks, so nobody kneels to shoot.
                proptest::prop_assert_eq!(man.stops, Stance::Up);
                let runs = metres > TIRES_FROM + 1e-3 && march.is_none();
                proptest::prop_assert!(!runs || man.breath <= was.breath);
                // Whoever gets there may have run less far than he could.
                let gets_there = metres > 0.0 && (was.assists || man.spot == place);
                let walks = march.is_some() || metres < TIRES_FROM - 1e-3 && !gets_there;
                proptest::prop_assert!(!walks || man.breath > was.breath);
                match *does {
                    FLED | MURDERED | REPORTS => {
                        proptest::prop_assert_eq!(man.spot.x, was.spot.x);
                        proptest::prop_assert!(man.spot.z > was.spot.z);
                    }
                    // The player doesn't walk.
                    _ if was.by_hand => proptest::prop_assert_eq!(man.spot, was.spot),
                    // He helps a machine gunner, and keeps beside him.
                    _ if was.assists => {}
                    _ => {
                        let left = place.distance(was.spot) - place.distance(man.spot);
                        proptest::prop_assert!((left - metres).abs() < 1e-3, "{left} {metres}");
                        proptest::prop_assert!(metres > 0.0 || man.spot == place);
                    }
                }
                // Whoever follows can catch up, but doesn't leave the others behind.
                if let (Some(march), Role::Finn(_)) = (march, man.role)
                    && !was.by_hand
                    && !was.assists
                    && *does > FLED
                    && place.distance(was.spot) > 1.0
                {
                    proptest::prop_assert!(metres > pace(march) && metres < 2.0 * pace(march));
                }
            }
        }
    }
}
