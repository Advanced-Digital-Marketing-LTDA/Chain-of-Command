//! Many Sectors next to each other. Between two meetings of theirs, each is calculated for itself, on
//! whichever core has nothing to do. They always meet at the same steps and in the same order, so the
//! same seed always gives the same War.

use std::num::NonZero;
use std::sync::{Arc, LazyLock};
use std::thread;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::air::AirForce;
use crate::army_desk::ArmyDesk;
use crate::border::{Area, Beyond, Prey};
use crate::corps::Desk;
use crate::crew::{Crew, Look, Shared};
use crate::day::{DAY, HOUR};
use crate::engineers::ArmyEngineers;
use crate::forts::forts_are_shared;
use crate::front::ENOUGH_TO_LEAD;
use crate::high_command::HighCommand;
use crate::intelligence::Intelligence;
use crate::long_war::{stations_are_watched, who_arrives, works_are_shared};
use crate::outcome::Outcome;
use crate::points::Holders;
use crate::railways::Railways;
use crate::supply::Books;
use crate::supreme::SupremeDesk;
use crate::war::steps_in;
use crate::{
    AirCover, AirOrder, AirOutlook, AirPlan, AirReport, AirRequest, Aircraft, Airfield,
    ArmyCommand, Automation, EnemyUnit, Fleet, General, Land, OnTheWay, Place, PlannedMission,
    Repair, Roll, Sector, SeededRandom, Side, Station, StrategicPoint, SupremeCommand, Victory,
};

/// How often neighbours learn where the others are, and Soviets can go over from one to the other.
pub(crate) const MEETS_EVERY: u64 = steps_in(60);

/// All cores but the one that draws the game and calculates the player's own Sector.
static CREW: LazyLock<Arc<Crew>> = LazyLock::new(|| {
    let cores = thread::available_parallelism().map_or(1, NonZero::get);
    Arc::new(Crew::of(cores.saturating_sub(1).max(1)))
});

/// A Sector that the AI commands on both sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Quarter {
    pub sector: Sector,
    pub general: General,
}

/// Every Sector of the front except the player's.
#[derive(Debug)]
pub struct WholeFront {
    /// Every Sector, the player's too.
    lands: Vec<Land>,
    /// Who commands in each.
    rolls: Vec<Roll>,
    /// The player's is missing.
    quarters: Vec<Option<Arc<Shared<Quarter>>>>,
    /// Up to where every Sector has been calculated, or is being calculated now.
    next_meeting: u64,
    /// Who held what when they last met, and what has been taken since the time before.
    holders: Vec<Holders>,
    taken: Vec<Taken>,
    /// Who was left in each of them when they last met.
    left: Vec<Left>,
    high_command: HighCommand,
    outcome: Outcome,
    railways: Railways,
    engineers: ArmyEngineers,
    air_force: AirForce,
    intelligence: Intelligence,
    /// Of the player, while they are a Corps General.
    pub(crate) desk: Desk,
    /// Of the player, while they are the General of the Army.
    pub(crate) army_desk: ArmyDesk,
    /// Of the player, since they have first been the Supreme Commander.
    pub(crate) supreme_desk: SupremeDesk,
    crew: Arc<Crew>,
}

/// What a save holds of it.
#[derive(Deserialize)]
struct Saved {
    lands: Vec<Land>,
    rolls: Vec<Roll>,
    next_meeting: u64,
    holders: Vec<Holders>,
    high_command: HighCommand,
    outcome: Outcome,
    railways: Railways,
    engineers: ArmyEngineers,
    air_force: AirForce,
    intelligence: Intelligence,
    desk: Desk,
    army_desk: ArmyDesk,
    supreme_desk: SupremeDesk,
    quarters: Vec<Option<Quarter>>,
}

/// A Strategic Point that has just been taken, and who has it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The number of its Sector.
    pub sector: usize,
    /// Its number there.
    pub point: usize,
    pub by: Side,
}

/// Anti-aircraft guns of a division that can be moved: the number that an Order names, where they are, how large they
/// are in millimetres, and how many.
pub type GunsToMove = (usize, Place, u32, usize);

/// What everyone can ask of a division at any time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Left {
    pub anyone: bool,
    /// Whether there is a platoon with enough men for the player to lead.
    pub a_platoon: bool,
    /// What is broken there.
    pub repairs: Vec<Repair>,
    pub guns: Vec<GunsToMove>,
}

impl Left {
    fn of(sector: &Sector, number: usize, railways: &Railways) -> Self {
        let strongest = sector.platoon(sector.strongest_platoon());
        Self {
            anyone: sector.has_anyone_left(),
            a_platoon: strongest.everyone() >= ENOUGH_TO_LEAD,
            repairs: railways.all_repairs(number, sector),
            guns: sector.guns_to_move().collect(),
        }
    }
}

impl Quarter {
    fn new(land: Land, seed: u64) -> Self {
        let mut sector = Sector::at(land, seed);
        let general = General::new(&mut sector);
        Self { sector, general }
    }

