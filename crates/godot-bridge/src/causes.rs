//! What has happened in the War and what caused it, in plain words. This is the truth, not what the
//! player's Post knows.

use godot::prelude::*;
use simulation::{
    AirMission, Answer, Change, Claim, Command, Cut, Effort, Ending, EventId, FightResult, Goal,
    Happening, Harm, Ice, JobKind, Judgement, Land, Leads, Move, Place, Priority, Punishment,
    REGIMENT, RadioHelp, Reason, Refusal, Response, Roll, Sector, Side, SquadTask, Task, Transport,
    Victory, Water, What, Who, Word,
};

use crate::{WarSession, claim_name, map, supplies};

pub(crate) fn ordinal(index: usize) -> String {
    let number = index + 1;
    let ending = match number {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    format!("{number}{ending}")
}

/// What a company is called. Where there are several regiments, it says which one it belongs to.
pub fn company(land: Land, roll: &Roll, unit: usize) -> String {
    let setting = land.setting();
    let (regiments, commanded) = (&roll.regiments, setting.companies());
    if unit >= commanded {
        let group = setting.covering_group();
        let group = group.expect("it covers the main line");
        return format!("{} Company of {group}", ordinal(unit - commanded));
    }
    if let [_] = regiments[..] {
        return format!("{} Company", ordinal(unit));
    }
    let companies = commanded / regiments.len();
    let regiment = &regiments[unit / companies];
    let the = if regiment.starts_with("Infantry") {
        ""
    } else {
        "the "
    };
    format!("{} Company of {the}{regiment}", ordinal(unit % companies))
}

/// What an officer between the general and the companies leads.
fn led_by(sector: &Sector, superior: usize) -> String {
    let roll = sector.roll();
    match sector.leads(superior) {
        Leads::Regiment(regiment) => roll.regiments[regiment].clone(),
        Leads::Battalion(battalion) => {
            let its = format!("{} Battalion", ordinal(battalion % REGIMENT));
            match &roll.regiments[..] {
                [_] => its,
                regiments => format!("{its} of {}", regiments[battalion / REGIMENT]),
            }
        }
        Leads::CoveringGroup => {
            let group = sector.land().setting().covering_group();
            group.expect("it covers the main line").into()
        }
    }
}

fn name(sector: &Sector, who: Who) -> String {
    let (land, roll) = (sector.land(), sector.roll());
    match who {
        Who::Above(number) => {
            format!("The General of the {}", roll.above[number].leads)
        }
        Who::General if land == Land::summa() => "The Branch General".into(),
        Who::General => "The Division General".into(),
        Who::Superior(number) => {
            let officer = sector.superiors()[number].officer();
            format!("{}, {}", officer.name(), led_by(sector, number))
        }
        Who::Company(unit) => company(land, roll, unit),
        Who::Platoon(unit, platoon) => {
            format!(
                "{} Platoon of the {}",
                ordinal(platoon),
                company(land, roll, unit)
            )
        }
        Who::Squad(unit, platoon, squad) => {
            let platoon = name(sector, Who::Platoon(unit, platoon));
            format!("{} Squad, {platoon}", ordinal(squad))
        }
        Who::Tanks(company) => format!("{} Tank Company", ordinal(company)),
        Who::SovietCommander => "The Soviet commander".into(),
        Who::Soviets(group) => format!("Soviet group {}", group + 1),
    }
}

/// The level of command, by the name that GDScript uses.
fn level(who: Who) -> &'static str {
    match who {
        Who::Above(_) | Who::General => "general",
        Who::Superior(_) => "superiors",
        Who::Company(_) | Who::Tanks(_) => "companies",
        Who::Platoon(..) => "platoons",
        Who::Squad(..) => "squads",
        Who::SovietCommander | Who::Soviets(_) => "soviets",
    }
}

