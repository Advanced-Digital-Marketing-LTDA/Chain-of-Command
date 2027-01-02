//! Battles in which the player uses everything that each Post can do.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use simulation::{
    Aim, Aircraft, Alert, Answer, ArmyCommand, ArmyOrder, Claim, Command, CorpsCommand, CorpsOrder,
    Front, Frontier, General, Judgement, Land, News, Place, Post, Priority, RadioHelp, Seat,
    Sector, SectorCommand, Sent, Share, Side, Spot, SupremeCommand, SupremeDesk, Task, Trace, War,
    WholeFront,
};

const HOUR: u64 = 60 * 60 * War::STEPS_PER_SECOND as u64;

/// Who commands the Finns in a battle, and for how many days.
#[derive(Clone, Copy)]
pub enum Led {
    /// The AI does everything.
    ByNobody(u32),
    /// The player attacks as the Branch General, and is hard on their commanders.
    ByAGeneral(u32),
    ByAPlatoonLeader(u32),
    ByASquadLeader(u32),
    /// The player is a soldier who stays, walks off and runs as he likes.
    BySoldier(u32),
    /// The AI, in three Sectors next to each other.
    OnTheIsthmus(u32),
    /// The player as a Corps General, who gives every division Orders and removes a general a day.
    InACorps(u32),
    /// The player as the General of the Army, who gives every corps Orders, moves a division and the main effort,
    /// and removes a general a day.
    InAnArmy(u32),
    /// The player as the Supreme Commander, who marks objectives, changes every share, sends aircraft elsewhere,
    /// and removes a general a day.
    OfEveryone(u32),
}

/// Plays all of them, as many at once as there are cores. Returns what has happened in each Sector.
pub fn play(battles: &[(Led, u64)]) -> Vec<Trace> {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let plays = || {
        let mut traces = Vec::new();
        while let Some((led, seed)) = battles.get(next.fetch_add(1, Ordering::Relaxed)) {
            traces.extend(plays_one(*led, *seed));
        }
        traces
    };
    thread::scope(|scope| {
        let crew: Vec<_> = (0..cores).map(|_| scope.spawn(plays)).collect();
        let traces = crew.into_iter().map(|one| one.join().expect("it plays"));
        traces.flatten().collect()
    })
}

fn plays_one(led: Led, seed: u64) -> Vec<Trace> {
    match led {
        Led::ByNobody(days) => vec![by_nobody(seed, days)],
        Led::ByAGeneral(days) => vec![by_a_general(seed, days)],
        Led::ByAPlatoonLeader(days) => vec![by_a_leader(Front::new(seed), seed, days)],
        Led::ByASquadLeader(days) => vec![by_a_leader(Front::of_a_squad_leader(seed), seed, days)],
        Led::BySoldier(days) => vec![by_a_soldier(seed, days)],
        Led::OnTheIsthmus(days) => on_the_isthmus(seed, days),
        Led::InACorps(days) => in_a_corps(seed, days),
        Led::InAnArmy(days) => in_an_army(seed, days),
        Led::OfEveryone(days) => of_everyone(seed, days),
    }
}

fn by_nobody(seed: u64, days: u32) -> Trace {
    let mut sector = Sector::new(seed);
    let mut general = General::new(&mut sector);
    for _ in 0..days {
        while sector.ending().is_none() {
            if sector.step().contains(&Alert::ReportArrived) {
                general.reads(&mut sector);
            }
        }
        if !sector.next_day() {
            break;
        }
        general.plan_the_day(&mut sector);
    }
    sector.trace().clone()
}

fn by_a_general(seed: u64, days: u32) -> Trace {
    let mut front = Front::of_a_general(seed);
    for _ in 0..days {
        while front.sector().ending().is_none() {
            let steps = front.sector().steps();
            if steps % HOUR == HOUR / 2 {
                for command in every_hour(front.sector(), seed, seed + steps / HOUR) {
                    front.command_sector(command);
                }
            }
            front.step();
        }
        if !front.next_day() {
            break;
        }
    }
    front.sector().trace().clone()
}

