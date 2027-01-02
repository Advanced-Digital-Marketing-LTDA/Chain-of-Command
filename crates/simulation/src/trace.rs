//! What has happened in the War and what caused it, so that anything can be followed back to where it
//! began and forward to everything it led to.
//!
//! The trace only watches. Nothing in the War may depend on it.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use serde::{Deserialize, Serialize};

use crate::convoys::Transport;
use crate::railways::Cut;
use crate::war::steps_in;
use crate::{
    AirMission, Answer, Change, Claim, Command, Effort, Ending, Goal, Good, Harm, Ice, JobKind,
    Line, Place, Priority, Punishment, RadioHelp, Reason, Refusal, Response, Side, SquadTask, Task,
    Victory, Water, Word,
};

/// The trace is asked about someone thousands of times in every minute of War. Its keys are small numbers
/// that nobody outside can choose, so a quick way to mix them is enough.
type Map<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;

#[derive(Clone, Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64(u64::from(*byte));
        }
    }

    fn write_u64(&mut self, number: u64) {
        const MIXES: u64 = 0x9e37_79b9_7f4a_7c15;
        self.0 = (self.0.rotate_left(23) ^ number).wrapping_mul(MIXES);
    }

    fn write_usize(&mut self, number: usize) {
        self.write_u64(number as u64);
    }

    fn write_isize(&mut self, number: isize) {
        self.write_u64(number as u64);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}

/// The number of something that has happened, counted from the start of the War.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EventId(u32);

impl EventId {
    pub fn number(self) -> usize {
        self.0 as usize
    }
}

/// Whom something has happened to, or who has done it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Who {
    /// A general above the division, from the closest to the highest.
    Above(usize),
    /// The Branch General and their Staff.
    General,
    /// The commander of a regiment, a battalion or the covering group, by the officer's number.
    Superior(usize),
    /// A company, by its number.
    Company(usize),
    /// A platoon, by its company and its number there.
    Platoon(usize, usize),
    /// A squad of the platoon that is fought man by man.
    Squad(usize, usize, usize),
    /// A Finnish tank company that the Branch General was lent, by its number.
    Tanks(usize),
    /// The commander of the Soviets in the sector.
    SovietCommander,
    /// A group of Soviets, by its number.
    Soviets(usize),
}

/// How many there are of someone, and how they feel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub men: usize,
    pub tanks: usize,
    /// From 0 to 100.
    pub morale: f32,
}

/// What Soviets do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Waits,
    Gathers,
    Attacks,
    Holds,
    Retreats,
    Leaves,
}

/// How a fight has gone for a platoon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FightResult {
    Won,
    Overrun,
    BrokeOff,
    /// Overrun, it goes straight back in.
    StrikesBack,
}

