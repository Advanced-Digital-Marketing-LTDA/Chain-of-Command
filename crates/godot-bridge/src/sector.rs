//! What the Branch General sees and commands.

use godot::prelude::*;
use simulation::{
    BATTALION, CALLED_OFF_AFTER, Claim, Dug, Feature, Fieldworks, FortNow, Leads, Mission, Officer,
    Order, Point, Sector, SectorCommand, Side, StrategicPoint, Strength, Superior, Task,
    Temperament, Unit, Victory,
};

use crate::map::{place, vector};
use crate::supplies::{good_names, priority_name};
use crate::{
    WarSession, by_name, carrier_name, claim_name, count, minutes, side_name, task_name, whole,
};

fn temperament_name(officer: Officer) -> &'static str {
    match officer.temperament {
        Temperament::Cautious => "cautious",
        Temperament::Steady => "steady",
        Temperament::Stubborn => "stubborn",
    }
}

fn strength_name(officer: Officer) -> &'static str {
    match officer.strength() {
        Strength::Leading => "leading",
        Strength::Judgement => "judgement",
        Strength::Reporting => "reporting",
    }
}

fn line_of_the_record(officer: Officer, lines: i32) -> i32 {
    let lines = u64::try_from(lines).expect("there are lines to pick from");
    i32::try_from(officer.service_record % lines).expect("it is less than lines")
}

#[godot_api(secondary)]
impl WarSession {
    /// Every company as the Branch General knows it, with what its commander and the Branch General
    /// think of each other. `platoons` are where its newest Report puts
    /// those that are left, `platoon_numbers` says which ones those are, and `written_at` is when that was, or the start of the day.
    /// Finns who have seen them since tell where they are too, and `located_at` is when Headquarters last heard of each.
    #[func]
    fn units(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let now = sector.steps();
        let describe = |(index, unit): (usize, &Unit)| {
            let known = unit.believed_at(now);
            let (men, losses) = unit.told_strength(now);
            let sent = unit.dispatches().radio();
            let coming = sent.filter(|(trip, _)| now <= *trip.due().end());
            let platoons = known.platoons.into_iter().flatten().map(vector);
            let left = known.platoons.iter().enumerate();
            let left = left.filter(|(_, at)| at.is_some());
            let numbers: PackedInt32Array = left.map(|(index, _)| count(index)).collect();
            let located_at = known.platoons.iter().enumerate();
            let located_at = located_at.filter(|(_, at)| at.is_some());
            let located_at = located_at.map(|(index, _)| self.time_at(unit.located_at(now, index)));
            let regard = unit.regard();
            vdict! {
                "platoons" => &platoons.collect::<Array<Vector2i>>(),
                "platoon_numbers" => &numbers,
                "written_at" => self.time_at(known.written_at),
                "located_at" => &located_at.collect::<PackedInt64Array>(),
                "awaits_a_replacement" => unit.awaits_a_replacement(),
                "radio_needs" => unit
                    .dispatches()
                    .asks_for_radio(now)
                    .map(|help| claim_name(Claim::NeedRadio(help)))
                    .unwrap_or_default(),
                "radio_coming" => coming
                    .map(|(_, help)| claim_name(Claim::NeedRadio(help)))
                    .unwrap_or_default(),
                "radio_due" => coming.map_or(0, |(trip, _)| self.time_at(*trip.due().end())),
                "men" => count(men),
                "losses" => count(losses),
                "carrier" => carrier_name(sector.carrier(index)),
                "runner_minutes" => minutes(unit.runner_takes()),
                "engineers_sent" => unit.dispatches().engineers().is_some(),
                "standing" => regard.standing,
                "trust" => regard.trust,
                "fear" => regard.fear,
                "fights" => unit.fights(),
                "covers" => unit.is_covering(),
                "priority" => priority_name(sector.priority(index)),
                "short" => &good_names(known.goods.runs_short(known.men)),
            }
        };
        let units = sector.units().iter().enumerate();
        units.map(describe).collect()
    }