/// Two companies go for the front of the Soviets or for what supplies them, or everyone goes back as far
/// as they can. One other thing happens too.
fn every_hour(sector: &Sector, seed: u64, hour: u64) -> Vec<SectorCommand> {
    let unit = (hour % 9) as usize;
    let theirs = sector
        .holders()
        .filter(|(point, holder)| (point.belongs_to, *holder) == (Side::Soviets, Side::Soviets));
    let targets: Vec<Place> = theirs.map(|(point, _)| point.place).collect();
    let target = match seed % 3 {
        0 => targets.first(),
        _ => targets.last(),
    };
    let Some(&target) = target else {
        return Vec::new();
    };
    let at = sector.units()[unit].platoons()[0].place();
    let other = match hour % 10 {
        4..=8 => for_the_company(unit, hour),
        _ => on_the_ground(unit, at, target, hour),
    };
    let attacks = |unit: usize| {
        let task = match seed % 3 {
            2 => Task::WithdrawTo(Place { north: 5_500, ..at }),
            _ => Task::Attack(target),
        };
        order(unit % 9, task)
    };
    vec![attacks(unit + 1), attacks(unit + 4), other]
}

fn order(unit: usize, task: Task) -> SectorCommand {
    SectorCommand::Order { unit, task }
}

/// What a General does for or to one company.
fn for_the_company(unit: usize, hour: u64) -> SectorCommand {
    let help = [RadioHelp::Radio, RadioHelp::RadioMan, RadioHelp::Both];
    match hour % 10 {
        4 => SectorCommand::SendEngineers(unit),
        5 => SectorCommand::SendRadio(unit, help[unit % 3]),
        6 => SectorCommand::Prioritise(unit, Priority::High),
        7 => SectorCommand::RemoveCommander(unit),
        _ if hour % 40 == 8 => SectorCommand::ExecuteCommander(unit),
        _ => order(unit, Task::SendReport),
    }
}

/// What a General has done somewhere near a company that is here, or at the target.
fn on_the_ground(unit: usize, at: Place, target: Place, hour: u64) -> SectorCommand {
    let to = |north: i32| Place {
        north: at.north + north,
        ..at
    };
    match hour % 10 {
        0 => SectorCommand::Shell(target),
        1 | 2 => order(unit, Task::Patrol(to(-900))),
        3 => order(unit, Task::WithdrawTo(to(400))),
        _ => order(
            unit,
            Task::SendPlatoon {
                platoon: 0,
                to: to(-300),
                attacks: true,
            },
        ),
    }
}

/// The player leads a platoon or a squad, and does something every ten minutes.
fn by_a_leader(mut front: Front, seed: u64, days: u32) -> Trace {
    for _ in 0..days {
        while front.war().ending().is_none() {
            front.step();
            if front.war().battle().player().fallen && !front.replaces_the_fallen() {
                break;
            }
            let steps = front.sector().steps();
            if steps.is_multiple_of(HOUR / 6) {
                let command = as_leader(&front, seed, steps / (HOUR / 6));
                front.command(command);
            }
        }
        if front.loses_the_post() {
            front.starts_over();
        }
        if !front.next_day() {
            break;
        }
    }
    front.sector().trace().clone()
}

/// The player is a soldier, and every five minutes stands still, goes forward or goes back for half a minute.
fn by_a_soldier(seed: u64, days: u32) -> Trace {
    let mut front = Front::at_a_post(seed, Post::Soldier);
    let five_minutes = HOUR / 12;
    for _ in 0..days {
        while front.war().ending().is_none() {
            front.step();
            if front.war().battle().player().fallen && !front.replaces_the_fallen() {
                break;
            }
            let steps = front.sector().steps();
            let way = [1.0, -1.0, 0.0][((seed + steps / five_minutes) % 3) as usize];
            if steps.is_multiple_of(five_minutes) {
                front.command(Command::Walk(Spot::new(0.0, way)));
            } else if steps % five_minutes == HOUR / 120 {
                front.command(Command::Walk(Spot::new(0.0, 0.0)));
            }
        }
        if front.loses_the_post() {
            front.starts_over();
        }
        if !front.next_day() {
            break;
        }
    }
    front.sector().trace().clone()
}

/// Everyone is honest and does as they are told, except for leaders with an odd seed from their second day
/// on: they have to earn some Standing before they can lose it.
fn as_leader(front: &Front, seed: u64, turn: u64) -> Command {
    let is_honest = seed.is_multiple_of(2) || turn < 24 * 6;
    match turn % 12 {
        4..=6 | 10 | 11 => with_the_squads(front, turn, is_honest),
        _ => with_the_company(front, turn, is_honest),
    }
}

