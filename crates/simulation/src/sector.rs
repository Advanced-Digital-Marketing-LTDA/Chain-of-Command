use std::cmp::Ordering;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::air::{AirMission, Deeds, Flak};
use crate::armour::TankCompany;
use crate::army::Army;
use crate::automation::Automation;
use crate::battle::FURTHEST_SHOT;
use crate::border::Beyond;
use crate::calendar::{Calendar, Day, Fort, Roll};
use crate::causes::who;
use crate::commander::WRITES_EVERY;
use crate::convoys::Convoys;
use crate::day::{DAY, HOUR};
use crate::directives::{Directive, Judged};
use crate::fieldworks::Fieldworks;
use crate::footing::Footing;
use crate::forts::{self, Battery};
use crate::ground::hit_by_shells;
use crate::heavy_fire::FarShell;
use crate::morale::{Morale, Runs};
use crate::patrol::{Patrol, SEES_FARTHER};
use crate::people::Person;
use crate::platoon::{Attackers, Fight, Outcome, Platoon, Underway, Watched};
use crate::points::{Holders, TAKEN_WITHIN};
use crate::replacements::Replacements;
use crate::scene::{Dead, TheDead, Wreck};
use crate::shelling::{SHELLED_WITHIN, SHELLS_BEFORE_AN_ATTACK};
use crate::skill::{FINNS_ARE_BETTER_BY, an_attack_teaches, grown};
use crate::sky::Sky;
use crate::soviets::{Doing, Group};
use crate::supply::{A_SHELL_WEIGHS, Good, Goods, Rations};
use crate::tactics::{Mastery, SovietDrill};
use crate::tank::SEES_ALONE_WITHIN;
use crate::terrain::{Around, Mover, Point};
use crate::trace::{EventId, FightResult, Thing, Trace, What, Who};
use crate::unit::{Lines, PLATOONS, Stance};
use crate::unit_battle::{LONE_TANK_DESTROYED, Odds, hits};
use crate::war::steps_in;
use crate::water::Frozen;
use crate::weather::Sight;
use crate::{
    Alert, Answer, Battle, Carrier, Claim, Effort, Ending, Hit, Isthmus, Officer, Order, Place,
    Priority, Punishment, RadioHelp, Regard, Relations, Report, Role, SeededRandom, Side, Sighting,
    StrategicPoint, TankGun, Task, Unit, UnitBattle, Verdict, Water,
};

/// The skill of a general who has never led a division before.
pub(crate) const NEW_GENERAL: f32 = 0.4;
/// Companies in each battalion.
pub const BATTALION: usize = 3;
/// Battalions in each regiment.
pub const REGIMENT: usize = 3;
/// A company goes for enemies this close, and so do the Soviets.
const FIGHTS_WITHIN: f32 = 250.0;
/// Whoever goes back without fighting is caught only from this close.
const CATCHES_WITHIN: f32 = 110.0;
/// A platoon that attacks waits this far from the enemy for the rest of its company.
const WAITS_WITHIN: f32 = 350.0;
/// Infantry can't get past Finns who are this close to its way, in metres.
const HOLDS_THE_LINE_WITHIN: f32 = 1_000.0;
/// How far a platoon that has been overrun runs, in metres.
const RUNS: f32 = 800.0;
/// Someone on a hill sees this much farther.
const FROM_A_HILL: f32 = 1.5;
/// What men in houses need to keep warm, compared with those in the open.
const IN_A_HOUSE: f32 = 0.5;
const SEEN_AT_MOST: f32 = crate::Ground::SEEN_FROM_AFAR * FROM_A_HILL;
/// Tanks are heard from this far away, day and night.
const TANKS_HEARD: f32 = 700.0;
pub(crate) const LOOKS_EVERY: u64 = steps_in(60);
/// How much less a Patrol is mistaken about what it has seen.
const FROM_CLOSE_BY: f32 = 2.0;
/// Whoever has enemies this close in front of them and behind them is cut off.
const CUT_OFF_WITHIN: f32 = 600.0;
/// Whoever is closer than this has stormed the place, and isn't behind it.
const ON_THE_SPOT: f32 = 50.0;
/// Enemies this close together are seen as one body.
const TOGETHER: f32 = 500.0;
/// A company doesn't write again about enemies this close to those it wrote about this recently,
/// unless there are many more of them.
pub(crate) const SAME_ENEMIES: f32 = 400.0;
const WROTE_WITHIN: u64 = steps_in(60 * 60);
const MANY_MORE: usize = 2;
/// Headquarters already knows of enemies that were reported this recently.
const REPORTED_WITHIN: u64 = steps_in(30 * 60);
/// The Branch General isn't interrupted twice by the same company within this time.
const TROUBLE_AGAIN_AFTER: u64 = steps_in(60 * 60);
/// How long a reported enemy stays on the map.
pub(crate) const ON_THE_MAP_FOR: u64 = steps_in(60 * 60);
/// Fewer enemies than this are not worth a Report.
const WORTH_WRITING: usize = 20;
/// Machine guns in the bunkers of a prepared trench, for each platoon's part of it, and how far that
/// part reaches to either side.
const BUNKERS: usize = 2;
pub(crate) const PART_OF_A_TRENCH: f32 = 60.0;
/// Chance that the shells before an attack cut the telephone wire.
const WIRE_CUT: f32 = 0.35;
const REPAIR_TAKES: u64 = steps_in(5 * 60);
/// How long engineers need for a destroyed bunker. They work on it only in the dark.
const REBUILD_TAKES: u64 = 3 * HOUR;
/// A company moves the shells to enemies this close to where they fall, but not this close to Finns.
const CORRECTED_WITHIN: f32 = 400.0;
const TOO_CLOSE_TO_CORRECT: f32 = 250.0;

/// Soviets that the player's platoon fights.
pub(crate) struct Encounter {
    pub soviets: Attackers,
    /// Which group they are.
    pub group: usize,
    pub at: Point,
    /// Whether shells fall first.
    pub barrage: bool,
    /// Whether they wait where they are, and the platoon has come to them.
    pub they_stay: bool,
}

/// What is in the way of Soviet infantry.
enum Meets {
    Nobody,
    /// Finns it can go for, here.
    Finns(Point),
    /// Finns who all fight others already, so it has to wait.
    ALineThatFights,
}

/// Everything a Branch General can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SectorCommand {
    Order {
        unit: usize,
        task: Task,
    },
    /// Sends the three companies of a battalion, side by side.
    OrderBattalion {
        battalion: usize,
        task: Task,
    },
    /// Sends the whole regiment, whose companies stay close together.
    OrderRegiment {
        regiment: usize,
        task: Task,
    },
    /// Sends a tank company that was lent to a place, to attack, to defend it or to go back there.
    OrderTanks {
        company: usize,
        task: Task,
    },
    Shell(Place),
    /// Asks a coastal fort to fire at a place.
    AskAFort(Place),
    /// Asks the corps for aircraft over a place.
    AskForAircraft(AirMission, Place),
    /// Has whoever is there burn a village.
    Burn(Place),
    /// Has a concrete bunker built in a trench, which takes months.
    BuildABunker(Place),
    /// Has the repair crews mend the cut closest to a place before any other.
    MendFirst(Place),
    SendEngineers(usize),
    /// Sends a company another radio, radio man or both.
    SendRadio(usize, RadioHelp),
    /// The Staff sends this company what it needs before or after the others.
    Prioritise(usize, Priority),
    RemoveCommander(usize),
    ExecuteCommander(usize),
    /// Asks those above to have another division take over the line until this one has filled up.
    AskForRelief,
    /// Ends the battle at once. The Soviets win it.
    Surrender,
}

/// After this many midnights in a row without a major point of the Finns, the Soviets call the attack
/// off, as they did at Summa in December 1939.
pub const CALLED_OFF_AFTER: usize = 5;

/// How a side has won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Victory {
    /// The other side has lost every major point that was its own.
    Points,
    /// The other side has nobody left.
    WipedOut,
    /// The other side has given up.
    Surrender,
    /// The Soviets have attacked for days and hold no major point of the Finns.
    CalledOff,
    /// The Soviets have held the whole city that they came for, for a day.
    City,
    /// No Soviets are left in Finland, on the day the real War ended or later.
    Freed,
}

/// Shells or bombs that fall in one piece of time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Falling {
    pub middle: Point,
    /// How far from the middle they can land, in metres.
    pub reach: f32,
    /// How many, counted as shells of the usual weight.
    pub shells: f32,
    /// Whether the Finns fire them.
    pub is_ours: bool,
}

impl Falling {
    /// What a shelling fires in one piece of time.
    fn from_guns(mission: Mission) -> Self {
        Self {
            middle: mission.at.into(),
            reach: Mission::REACH as f32,
            shells: mission.weight() * UnitBattle::PIECE as f32 / Mission::LASTS as f32,
            is_ours: true,
        }
    }

    /// On how many square metres they land.
    fn area(self) -> f32 {
        std::f32::consts::PI * self.reach.powi(2)
    }

    /// Whether they hit this place.
    fn hits(self, at: Point) -> bool {
        at.distance(self.middle) <= self.reach
    }
}

/// The sector's own artillery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guns {
    /// What is left.
    shells: usize,
    /// What they are told to fire on, in turn.
    pub(crate) missions: Vec<Mission>,
    finns_hit: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub at: Place,
    /// When the first shell lands.
    pub begins_at: u64,
    /// The coastal fort that fires, by its number, or the division's own guns.
    pub(crate) fort: Option<usize>,
}

impl Mission {
    pub const SHELLS: usize = 150;
    /// How far from the middle the shells can land.
    pub const REACH: i32 = 100;
    pub(crate) const LASTS: u64 = steps_in(5 * 60);
    /// The guns take turns, so that a shell lands every two seconds.
    fn between_shells(&self) -> u64 {
        Self::LASTS / self.shells() as u64
    }

    fn its_fort(&self) -> Option<&'static Fort> {
        self.fort.map(|fort| &Calendar::get().forts[fort])
    }

    pub(crate) fn shells(&self) -> usize {
        self.its_fort()
            .map_or(Self::SHELLS, |it| it.shells_a_mission)
    }

    /// As many shells of the usual weight kill on as much ground as these do.
    fn weight(&self) -> f32 {
        let each = self
            .its_fort()
            .map_or(1.0, |it| (it.shell_kg / A_SHELL_WEIGHS).powf(2.0 / 3.0));
        self.shells() as f32 * each
    }

    pub fn is_firing(&self, now: u64) -> bool {
        (self.begins_at..self.begins_at + Self::LASTS).contains(&now)
    }

    /// Where a shell lands on this step, if one does. They fall evenly on the ground within reach.
    pub(crate) fn lands_a_shell(&self, now: u64, random: &mut SeededRandom) -> Option<Point> {
        let lands =
            self.is_firing(now) && (now - self.begins_at).is_multiple_of(self.between_shells());
        lands.then(|| {
            let away = Self::REACH as f32 * random.between(0.0, 1.0).sqrt();
            let (sin, cos) = random.between(0.0, 2.0 * std::f32::consts::PI).sin_cos();
            let middle = Point::from(self.at);
            Point {
                east: middle.east + away * sin,
                north: middle.north + away * cos,
            }
        })
    }
}

impl Guns {
    pub fn shells(&self) -> usize {
        self.shells
    }

    /// A truck brings more.
    pub(crate) fn get(&mut self, shells: usize) {
        self.shells += shells;
    }

    /// Everything they fire on now or later.
    pub fn missions(&self) -> &[Mission] {
        &self.missions
    }
}

/// A battle as the Branch General commands it: a regiment of nine companies on the ground around Summa and Lähde, and
/// the Soviets who come at them. It lasts until one side wins, and stops at every midnight until it
/// is told to go on. It moves forward only in fixed steps, like a `War`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sector {
    /// Its ground, and who came to fight for it.
    pub(crate) land: Land,
    /// Who commands here now.
    pub(crate) roll: Roll,
    /// Since the first midnight.
    pub(crate) steps: u64,
    pub(crate) random: SeededRandom,
    pub(crate) units: Vec<Unit>,
    /// Who here acts by themselves, as the player wants it, and the number of the division on the front.
    pub(crate) automation: Automation,
    pub(crate) number: usize,
    pub(crate) army: Army,
    pub(crate) guns: Guns,
    pub(crate) convoys: Convoys,
    pub(crate) holders: Holders,
    /// Who held what at the last midnight, which is all that Headquarters knows of it.
    pub(crate) known_holders: Holders,
    /// For each telephone, how long engineers have worked on its wire since it was cut.
    pub(crate) cut_wires: Vec<Option<u64>>,
    /// Bunkers that were destroyed, by where the platoon stood that had them.
    pub(crate) lost_bunkers: Vec<(Point, usize)>,
    /// The regiment's anti-tank guns, by the strongpoints that they stand in.
    pub(crate) tank_guns: Vec<(Point, TankGun)>,
    /// The Finnish tanks that higher Posts have lent it.
    pub(crate) tank_companies: Vec<TankCompany>,
    /// Who near the player is real, outside the platoons' fights.
    #[serde(skip)]
    pub(crate) real: Vec<(Side, usize)>,
    /// Shells that tanks and guns have just fired from afar, for whoever fights man by man there.
    #[serde(skip)]
    pub(crate) far_shells: Vec<FarShell>,
    /// What each company has written about, and when.
    spotted: Vec<Vec<(Sighting, u64)>>,
    /// The enemies that each platoon of each company has seen in the last hour.
    platoons_saw: Vec<[Vec<Sighting>; PLATOONS]>,
    pub(crate) morning: Morning,
    arrived: Option<Arrivals>,
    pub(crate) relations: Relations,
    verdict: Option<Verdict>,
    ending: Option<Ending>,
    pub(crate) won: Option<(Side, Victory)>,
    /// What the generals above have ordered, and what they think of what became of it at the last midnight.
    pub(crate) directives: Vec<Directive>,
    pub(crate) judged: Vec<Judged>,
    /// Whether the general has asked to be pulled out.
    pub(crate) asks_for_relief: bool,
    /// Whether the player is the Corps General above the division, and nobody else gives it Orders.
    pub(crate) is_under_the_player: bool,
    /// What men have dug, built and burnt here.
    pub(crate) fieldworks: Fieldworks,
    /// The coastal forts that reach this far.
    pub(crate) forts: Vec<Battery>,
    /// What flies over the front, and what fires at it here.
    pub(crate) sky: Sky,
    /// How many midnights in a row the Finns have held all their major points.
    nights_held: usize,
    /// How well the Branch General knows their trade.
    general: Mastery,
    /// How well the Platoon Leaders know theirs.
    leaders: Mastery,
    pub(crate) replacements: Replacements,
    /// New men who have got off a truck and wait to join the player's platoon.
    join_by_hand: usize,
    dead: TheDead,
    /// Everyone near the border on the ground of its neighbours.
    pub(crate) beyond: Beyond,
    /// Nothing happens before this step.
    quiet_until: u64,
    /// What has happened, and why.
    pub(crate) trace: Trace,
}

/// How a day began.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Morning {
    standing: usize,
    losses: usize,
    soviet_losses: usize,
    tanks_destroyed: usize,
    pub(crate) majors: usize,
    hit_by_our_guns: usize,
    prisoners: usize,
    soviet_prisoners: usize,
}

/// What has reached the depots of the Finns since the last midnight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arrivals {
    pub shells: usize,
    pub men: usize,
}

impl Sector {
    /// The Battle of Summa.
    pub fn new(seed: u64) -> Self {
        Self::at(Land::summa(), seed)
    }

    pub fn at(land: Land, seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let relations = Relations::new(random.next_u64());
        Self::with(land, &land.finns.companies, 0, random, relations)
    }

    /// A battle that starts with these Relations.
    pub fn on(seed: u64, relations: Relations) -> Self {
        let (land, random) = (Land::summa(), SeededRandom::new(seed));
        Self::with(land, &land.finns.companies, 0, random, relations)
    }

    /// A division that arrives at midnight, with a company at each of these places.
    pub(crate) fn arriving(land: Land, starts: &[Place], midnight: u64, seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let relations = Relations::new(random.next_u64());
        let mut sector = Self::with(land, starts, midnight, random, relations);
        for unit in &mut sector.units {
            unit.arrives(midnight);
        }
        sector
    }