    /// The enemies that Reports of the last hour put on the map.
    #[func]
    fn known_enemies(&self) -> Array<VarDictionary> {
        let known = self.session.sector().known_enemies().into_iter();
        known.map(|seen| self.describe_enemies(seen)).collect()
    }

    /// How many Soviets have no road behind them any more.
    #[func]
    fn surrounded(&self) -> i32 {
        count(self.session.sector().surrounded())
    }

    /// Where the regiment's anti-tank guns are, as far as Headquarters knows.
    #[func]
    fn known_tank_guns(&self) -> Array<Vector2i> {
        self.session
            .sector()
            .known_tank_guns()
            .map(vector)
            .collect()
    }

    /// Where the anti-tank guns next to the player's own company are.
    #[func]
    fn tank_guns_here(&self) -> Array<Vector2i> {
        let (unit, _) = self.session.front().platoon();
        let guns = self.session.sector().tank_guns_of(unit);
        guns.map(vector).collect()
    }

    /// The enemies on the map of the player as a Platoon Leader or a Squad Leader: what their company
    /// reported, or whom their platoon saw.
    #[func]
    fn enemies_known_here(&self) -> Array<VarDictionary> {
        let (front, sector) = (self.session.front(), self.session.sector());
        let known = if self.own_squad() >= 0 {
            sector.enemies_seen_by(front.platoon()).to_vec()
        } else {
            sector.enemies_known_to_a_company(front.platoon())
        };
        known
            .into_iter()
            .map(|seen| self.describe_enemies(seen))
            .collect()
    }

    /// How many Reports have arrived from all companies together.
    #[func]
    fn arrived_reports(&self) -> i32 {
        let sector = self.session.sector();
        let reports = sector.units().iter();
        let reports = reports.flat_map(|unit| unit.dispatches().reports());
        count(reports.filter(|it| it.has_arrived(sector.steps())).count())
    }

    /// Every Report from this unit so far, oldest first, with how far it has come.
    #[func]
    fn unit_reports(&self, unit: i32) -> Array<VarDictionary> {
        self.describe_reports(self.unit(unit).dispatches())
    }