/// Something that happens.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// The battle begins with everyone where they are.
    Begins,
    DayBegins,
    DayEnds(Ending),
    Wins(Side, Victory),

    /// A general above orders the division to do this. Then the Order arrives.
    Directs(Goal, Reason),
    IsDirected(Goal),
    /// What the general says to an Order of the Corps General, unless they just carry it out.
    AnswersTheCorps(Response),
    /// The general writes to the Corps General.
    WritesToTheCorps(Word),
    /// The Corps General takes the division away from its general.
    RemovesTheGeneral,
    /// The general of a broken division asks to be pulled out.
    AsksForRelief,
    /// A trench is ready that men have dug where they stay.
    DigsATrench(Place),
    /// The general orders a concrete bunker in a trench, and long after that it is ready.
    OrdersABunker(Place),
    BunkerIsBuilt(Place),
    /// The general orders a village to be burnt. Houses there begin to burn, or because of shells.
    OrdersToBurn(Place),
    HousesBurn(Place),
    /// The general asks a coastal fort to fire at this place.
    AsksAFort(Place),
    /// The general asks the corps for aircraft over a place, or the corps wants them there, and some are sent or not.
    AsksForAircraft(AirMission, Place),
    AircraftAreSent(AirMission, Place),
    AircraftAreRefused(AirMission, Refusal),
    /// Aircraft of this side drop their bombs, or see enemies.
    AircraftBomb(Side, Place),
    AircraftSpot(Side, Place),
    /// Aircraft of this side drop Supply, or the enemy has them drop it at a false mark.
    AircraftDropSupplies(Side, Place),
    FallForAFalseMark(Side, Place),
    /// Anti-aircraft guns shoot down an aircraft of this side.
    ShootsDownAircraft(Side),
    /// Bombs on an airfield of this side: craters in the strip, aircraft destroyed on the ground, and for how many
    /// of them fuel and bombs were lost.
    AirfieldIsBombed {
        side: Side,
        at: Place,
        craters: usize,
        aircraft: usize,
        loads: usize,
    },
    /// All craters are filled.
    AirfieldIsRepaired(Place),
    /// A Soviet battleship leaves for this place, from which it shells a coastal fort, and begins to.
    ShipSails(Place),
    ShipShells(Place),
    /// The fort fires back at a ship there, or so many of its guns are silent for some days.
    FortFiresAtAShip(Place),
    FortLosesGuns(Place, usize),
    /// So many bombs hit a ship, and so many land close to it.
    ShipIsBombed {
        at: Place,
        hits: usize,
        near: usize,
    },
    /// A ship has had enough and turns back, or sinks.
    ShipIsDrivenOff(Place),
    ShipSinks(Place),
    /// Anti-aircraft guns of so many millimetres go to this place.
    MovesGuns(u32, Place),
    /// Most of the division is at another of its lines, which is its front from now on.
    MovesTheFront(Line),

    /// A snowstorm holds up so many groups of Soviets who attack, and so many trucks of both sides.
    StormBegins {
        groups: usize,
        trucks: usize,
    },
    StormIsOver,
    /// The ice of this water bears others than the day before.
    Freezes(Water, Ice),
    Thaws(Water, Ice),
    /// So many men can't go on, because the frost has got their hands and feet.
    Frostbite(usize),

    /// Decisions of whoever commands.
    Orders(Who, Task),
    CallsShells(Place),
    SendsEngineers(Who),
    SendsRadio(Who, RadioHelp),
    SendsTheReserve(Who),
    Prioritises(usize, Priority),
    Punishes(Who, Punishment),
    /// The player leads it from now on, or a sergeant does.
    TakesOver,
    SergeantTakesOver,
    TellsSquad(SquadTask),
    /// The player tells a squad to do this.
    Commands(Command),
    /// A squad that hesitated does it after all.
    CarriesOut(Command),
    /// What the player's squad does about its Order.
    Answers(Answer),

    /// Messages on their way.
    OrderGoesByRunner(Task),
    OrderArrives(Task),
    OrderIsLost(Task),
    SquadOrderArrives(SquadTask),
    SquadOrderIsLost(SquadTask),
    /// An officer on the way passes on an Order to this company, or a Report from it, and changes it.
    ChangesTheOrder(Who, Change),
    ChangesTheReport(Who, Change),
    Refuses(Task),
    /// Those who lead it now do what it had refused to do.
    Obeys(Task),
    Writes {
        claim: Claim,
        losses: usize,
        is_lie: bool,
        is_mistaken: bool,
    },
    ReportArrives(Who, Claim),
    ReportIsLost(Claim),
    CatchesALie(Who),

    /// What becomes of men, tanks and Morale: how it was before, and what was added or lost.
    Fares {
        from: Shape,
        men: i32,
        tanks: i32,
        morale: f32,
    },
    /// Whether Soviet guns prepared the attack.
    IsAttacked {
        by: usize,
        barrage: bool,
    },
    Attacks(usize),
    FightEnds(FightResult),
    /// So many run by themselves, or everyone does.
    MenRun(usize),
    Runs,
    Surrenders(usize),
    Withdraws {
        is_ordered: bool,
    },
    Disobeys,
    LeaderFalls,
    /// The player's Squad Leader sends them off on their own, and they do it or don't.
    SendsOnAJob(JobKind),
    DoesAJob(JobKind),
    DodgesAJob(JobKind),
    /// The Squad Leader calls out how far away he thinks the enemy is, in metres.
    TellsToFireAt(i32),
    /// The player leaves their squad, or runs from the enemy.
    Wanders,
    RunsFromTheEnemy,
    /// Someone is seen to hit a man of his own side, and the others take it for an accident or for murder.
    HitsAnOwnMan,
    MurdersAnOwnMan,
    SendsAPatrol(Place),
    PatrolRaids(usize),
    PatrolIsCaught(usize),
    GunsFire(Place),
    /// Its men are calm again and go back to their post.
    GoesBack,
    TankGunFires,
    TankGunIsLost,
    TanksShell(Who),
    /// So many of its tanks stay behind on a march, because something on them broke.
    TanksBreakDown(usize),
    /// Tanks fire at tanks of the other side.
    TanksFireAt(Who),
    SovietGunsFire,
    ShootsAt(usize),
    BunkerIsLost,
    /// Engineers have mended it, or built one of logs in its place.
    BunkerIsRebuilt(Place, Harm),
    /// So many men of the engineers or the railway crews.
    RepairCrewsFall(usize),

    /// What binds the levels together.
    WireIsCut,
    WireIsMended,
    RadioIsLost,
    RadioWorks,
    EngineersArrive,
    EngineersGoBack,
    ReplacementArrives,
    /// What someone's men or commander think of whoever leads them, from and to.
    Trusts(i32, i32),
    Fears(i32, i32),
    /// What their superior thinks of whoever leads them.
    Stands(i32, i32),

    /// Supply.
    DepotsAreFilled {
        shells: usize,
        men: usize,
    },
    TruckIsLoaded {
        side: Side,
        by: Transport,
        /// The guns if nobody.
        to: Option<Who>,
        men: usize,
    },
    TruckIsLost(Side, Transport),
    NoWayThrough,
    IsSupplied {
        men: usize,
    },
    GunsAreSupplied(Side),
    RunsShort(Good),
    HasEnough(Good),
    /// How well fed and warm men are, in percent, from and to.
    Comfort(u32, u32),
    TakesPoint(Side, Place),
    /// Men of the division next door have taken a point here.
    NeighboursTakePoint(Side, Place),
    DepotIsLost(Side, Place),
    /// Bombs have destroyed some of what this side had at a depot.
    DepotIsBombed(Side, Place),
    /// The railway or the road that brings the supplies of this side doesn't let any through.
    LineIsCut(Side, Place, Cut),
    LineIsOpen(Side),
    TrainIsLost(Side, Place),
    /// The Staff has the supplies of this side come somewhere else.
    SuppliesComeTo(Side, Place),
    MendsFirst(Place),

    /// A company goes no further, because it was thrown back on its way.
    StopsOnTheWay,

    /// Soviets.
    Plans,
    Arrives,
    /// Whoever is left of a group that went back is sent to the front again later.
    WaitsBehind,
    /// One group goes on as part of another.
    Joins(usize),
    /// Its tanks go on without their infantry.
    TanksGoOnFrom(usize),
    /// It goes over to the Sector with this number.
    GoesOver(usize),
    /// It comes from the Sector with this number, where this event was the last of it.
    ComesOver {
        from: usize,
        because: EventId,
    },
    /// Their Army General has told the commander what to do.
    IsToldTo(Effort),
    /// The commander has nothing left to take, and is told to go on to a place beyond the division.
    IsSentOn(Place),
    /// No way leads back to the base of so many of their men any more, or one does again.
    AreSurrounded(usize),
    AreFreeAgain(usize),
    /// So many who are surrounded fight their way back.
    BreakOut(usize),
    /// So many who waited behind the front leave for another division, or come from one.
    SendsMenAway(usize),
    GetsMen(usize),
    /// A new division of so many men comes, or men for those who have fallen.
    IsReinforced(usize),
    GetsNewMen(usize),
    /// The commander sends a group to defend a place.
    Sends(usize, Place),
    Moves(Move, Place),
}