    fn with(
        land: Land,
        starts: &[Place],
        midnight: u64,
        mut random: SeededRandom,
        relations: Relations,
    ) -> Self {
        let companies = starts.iter().copied();
        let roll = Roll::on(land, Day::at(midnight), 0);
        let units: Vec<Unit> = companies
            .enumerate()
            .map(|(number, start)| {
                let officer = Officer::of_a_unit(&mut random);
                let mut unit = Unit::new(land, start, officer, relations.regard(), &mut random);
                let later = land.stands_of(number).iter().skip(1);
                unit.stands = later.copied().collect();
                unit
            })
            .collect();
        let holders = Holders::at_first(land);
        let (forts, flak) = if roll.above.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let front = land.front.parts.iter().copied().map(Point::from);
            (forts::at_first(front), Flak::of(land))
        };
        let mut sector = Self {
            land,
            steps: midnight,
            army: Army::new(land, &mut random),
            random,
            spotted: vec![Vec::new(); units.len()],
            platoons_saw: vec![Default::default(); units.len()],
            morning: Morning {
                standing: units.iter().map(Unit::standing).sum(),
                losses: 0,
                soviet_losses: 0,
                tanks_destroyed: 0,
                majors: holders.majors_of(Side::Finns),
                hit_by_our_guns: 0,
                prisoners: 0,
                soviet_prisoners: 0,
            },
            convoys: Convoys::at_first(land),
            join_by_hand: 0,
            automation: Automation::default(),
            number: 0,
            units,
            guns: Guns {
                shells: land.finns.shells_a_day,
                missions: Vec::new(),
                finns_hit: 0,
            },
            known_holders: holders.clone(),
            holders,
            lost_bunkers: Vec::new(),
            tank_guns: crate::tank_gun::at_first(land),
            tank_companies: Vec::new(),
            real: Vec::new(),
            far_shells: Vec::new(),
            cut_wires: vec![None; land.ground.telephones.len()],
            arrived: None,
            relations,
            verdict: None,
            ending: None,
            won: None,
            directives: Vec::new(),
            judged: Vec::new(),
            asks_for_relief: false,
            is_under_the_player: false,
            fieldworks: Fieldworks::default(),
            forts,
            sky: Sky::over(flak),
            nights_held: 0,
            general: roll.general.skill,
            roll,
            leaders: land.finns.leaders_skill,
            replacements: Replacements::default(),
            dead: TheDead::default(),
            beyond: Beyond::default(),
            quiet_until: 0,
            trace: Trace::default(),
        };
        sector.begins_its_books();
        sector.begins();
        sector
    }

    /// Goes on with the same battle at midnight. A player who was removed carries on as a
    /// Replacement. Returns whether it did, which it doesn't before the day is over or once a side
    /// has won.
    pub fn next_day(&mut self) -> bool {
        let Some(verdict) = self.verdict.filter(|_| self.won.is_none()) else {
            return false;
        };
        let is_removed = self.loses_its_general();
        self.relations = self.relations.after(verdict);
        self.general.learns_from_a_day();
        self.leaders.learns_from_a_day();
        (self.verdict, self.ending) = (None, None);
        self.dead.are_buried();
        let night = self.trace.why(Thing::Day);
        for number in 0..self.units.len() {
            let unit = &mut self.units[number];
            let (before, regard) = (unit.regard, unit.regard_tomorrow());
            unit.new_day(self.steps, regard, &mut self.random);
            let mut because = night.clone();
            because.extend(self.trace.is_over(Thing::Losses(number)));
            self.regard_changes(number, before, &because);
            self.standing_changes(number, before.standing, &night);
        }
        let day = self.happens(Who::General, What::DayBegins, night);
        self.trace.is_because(Thing::Day, [day]);
        self.hear_the_commanders();
        self.commands_change(is_removed);
        self.those_who_wait_join();
        self.receive_supplies();
        self.tank_guns_are_counted();
        for company in &mut self.tank_companies {
            company.begins_a_day(self.steps);
        }
        let before = self.soviets_before_a_plan();
        self.army
            .new_day(self.steps, &self.holders, &mut self.random);
        self.soviets_have_a_plan(&before);
        for group in &mut self.army.groups {
            group.gaps.clear();
        }
        self.morning = Morning {
            standing: self.standing(),
            losses: self.losses(),
            soviet_losses: self.army.losses(),
            tanks_destroyed: self.army.tanks_destroyed(),
            majors: self.holders.majors_of(Side::Finns),
            hit_by_our_guns: self.guns.finns_hit,
            prisoners: self.prisoners(),
            soviet_prisoners: self.army.prisoners,
        };
        true
    }

    /// On the Isthmus, goods and men come by train during the day. In a Sector that is played alone they are
    /// at the depots every midnight. Out of favour, the men go to others.
    fn receive_supplies(&mut self) {
        self.arrived = Some(Arrivals::default());
        if self.has_generals_above() {
            for side in [Side::Soviets, Side::Finns] {
                self.convoys.gets_trucks(side, &self.holders);
            }
            return;
        }
        let due = self
            .replacements
            .tonight(self.losses_today(), self.supply());
        let sent = if self.relations.has_a_reserve() {
            due
        } else {
            0
        };
        let (men, shells) = self.depots_are_filled(sent);
        self.depots_get_more(shells, men);
        self.replacements.wait(sent - men);
    }

    /// So many shells and men have reached the depots of the Finns.
    pub(crate) fn depots_get_more(&mut self, shells: usize, men: usize) {
        let supplies = (0..self.land.points.len()).map(Thing::Point);
        let railway = Thing::Railway(Who::General);
        let because = self.trace.why_all(supplies.chain([railway, Thing::Day]));
        let what = What::DepotsAreFilled { shells, men };
        let id = self.happens(Who::General, what, because);
        self.trace.is_because(Thing::Depots, [id]);
        let arrived = self.arrived.get_or_insert_default();
        arrived.shells += shells;
        arrived.men += men;
    }

    /// Whether those above the general remove them today.
    pub fn loses_its_general(&self) -> bool {
        let punishment = self.verdict.and_then(|it| it.punishment);
        punishment >= Some(Punishment::Removal)
    }

    /// Whoever is due takes over their Post today. If the general was removed, that is the next one, whom
    /// nobody above knows yet.
    fn commands_change(&mut self, is_removed: bool) {
        self.commands_change_because(is_removed, self.trace.why(Thing::Day));
    }

    pub(crate) fn commands_change_because(&mut self, is_removed: bool, because: Vec<EventId>) {
        let served = self.roll.served + usize::from(is_removed);
        let before = self.roll.clone();
        self.roll = (before.clone()).after(self.land, Day::at(self.steps), served);
        // A corps can come to stand between the division and the army, or go.
        for directive in &mut self.directives {
            let who = &before.above[directive.from].leads;
            let mut above = self.roll.above.iter();
            directive.from = above.position(|it| it.leads == *who).unwrap_or(0);
        }
        if self.roll.served != before.served {
            self.relations = if is_removed {
                self.relations.starting_over(self.relations.trust)
            } else {
                self.relations.of_a_replacement()
            };
            self.general = if self.has_generals_above() {
                self.roll.general.skill
            } else {
                NEW_GENERAL.into()
            };
            self.happens(Who::General, What::ReplacementArrives, because.clone());
        }
        let is_new = |above: &crate::Commander, before: Option<&crate::Commander>| {
            before.is_none_or(|before| (&before.name, &before.leads) != (&above.name, &above.leads))
        };
        let above = self.roll.above.iter().enumerate();
        let new = above.filter(|(_, it)| {
            let mut before = before.above.iter();
            before.all(|before| is_new(it, Some(before)))
        });
        let new: Vec<usize> = new.map(|(number, _)| number).collect();
        for number in new {
            self.happens(
                Who::Above(number),
                What::ReplacementArrives,
                because.clone(),
            );
        }
        if let Some(commander) = &self.roll.soviets
            && is_new(commander, before.soviets.as_ref())
        {
            self.army.commander.mastery = commander.skill;
            self.happens(Who::SovietCommander, What::ReplacementArrives, because);
        }
    }

    /// Who commands here now, and what the division is called.
    pub fn roll(&self) -> &Roll {
        &self.roll
    }

    /// What everyone under the Branch General thinks of them is what their commanders think on average.
    fn hear_the_commanders(&mut self) {
        (self.relations.trust, self.relations.fear) = self.on_average(Unit::regard);
    }

    fn on_average(&self, regard: fn(&Unit) -> Regard) -> (i32, i32) {
        let left = self.units.iter().filter(|unit| unit.everyone() > 0);
        if left.clone().count() == 0 {
            return (self.relations.trust, self.relations.fear);
        }
        Regard::of_all(left.map(regard))
    }

    /// How much of the Finns' supply gets through, with 1 as usual.
    pub fn supply(&self) -> f32 {
        self.holders.supply(Side::Finns)
    }

    /// Sends a new man to the platoon of this company that needs him most. Returns whether any does.
    pub(crate) fn man_joins(&mut self, unit: usize) -> bool {
        let company = &mut self.units[unit];
        let Some(platoon) = company.weakest_platoon(self.join_by_hand) else {
            return false;
        };
        if company.platoons[platoon].by_hand {
            self.join_by_hand += 1;
        } else {
            let usual = company.usual_morale(self.general);
            company.man_joins(platoon, usual);
        }
        true
    }

    /// Whoever still waits to join the player's platoon does so without them.
    fn those_who_wait_join(&mut self) {
        let by_hand = |which: &(usize, usize)| self.platoon(*which).by_hand;
        let Some((unit, index)) = self.every_platoon().find(by_hand) else {
            return;
        };
        for _ in 0..self.men_join_by_hand() {
            let usual = self.units[unit].usual_morale(self.general);
            self.units[unit].man_joins(index, usual);
        }
        let because = self.trace.why(Thing::NewMen(who((unit, index))));
        self.platoon_fares((unit, index), &because);
    }

    /// The new men who can join the player's platoon now.
    pub(crate) fn men_join_by_hand(&mut self) -> usize {
        std::mem::take(&mut self.join_by_hand)
    }

    pub fn command(&mut self, command: SectorCommand) {
        self.quiet_until = 0;
        let command = self.land.on_dry_land(command);
        let now = self.steps;
        let has_an_effect = self.ending.is_none() && self.has_an_effect(command);
        match command {
            // Punishing can wait until the day is over.
            SectorCommand::RemoveCommander(unit) => self.punish(unit, Punishment::Removal),
            SectorCommand::ExecuteCommander(unit) => self.punish(unit, Punishment::Execution),
            _ if self.ending.is_some() => {}
            SectorCommand::Order { unit, task } => self.gives(unit, task),
            SectorCommand::OrderBattalion { battalion, task } => {
                self.orders_together(&[battalion], task);
            }
            SectorCommand::OrderRegiment { regiment, task } => {
                let battalions = self.battalions_of(regiment);
                self.orders_together(&battalions, task);
            }
            SectorCommand::Shell(at) => self.shell(at),
            SectorCommand::AskAFort(at) => self.asks_a_fort(at),
            SectorCommand::Burn(at) => self.orders_to_burn(at),
            SectorCommand::BuildABunker(at) => self.begins_a_bunker(at),
            SectorCommand::MendFirst(at) => {
                self.convoys.mend_first = Some(at);
                self.decides(Who::General, What::MendsFirst(at));
            }
            _ if !has_an_effect => {}
            SectorCommand::OrderTanks { company, task } => self.orders_tanks(company, task),
            SectorCommand::SendEngineers(unit) => {
                self.units[unit].send_engineers(now);
                let company = Who::Company(unit);
                let id = self.decides(Who::General, What::SendsEngineers(company));
                self.trace.is_because(Thing::Engineers(company), [id]);
            }
            SectorCommand::SendRadio(unit, help) => {
                self.units[unit].send_radio(help, now);
                let company = Who::Company(unit);
                let id = self.decides(Who::General, What::SendsRadio(company, help));
                self.trace.is_because(Thing::Radio(company), [id]);
            }
            SectorCommand::Prioritise(unit, priority) => {
                self.prioritises(unit, priority);
                let id = self.decides(Who::General, What::Prioritises(unit, priority));
                self.trace.is_because(Thing::Priority(unit), [id]);
            }
            SectorCommand::AskForAircraft(mission, at) => self.asks_for_aircraft(mission, at),
            SectorCommand::AskForRelief => self.asks_to_be_relieved(),
            SectorCommand::Surrender if !self.land.setting().can_be_won => {
                self.division_gives_up();
            }
            SectorCommand::Surrender => {
                let what = What::Wins(Side::Soviets, Victory::Surrender);
                let id = self.decides(Who::General, what);
                self.trace.is_because(Thing::Day, [id]);
                self.won = Some((Side::Soviets, Victory::Surrender));
                self.end_the_day();
            }
        }
    }

    /// The battalions of a regiment. After the last regiment comes the group that covers the main line, however
    /// many it has.
    fn battalions_of(&self, regiment: usize) -> Vec<usize> {
        let commanded = self.land.companies() / BATTALION;
        if regiment == self.roll.regiments.len() {
            return (commanded..self.units.len() / BATTALION).collect();
        }
        let first = regiment * REGIMENT;
        (first..commanded.min(first + REGIMENT)).collect()
    }

    pub(crate) fn companies_of(battalion: usize) -> Range<usize> {
        battalion * BATTALION..(battalion + 1) * BATTALION
    }

    pub(crate) fn gives(&mut self, unit: usize, task: Task) {
        self.units[unit].give(task, self.steps, self.general);
        let id = self.decides(Who::General, What::Orders(Who::Company(unit), task));
        self.units[unit].dispatches_mut().newest_order_is(id);
    }

    /// The guns fire once the Staff has passed it on and they are done with what came before. They don't if the
    /// place is too far away.
    fn shell(&mut self, at: Place) {
        if self.guns.shells < Mission::SHELLS || !self.guns_reach(at) {
            return;
        }
        self.guns.shells -= Mission::SHELLS;
        let fired = Mission::SHELLS as f32 * A_SHELL_WEIGHS;
        self.convoys.finns_use(Goods::of(Good::Shells, fired));
        let takes = self.random.pick(crate::dispatches::STAFF_TAKES) as f32;
        let ready_at = self.steps + (takes * self.general.slows_the_staff()) as u64;
        let mut own = self.guns.missions.iter();
        let last = own.rfind(|mission| mission.fort.is_none());
        let free_at = last.map_or(0, |mission| mission.begins_at + Mission::LASTS);
        let begins_at = ready_at.max(free_at);
        self.guns.missions.push(Mission {
            at,
            begins_at,
            fort: None,
        });
        let id = self.decides(Who::General, What::CallsShells(at));
        self.trace.is_because(Thing::Shells(begins_at), [id]);
    }

    /// Nobody is punished twice.
    fn punish(&mut self, unit: usize, punishment: Punishment) {
        if self.units[unit].awaits_a_replacement() {
            return;
        }
        let guilty = self.units[unit].is_guilty();
        let company = Who::Company(unit);
        let id = self.decides(Who::General, What::Punishes(company, punishment));
        self.trace.is_because(Thing::Replacement(company), [id]);
        let before = self.regards();
        for company in &mut self.units {
            company.regard.hears_of_a_punishment(punishment, guilty);
        }
        self.regards_change(&before, &[id]);
        let standing = self.relations.standing;
        self.relations.answers_for(punishment, guilty);
        self.general_is_judged(standing, self.relations.standing, &[id]);
        self.hear_the_commanders();
        if self.units[unit].in_charge.refuses {
            // Those who lead it now do what it was told.
            let because = self.trace.why(Thing::Order(company)).into_iter();
            let because = because.chain([id]);
            let task = self.units[unit].dispatches().order(self.steps).task;
            let id = self.happens(company, What::Obeys(task), because);
            self.trace.is_because(Thing::Order(company), [id]);
            self.company_moves(unit, id);
        }
        self.units[unit].punish_commander(self.steps);
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        if self.ending.is_some() {
            return Vec::new();
        }
        self.steps += 1;
        self.dead.go_on();
        let now = self.steps;
        if now < self.quiet_until {
            return Vec::new();
        }
        for unit in 0..self.units.len() {
            let before = self.before_it_reaches(unit);
            let lines = Lines {
                now,
                cut_wires: &self.cut_wires,
            };
            self.units[unit].receive(lines, &mut self.random);
            if let Some(before) = before {
                self.has_reached(unit, &before);
            }
        }
        self.tanks_receive();
        if now.is_multiple_of(UnitBattle::PIECE) {
            self.move_everyone();
            self.convoys_go_on();
            self.hunt_lone_tanks();
            self.far_shells.clear();
            self.tank_guns_fire();
            self.tanks_fight_tanks();
            self.tank_companies_shell_infantry();
            self.tanks_fire_from_afar();
            self.begin_fights();
            self.fight();
            self.fire_the_guns();
            self.aircraft_go_on();
            self.mend_wires();
            self.rebuild_bunkers();
            self.engineers_go_back();
        }
        if now.is_multiple_of(LOOKS_EVERY) {
            self.look_around();
            self.covering_groups_look_around();
            self.platoons_look_around();
            self.patrols_look_around();
            self.companies_see_each_other();
            self.lead_the_soviets();
            self.take_points();
            self.goes_with_its_men();
            self.fieldworks_go_on();
            self.depots_fall();
            self.runs_the_convoys();
            self.soviets_look_behind_them();
            self.watches_the_weather();
            self.everyone_lives_on_what_they_have();
            self.army.rests(LOOKS_EVERY);
            let units = self.units.iter_mut();
            let back = units.map(|unit| unit.rests(self.steps, LOOKS_EVERY, self.general));
            let back: Vec<_> = back.collect();
            self.everyone_rests(&back);
        }
        self.reports_have_arrived();
        let arriving = self
            .units
            .iter()
            .flat_map(|unit| unit.dispatches().arriving(now));
        let news = arriving.filter(|report| self.is_news(report));
        let mut alerts: Vec<Alert> = news.map(|_| Alert::ReportArrived).collect();
        if self.sky.seen_just_now(now) {
            alerts.push(Alert::ReportArrived);
        }
        alerts.extend(self.sky.takes_the_answer());
        if self.troubles().next().is_some() {
            alerts.push(Alert::TroubleReported);
        }
        if now.is_multiple_of(LOOKS_EVERY) {
            alerts.extend(self.directives_arrive());
        }
        if now.is_multiple_of(UnitBattle::PIECE) {
            self.everyone_is_accounted_for();
            if self.land.setting().can_be_won {
                self.won = self.wins();
            }
        }
        if now.is_multiple_of(DAY) {
            self.count_the_nights();
        }
        if self.won.is_some() || now.is_multiple_of(DAY) {
            self.end_the_day();
            alerts.push(Alert::BattleOver);
        }
        self.quiet_until = self.next_event();
        alerts
    }

    /// Both sides eat, keep warm and fall sick alike.
    pub(crate) fn everyone_lives_on_what_they_have(&mut self) {
        const MINUTES: f32 = 1.0;
        let warmth = self.land.weather_here(self.steps).needs_warmth();
        let (land, works) = (self.land, &self.fieldworks);
        let needs = |at: Point| {
            let is_indoors = works.keeps_warm(land, at);
            warmth * if is_indoors { IN_A_HOUSE } else { 1.0 }
        };
        for unit in &mut self.units {
            let warmth = needs(unit.command_post());
            unit.lives_on_its_stores(MINUTES, warmth, &mut self.random);
            self.convoys.finns_use(unit.stores.counts());
        }
        for group in self.army.groups.iter_mut().filter(|it| it.is_there()) {
            group.lives_on_its_stores(MINUTES, needs(group.at), &mut self.random);
        }
        if self.steps.is_multiple_of(HOUR) {
            self.the_frost_bites();
        }
        self.army.counts_its_goods();
        self.everyone_counts_their_goods();
        self.everyone_suffers();
    }

    /// Tells of every storm and of the ice when they come and go.
    fn watches_the_weather(&mut self) {
        let (land, now) = (self.land, self.steps);
        let was_a_storm = land.weather_here(now - LOOKS_EVERY).is_a_storm();
        let is_a_storm = land.weather_here(now).is_a_storm();
        if is_a_storm != was_a_storm {
            let mut because = self.trace.why(Thing::Day);
            let what = if is_a_storm {
                let groups = self.army.groups.iter().filter(|it| it.is_held_up(now));
                let groups = groups.count();
                let trucks = self.trucks_held_up();
                What::StormBegins { groups, trucks }
            } else {
                because.extend(self.trace.why(Thing::Weather));
                What::StormIsOver
            };
            let storm = self.happens(Who::General, what, because);
            self.trace.is_because(Thing::Weather, [storm]);
        }
        if !now.is_multiple_of(DAY) || land.ground.region.is_none() {
            return;
        }
        let (before, after) = (land.ice(now - 1), land.ice(now));
        for water in Water::ALL {
            let (was, is) = (before.bears(water), after.bears(water));
            let what = match was.cmp(&is) {
                Ordering::Less => What::Freezes(water, is),
                Ordering::Greater => What::Thaws(water, is),
                Ordering::Equal => continue,
            };
            let because = self.trace.why(Thing::Day);
            self.happens(Who::General, what, because);
        }
        self.everyone_plans_again((before, after));
    }

    /// Nobody goes on over ice that has become too thin for them.
    pub(crate) fn everyone_plans_again(&mut self, ice: (Frozen, Frozen)) {
        for unit in &mut self.units {
            unit.platoons.iter_mut().for_each(|it| it.plans_again(ice));
            unit.patrols.iter_mut().for_each(|it| it.plans_again(ice));
        }
        self.army
            .groups
            .iter_mut()
            .for_each(|it| it.plans_again(ice));
        self.trucks_plan_again(ice);
        let ground = &self.land.ground;
        for its in &mut self.tank_companies {
            ground.plans_again(&mut its.way, its.at, Mover::Tanks, ice);
        }
    }

    /// Every hour of deep cold costs the Soviets men.
    fn the_frost_bites(&mut self) {
        const HOURS: f32 = 1.0 / 24.0;
        let part = self.land.weather_here(self.steps).frostbites() * HOURS;
        if part == 0.0 {
            return;
        }
        let because = self.trace.why(Thing::Day);
        for number in 0..self.army.groups.len() {
            let group = &mut self.army.groups[number];
            if !group.is_there() {
                continue;
            }
            let bitten = group.is_frostbitten(part, &mut self.random);
            if bitten > 0 {
                let frost = self.happens(
                    Who::Soviets(number),
                    What::Frostbite(bitten),
                    because.clone(),
                );
                self.group_fares(number, &[frost]);
            }
        }
    }

    /// The Soviets call the attack off once it has gained nothing for long enough.
    fn count_the_nights(&mut self) {
        let holds_all = self.holders.holds_its_majors(Side::Finns);
        self.nights_held = if holds_all { self.nights_held + 1 } else { 0 };
        let can_be_won = self.land.setting().can_be_won;
        if can_be_won && self.won.is_none() && self.nights_held >= CALLED_OFF_AFTER {
            self.won = Some((Side::Finns, Victory::CalledOff));
        }
    }

    pub(crate) fn general_mastery(&self) -> Mastery {
        self.general
    }

    /// How well the Branch General knows their trade, in percent.
    pub fn general_skill(&self) -> u32 {
        self.general.percent()
    }

    /// The same for the leaders of the platoons on both sides, Finns first.
    pub fn leaders_skill(&self) -> (u32, u32) {
        (self.leaders.percent(), self.army.leaders.percent())
    }

    /// How many midnights in a row the Finns have held all their major points.
    pub fn nights_held(&self) -> usize {
        self.nights_held
    }

    pub(crate) fn end_the_day(&mut self) {
        let ending = self.ends();
        let because = self.what_counts();
        let mut id = self.happens(Who::General, What::DayEnds(ending), because);
        if let Some((side, victory)) = self.won.filter(|(_, it)| *it != Victory::Surrender) {
            id = self.happens(Who::General, What::Wins(side, victory), [id]);
        }
        self.trace.is_because(Thing::Day, [id]);
        self.ending = Some(ending);
        self.known_holders = self.holders.clone();
        let lost_today = self.losses() - self.morning.losses;
        let losses = lost_today as f32 / self.morning.standing as f32;
        let verdict = if self.land.setting().can_be_won {
            Relations::judge_general(ending, losses)
        } else {
            let standing = self.is_judged_by_those_above(ending, Relations::are_few(losses));
            let verdict = self.relations.judge_a_division(standing, losses);
            // Then only the player removes a Division General.
            let punishment = verdict.punishment.filter(|_| !self.is_under_the_player);
            Verdict {
                punishment,
                ..verdict
            }
        };
        let (trust, _) = self.on_average(Unit::regard_tomorrow);
        let verdict = Verdict {
            trust: trust - self.relations.trust,
            ..verdict
        };
        self.verdict = Some(verdict);
        let tomorrow = self.relations.after(verdict);
        let day = self.trace.why(Thing::Day);
        self.general_is_judged(self.relations.standing, tomorrow.standing, &day);
    }

    /// The Soviet commander reads what has arrived and decides. Their men write what they see.
    fn lead_the_soviets(&mut self) {
        let now = self.steps;
        if now.is_multiple_of(WRITES_EVERY) {
            let platoons = self.units.iter().flat_map(Unit::platoons);
            let standing = platoons.filter(|platoon| platoon.men > 0);
            let finns = standing.map(|it| (it.at, it.men));
            let finns: Vec<_> = finns.chain(self.beyond.finns.iter().copied()).collect();
            let sight = self.land.sight(now);
            let land = self.land;
            let sees = |from, at| can_see(land, from, at, sight, 1.0);
            self.army.write_reports(now, &finns, sees, &mut self.random);
        }
        let (before, told) = (self.soviets_do(), self.soviets_told());
        let men = self.soviets_count();
        self.army.is_led(now, &self.holders, &mut self.random);
        self.soviets_are_told(&told);
        self.soviets_make_up(&men);
        self.soviets_change(&before, &[]);
    }

    /// Chance for someone outside the sector, which doesn't change what happens inside it.
    pub(crate) fn chance_for_others(&self) -> SeededRandom {
        SeededRandom::new(self.random.clone().pick(1..=u64::MAX))
    }

    /// The next step in which anything can happen, unless someone is told something before.
    fn next_event(&self) -> u64 {
        let next_piece = (self.steps / UnitBattle::PIECE + 1) * UnitBattle::PIECE;
        let events = self.units.iter().map(|unit| unit.next_event(self.steps));
        let tanks = self.tank_companies.iter();
        let tanks = tanks.map(|it| it.dispatches().next_event(self.steps));
        events.chain(tanks).fold(next_piece, u64::min)
    }

    /// Whether a Report that arrives now has to interrupt the Branch General. A company that will do
    /// as it was told doesn't, and neither do enemies who have just been reported.
    fn is_news(&self, report: &Report) -> bool {
        match report.read.claim {
            Claim::Received(Answer::Obey) | Claim::AllQuiet => false,
            Claim::Spotted(sighting) => {
                let reports = self.units.iter().flat_map(|it| it.dispatches().reports());
                let mut earlier = reports.filter(|earlier| {
                    earlier.has_arrived(self.steps - 1)
                        && self.steps < earlier.arrives_at + REPORTED_WITHIN
                });
                !earlier.any(|earlier| {
                    let before = earlier.read.claim.sighting();
                    before.is_some_and(|before| is_known(sighting, before))
                })
            }
            _ => true,
        }
    }

    /// What is wrong at which companies, as Headquarters has just read. Whoever has been in trouble for a while
    /// isn't among them.
    pub fn troubles(&self) -> impl Iterator<Item = (usize, Claim)> {
        let now = self.steps;
        let units = self.units.iter().enumerate();
        units.filter_map(move |(unit, company)| {
            let reports = company.dispatches().reports().iter();
            let mut troubles = reports.filter(|it| it.read.claim.is_trouble());
            let lately = |it: &Report| {
                it.has_arrived(now)
                    && it.arrives_at < now
                    && now < it.arrives_at + TROUBLE_AGAIN_AFTER
            };
            if troubles.clone().any(lately) {
                return None;
            }
            let new = troubles.find(|it| it.has_arrived(now) && it.arrives_at == now)?;
            Some((unit, new.read.claim))
        })
    }

    /// Has a company write a Report.
    pub(crate) fn report(&mut self, unit: usize, claim: Claim, because: &[EventId]) {
        let lines = Lines {
            now: self.steps,
            cut_wires: &self.cut_wires,
        };
        let written = self.units[unit].dispatches().reports().len();
        self.units[unit].report(claim, lines, &mut self.random);
        if self.units[unit].dispatches().reports().len() > written {
            self.has_written(unit, written, because);
        }
    }

    fn move_everyone(&mut self) {
        let seconds = UnitBattle::SECONDS as f32;
        self.move_the_finns(seconds);
        self.move_the_tank_companies(seconds);
        self.move_the_soviets(seconds);
    }

    pub(crate) fn move_the_finns(&mut self, seconds: f32) {
        for index in 0..self.units.len() {
            self.may_go_back(index);
            let waits = self.wait_for_the_others(index);
            for (platoon, waits) in self.units[index].platoons.iter_mut().zip(waits) {
                if platoon.is_on_the_way() && !waits {
                    platoon.moves(
                        self.steps,
                        seconds * self.holders.haste(Side::Finns, platoon.at),
                    );
                }
                platoon.digs(UnitBattle::PIECE);
                if !platoon.by_hand {
                    let fights = platoon.is_fighting();
                    platoon.gunners.go_on(platoon.men, fights, seconds);
                }
            }
            self.may_arrive(index);
            let haste = |at| seconds * self.holders.haste(Side::Finns, at);
            for patrol in self.units[index].patrols_go_on(self.steps, haste) {
                self.patrol_is_back(index, &patrol);
                let because = self.trace.why(Thing::Patrol(index));
                self.company_fares(index, &because);
            }
            if self.units[index].misses_a_patrol(self.steps) {
                let because = self.trace.why(Thing::Patrol(index));
                self.report(index, Claim::PatrolMissing, &because);
            }
        }
    }

    /// A company goes back when it is told to, or when it has had enough.
    fn may_go_back(&mut self, index: usize) {
        let stance = self.units[index].stance;
        let gives_up = self.units[index].may_withdraw(self.steps);
        if !gives_up && self.units[index].stance == stance {
            return;
        }
        let company = Who::Company(index);
        let why = [Thing::Order(company), Thing::Losses(index)];
        let why = self
            .trace
            .why_all(why.into_iter().take(1 + usize::from(gives_up)));
        let what = What::Withdraws {
            is_ordered: !gives_up,
        };
        let id = self.happens(company, what, why);
        self.company_moves(index, id);
        if gives_up {
            self.trace.is_also_because(Thing::Deeds(company), id);
            self.report(index, Claim::Withdrawing, &[id]);
        }
    }

    /// A company that was on its way takes up its positions, or is thrown back.
    fn may_arrive(&mut self, index: usize) {
        let was_expected = self.units[index].is_expected;
        let is_in_position = self.units[index].takes_up_positions();
        if !was_expected || self.units[index].is_expected {
            return;
        }
        let company = Who::Company(index);
        let post = self.trace.why(Thing::Post(company));
        if is_in_position {
            let arrival = self.happens(company, What::Arrives, post);
            self.report(index, Claim::InPosition, &[arrival]);
        } else {
            self.stops_on_the_way(index, post);
        }
    }

    /// Which platoons of a company that attacks stop close to the enemy until the others are there.
    fn wait_for_the_others(&self, unit: usize) -> [bool; PLATOONS] {
        let company = &self.units[unit];
        std::array::from_fn(|index| {
            let platoon = &company.platoons[index];
            company.attacks(index)
                && platoon.can_attack()
                && !company.attacks_together(index)
                && self.soviets_within(WAITS_WITHIN, platoon.at)
        })
    }

    fn patrol_is_back(&mut self, unit: usize, patrol: &Patrol) {
        let because = self.trace.why(Thing::Patrol(unit));
        if patrol.has_raided() {
            self.report(unit, Claim::PatrolRaided, &because);
        }
        for &enemies in patrol.seen() {
            let estimate = self.estimate(enemies, self.units[unit].care() * FROM_CLOSE_BY);
            self.report(unit, Claim::PatrolSaw(estimate), &because);
        }
        if patrol.seen().is_empty() {
            self.report(unit, Claim::PatrolSawNobody, &because);
        }
    }

    /// Patrols look for enemies, keep away from them, and are sometimes caught.
    fn patrols_look_around(&mut self) {
        let sight = self.land.sight(self.steps);
        for unit in 0..self.units.len() {
            let company = self.units[unit].command_post();
            let hides = (1.0 + FINNS_ARE_BETTER_BY) * grown(self.units[unit].experience());
            for index in 0..self.units[unit].patrols.len() {
                let patrol = &self.units[unit].patrols[index];
                let from = patrol.at();
                let there = self.army.groups.iter().chain(&self.beyond.soviets);
                let there = there.filter(|group| group.is_there());
                let seen = (patrol.men() > 0)
                    .then(|| self.bodies(|group| sees(from, group, sight, SEES_FARTHER)));
                let nearest = there.map(|group| group.at.distance(from));
                let nearest = nearest.fold(f32::INFINITY, f32::min);
                let patrol = &mut self.units[unit].patrols[index];
                patrol.sees(seen.unwrap_or_default());
                let men = patrol.men();
                let groups = self.army.groups.iter_mut().enumerate();
                let groups = groups.filter(|(_, group)| group.rests());
                let camp = groups.min_by(|(_, a), (_, b)| {
                    let away = |group: &Group| group.at.distance(from);
                    away(a).total_cmp(&away(b))
                });
                let mut raided = None;
                if let Some((number, camp)) = camp {
                    let away = camp.at.distance(from);
                    if let Some(fallen) = patrol.raids(away, self.steps, company, &mut self.random)
                    {
                        camp.has_left(camp.men - fallen.min(camp.men), camp.tanks);
                        camp.morale.is_raided();
                        raided = Some(number);
                    }
                }
                patrol.keeps_away(nearest, self.steps, company);
                patrol.may_be_caught(nearest, self.steps, hides, company, &mut self.random);
                let lost = men - patrol.men();
                if raided.is_some() || lost > 0 {
                    self.patrol_meets_them(unit, from, raided, lost);
                }
            }
        }
    }

    fn move_the_soviets(&mut self, seconds: f32) {
        let finns = self.around_the_finns();
        for index in 0..self.army.groups.len() {
            let group = &mut self.army.groups[index];
            group.gunners.go_on(group.men, group.fights, seconds);
            let group = &self.army.groups[index];
            if !group.is_there() || group.fights {
                continue;
            }
            // Guards far behind the front have nobody to meet.
            let is_close = finns.is_some_and(|it| it.is_within(FIGHTS_WITHIN, group.at));
            // Tanks drive past any infantry.
            let may_meet = group.doing == Doing::Attacking || is_close;
            let meets = if may_meet && group.attacks() && !group.is_only_tanks() {
                self.meets(index)
            } else {
                Meets::Nobody
            };
            let fights_tanks = group.is_only_tanks()
                && !group.is_retreating()
                && self.finnish_tanks_before(index).is_some();
            let group = &self.army.groups[index];
            let (was_at, before) = (group.at, group.moves());
            let slowed = self.are_the_roads_mined(index);
            let alone = self.do_tanks_go_on_alone(index);
            let there = self.army.groups.len();
            let group = &mut self.army.groups[index];
            let haste = |at| self.holders.haste(Side::Soviets, at) * slowed;
            match meets {
                Meets::Finns(at) => group.close_in(at, self.steps, seconds * haste(was_at)),
                Meets::ALineThatFights if !alone => {}
                Meets::ALineThatFights => {
                    let tanks = group.sends_its_tanks_on(self.steps);
                    self.army.groups.extend(tanks);
                }
                // Its men have their hands full where they are.
                Meets::Nobody if group.is_busy => {}
                Meets::Nobody if group.has_to_wait(self.steps) => {}
                // Only other tanks stop them.
                Meets::Nobody if fights_tanks => {}
                Meets::Nobody => {
                    group.go_on(self.steps, seconds * haste(was_at), &mut self.random);
                }
            }
            let group = &mut self.army.groups[index];
            group.digging.goes_on(group.at == was_at, UnitBattle::PIECE);
            if self.army.groups.len() > there {
                self.tanks_go_on(index, &[]);
            }
            self.group_changes(index, before, &[]);
            let driven = was_at.distance(self.army.groups[index].at);
            self.soviet_tanks_break_down(index, driven);
        }
    }

    /// The part of the map that Finnish platoons are on, if there are any.
    fn around_the_finns(&self) -> Option<Around> {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        Around::all(platoons.filter(|it| it.men > 0).map(|it| it.at))
    }

    /// Lone tanks see little, so whoever they drive over can get close and destroy them.
    fn hunt_lone_tanks(&mut self) {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let hunters = platoons.filter(|it| it.men > 0 && !it.is_fighting() && !it.flees);
        let hunters: Vec<Point> = hunters.map(|platoon| platoon.at).collect();
        let mut hunted = Vec::new();
        let groups = self.army.groups.iter_mut().enumerate();
        for (number, group) in groups.filter(|(_, group)| group.is_only_tanks() && !group.fights) {
            if hunters
                .iter()
                .any(|at| at.distance(group.at) <= SEES_ALONE_WITHIN)
            {
                let chance = LONE_TANK_DESTROYED * Footing::of_tanks(group.land, group.at).hit;
                group.tanks -= hits(group.tanks as f32, chance, &mut self.random);
                hunted.push((number, group.at));
            }
        }
        for (number, at) in hunted {
            let because = self.finns_who_meet(number, at);
            self.group_fares(number, &because);
        }
    }

    /// Whom this group has to deal with before it can go on.
    fn meets(&self, group: usize) -> Meets {
        if let Some(near) = self.nearest_finns(group) {
            return Meets::Finns(near);
        }
        let group = &self.army.groups[group];
        let from = group.at;
        let ahead = |at: Point| self.land.seen_from(from, at).1;
        if group.doing != Doing::Attacking || ahead(group.aim.target.into()) <= 0.0 {
            return Meets::Nobody;
        }
        let units = self.units.iter();
        let units = units.filter(|unit| unit.stance != Stance::Withdrawing);
        let line = units.flat_map(Unit::platoons).filter(|platoon| {
            ahead(platoon.at) <= FURTHEST_SHOT
                && platoon.at.distance(from) <= HOLDS_THE_LINE_WITHIN
                && platoon.holds_a_line()
        });
        let line: Vec<&Platoon> = line.collect();
        let free = line.iter().filter(|platoon| !platoon.is_fighting());
        let away = |at: &Point| at.distance(from);
        let nearest = free
            .map(|platoon| platoon.at)
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        match nearest {
            Some(at) => Meets::Finns(at),
            None if line.is_empty() => Meets::Nobody,
            None => Meets::ALineThatFights,
        }
    }

    /// Finns whom this group can go for.
    fn nearest_finns(&self, group: usize) -> Option<Point> {
        let from = self.army.groups[group].at;
        let stays = self.army.groups[group].doing == Doing::Holding;
        let near = self.units.iter().flat_map(move |unit| {
            let within = if unit.stance == Stance::Withdrawing {
                CATCHES_WITHIN
            } else {
                FIGHTS_WITHIN
            };
            // Whoever holds a place doesn't leave it to meet an attack.
            let attacks = move |index: usize| stays && unit.attacks(index);
            let free = unit
                .platoons
                .iter()
                .enumerate()
                .filter(move |(_, platoon)| platoon.at.is_within(within, from))
                .filter(move |(index, platoon)| !(attacks(*index) && platoon.can_attack()))
                .map(|(_, platoon)| platoon)
                .filter(|platoon| platoon.men > 0 && !platoon.is_fighting() && !platoon.gets_away())
                .filter(move |platoon| !(stays && platoon.by_hand && !platoon.is_entrenched()));
            free.map(|platoon| platoon.at)
        });
        near.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    fn begin_fights(&mut self) {
        let groups = self.army.groups.iter();
        let free = groups.filter(|group| group.is_there() && !group.fights);
        let finns = self.around_the_finns();
        let is_close = |at: &Point| finns.is_some_and(|it| it.is_within(FIGHTS_WITHIN, *at));
        let free: Vec<Point> = free.map(|group| group.at).filter(is_close).collect();
        if free.is_empty() {
            return;
        }
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let company = &self.units[unit];
                let platoon = &company.platoons[index];
                if !free
                    .iter()
                    .any(|at| platoon.at.is_within(FIGHTS_WITHIN, *at))
                {
                    continue;
                }
                if platoon.men == 0 || platoon.is_fighting() || platoon.gets_away() {
                    continue;
                }
                let from = platoon.at;
                let near = |group: &Group| from.distance(group.at);
                let free = (0..self.army.groups.len()).filter(|index| {
                    let group = &self.army.groups[*index];
                    group.is_there() && !group.fights
                });
                let nearest = |within: f32, wanted: fn(&Group) -> bool| {
                    free.clone()
                        .filter(|index| wanted(&self.army.groups[*index]))
                        .filter(|index| near(&self.army.groups[*index]) <= within)
                        .min_by(|a, b| {
                            near(&self.army.groups[*a]).total_cmp(&near(&self.army.groups[*b]))
                        })
                };
                if platoon.by_hand {
                    // Whoever holds a place only leaves it for Finns who hold one too.
                    let attacks: fn(&Group) -> bool = if platoon.is_entrenched() {
                        |it| it.attacks() && it.men > 0
                    } else {
                        |it| it.doing == Doing::Attacking && it.men > 0
                    };
                    let stays = |it: &Group| it.men > 0 && !it.is_retreating();
                    // Those who shoot already are met from further off, unless the platoon has a trench.
                    let comes_out: fn(&Group) -> bool = if platoon.is_entrenched() {
                        |_| false
                    } else {
                        |it| it.men > 0 && it.is_busy && !it.is_retreating()
                    };
                    if let Some(attacker) = nearest(FURTHEST_SHOT, attacks) {
                        self.defend(unit, index, attacker);
                    } else if let Some(group) =
                        nearest(FURTHEST_SHOT, stays).or_else(|| nearest(FIGHTS_WITHIN, comes_out))
                    {
                        let group_met = &mut self.army.groups[group];
                        group_met.fights = true;
                        let soviets = group_met.as_attackers();
                        self.units[unit].platoons[index].meets_by_hand(group, soviets);
                        self.fight_begins((unit, index), group, What::Attacks(group));
                    }
                    continue;
                }
                let goes_at_them = company.attacks(index) && platoon.can_attack();
                // Whoever holds a place lets an attack come.
                let comes: fn(&Group) -> bool = if goes_at_them {
                    |it| it.doing == Doing::Attacking && !it.is_only_tanks()
                } else {
                    |it| it.attacks() && !it.is_only_tanks()
                };
                let attacker = nearest(FURTHEST_SHOT, comes);
                let goes_at_them = goes_at_them && company.attacks_together(index);
                if let Some(attacker) = attacker {
                    self.defend(unit, index, attacker);
                } else if goes_at_them && let Some(target) = nearest(FIGHTS_WITHIN, |_| true) {
                    let sight = self.land.sight(self.steps);
                    let seen_from = sight.of(FURTHEST_SHOT);
                    let group = &mut self.army.groups[target];
                    group.fights = true;
                    let (defenders, at) = (group.as_attackers(), group.at);
                    let platoon = &mut self.units[unit].platoons[index];
                    let experience = platoon.experience();
                    let drill = self.leaders.finnish_drill(experience, &mut self.random);
                    platoon.attacks(target, defenders, at, seen_from, drill);
                    self.fight_begins((unit, index), target, What::Attacks(target));
                }
            }
        }
    }

    /// This platoon is attacked where it is.
    fn defend(&mut self, unit: usize, index: usize, attacker: usize) {
        let by_hand = self.units[unit].platoons[index].by_hand;
        let tactics = self.army.tactics;
        if tactics.masses && !by_hand {
            let before = self.soviets_count();
            self.army.joins_up(attacker);
            self.soviets_join(attacker, &before);
        }
        let in_reach = self.soviet_guns_reach(self.units[unit].platoons[index].at);
        let group = &mut self.army.groups[attacker];
        group.fights = true;
        let barrage = in_reach
            && std::mem::take(&mut group.has_a_barrage)
            && self.convoys.fires_a_barrage(SHELLS_BEFORE_AN_ATTACK);
        let experience = group.morale.experience();
        let does = (self.army.leaders).soviet_drill(experience, &mut self.random);
        let soviets = Attackers {
            behind_tanks: tactics.keeps_tanks_with_infantry && group.tanks > 0,
            drill: SovietDrill {
                follows_the_barrage: does.follows_the_barrage && barrage,
                ..does
            },
            ..group.as_attackers()
        };
        let bunkers = self.bunkers_for(&self.units[unit].platoons[index]);
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        let before = platoon.men;
        let experience = platoon.experience();
        let drill = self.leaders.finnish_drill(experience, &mut self.random);
        platoon.is_attacked_by(attacker, soviets, bunkers, barrage, drill, &mut self.random);
        let fallen = before - platoon.men;
        platoon.morale.loses(fallen, before);
        let what = What::IsAttacked {
            by: attacker,
            barrage,
        };
        let began = self.fight_begins((unit, index), attacker, what);
        if barrage {
            let at = self.units[unit].platoons[index].at;
            self.shells_set_fire_to(at, SHELLED_WITHIN, began);
        }
        self.platoon_fares((unit, index), &[began]);
        let company = &mut self.units[unit];
        if company.loses(index, (fallen, before), &mut self.random) {
            self.a_radio_man_falls(unit);
        }
        self.falls((unit, index), fallen);
        let company = &mut self.units[unit];
        if company.stance == Stance::Withdrawing {
            company.platoons[index].breaks_off(self.steps);
        }
        // The player's platoon has a wire of its own.
        let Some(telephone) = company.telephone().filter(|_| !by_hand) else {
            return;
        };
        let holds = self.cut_wires[telephone].is_none();
        if barrage && holds && self.random.chance(WIRE_CUT) {
            self.cut_wires[telephone] = Some(0);
            let company = &mut self.units[unit];
            company.wire_is_cut(self.steps);
            let has_engineers = company.has_engineers;
            let cut = self.happens(Who::Company(unit), What::WireIsCut, [began]);
            self.trace.is_because(Thing::Wire(telephone), [cut]);
            if !has_engineers {
                self.report(unit, Claim::NeedEngineers, &[cut]);
            }
        }
    }

    /// The bunkers around this platoon that still stand and that no other platoon is fighting from.
    fn bunkers_for(&self, platoon: &Platoon) -> usize {
        if !platoon.is_entrenched() {
            return 0;
        }
        let near = |at: Point| at.distance(platoon.at) < PART_OF_A_TRENCH;
        let others = self.units.iter().flat_map(Unit::platoons);
        let used = others.filter(|other| near(other.at)).map(|other| {
            let fight = other.fight.as_ref();
            fight.map_or(0, Fight::bunkers)
        });
        BUNKERS.saturating_sub(self.bunkers_lost_at(platoon.at) + used.sum::<usize>())
    }

    /// Men of a platoon have fallen where it is now. The player's own fall man by man.
    pub(crate) fn falls(&mut self, which: (usize, usize), fallen: usize) {
        let platoon = self.platoon(which);
        if fallen > 0 && !platoon.by_hand && !platoon.is_watched() {
            let left = self.formation_of(which);
            self.dead.fell(&left, fallen);
        }
    }

    /// One man of a platoon that nobody attacks has fallen here.
    pub(crate) fn finn_falls(
        &mut self,
        (unit, index): (usize, usize),
        fell: (Person, Point),
        because: &[EventId],
    ) {
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        let before = platoon.men;
        if before == 0 {
            return;
        }
        platoon.men -= 1;
        platoon.morale.loses(1, before);
        let had_the_radio = company.loses(index, (1, before), &mut self.random);
        self.dead.lie_at(Side::Finns, [fell]);
        self.platoon_fares((unit, index), because);
        if had_the_radio {
            self.a_radio_man_falls(unit);
        }
    }

    /// The man in this place among those who are left of a group has fallen here.
    pub(crate) fn soviet_falls(
        &mut self,
        group: usize,
        man: usize,
        (person, at): (Person, Point),
        because: &[EventId],
    ) {
        if man < self.army.groups[group].men {
            let hit = self.formation_of_soviets(group).hit(man);
            self.is_shot(Hit { at, ..hit }, person, because);
        }
    }

    /// Whether the men of this group have enemies close to them, so that it stays where it is.
    pub(crate) fn is_busy(&mut self, group: usize, is_busy: bool) {
        self.army.groups[group].is_busy = is_busy;
    }

    /// The machine gunners of these men know as much as they do in this battle, where they are real.
    pub(crate) fn gunners_know(&mut self, who: Who, battle: &Battle) {
        let (gunners, men, is_its): (_, _, fn(Role) -> bool) = match who {
            Who::Soviets(group) => {
                let its = &mut self.army.groups[group];
                (&mut its.gunners, its.men, Role::is_soviet)
            }
            Who::Platoon(unit, index) => {
                let its = &mut self.units[unit].platoons[index];
                (&mut its.gunners, its.men, Role::is_in_the_platoon)
            }
            _ => return,
        };
        if let Some(craft) = battle.craft_of_gunners(is_its) {
            // Whoever has just fallen here is no loss to them any more once the sector hears of him.
            let stand = battle.count(|man| is_its(man.role) && !man.fallen);
            gunners.are_as_good_as(craft, men.min(stand));
        }
    }

    /// Finns have destroyed so many tanks of this group.
    pub(crate) fn tanks_are_lost(&mut self, group: usize, lost: usize, because: &[EventId]) {
        let its = &mut self.army.groups[group];
        its.tanks -= lost.min(its.tanks);
        self.group_fares(group, because);
    }

    /// Whoever fell in his place in the ranks was still on his way there.
    pub(crate) fn fell_there(
        &mut self,
        who: (Side, usize),
        place: usize,
        person: Person,
        there: Point,
    ) -> bool {
        self.dead.fell_there(who, place, person, there)
    }

    /// The same for someone who was joining another group.
    pub(crate) fn fell_on_his_way(&mut self, side: Side, person: Person, there: Point) -> bool {
        self.dead.fell_on_his_way(side, person, there)
    }

    pub(crate) fn soviets_fall(&mut self, group: usize, fallen: usize) {
        if fallen > 0 {
            let left = self.formation_of_soviets(group);
            self.dead.fell(&left, fallen);
        }
    }

    pub(crate) fn wrecks(&self) -> &[Wreck] {
        self.dead.wrecks()
    }

    pub(crate) fn dead_mut(&mut self) -> &mut TheDead {
        &mut self.dead
    }

    /// Whoever fell today and hasn't been buried, outside the player's own fight.
    pub(crate) fn dead(&self) -> &[Dead] {
        self.dead.all()
    }

    pub(crate) fn any_finn_sees(&self, at: Point) -> bool {
        let sight = self.land.sight(self.steps);
        let mut platoons = self.units.iter().flat_map(Unit::platoons);
        let sees = |from| can_see(self.land, from, at, sight, 1.0);
        platoons.any(|it| it.men > 0 && sees(it.at))
            || self.beyond.finns.iter().any(|(finns, _)| sees(*finns))
    }

    /// How many of the bunkers around here don't stand. A trench that was dug in the field never had any.
    pub(crate) fn bunkers_lost_at(&self, line: Point) -> usize {
        if self.land.ground.region.is_some() && Isthmus::get().is_field_trench(line) {
            return BUNKERS.saturating_sub(self.fieldworks.bunkers_built_at(line));
        }
        let near = |(at, _): &&(Point, usize)| at.distance(line) < PART_OF_A_TRENCH;
        let lost = self.lost_bunkers.iter().filter(near);
        let lost: usize = lost.map(|(_, lost)| lost).sum();
        lost.saturating_sub(self.fieldworks.bunkers_built_at(line))
    }

    /// Around this platoon, this many bunkers are destroyed.
    fn bunkers_fall(
        &mut self,
        which: (usize, usize),
        destroyed: usize,
        because: &mut Vec<EventId>,
    ) {
        if destroyed > 0 {
            self.lost_bunkers.push((self.platoon(which).at, destroyed));
        }
        for _ in 0..destroyed {
            let lost = self.happens(who(which), What::BunkerIsLost, because.clone());
            self.trace.is_also_because(Thing::Fight(who(which)), lost);
            because.push(lost);
        }
    }

    /// One piece of every fight.
    fn fight(&mut self) {
        let now = self.steps;
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let fear = self.units[unit].regard.fear;
                let platoon = &mut self.units[unit].platoons[index];
                let before = platoon.men;
                let Some(fight) = &platoon.fight else {
                    continue;
                };
                let group = fight.group;
                let bunkers = fight.bunkers();
                let fire = self.fire_of((unit, index));
                let gunners = self.army.groups[group].gunners.fire();
                let platoon = &mut self.units[unit].platoons[index];
                let does = Odds {
                    ours: fire.ours * platoon.gunners.fire(),
                    theirs: fire.theirs * gunners,
                };
                let outcome = platoon.fights_on(now, does, &mut self.random);
                let fight = platoon.fight.as_ref().expect("it was fighting");
                let (our_rounds, their_rounds) = fight.rounds_fired(platoon.men);
                let (ours, theirs) = (our_rounds * fire.ours, their_rounds * fire.theirs);
                self.rounds_are_fired((unit, index), group, ours, theirs);
                let platoon = &mut self.units[unit].platoons[index];
                let fight = platoon.fight.as_ref().expect("it was fighting");
                let (men, tanks) = fight.soviets_left();
                let fallen = before - platoon.men;
                let destroyed = bunkers - fight.bunkers();
                let mut because = self.fight_of((unit, index), group);
                self.bunkers_fall((unit, index), destroyed, &mut because);
                let platoon = &mut self.units[unit].platoons[index];
                let fight = platoon.fight.as_ref().expect("it was fighting");
                let soviets_fallen = self.army.groups[group].men - men;
                self.army.groups[group].has_left(men, tanks);
                platoon.morale.loses(fallen, before);
                let watched = fight.watched();
                self.platoon_fares((unit, index), &because);
                self.group_fares(group, &because);
                if tanks > 0 {
                    self.tanks_frighten((unit, index), group);
                }
                let platoon = &mut self.units[unit].platoons[index];
                let runs = if platoon.by_hand {
                    None
                } else if let Some(watched) = watched {
                    watched.flees.then_some(Runs::Everyone)
                } else {
                    platoon.morale.breaks(fear, &mut self.random)
                };
                if let Some(Runs::Men(men)) = runs {
                    platoon.men_run(men);
                    self.men_run((unit, index), men);
                }
                let platoon = &self.units[unit].platoons[index];
                let is_empty = platoon.men == 0 && before > fallen;
                if self.units[unit].loses(index, (fallen, before), &mut self.random) {
                    self.a_radio_man_falls(unit);
                }
                self.falls((unit, index), fallen);
                if !self.platoon((unit, index)).by_hand && watched.is_none() {
                    self.soviets_fall(group, soviets_fallen);
                }
                if let Some(outcome) = outcome {
                    self.end_fight(unit, index, group, outcome);
                } else if runs == Some(Runs::Everyone) || is_empty {
                    self.platoon_flees(unit, index);
                }
            }
        }
    }

    fn end_fight(&mut self, unit: usize, index: usize, group: usize, outcome: Outcome) {
        self.quiet_until = 0;
        let stance = self.units[unit].stance;
        let is_attacking = self.units[unit].attacks(index);
        let platoon = &self.units[unit].platoons[index];
        let fight = platoon.fight.as_ref().expect("it was fighting");
        // Whoever fails to take its position back has lost it.
        let outcome = if outcome == Outcome::LetGo && fight.is_an_attack() && !is_attacking {
            Outcome::Overrun
        } else {
            outcome
        };
        // The player decides that for themselves.
        if outcome == Outcome::Overrun
            && !platoon.by_hand
            && !platoon.is_manual
            && stance != Stance::Withdrawing
            && !self.is_cut_off(platoon.at)
        {
            let defenders = self.army.groups[group].as_attackers();
            if self.units[unit].platoons[index].strikes_back(defenders, self.steps) {
                self.fight_ends((unit, index), group, FightResult::StrikesBack);
                return;
            }
        }
        let platoon = &self.units[unit].platoons[index];
        let losses = platoon.lost_in_the_fight();
        let fight = platoon.fight.as_ref().expect("it was fighting");
        let their_losses = self.lost_by_the_soviets(fight);
        let gives_up = match outcome {
            Outcome::Won => self.is_group_cut_off(group),
            Outcome::Overrun => self.is_cut_off(platoon.at),
            Outcome::LetGo => false,
        };
        let had_infantry = fight.soviets().men > 0;
        let result = match outcome {
            Outcome::Won => FightResult::Won,
            Outcome::Overrun => FightResult::Overrun,
            Outcome::LetGo => FightResult::BrokeOff,
        };
        let ended = self.fight_ends((unit, index), group, result);
        let before = self.soviets_do();
        let number = group;
        let alone = self.do_tanks_go_on_alone(number);
        let group = &mut self.army.groups[number];
        group.fights = false;
        let tanks = if alone
            && outcome == Outcome::Won
            && had_infantry
            && group.doing == Doing::Attacking
        {
            group.sends_its_tanks_on(self.steps)
        } else {
            None
        };
        match outcome {
            Outcome::Won if gives_up => {
                let men = group.surrenders();
                self.army.prisoners += men;
                self.soviets_give_up(number, men, &[ended]);
            }
            Outcome::Won => {
                let away = self.army.commander.away_from_the_base(group.at);
                self.army.commander.is_beaten_back(
                    self.steps,
                    group.sender(away),
                    group.at,
                    &mut self.random,
                );
                group.morale.is_overrun(their_losses);
                group.retreats(self.steps);
            }
            Outcome::Overrun | Outcome::LetGo => group.morale.wins(their_losses),
        }
        let has_tanks = tanks.is_some();
        self.army.groups.extend(tanks);
        if has_tanks {
            self.tanks_go_on(number, &[ended]);
        }
        self.soviets_change(&before, &[ended]);
        self.group_fares(number, &[ended]);
        let company = &mut self.units[unit];
        let is_withdrawing = company.stance == Stance::Withdrawing;
        let platoon = &mut company.platoons[index];
        platoon.fight = None;
        match outcome {
            Outcome::Won => platoon.morale.wins(losses),
            Outcome::Overrun => platoon.morale.is_overrun(losses),
            Outcome::LetGo => platoon.morale.learns(an_attack_teaches(losses)),
        }
        platoon.got_away = outcome == Outcome::LetGo && is_withdrawing;
        let is_beaten_back = outcome == Outcome::LetGo && is_attacking;
        let mut because = vec![ended];
        if outcome == Outcome::Overrun && gives_up {
            let men = platoon.surrenders();
            company.prisoners += men;
            let gave_up = What::Surrenders(men);
            because.push(
                self.trace
                    .happens(self.steps, who((unit, index)), gave_up, [ended]),
            );
        } else if outcome == Outcome::Overrun || is_beaten_back {
            company.throws_back(index, RUNS, self.steps);
        }
        if !company.is_fighting() {
            company.has_fought();
        }
        if outcome == Outcome::Overrun || is_beaten_back {
            self.trace
                .is_because(Thing::Post(who((unit, index))), [ended]);
        }
        self.platoon_fares((unit, index), &because);
        let company = &self.units[unit];
        if outcome == Outcome::Overrun && gives_up {
            self.report(unit, Claim::Surrendered, &because);
        } else if outcome == Outcome::Overrun {
            self.report(unit, Claim::BrokenThrough, &because);
        } else if is_beaten_back {
            self.report(unit, Claim::AttackFailed, &because);
        } else if !is_withdrawing && !company.is_fighting() {
            let claim = company.claim_after_an_attack();
            because.extend(self.trace.why(Thing::Losses(unit)));
            self.report(unit, claim, &because);
        }
    }

    /// A platoon breaks off whatever fight it is in.
    pub(crate) fn stops_fighting(&mut self, (unit, index): (usize, usize)) {
        if let Some(fight) = &self.platoon((unit, index)).fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            let because = self.fight_of((unit, index), group);
            self.group_fares(group, &because);
            self.end_fight(unit, index, group, Outcome::LetGo);
        }
    }

    /// Finns here with Soviets between them and their rear.
    fn is_cut_off(&self, at: Point) -> bool {
        let groups = self.army.groups.iter().chain(&self.beyond.soviets);
        let soviets = groups.filter(|it| it.is_there() && !it.is_retreating() && it.men > 0);
        is_cut_off(soviets.map(|group| self.land.seen_from(at, group.at)))
    }

    fn is_group_cut_off(&self, group: usize) -> bool {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let finns = platoons.filter(|platoon| platoon.men > 0 && !platoon.flees);
        let at = self.army.groups[group].at;
        let beyond = self.beyond.finns.iter().map(|(at, _)| *at);
        is_cut_off(finns.map(|platoon| platoon.at).chain(beyond).map(|finn| {
            let (right, back) = self.land.seen_from(at, finn);
            (-right, -back)
        }))
    }

    /// The part of the group that this fight has cost so far, from 0 to 1.
    fn lost_by_the_soviets(&self, fight: &Fight) -> f32 {
        let before = fight.soviets().men.max(1) as f32;
        1.0 - self.army.groups[fight.group].men as f32 / before
    }

    /// A fight ends because the platoon breaks. Both sides learn from it as from any other.
    fn learn_from_a_lost_fight(&mut self, unit: usize, index: usize) {
        let platoon = &self.units[unit].platoons[index];
        let Some(fight) = &platoon.fight else {
            return;
        };
        let (losses, their_losses) = (platoon.lost_in_the_fight(), self.lost_by_the_soviets(fight));
        let group = &mut self.army.groups[fight.group];
        group.fights = false;
        group.morale.learns(an_attack_teaches(their_losses));
        let company = &mut self.units[unit];
        let platoon = &mut company.platoons[index];
        platoon.morale.learns(an_attack_teaches(losses));
        platoon.fight = None;
        if !company.is_fighting() {
            company.has_fought();
        }
    }

    /// A platoon runs, or gives up if there is nowhere to run. Returns which of them happened.
    fn runs_or_gives_up(&mut self, unit: usize, index: usize, because: &[EventId]) -> EventId {
        let platoon = who((unit, index));
        let mut why = self.fear_of(unit);
        why.extend_from_slice(because);
        why.extend(
            self.trace
                .why_all([Thing::Nerves(platoon), Thing::Fight(platoon)]),
        );
        self.trace.is_over(Thing::Fight(platoon));
        self.learn_from_a_lost_fight(unit, index);
        let company = &self.units[unit];
        let gives_up = self.is_cut_off(company.platoons[index].at);
        let company = &mut self.units[unit];
        let what = if gives_up {
            let men = company.platoons[index].surrenders();
            company.prisoners += men;
            What::Surrenders(men)
        } else {
            company.platoons[index].flees = true;
            company.platoons[index].runs(RUNS, self.steps);
            What::Runs
        };
        let id = self.happens(platoon, what, why);
        self.trace.is_because(Thing::Post(platoon), [id]);
        self.trace.is_because(Thing::Running(platoon), [id]);
        self.platoon_fares((unit, index), &[id]);
        id
    }

    /// A platoon runs, which frightens the others in its company. Once most of them have run, the
    /// whole company does.
    fn platoon_flees(&mut self, unit: usize, index: usize) {
        let mut ran = vec![self.runs_or_gives_up(unit, index, &[])];
        let company = &mut self.units[unit];
        for platoon in &mut company.platoons {
            platoon.morale.sees_others_run();
        }
        self.company_fares(unit, &ran);
        let company = &mut self.units[unit];
        if company.breaks() {
            for other in 0..PLATOONS {
                let platoon = &self.units[unit].platoons[other];
                if platoon.men == 0 || platoon.flees || platoon.by_hand {
                    continue;
                }
                let first = ran[0];
                ran.push(self.runs_or_gives_up(unit, other, &[first]));
            }
        }
        let mut what = ran.iter().map(|id| self.trace.get(*id).what);
        let gave_up = what.any(|it| matches!(it, What::Surrenders(_)));
        let claim = if gave_up {
            Claim::Surrendered
        } else {
            Claim::MenRan
        };
        self.report(unit, claim, &ran);
    }

    /// A company that sees the enemies the guns are after, and can tell the guns at once, moves the
    /// shells onto them. It never brings them too close to other Finns, nor further than they reach.
    fn correct_the_fire(&mut self, mission: usize) {
        let aim = Point::from(self.guns.missions[mission].at);
        let is_in_reach = self.reach_of(self.guns.missions[mission]);
        let sight = self.land.sight(self.steps);
        let everyone = || self.units.iter().flat_map(Unit::platoons);
        let observers = (0..self.units.len()).filter(|unit| self.carrier(*unit) != Carrier::Runner);
        let observers = observers.flat_map(|unit| self.units[unit].platoons());
        let observers: Vec<Point> = observers
            .filter(|it| it.men > 0 && !it.flees && !it.by_hand)
            .map(|it| it.at)
            .collect();
        let is_safe = |at: Point| {
            let mut finns = everyone().filter(|it| it.men > 0);
            let mut beyond = self.beyond.finns.iter();
            finns.all(|it| it.at.distance(at) > TOO_CLOSE_TO_CORRECT)
                && beyond.all(|(finns, _)| finns.distance(at) > TOO_CLOSE_TO_CORRECT)
        };
        let targets = self.army.groups.iter().filter(|group| {
            group.men > 0
                && !group.fights
                && group.at.distance(aim) <= CORRECTED_WITHIN
                && is_in_reach(group.at)
                && observers
                    .iter()
                    .any(|from| can_see(self.land, *from, group.at, sight, 1.0))
                && is_safe(group.at)
        });
        let distance = |group: &&Group| group.at.distance(aim);
        let nearest = targets.min_by(|a, b| distance(a).total_cmp(&distance(b)));
        if let Some(target) = nearest {
            self.guns.missions[mission].at = target.at.into();
        }
    }

    pub(crate) fn fire_the_guns(&mut self) {
        let now = self.steps;
        let ended = |mission: &Mission| now >= mission.begins_at + Mission::LASTS;
        self.guns.missions.retain(|mission| !ended(mission));
        // Guns can lose their reach after the Order, when the enemy comes close to them or the line moves.
        let missions = std::mem::take(&mut self.guns.missions).into_iter();
        let is_later = |mission: &Mission| mission.begins_at >= now + UnitBattle::PIECE;
        let can = |it: &Mission| is_later(it) || self.reach_of(*it)(it.at.into());
        let left = missions.filter(can).collect();
        self.guns.missions = left;
        for index in 0..self.guns.missions.len() {
            if self.guns.missions[index].is_firing(now) {
                self.fires(index);
            }
        }
    }

    /// One piece of a shelling that someone fires now.
    fn fires(&mut self, index: usize) {
        self.correct_the_fire(index);
        let mission = self.guns.missions[index];
        let fires = self.guns_fire(mission);
        let shells = Falling::from_guns(mission);
        self.fall_on_everyone(shells, fires);
        if self.steps - mission.begins_at < UnitBattle::PIECE {
            self.shells_set_fire_to(shells.middle, shells.reach, fires);
        }
    }

    /// What one piece of a shelling does to everyone around where it is aimed.
    pub(crate) fn fall_on_everyone(&mut self, falling: Falling, fires: EventId) -> Deeds {
        let mut deeds = Deeds::default();
        let lost = self
            .convoys
            .are_shelled(|at| falling.hits(at), &mut self.random);
        for ((side, _), ..) in &lost {
            deeds.to(*side).trucks += 1;
        }
        self.trucks_are_lost(lost, &[fires]);
        let (finns, attackers) = self.fall_on_the_finns(falling, fires);
        deeds.finns.men = finns;
        deeds.soviets.men = attackers + self.fall_on_the_soviets(falling, fires);
        deeds
    }

    /// What one piece of a shelling does to the Finns around where it is aimed, and to whoever fights them. Returns
    /// how many of each fall.
    fn fall_on_the_finns(&mut self, falling: Falling, fires: EventId) -> (usize, usize) {
        let mut attackers = 0;
        let (shells, area) = (falling.shells, falling.area());
        let within = |at| falling.hits(at);
        let chance = |group: &Group| hit_by_shells(group.footing().shells, shells, area);
        let (mut fell, mut hit) = (Vec::new(), Vec::new());
        for (number, unit) in self.units.iter_mut().enumerate() {
            let mut killed_here = [(0, 1); PLATOONS];
            let platoons = unit.platoons.iter_mut().zip(&mut killed_here);
            for (index, (platoon, here)) in platoons.enumerate() {
                if platoon.men > 0 && !platoon.by_hand && within(platoon.at) {
                    let before = platoon.men;
                    let killed = platoon.is_shelled(shells, area, &mut self.random);
                    platoon.morale.loses(killed, before);
                    platoon.morale.is_shelled();
                    *here = (killed, before);
                }
                let enemies = platoon.fight.as_ref().map(|fight| fight.group);
                let enemies = enemies.map(|it| &self.army.groups[it]);
                if let Some(group) = enemies.filter(|group| within(group.at)) {
                    attackers += platoon.shell_its_enemies(chance(group), &mut self.random);
                    hit.push((number, index));
                }
            }
            for (index, killed) in killed_here.into_iter().enumerate() {
                let had_the_radio = unit.loses(index, killed, &mut self.random);
                fell.push(((number, index), killed.0, had_the_radio));
            }
            let fallen: usize = killed_here.iter().map(|(killed, _)| killed).sum();
            if falling.is_ours {
                unit.hit_by_our_guns += fallen;
                self.guns.finns_hit += fallen;
            }
        }
        let finns = fell.iter().map(|(_, fallen, _)| fallen).sum();
        for (which, fallen, had_the_radio) in fell {
            self.falls(which, fallen);
            self.platoon_fares(which, &[fires]);
            if had_the_radio {
                self.a_radio_man_falls(which.0);
            }
        }
        for which in hit {
            self.trace.is_also_because(Thing::Fight(who(which)), fires);
        }
        (finns, attackers)
    }

    /// What one piece of a shelling does to the Soviets around where it is aimed. Returns how many fall.
    fn fall_on_the_soviets(&mut self, falling: Falling, fires: EventId) -> usize {
        let mut all = 0;
        let (shells, area) = (falling.shells, falling.area());
        let within = |at| falling.hits(at);
        let chance = |group: &Group| hit_by_shells(group.footing().shells, shells, area);
        for index in 0..self.army.groups.len() {
            let group = &mut self.army.groups[index];
            if group.fights || !group.is_there() || !within(group.at) {
                continue;
            }
            let (chance, before) = (chance(group), group.men);
            let has_had_enough = group.is_shelled(chance, self.steps, &mut self.random);
            let fallen = before - group.men;
            all += fallen;
            self.soviets_fall(index, fallen);
            self.group_fares(index, &[fires]);
            if has_had_enough {
                self.goes_back_or_gives_up(index, &[fires]);
            }
        }
        all
    }

    /// This was the last straw for a group.
    pub(crate) fn goes_back_or_gives_up(&mut self, group: usize, because: &[EventId]) {
        let mut nerves = self.trace.why(Thing::Nerves(Who::Soviets(group)));
        nerves.extend(because);
        if self.is_group_cut_off(group) {
            let men = self.army.groups[group].surrenders();
            self.army.prisoners += men;
            self.soviets_give_up(group, men, &nerves);
        } else {
            let before = self.army.groups[group].moves();
            self.army.groups[group].retreats(self.steps);
            self.group_changes(group, before, &nerves);
        }
    }

    /// The player has shot one of the Soviets who don't fight their platoon.
    pub(crate) fn is_shot(&mut self, hit: Hit, person: Person, because: &[EventId]) {
        let group = &mut self.army.groups[hit.number];
        if group.men == 0 {
            return;
        }
        group.has_left(group.men - 1, group.tanks);
        group.is_under_fire(self.steps);
        group.gaps.push(hit.place);
        let (fights, is_spent) = (group.fights, group.is_spent());
        let has_had_enough = !fights && is_spent && !group.is_retreating();
        self.dead.lie_at(Side::Soviets, [(person, hit.at)]);
        self.quiet_until = 0;
        let platoons = self.units.iter_mut().flat_map(|unit| &mut unit.platoons);
        let fights_it = |it: &&mut Platoon| {
            let fight = it.fight.as_ref();
            fight.is_some_and(|fight| fight.group == hit.number)
        };
        if let Some(platoon) = platoons.into_iter().find(fights_it) {
            platoon.loses_an_enemy();
        }
        self.group_fares(hit.number, because);
        if has_had_enough {
            self.goes_back_or_gives_up(hit.number, because);
        }
    }

    /// Engineers work in the dark on a bunker of the company they are with.
    fn rebuild_bunkers(&mut self) {
        if !self.land.is_dark(self.steps) {
            return;
        }
        let mut rebuilt = Vec::new();
        for (number, unit) in self.units.iter_mut().enumerate() {
            if !unit.has_engineers || unit.is_fighting() {
                continue;
            }
            let Some(index) = lost_bunker_of(unit, &self.lost_bunkers) else {
                continue;
            };
            unit.worked_on_a_bunker += UnitBattle::PIECE;
            if unit.worked_on_a_bunker >= unit.engineers.takes(REBUILD_TAKES) {
                unit.engineers.repairs_something();
                unit.worked_on_a_bunker = 0;
                self.lost_bunkers[index].1 -= 1;
                self.lost_bunkers.retain(|(_, lost)| *lost > 0);
                rebuilt.push(Who::Company(number));
            }
        }
        for company in rebuilt {
            let why = self.trace.why(Thing::Engineers(company));
            let id = self.happens(company, What::BunkerIsRebuilt, why);
            self.trace.is_because(Thing::Repairs(company), [id]);
        }
    }

    /// Engineers work on the wire of the company they are with.
    fn mend_wires(&mut self) {
        for index in 0..self.units.len() {
            let unit = &self.units[index];
            if !unit.has_engineers {
                continue;
            }
            let Some(telephone) = unit.telephone() else {
                continue;
            };
            if let Some(worked) = &mut self.cut_wires[telephone] {
                *worked += UnitBattle::PIECE;
                if *worked >= unit.engineers.takes(REPAIR_TAKES) {
                    self.units[index].engineers.repairs_something();
                    self.cut_wires[telephone] = None;
                    let company = Who::Company(index);
                    let why = self.trace.is_over(Thing::Wire(telephone)).into_iter();
                    let why = why.chain(self.trace.why(Thing::Engineers(company)));
                    let id = self.happens(company, What::WireIsMended, why);
                    self.trace.is_because(Thing::Repairs(company), [id]);
                }
            }
        }
    }

    /// Engineers who have nothing left to repair go back to Headquarters.
    fn engineers_go_back(&mut self) {
        for index in 0..self.units.len() {
            let unit = &mut self.units[index];
            if !unit.has_engineers {
                continue;
            }
            let is_cut = |telephone: usize| self.cut_wires[telephone].is_some();
            let has_work = unit.telephone().is_some_and(is_cut)
                || lost_bunker_of(unit, &self.lost_bunkers).is_some();
            if !has_work {
                unit.engineers_go_back();
                let company = Who::Company(index);
                let mut why = self.trace.is_over(Thing::Engineers(company));
                why.extend(self.trace.is_over(Thing::Repairs(company)));
                self.happens(company, What::EngineersGoBack, why);
            }
        }
    }

    /// Whoever takes a point is glad of it.
    fn take_points(&mut self) {
        let before = self.holders.clone();
        let (units, beyond) = (&self.units, &self.beyond);
        let groups = || self.army.groups.iter().chain(&beyond.soviets);
        self.holders.change(|side, at, within| match side {
            Side::Finns => {
                let mut platoons = units.iter().flat_map(Unit::platoons);
                platoons.any(|platoon| platoon.men > 0 && platoon.at.distance(at) <= within)
                    || beyond.finns.iter().any(|(it, _)| it.distance(at) <= within)
            }
            Side::Soviets => groups().any(|group| {
                group.men > 0 && !group.is_retreating() && group.at.distance(at) <= within
            }),
        });
        let taken: Vec<_> = self.holders.taken_since(&before).collect();
        for (point, holder) in taken {
            let near = |at: Point| at.distance(point.place.into()) <= TAKEN_WITHIN;
            let taken = self.point_is_taken(point, holder);
            match holder {
                Side::Finns => {
                    let platoons = self.units.iter_mut().flat_map(|unit| &mut unit.platoons);
                    for platoon in platoons.filter(|platoon| near(platoon.at)) {
                        platoon.morale.takes_a_point(point.is_major);
                    }
                    for unit in 0..self.units.len() {
                        self.company_fares(unit, &[taken]);
                    }
                }
                Side::Soviets => {
                    // Whoever has gone home or is further away has nothing to do with it.
                    for number in 0..self.army.groups.len() {
                        let group = &mut self.army.groups[number];
                        if group.is_there() && near(group.at) {
                            group.morale.takes_a_point(point.is_major);
                            self.group_fares(number, &[taken]);
                        }
                    }
                }
            }
        }
    }

    /// Every company writes about the enemies it sees, or that nothing has happened.
    fn look_around(&mut self) {
        let now = self.steps;
        for unit in 0..self.units.len() {
            for seen in self.seen_by(unit) {
                let known = &mut self.spotted[unit];
                known.retain(|(_, at)| now < at + WROTE_WITHIN);
                if known.iter().any(|(before, _)| is_known(seen, *before)) {
                    continue;
                }
                known.push((seen, now));
                let estimate = self.estimate(seen, self.units[unit].care());
                let because = self.soviets_there(seen.at.into());
                self.report(unit, Claim::Spotted(estimate), &because);
            }
            self.units[unit].misses_runners(now);
            let wrote = self.trace.why(Thing::Wrote(Who::Company(unit)));
            self.company_fares(unit, &wrote);
            let lines = Lines {
                now,
                cut_wires: &self.cut_wires,
            };
            if let Some(help) = self.units[unit].asks_for_radio(lines) {
                self.radio_is_looked_after(unit);
                let because = self.trace.why(Thing::RadioLost(Who::Company(unit)));
                self.report(unit, Claim::NeedRadio(help), &because);
            }
            if self.units[unit].asks_for_supplies(now) {
                let because = self.what_is_lacking(unit);
                self.report(unit, Claim::NeedSupplies, &because);
            }
            let written = self.units[unit].dispatches().reports().len();
            let lines = Lines {
                now,
                cut_wires: &self.cut_wires,
            };
            self.units[unit].writes_regularly(lines, &mut self.random);
            if self.units[unit].dispatches().reports().len() > written {
                let before = self.trace.why(Thing::Wrote(Who::Company(unit)));
                self.has_written(unit, written, &before);
            }
        }
    }

    /// Every platoon keeps in mind whom it sees. Men count those in front of them to the nearest ten.
    fn platoons_look_around(&mut self) {
        let sight = self.land.sight(self.steps);
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let platoon = &self.units[unit].platoons[index];
                let (at, is_there) = (platoon.at, platoon.men > 0);
                let seen = self.bodies(|group| is_there && sees(at, group, sight, 1.0));
                let saw = &mut self.platoons_saw[unit][index];
                saw.extend(seen.into_iter().map(|seen| Sighting {
                    men: (seen.men + 5) / 10 * 10,
                    ..seen
                }));
                saw.retain(|seen| self.steps < seen.seen_at + ON_THE_MAP_FOR);
                *saw = the_newest(std::mem::take(saw));
            }
        }
    }

    /// Headquarters always knows where a platoon is while Finns of another company or division see it.
    fn companies_see_each_other(&mut self) {
        let sight = self.land.sight(self.steps);
        let platoons = self.units.iter().enumerate().flat_map(|(unit, company)| {
            let its = company.platoons.iter().filter(|it| it.men > 0);
            its.map(move |it| (Some(unit), it.at))
        });
        let beyond = self.beyond.finns.iter().map(|(at, _)| (None, *at));
        let finns: Vec<(Option<usize>, Point)> = platoons.chain(beyond).collect();
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let platoon = &self.units[unit].platoons[index];
                let sees = |(whose, from): &(Option<usize>, Point)| {
                    *whose != Some(unit)
                        && from.distance(platoon.at) <= SEEN_AT_MOST
                        && can_see(self.land, *from, platoon.at, sight, 1.0)
                };
                if platoon.men > 0 && finns.iter().any(sees) {
                    self.units[unit].is_seen(index, self.steps);
                }
            }
        }
    }

    /// The bodies of enemies that this company really sees.
    pub(crate) fn seen_by(&self, unit: usize) -> Vec<Sighting> {
        let sight = self.land.sight(self.steps);
        self.bodies(|group| {
            let platoons = self.units[unit].platoons.iter();
            let mut standing = platoons.filter(|platoon| platoon.men > 0);
            standing.any(|platoon| sees(platoon.at, group, sight, 1.0))
        })
    }

    /// The bodies of enemies whom someone sees.
    pub(crate) fn bodies(&self, is_seen: impl Fn(&Group) -> bool) -> Vec<Sighting> {
        let mut bodies: Vec<Sighting> = Vec::new();
        let groups = self.army.groups.iter().chain(&self.beyond.soviets);
        for group in groups.filter(|group| group.is_there() && is_seen(group)) {
            let near = |body: &&mut Sighting| {
                body.is_only_tanks() == group.is_only_tanks()
                    && Point::from(body.at).distance(group.at) <= TOGETHER
            };
            if let Some(body) = bodies.iter_mut().find(near) {
                body.men += group.men;
                body.tanks += group.tanks;
            } else {
                bodies.push(Sighting {
                    at: group.place(),
                    men: group.men,
                    tanks: group.tanks,
                    seen_at: self.steps,
                });
            }
        }
        bodies.retain(|body| body.men >= WORTH_WRITING || body.tanks > 0);
        bodies
    }

    /// Nobody counts exactly from far away.
    pub(crate) fn estimate(&mut self, seen: Sighting, care: f32) -> Sighting {
        const OFF_BY: f32 = 100.0;
        let guess = self.random.between(1.0 - 0.4 / care, 1.0 + 0.5 / care);
        let men = seen.men as f32 * guess;
        let off_by = OFF_BY / care;
        let mut off = |metres: i32| metres as f32 + self.random.between(-off_by, off_by);
        let at = Point {
            east: off(seen.at.east),
            north: off(seen.at.north),
        };
        let fewest = if seen.is_only_tanks() { 0 } else { 10 };
        Sighting {
            at: self.land.ground.within(at).into(),
            men: ((men / 10.0).round() as usize * 10).max(fewest),
            ..seen
        }
    }

    /// A side wins once the other has nobody left, or none of the major points that were its own. The
    /// Soviets give up before the last man.
    fn wins(&self) -> Option<(Side, Victory)> {
        // Finns who ran can still come back.
        let has_finns = self.units.iter().any(|unit| unit.everyone() > 0);
        if !has_finns {
            Some((Side::Soviets, Victory::WipedOut))
        } else if self.holders.has_lost_everything(Side::Finns) {
            Some((Side::Soviets, Victory::Points))
        } else if self.holders.has_lost_everything(Side::Soviets) {
            Some((Side::Finns, Victory::Points))
        } else {
            let gives_up = self.army.gives_up();
            gives_up.then_some((Side::Finns, Victory::Surrender))
        }
    }

    /// How the day went: whether it cost the Finns a major point.
    fn ends(&self) -> Ending {
        let fewer = self.holders.majors_of(Side::Finns) < self.morning.majors;
        if self.won == Some((Side::Soviets, Victory::Surrender)) {
            Ending::GivenUp
        } else if fewer || self.winner() == Some(Side::Soviets) {
            Ending::Overrun
        } else {
            Ending::Held
        }
    }

    /// What their Army General wants from the Soviets here.
    pub fn soviet_effort(&self) -> Effort {
        self.army.effort
    }

    /// Who really holds each Strategic Point.
    pub fn holders(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.holders.each()
    }

    /// Headquarters hears that this side holds the point here.
    #[cfg(test)]
    pub(crate) fn tell_who_holds(&mut self, place: Point, holder: Side) {
        self.known_holders
            .change(|side, at, _| side == holder && at == place);
    }

    /// The station that the supplies come to, once the first ones have come to a single one.
    pub fn supplies_come_to(&self) -> Option<Place> {
        self.convoys.station(Side::Finns).map(Place::from)
    }

    /// How many of its own supply points, supply roads and crossroads a side held at the last midnight,
    /// and how many it has.
    pub fn known_supply_points(&self, side: Side) -> (usize, usize) {
        self.known_holders.supply_points(side)
    }

    /// Who held each Strategic Point at the last midnight.
    pub fn known_holders(&self) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.known_holders.each()
    }

    /// Who has won the battle, once it is over.
    pub fn winner(&self) -> Option<Side> {
        self.won.map(|(winner, _)| winner)
    }

    /// How they have won it.
    pub fn victory(&self) -> Option<Victory> {
        self.won.map(|(_, victory)| victory)
    }

    /// Finns who have surrendered since the first day.
    pub fn prisoners(&self) -> usize {
        self.units.iter().map(Unit::prisoners).sum()
    }

    pub fn prisoners_today(&self) -> usize {
        self.prisoners() - self.morning.prisoners
    }

    /// Soviets who have surrendered today.
    pub fn soviet_prisoners_today(&self) -> usize {
        self.army.prisoners - self.morning.soviet_prisoners
    }

    /// What has reached the Finns since the last midnight, or nothing before the first supplies.
    pub fn arrived(&self) -> Option<Arrivals> {
        self.arrived
    }

    /// The platoon that the player leads.
    pub(crate) fn platoon(&self, (unit, index): (usize, usize)) -> &Platoon {
        &self.units[unit].platoons[index]
    }

    /// Whom the player's platoon fights, if anyone.
    pub(crate) fn new_fight(&self, platoon: (usize, usize)) -> Option<Encounter> {
        let fight = self.platoon(platoon).fight.as_ref()?;
        let (barrage, they_stay) = fight.begins_by_hand()?;
        Some(Encounter {
            soviets: fight.soviets(),
            group: fight.group,
            at: self.army.groups[fight.group].at,
            barrage,
            they_stay,
        })
    }

    /// Whether it is midnight, or a side has won.
    pub fn is_day_over(&self) -> bool {
        self.ending.is_some()
    }

    /// Fights this close to a place that could be fought man by man, except the player's own.
    pub(crate) fn fights_within(&self, metres: f32, of: Point) -> Vec<(usize, usize)> {
        let all = self.every_platoon().filter(|which| {
            let platoon = self.platoon(*which);
            let fight = platoon.fight.as_ref();
            !platoon.by_hand
                && platoon.men > 0
                && fight.is_some_and(Fight::can_be_watched)
                && platoon.at.distance(of) <= metres
        });
        all.collect()
    }

    /// Where the men of a platoon are who fight, and which way they look.
    pub(crate) fn where_it_fights(&self, which: (usize, usize)) -> (Point, f32) {
        let formation = self.formation_of(which);
        (formation.at, formation.faces)
    }

    /// This fight is fought man by man from now on.
    pub(crate) fn watches(&mut self, (unit, index): (usize, usize)) -> Underway {
        let platoon = &mut self.units[unit].platoons[index];
        let fight = platoon.fight.as_mut().expect("it fights");
        fight.is_watched(platoon.men)
    }

    pub(crate) fn whom_it_fights(&self, which: (usize, usize)) -> usize {
        let fight = self.platoon(which).fight.as_ref();
        fight.expect("it fights").group
    }

    pub(crate) fn is_watched(&self, which: (usize, usize)) -> bool {
        self.platoon(which).is_watched()
    }

    /// Whether a platoon in such a fight was told to break off.
    pub(crate) fn is_told_to_leave(&self, which: (usize, usize)) -> bool {
        let fight = self.platoon(which).fight.as_ref();
        let watched = fight.and_then(Fight::watched);
        watched.is_some_and(|fight| fight.withdraws)
    }

    #[cfg(test)]
    pub(crate) fn breaks_off(&mut self, (unit, index): (usize, usize), now: u64) {
        self.units[unit].platoons[index].breaks_off(now);
    }

    /// What has happened in such a fight, and how those who are left feel.
    pub(crate) fn goes_man_by_man(
        &mut self,
        (unit, index): (usize, usize),
        now: Watched,
        morale: Option<Morale>,
    ) {
        let platoon = &mut self.units[unit].platoons[index];
        if let Some(fight) = &mut platoon.fight {
            let bunkers = fight.bunkers();
            fight.goes_man_by_man(now);
            let destroyed = bunkers - fight.bunkers();
            platoon.morale = morale.unwrap_or(platoon.morale);
            let mut because = self.trace.why(Thing::Fight(who((unit, index))));
            self.bunkers_fall((unit, index), destroyed, &mut because);
            self.platoon_fares((unit, index), &because);
        }
    }

    /// Nobody is close enough to watch such a fight any more. The Soviets find the platoon again.
    pub(crate) fn stops_watching(&mut self, (unit, index): (usize, usize)) {
        let platoon = &mut self.units[unit].platoons[index];
        if let Some(fight) = platoon.fight.take_if(|fight| fight.watched().is_some()) {
            let (men, tanks) = fight.soviets_left();
            let group = &mut self.army.groups[fight.group];
            group.has_left(men, tanks);
            group.fights = false;
            self.fight_is_over((unit, index), fight.group);
        }
    }

    /// Whoever fell in such a fight, with whether he is a Soviet.
    pub(crate) fn lie_where_they_fell(&mut self, all: impl Iterator<Item = (bool, Person, Point)>) {
        for (is_soviet, person, at) in all {
            let side = if is_soviet {
                Side::Soviets
            } else {
                Side::Finns
            };
            self.dead.lie_at(side, [(person, at)]);
        }
    }

    /// What the men of a company go back to in quiet hours.
    pub(crate) fn usual_morale_of(&self, unit: usize) -> Morale {
        self.units[unit].usual_morale(self.general)
    }

    #[cfg(test)]
    pub(crate) fn everyone_knows_the_soviets_hold(&mut self, at: Point) {
        self.holders
            .change(|side, point, _| side == Side::Soviets && point == at);
        self.known_holders = self.holders.clone();
    }

    /// How much a platoon and the Soviets who fight it can fire with the rounds they have.
    pub(crate) fn fire_of(&self, (unit, index): (usize, usize)) -> Odds {
        let company = &self.units[unit];
        let fight = company.platoons[index].fight.as_ref();
        let soviets = fight.map(|fight| &self.army.groups[fight.group]);
        Odds {
            ours: company.stores.firepower(company.standing()),
            theirs: soviets.map_or(1.0, |group| group.stores.firepower(group.men)),
        }
    }

    /// How many rounds the player's platoon, or one in a fight close by, and the Soviets who fight it can
    /// still get from those behind them. A company shares its own out evenly.
    pub(crate) fn rounds_for(&self, (unit, index): (usize, usize)) -> Rations {
        let company = &self.units[unit];
        let part = company.platoons[index].men as f32 / company.standing().max(1) as f32;
        let fight = company.platoons[index].fight.as_ref();
        let soviets = fight.map(|fight| self.army.groups[fight.group].stores);
        Rations {
            ours: (company.stores.rounds() * part) as u32,
            theirs: soviets.map_or(0, |stores| stores.rounds() as u32),
        }
    }

    /// They have taken this many.
    pub(crate) fn takes_rounds(&mut self, (unit, index): (usize, usize), taken: Rations) {
        let company = &mut self.units[unit];
        let (ours, theirs) = (taken.ours as f32, taken.theirs as f32);
        match &company.platoons[index].fight {
            Some(fight) => {
                let group = fight.group;
                self.rounds_are_fired((unit, index), group, ours, theirs);
            }
            None => company.stores.fires(ours),
        }
    }

    /// The company's commander leads this platoon again.
    pub(crate) fn let_go(&mut self, (unit, index): (usize, usize)) {
        self.those_who_wait_join();
        self.units[unit].platoons[index].by_hand = false;
    }

    /// The player leaves this platoon to its company, which goes on with it from where it is and has it
    /// where it wants it.
    pub(crate) fn takes_over(&mut self, (unit, index): (usize, usize)) {
        self.those_who_wait_join();
        let post = self.units[unit].post(index);
        let platoon = &mut self.units[unit].platoons[index];
        // Whoever fights it finds it again at once.
        if let Some(fight) = platoon.fight.take() {
            let (men, tanks) = fight.soviets_left();
            let group = &mut self.army.groups[fight.group];
            group.has_left(men, tanks);
            group.fights = false;
            self.fight_is_over((unit, index), fight.group);
        }
        let platoon = &mut self.units[unit].platoons[index];
        (platoon.by_hand, platoon.is_out_of_sight) = (false, false);
        platoon.sets_out(post, self.steps);
    }

    /// The platoon with the most men.
    pub(crate) fn strongest_platoon(&self) -> (usize, usize) {
        let all = (0..self.units.len()).flat_map(|unit| (0..PLATOONS).map(move |it| (unit, it)));
        all.max_by_key(|platoon| self.platoon(*platoon).everyone())
            .expect("there are companies")
    }

    /// The player takes over this platoon, here.
    pub(crate) fn take_by_hand(&mut self, (unit, index): (usize, usize), at: Point) {
        // Whom it has just lost, it lost before the player came.
        let because = self.trace.why(Thing::Fight(who((unit, index))));
        self.platoon_fares((unit, index), &because);
        let platoon = &mut self.units[unit].platoons[index];
        if let Some(fight) = platoon.fight.take() {
            self.army.groups[fight.group].fights = false;
        }
        let men = platoon.everyone();
        *platoon = Platoon {
            by_hand: true,
            on_the_radio: platoon.on_the_radio,
            gunners: platoon.gunners,
            ..Platoon::new(self.land, men, at, platoon.morale)
        };
        let platoon = who((unit, index));
        let id = self.player_takes_over(platoon);
        self.trace.is_over(Thing::Fight(platoon));
        self.trace.is_over(Thing::Running(platoon));
        self.platoon_fares((unit, index), &[id]);
        self.trace.follows((unit, index));
    }

    /// What has become of the player's platoon and of whoever attacks it.
    pub(crate) fn goes_by_hand(
        &mut self,
        (unit, index): (usize, usize),
        (battle, at): (&Battle, Point),
        soviets: Option<(usize, usize)>,
    ) {
        let platoon = &mut self.units[unit].platoons[index];
        platoon.at = at;
        platoon.men = battle.alive();
        let had_the_radio = platoon.radio_man;
        platoon.radio_man = battle.radio_man_stands();
        let falls = had_the_radio && !platoon.radio_man;
        if platoon.radio_man {
            platoon.on_the_radio = battle.on_the_radio();
        }
        if let Some(morale) = battle.morale() {
            platoon.morale = morale;
        }
        if let (Some(fight), Some(left)) = (&mut platoon.fight, soviets) {
            fight.goes_by_hand(left);
        }
        let group = platoon.fight.as_ref().map(|fight| fight.group);
        self.gunners_know(Who::Platoon(unit, index), battle);
        if let Some(group) = group {
            self.gunners_know(Who::Soviets(group), battle);
        }
        let because = self.what_happened_to((unit, index));
        self.platoon_fares((unit, index), &because);
        if falls {
            self.a_radio_man_falls(unit);
        }
    }

    /// So many are left of those who will attack the player's platoon.
    pub(crate) fn expects_by_hand(
        &mut self,
        (unit, index): (usize, usize),
        soviets: (usize, usize),
    ) {
        if let Some(fight) = &mut self.units[unit].platoons[index].fight {
            fight.goes_by_hand(soviets);
        }
    }

    /// The Finnish guns have hit so many of the player's platoon.
    pub(crate) fn hits_by_hand(&mut self, (unit, _): (usize, usize), fallen: usize) {
        self.units[unit].hit_by_our_guns += fallen;
        self.guns.finns_hit += fallen;
    }

    /// The player's platoon has beaten whoever attacked it.
    pub(crate) fn wins_by_hand(&mut self, (unit, index): (usize, usize)) {
        if let Some(fight) = &self.units[unit].platoons[index].fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            let because = self.fight_of((unit, index), group);
            self.group_fares(group, &because);
            self.end_fight(unit, index, group, Outcome::Won);
        }
    }

    /// The Soviets have gone past the player's platoon, or it has got away from them. Returns whether
    /// anyone is left to lead.
    pub(crate) fn parts_by_hand(&mut self, platoon: (usize, usize), is_overrun: bool) -> bool {
        let (unit, index) = platoon;
        if let Some(fight) = &self.platoon(platoon).fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            let because = self.fight_of((unit, index), group);
            self.group_fares(group, &because);
            let outcome = if is_overrun {
                Outcome::Overrun
            } else {
                Outcome::LetGo
            };
            self.end_fight(unit, index, group, outcome);
        }
        self.platoon(platoon).men() > 0
    }

    /// The Soviets lose sight of the player's platoon, or find it again.
    pub(crate) fn hides_by_hand(&mut self, (unit, index): (usize, usize), is_out_of_sight: bool) {
        self.units[unit].platoons[index].is_out_of_sight = is_out_of_sight;
    }

    /// The player's platoon has lost its line, and those who are left go on without them.
    pub(crate) fn loses_by_hand(&mut self, (unit, index): (usize, usize)) {
        self.those_who_wait_join();
        let platoon = &mut self.units[unit].platoons[index];
        platoon.by_hand = false;
        if let Some(fight) = &platoon.fight {
            let group = fight.group;
            let (men, tanks) = fight.soviets_left();
            self.army.groups[group].has_left(men, tanks);
            let because = self.fight_of((unit, index), group);
            self.group_fares(group, &because);
            self.end_fight(unit, index, group, Outcome::Overrun);
        } else {
            platoon.runs(RUNS, self.steps);
            let platoon = who((unit, index));
            let mut because = self.what_happened_to((unit, index));
            because.extend(self.trace.why(Thing::InReach));
            let id = self.happens(platoon, What::Runs, because);
            self.trace.is_because(Thing::Post(platoon), [id]);
        }
    }

    /// A squad has joined the player's platoon.
    pub(crate) fn reserve_joins(&mut self, (unit, index): (usize, usize), men: usize) {
        let company = &mut self.units[unit];
        company.men_join(men);
        company.platoons[index].men += men;
        let because = self.what_happened_to((unit, index));
        self.platoon_fares((unit, index), &because);
    }

    pub(crate) fn any_soviet_sees(&self, at: Point) -> bool {
        let sight = self.land.sight(self.steps);
        let mut groups = self.army.groups.iter().filter(|group| group.is_there());
        groups.any(|group| can_see(self.land, group.at, at, sight, 1.0))
    }

    /// Whether Soviets are this close to a place, in metres.
    pub(crate) fn soviets_within(&self, metres: f32, of: Point) -> bool {
        let mut groups = self.army.groups.iter();
        groups.any(|group| group.is_there() && group.at.distance(of) <= metres)
    }

    /// The groups of Soviets this close to a place whom any Finn sees.
    pub(crate) fn soviets_seen_within(&self, metres: f32, of: Point) -> Vec<usize> {
        let groups = self.army.groups.iter().enumerate();
        let near = groups.filter(|(_, it)| it.is_there() && it.at.distance(of) <= metres);
        let seen = near.filter(|(_, it)| self.any_finn_sees(it.at));
        seen.map(|(number, _)| number).collect()
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        self.unix_time_at(self.steps)
    }

    /// Local time after this many steps.
    pub fn unix_time_at(&self, steps: u64) -> i64 {
        self.land.unix_time(steps)
    }

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// Where it is, and who fights there.
    pub fn land(&self) -> Land {
        self.land
    }

    /// The truth about the enemy, which the Branch General sees only once the day is over.
    pub fn soviets(&self) -> &[Group] {
        &self.army.groups
    }

    /// What the player has chosen about who acts by themselves.
    pub fn automation(&self) -> &Automation {
        &self.automation
    }

    /// The enemies on the map: what arrived Reports of the last hour say, and whom aircraft have seen. A newer sighting takes the
    /// place of older ones close by.
    pub fn known_enemies(&self) -> Vec<Sighting> {
        let reported = self.units.iter().flat_map(|unit| self.reported_by(unit));
        the_newest(reported.chain(self.seen_from_the_air().iter().copied()))
    }

    /// The enemies on a Platoon Leader's map: what arrived Reports of their company say, and whom their
    /// own platoon saw.
    pub fn enemies_known_to_a_company(&self, (unit, index): (usize, usize)) -> Vec<Sighting> {
        let own = self.enemies_seen_by((unit, index)).iter().copied();
        the_newest(own.chain(self.reported_by(&self.units[unit])))
    }

    /// The enemies on a Squad Leader's map: whom their platoon saw in the last hour.
    pub fn enemies_seen_by(&self, (unit, index): (usize, usize)) -> &[Sighting] {
        &self.platoons_saw[unit][index]
    }

    /// The enemies in the Reports of the last hour from this company that have arrived.
    fn reported_by<'a>(&'a self, unit: &'a Unit) -> impl Iterator<Item = Sighting> + 'a {
        let reports = unit.dispatches().reports().iter();
        reports
            .filter(|report| report.has_arrived(self.steps))
            .filter(|report| self.steps < report.written_at + ON_THE_MAP_FOR)
            .filter_map(|report| report.read.claim.sighting())
    }

    pub fn guns(&self) -> &Guns {
        &self.guns
    }

    /// Finns who fell to the sector's own guns today.
    pub fn hit_by_our_guns(&self) -> usize {
        self.guns.finns_hit - self.morning.hit_by_our_guns
    }

    pub fn relations(&self) -> &Relations {
        &self.relations
    }

    pub fn verdict(&self) -> Option<Verdict> {
        self.verdict
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// Finns who have fallen since the first day.
    pub fn losses(&self) -> usize {
        self.units.iter().map(Unit::losses).sum()
    }

    /// Finns who have fallen today.
    pub fn losses_today(&self) -> usize {
        self.losses() - self.morning.losses
    }

    /// Finns who can still fight.
    pub fn standing(&self) -> usize {
        self.units.iter().map(Unit::standing).sum()
    }

    /// Soviets who have fallen since the first day.
    pub fn soviet_losses(&self) -> usize {
        self.army.losses()
    }

    pub fn soviet_losses_today(&self) -> usize {
        self.army.losses() - self.morning.soviet_losses
    }

    /// Soviet tanks destroyed since the first day.
    pub fn tanks_destroyed(&self) -> usize {
        self.army.tanks_destroyed()
    }

    pub fn tanks_destroyed_today(&self) -> usize {
        self.army.tanks_destroyed() - self.morning.tanks_destroyed
    }

    /// What would carry a message to or from this company right now.
    pub fn carrier(&self, unit: usize) -> Carrier {
        self.units[unit].carrier(Lines {
            now: self.steps,
            cut_wires: &self.cut_wires,
        })
    }

    /// Whether the runner with this Order should have been back by now.
    pub fn presumed_lost(&self, unit: usize, order: &Order) -> bool {
        self.units[unit].presumed_lost(order, self.steps)
    }
}