    /// Every Order to this unit so far, oldest first. The carrier is empty until it leaves
    /// Headquarters, and a runner should get there at `due`. One who doesn't come back in time is
    /// overdue. `to` is there only if the Order names a place, and `platoon` only if it is for one platoon.
    /// It is the Order as the general gave it, and `passed_on` tells what the officers on its way did to it.
    #[func]
    fn unit_orders(&self, unit: i32) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let describe = |order: &Order| {
            let mut described = vdict! {
                "task" => task_name(order.asked),
                "passed_on" => &self.passed_on(&order.passed_on),
                "written_at" => self.time_at(order.written_at),
                "leaves_at" => self.time_at(order.leaves_at),
                "carrier" => order.carrier.map(carrier_name).unwrap_or_default(),
                "due" => self.time_at(order.leaves_at + self.unit(unit).runner_takes()),
                "is_overdue" => sector.presumed_lost(whole(unit), order),
            };
            if let Some(to) = order.asked.place() {
                described.set("to", vector(to));
            }
            if let Task::SendPlatoon { platoon, .. } = order.asked {
                described.set("platoon", count(platoon));
            }
            described
        };
        let orders = self.unit(unit).dispatches().orders().iter();
        orders.map(describe).collect()
    }

    /// The Temperament of this unit's commander: cautious, steady or stubborn.
    #[func]
    fn unit_temperament(&self, unit: i32) -> GString {
        temperament_name(self.unit(unit).officer()).into()
    }

    /// What this unit's commander does best: leading, judgement or reporting.
    #[func]
    fn unit_strength(&self, unit: i32) -> GString {
        strength_name(self.unit(unit).officer()).into()
    }

    /// What this unit's commander is called.
    #[func]
    fn unit_commander(&self, unit: i32) -> GString {
        GString::from(&self.unit(unit).officer().name().to_string())
    }

    /// Picks one of this many lines for the service record of this unit's commander.
    #[func]
    fn unit_service_record(&self, unit: i32, lines: i32) -> i32 {
        line_of_the_record(self.unit(unit).officer(), lines)
    }

    /// The officers between the general and the companies: who leads each regiment, each battalion and the group
    /// that covers the main line, in this order. `leads` is regiment, battalion or group, and `number` is which
    /// one. `lies` are there only once the day is over.
    #[func]
    fn superiors(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let is_over = sector.ending().is_some();
        let describe = |(number, it): (usize, &Superior)| {
            let (leads, which) = match sector.leads(number) {
                Leads::Regiment(which) => ("regiment", which),
                Leads::Battalion(which) => ("battalion", which),
                Leads::CoveringGroup => ("group", 0),
            };
            let regard = it.regard();
            let mut described = vdict! {
                "leads" => leads,
                "number" => count(which),
                "name" => it.officer().name().to_string().as_str(),
                "temperament" => temperament_name(it.officer()),
                "strength" => strength_name(it.officer()),
                "standing" => regard.standing,
                "trust" => regard.trust,
                "fear" => regard.fear,
                "awaits_a_replacement" => it.awaits_a_replacement(),
            };
            if is_over {
                described.set("lies", count(it.lies()));
            }
            described
        };
        let superiors = sector.superiors().iter().enumerate();
        superiors.map(describe).collect()
    }

    /// The numbers of those who pass on the Orders to this unit, the highest first.
    #[func]
    fn superiors_of(&self, unit: i32) -> PackedInt32Array {
        let superiors = self.session.sector().superiors_of(whole(unit));
        superiors.into_iter().map(count).collect()
    }

    /// Picks one of this many lines for the service record of one of these officers.
    #[func]
    fn superior_service_record(&self, number: i32, lines: i32) -> i32 {
        let superior = &self.session.sector().superiors()[whole(number)];
        line_of_the_record(superior.officer(), lines)
    }

    #[func]
    fn remove_superior(&mut self, number: i32) {
        let command = SectorCommand::RemoveSuperior(whole(number));
        self.session.command_sector(command);
    }

    #[func]
    fn execute_superior(&mut self, number: i32) {
        let command = SectorCommand::ExecuteSuperior(whole(number));
        self.session.command_sector(command);
    }

    /// Orders this unit to defend, attack or withdraw_to a place, or to send a patrol there.
    #[func]
    fn order_unit(&mut self, unit: i32, task: GString, to: Vector2i) {
        self.give(unit, task_with_a_place(&task, to));
    }

    /// Orders one platoon of a unit to go to a place, or to attack on its way there. The others stay.
    #[func]
    fn order_platoon(&mut self, unit: i32, platoon: i32, attacks: bool, to: Vector2i) {
        let task = Task::SendPlatoon {
            platoon: whole(platoon),
            to: place(to),
            attacks,
        };
        self.give(unit, task);
    }

    /// Orders a whole battalion to defend, attack or withdraw_to a place. Its companies gather close to it, where they can stand.
    #[func]
    fn order_battalion(&mut self, battalion: i32, task: GString, to: Vector2i) {
        self.session.command_sector(SectorCommand::OrderBattalion {
            battalion: whole(battalion),
            task: task_with_a_place(&task, to),
        });
    }

    /// The same for a whole regiment.
    #[func]
    fn order_regiment(&mut self, regiment: i32, task: GString, to: Vector2i) {
        self.session.command_sector(SectorCommand::OrderRegiment {
            regiment: whole(regiment),
            task: task_with_a_place(&task, to),
        });
    }

    /// How many companies a battalion has. They come one after the other in `units()`.
    #[func]
    fn battalion_size() -> i32 {
        count(BATTALION)
    }

    #[func]
    fn demand_unit_report(&mut self, unit: i32) {
        self.give(unit, Task::SendReport);
    }

    /// Has the guns fire on a place once they are ready.
    #[func]
    fn shell(&mut self, at: Vector2i) {
        self.session.command_sector(SectorCommand::Shell(place(at)));
    }

    /// Whether the division's guns reach this place from where they stand now.
    #[func]
    fn guns_reach(&self, at: Vector2i) -> bool {
        self.session.sector().guns_reach(place(at))
    }

    /// Asks the coastal fort with the biggest guns that can fire at this place to do so.
    #[func]
    fn ask_a_fort(&mut self, at: Vector2i) {
        let command = SectorCommand::AskAFort(place(at));
        self.session.command_sector(command);
    }

    /// Every coastal fort that the Finns hold and that reaches the front of the player's division: its name, its
    /// guns, where it is, how far they reach, how many shells it has left, how many of them it keeps
    /// `for_ships`, and how many of `all` its guns are
    /// `working`.
    #[func]
    fn forts(&self) -> Array<VarDictionary> {
        let forts = self.session.sector().forts();
        let describe = |FortNow {
                            fort,
                            shells,
                            for_ships,
                            guns,
                        }: FortNow| {
            vdict! {
                "name" => fort.name.as_str(),
                "guns" => fort.guns.as_str(),
                "at" => vector(fort.at),
                "reach" => fort.reach,
                "shells" => count(shells),
                "all" => count(fort.count),
                "for_ships" => count(for_ships),
                "working" => count(guns),
            }
        };
        forts.map(describe).collect()
    }

    /// Whether any fort can fire at this place now.
    #[func]
    fn a_fort_can_fire_at(&self, at: Vector2i) -> bool {
        self.session.sector().a_fort_can_fire_at(place(at))
    }

    /// Has the houses around a place burnt, so that the enemy finds no shelter there.
    #[func]
    fn burn(&mut self, at: Vector2i) {
        self.session.command_sector(SectorCommand::Burn(place(at)));
    }

    /// Has a concrete bunker built in the trench at this place.
    #[func]
    fn build_a_bunker(&mut self, at: Vector2i) {
        let command = SectorCommand::BuildABunker(place(at));
        self.session.command_sector(command);
    }

    #[func]
    fn can_build_a_bunker_at(&self, at: Vector2i) -> bool {
        self.session.sector().can_build_a_bunker_at(place(at))
    }

    /// Whether the player's division has lost so many men that its general can ask to be pulled out, and
    /// whether they have done so already.
    #[func]
    fn relief(&self) -> VarDictionary {
        let sector = self.session.sector();
        vdict! {
            "is_broken" => sector.is_broken(),
            "is_asked_for" => sector.asks_for_relief(),
        }
    }

    #[func]
    fn ask_for_relief(&mut self) {
        self.session.command_sector(SectorCommand::AskForRelief);
    }

    /// What men have changed on the ground since the war began: both ends of each trench that they dug,
    /// how many of these the Finns dug, which come first, the middle of each square whose houses burn or have burnt, how many of these burn now, which come first,
    /// how wide a square is, and the bunkers that are being built with how much of each is done, from 0 to 1.
    #[func]
    fn fieldworks(&self) -> VarDictionary {
        let sector = self.session.sector();
        let works = sector.fieldworks();
        let on_the_map = |at: Point| Vector2::new(at.east, at.north);
        let (own, theirs): (Vec<_>, Vec<_>) =
            works.trenches().iter().partition(|it| it.by == Side::Finns);
        let trenches = own.iter().chain(&theirs);
        let trenches = trenches.flat_map(|it: &&Dug| [on_the_map(it.from), on_the_map(it.to)]);
        let (burning, burnt): (Vec<_>, Vec<_>) =
            works.fires(sector.steps()).partition(|(_, burns)| *burns);
        let fires = burning.iter().chain(&burnt).map(|(at, _)| on_the_map(*at));
        let bunkers = works.buildings();
        let bunkers = bunkers.map(|(at, done)| Vector3::new(at.east, at.north, done));
        let to_burn = sector.villages_to_burn().map(vector);
        vdict! {
            "trenches" => &trenches.collect::<PackedVector2Array>(),
            "own_trenches" => count(own.len()),
            "fires" => &fires.collect::<PackedVector2Array>(),
            "burning" => count(burning.len()),
            "fire_width" => Fieldworks::FIRE_WIDTH,
            "bunkers" => &bunkers.collect::<PackedVector3Array>(),
            "to_burn" => &to_burn.collect::<Array<Vector2i>>(),
        }
    }

    /// The shells that are left today, how many each mission takes, how far from the middle they land, the missions
    /// that are still to be fired, where the guns can fire from now, and how far they reach from there.
    #[func]
    fn guns(&self) -> VarDictionary {
        let sector = self.session.sector();
        let describe = |mission: &Mission| {
            vdict! {
                "at" => vector(mission.at),
                "is_firing" => mission.is_firing(sector.steps()),
            }
        };
        let missions = sector.guns().missions().iter().map(describe);
        let positions = sector.gun_positions().into_iter();
        let positions = positions.map(|at| vector(at.into()));
        vdict! {
            "shells" => count(sector.guns().shells()),
            "shells_a_mission" => count(Mission::SHELLS),
            "reach" => Mission::REACH,
            "missions" => &missions.collect::<Array<_>>(),
            "positions" => &positions.collect::<Array<Vector2i>>(),
            "range" => Sector::GUNS_REACH,
        }
    }

    #[func]
    fn send_unit_engineers(&mut self, unit: i32) {
        let command = SectorCommand::SendEngineers(whole(unit));
        self.session.command_sector(command);
    }

    /// Sends this unit what its last Report asked for to get its radio working.
    #[func]
    fn send_unit_radio(&mut self, unit: i32) {
        let unit = whole(unit);
        let sector = self.session.sector();
        let dispatches = sector.units()[unit].dispatches();
        if let Some(help) = dispatches.asks_for_radio(sector.steps()) {
            self.session
                .command_sector(SectorCommand::SendRadio(unit, help));
        }
    }

    #[func]
    fn remove_commander(&mut self, unit: i32) {
        let command = SectorCommand::RemoveCommander(whole(unit));
        self.session.command_sector(command);
    }

    #[func]
    fn execute_commander(&mut self, unit: i32) {
        let command = SectorCommand::ExecuteCommander(whole(unit));
        self.session.command_sector(command);
    }

    /// Gives up the battle, which ends the day at once.
    #[func]
    fn surrender(&mut self) {
        self.session.command_sector(SectorCommand::Surrender);
    }

    /// Whether the player can surrender now.
    #[func]
    fn can_surrender(&self) -> bool {
        self.session.front().can_surrender()
    }

    /// How the winner has won: points, wiped_out, surrender, called_off, city or freed. Nothing while the
    /// battle goes on.
    #[func]
    fn victory(&self) -> GString {
        let name = match self.session.sector().victory() {
            None => "",
            Some(Victory::Points) => "points",
            Some(Victory::WipedOut) => "wiped_out",
            Some(Victory::Surrender) => "surrender",
            Some(Victory::CalledOff) => "called_off",
            Some(Victory::City) => "city",
            Some(Victory::Freed) => "freed",
        };
        name.into()
    }

    /// The truth about each unit, or nothing until the day is over.
    #[func]
    fn unit_truths(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        if sector.ending().is_none() {
            return Array::new();
        }
        let describe = |unit: &Unit| {
            vdict! {
                "losses" => count(unit.losses_today()),
                "standing" => count(unit.standing()),
                "lies" => count(unit.lies()),
                "disobeyed" => unit.disobeyed(),
            }
        };
        sector.units().iter().map(describe).collect()
    }

    /// Every Strategic Point, and who held it at the last midnight: finns or soviets. On the Isthmus they are
    /// those of every division, and who held them a minute ago.
    #[func]
    fn strategic_points(&self) -> Array<VarDictionary> {
        if let Some(others) = self.session.front().other_sectors() {
            let sectors = 0..others.sectors();
            let points = sectors.flat_map(|sector| others.holders(sector));
            return points.map(describe_point).collect();
        }
        let points = self.session.sector().known_holders();
        points.map(describe_point).collect()
    }

    /// How many of its own supply points, supply roads and crossroads each side still held at the last
    /// midnight, and how many it has.
    #[func]
    fn supply_points(&self) -> VarDictionary {
        let of = |side| {
            let (held, all) = self.session.sector().known_supply_points(side);
            Vector2i::new(count(held), count(all))
        };
        vdict! { "finns" => of(Side::Finns), "soviets" => of(Side::Soviets) }
    }

    /// The station that the supplies of the division come to, or nothing while it has none.
    #[func]
    fn supply_station(&self) -> Array<Vector2i> {
        let station = self.session.sector().supplies_come_to();
        station.into_iter().map(vector).collect()
    }

    /// How well the Branch General knows their trade, in percent.
    #[func]
    fn general_skill(&self) -> i32 {
        count(self.session.sector().general_skill() as usize)
    }

    /// How well the leaders of the platoons know theirs, in percent: the Finns, then the Soviets.
    #[func]
    fn leaders_skill(&self) -> Vector2i {
        let (finns, soviets) = self.session.sector().leaders_skill();
        Vector2i::new(count(finns as usize), count(soviets as usize))
    }

    /// How many midnights in a row the Finns have held all their major points, and after how many the
    /// Soviets call the attack off.
    #[func]
    fn nights_held(&self) -> Vector2i {
        let held = self.session.sector().nights_held();
        Vector2i::new(count(held), count(CALLED_OFF_AFTER))
    }

    /// The shells and men that reached the depots of the Finns since the last midnight. Empty before any have come.
    #[func]
    fn arrived(&self) -> VarDictionary {
        let Some(arrived) = self.session.sector().arrived() else {
            return VarDictionary::new();
        };
        vdict! { "shells" => count(arrived.shells), "men" => count(arrived.men) }
    }

    /// The truth about the whole sector, or nothing until the day is over: who holds each Strategic
    /// Point, what fell today and in the whole battle, and the Finns who fell to their own guns. Those who
    /// surrendered are counted as losses too.
    #[func]
    fn sector_truth(&self) -> VarDictionary {
        let sector = self.session.sector();
        if sector.ending().is_none() {
            return VarDictionary::new();
        }
        vdict! {
            "points" => &sector.holders().map(describe_point).collect::<Array<_>>(),
            "losses" => count(sector.losses_today()),
            "soviet_losses" => count(sector.soviet_losses_today()),
            "tanks_destroyed" => count(sector.tanks_destroyed_today()),
            "all_losses" => count(sector.losses()),
            "all_soviet_losses" => count(sector.soviet_losses()),
            "all_tanks_destroyed" => count(sector.tanks_destroyed()),
            "hit_by_our_guns" => count(sector.hit_by_our_guns()),
            "prisoners" => count(sector.prisoners_today()),
            "soviet_prisoners" => count(sector.soviet_prisoners_today()),
        }
    }
}

fn task_with_a_place(task: &GString, to: Vector2i) -> Task {
    let to = place(to);
    let tasks = [
        Task::Defend(to),
        Task::Attack(to),
        Task::WithdrawTo(to),
        Task::Patrol(to),
    ];
    by_name(task, &tasks, task_name)
}

fn describe_point((point, held_by): (&'static StrategicPoint, Side)) -> VarDictionary {
    vdict! {
        "name" => point.name.as_str(),
        "at" => vector(point.place),
        "is_major" => point.is_major,
        "held_by" => side_name(held_by),
        "has_guns" => point.feature == Feature::Guns,
    }
}

impl WarSession {
    fn unit(&self, unit: i32) -> &Unit {
        &self.session.sector().units()[whole(unit)]
    }

    fn give(&mut self, unit: i32, task: Task) {
        let unit = whole(unit);
        self.session
            .command_sector(SectorCommand::Order { unit, task });
    }
}