/// What it is about, by the name that GDScript uses.
fn matter(what: What) -> &'static str {
    match what {
        What::Directs(..)
        | What::IsToldTo(_)
        | What::IsSentOn(_)
        | What::SendsMenAway(_)
        | What::AreSurrounded(_)
        | What::AreFreeAgain(_)
        | What::BreakOut(_)
        | What::Orders(..)
        | What::CallsShells(_)
        | What::SendsEngineers(_)
        | What::SendsRadio(..)
        | What::SendsTheReserve(_)
        | What::Prioritises(..)
        | What::Punishes(..)
        | What::TakesOver
        | What::SergeantTakesOver
        | What::TellsSquad(_)
        | What::Commands(_)
        | What::Answers(_)
        | What::CarriesOut(_)
        | What::ChangesTheOrder(..)
        | What::Refuses(_)
        | What::Obeys(_)
        | What::Disobeys
        | What::Withdraws { .. }
        | What::SendsAPatrol(_)
        | What::Plans
        | What::Sends(..)
        | What::Moves(..)
        | What::SendsOnAJob(_)
        | What::TellsToFireAt(_)
        | What::DoesAJob(_)
        | What::DodgesAJob(_)
        | What::AsksForRelief
        | What::AnswersTheCorps(_)
        | What::RemovesTheGeneral
        | What::OrdersABunker(_)
        | What::OrdersToBurn(_)
        | What::AsksAFort(_)
        | What::ShipSails(_)
        | What::MovesGuns(..)
        | What::AsksForAircraft(..) => "commands",
        What::IsDirected(_)
        | What::AircraftAreSent(..)
        | What::AircraftAreRefused(..)
        | What::AircraftSpot(..)
        | What::OrderGoesByRunner(_)
        | What::OrderArrives(_)
        | What::OrderIsLost(_)
        | What::SquadOrderArrives(_)
        | What::SquadOrderIsLost(_)
        | What::Writes { .. }
        | What::ChangesTheReport(..)
        | What::ReportArrives(..)
        | What::WritesToTheCorps(_)
        | What::ReportIsLost(_)
        | What::CatchesALie(_)
        | What::WireIsCut
        | What::WireIsMended
        | What::RadioIsLost
        | What::RadioWorks
        | What::EngineersArrive
        | What::EngineersGoBack => "messages",
        What::IsAttacked { .. }
        | What::Attacks(_)
        | What::FightEnds(_)
        | What::PatrolRaids(_)
        | What::PatrolIsCaught(_)
        | What::GunsFire(_)
        | What::TankGunFires
        | What::TankGunIsLost
        | What::TanksBreakDown(_)
        | What::TanksShell(_)
        | What::TanksFireAt(_)
        | What::SovietGunsFire
        | What::ShootsAt(_)
        | What::BunkerIsLost
        | What::BunkerIsRebuilt(..)
        | What::AirfieldIsBombed { .. }
        | What::BunkerIsBuilt(_)
        | What::DigsATrench(_)
        | What::HousesBurn(_)
        | What::AircraftBomb(..)
        | What::ShipShells(_)
        | What::FortFiresAtAShip(_)
        | What::FortLosesGuns(..)
        | What::ShipIsBombed { .. }
        | What::ShipIsDrivenOff(_)
        | What::ShipSinks(_)
        | What::AircraftDropSupplies(..)
        | What::FallForAFalseMark(..)
        | What::ShootsDownAircraft(_)
        | What::TakesPoint(..)
        | What::NeighboursTakePoint(..) => "fights",
        What::Fares { .. }
        | What::MovesTheFront(_)
        | What::GetsMen(_)
        | What::IsReinforced(_)
        | What::GetsNewMen(_)
        | What::MenRun(_)
        | What::Runs
        | What::GoesBack
        | What::Surrenders(_)
        | What::LeaderFalls
        | What::ReplacementArrives
        | What::Trusts(..)
        | What::Fears(..)
        | What::Stands(..)
        | What::Arrives
        | What::StopsOnTheWay
        | What::GoesOver(_)
        | What::ComesOver { .. }
        | What::Joins(_)
        | What::Frostbite(_)
        | What::WaitsBehind
        | What::TanksGoOnFrom(_)
        | What::Wanders
        | What::RunsFromTheEnemy
        | What::HitsAnOwnMan
        | What::MurdersAnOwnMan => "fates",
        What::DepotsAreFilled { .. }
        | What::AirfieldIsRepaired(_)
        | What::RepairCrewsFall(_)
        | What::TruckIsLoaded { .. }
        | What::TruckIsLost(..)
        | What::NoWayThrough
        | What::IsSupplied { .. }
        | What::GunsAreSupplied(_)
        | What::RunsShort(_)
        | What::HasEnough(_)
        | What::Comfort(..)
        | What::LineIsCut(..)
        | What::LineIsOpen(_)
        | What::TrainIsLost(..)
        | What::SuppliesComeTo(..)
        | What::MendsFirst(_)
        | What::DepotIsLost(..)
        | What::DepotIsBombed(..) => "supply",
        What::Begins
        | What::DayBegins
        | What::DayEnds(_)
        | What::Wins(..)
        | What::StormBegins { .. }
        | What::StormIsOver
        | What::Freezes(..)
        | What::Thaws(..) => "days",
    }
}

fn men(number: usize) -> String {
    format!("{number} {}", if number == 1 { "man" } else { "men" })
}

fn tanks(number: usize) -> String {
    format!("{number} {}", if number == 1 { "tank" } else { "tanks" })
}

fn side(side: Side) -> &'static str {
    match side {
        Side::Finns => "Finnish",
        Side::Soviets => "Soviet",
    }
}

/// A truck or sleds of this side.
fn transport(whose: Side, by: Transport) -> String {
    match by {
        Transport::Truck => format!("a {} truck", side(whose)),
        Transport::Sleds => format!("a column of {} sleds", side(whose)),
    }
}

fn radio(help: RadioHelp) -> &'static str {
    match help {
        RadioHelp::Radio => "a radio",
        RadioHelp::RadioMan => "a Radio Man",
        RadioHelp::Both => "a radio and a Radio Man",
    }
}

/// An Order, as something that someone is told to do.
fn order(task: Task) -> String {
    match task {
        Task::HoldUntilDark => "hold until dark".into(),
        Task::HoldUntilNoon => "hold until noon".into(),
        Task::Hold => "hold the line".into(),
        Task::Withdraw => "withdraw".into(),
        Task::SendReport => "send a Report".into(),
        Task::Defend(_) => "defend the ground {place}".into(),
        Task::WithdrawTo(_) => "go back to the ground {place}".into(),
        Task::Attack(_) => "attack the Soviets {place}".into(),
        Task::Patrol(_) => "send a Patrol to look {place}".into(),
        Task::SendPlatoon {
            platoon, attacks, ..
        } => {
            let does = if attacks {
                "to attack"
            } else {
                "to the ground"
            };
            format!("send the {} Platoon {does} {{place}}", ordinal(platoon))
        }
    }
}