/// Leaves out whoever was seen again close by later on.
fn the_newest(seen: impl IntoIterator<Item = Sighting>) -> Vec<Sighting> {
    let mut seen: Vec<Sighting> = seen.into_iter().collect();
    seen.sort_by_key(|sighting| std::cmp::Reverse(sighting.seen_at));
    let mut known: Vec<Sighting> = Vec::new();
    for sighting in seen {
        let near = |newer: &Sighting| newer.is_same_kind_near(sighting, SAME_ENEMIES);
        if !known.iter().any(near) {
            known.push(sighting);
        }
    }
    known
}

/// Whether these are the same enemies as before, as far as anyone can tell.
pub(crate) fn is_known(seen: Sighting, before: Sighting) -> bool {
    let more = if seen.is_only_tanks() {
        seen.tanks >= before.tanks * MANY_MORE
    } else {
        seen.men >= before.men * MANY_MORE
    };
    seen.is_same_kind_near(before, SAME_ENEMIES) && !more
}

/// Whether someone here can see this group. Whoever goes out to look sees this much farther.
fn sees(from: Point, group: &Group, sight: Sight, farther: f32) -> bool {
    let away = from.distance(group.at);
    // Most are much too far away.
    away <= (SEEN_AT_MOST * farther).max(TANKS_HEARD)
        && (group.tanks > 0 && away <= TANKS_HEARD
            || can_see(group.land, from, group.at, sight, farther))
}