/// One thing that has happened.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Happening {
    /// The steps in which it began and in which it last went on.
    pub at: u64,
    pub until: u64,
    pub who: Who,
    pub what: What,
    /// Everything that led to it directly, oldest first.
    pub causes: Vec<EventId>,
    /// Whether the player decided it.
    pub by_the_player: bool,
}

/// Something about the War that has its reasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Thing {
    Day,
    /// Why the battleship with this number is where it is, and what has happened to it there.
    Ship(usize),
    /// What the weather has brought last.
    Weather,
    /// Why a division is pulled out.
    Relief,
    /// What the Soviets who are surrounded have heard last about it.
    Pocket,
    /// Why a village is burnt.
    Fire,
    /// What the generals above have ordered last.
    Directive,
    /// Why someone is where they are and does what they do.
    Post(Who),
    /// The Order that someone has last received.
    Order(Who),
    Fight(Who),
    /// What has hit the platoon that is fought man by man lately.
    Blows,
    /// What lands among its men now, and which Soviets are close to it.
    UnderFire,
    Close,
    /// Who was last close enough to hit someone there.
    InReach,
    SovietShells,
    /// The player has just fallen, or taken over somewhere.
    PlayerFell,
    PlayerTookOver,
    /// The platoon has been caught lying today.
    Caught,
    /// Why its own telephone wire is cut.
    OwnWire,
    /// What has shaken someone since they last felt this well.
    Nerves(Who),
    /// What has cost a company men lately.
    Losses(usize),
    /// What has cost a company its radio men.
    RadioMen(usize),
    /// What someone has got and has missed since the last delivery.
    Goods(Who),
    /// Why someone lacks this good, by its number.
    Lacks(Who, usize),
    /// Why someone is as well fed and warm as they are.
    Comfort(Who),
    /// The fights that have used their rounds since they were last supplied.
    Rounds(Who),
    /// What someone thinks of whoever leads them.
    Regard(Who),
    /// What someone has answered, refused or written today that their superior judges them by.
    Deeds(Who),
    /// What their superior thinks of them.
    Standing(Who),
    /// Why this telephone is dead.
    Wire(usize),
    /// Why someone's radio is dead.
    RadioLost(Who),
    /// The last help sent to someone.
    Engineers(Who),
    /// Why a bunker is lost, by its number.
    Ruin(u64),
    /// What engineers have last repaired there.
    Repairs(Who),
    Radio(Who),
    Reserve(Who),
    Replacement(Who),
    NewMen(Who),
    Priority(usize),
    Patrol(usize),
    /// The last thing that someone wrote, and the last that has arrived from them.
    Wrote(Who),
    Told(Who),
    /// What is known about a place, in metres east and north.
    At(i32, i32),
    /// What Headquarters has last heard of enemies.
    Sightings,
    /// Who holds a Strategic Point, by its number.
    Point(usize),
    /// Shells of the Finnish guns, by when they begin to fall.
    Shells(u64),
    /// Why the guns need new ones.
    GunsFired,
    /// The last shells that this side's guns got.
    GunsSupplied(Who),
    /// Shells that have hit them where men fight one by one, until those losses are counted.
    Shelled(Who),
    /// What has become of a request for aircraft over a place.
    Aircraft(AirMission, Place),
    /// The bombs of a flight, by its number, the last ones that fell on this side, and those around the platoon
    /// that is fought man by man.
    Bombs(u32),
    Bombed(Side),
    BombsNear,
    /// The bombs on an airfield, by its number, until it is repaired.
    Airfield(usize),
    /// The last shells from the tanks of a group.
    TanksShell(usize),
    Depots,
    /// What cut the railway of this Staff, until its trains come again.
    Railway(Who),
    /// Why no truck gets to a company.
    CutOff(usize),
    /// What the Soviet commander goes by.
    Plan,
    /// What the generals above the Soviet commander have ordered and sent since their last plan.
    SovietDirective,
    /// Why a squad runs.
    Running(Who),
}

/// Why someone acts now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
enum Acting {
    #[default]
    ByThemselves,
    On(Vec<EventId>),
    AsThePlayer,
}