    /// Goes on up to this step, and begins a new day first if the last one is over.
    fn goes_on(&mut self, until: u64) {
        let is_over = self.sector.ending().is_some();
        if is_over && self.sector.next_day() {
            if self.is_led_by_the_ai() {
                self.general.plan_the_day(&mut self.sector);
            }
            self.sector.forgets_all_but_the_last_day();
        }
        while self.sector.steps() < until && self.sector.ending().is_none() {
            let alerts = self.sector.step();
            if self.is_led_by_the_ai() {
                self.general.acts_on(&alerts, &mut self.sector);
            } else {
                self.general
                    .asks_for_aircraft_alone(&alerts, &mut self.sector);
            }
        }
    }

    fn is_led_by_the_ai(&self) -> bool {
        self.sector.chosen_for_the_general() != Some(false)
    }

    pub(crate) fn is_automated_as(&mut self, automation: &Automation, division: usize) {
        let was_led = self.is_led_by_the_ai();
        self.sector.is_automated_as(automation, division);
        if !was_led && self.is_led_by_the_ai() {
            self.general.takes_over(&self.sector);
        }
    }
}

impl WholeFront {
    /// These Sectors. One of them can be the player's own, which isn't in here.
    pub fn new(seed: u64, lands: &[Land], own: Option<usize>) -> Self {
        Self::with(seed, lands, own, Arc::clone(&CREW))
    }

    fn with(seed: u64, lands: &[Land], own: Option<usize>, crew: Arc<Crew>) -> Self {
        let mut random = SeededRandom::new(seed);
        // They are all in the same winter.
        let lands = lands.iter().map(|land| land.in_the_winter_of(seed));
        let lands: Vec<Land> = lands.collect();
        let quarters = lands.iter().enumerate().map(|(number, land)| {
            let seed = random.next_u64();
            let is_there = Some(number) != own;
            is_there.then(|| {
                let mut quarter = Quarter::new(*land, seed);
                quarter.is_automated_as(&Automation::default(), number);
                quarter
            })
        });
        let quarters = quarters.collect();
        let holders = lands.iter().map(|land| Holders::at_first(*land));
        let mut saved = Saved {
            rolls: lands.iter().map(|it| Roll::at_first(*it)).collect(),
            next_meeting: 0,
            holders: holders.collect(),
            high_command: HighCommand::new(lands.len(), random.next_u64()),
            outcome: Outcome::default(),
            railways: Railways::new(random.next_u64()),
            engineers: ArmyEngineers::new(),
            air_force: AirForce::new(random.next_u64()),
            desk: Desk::new(random.next_u64()),
            supreme_desk: SupremeDesk::new(&ArmyDesk::new(0), 0),
            army_desk: ArmyDesk::new(random.next_u64()),
            intelligence: Intelligence::new(random.next_u64()),
            quarters,
            lands,
        };
        saved.supreme_desk = SupremeDesk::new(&saved.army_desk, random.next_u64());
        Self::of(saved, crew)
    }

    fn of(saved: Saved, crew: Arc<Crew>) -> Self {
        let quarters = saved.quarters.iter();
        let left = quarters.enumerate().map(|(number, it)| {
            it.as_ref().map_or_else(Left::default, |it| {
                Left::of(&it.sector, number, &saved.railways)
            })
        });
        let left = left.collect();
        let shared = |quarter: Option<Quarter>| quarter.map(|it| Arc::new(Shared::new(it)));
        Self {
            left,
            lands: saved.lands,
            rolls: saved.rolls,
            next_meeting: saved.next_meeting,
            holders: saved.holders,
            taken: Vec::new(),
            high_command: saved.high_command,
            outcome: saved.outcome,
            railways: saved.railways,
            engineers: saved.engineers,
            air_force: saved.air_force,
            intelligence: saved.intelligence,
            desk: saved.desk,
            army_desk: saved.army_desk,
            supreme_desk: saved.supreme_desk,
            quarters: saved.quarters.into_iter().map(shared).collect(),
            crew,
        }
    }

    /// Every division in the line that it holds now.
    pub fn lands(&self) -> &[Land] {
        &self.lands
    }

    /// Who commands in each of them.
    pub fn rolls(&self) -> &[Roll] {
        &self.rolls
    }

    /// Who was left in each division when all Sectors last met. Nobody has to wait for it.
    pub(crate) fn left(&self) -> &[Left] {
        &self.left
    }

    /// What was broken in this division when all Sectors last met. Nobody has to wait for it.
    pub fn repairs(&self, number: usize) -> &[Repair] {
        &self.left[number].repairs
    }

    /// The anti-aircraft guns that this division had then.
    pub fn guns_to_move(&self, number: usize) -> &[GunsToMove] {
        &self.left[number].guns
    }

    /// Every airfield of both sides.
    pub fn airfields(&self) -> &[Airfield] {
        self.air_force.airfields()
    }

    /// How many Sectors there are, with the player's.
    pub fn sectors(&self) -> usize {
        self.lands.len()
    }