fn can_see(land: Land, from: Point, at: Point, sight: Sight, farther: f32) -> bool {
    let away = from.distance(at);
    let within = |far: f32| away <= sight.of(far);
    let far = land.ground.ground(at).seen_from() * farther;
    within(far) || within(far * FROM_A_HILL) && land.ground.is_on_a_hill(from)
}

/// Whether there are enemies close behind someone and others close in front of them. They are this far to
/// the right and to the rear of whom it is about.
fn is_cut_off(enemies: impl Iterator<Item = (f32, f32)>) -> bool {
    let (mut behind, mut in_front) = (false, false);
    for (right, to_the_rear) in enemies {
        let distance = right.hypot(to_the_rear);
        if distance <= CUT_OFF_WITHIN {
            // Within 60 degrees of the way back.
            behind |= to_the_rear > distance / 2.0 && distance > ON_THE_SPOT;
            in_front |= to_the_rear <= 0.0;
        }
    }
    behind && in_front
}

#[cfg(test)]
impl Sector {
    /// Every division of the first day before the first step. It is one of two such fronts, because to make one takes
    /// longer than most tests of whoever commands them.
    pub(crate) fn on_the_whole_border(seed: u64) -> Vec<Self> {
        static FRONTS: [std::sync::OnceLock<Vec<Sector>>; 2] =
            [const { std::sync::OnceLock::new() }; 2];
        let which = seed % FRONTS.len() as u64;
        let all = || Land::on_the_first_day().iter().zip(0..);
        let made = || {
            all()
                .map(|(land, it)| Self::at(*land, which ^ it))
                .collect()
        };
        FRONTS[which as usize].get_or_init(made).clone()
    }