/// What a leader says to the squads.
fn with_the_squads(front: &Front, turn: u64, is_honest: bool) -> Command {
    let squad = match front.seat() {
        Seat::Squad(_, _, squad) => squad,
        _ => (turn % 5) as usize,
    };
    match turn % 12 {
        4 => Command::Judge(squad, Judgement::Praise),
        5 => Command::Judge(squad, Judgement::Blame),
        6 => Command::CallSquad(squad),
        10 => Command::HuntTank(squad),
        _ if is_honest => Command::KeepDown(squad, false),
        _ => Command::SendSquad(squad, front.war().battle().player().spot),
    }
}

/// What a leader answers and writes to the company.
fn with_the_company(front: &Front, turn: u64, is_honest: bool) -> Command {
    match turn % 12 {
        0 if is_honest => Command::Answer(Answer::Obey),
        0 => Command::Answer(Answer::Refuse),
        1..=3 => for_help(front, turn, is_honest),
        _ => match for_things(front, turn, is_honest) {
            Some(claim) => writes(claim, losses(front)),
            None => with_the_squads(front, turn, is_honest),
        },
    }
}

/// The first three turns write about the fight itself.
fn for_help(front: &Front, turn: u64, is_honest: bool) -> Command {
    match (is_honest, turn % 12) {
        (true, _) => writes(Claim::NeedHelp, losses(front)),
        (false, 1) => writes(Claim::Holding, losses(front)),
        (false, _) => writes(Claim::NeedHelp, losses(front) + 9),
    }
}

/// What a leader asks for on this turn, if anything.
fn for_things(front: &Front, turn: u64, is_honest: bool) -> Option<Claim> {
    match turn % 12 {
        7 if !is_honest || front.war().wire_cut_at().is_some() => Some(Claim::NeedEngineers),
        8 => {
            let help = front.war().radio_help();
            let lie = (!is_honest).then_some(RadioHelp::Both);
            let needed = help.or(lie).map(Claim::NeedRadio);
            Some(needed.unwrap_or(Claim::NeedHelp))
        }
        9 if !is_honest => Some(Claim::NeedSupplies),
        _ => None,
    }
}

fn losses(front: &Front) -> usize {
    let battle = front.war().battle();
    match front.war().squad_post() {
        Some(post) => post.losses(battle),
        None => battle.losses(),
    }
}

fn writes(claim: Claim, losses: usize) -> Command {
    Command::Report {
        news: News { claim, losses },
        runners: 1,
    }
}

fn on_the_isthmus(seed: u64, days: u32) -> Vec<Trace> {
    let mut front = WholeFront::new(seed, Land::on_the_first_day(), None);
    front.go_on(24 * HOUR * u64::from(days));
    let traces = (0..front.sectors()).map(|it| front.look_at(it, |sector| sector.trace().clone()));
    traces
        .map(|trace| trace.expect("nobody leads it"))
        .collect()
}

fn in_a_corps(seed: u64, days: u32) -> Vec<Trace> {
    above_the_divisions(seed, days, Post::CorpsGeneral, |front, turn| {
        for command in to_the_divisions(front, turn) {
            front.command_corps(command);
        }
    })
}

fn in_an_army(seed: u64, days: u32) -> Vec<Trace> {
    above_the_divisions(seed, days, Post::ArmyGeneral, |front, turn| {
        for command in to_the_corps(front, turn) {
            front.command_army(command);
        }
    })
}

fn of_everyone(seed: u64, days: u32) -> Vec<Trace> {
    above_the_divisions(seed, days, Post::SupremeCommander, |front, turn| {
        for command in to_everyone(front, turn) {
            front.command_as_supreme(command);
        }
    })
}

/// Nobody has to begin a day for a general above the divisions, so their war goes on with every step.
fn above_the_divisions(
    seed: u64,
    days: u32,
    post: Post,
    commands: impl Fn(&mut Front, u64),
) -> Vec<Trace> {
    let mut front = Front::of_many(seed, post, Land::on_the_first_day(), 0);
    let until = 24 * HOUR * u64::from(days);
    while front.sector().steps() < until {
        let now = front.sector().steps();
        if now % (3 * HOUR) == HOUR {
            commands(&mut front, seed + now / HOUR);
        }
        front.step();
        assert!(front.sector().steps() > now, "the war goes on by itself");
    }
    let others = front.other_sectors().expect("there are other divisions");
    let traces = (0..others.sectors()).map(|it| others.look_at(it, |it| it.trace().clone()));
    let own = front.sector().trace().clone();
    traces.flatten().chain([own]).collect()
}