    /// The number of the player's Sector, if there is one.
    pub fn own(&self) -> Option<usize> {
        self.quarters.iter().position(Option::is_none)
    }

    /// Up to where every Sector has been calculated, or is being calculated now.
    pub(crate) fn next_meeting(&self) -> u64 {
        self.next_meeting
    }

    /// The player leaves their own Sector, which goes on up to the next meeting without them, and gets the
    /// one with this number as it is then.
    pub(crate) fn changes_places(&mut self, mut left: Quarter, to: usize) -> Quarter {
        let from = self.own().expect("the player has a Sector");
        left.goes_on(self.next_meeting);
        self.left[from] = Left::of(&left.sector, from, &self.railways);
        self.quarters[from] = Some(Arc::new(Shared::new(left)));
        let there = self.quarters[to].take().expect("it isn't the player's");
        there.look().clone()
    }

    /// Whether the player's Sector, which is at this step now, can take another one without having to wait
    /// for the others.
    pub(crate) fn is_ready_after(&self, steps: u64) -> bool {
        steps + 1 < self.next_meeting || self.quarters.iter().flatten().all(|it| it.is_done())
    }

    /// Follows the player's Sector, which has just taken a step. The others are always calculated up to
    /// the next meeting while it is still on its way there. Returns whether the Finns have lost a Strategic
    /// Point anywhere since they last met.
    pub(crate) fn go_along(&mut self, own: &mut Sector) -> bool {
        if own.steps() != self.next_meeting {
            return false;
        }
        self.meet(Some(own));
        self.set_out();
        self.taken.iter().any(|taken| taken.by == Side::Soviets)
    }

    /// The player is the Supreme Commander from now on.
    pub(crate) fn has_a_supreme_commander(&mut self, own: &mut Sector) {
        let mut quarters = all(&self.quarters);
        self.supreme_desk
            .begins(&mut with_the_players(&mut quarters, own), &self.desk);
    }

    /// What lies on the desk of the Supreme Commander.
    pub fn supreme_desk(&self) -> &SupremeDesk {
        &self.supreme_desk
    }

    pub(crate) fn command_as_supreme(&mut self, command: SupremeCommand, now: u64) {
        self.supreme_desk
            .command(command, &self.rolls, &self.lands, now);
    }

    /// The player leads the corps or the army with this name from now on, or neither.
    pub(crate) fn is_led(&mut self, corps: Option<String>, army: Option<String>, own: &mut Sector) {
        let mut quarters = all(&self.quarters);
        let mut sectors = with_the_players(&mut quarters, own);
        // Whoever leaves one of them gives its divisions back first.
        let (desk, high_command) = (&mut self.desk, &mut self.high_command);
        if army.is_none() {
            self.army_desk
                .is_led(None, &mut sectors, high_command, desk);
        }
        desk.is_led(corps, &mut sectors);
        if army.is_some() {
            self.army_desk
                .is_led(army, &mut sectors, high_command, desk);
        }
    }

    /// What lies on the desk of the player, while they are a Corps General.
    pub fn desk(&self) -> &Desk {
        &self.desk
    }

    /// What lies on the desk of the player, while they are the General of the Army.
    pub fn army_desk(&self) -> &ArmyDesk {
        &self.army_desk
    }

    pub(crate) fn command_army(&mut self, command: ArmyCommand, now: u64) {
        let rolls: Vec<&Roll> = self.rolls.iter().collect();
        self.army_desk.command(command, &rolls, now);
    }

    /// Who has won the War, and how, once it is over everywhere.
    pub fn won(&self) -> Option<(Side, Victory)> {
        self.outcome.won()
    }

    /// When the Soviets win if they keep the whole city until then, or nothing while they don't have it.
    pub fn city_falls_at(&self) -> Option<u64> {
        self.outcome.city_falls_at()
    }

    /// Has every Sector go on up to this step or a little further, if none of them is the player's. It stops
    /// where the War is over.
    pub fn go_on(&mut self, until: u64) {
        while self.next_meeting < until && self.won().is_none() {
            self.meet(None);
            self.set_out();
        }
    }

    fn set_out(&mut self) {
        self.next_meeting += MEETS_EVERY;
        let until = self.next_meeting;
        for quarter in self.quarters.iter().flatten() {
            quarter.is_worked_on(&self.crew, move |quarter| quarter.goes_on(until));
        }
    }