fn squad_order(task: SquadTask) -> &'static str {
    match task {
        SquadTask::Hold(_) => "hold its place in the line",
        SquadTask::Withdraw(_) => "pull back",
        SquadTask::Follow => "follow the Platoon Leader",
    }
}

fn command(command: Command) -> String {
    let (squad, does) = match command {
        Command::SendSquad(squad, _) => (squad, "go somewhere else"),
        Command::AttackWith(squad, _) => (squad, "attack"),
        Command::CallSquad(squad) => (squad, "come back"),
        Command::KeepDown(squad, true) => (squad, "keep down"),
        Command::KeepDown(squad, false) => (squad, "shoot again"),
        Command::HoldFire(squad, true) => (squad, "hold its fire"),
        Command::HoldFire(squad, false) => (squad, "open fire"),
        Command::HuntTank(squad) => (squad, "hunt a tank"),
        Command::Judge(squad, judgement) => {
            let does = match judgement {
                Judgement::Praise => "praises",
                Judgement::Blame => "blames",
            };
            return format!("{does} the leader of the {} Squad", ordinal(squad));
        }
        other => unreachable!("nobody tells a squad to {other:?}"),
    };
    format!("tells the {} Squad to {does}", ordinal(squad))
}

/// Whatever goes up or down, such as "Morale 40 to 35".
fn changes(what: &str, from: impl std::fmt::Display, to: impl std::fmt::Display) -> String {
    format!("{what} {from} to {to}")
}

fn changes_to_an_order(change: Change) -> &'static str {
    match change {
        Change::StopsShort => "ends the attack before the place that was ordered, for",
        Change::Later => "holds back the Order to withdraw, for",
        other => unreachable!("no Order is changed like this: {other:?}"),
    }
}

fn changes_to_a_report(change: Change) -> &'static str {
    match change {
        Change::MoreLosses => "writes of more losses in",
        Change::FewerLosses => "writes of fewer losses in",
        Change::MoreEnemies => "writes of more enemies in",
        Change::HidesTrouble => "leaves the trouble out of",
        other => unreachable!("no Report is changed like this: {other:?}"),
    }
}

fn fares(what: What) -> String {
    let What::Fares {
        from,
        men: more_men,
        tanks: more_tanks,
        morale,
    } = what
    else {
        unreachable!("only this is about how someone fares")
    };
    let mut parts = Vec::new();
    let number = |number: i32| number.unsigned_abs() as usize;
    match more_men {
        ..0 => parts.push(format!("loses {}", men(number(more_men)))),
        0 => {}
        1.. => parts.push(format!("gets {}", men(number(more_men)))),
    }
    match more_tanks {
        ..0 => parts.push(format!("loses {}", tanks(number(more_tanks)))),
        0 => {}
        1.. => parts.push(format!("gets {}", tanks(number(more_tanks)))),
    }
    if more_men != 0 {
        let before = from.men as i32;
        parts.push(changes("men", before, before + more_men));
    }
    if morale != 0.0 {
        let (before, now) = (from.morale, from.morale + morale);
        parts.push(format!("Morale {before:.1} to {:.1}", now.max(0.0)));
    }
    parts.join(", ")
}

/// What a Squad Leader sends a soldier to do, and what the soldier has done.
fn job_words(job: JobKind) -> &'static str {
    match job {
        JobKind::CarryWord => "carry word to the Platoon Leader",
        JobKind::FetchRounds => "fetch rounds",
        JobKind::HuntTank => "go after a tank",
    }
}

fn job_done(job: JobKind) -> &'static str {
    match job {
        JobKind::CarryWord => "carry word to the Platoon Leader",
        JobKind::FetchRounds => "bring the rounds",
        JobKind::HuntTank => "go after the tank",
    }
}

/// What these divisions are told to do from above, with `{place}` for where.
pub fn goal(goal: Goal, divisions: &[Land]) -> String {
    match goal {
        Goal::Hold(line) => format!("hold the {} line", Land::name_of_line(line, divisions)),
        Goal::Attack(_) => "attack the Soviets {place}".into(),
        Goal::Relieve(land) => {
            format!(
                "take over the {} line of the {}",
                land.line_name(),
                land.division()
            )
        }
        Goal::FillUp(_) => "leave the front and fill up {place}".into(),
    }
}

/// Why it is told so.
pub fn reason(reason: Reason) -> &'static str {
    match reason {
        Reason::StandFast => "the line can be held",
        Reason::BrokenThrough => "the enemy is behind the line and stronger",
        Reason::NeighboursWentBack => "the divisions beside it have gone back",
        Reason::CanBeTakenBack => "what was lost can be taken back",
        Reason::EnemyIsWeak => "the enemy is weak",
        Reason::HelpsANeighbour => "another division needs help",
        Reason::Arrives => "it has just come to the front",
        Reason::IsBroken => "it has lost too many men to stay there",
        Reason::OneIsBroken => "the division there has lost too many men",
        Reason::CorpsWantsIt => "the Corps General wants it",
        Reason::ArmyWantsIt => "the General of the Army wants it",
    }
}

fn effort(effort: Effort) -> &'static str {
    match effort {
        Effort::Main => "make the main attack",
        Effort::Attack => "attack once there are enough men",
        Effort::Hold => "stay and hold what they have",
        Effort::GoBack => "go back to what they hold",
    }
}