fn to_the_divisions(front: &Front, turn: u64) -> Vec<CorpsCommand> {
    let others = front.other_sectors().expect("there are other divisions");
    let rolls = others.rolls().iter().enumerate();
    let its = rolls.filter(|(_, roll)| others.desk().commands(roll));
    let its: Vec<usize> = its.map(|(number, _)| number).collect();
    let mut commands = vec![CorpsCommand::AskForADivision];
    for (number, division) in its.iter().enumerate() {
        let next = its[(number + 1) % its.len()];
        let land = others.lands()[*division];
        let (point, lines) = (land.points[0].place, land.lines());
        let order = match (turn + number as u64) % 5 {
            0 => CorpsOrder::Hold(lines[lines.len() - 2].line()),
            1 => CorpsOrder::Attack(*division, point),
            2 => CorpsOrder::Relieve(next),
            3 => CorpsOrder::WaitBehind(next),
            _ => CorpsOrder::Hold(lines[0].line()),
        };
        commands.push(CorpsCommand::Order(*division, order));
    }
    if turn.is_multiple_of(8) {
        commands.push(CorpsCommand::Remove(its[turn as usize / 8 % its.len()]));
    }
    commands
}

fn to_the_corps(front: &Front, turn: u64) -> Vec<ArmyCommand> {
    let others = front.other_sectors().expect("there are other divisions");
    let (desk, rolls) = (others.army_desk(), others.rolls());
    let corps: Vec<String> = desk
        .corps(rolls.iter())
        .iter()
        .map(ToString::to_string)
        .collect();
    let all = corps.iter().zip(turn..);
    let mut commands: Vec<ArmyCommand> = all
        .map(|(its, turn)| {
            let lines = desk.lines(its, rolls.iter().zip(others.lands()));
            let points = others.lands()[turn as usize % rolls.len()].points.iter();
            let order = match turn % 3 {
                0 => ArmyOrder::Attack(points.last().expect("it has some").place),
                1 => ArmyOrder::Hold(lines[0]),
                _ => ArmyOrder::Hold(lines[lines.len() - 2]),
            };
            ArmyCommand::Order(its.clone(), order)
        })
        .collect();
    let next = corps[turn as usize % corps.len()].clone();
    let to = (!turn.is_multiple_of(3)).then(|| next.clone());
    commands.push(ArmyCommand::Give(turn as usize / 3 % rolls.len(), to));
    commands.push(ArmyCommand::MainEffort(Some(next.clone())));
    if turn.is_multiple_of(8) {
        commands.push(ArmyCommand::Remove(next));
    }
    commands
}

fn to_everyone(front: &Front, turn: u64) -> Vec<SupremeCommand> {
    let others = front.other_sectors().expect("there are other divisions");
    let (desk, lands, rolls) = (others.supreme_desk(), others.lands(), others.rolls());
    let all = desk.staff().corps(rolls.iter());
    let all: Vec<String> = all.iter().map(ToString::to_string).collect();
    let pick = |from: u64, of: usize| (turn + from) as usize % of;
    let land = lands[pick(0, lands.len())];
    let place = land.points.last().expect("it has some").place;
    let to = SupremeDesk::can_go_to(place, rolls.iter().zip(lands));
    let to = to.into_iter().map(str::to_owned).collect();
    let today = u32::try_from(front.sector().steps() / (24 * HOUR)).expect("the war is short");
    let aim = match turn % 3 {
        0 => Aim::Attack(place),
        1 => Aim::Capture {
            place,
            from: today,
            until: today,
        },
        _ => Aim::Hold(land.lines()[0].line()),
    };
    let part = Frontier::ALL[pick(0, Frontier::ALL.len())];
    let sent = Sent {
        from: all[pick(0, all.len())].clone(),
        to: all[pick(1, all.len())].clone(),
        aircraft: Aircraft::ALL[pick(0, Aircraft::ALL.len())],
        many: 3,
    };
    let mut commands = vec![
        SupremeCommand::Mark(aim, to),
        SupremeCommand::ShareMen(part, Share::ALL[pick(1, Share::ALL.len())]),
        SupremeCommand::ShareSupply(part, Share::ALL[pick(2, Share::ALL.len())]),
        SupremeCommand::SendAircraft(sent),
    ];
    if let Some(old) = desk.objectives().first().filter(|_| turn.is_multiple_of(4)) {
        commands.push(SupremeCommand::CallOff(old.id));
    }
    if turn.is_multiple_of(8) {
        commands.push(SupremeCommand::Remove(all[pick(0, all.len())].clone()));
    }
    commands
}