    fn all(&self) -> Vec<Option<Look<'_, Quarter>>> {
        all(&self.quarters)
    }

    /// Sectors look at each other, and Soviets go over to where they belong.
    fn meet(&mut self, mut own: Option<&mut Sector>) {
        self.divisions_arrive(own.as_deref());
        let holders = self.meets(own.as_deref_mut());
        self.rolls = self.rolls_with(own.as_deref());
        self.left = self.who_is_left(own.as_deref());
        let sectors = holders.iter().zip(&self.holders).enumerate();
        let taken = sectors.flat_map(|(sector, (now, before))| {
            now.taken_since(before).map(move |(point, by)| Taken {
                sector,
                point: now.land().number_of(point),
                by,
            })
        });
        self.taken = taken.collect();
        self.lands = holders.iter().map(Holders::land).collect();
        self.holders = holders;
    }

    fn rolls_with(&self, own: Option<&Sector>) -> Vec<Roll> {
        let own = own.map(|it| it.roll.clone());
        let quarters = self.all().into_iter();
        let rolls = quarters.map(|it| match it {
            Some(quarter) => quarter.sector.roll.clone(),
            None => own.clone().expect("only the player's Sector is missing"),
        });
        rolls.collect()
    }

    fn who_is_left(&self, own: Option<&Sector>) -> Vec<Left> {
        let quarters = self.all().into_iter().enumerate();
        let left = quarters.map(|(number, it)| {
            let sector = it.as_ref().map(|it| &it.sector).or(own);
            sector.map_or_else(Left::default, |it| Left::of(it, number, &self.railways))
        });
        left.collect()
    }

    /// New divisions take their place on the front. They come after all others.
    fn divisions_arrive(&mut self, own: Option<&Sector>) {
        if !self.next_meeting.is_multiple_of(DAY) {
            return;
        }
        let (new, automation) = {
            let quarters = all(&self.quarters);
            let sectors: Vec<&Sector> = quarters
                .iter()
                .map(|it| match it {
                    Some(quarter) => &quarter.sector,
                    None => own.expect("only the player's Sector is missing"),
                })
                .collect();
            let automation = sectors[0].automation.clone();
            let new = who_arrives(self.next_meeting, &sectors, self.high_command.random());
            (new, automation)
        };
        for mut sector in new {
            let general = General::new(&mut sector);
            self.lands.push(sector.land);
            self.holders.push(sector.holders.clone());
            self.high_command.has_another();
            let mut quarter = Quarter { sector, general };
            quarter.is_automated_as(&automation, self.quarters.len());
            self.quarters.push(Some(Arc::new(Shared::new(quarter))));
        }
    }

    /// Returns who holds what now.
    fn meets(&mut self, own: Option<&mut Sector>) -> Vec<Holders> {
        let mut quarters = all(&self.quarters);
        let mut own = own;
        if let Some(own) = &own {
            for (division, quarter) in quarters.iter_mut().enumerate() {
                let quarter = quarter.as_mut();
                if let Some(quarter) = quarter.filter(|it| it.sector.automation != own.automation) {
                    quarter.is_automated_as(&own.automation, division);
                }
            }
        }
        let mut sectors: Vec<&mut Sector> = quarters
            .iter_mut()
            .map(|quarter| match quarter {
                Some(quarter) => &mut quarter.sector,
                None => own.take().expect("only the player's Sector is missing"),
            })
            .collect();
        soviets_go_over(&mut sectors);
        if sectors.iter().all(|sector| sector.has_generals_above()) {
            let plans = self.high_command.goes_on(self.next_meeting, &mut sectors);
            self.desk.goes_on(
                self.next_meeting,
                &mut sectors,
                &mut self.high_command,
                plans.as_deref(),
            );
            self.army_desk.goes_on(
                self.next_meeting,
                &mut sectors,
                &mut self.high_command,
                &self.desk,
                plans.as_deref(),
            );
            self.supreme_desk.goes_on(
                self.next_meeting,
                &mut sectors,
                &mut self.high_command,
                (&self.desk, &self.army_desk),
                plans.is_some(),
            );
            let top = &self.high_command.from_the_top;
            let weighs = |division, land| top.weighs_for_supply(division, land);
            self.railways.go_on(self.next_meeting, &mut sectors, weighs);
            if self.next_meeting.is_multiple_of(HOUR) {
                self.engineers.go_on(&mut sectors);
            }
            stations_are_watched(&mut sectors);
            forts_are_shared(&mut sectors);
            works_are_shared(&mut sectors);
            self.air_force
                .bombs_cut(self.next_meeting, &mut self.railways);
            self.air_force
                .goes_on(self.next_meeting, &mut sectors, &mut self.desk);
            let sent = self.supreme_desk.takes_aircraft();
            self.air_force.sends_elsewhere(sent, self.next_meeting);
            self.intelligence.goes_on(
                self.next_meeting,
                &sectors,
                &mut self.desk,
                &mut self.army_desk,
            );
            self.outcome.is_judged(self.next_meeting, &mut sectors);
        }
        let areas: Vec<Option<Area>> = sectors.iter().map(|sector| sector.area()).collect();
        let mut beyond = vec![Beyond::default(); sectors.len()];
        for (here, there) in pairs(sectors.len()) {
            if let Some(area) = areas[here] {
                sectors[there].known_to(area, &mut beyond[here]);
            }
        }
        let holders = sectors
            .iter()
            .map(|sector| sector.holders.clone())
            .collect();
        for (sector, beyond) in sectors.into_iter().zip(beyond) {
            sector.beyond = beyond;
        }
        holders
    }

    /// What was taken in the minute before the Sectors last met, anywhere on the front.
    pub fn taken(&self) -> &[Taken] {
        &self.taken
    }

    /// How many aircraft the Finns and the Soviets have lost over the front.
    pub fn aircraft_lost(&self) -> (usize, usize) {
        self.air_force.lost()
    }

    /// The aircraft of this kind that the corps with this name has.
    pub fn fleet(&self, corps: &str, aircraft: Aircraft) -> Fleet {
        self.air_force.fleet(corps, aircraft, self.next_meeting)
    }

    /// Aircraft that the Supreme Commander has sent to another corps, and that aren't there yet.
    pub fn aircraft_on_the_way(&self) -> Vec<OnTheWay> {
        self.air_force.on_the_way()
    }

    /// What the divisions of the player's corps have asked for and have no answer to.
    pub fn air_requests(&self) -> &[AirRequest] {
        self.air_force.requests()
    }

    /// What every corps has decided about aircraft since midnight, the last one at the end.
    pub fn air_orders(&self) -> &[AirOrder] {
        self.air_force.orders()
    }

    /// What every corps has planned and hasn't sent out yet.
    pub fn air_plans(&self) -> impl Iterator<Item = &PlannedMission> {
        self.air_force.planned()
    }

    /// What Headquarters expects if the player's corps sends these aircraft.
    pub fn air_outlook(&self, plan: AirPlan) -> Option<AirOutlook> {
        let corps = self.desk.corps()?;
        let at = plan.at.into();
        let away = |it: &&Land| crate::terrain::Point::from(it.ground.headquarters).distance(at);
        let nearest = self.lands.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
        let land = *nearest.expect("the front has divisions");
        Some(self.air_force.outlook(corps, plan, land, self.next_meeting))
    }

    /// Where the aircraft of the player's corps stand.
    pub fn air_stations(&self) -> Vec<Station> {
        let corps = self.desk.corps();
        corps.map_or_else(Vec::new, |it| self.air_force.stations(it))
    }

    /// The airfields that aircraft can move to from this one, and how long that takes.
    pub fn air_moves_from(&self, airfield: usize) -> impl Iterator<Item = (usize, u64)> {
        self.air_force.moves_from(airfield)
    }

    /// The ground that the fighters of the player's corps cover from each airfield of theirs.
    pub fn air_covers(&self) -> Vec<AirCover> {
        let corps = self.desk.corps();
        corps.map_or_else(Vec::new, |it| self.air_force.covers(it, self.next_meeting))
    }

    /// What came of the Finnish Air Missions that ended in the last day, the last one at the end.
    pub fn air_reports(&self) -> &[AirReport] {
        self.air_force.reports()
    }

    /// Who held each Strategic Point of this Sector when they last met.
    pub fn holders(&self, number: usize) -> impl Iterator<Item = (&'static StrategicPoint, Side)> {
        self.holders[number].each()
    }

    /// What whoever leads this corps or army has been told of the enemy.
    pub fn enemies_known_to(&self, leads: &str) -> Vec<EnemyUnit> {
        self.intelligence.known_to(leads, self.next_meeting)
    }

    pub fn railways(&self) -> &Railways {
        &self.railways
    }

    /// What became of everything that this side has had anywhere, if none of the Sectors is the player's.
    pub fn books(&self, side: Side) -> Books {
        let mut books = self.railways.books(side);
        for quarter in self.all().iter().flatten() {
            books += quarter.sector.books(side);
        }
        books
    }

    /// Shows one Sector to someone, unless it is the player's.
    pub fn look_at<T>(&self, number: usize, look: impl FnOnce(&Sector) -> T) -> Option<T> {
        let quarter = self.quarters[number].as_ref()?.look();
        Some(look(&quarter.sector))
    }
}