pub fn on_the(water: Water) -> &'static str {
    match water {
        Water::Lake => "the lakes",
        Water::Vuoksi => "the Vuoksi and the Kymi",
        Water::Sea => "the sea and Lake Ladoga",
        Water::Ocean => "the Arctic Ocean",
    }
}

pub fn bears(ice: Ice) -> &'static str {
    match ice {
        Ice::None => "bears nobody",
        Ice::Men => "bears men",
        Ice::Tanks => "bears tanks and trucks",
    }
}

/// What has happened, with `{place}` for where, and the claim or the like that GDScript has words for.
fn words(sector: &Sector, what: What) -> String {
    match what {
        What::Begins => "the battle begins".into(),
        What::DayBegins => "a new day begins".into(),
        What::StormBegins { groups, trucks } => {
            format!("a snowstorm begins and holds up {groups} Soviet groups and {trucks} trucks")
        }
        What::StormIsOver => "the snowstorm is over".into(),
        What::Freezes(water, ice) | What::Thaws(water, ice) => {
            format!("the ice on {} now {}", on_the(water), bears(ice))
        }
        What::Frostbite(lost) => format!("loses {} to frostbite", men(lost)),
        What::DayEnds(ending) => match ending {
            Ending::Held => "the day ends, and the line is held",
            Ending::Overrun => "the day ends, and the line is overrun",
            Ending::GivenUp => "the day ends, and the line is given up",
        }
        .into(),
        What::Wins(winner, victory) => {
            let because = match victory {
                Victory::Points => "the other has lost every major point",
                Victory::WipedOut => "the other has nobody left",
                Victory::Surrender => "the other has given up",
                Victory::CalledOff => "the attack is called off",
                Victory::City => "it has held all of Helsinki for 24 hours",
                Victory::Freed => "no Soviets are left in Finland",
            };
            let won = match victory {
                Victory::City | Victory::Freed => "war",
                _ => "battle",
            };
            format!(
                "the {} side wins the {won}, because {because}",
                side(winner)
            )
        }
        What::Directs(what, why) => {
            format!(
                "orders the division to {}, because {}",
                goal(what, &[sector.land()]),
                reason(why)
            )
        }
        What::IsDirected(what) => format!(
            "gets the Order from above to {}",
            goal(what, &[sector.land()])
        ),
        What::AsksForRelief => "asks those above to pull the broken division out".into(),
        What::AnswersTheCorps(response) => match response {
            Response::Obeys => "obeys the Order of the Corps General",
            Response::PutsOff => "puts the Order of the Corps General off for some hours",
            Response::Refuses => "refuses the Order of the Corps General",
            Response::Pretends => "writes that the Order is carried out, and doesn't do it",
        }
        .into(),
        What::WritesToTheCorps(word) => match word {
            Word::Holds => "writes to the corps that the division holds",
            Word::NeedsHelp => "writes to the corps that the division needs help",
            Word::BrokenThrough => "writes to the corps that the enemy has broken through",
            Word::AsksForRelief => "asks the corps to pull the division out",
            Word::Obeys => "writes to the corps that its Order is carried out",
            Word::PutsOff => "writes to the corps that its Order has to wait",
            Word::Refuses => "writes to the corps that its Order is refused",
            Word::NowhereToGo => "writes to the corps that no station is left behind the front",
            Word::TakesOver => "writes to the corps that someone else leads the division",
            Word::HasLied => "finds out that the Division General has lied",
        }
        .into(),
        What::RemovesTheGeneral => "takes the division away from its general".into(),
        What::DigsATrench(_) => "has dug a trench {place}".into(),
        What::OrdersABunker(_) => "orders a concrete bunker {place}".into(),
        What::BunkerIsBuilt(_) => "a new concrete bunker is ready {place}".into(),
        What::OrdersToBurn(_) => "orders the houses {place} to be burnt".into(),
        What::HousesBurn(_) => "houses burn {place}".into(),
        What::AsksAFort(_) => "asks a coastal fort to fire at the ground {place}".into(),
        What::AsksForAircraft(mission, _) => {
            format!("wants {} {{place}}", aircraft(mission))
        }
        What::AircraftAreSent(mission, _) => {
            format!("the corps sends {} {{place}}", aircraft(mission))
        }
        What::AircraftAreRefused(mission, refusal) => format!(
            "the corps sends no {}, because {}",
            aircraft(mission),
            match refusal {
                Refusal::Weather => "the weather is too bad",
                Refusal::Lost => "it has none",
                Refusal::NoneLeft => "all of them have flown today",
                Refusal::InTheAir => "all of them are in the air",
                Refusal::OthersFirst => "the last ones are kept for other generals",
                Refusal::CorpsRefuses => "its general said no",
                Refusal::OnTheMove => "all of them are moving to another airfield",
                Refusal::Elsewhere => "they wait at another airfield until theirs is open",
                Refusal::NoAirfield => "their airfield is closed or has no fuel and bombs",
            }
        ),
        What::AircraftBomb(side, _) => format!("{} aircraft drop bombs {{place}}", whose(side)),
        What::AircraftDropSupplies(side, _) => {
            format!("{} aircraft drop supplies {{place}}", whose(side))
        }
        What::FallForAFalseMark(side, _) => {
            format!("{} aircraft fall for a false mark {{place}}", whose(side))
        }
        What::AircraftSpot(side, _) => format!("{} aircraft see enemies {{place}}", whose(side)),
        What::ShipSails(_) => "sends a battleship {place} to shell a coastal fort".into(),
        What::ShipShells(_) => "has a battleship shell the coastal fort {place}".into(),
        What::FortFiresAtAShip(_) => "has the coastal fort fire at a battleship {place}".into(),
        What::FortLosesGuns(_, number) => {
            let guns = if number == 1 { "gun" } else { "guns" };
            format!("shells of a battleship silence {number} {guns} of the coastal fort {{place}}")
        }
        What::ShipIsBombed { hits, near, .. } => {
            format!("a battleship {{place}} is hit by {hits} bombs, and {near} land close to it")
        }
        What::ShipIsDrivenOff(_) => "a battleship {place} has had enough and turns back".into(),
        What::ShipSinks(_) => "a battleship sinks {place}".into(),
        What::AirfieldIsBombed {
            side: whose,
            craters,
            aircraft,
            loads,
            ..
        } => format!(
            "bombs hit the {} airfield {{place}}: {craters} craters in the runway, {aircraft} aircraft destroyed, \
             fuel and bombs for {loads} aircraft lost",
            side(whose)
        ),
        What::AirfieldIsRepaired(_) => "the runway {place} is repaired".into(),
        What::MovesGuns(mm, _) => format!("sends {mm} mm anti-aircraft guns {{place}}"),
        What::ShootsDownAircraft(side) => format!("shoots down a {} aircraft", whose(side)),
        What::MovesTheFront(line) => {
            let name = Land::name_of_line(line, &[sector.land()]);
            format!("the front is at the {name} line from now on")
        }
        What::IsSentOn(_) => "is told to go on to {place}".into(),
        What::IsToldTo(what) => format!("is told to {}", effort(what)),
        What::AreSurrounded(number) => format!("{} are surrounded", men(number)),
        What::AreFreeAgain(number) => {
            format!("{} who were surrounded have a way back again", men(number))
        }
        What::BreakOut(number) => format!("has {} break out", men(number)),
        What::SendsMenAway(number) => format!("sends {} to another division", men(number)),
        What::GetsMen(number) => format!("gets {} from another division", men(number)),
        What::IsReinforced(number) => format!("a new division of {} arrives", men(number)),
        What::GetsNewMen(number) => format!("gets {} for those who have fallen", men(number)),
        What::Orders(whom, task) => format!("orders the {} to {}", name(sector, whom), order(task)),
        What::CallsShells(_) => "calls for shells on the Soviets {place}".into(),
        What::SendsEngineers(whom) => format!("sends engineers to the {}", name(sector, whom)),
        What::SendsRadio(whom, help) => {
            format!("sends {} to the {}", radio(help), name(sector, whom))
        }
        What::SendsTheReserve(whom) => format!("sends more men to the {}", name(sector, whom)),
        What::Prioritises(unit, priority) => {
            let when = match priority {
                Priority::High => "first",
                Priority::Normal => "as usual",
                Priority::Low => "last",
            };
            format!(
                "has the {} supplied {when}",
                name(sector, Who::Company(unit))
            )
        }
        What::Punishes(whom, punishment) => {
            let does = match punishment {
                Punishment::Warning => "warns",
                Punishment::WorseSupport => "sends less help to",
                Punishment::Removal => "removes",
                Punishment::Execution => "executes",
            };
            format!("{does} the leader of the {}", name(sector, whom))
        }
        What::TakesOver => "the player leads it from now on".into(),
        What::SergeantTakesOver => "a sergeant leads it from now on".into(),
        What::TellsSquad(task) => format!("the squad is told to {}", squad_order(task)),
        What::Commands(it) => command(it),
        What::Answers(Answer::Obey) => "obeys its Order".into(),
        What::Answers(Answer::Improvise) => "does it in another way than ordered".into(),
        What::Answers(Answer::Refuse) => "refuses its Order".into(),
        What::CarriesOut(it) => format!("does it: the Platoon Leader {}", command(it)),
        What::OrderGoesByRunner(task) => format!("a Runner takes the Order to {}", order(task)),
        What::OrderArrives(task) => format!("gets the Order to {}", order(task)),
        What::OrderIsLost(task) => format!("the Order to {} is lost", order(task)),
        What::SquadOrderArrives(task) => format!("gets the Order to {}", squad_order(task)),
        What::SquadOrderIsLost(task) => format!("the Order to {} is lost", squad_order(task)),
        What::ChangesTheOrder(whom, change) => {
            format!("{} the {}", changes_to_an_order(change), name(sector, whom))
        }
        What::ChangesTheReport(whom, change) => format!(
            "{} the Report from the {}",
            changes_to_a_report(change),
            name(sector, whom)
        ),
        What::Refuses(task) => format!("refuses to {}", order(task)),
        What::Obeys(task) => format!("now obeys the Order to {}", order(task)),
        What::Writes {
            losses,
            is_lie,
            is_mistaken,
            ..
        } => {
            let truth = match (is_lie, is_mistaken) {
                (true, _) => ", which is a lie",
                (false, true) => ", and it is read wrong",
                (false, false) => "",
            };
            format!("writes \"{{claim}}, {} lost\"{truth}", men(losses))
        }
        What::ReportArrives(from, _) => {
            format!(
                "reads the Report \"{{claim}}\" from the {}",
                name(sector, from)
            )
        }
        What::ReportIsLost(_) => "the Report \"{claim}\" is lost".into(),
        What::CatchesALie(whom) => format!("catches the {} in a lie", name(sector, whom)),
        What::Fares { .. } => fares(what),
        What::IsAttacked { by, barrage } => {
            let after = if barrage { " after a barrage" } else { "" };
            format!("is attacked by {}{after}", name(sector, Who::Soviets(by)))
        }
        What::Attacks(group) => format!("attacks {}", name(sector, Who::Soviets(group))),
        What::FightEnds(result) => match result {
            FightResult::Won => "wins its fight",
            FightResult::Overrun => "is overrun",
            FightResult::BrokeOff => "breaks off its fight",
            FightResult::StrikesBack => "is overrun and strikes back at once",
        }
        .into(),
        What::MenRun(number) => format!("{} run", men(number)),
        What::Runs => "everyone runs".into(),
        What::Surrenders(number) => format!("{} surrender", men(number)),
        What::Withdraws { is_ordered: true } => "goes back, as ordered".into(),
        What::Withdraws { is_ordered: false } => "goes back without an Order".into(),
        What::Disobeys => "won't do what it was told".into(),
        What::TellsToFireAt(metres) => format!("the Squad Leader says to fire at {metres} m"),
        What::SendsOnAJob(job) => format!("sends you to {}", job_words(job)),
        What::DoesAJob(job) => format!("you {}", job_done(job)),
        What::DodgesAJob(job) => format!("you don't {}", job_words(job)),
        What::Wanders => "you leave the squad".into(),
        What::RunsFromTheEnemy => "you run from the enemy".into(),
        What::HitsAnOwnMan => "one of them hits an own man by accident".into(),
        What::MurdersAnOwnMan => "one of them murders an own man".into(),
        What::LeaderFalls => "its leader falls".into(),
        What::SendsAPatrol(_) => "sends a Patrol to look {place}".into(),
        What::PatrolRaids(group) => {
            format!("its Patrol raids {}", name(sector, Who::Soviets(group)))
        }
        What::PatrolIsCaught(lost) => format!("its Patrol is caught and loses {}", men(lost)),
        What::GunsFire(_) => "the Finnish guns fire at the ground {place}".into(),
        What::TankGunFires => "its anti-tank gun fires".into(),
        What::TanksBreakDown(number) => format!("{number} of its tanks break down"),
        What::TankGunIsLost => "the anti-tank gun is lost".into(),
        What::TanksFireAt(whom) => format!("its tanks fire at those of the {}", name(sector, whom)),
        What::TanksShell(whom) => format!("its tanks shell the {}", name(sector, whom)),
        What::SovietGunsFire => "the Soviet guns fire".into(),
        What::ShootsAt(group) => format!("shoots at {}", name(sector, Who::Soviets(group))),
        What::BunkerIsLost => "loses a bunker".into(),
        What::BunkerIsRebuilt(_, Harm::Damaged) => {
            "engineers have repaired a bunker {place}".into()
        }
        What::BunkerIsRebuilt(_, Harm::Destroyed) => {
            "engineers have built a bunker of logs in place of the lost one {place}".into()
        }
        What::RepairCrewsFall(number) => format!("the repair crews lose {}", men(number)),
        What::WireIsCut => "its telephone wire is cut".into(),
        What::WireIsMended => "its telephone works again".into(),
        What::RadioIsLost => "its radio is lost".into(),
        What::RadioWorks => "its radio works again".into(),
        What::EngineersArrive => "engineers arrive".into(),
        What::EngineersGoBack => "its engineers go back to Headquarters".into(),
        What::ReplacementArrives => "a new commander arrives".into(),
        What::Trusts(from, to) => changes("Trust in its leader", from, to),
        What::Stands(from, to) => changes("Standing of its leader", from, to),
        What::Fears(from, to) => changes("Fear of its leader", from, to),
        What::DepotsAreFilled { shells, men: more } => {
            format!("the depots get {shells} shells and {}", men(more))
        }
        What::TruckIsLoaded {
            side: whose,
            by,
            to,
            men: more,
        } => {
            let to = to.map_or("the guns".into(), |to| match to {
                Who::Soviets(_) => name(sector, to),
                _ => format!("the {}", name(sector, to)),
            });
            let with = if more == 0 {
                String::new()
            } else {
                format!(" with {}", men(more))
            };
            let who = transport(whose, by);
            format!("{who} leaves for {to}{with}")
        }
        What::TruckIsLost(whose, by) => format!("{} is lost", transport(whose, by)),
        What::NoWayThrough => "neither trucks nor sleds can reach it".into(),
        What::IsSupplied { men: 0 } => "gets supplies".into(),
        What::IsSupplied { men: more } => format!("gets supplies and {}", men(more)),
        What::GunsAreSupplied(whose) => format!("the {} guns get shells", side(whose)),
        What::RunsShort(_) => "runs short of {good}".into(),
        What::HasEnough(_) => "has enough {good} again".into(),
        What::Comfort(from, to) => {
            changes("food and warmth,", format!("{from}%"), format!("{to}%"))
        }
        What::TakesPoint(whose, _) => {
            format!("takes the ground {{place}} for the {} side", side(whose))
        }
        What::NeighboursTakePoint(whose, _) => {
            format!(
                "the next division takes the ground {{place}} for the {} side",
                side(whose)
            )
        }
        What::DepotIsLost(whose, _) => format!("the {} depot {{place}} is lost", side(whose)),
        What::DepotIsBombed(whose, _) => {
            format!("bombs destroy goods in the {} depot {{place}}", side(whose))
        }
        What::LineIsCut(whose, _, by) => {
            let by = match by {
                Cut::Shells => "shells",
                Cut::Bombs => "bombs",
                Cut::Raiders => "raiders",
                Cut::Retreat => "men who went back",
                Cut::Taken => "the enemy, who took a station on it",
            };
            format!("the {} railway is cut {{place}} by {by}", side(whose))
        }
        What::LineIsOpen(whose) => format!("{} trains get through again", side(whose)),
        What::TrainIsLost(whose, _) => format!("a {} train is lost {{place}}", side(whose)),
        What::SuppliesComeTo(whose, _) => {
            format!("the {} supplies come in {{place}} from now on", side(whose))
        }
        What::MendsFirst(_) => "has the repair crews go {place} first".into(),
        What::Plans => "makes a plan for the day".into(),
        What::WaitsBehind => "waits behind the front with those who are left".into(),
        What::GoesBack => "is calm again and goes back to its post".into(),
        What::Arrives => "arrives".into(),
        What::StopsOnTheWay => "is thrown back and goes no further".into(),
        What::GoesOver(to) => format!("goes over to Sector {}", to + 1),
        What::ComesOver { from, because } => format!(
            "comes over from Sector {}, where this was event #{}",
            from + 1,
            because.number()
        ),
        What::Joins(group) => format!("goes on as part of {}", name(sector, Who::Soviets(group))),
        What::TanksGoOnFrom(group) => {
            format!("goes on without {}", name(sector, Who::Soviets(group)))
        }
        What::Sends(group, _) => format!(
            "sends {} to the ground {{place}}",
            name(sector, Who::Soviets(group))
        ),
        What::Moves(does, _) => match does {
            Move::Waits => "waits {place}",
            Move::Gathers => "gathers {place}",
            Move::Attacks => "sets out to attack {place}",
            Move::Holds => "holds the ground {place}",
            Move::Retreats => "goes back to the ground {place}",
            Move::Leaves => "leaves the battle",
        }
        .into(),
    }
}