    /// Leaves the Finns with nobody, which ends the battle in the next step.
    pub(crate) fn everyone_falls(&mut self) {
        for unit in &mut self.units {
            unit.patrols.clear();
            for platoon in &mut unit.platoons {
                (platoon.men, platoon.away, platoon.fight) = (0, 0, None);
            }
        }
        for group in &mut self.army.groups {
            group.fights = false;
        }
    }
}

/// The first of these destroyed bunkers that is in a trench of this company.
fn lost_bunker_of(unit: &Unit, lost: &[(Point, usize)]) -> Option<usize> {
    let near = |at: Point| {
        let mut platoons = unit.platoons.iter().filter(|platoon| platoon.men > 0);
        platoons.any(|it| it.at.distance(at) < PART_OF_A_TRENCH && it.is_entrenched())
    };
    lost.iter().position(|(at, _)| near(*at))
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::supply::{Goods, Stores};
    use crate::tactics::FinnishDrill;
    use crate::tactics::SovietTactics;
    use crate::terrain::tests::{a_land_at, bears_them, on_the_water};

    /// Summa's telephones.
    const TELEPHONES: usize = 13;

    fn a_claim() -> impl Strategy<Value = Claim> {
        prop::sample::select(vec![
            Claim::Holding,
            Claim::InPosition,
            Claim::NeedSupplies,
            Claim::AllQuiet,
            Claim::Received(Answer::Obey),
            Claim::NeedHelp,
            Claim::MenRan,
            Claim::BrokenThrough,
            Claim::Received(Answer::Refuse),
        ])
    }

    /// Who is close to a platoon that has gone somewhere else.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Company {
        ItsOwn,
        Another,
        AnotherDivision,
        Fallen,
        Nobody,
    }

    proptest! {
           #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        #[test]
        fn everyone_gets_off_ice_that_thaws(
            at in on_the_water(), unit in 0..9_usize, index in 0..PLATOONS, tanks in 1..20_usize,
        ) {
            let land = a_land_at(at);
            let mut sector = Sector::at(land, 1);
            let company = sector.is_lent_tanks(tanks, at.into());
            let company = &mut sector.tank_companies[company];
            (company.at, company.way) = (at, vec![at]);
            sector.army.groups = vec![Group::arriving(land, 50, 0, at)];
            let unit = unit % sector.units.len();
            let its = &mut sector.units[unit];
            its.platoons[index].at = at;
            its.patrols = vec![Patrol::new(land, at, at.into(), 0)];
            let thick = Frozen::of([100.0; Water::ALL.len()]);
            sector.everyone_plans_again((thick, Frozen::OPEN));
            let its = &sector.units[unit];
            let everyone = [
                (sector.tank_companies.last().unwrap().way.last().copied(), Mover::Tanks),
                (sector.army.groups[0].goes_to(), Mover::Foot),
                (its.platoons[index].way.last().copied(), Mover::Skis),
                (its.patrols[0].goes_to(), Mover::Skis),
            ];
            for (next, mover) in everyone {
                let next = next.expect("they leave");
                prop_assert!(bears_them(next, mover, Frozen::OPEN), "{:?}", mover);
            }
        }

           /// A division may have nobody left when those next door take a point in its Sector.
           #[test]
           fn whoever_takes_a_point_is_who_was_there(
               seed: u64, point: prop::sample::Index, whose in prop::sample::select(vec![Side::Finns, Side::Soviets]),
               own in prop::option::of(0.0..2.0 * TAKEN_WITHIN), others in prop::option::of(0.0..2.0 * TAKEN_WITHIN),
               men in 1..100_usize,
           ) {
               let mut sector = Sector::new(seed);
               let place = Point::from(point.get(&sector.land.points).place);
               let mut group = sector.army.groups[0].clone();
               group.men = men;
               sector.army.groups.clear();
               for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
                   platoon.men = 0;
               }
               let theirs = if whose == Side::Finns { Side::Soviets } else { Side::Finns };
               sector.holders.are_known_from(|_| theirs);
               let away = |it: f32| Point { east: place.east + it, ..place };
               if let Some(own) = own {
                   match whose {
                       Side::Finns => {
                           let platoon = &mut sector.units[0].platoons[0];
                           (platoon.men, platoon.at) = (men, away(own));
                       }
                       Side::Soviets => {
    let mut own_group = group.clone();
    own_group.at = away(own);
    sector.army.groups.push(own_group);
    }
                   }
               }
               if let Some(others) = others {
                   match whose {
                       Side::Finns => sector.beyond.finns = vec![(away(others), men)],
                       Side::Soviets => {
    group.at = away(others);
    sector.beyond.soviets = vec![group];
    }
                   }
               }
               let before = sector.trace.len();
               sector.take_points();
               let holds = sector.holders.holder_at(place) == whose;
               let is_there = |it: Option<f32>| it.is_some_and(|it| place.distance(away(it)) <= TAKEN_WITHIN);
               prop_assert_eq!(holds, is_there(own) || is_there(others));
               let events: Vec<_> = sector.trace.all().skip(before).map(|(_, it)| it.what).collect();
               let is_theirs = |it: &What| matches!(it, What::NeighboursTakePoint(..));
            prop_assert!(!crate::expected::unexpected(&sector.trace).any(|(_, it)| is_theirs(&it.what)));
            let by_its_own = events.iter().any(|it| matches!(it, What::TakesPoint(side, at) if *side == whose && Point::from(*at) == place));
               let by_others = events.iter().any(|it| matches!(it, What::NeighboursTakePoint(side, at) if *side == whose && Point::from(*at) == place));
               prop_assert_eq!((by_its_own, by_others), (is_there(own), is_there(others) && !is_there(own)));
           }

           #[test]
           fn only_soviets_who_are_there_are_glad_of_a_point(
               seed: u64, point: prop::sample::Index, away in 0.0..2.0 * TAKEN_WITHIN, has_gone: bool,
               (men, fallen) in (2..100_usize).prop_flat_map(|men| (Just(men), 1..men)),
           ) {
               let mut sector = Sector::new(seed);
               let place = Point::from(point.get(&sector.land.points).place);
               let mut other = sector.army.groups[0].clone();
               (other.men, other.at) = (men, place);
               let mut group = other.clone();
               group.at.east += away;
               group.has_left(men - fallen, 0);
               if has_gone {
                   group.doing = Doing::Gone;
               }
               let felt = group.morale.left();
               let is_there = !has_gone && group.at.distance(place) <= TAKEN_WITHIN;
               sector.army.groups = vec![group];
               sector.beyond.soviets = vec![other];
               for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
                   platoon.men = 0;
               }
               sector.holders.are_known_from(|_| Side::Finns);
               sector.take_points();
               prop_assert_eq!(sector.holders.holder_at(place), Side::Soviets);
               prop_assert_eq!(sector.army.groups[0].morale.left() > felt, is_there);
           }

           /// A train can be hit where the division knows of no cut. The loss has a cause all the same, and so has the
           /// loss of the next one.
           #[test]
           fn every_lost_train_has_a_cause(
               seed: u64, whose in prop::sample::select(vec![Side::Finns, Side::Soviets]), trains in 1..4_usize,
               (east, north) in (0.0..200_000.0_f32, 0.0..200_000.0_f32), cut in prop::option::of(Just(crate::Cut::Shells)),
           ) {
               let mut sector = Sector::new(seed);
               let at = Point { east, north };
               if let Some(by) = cut {
                   sector.line_is_cut(whose, crate::LineCut { at: at.into(), by, since: 0, mended_at: None });
               }
               for _ in 0..trains {
                   sector.train_is_lost(whose, at, Goods::default(), 0);
               }
               let lost = |it: &What| matches!(it, What::TrainIsLost(..));
               let all: Vec<_> = sector.trace.all().filter(|(_, it)| lost(&it.what)).collect();
               prop_assert_eq!(all.len(), trains);
               prop_assert!(all.iter().all(|(_, it)| !it.causes.is_empty()));
               prop_assert!(!crate::expected::unexpected(&sector.trace).any(|(_, it)| lost(&it.what)));
           }

           #[test]
           fn the_lost_depot_of_another_division_has_a_cause(
               seed: u64, whose in prop::sample::select(vec![Side::Finns, Side::Soviets]),
               (east, north) in (0.0..200_000.0_f32, 0.0..200_000.0_f32),
           ) {
               let mut sector = Sector::new(seed);
               let place = Point { east, north };
               prop_assume!(sector.land.points.iter().all(|it| Point::from(it.place) != place));
               sector.depot_is_lost(whose, place, vec![]);
               let is_lost = |it: &What| matches!(it, What::DepotIsLost(..));
               prop_assert!(sector.trace.all().any(|(_, it)| is_lost(&it.what) && !it.causes.is_empty()));
               prop_assert!(!crate::expected::unexpected(&sector.trace).any(|(_, it)| is_lost(&it.what)));
           }

           #[test]
           fn the_general_hears_of_every_trouble_once_an_hour(
               seed: u64, written in vec((0..3_usize, a_claim(), 1..steps_in(40 * 60)), 1..20),
           ) {
               let mut sector = Sector::new(seed);
               sector.steps = DAY / 3;
               for (unit, claim, wait) in written {
                   sector.steps += wait;
                   sector.report(unit, claim, &[]);
               }
               let arrived = |sector: &Sector, unit: usize| -> Vec<(u64, bool)> {
                   let reports = sector.units[unit].dispatches().reports().iter();
                   let reports = reports.filter(|it| it.has_arrived(u64::MAX - 1));
                   let mut arrived: Vec<_> = reports.map(|it| (it.arrives_at, it.read.claim.is_trouble())).collect();
                   arrived.sort_unstable();
                   arrived
               };
               for unit in 0..3 {
                   let reports = arrived(&sector, unit);
                   let mut told_at = Vec::new();
                   for (now, _) in &reports {
                       sector.steps = *now;
                       if sector.troubles().any(|(who, claim)| who == unit && claim.is_trouble()) {
                           told_at.push(*now);
                       }
                   }
                   told_at.dedup();
                   for (now, is_trouble) in &reports {
                       // Trouble that goes on keeps the general from being told again.
                       let mut others = reports.iter().filter(|(at, trouble)| *trouble && at < now);
                       let goes_on = others.any(|(at, _)| now - at < TROUBLE_AGAIN_AFTER);
                       if *is_trouble {
                           prop_assert_eq!(told_at.contains(now), !goes_on);
                       }
                   }
                   for at in &told_at {
                       prop_assert!(reports.contains(&(*at, true)));
                   }
               }
           }

           #[test]
           fn a_platoon_is_known_to_be_where_finns_of_another_company_see_it(
               seed: u64, unit in 0..9_usize, index in 0..PLATOONS, hour in 0..24_u64,
               to in 0..Land::summa().finns.posts.len(), away in 0..40_u8,
               beside in prop::sample::select(vec![
                   Company::ItsOwn, Company::Another, Company::AnotherDivision, Company::Fallen, Company::Nobody,
               ]),
           ) {
               let mut sector = Sector::new(seed);
               sector.steps = hour * HOUR + LOOKS_EVERY;
               let to = Point::from(sector.land.finns.posts[to]);
               let near = Point { east: to.east + f32::from(away), ..to };
               for platoon in sector.units.iter_mut().flat_map(|it| &mut it.platoons) {
                   platoon.men = 0;
               }
               let platoon = &mut sector.units[unit].platoons[index];
               (platoon.men, platoon.at) = (30, to);
               let men = 10;
               match beside {
                   Company::ItsOwn => {
                       let other = &mut sector.units[unit].platoons[(index + 1) % PLATOONS];
                       (other.men, other.at) = (men, near);
                   }
                   Company::Another | Company::Fallen => {
                       let other = &mut sector.units[(unit + 1) % 9].platoons[index];
                       (other.men, other.at) = (if beside == Company::Another { men } else { 0 }, near);
                   }
                   Company::AnotherDivision => sector.beyond.finns = vec![(near, men)],
                   Company::Nobody => {}
               }
               let before = sector.units[unit].believed_at(sector.steps);
               sector.companies_see_each_other();
               let is_seen = matches!(beside, Company::Another | Company::AnotherDivision);
               let seen_at = sector.steps;
               // It goes on alone, and nobody hears of that.
               sector.beyond.finns.clear();
               sector.units[(unit + 1) % 9].platoons[index].men = 0;
               sector.units[unit].platoons[index].at.north += 300.0;
               sector.steps += LOOKS_EVERY;
               sector.companies_see_each_other();
               let company = &sector.units[unit];
               let after = company.believed_at(sector.steps);
               let expected = if is_seen { Some(Place::from(to)) } else { before.platoons[index] };
               prop_assert_eq!(after.platoons[index], expected);
               let located_at = if is_seen { seen_at } else { before.written_at };
               prop_assert_eq!(company.located_at(sector.steps, index), located_at);
               prop_assert_eq!((after.men, after.written_at), (before.men, before.written_at));
               // A newer Report counts more than what others saw before it.
               sector.report(unit, Claim::Holding, &[]);
               let reports = sector.units[unit].dispatches().reports();
               let arrives_at = reports.last().unwrap().arrives_at;
               prop_assume!(arrives_at < u64::MAX && reports.last().unwrap().has_arrived(arrives_at));
               let written = sector.steps;
               prop_assert_eq!(sector.units[unit].located_at(arrives_at, index), written);
           }
       }

    #[test]
    fn soviets_who_break_under_shells_give_up_if_they_are_surrounded() {
        for (behind, gives_up) in [(-300.0, true), (300.0, false)] {
            let mut sector = Sector::new(1);
            let at = sector.army.groups[0].at;
            // Too few for another attack, so the first shells break them.
            sector.army.groups[0].men = 5;
            sector.guns.missions = vec![Mission {
                at: Place::from(at),
                begins_at: sector.steps,
                fort: None,
            }];
            let platoons = &mut sector.units[0].platoons;
            for (platoon, north) in platoons.iter_mut().zip([300.0, behind]) {
                platoon.at.east = at.east;
                platoon.at.north = at.north + north;
            }
            sector.fire_the_guns();
            let group = &sector.army.groups[0];
            assert_eq!(sector.army.prisoners > 0, gives_up);
            assert_eq!(group.men == 0, gives_up);
            assert_eq!(group.is_retreating(), !gives_up);
        }
    }

    #[test]
    fn whoever_the_player_shoots_is_missing_from_the_attack_on_others() {
        for attacks in [false, true] {
            let mut sector = alone(LINE, from_the_line(0.0, -100.0), 0);
            let soviets = sector.army.groups[0].as_attackers();
            let there = sector.army.groups[0].at;
            let platoon = &mut sector.units[1].platoons[2];
            if attacks {
                platoon.attacks(0, soviets, there, FURTHEST_SHOT, FinnishDrill::default());
                sector.army.groups[0].fights = true;
            } else {
                sector.defend(1, 2, 0);
            }
            let losses = sector.soviet_losses();
            for man in 0..10 {
                let hit = sector.formation_of_soviets(0).hit(man);
                sector.is_shot(hit, Person::default(), &[]);
                assert_eq!(sector.dead().last().map(|it| it.at), Some(hit.at));
                assert_eq!(sector.army.groups[0].gaps.last(), Some(&hit.place));
            }
            let fight = sector.units[1].platoons[2].fight.as_ref();
            let left = fight.expect("they still fight").soviets_left();
            assert_eq!((left.0, sector.army.groups[0].men), (40, 40));
            assert_eq!(sector.soviet_losses(), losses + 10);
        }
    }

    #[test]
    fn a_group_that_the_player_shoots_down_goes_back() {
        let mut sector = alone(LINE, from_the_line(0.0, -300.0), 0);
        let mut men = 50;
        while !sector.army.groups[0].is_retreating() {
            assert!(!sector.army.groups[0].is_spent());
            let hit = sector.formation_of_soviets(0).hit(0);
            sector.is_shot(hit, Person::default(), &[]);
            men -= 1;
            assert_eq!(sector.army.groups[0].men, men);
        }
        assert!(men > 0 && sector.army.groups[0].is_spent());
        // Nobody is left to be hit by a late bullet.
        let hit = sector.formation_of_soviets(0).hit(0);
        sector.army.groups[0].men = 0;
        sector.is_shot(hit, Person::default(), &[]);
        assert_eq!(sector.army.groups[0].men, 0);
    }

    #[test]
    fn shells_hit_soviets_in_a_fight_only_within_reach() {
        let men_left = |off_by: f32| {
            let mut sector = Sector::new(1);
            let platoon = &mut sector.units[0].platoons[0];
            let at = Point {
                north: platoon.at.north - 800.0,
                ..platoon.at
            };
            let mut group = Group::arriving(Land::summa(), 50, 0, at);
            group.fights = true;
            platoon.attacks(
                0,
                group.as_attackers(),
                at,
                FURTHEST_SHOT,
                FinnishDrill::default(),
            );
            sector.army.groups = vec![group];
            sector.cut_wires.fill(Some(0));
            let aim = Point {
                north: at.north - off_by,
                ..at
            };
            sector.guns.missions = vec![Mission {
                at: aim.into(),
                begins_at: sector.steps,
                fort: None,
            }];
            for _ in 0..20 {
                sector.fire_the_guns();
            }
            let fight = sector.units[0].platoons[0].fight.as_ref();
            fight.expect("they still fight").soviets_left().0
        };
        assert_eq!(men_left(120.0), 50);
        assert!(men_left(80.0) < 50);
    }

    #[test]
    fn a_fight_teaches_those_who_run_from_it() {
        let mut sector = Sector::new(1);
        let (men, officer) = (sector.units[0].fights(), sector.units[0].officer().fights);
        for index in 0..2 {
            let group = &mut sector.army.groups[index];
            group.fights = true;
            let (soviets, at) = (group.as_attackers(), group.at);
            sector.units[0].platoons[index].attacks(
                index,
                soviets,
                at,
                FURTHEST_SHOT,
                FinnishDrill::default(),
            );
        }
        let fights = |sector: &Sector| {
            let unit = &sector.units[0];
            (unit.fights() - men, unit.officer().fights - officer)
        };
        sector.runs_or_gives_up(0, 0, &[]);
        assert_eq!(fights(&sector), (0, 0));
        sector.runs_or_gives_up(0, 1, &[]);
        assert_eq!(fights(&sector), (1, 1));
        for index in 0..2 {
            let group = &sector.army.groups[index];
            assert!(!group.fights && group.morale.experience() > 0.0);
            assert!(sector.units[0].platoons[index].experience() > 0.0);
        }
        // Whoever runs without a fight learns nothing.
        sector.runs_or_gives_up(0, 2, &[]);
        assert_eq!(sector.units[0].platoons[2].experience(), 0.0);
        assert_eq!(fights(&sector), (1, 1));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        #[test]
        fn a_manual_platoon_does_not_strike_back(
            seed: u64, unit in 0..9_usize, index in 0..PLATOONS, men in 20..30_usize, soviets in 20..200_usize, is_manual: bool,
        ) {
            let mut sector = Sector::new(seed);
            sector.army.groups.truncate(1);
            sector.army.groups[0].men = soviets;
            let drill = FinnishDrill { strikes_back: true, ..FinnishDrill::default() };
            let as_attackers = sector.army.groups[0].as_attackers();
            let platoon = &mut sector.units[unit].platoons[index];
            (platoon.men, platoon.is_manual) = (men, is_manual);
            platoon.is_attacked_by(0, as_attackers, 0, false, drill, &mut sector.random);
            sector.end_fight(unit, index, 0, Outcome::Overrun);
            prop_assert_eq!(sector.units[unit].platoons[index].is_fighting(), !is_manual);
        }
    }

    proptest! {
        /// Whoever commands from above for the first time is noted, and nobody who has done so before.
        #[test]
        fn only_those_who_are_new_above_the_general_are_told(division in 0..Land::on_the_first_day().len(), day in 1..105_u64, seed: u64) {
            let land = Land::on_the_first_day()[division];
            let mut sector = Sector::at(land, seed);
            sector.roll = Roll::on(land, Day(day - 1), 0);
            let before = sector.roll.above.clone();
            sector.steps = day * DAY;
            let known = sector.trace.all().count();
            sector.commands_change(false);
            let names = |it: &crate::Commander| (it.name.clone(), it.leads.clone());
            let above = sector.roll.above.iter().enumerate();
            let new = above.filter(|(_, it)| before.iter().all(|old| names(old) != names(it)));
            let new: Vec<_> = new.map(|(number, _)| Who::Above(number)).collect();
            let told = sector.trace.all().skip(known).map(|(_, it)| it.who);
            let told: Vec<_> = told.filter(|who| matches!(who, Who::Above(_))).collect();
            prop_assert_eq!(told, new);
        }
    }

    #[test]
    fn those_who_break_off_a_fight_learn_from_it_too() {
        let mut sector = Sector::new(1);
        let group = &sector.army.groups[0];
        let (soviets, at) = (group.as_attackers(), group.at);
        sector.units[0].platoons[0].attacks(0, soviets, at, FURTHEST_SHOT, FinnishDrill::default());
        sector.end_fight(0, 0, 0, Outcome::LetGo);
        let platoon = &sector.units[0].platoons[0];
        assert!(!platoon.is_fighting() && platoon.experience() > 0.0);
        assert_eq!(sector.units[0].platoons[1].experience(), 0.0);
    }

    #[test]
    fn a_reserve_is_part_of_the_platoon_at_once() {
        let mut sector = Sector::new(1);
        let (company, platoon) = (sector.units[1].men(), sector.platoon((1, 2)).men());
        sector.reserve_joins((1, 2), 13);
        assert_eq!(sector.platoon((1, 2)).men(), platoon + 13);
        assert_eq!(sector.units[1].men(), company + 13);
        assert_eq!(sector.units[1].standing(), sector.units[1].men());
    }

    proptest::proptest! {
        #[test]
        fn only_enemies_on_both_sides_cut_someone_off(
            enemies in proptest::collection::vec((-900.0f32..900.0, -900.0f32..900.0), 0..6),
        ) {
            let cut_off = is_cut_off(enemies.iter().copied());
            // Left and right are the same to them.
            let mirrored = enemies.iter().map(|(right, back)| (-right, *back));
            proptest::prop_assert_eq!(cut_off, is_cut_off(mirrored));
            // Nobody is cut off by those who are far away.
            let far = enemies.iter().map(|(right, back)| (*right, back + 2_000.0 * back.signum()));
            proptest::prop_assert!(!is_cut_off(far));
            for one_way in [true, false] {
                let some = enemies.iter().filter(|(_, back)| (*back > 0.0) == one_way);
                proptest::prop_assert!(!is_cut_off(some.copied()));
            }
            // Another enemy never opens a way out.
            for left_out in 0..enemies.len() {
                let mut fewer = enemies.clone();
                fewer.remove(left_out);
                proptest::prop_assert!(cut_off || !is_cut_off(fewer.into_iter()));
            }
            // Those straight ahead and straight behind do cut the way.
            let both = [(0.0, 100.0), (0.0, -100.0)];
            proptest::prop_assert!(is_cut_off(enemies.into_iter().chain(both)));
        }
    }

    #[test]
    fn a_quarter_of_a_days_losses_comes_back_that_night_if_all_supply_points_are_held() {
        let night = |lost: usize, taken: &[&str]| {
            let mut sector = Sector::new(1);
            sector.holders.change(|side, at, _| {
                let is_taken = |point: &StrategicPoint| {
                    taken.contains(&point.name.as_str()) && at == Point::from(point.place)
                };
                side == Side::Soviets && Land::summa().points.iter().any(is_taken)
            });
            for platoon in &mut sector.units[2].platoons[..2] {
                platoon.men -= lost / 2;
            }
            sector.receive_supplies();
            let arrived = sector.arrived().unwrap();
            (arrived.men, arrived.shells)
        };
        assert_eq!(night(0, &[]), (0, 1_200));
        assert_eq!(night(2, &[]), (0, 1_200));
        assert_eq!(night(40, &[]), (10, 1_200));
        assert_eq!(night(40, &["Summa", "Hill 65.5"]), (10, 1_200));
        assert_eq!(night(40, &["West supply point"]), (8, 960));
    }

    #[test]
    fn the_soviets_call_the_attack_off_after_five_midnights_without_a_major_point() {
        let mut sector = Sector::new(1);
        let midnights = |sector: &mut Sector, count: usize| {
            for _ in 0..count {
                sector.count_the_nights();
            }
        };
        midnights(&mut sector, 4);
        assert_eq!((sector.nights_held(), sector.winner()), (4, None));
        let summa = Land::summa()
            .setting()
            .points
            .iter()
            .find(|it| it.name == "Summa");
        let summa = Point::from(summa.unwrap().place);
        sector
            .holders
            .change(|side, at, _| side == Side::Soviets && at == summa);
        midnights(&mut sector, 1);
        assert_eq!((sector.nights_held(), sector.winner()), (0, None));
        sector.holders = Holders::at_first(Land::summa());
        midnights(&mut sector, 5);
        assert_eq!(sector.victory(), Some(Victory::CalledOff));
        assert_eq!(sector.winner(), Some(Side::Finns));
        sector.won = Some((Side::Soviets, Victory::Surrender));
        midnights(&mut sector, 1);
        assert_eq!(sector.winner(), Some(Side::Soviets));
    }

    proptest::proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// An attack on a platoon that the Soviet guns don't reach comes without a barrage, and costs no shells.
        #[test]
        fn a_barrage_falls_only_where_the_soviet_guns_reach(
            division in 0..6_usize, seed in 0..9_u64, back in 0.0..25_000.0_f32,
        ) {
            let land = Land::on_the_first_day()[division];
            proptest::prop_assume!(land.soviets.shells_a_day > 0.0);
            let mut sector = Sector::at(land, seed);
            let part = land.front.parts[land.front.parts.len() / 2];
            let at = land.beside(part.into(), (0.0, back));
            let mut group = Group::arriving(land, 50, 0, at);
            (group.doing, group.has_a_barrage) = (Doing::Attacking, true);
            sector.army.groups = vec![group];
            let platoon = &mut sector.units[0].platoons[0];
            (platoon.at, platoon.by_hand) = (at, true);
            let reaches = sector.soviet_guns_reach(at);
            let shells = |sector: &Sector| sector.books(Side::Soviets).used[Good::Shells];
            let before = shells(&sector);
            sector.defend(0, 0, 0);
            let (barrage, _) = sector.units[0].platoons[0].fight.as_ref().unwrap().begins_by_hand().unwrap();
            proptest::prop_assert_eq!(barrage, reaches);
            proptest::prop_assert_eq!(shells(&sector) > before, reaches);
            // It can still come in a later attack.
            proptest::prop_assert_eq!(sector.army.groups[0].has_a_barrage, !reaches);
        }
    }

    #[test]
    fn good_soviet_tactics_attack_with_more_men_behind_their_tanks() {
        let attack = |tactics: SovietTactics| {
            let mut sector = Sector::new(1);
            let at = sector.units[0].platoons[0].at;
            let ahead = |metres: f32| Point {
                north: at.north - metres,
                ..at
            };
            sector.army.groups = [100.0, 150.0, 900.0]
                .map(|metres| {
                    let mut group = Group::arriving(Land::summa(), 50, 2, ahead(metres));
                    group.doing = Doing::Attacking;
                    group
                })
                .to_vec();
            sector.army.tactics = tactics;
            sector.defend(0, 0, 0);
            let soviets = sector.units[0].platoons[0]
                .fight
                .as_ref()
                .unwrap()
                .soviets();
            (soviets.men, soviets.tanks, soviets.behind_tanks)
        };
        let poor = SovietTactics::default();
        assert_eq!(attack(poor), (50, 2, false));
        let masses = SovietTactics {
            masses: true,
            ..poor
        };
        assert_eq!(attack(masses), (100, 4, false));
        let together = SovietTactics {
            keeps_tanks_with_infantry: true,
            ..poor
        };
        assert_eq!(attack(together), (50, 2, true));
    }

    /// The first shells of a mission next to the only Soviets around, who are this far from the nearest
    /// Finns. Returns whether the shells moved onto them.
    fn follows(from_the_finns: f32, off_by: f32, can_tell: bool) -> bool {
        let mut sector = Sector::new(1);
        sector.steps = 12 * HOUR;
        let company = &sector.units[0];
        let nearest = company.platoons.iter().map(|it| it.at);
        let from = nearest.min_by(|a, b| a.north.total_cmp(&b.north)).unwrap();
        for unit in 1..sector.units.len() {
            for platoon in &mut sector.units[unit].platoons {
                platoon.men = 0;
            }
        }
        let at = Point {
            north: from.north - from_the_finns,
            ..from
        };
        sector.army.groups = vec![Group::arriving(Land::summa(), 50, 0, at)];
        if !can_tell {
            sector.cut_wires.fill(Some(0));
            for platoon in &mut sector.units[0].platoons {
                platoon.radio_man = false;
            }
        }
        let aim = Point {
            north: at.north - off_by,
            ..at
        };
        sector.guns.missions.push(Mission {
            at: aim.into(),
            begins_at: sector.steps,
            fort: None,
        });
        sector.correct_the_fire(0);
        sector.guns.missions[0].at == at.into()
    }

    #[test]
    fn a_company_that_can_tell_the_guns_at_once_moves_the_shells_onto_the_enemy_it_sees() {
        assert!(follows(400.0, 300.0, true));
        assert!(!follows(400.0, 300.0, false));
        // Too far from where they were to fall, too close to the Finns, and out of sight.
        assert!(!follows(400.0, 450.0, true));
        assert!(!follows(200.0, 300.0, true));
        assert!(!follows(1_500.0, 300.0, true));
    }

    proptest! {
        #[test]
        fn a_side_wins_once_it_holds_every_major_point_of_the_other(
            finnish in vec(any::<bool>(), Land::summa().points.len()),
            all_of in prop::option::of(prop_oneof![Just(Side::Finns), Just(Side::Soviets)]),
        ) {
            let mut sector = Sector::new(1);
            let points = &Land::summa().points;
            // One side may have lost everything, however the rest is divided.
            let holder = |point: usize| match all_of {
                Some(side) if points[point].belongs_to == side => match side {
                    Side::Finns => Side::Soviets,
                    Side::Soviets => Side::Finns,
                },
                _ if finnish[point] => Side::Finns,
                _ => Side::Soviets,
            };
            for (point, its) in points.iter().enumerate() {
                let place = Point::from(its.place);
                sector.holders.change(|side, at, _| side == holder(point) && at == place);
            }
            let holds_a_major = |side: Side| {
                (0..points.len()).any(|it| {
                    points[it].is_major && points[it].belongs_to == side && holder(it) == side
                })
            };
            let expected = match [Side::Finns, Side::Soviets].map(holds_a_major) {
                [false, _] => Some((Side::Soviets, Victory::Points)),
                [true, false] => Some((Side::Finns, Victory::Points)),
                [true, true] => None,
            };
            prop_assert_eq!(sector.wins(), expected);
        }
    }

    #[test]
    fn finns_who_ran_are_not_wiped_out() {
        let mut sector = Sector::new(1);
        let platoons = |sector: &mut Sector, change: fn(&mut Platoon)| {
            let units = sector.units.iter_mut();
            units.flat_map(|unit| &mut unit.platoons).for_each(change);
        };
        platoons(&mut sector, |it| it.away += std::mem::take(&mut it.men));
        assert_eq!(sector.wins(), None);
        platoons(&mut sector, |it| it.away = 0);
        assert_eq!(sector.wins(), Some((Side::Soviets, Victory::WipedOut)));
    }

    #[test]
    fn engineers_rebuild_a_bunker_in_three_hours_of_darkness() {
        let mut sector = Sector::new(1);
        let units = sector.units.iter().enumerate();
        let mut entrenched = units.filter_map(|(index, unit)| {
            let platoon = unit.platoons.iter().find(|platoon| platoon.is_entrenched());
            platoon.map(|platoon| (index, platoon.at))
        });
        let (unit, at) = entrenched.next().expect("some are in the trenches");
        sector.lost_bunkers = vec![(at, 2)];
        let work = |sector: &mut Sector, pieces: u64| {
            for _ in 0..pieces {
                sector.rebuild_bunkers();
            }
            sector.lost_bunkers.clone()
        };
        let takes = 3 * HOUR / UnitBattle::PIECE;
        assert_eq!(work(&mut sector, takes), [(at, 2)]);
        sector.units[unit].has_engineers = true;
        assert_eq!(work(&mut sector, takes - 1), [(at, 2)]);
        assert_eq!(work(&mut sector, 1), [(at, 1)]);
        sector.steps = 12 * HOUR;
        assert_eq!(work(&mut sector, takes), [(at, 1)]);
        sector.steps = 0;
        assert_eq!(work(&mut sector, takes), []);
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        #[test]
        fn a_cut_wire_leaves_the_radio_or_a_runner_until_engineers_mend_it(
            seed: u64, which in any::<prop::sample::Index>(), waits in 0..3 * HOUR, has_a_radio: bool,
        ) {
            let mut sector = Sector::new(seed);
            sector.army.groups.clear();
            let has_one = |unit: &usize| sector.units[*unit].telephone().is_some();
            let with_one: Vec<usize> = (0..sector.units.len()).filter(has_one).collect();
            let unit = *which.get(&with_one);
            prop_assert_eq!(sector.carrier(unit), Carrier::Telephone);
            sector.cut_wires[sector.units[unit].telephone().unwrap()] = Some(0);
            if !has_a_radio {
                sector.units[unit].loses_radio(RadioHelp::Both);
            }
            let other = if has_a_radio { Carrier::Radio } else { Carrier::Runner };
            for _ in 0..waits {
                sector.army.groups.clear();
                sector.step();
                prop_assert_eq!(sector.carrier(unit), other);
            }
            sector.command(SectorCommand::SendEngineers(unit));
            let sent = sector.steps;
            while sector.carrier(unit) != Carrier::Telephone {
                sector.army.groups.clear();
                sector.step();
                prop_assert!(sector.steps - sent < 3 * HOUR, "nobody mends it");
            }
            // They need five minutes for the wire itself, or a bit less if they are good at it.
            prop_assert!(sector.steps - sent > HOUR / 4, "{}", sector.steps - sent);
        }
    }

    #[test]
    fn engineers_stay_with_a_company_until_everything_is_repaired() {
        let mut sector = Sector::new(1);
        let unit = (0..sector.units.len()).find(|unit| {
            let unit = &sector.units[*unit];
            unit.telephone().is_some() && unit.platoons.iter().any(Platoon::is_entrenched)
        });
        let unit = unit.expect("some have a telephone in a trench");
        let telephone = sector.units[unit].telephone().unwrap();
        let mut entrenched = sector.units[unit].platoons.iter();
        let at = entrenched.find(|it| it.is_entrenched()).unwrap().at;
        sector.units[unit].send_engineers(0);
        sector.units[unit].has_engineers = true;
        sector.cut_wires[telephone] = Some(0);
        sector.lost_bunkers = vec![(at, 1)];
        let has_them = |sector: &mut Sector| {
            sector.engineers_go_back();
            let company = &sector.units[unit];
            assert_eq!(
                company.has_engineers,
                company.dispatches().engineers().is_some()
            );
            company.has_engineers
        };
        assert!(has_them(&mut sector));
        sector.cut_wires[telephone] = None;
        assert!(has_them(&mut sector));
        sector.lost_bunkers.clear();
        let company = Who::Company(unit);
        let sent = sector.happens(company, What::EngineersArrive, []);
        let mended = sector.happens(company, What::WireIsMended, [sent]);
        sector.trace.is_because(Thing::Engineers(company), [sent]);
        sector.trace.is_because(Thing::Repairs(company), [mended]);
        assert!(!has_them(&mut sector));
        let (_, back) = sector.trace.all().last().unwrap();
        assert_eq!(back.what, What::EngineersGoBack);
        assert_eq!(back.causes, [sent, mended]);
    }

    #[test]
    fn soviets_are_faster_on_the_roads_of_a_crossroads_they_hold() {
        let at = |east, north| Point { east, north };
        // On the road, and in the woods far from any crossroads.
        for (from, haste) in [(at(3_700.0, 700.0), 1.25), (at(600.0, 1_200.0), 1.0)] {
            let mut sector = Sector::new(1);
            let mut group = Group::arriving(Land::summa(), 50, 0, from);
            group.follows(crate::soviets::Plan {
                gathers_at: at(from.east, 1_700.0),
                crosses_at: at(from.east, 2_350.0),
                aim: crate::commander::Aim::directly(Land::summa().ground.towns[0]),
            });
            group.goes_to_gather(0, &mut sector.random);
            let mut alone = group.clone();
            sector.army.groups = vec![group];
            assert_eq!(sector.holders.haste(Side::Soviets, from), haste);
            alone.go_on(0, 10.0 * haste, &mut sector.random.clone());
            sector.move_the_soviets(10.0);
            assert_ne!(sector.army.groups[0].at, from);
            assert_eq!(sector.army.groups[0].at, alone.at);
        }
    }

    /// Summa's fields, with only one platoon of Finns and one group of Soviets there.
    fn alone(finns: Point, soviets: Point, tanks: usize) -> Sector {
        let mut sector = Sector::new(1);
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.men = 0;
        }
        let platoon = &mut sector.units[1].platoons[2];
        (platoon.men, platoon.at) = (40, finns);
        let mut group = Group::arriving(Land::summa(), 50, tanks, soviets);
        group.follows(crate::soviets::Plan {
            gathers_at: soviets,
            crosses_at: soviets,
            aim: crate::commander::Aim::directly(Land::summa().ground.towns[0]),
        });
        group.doing = Doing::Attacking;
        sector.army.groups = vec![group];
        sector.army.tactics = SovietTactics::default();
        sector.steps = 12 * HOUR;
        sector
    }

    const LINE: Point = Point {
        east: 3_100.0,
        north: 2_310.0,
    };

    fn from_the_line(east: f32, north: f32) -> Point {
        Point {
            east: LINE.east + east,
            north: LINE.north + north,
        }
    }

    #[test]
    fn infantry_goes_for_a_line_within_a_kilometre_before_it_passes() {
        // How far beside the platoon, how far north of it, and whether it stops them.
        for (east, north, stops) in [
            (-950.0, 0.0, true),
            (-1_050.0, 0.0, false),
            (-700.0, -100.0, true),
            (-700.0, -200.0, false),
            (0.0, -240.0, true),
        ] {
            let from = from_the_line(east, north);
            let mut sector = alone(LINE, from, 0);
            assert_eq!(
                matches!(sector.meets(0), Meets::Finns(at) if at == LINE),
                stops
            );
            sector.move_the_soviets(60.0);
            let closer = sector.army.groups[0].at.distance(LINE) < from.distance(LINE) - 25.0;
            assert!(closer || !stops);
        }
        let mut sector = alone(LINE, from_the_line(-700.0, 0.0), 0);
        sector.units[1].stance = Stance::Withdrawing;
        assert!(matches!(sector.meets(0), Meets::Nobody));
        sector.units[1].stance = Stance::Defending;
        sector.units[1].platoons[2].flees = true;
        assert!(matches!(sector.meets(0), Meets::Nobody));
    }

    #[test]
    fn while_the_line_fights_others_infantry_waits_and_tanks_drive_on() {
        let from = from_the_line(0.0, -100.0);
        let mut sector = alone(LINE, from, 3);
        sector.army.groups.push(sector.army.groups[0].clone());
        sector.defend(1, 2, 1);
        assert!(matches!(sector.meets(0), Meets::ALineThatFights));
        for _ in 0..24 {
            sector.move_the_soviets(5.0);
        }
        let [infantry, _, tanks] = &sector.army.groups[..] else {
            panic!("the tanks are on their own");
        };
        assert_eq!((infantry.men, infantry.tanks, infantry.at), (50, 0, from));
        assert!(tanks.is_only_tanks() && tanks.tanks == 3);
        assert!(tanks.at.north > LINE.north);
    }

    #[test]
    fn a_good_soviet_commander_keeps_the_tanks_with_their_infantry() {
        let mut sector = alone(LINE, from_the_line(0.0, -100.0), 3);
        sector.army.tactics.keeps_tanks_with_infantry = true;
        sector.army.groups.push(sector.army.groups[0].clone());
        sector.defend(1, 2, 1);
        for _ in 0..24 {
            sector.move_the_soviets(5.0);
        }
        let groups = sector.army.groups.iter();
        assert!(
            groups
                .map(|group| (group.men, group.tanks))
                .eq([(50, 3); 2])
        );
        sector.end_fight(1, 2, 1, Outcome::Won);
        assert!(sector.army.groups[1].is_retreating());
        assert!(!sector.army.groups.iter().any(Group::is_only_tanks));
    }

    #[test]
    fn tanks_drive_on_once_their_infantry_is_beaten() {
        let mut sector = alone(LINE, from_the_line(0.0, -100.0), 3);
        sector.defend(1, 2, 0);
        sector.end_fight(1, 2, 0, Outcome::Won);
        let [infantry, tanks] = &sector.army.groups[..] else {
            panic!("the tanks are on their own");
        };
        assert!(infantry.is_retreating() && infantry.tanks == 0);
        assert!(tanks.is_only_tanks() && tanks.doing == Doing::Attacking);
        // A platoon doesn't stop them, but one that goes for them does.
        sector.begin_fights();
        assert!(!sector.units[1].is_fighting());
        sector.army.groups.remove(0);
        sector.units[1].stance = Stance::Attacking;
        sector.begin_fights();
        assert!(sector.units[1].is_fighting());
        sector.end_fight(1, 2, 0, Outcome::Won);
        assert_eq!(sector.army.groups.len(), 1);
        assert!(sector.army.groups[0].is_retreating());
    }

    #[test]
    fn lone_tanks_are_destroyed_only_by_men_close_by() {
        for (metres, all_left) in [(20.0, false), (40.0, true)] {
            let mut sector = alone(LINE, from_the_line(0.0, metres), 0);
            (sector.army.groups[0].men, sector.army.groups[0].tanks) = (0, 4);
            for _ in 0..40 {
                sector.hunt_lone_tanks();
            }
            assert_eq!(sector.army.groups[0].tanks == 4, all_left);
        }
    }

    #[test]
    fn lone_tanks_are_seen_apart_from_infantry() {
        let mut sector = alone(LINE, from_the_line(0.0, -300.0), 0);
        let mut tanks = Group::arriving(Land::summa(), 0, 3, from_the_line(100.0, -300.0));
        tanks.doing = Doing::Attacking;
        sector.army.groups.push(tanks);
        let seen = sector.seen_by(1);
        let counted: Vec<_> = seen.iter().map(|seen| (seen.men, seen.tanks)).collect();
        assert_eq!(counted, [(50, 0), (0, 3)]);
        assert!(!is_known(seen[0], seen[1]) && !is_known(seen[1], seen[0]));
        assert_eq!(sector.estimate(seen[1], 1.0).men, 0);
        let more = Sighting {
            tanks: 6,
            ..seen[1]
        };
        assert!(is_known(seen[1], seen[1]) && !is_known(more, seen[1]));
    }

    #[test]
    fn a_platoon_remembers_for_an_hour_whom_it_saw_and_only_where_they_were_last() {
        let mut sector = alone(LINE, from_the_line(0.0, -300.0), 0);
        sector.army.groups[0].men = 56;
        let look = |sector: &mut Sector, minutes: u64| {
            sector.steps += steps_in(minutes * 60);
            sector.platoons_look_around();
            sector.enemies_seen_by((1, 2)).to_vec()
        };
        let first = look(&mut sector, 0);
        assert_eq!((first.len(), first[0].men), (1, 60));
        assert_eq!(first[0].at, sector.army.groups[0].place());
        sector.army.groups[0].at = from_the_line(100.0, -200.0);
        let again = look(&mut sector, 1);
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].at, sector.army.groups[0].place());
        // Nobody sees them any more, but they are still remembered.
        sector.army.groups[0].at = from_the_line(0.0, -3_000.0);
        assert_eq!(look(&mut sector, 59), again);
        assert_eq!(look(&mut sector, 1), []);
        // Another platoon has seen nobody, and neither has one that is gone.
        assert_eq!(sector.enemies_seen_by((1, 1)), []);
        sector.army.groups[0].at = from_the_line(0.0, -300.0);
        sector.units[1].platoons[2].men = 0;
        assert_eq!(look(&mut sector, 1), []);
    }

    proptest! {
        /// A company that sees Soviets before another division writes about them for a reason that is known.
        #[test]
        fn a_company_has_a_reason_to_write_about_soviets_before_another_division(
            away in 50.0..300.0_f32, men in 60..500_usize,
        ) {
            let mut sector = alone(LINE, from_the_line(0.0, -away), 0);
            sector.army.groups[0].men = men;
            sector.beyond.soviets = std::mem::take(&mut sector.army.groups);
            sector.look_around();
            let is_about_them = |it: &crate::Happening| matches!(it.what, What::Writes { claim: Claim::Spotted(_), .. });
            prop_assert!(sector.trace.all().any(|(_, it)| is_about_them(it)));
            prop_assert!(!crate::unexpected(&sector.trace).any(|(_, it)| is_about_them(it)));
        }
    }

    #[test]
    fn a_company_knows_its_own_reports_and_what_the_platoon_saw() {
        let mut sector = alone(LINE, from_the_line(0.0, -300.0), 0);
        let elsewhere = Sighting {
            at: from_the_line(2_000.0, -300.0).into(),
            men: 80,
            tanks: 0,
            seen_at: sector.steps,
        };
        sector.report(1, Claim::Spotted(elsewhere), &[]);
        assert_eq!(sector.enemies_known_to_a_company((1, 2)), []);
        sector.platoons_look_around();
        let own = sector.enemies_seen_by((1, 2)).to_vec();
        assert_eq!(sector.enemies_known_to_a_company((1, 2)), own);
        assert_eq!(sector.enemies_known_to_a_company((1, 3)), []);
        // The rest comes with the Report, and only to that company.
        sector.steps = sector.units[1].dispatches().reports()[0].arrives_at;
        assert_eq!(sector.enemies_known_to_a_company((1, 2)).len(), 2);
        assert_eq!(sector.enemies_known_to_a_company((1, 3)).len(), 1);
        assert_eq!(sector.enemies_known_to_a_company((2, 2)), []);
        assert_eq!(sector.known_enemies().len(), 1);
    }

    #[test]
    fn whoever_holds_a_place_waits_for_an_attack_there() {
        let at = Point::from(Land::summa().ground.towns[0]);
        let finns = Point {
            north: at.north + 200.0,
            ..at
        };
        for (stance, leaves) in [(Stance::Attacking, false), (Stance::Defending, true)] {
            let mut sector = alone(finns, at, 0);
            sector.army.groups[0].doing = Doing::Holding;
            sector.units[1].stance = stance;
            sector.move_the_soviets(30.0);
            assert_eq!(sector.army.groups[0].at != at, leaves);
            // The attack is the platoon's own, and not the other way around.
            sector.begin_fights();
            assert_eq!(sector.units[1].is_fighting(), !leaves);
        }
    }

    #[test]
    fn a_company_attacks_together() {
        let at = Point::from(Land::summa().ground.towns[0]);
        let finns = Point {
            north: at.north + 200.0,
            ..at
        };
        for (behind, waits) in [(300.0, false), (900.0, true)] {
            let mut sector = alone(finns, at, 0);
            sector.army.groups[0].doing = Doing::Holding;
            sector.units[1].stance = Stance::Attacking;
            let last = &mut sector.units[1].platoons[3];
            last.men = 40;
            last.at = Point {
                north: finns.north + behind,
                ..finns
            };
            last.sets_out(at, 0);
            sector.units[1].men_here = 80;
            sector.units[1].platoons[2].sets_out(at, 0);
            sector.begin_fights();
            assert_eq!(sector.units[1].is_fighting(), !waits);
            assert_eq!(
                sector.wait_for_the_others(1),
                [false, false, waits, false, false, false]
            );
            sector.move_the_finns(5.0);
            let platoons = &sector.units[1].platoons;
            assert_eq!(platoons[2].at == finns, waits || platoons[2].is_fighting());
            assert!(platoons[3].at.north < finns.north + behind || !waits);
        }
    }

    #[test]
    fn a_company_without_a_radio_asks_for_what_it_lacks() {
        let whole = |now| Lines {
            now,
            cut_wires: &[None; TELEPHONES],
        };
        let cut = |now| Lines {
            now,
            cut_wires: &[Some(0); TELEPHONES],
        };
        let mut sector = Sector::new(1);
        let mut now = 0;
        assert_eq!(sector.units[0].asks_for_radio(cut(now)), None);
        for help in [RadioHelp::Radio, RadioHelp::RadioMan, RadioHelp::Both] {
            let unit = &mut sector.units[0];
            unit.loses_radio(help);
            assert_eq!(unit.carrier(cut(now)), Carrier::Runner);
            assert_eq!(unit.asks_for_radio(cut(now)), Some(help));
            assert_eq!(unit.asks_for_radio(cut(now + 1)), None);
            // A Runner may not have got there, but a call has.
            assert_eq!(unit.asks_for_radio(whole(now + 3 * HOUR)), Some(help));
            assert_eq!(unit.asks_for_radio(cut(now + 9 * HOUR)), None);
            sector.steps = now;
            sector.command(SectorCommand::SendRadio(0, help));
            let (sent, _) = sector.units[0].dispatches().radio().unwrap();
            now = sent.arrives_at;
            let mut random = SeededRandom::new(1);
            let unit = &mut sector.units[0];
            unit.receive(cut(now - 1), &mut random);
            assert_eq!(unit.carrier(cut(now - 1)), Carrier::Runner);
            unit.receive(cut(now), &mut random);
            assert_eq!(unit.carrier(cut(now)), Carrier::Radio);
            assert_eq!(unit.asks_for_radio(cut(now)), None);
        }
    }

    #[test]
    fn a_company_shares_its_rounds_among_its_platoons_and_loses_those_they_take() {
        let mut sector = alone(LINE, from_the_line(0.0, -100.0), 0);
        let which = (1, 2);
        sector.units[1].platoons[0].men = 120;
        let all = sector.units[1].stores.rounds();
        assert_eq!(
            sector.rounds_for(which),
            Rations {
                ours: (all / 4.0) as u32,
                theirs: 0
            }
        );
        sector.takes_rounds(
            which,
            Rations {
                ours: 400,
                theirs: 10,
            },
        );
        assert!((sector.units[1].stores.rounds() - all + 400.0).abs() < 0.1);
        sector.begin_fights();
        assert!(sector.platoon(which).is_fighting());
        let theirs = sector.army.groups[0].stores.rounds();
        assert_eq!(sector.rounds_for(which).theirs, theirs as u32);
        sector.takes_rounds(
            which,
            Rations {
                ours: 0,
                theirs: 400,
            },
        );
        assert!((sector.army.groups[0].stores.rounds() - theirs + 400.0).abs() < 0.1);
        assert_eq!(sector.fire_of(which), Odds::EVEN);
        sector.army.groups[0].stores.goods = Goods::default();
        assert_eq!(
            sector.fire_of(which),
            Odds {
                ours: 1.0,
                theirs: 0.0
            }
        );
        sector.units[1].stores.goods = Goods::default();
        assert_eq!(
            sector.fire_of(which),
            Odds {
                ours: 0.0,
                theirs: 0.0
            }
        );
    }

    #[test]
    fn a_fight_uses_up_the_rounds_of_both_sides() {
        let mut sector = Sector::new(1);
        let shooting = |sector: &Sector| {
            sector.every_platoon().find_map(|which| {
                let platoon = sector.platoon(which);
                let fight = platoon.fight.as_ref()?;
                let (ours, theirs) = fight.rounds_fired(platoon.men);
                (ours > 0.0 && theirs > 0.0).then_some((which.0, fight.group))
            })
        };
        while shooting(&sector).is_none() {
            assert!(!sector.is_day_over());
            sector.step();
        }
        let (unit, group) = shooting(&sector).unwrap();
        let left = |sector: &Sector| {
            let stores = [
                &sector.units[unit].stores,
                &sector.army.groups[group].stores,
            ];
            stores.map(Stores::rounds)
        };
        let before = left(&sector);
        for _ in 0..steps_in(30) {
            sector.step();
        }
        let after = left(&sector);
        for side in 0..2 {
            let used = before[side] - after[side];
            assert!((10.0..2_000.0).contains(&used), "{before:?} {after:?}");
        }
    }

    #[test]
    fn new_men_wait_until_the_player_can_take_them_in_or_leaves() {
        let mut sector = Sector::new(1);
        let platoon = &mut sector.units[1].platoons[2];
        (platoon.men, platoon.by_hand) = (26, true);
        assert!((0..12).all(|_| sector.man_joins(1)));
        // It is full then, and so are the others.
        assert!(!sector.man_joins(1));
        assert_eq!((sector.platoon((1, 2)).men, sector.join_by_hand), (26, 12));
        let mut other = sector.clone();
        assert_eq!(
            (other.men_join_by_hand(), other.men_join_by_hand()),
            (12, 0)
        );
        sector.those_who_wait_join();
        assert_eq!((sector.platoon((1, 2)).men, sector.join_by_hand), (38, 0));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        #[test]
        fn whoever_gets_away_on_the_way_back_is_caught_again_only_after_the_march(
            aside in -400.0..400.0_f32, away in 10.0..CATCHES_WITHIN, marches in 200.0..1_500.0_f32,
            is_there: bool,
        ) {
            let mut sector = alone(from_the_line(aside, 0.0), from_the_line(aside, -away), 0);
            sector.units[1].stance = Stance::Withdrawing;
            let rear = from_the_line(aside, marches);
            sector.units[1].platoons[2].sets_out(rear, sector.steps);
            sector.begin_fights();
            prop_assert!(sector.units[1].is_fighting());
            sector.stops_fighting((1, 2));
            sector.begin_fights();
            prop_assert!(!sector.units[1].is_fighting());
            let steps = sector.steps;
            let platoon = &mut sector.units[1].platoons[2];
            if is_there {
                for _ in 0..2 * 60 * 60 {
                    platoon.moves(steps, 1.0);
                }
                prop_assert_eq!(platoon.at, rear);
            }
            platoon.sets_out(from_the_line(aside, marches + 200.0), steps);
            let at = platoon.at;
            sector.army.groups[0].at = Point { north: at.north - away, ..at };
            sector.begin_fights();
            prop_assert!(sector.units[1].is_fighting());
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// The next one is not known to anyone above and can't be removed for having no Standing yet.
        #[test]
        fn a_general_whom_nobody_above_trusts_is_replaced(
            which in any::<prop::sample::Index>(), seed in 0..9_u64, standing in 0..=100_i32,
        ) {
            let mut sector = Sector::at(*which.get(Land::on_the_first_day()), seed);
            sector.relations.standing = standing;
            sector.end_the_day();
            let verdict = sector.verdict.unwrap();
            let is_removed = sector.loses_its_general();
            prop_assert_eq!(is_removed, standing < crate::relations::COMMANDER_REMOVED_BELOW);
            prop_assert!(sector.next_day());
            let left = if is_removed { 0 } else { (standing + verdict.standing).min(100) };
            prop_assert_eq!(sector.relations().standing, left);
            sector.end_the_day();
            prop_assert!(!is_removed || !sector.loses_its_general());
        }
    }
}