/// Everything that has happened so far.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    /// So many events are forgotten, and these came after them.
    forgotten: u32,
    events: Vec<Happening>,
    #[serde(with = "pairs")]
    reasons: Map<Thing, Vec<EventId>>,
    #[serde(with = "pairs")]
    shapes: Map<Who, Shape>,
    /// What still goes on for someone, until something comes of it.
    #[serde(with = "pairs")]
    open: Map<Who, Vec<EventId>>,
    acting: Acting,
    /// How well fed and warm everyone was when it last changed, in percent, unless they had everything.
    #[serde(with = "pairs")]
    comfort: Map<Who, u32>,
    /// The platoon that is fought man by man, and whether its squads are known.
    by_hand: (usize, usize),
    knows_the_squads: bool,
}

/// The events of a trace that has put them away.
pub(crate) struct History(Vec<Happening>);

/// Of the reasons for one thing, only this many of the newest count.
const REASONS: usize = 12;
/// A smaller change of Morale waits until there is more of it.
const WORTH_NOTING: f32 = 0.05;
/// So many things can go on for someone at the same time.
const GO_ON_AT_ONCE: usize = 4;
/// Whatever stops for longer than this doesn't go on, but happens again.
const GOES_ON_WITHIN: u64 = steps_in(10 * 60);

impl What {
    /// Whether it can go on for a while instead of happening at once.
    fn lasts(self) -> bool {
        self.goes_on(self).is_some()
    }

    /// The same thing going on, if this only adds to it. What makes up for a loss is something new.
    fn goes_on(self, next: Self) -> Option<Self> {
        match (self, next) {
            (
                Self::Fares {
                    from,
                    men,
                    tanks,
                    morale,
                },
                Self::Fares {
                    men: more_men,
                    tanks: more_tanks,
                    morale: more_morale,
                    ..
                },
            ) if men + more_men != 0 || tanks + more_tanks != 0 || morale + more_morale != 0.0 => {
                Some(Self::Fares {
                    from,
                    men: men + more_men,
                    tanks: tanks + more_tanks,
                    morale: morale + more_morale,
                })
            }
            (Self::TankGunFires, Self::TankGunFires)
            | (Self::SovietGunsFire, Self::SovietGunsFire) => Some(self),
            (Self::TanksShell(before), Self::TanksShell(now)) if before == now => Some(self),
            (Self::TanksFireAt(before), Self::TanksFireAt(now)) if before == now => Some(self),
            (Self::ShootsAt(before), Self::ShootsAt(now)) if before == now => Some(self),
            (Self::GunsFire(_), Self::GunsFire(_)) => Some(next),
            _ => None,
        }
    }
}

impl Trace {
    /// Everything that has happened and isn't forgotten, oldest first.
    pub fn all(&self) -> impl DoubleEndedIterator<Item = (EventId, &Happening)> {
        let numbered = self.events.iter().enumerate();
        numbered.map(|(number, it)| (EventId(self.forgotten + number as u32), it))
    }