fn aircraft(mission: AirMission) -> &'static str {
    match mission {
        AirMission::CloseSupport => "bombers against troops",
        AirMission::Interdiction => "bombers against supplies",
        AirMission::AirfieldAttack => "bombers against an airfield",
        AirMission::ShipAttack => "bombers against a battleship",
        AirMission::Patrol => "fighters on patrol",
        AirMission::Interception => "fighters against bombers",
        AirMission::Reconnaissance => "reconnaissance aircraft",
        AirMission::SupplyDrop => "aircraft with supplies",
    }
}

fn whose(side: Side) -> &'static str {
    match side {
        Side::Finns => "Finnish",
        Side::Soviets => "Soviet",
    }
}

fn place(what: What) -> Option<Place> {
    match what {
        What::Orders(_, task)
        | What::OrderGoesByRunner(task)
        | What::OrderArrives(task)
        | What::OrderIsLost(task)
        | What::Refuses(task)
        | What::Obeys(task) => task.place(),
        What::Directs(Goal::Attack(place) | Goal::FillUp(place), _)
        | What::IsDirected(Goal::Attack(place) | Goal::FillUp(place))
        | What::DigsATrench(place)
        | What::OrdersABunker(place)
        | What::BunkerIsBuilt(place)
        | What::OrdersToBurn(place)
        | What::HousesBurn(place)
        | What::AsksAFort(place)
        | What::ShipSails(place)
        | What::ShipShells(place)
        | What::FortFiresAtAShip(place)
        | What::FortLosesGuns(place, _)
        | What::ShipIsBombed { at: place, .. }
        | What::ShipIsDrivenOff(place)
        | What::ShipSinks(place)
        | What::AsksForAircraft(_, place)
        | What::AircraftAreSent(_, place)
        | What::AircraftBomb(_, place)
        | What::AircraftDropSupplies(_, place)
        | What::FallForAFalseMark(_, place)
        | What::AirfieldIsBombed { at: place, .. }
        | What::AirfieldIsRepaired(place)
        | What::MovesGuns(_, place)
        | What::BunkerIsRebuilt(place, _)
        | What::AircraftSpot(_, place)
        | What::CallsShells(place)
        | What::SendsAPatrol(place)
        | What::GunsFire(place)
        | What::TakesPoint(_, place)
        | What::NeighboursTakePoint(_, place)
        | What::DepotIsLost(_, place)
        | What::DepotIsBombed(_, place)
        | What::IsSentOn(place)
        | What::LineIsCut(_, place, _)
        | What::TrainIsLost(_, place)
        | What::SuppliesComeTo(_, place)
        | What::MendsFirst(place)
        | What::Sends(_, place)
        | What::Moves(_, place) => Some(place),
        _ => None,
    }
}