fn all(quarters: &[Option<Arc<Shared<Quarter>>>]) -> Vec<Option<Look<'_, Quarter>>> {
    let quarters = quarters.iter();
    quarters.map(|it| it.as_deref().map(Shared::look)).collect()
}

/// Every Sector, with the player's own one in its place.
fn with_the_players<'a>(
    quarters: &'a mut [Option<Look<'_, Quarter>>],
    own: &'a mut Sector,
) -> Vec<&'a mut Sector> {
    let mut own = Some(own);
    let sectors = quarters.iter_mut().map(|quarter| match quarter {
        Some(quarter) => &mut quarter.sector,
        None => own.take().expect("only the player's Sector is missing"),
    });
    sectors.collect()
}

/// Every Sector with every other one.
fn pairs(sectors: usize) -> impl Iterator<Item = (usize, usize)> {
    let all = (0..sectors).flat_map(move |one| (0..sectors).map(move |other| (one, other)));
    all.filter(|(one, other)| one != other)
}

fn soviets_go_over(sectors: &mut [&mut Sector]) {
    let prey: Vec<Vec<Prey>> = sectors.iter().map(|sector| sector.prey()).collect();
    for (from, to) in pairs(sectors.len()) {
        // Nobody goes to or from where it is all over.
        if [from, to].iter().any(|it| sectors[*it].winner().is_some()) {
            continue;
        }
        for group in sectors[from].who_goes_over(&prey[from], &prey[to]) {
            let gone = sectors[from].goes_over(group, to);
            sectors[to].comes_over(from, gone);
        }
    }
}