    /// How much has ever happened.
    pub fn len(&self) -> usize {
        self.forgotten as usize + self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The event with this number, if there is one that isn't forgotten.
    pub fn numbered(&self, number: usize) -> Option<(EventId, &Happening)> {
        let id = EventId(u32::try_from(number).ok()?);
        Some((id, self.known(id)?))
    }

    /// This event, unless it is forgotten.
    pub fn known(&self, id: EventId) -> Option<&Happening> {
        self.events.get(id.0.checked_sub(self.forgotten)? as usize)
    }

    /// An event that is surely not forgotten.
    pub fn get(&self, id: EventId) -> &Happening {
        self.known(id).expect("it isn't forgotten")
    }

    fn get_mut(&mut self, id: EventId) -> &mut Happening {
        &mut self.events[(id.0 - self.forgotten) as usize]
    }

    /// Forgets everything that was over before this step. Whatever it led to still knows its number.
    pub(crate) fn forgets_before(&mut self, step: u64) {
        let old = self.events.iter().take_while(|it| it.until < step).count();
        self.events.drain(..old);
        self.forgotten += old as u32;
    }

    /// Forgets every event until they are given back.
    pub(crate) fn puts_away(&mut self) -> History {
        let history = History(std::mem::take(&mut self.events));
        self.forgotten += history.0.len() as u32;
        history
    }

    pub(crate) fn takes_back(&mut self, history: History) {
        self.forgotten -= history.0.len() as u32;
        self.events = history.0;
    }

    /// Everything that this led to directly, oldest first.
    pub fn effects(&self, id: EventId) -> impl Iterator<Item = EventId> {
        let later = self.all().skip_while(move |(later, _)| *later <= id);
        later
            .filter(move |(_, it)| it.causes.contains(&id))
            .map(|(id, _)| id)
    }

    /// Something happens for these reasons.
    pub(crate) fn happens(
        &mut self,
        at: u64,
        who: Who,
        what: What,
        because: impl IntoIterator<Item = EventId>,
    ) -> EventId {
        let mut causes: Vec<EventId> = because.into_iter().collect();
        causes.sort_unstable();
        causes.dedup();
        let open = self.open.get(&who).into_iter().flatten().copied();
        let goes_on = open.rev().find_map(|open| {
            let before = self.known(open)?;
            let is_the_same = before.causes == causes && at <= before.until + GOES_ON_WITHIN;
            let more = before.what.goes_on(what).filter(|_| is_the_same)?;
            Some((open, more))
        });
        if let Some((open, more)) = goes_on {
            let before = self.get_mut(open);
            (before.what, before.until) = (more, at);
            return open;
        }
        // Something came of these at this point, so that whatever comes next is something new.
        if !what.lasts() {
            for open in self.open.values_mut() {
                open.retain(|open| !causes.contains(open));
            }
        }
        let id = EventId(self.len() as u32);
        if what.lasts() {
            let open = self.open.entry(who).or_default();
            open.push(id);
            if open.len() > GO_ON_AT_ONCE {
                open.remove(0);
            }
        }
        self.events.push(Happening {
            at,
            until: at,
            who,
            what,
            causes,
            by_the_player: false,
        });
        id
    }

    /// Someone decides something, for the reasons they act on now.
    pub(crate) fn decides(
        &mut self,
        at: u64,
        who: Who,
        what: What,
        also: impl IntoIterator<Item = EventId>,
    ) -> EventId {
        let (because, is_the_player) = match &self.acting {
            Acting::ByThemselves => (Vec::new(), false),
            Acting::On(because) => (because.clone(), false),
            Acting::AsThePlayer => (Vec::new(), true),
        };
        let id = self.happens(at, who, what, because.into_iter().chain(also));
        self.get_mut(id).by_the_player = is_the_player;
        id
    }

    /// Whoever acts from now on does it for these reasons.
    pub(crate) fn acts_on(&mut self, because: impl IntoIterator<Item = EventId>) {
        self.acting = Acting::On(because.into_iter().collect());
    }

    /// Whoever acts from now on is the player.
    pub(crate) fn acts_as_the_player(&mut self) {
        self.acting = Acting::AsThePlayer;
    }

    pub(crate) fn has_acted(&mut self) {
        self.acting = Acting::ByThemselves;
    }

    /// Whether nothing worth noting has changed about someone who is like this now.
    pub(crate) fn is_like(&self, who: Who, to: Shape) -> bool {
        let from = self.shapes.get(&who).copied().unwrap_or_default();
        (from.men, from.tanks) == (to.men, to.tanks)
            && ((from.morale - to.morale).abs() < WORTH_NOTING || to.men == 0)
    }

    /// Someone is like this now. Whatever has changed since the last time happened for these reasons.
    pub(crate) fn fares(
        &mut self,
        at: u64,
        who: Who,
        to: Shape,
        because: impl IntoIterator<Item = EventId>,
    ) -> Option<EventId> {
        if self.is_like(who, to) {
            return None;
        }
        let from = self.shapes.get(&who).copied().unwrap_or_default();
        self.shapes.insert(who, to);
        let what = What::Fares {
            from,
            men: to.men as i32 - from.men as i32,
            tanks: to.tanks as i32 - from.tanks as i32,
            morale: to.morale - from.morale,
        };
        let id = self.happens(at, who, what, because);
        self.shakes(who, id, to.morale);
        if let Who::Platoon(company, _) = who
            && to.men < from.men
        {
            self.is_also_because(Thing::Losses(company), id);
        }
        Some(id)
    }

    /// Whoever feels as well as before it all began has got over it.
    fn shakes(&mut self, who: Who, id: EventId, morale: f32) {
        let nerves = Thing::Nerves(who);
        let first = self
            .why(nerves)
            .first()
            .and_then(|first| self.known(*first));
        let felt = match first.map(|first| first.what) {
            Some(What::Fares { from, .. }) => from.morale,
            _ => 0.0,
        };
        if morale >= felt {
            self.is_because(nerves, [id]);
        } else {
            self.is_also_because(nerves, id);
        }
    }

    /// Whether nobody was left of someone when they were last noted.
    pub(crate) fn had_nobody(&self, who: Who) -> bool {
        self.shapes.get(&who).is_some_and(|shape| shape.men == 0)
    }

    /// Someone is like this without any news in it.
    pub(crate) fn knows(&mut self, who: Who, shape: Shape) {
        self.shapes.insert(who, shape);
    }

    /// Someone new takes this number, about whom nothing is known.
    pub(crate) fn forgets(&mut self, who: Who) {
        self.shapes.remove(&who);
        self.open.remove(&who);
        self.comfort.remove(&who);
        for thing in [
            Thing::Post(who),
            Thing::Order(who),
            Thing::Fight(who),
            Thing::Shelled(who),
            Thing::Nerves(who),
            Thing::Goods(who),
            Thing::Comfort(who),
            Thing::Rounds(who),
        ] {
            self.reasons.remove(&thing);
        }
        for good in 0..Good::ALL.len() {
            self.reasons.remove(&Thing::Lacks(who, good));
        }
    }

    pub(crate) fn comfort(&self, who: Who) -> u32 {
        self.comfort.get(&who).copied().unwrap_or(100)
    }

    pub(crate) fn is_comfortable(&mut self, who: Who, comfort: u32) {
        self.comfort.insert(who, comfort);
    }

    /// The platoon that is fought man by man from now on.
    pub(crate) fn follows(&mut self, by_hand: (usize, usize)) {
        if self.by_hand != by_hand {
            // Whoever could hit the one before is nothing to this one.
            self.is_over(Thing::Close);
            self.is_over(Thing::InReach);
        }
        self.by_hand = by_hand;
        self.knows_the_squads = false;
    }

    /// Its squads are other men from now on.
    pub(crate) fn squads_are_new(&mut self) {
        self.knows_the_squads = false;
    }

    /// Whether anything is known of its squads yet. From now on, it is.
    pub(crate) fn knows_the_squads(&mut self) -> bool {
        std::mem::replace(&mut self.knows_the_squads, true)
    }

    pub(crate) fn company(&self) -> Who {
        Who::Company(self.by_hand.0)
    }

    /// That platoon, and a squad of it.
    pub(crate) fn platoon(&self) -> Who {
        Who::Platoon(self.by_hand.0, self.by_hand.1)
    }

    pub(crate) fn squad(&self, squad: usize) -> Who {
        Who::Squad(self.by_hand.0, self.by_hand.1, squad)
    }

    /// The reasons for something as it is now, oldest first.
    pub(crate) fn why(&self, thing: Thing) -> Vec<EventId> {
        self.reasons.get(&thing).cloned().unwrap_or_default()
    }

    /// The reasons for several things.
    pub(crate) fn why_all(&self, things: impl IntoIterator<Item = Thing>) -> Vec<EventId> {
        things.into_iter().flat_map(|it| self.why(it)).collect()
    }

    /// These are the only reasons for something from now on.
    pub(crate) fn is_because(&mut self, thing: Thing, why: impl IntoIterator<Item = EventId>) {
        self.reasons.insert(thing, why.into_iter().collect());
    }

    /// This is one more reason for something.
    pub(crate) fn is_also_because(&mut self, thing: Thing, why: EventId) {
        let reasons = self.reasons.entry(thing).or_default();
        if !reasons.contains(&why) {
            reasons.push(why);
        }
        if reasons.len() > REASONS {
            reasons.remove(0);
        }
    }

    /// Something isn't so any more.
    pub(crate) fn is_over(&mut self, thing: Thing) -> Vec<EventId> {
        self.reasons.remove(&thing).unwrap_or_default()
    }

    pub(crate) fn has(&self, thing: Thing) -> bool {
        self.reasons.contains_key(&thing)
    }
}

/// Saves a map as pairs, because its keys aren't text.
mod pairs {
    use std::hash::Hash;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::Map;