fn claim(what: What) -> Option<Claim> {
    match what {
        What::Writes { claim, .. } | What::ReportArrives(_, claim) | What::ReportIsLost(claim) => {
            Some(claim)
        }
        _ => None,
    }
}

/// An event of another Sector in one line, such as
/// "#214  day 1, 16:23  5th Company: gets supplies  because of #198".
fn line(sector: &Sector, id: EventId, event: &Happening) -> String {
    let mut what = words(sector, event.what);
    if let Some(place) = place(event.what) {
        let at = format!("at {} m east, {} m north", place.east, place.north);
        what = what.replace("{place}", &at);
    }
    if let Some(claim) = claim(event.what) {
        what = what.replace("{claim}", &claim_name(claim).replace('_', " "));
    }
    if let What::RunsShort(good) | What::HasEnough(good) = event.what {
        what = what.replace("{good}", supplies::good_name(good));
    }
    let minutes = sector.unix_time_at(event.at).div_euclid(60);
    let day = minutes.div_euclid(24 * 60) - sector.unix_time_at(0).div_euclid(24 * 60 * 60) + 1;
    let (hour, minute) = (
        minutes.div_euclid(60).rem_euclid(24),
        minutes.rem_euclid(60),
    );
    let who = name(sector, event.who);
    let mut line = format!(
        "#{}  day {day}, {hour:02}:{minute:02}  {who}: {what}",
        id.number()
    );
    for (index, cause) in event.causes.iter().enumerate() {
        let before = if index == 0 { "  because of " } else { ", " };
        line += &format!("{before}#{}", cause.number());
    }
    line + "\n"
}