#[cfg(test)]
impl WholeFront {
    /// Somebody works on every other Sector until this is dropped.
    pub(crate) fn is_held_up(&self) -> std::sync::mpsc::Sender<()> {
        let (goes_on, may_go_on) = std::sync::mpsc::channel();
        let may_go_on = Arc::new(std::sync::Mutex::new(may_go_on));
        for quarter in self.quarters.iter().flatten() {
            drop(quarter.look());
            let may_go_on = Arc::clone(&may_go_on);
            quarter.is_worked_on(&self.crew, move |_| {
                let _ = may_go_on.lock().map(|it| it.recv());
            });
        }
        goes_on
    }
}

impl Clone for WholeFront {
    fn clone(&self) -> Self {
        let quarters = self.all().into_iter();
        let quarters = quarters.map(|it| it.map(|quarter| Quarter::clone(&quarter)));
        let saved = Saved {
            lands: self.lands.clone(),
            rolls: self.rolls.clone(),
            next_meeting: self.next_meeting,
            holders: self.holders.clone(),
            high_command: self.high_command.clone(),
            outcome: self.outcome,
            railways: self.railways.clone(),
            engineers: self.engineers.clone(),
            air_force: self.air_force.clone(),
            intelligence: self.intelligence.clone(),
            desk: self.desk.clone(),
            army_desk: self.army_desk.clone(),
            supreme_desk: self.supreme_desk.clone(),
            quarters: quarters.collect(),
        };
        Self {
            taken: self.taken.clone(),
            ..Self::of(saved, Arc::clone(&self.crew))
        }
    }
}

impl PartialEq for WholeFront {
    fn eq(&self, other: &Self) -> bool {
        let both = self.all().into_iter().zip(other.all());
        (&self.lands, &self.rolls, self.next_meeting, &self.holders)
            == (
                &other.lands,
                &other.rolls,
                other.next_meeting,
                &other.holders,
            )
            && self.high_command == other.high_command
            && self.outcome == other.outcome
            && self.railways == other.railways
            && self.engineers == other.engineers
            && self.air_force == other.air_force
            && self.intelligence == other.intelligence
            && self.desk == other.desk
            && self.army_desk == other.army_desk
            && self.supreme_desk == other.supreme_desk
            && both
                .into_iter()
                .all(|(one, other)| one.as_deref() == other.as_deref())
    }
}

/// A save leaves out what has happened in the other Sectors, which would make it far too large. Everything
/// that goes on there now is in it.
impl Serialize for WholeFront {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut quarters = self.all();
        let histories: Vec<_> = quarters
            .iter_mut()
            .flatten()
            .map(|quarter| quarter.sector.trace.puts_away())
            .collect();
        let mut save = to.serialize_struct("WholeFront", 13)?;
        save.serialize_field("lands", &self.lands)?;
        save.serialize_field("rolls", &self.rolls)?;
        save.serialize_field("holders", &self.holders)?;
        save.serialize_field("high_command", &self.high_command)?;
        save.serialize_field("outcome", &self.outcome)?;
        save.serialize_field("railways", &self.railways)?;
        save.serialize_field("engineers", &self.engineers)?;
        save.serialize_field("air_force", &self.air_force)?;
        save.serialize_field("intelligence", &self.intelligence)?;
        save.serialize_field("desk", &self.desk)?;
        save.serialize_field("army_desk", &self.army_desk)?;
        save.serialize_field("supreme_desk", &self.supreme_desk)?;
        save.serialize_field("next_meeting", &self.next_meeting)?;
        let plain: Vec<Option<&Quarter>> = quarters.iter().map(Option::as_deref).collect();
        let saved = save.serialize_field("quarters", &plain);
        for (quarter, history) in quarters.iter_mut().flatten().zip(histories) {
            quarter.sector.trace.takes_back(history);
        }
        saved?;
        save.end()
    }
}

impl<'de> Deserialize<'de> for WholeFront {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(Self::of(Saved::deserialize(from)?, Arc::clone(&CREW)))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Unit;
    use crate::soviets::Doing;
    use crate::supply::Good;
    use crate::terrain::Point;

    /// So many Sectors on the same ground, and a crew of this many for them.
    fn front(seed: u64, sectors: usize, own: Option<usize>, cores: usize) -> WholeFront {
        let lands = vec![Land::summa(); sectors];
        WholeFront::with(seed, &lands, own, Arc::new(Crew::of(cores)))
    }

    fn change<T>(front: &WholeFront, number: usize, change: impl FnOnce(&mut Sector) -> T) -> T {
        change(&mut front.quarters[number].as_ref().unwrap().look().sector)
    }