    /// In the order of the keys, so that the same War is always saved in the same words.
    pub fn serialize<K: Serialize + Ord, V: Serialize, S: Serializer>(
        map: &Map<K, V>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        let mut pairs: Vec<(&K, &V)> = map.iter().collect();
        pairs.sort_by_key(|(key, _)| *key);
        to.collect_seq(pairs)
    }

    pub fn deserialize<
        'de,
        K: Deserialize<'de> + Eq + Hash,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    >(
        from: D,
    ) -> Result<Map<K, V>, D::Error> {
        Ok(Vec::<(K, V)>::deserialize(from)?.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: Who = Who::Platoon(1, 2);
    const THEM: Who = Who::Soviets(3);
    const MINUTE: u64 = steps_in(60);

    fn shape(men: usize, morale: f32) -> Shape {
        Shape {
            men,
            tanks: 0,
            morale,
        }
    }

    fn all_of(trace: &Trace) -> Vec<(Who, What)> {
        trace.all().map(|(_, it)| (it.who, it.what)).collect()
    }

    #[test]
    fn an_event_knows_its_causes_and_effects_once_each_and_in_order() {
        let mut trace = Trace::default();
        assert!(trace.is_empty() && trace.numbered(0).is_none());
        let first = trace.happens(1, US, What::Begins, []);
        let second = trace.happens(2, THEM, What::Arrives, [first]);
        let third = trace.happens(3, US, What::Runs, [second, first, second]);
        assert_eq!(trace.get(third).causes, [first, second]);
        assert_eq!(trace.effects(first).collect::<Vec<_>>(), [second, third]);
        assert_eq!(trace.effects(third).count(), 0);
        assert_eq!((trace.len(), third.number()), (3, 2));
        assert_eq!(trace.numbered(2), Some((third, trace.get(third))));
        assert!(!trace.is_empty());
    }

    #[test]
    fn losses_from_the_same_cause_add_up_until_something_comes_of_them() {
        let mut trace = Trace::default();
        let fight = trace.happens(
            0,
            US,
            What::IsAttacked {
                by: 3,
                barrage: false,
            },
            [],
        );
        trace.knows(US, shape(38, 50.0));
        let hit = trace.fares(MINUTE, US, shape(36, 48.0), [fight]).unwrap();
        let again = trace.fares(2 * MINUTE, US, shape(35, 45.0), [fight]);
        assert_eq!(again, Some(hit));
        let event = trace.get(hit).clone();
        assert_eq!((event.at, event.until), (MINUTE, 2 * MINUTE));
        let from = shape(38, 50.0);
        let sum = |men, morale| What::Fares {
            from,
            men,
            tanks: 0,
            morale,
        };
        assert_eq!(event.what, sum(-3, -5.0));
        // Nothing has changed.
        assert_eq!(trace.fares(3 * MINUTE, US, shape(35, 45.02), [fight]), None);

        trace.happens(3 * MINUTE, US, What::Runs, [hit]);
        let next = trace
            .fares(4 * MINUTE, US, shape(34, 45.0), [fight])
            .unwrap();
        assert!(next > hit, "it is something new once they have run");
        let late = trace.fares(
            4 * MINUTE + GOES_ON_WITHIN + 1,
            US,
            shape(33, 45.0),
            [fight],
        );
        assert!(late.unwrap() > next, "it had stopped in between");
        let other = trace.happens(MINUTE, THEM, What::Arrives, []);
        let elsewhere = trace.fares(5 * MINUTE, US, shape(32, 45.0), [other]);
        assert!(elsewhere > late, "another cause is another event");
    }

    #[test]
    fn only_the_same_kind_of_fire_goes_on() {
        let mut trace = Trace::default();
        let shells = |who| What::TanksShell(who);
        for (at, what) in [
            shells(US),
            shells(US),
            shells(THEM),
            What::SovietGunsFire,
            What::SovietGunsFire,
            What::TankGunFires,
            What::TankGunFires,
            What::ShootsAt(1),
            What::ShootsAt(1),
            What::ShootsAt(2),
            What::WireIsCut,
            What::WireIsCut,
        ]
        .into_iter()
        .enumerate()
        {
            trace.happens(at as u64, US, what, []);
        }
        let happened: Vec<What> = all_of(&trace).into_iter().map(|it| it.1).collect();
        assert_eq!(
            happened,
            [
                shells(US),
                shells(THEM),
                What::SovietGunsFire,
                What::TankGunFires,
                What::ShootsAt(1),
                What::ShootsAt(2),
                What::WireIsCut,
                What::WireIsCut,
            ]
        );
    }

    #[test]
    fn whoever_acts_does_it_for_the_reasons_they_have_now() {
        let mut trace = Trace::default();
        let read = trace.happens(0, Who::General, What::Plans, []);
        let decides = |trace: &mut Trace| {
            let id = trace.decides(1, Who::General, What::TakesOver, []);
            (trace.get(id).causes.clone(), trace.get(id).by_the_player)
        };
        assert_eq!(decides(&mut trace), (vec![], false));
        trace.acts_on([read]);
        assert_eq!(decides(&mut trace), (vec![read], false));
        trace.acts_as_the_player();
        assert_eq!(decides(&mut trace), (vec![], true));
        trace.has_acted();
        assert_eq!(decides(&mut trace), (vec![], false));
        trace.acts_as_the_player();
        let also = trace.decides(1, Who::General, What::TakesOver, [read]);
        assert_eq!(trace.get(also).causes, [read]);
    }

    #[test]
    fn only_the_newest_reasons_count() {
        let mut trace = Trace::default();
        let events: Vec<EventId> = (0..REASONS as u64 + 2)
            .map(|at| trace.happens(at, US, What::WireIsCut, []))
            .collect();
        assert!(!trace.has(Thing::Day));
        for event in &events {
            trace.is_also_because(Thing::Day, *event);
            trace.is_also_because(Thing::Day, *event);
        }
        assert_eq!(trace.why(Thing::Day), events[2..]);
        trace.is_because(Thing::Plan, [events[0]]);
        assert_eq!(trace.why_all([Thing::Plan, Thing::Day]).len(), REASONS + 1);
        assert_eq!(trace.is_over(Thing::Plan), [events[0]]);
        assert!(!trace.has(Thing::Plan) && trace.has(Thing::Day));
    }

    #[test]
    fn nerves_remember_every_blow_until_men_feel_as_before() {
        let mut trace = Trace::default();
        let mut cause = 0;
        let mut feels = |trace: &mut Trace, morale| {
            cause += 1;
            let why = trace.happens(cause, THEM, What::Arrives, []);
            trace.fares(cause, US, shape(30, morale), [why]).unwrap()
        };
        feels(&mut trace, 50.0);
        let first = feels(&mut trace, 40.0);
        let second = feels(&mut trace, 30.0);
        let better = feels(&mut trace, 45.0);
        let nerves = trace.why(Thing::Nerves(US));
        assert!(nerves.ends_with(&[first, second, better]), "{nerves:?}");
        let well = feels(&mut trace, 50.0);
        assert_eq!(trace.why(Thing::Nerves(US)), [well]);
    }

    #[test]
    fn a_new_group_with_an_old_number_starts_without_a_past() {
        let mut trace = Trace::default();
        trace.fares(0, THEM, shape(50, 40.0), []);
        let id = trace.happens(0, THEM, What::Arrives, []);
        trace.is_because(Thing::Post(THEM), [id]);
        trace.is_because(Thing::Lacks(THEM, Good::Food as usize), [id]);
        trace.is_comfortable(THEM, 60);
        trace.is_because(Thing::Post(US), [id]);
        trace.forgets(THEM);
        assert!(!trace.has(Thing::Post(THEM)) && trace.has(Thing::Post(US)));
        assert!(!trace.has(Thing::Lacks(THEM, Good::Food as usize)));
        assert_eq!(trace.comfort(THEM), 100);
        let new = trace.fares(0, THEM, shape(30, 40.0), []).unwrap();
        let from = Shape::default();
        let is_new =
            matches!(trace.get(new).what, What::Fares { from: it, men: 30, .. } if it == from);
        assert!(is_new);
    }

    #[test]
    fn the_squads_are_those_of_the_platoon_that_is_followed() {
        let mut trace = Trace::default();
        trace.follows((4, 1));
        assert_eq!(trace.company(), Who::Company(4));
        assert_eq!(trace.platoon(), Who::Platoon(4, 1));
        assert_eq!(trace.squad(2), Who::Squad(4, 1, 2));
        assert!(!trace.knows_the_squads());
        assert!(trace.knows_the_squads());
        trace.squads_are_new();
        assert!(!trace.knows_the_squads());
        assert!(trace.knows_the_squads());
        trace.follows((4, 2));
        assert!(!trace.knows_the_squads());
    }

    proptest::proptest! {
        #[test]
        fn who_could_hit_the_platoon_is_forgotten_only_when_another_is_followed(
            unit in 0..8_usize,
            index in 0..5_usize,
            unit_by in 0..2_usize,
            index_by in 0..2_usize,
        ) {
            let (before, after) = ((unit, index), (unit + unit_by, index + index_by));
            let mut trace = Trace::default();
            trace.follows(before);
            let id = trace.happens(0, THEM, What::Plans, []);
            trace.is_because(Thing::InReach, [id]);
            trace.is_because(Thing::Close, [id]);
            trace.follows(after);
            for thing in [Thing::InReach, Thing::Close] {
                let kept = if before == after { vec![id] } else { Vec::new() };
                proptest::prop_assert_eq!(trace.why(thing), kept);
            }
        }
    }

    #[test]
    fn a_saved_trace_goes_on_as_it_was() {
        let mut trace = Trace::default();
        let id = trace.happens(0, US, What::Begins, []);
        trace.is_because(Thing::At(1, 2), [id]);
        trace.fares(1, US, shape(38, 50.0), [id]);
        trace.is_comfortable(US, 80);
        trace.acts_on([id]);
        let text = serde_json::to_string(&trace).unwrap();
        assert_eq!(serde_json::from_str::<Trace>(&text).unwrap(), trace);
    }

    #[test]
    fn what_was_over_long_ago_is_forgotten_and_the_rest_keeps_its_numbers() {
        let mut trace = Trace::default();
        let first = trace.happens(0, US, What::Begins, []);
        let second = trace.happens(10, US, What::Runs, [first]);
        let third = trace.happens(20, THEM, What::Arrives, [first, second]);
        trace.forgets_before(10);
        assert_eq!(trace.known(first), None);
        assert_eq!(trace.known(second).unwrap().what, What::Runs);
        assert_eq!(trace.get(third).causes, [first, second]);
        assert_eq!(trace.effects(second).collect::<Vec<_>>(), [third]);
        assert_eq!((trace.len(), trace.all().count()), (3, 2));
        assert_eq!(trace.numbered(0), None);
        let fourth = trace.happens(30, US, What::Runs, [third]);
        assert_eq!(fourth.number(), 3);
        trace.forgets_before(31);
        assert_eq!((trace.len(), trace.all().count()), (4, 0));
    }

    #[test]
    fn a_history_that_was_put_away_comes_back_as_it_was() {
        let mut trace = Trace::default();
        for step in 0..5 {
            trace.happens(step, US, What::Runs, []);
        }
        trace.forgets_before(2);
        let before = trace.clone();
        let history = trace.puts_away();
        assert_eq!((trace.len(), trace.all().count()), (5, 0));
        trace.takes_back(history);
        assert_eq!(trace, before);
    }

    #[test]
    fn the_same_reasons_are_saved_in_the_same_words() {
        let saved = |order: &mut dyn Iterator<Item = i32>| {
            let mut trace = Trace::default();
            let id = trace.happens(0, US, What::Begins, []);
            for platoon in order {
                trace.is_because(Thing::At(1, platoon), [id]);
            }
            serde_json::to_string(&trace).unwrap()
        };
        assert_eq!(saved(&mut (0..100)), saved(&mut (0..100).rev()));
    }

    proptest::proptest! {
        /// Whatever is lost and won back again was lost all the same.
        #[test]
        fn what_becomes_of_someone_adds_up_and_is_never_nothing(
            all in proptest::collection::vec((1..4_usize, 0..4_u8), 1..12),
        ) {
            let mut trace = Trace::default();
            let first = shape(2, 2.0);
            trace.knows(US, first);
            let fight = trace.happens(0, US, What::Attacks(1), []);
            for (minute, (men, morale)) in all.iter().enumerate() {
                trace.fares(minute as u64 * MINUTE, US, shape(*men, f32::from(*morale)), [fight]);
            }
            let (mut now, mut feels) = (first.men as i32, first.morale);
            for (_, event) in trace.all() {
                if let What::Fares { men, tanks, morale, .. } = event.what {
                    proptest::prop_assert!((men, tanks) != (0, 0) || morale != 0.0);
                    now += men;
                    feels += morale;
                }
            }
            let (men, morale) = all[all.len() - 1];
            proptest::prop_assert_eq!((now, feels), (men as i32, f32::from(morale)));
        }

        /// Men and tanks who are lost one after the other in the same fight are one loss that grows.
        #[test]
        fn losses_in_the_same_fight_are_one_event_whatever_is_lost(
            all in proptest::collection::vec((0..2_usize, 0..2_usize, 0..2_u8), 1..8),
        ) {
            let mut trace = Trace::default();
            let mut now = Shape { men: 20, tanks: 20, morale: 20.0 };
            trace.knows(US, now);
            let fight = trace.happens(0, US, What::Attacks(1), []);
            for (minute, (men, tanks, morale)) in all.iter().enumerate() {
                now.men -= men;
                now.tanks -= tanks;
                now.morale -= f32::from(*morale);
                trace.fares(minute as u64 * MINUTE, US, now, [fight]);
            }
            let is_any = all.iter().any(|it| *it != (0, 0, 0));
            let fares = trace.all().filter(|(_, it)| matches!(it.what, What::Fares { .. }));
            proptest::prop_assert_eq!(fares.count(), usize::from(is_any));
        }
    }
}