fn number(id: EventId) -> i32 {
    i32::try_from(id.number()).expect("a War has fewer events than that")
}

#[godot_api(secondary)]
impl WarSession {
    /// The newest events before this one, newest first, and at most so many. `level` is general,
    /// companies, platoons, squads or soviets, and `matter` commands, messages, fights, fates or supply.
    /// Empty means all of them.
    #[func]
    fn events(&self, level: GString, matter: GString, before: i32, count: i32) -> PackedInt32Array {
        let (level, matter) = (level.to_string(), matter.to_string());
        let trace = self.session.sector().trace();
        let events = trace.all().rev().filter(|(id, event)| {
            number(*id) < before
                && (level.is_empty() || self::level(event.who) == level)
                && (matter.is_empty() || self::matter(event.what) == matter)
        });
        let newest = events.take(crate::whole(count));
        newest.map(|(id, _)| number(id)).collect()
    }

    /// Every link that the rules promise, and how it has done in this War.
    #[func]
    fn links(&self) -> Array<VarDictionary> {
        let times = simulation::followed(self.session.sector().trace());
        let links = simulation::expected().iter().zip(times);
        let told = links.map(|(link, times)| {
            vdict! {
                "status" => times.status().name(),
                "cause" => format!("{}: {}", link.from.name(), link.cause),
                "effect" => format!("{}: {}", link.to.name(), link.effect),
                "causes" => crate::count(times.causes),
                "led_on" => crate::count(times.led_on),
            }
        });
        told.collect()
    }