    /// Soviets take this point in this Sector.
    fn is_taken(sector: &mut Sector, point: usize) {
        let place = Point::from(sector.land.points[point].place);
        sector
            .holders
            .change(|side, at, _| side == Side::Soviets && at == place);
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 8, ..Default::default() })]

        #[test]
        fn the_same_seed_gives_the_same_war_on_any_number_of_cores(
            seed: u64, sectors in 1..4_usize, cores in 2..5_usize, minutes in 0..90_u64,
        ) {
            let played = |cores| {
                let mut front = front(seed, sectors, None, cores);
                front.go_on(minutes * MEETS_EVERY);
                front
            };
            prop_assert!(played(1) == played(cores));
        }

        #[test]
        fn a_saved_front_goes_on_as_it_was_without_its_history(
            seed: u64, before in 1..60_u64, after in 0..60_u64,
        ) {
            let mut front = front(seed, 2, None, 2);
            front.go_on(before * MEETS_EVERY);
            let known = |front: &WholeFront| {
                change(front, 0, |sector| sector.trace().all().count())
            };
            let history = known(&front);
            let text = serde_json::to_string(&front).unwrap();
            // Saving takes nothing away from the War that goes on.
            prop_assert_eq!(known(&front), history);
            let mut loaded: WholeFront = serde_json::from_str(&text).unwrap();
            prop_assert_eq!(known(&loaded), 0);
            for front in [&mut front, &mut loaded] {
                front.go_on((before + after) * MEETS_EVERY);
            }
            for number in 0..2 {
                // The numbers of new events differ. Where men are and what they do is the same.
                let now = |front: &WholeFront| {
                    change(front, number, |sector| {
                        let platoons = sector.units.iter().flat_map(Unit::platoons).cloned();
                        (sector.army.clone(), platoons.collect::<Vec<_>>())
                    })
                };
                prop_assert!(now(&front) == now(&loaded));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 2, ..Default::default() })]

        /// The Sectors meet after bombs have fallen around a railway, and it is cut where one hit it.
        #[test]
        fn bombs_cut_railways_when_the_sectors_meet(seed: u64, minute in 1..60_u64, bombers in 1..9_usize) {
            let mut front = WholeFront::with(seed, Land::on_the_first_day(), None, Arc::new(Crew::of(4)));
            // The stations are chosen when they meet for the first time.
            front.meet(None);
            let track = change(&front, 0, |sector| sector.convoys.station(Side::Finns).unwrap());
            let now = crate::day::NOON + minute * MEETS_EVERY;
            front.next_meeting = now;
            for number in 0..front.sectors() {
                change(&front, number, |sector| sector.steps = now);
            }
            for _ in 0..bombers {
                front.air_force.have_just_bombed(Side::Finns, track.into(), now);
            }
            let craters = front.air_force.craters(now);
            let hits = craters.iter().any(|at| {
                let track = Railways::track_at((*at).into(), crate::air::CUTS_WITHIN - 2.0);
                track.is_some()
            });
            front.meet(None);
            let sides = [Side::Finns, Side::Soviets];
            let is_cut = sides.into_iter().any(|it| {
                front.railways.cuts(it).any(|(_, by)| by == crate::Cut::Bombs)
            });
            prop_assert!(!craters.is_empty() && (!hits || is_cut));
            // Once they have landed, the reports tell of every cut.
            front.air_force.have_landed(now + HOUR);
            let told = front.air_reports().iter().filter_map(|it| it.told.as_ref());
            let told: usize = told.map(|it| it.deeds.finns.cuts + it.deeds.soviets.cuts).sum();
            let cuts = sides.into_iter().flat_map(|it| front.railways.cuts(it));
            prop_assert_eq!(told, cuts.filter(|(_, by)| *by == crate::Cut::Bombs).count());
        }

        /// Trucks, companies, guns and groups neither make nor hide anything while the War goes on.
        #[test]
        fn whatever_came_is_there_or_was_used_or_lost(seed: u64, hours in 4..8_u64) {
            let mut front = WholeFront::with(seed, Land::on_the_first_day(), None, Arc::new(Crew::of(4)));
            front.go_on(hours * HOUR);
            for side in [Side::Finns, Side::Soviets] {
                let books = front.books(side);
                let used = Good::ALL.iter().map(|it| books.used[*it]).sum::<f64>();
                prop_assert!(used > 0.0);
                for good in Good::ALL {
                    let left = books.there[good] + books.used[good] + books.lost[good];
                    let missing = books.came[good] - left;
                    prop_assert!(missing.abs() < 1e-3 * books.came[good].max(1_000.0), "{good:?}: {books:?}");
                }
            }
        }
    }

    proptest! {
        #[test]
        fn every_sector_meets_every_other_one_once(sectors in 0..12_usize) {
            let mut all: Vec<_> = pairs(sectors).collect();
            prop_assert!(all.iter().all(|(one, other)| one != other && one.max(other) < &sectors));
            all.sort();
            all.dedup();
            prop_assert_eq!(all.len(), sectors * sectors.saturating_sub(1));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        #[test]
        fn soviets_go_over_only_between_sectors_that_are_not_over(
            seed: u64, over in prop::sample::subsequence(vec![0, 1], 0..=2),
        ) {
            let mut both = [0, 1].map(|_| Sector::at(Land::summa(), seed));
            // Nobody but a group is in the first one, right beside a platoon of the second one.
            let there = both[1].prey()[0].at;
            for unit in &mut both[0].units {
                unit.platoons.iter_mut().for_each(|platoon| platoon.men = 0);
            }
            let group = &mut both[0].army.groups[0];
            group.at = there;
            (group.doing, group.fights, group.is_busy) = (Doing::Attacking, false, false);
            for sector in &over {
                both[*sector].won = Some((Side::Finns, Victory::Points));
            }
            let groups = both[1].army.groups.len();
            let [one, other] = &mut both;
            soviets_go_over(&mut [one, other]);
            prop_assert_eq!(both[0].army.groups[0].is_there(), !over.is_empty());
            prop_assert_eq!(both[1].army.groups.len() > groups, over.is_empty());
        }

        /// Whoever asks who is left hears what was so when all Sectors last met, before and after a save, and
        /// never waits for those who work on them.
        #[test]
        fn who_is_left_is_known_from_the_last_meeting_without_waiting(
            seed: u64, own in 0..3_usize, strongest in prop::collection::vec(0..2 * ENOUGH_TO_LEAD, 3),
            platoon in any::<prop::sample::Index>(),
        ) {
            let mut front = front(seed, 3, Some(own), 3);
            let mut player = Sector::at(Land::summa(), seed);
            let leaves = |sector: &mut Sector, men: usize| {
                let mut all: Vec<_> = sector.units.iter_mut().flat_map(|it| &mut it.platoons).collect();
                all.iter_mut().for_each(|it| (it.men, it.away) = (0, 0));
                let one = platoon.index(all.len());
                all[one].men = men;
            };
            for (number, men) in strongest.iter().enumerate() {
                if number == own {
                    leaves(&mut player, *men);
                } else {
                    change(&front, number, |sector| leaves(sector, *men));
                }
            }
            front.go_along(&mut player);
            let goes_on = front.is_held_up();
            let left = front.left().to_vec();
            drop(goes_on);
            for (men, left) in strongest.iter().zip(&left) {
                prop_assert_eq!((left.anyone, left.a_platoon), (*men > 0, *men >= ENOUGH_TO_LEAD));
            }
            let text = serde_json::to_string(&front).unwrap();
            let loaded: WholeFront = serde_json::from_str(&text).unwrap();
            for number in (0..3).filter(|it| *it != own) {
                prop_assert_eq!(&loaded.left()[number], &change(&front, number, |it| Left::of(it, number, &front.railways)));
            }
        }

        #[test]
        fn a_point_is_lost_once_and_only_when_the_soviets_take_it(
            seed: u64, sector in 0..3_usize, point in any::<prop::sample::Index>(),
        ) {
            let mut front = front(seed, 3, Some(1), 2);
            let mut own = Sector::at(Land::summa(), seed);
            prop_assert!(!front.go_along(&mut own));
            let point = point.index(own.land.points.len());
            if sector == 1 {
                is_taken(&mut own, point);
            } else {
                change(&front, sector, |sector| is_taken(sector, point));
            }
            // They don't meet before it is time to.
            prop_assert!(!front.go_along(&mut own));
            own.steps = front.next_meeting();
            let was_ours = own.land.points[point].belongs_to == Side::Finns;
            prop_assert_eq!(front.go_along(&mut own), was_ours);
            let taken = Taken { sector, point, by: Side::Soviets };
            let expected: &[Taken] = if was_ours { &[taken] } else { &[] };
            prop_assert_eq!(front.taken(), expected);
            let now = front.holders(sector).nth(point).unwrap().1;
            prop_assert_eq!(now, Side::Soviets);
            // Once everyone has heard of it, it is no news any more.
            let holders = front.holders.clone();
            own.steps = front.next_meeting();
            front.go_along(&mut own);
            let news = front.taken().iter().any(|it| (it.sector, it.point) == (sector, point));
            prop_assert_eq!(news, front.holders[sector] != holders[sector]
                && front.holders(sector).nth(point).unwrap().1 != now);
        }

        #[test]
        fn a_whole_front_remembers_its_last_day_only(
            seed: u64, days in 1..5_u64, ago in 0..3 * DAY,
        ) {
            let mut sector = Sector::at(Land::summa(), seed);
            sector.steps = days * DAY;
            let ago = ago.min(sector.steps);
            let at = sector.steps - ago;
            let event = crate::What::Plans;
            let id = sector.trace.happens(at, crate::Who::General, event, []);
            sector.forgets_all_but_the_last_day();
            let is_known = sector.trace().all().any(|(it, _)| it == id);
            prop_assert_eq!(is_known, ago <= DAY);
        }
    }
}