    #[func]
    fn event_count(&self) -> i32 {
        crate::count(self.session.sector().trace().len())
    }

    /// The number of the oldest event that is still known. In a whole front that is about a day ago.
    #[func]
    fn first_event(&self) -> i32 {
        let first = self.session.sector().trace().all().next();
        number(first.expect("a War begins with an event").0)
    }

    /// Everything that has happened lately in another Sector, a line for each event. Empty for the
    /// player's own.
    #[func]
    fn history_of(&self, sector: i32) -> GString {
        let others = self.session.front().other_sectors();
        let others = others.expect("GDScript only asks if there are other Sectors");
        let told = others.look_at(crate::whole(sector), |sector| {
            let lines = sector
                .trace()
                .all()
                .map(|(id, event)| line(sector, id, event));
            lines.collect::<String>()
        });
        GString::from(&told.unwrap_or_default())
    }

    /// One event: when it began and ended, in words, what led to it and what came of it.
    #[func]
    fn event(&self, number: i32) -> VarDictionary {
        let mut told = self.event_and_causes(number);
        let trace = self.session.sector().trace();
        let found = trace.numbered(crate::whole(number));
        let (id, _) = found.expect("GDScript only asks for events that there are");
        let effects: PackedInt32Array = trace.effects(id).map(self::number).collect();
        told.set("effects", &effects);
        told
    }

    /// The same without what came of it, which takes long to find for every event.
    #[func]
    fn event_and_causes(&self, number: i32) -> VarDictionary {
        let sector = self.session.sector();
        let trace = sector.trace();
        let found = trace.numbered(crate::whole(number));
        let (_, event) = found.expect("GDScript only asks for events that there are");
        let Happening {
            at,
            until,
            who,
            what,
            ref causes,
            by_the_player,
        } = *event;
        let known = causes.iter().filter(|cause| trace.known(**cause).is_some());
        let causes: PackedInt32Array = known.copied().map(self::number).collect();
        let mut told = vdict! {
            "began" => self.time_at(at),
            "ended" => self.time_at(until),
            "who" => name(sector, who),
            "level" => level(who),
            "what" => words(sector, what),
            "by_the_player" => by_the_player,
            "causes" => &causes,
        };
        if let Some(place) = place(what) {
            told.set("place", map::vector(place));
        }
        if let Some(claim) = claim(what) {
            told.set("claim", claim_name(claim));
        }
        if let What::RunsShort(good) | What::HasEnough(good) = what {
            told.set("good", supplies::good_name(good));
        }
        told
    }
}
