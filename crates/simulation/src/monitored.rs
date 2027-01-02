//! Finds everything that the War stores by itself, and checks that its changes are monitored. Whoever
//! adds something to the game has to say in docs/monitored.md how it is monitored, or these tests fail.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::day::HOUR;
use crate::trace::{Happening, Trace, Who};
use crate::{
    Answer, Command, Front, Place as PlaceOnTheMap, Priority, RadioHelp, SectorCommand, Spot, Task,
    UnitBattle,
};

/// Where a value is stored, such as "sector.units[].platoons[].men", and the numbers of the ones it
/// belongs to.
type Place = (String, Vec<usize>);

fn is_a_name(key: &str) -> bool {
    key.starts_with(char::is_lowercase)
}

fn collect(at: &mut Place, value: &Value, stored: &mut BTreeMap<Place, Value>) {
    match value {
        Value::Object(fields) if fields.keys().all(|key| is_a_name(key)) => {
            let length = at.0.len();
            for (name, value) in fields {
                if !at.0.is_empty() {
                    at.0.push('.');
                }
                at.0.push_str(name);
                collect(at, value, stored);
                at.0.truncate(length);
            }
        }
        Value::Array(all) if all.iter().any(|it| it.is_object() || it.is_array()) => {
            let length = at.0.len();
            at.0.push_str("[]");
            for (number, value) in all.iter().enumerate() {
                at.1.push(number);
                collect(at, value, stored);
                at.1.pop();
            }
            at.0.truncate(length);
        }
        _ => {
            stored.insert(at.clone(), value.clone());
        }
    }
}

/// Everything that is stored now, except for the trace itself.
fn stored(front: &mut Front) -> BTreeMap<Place, Value> {
    let trace = std::mem::take(&mut front.sector.trace);
    let value = serde_json::to_value(&*front).expect("everything can be saved");
    front.sector.trace = trace;
    let mut stored = BTreeMap::new();
    collect(&mut Place::default(), &value, &mut stored);
    stored.retain(|(name, _), _| !name.contains("trace."));
    stored
}

/// The same kinds of things are stored in several places.
const THE_SAME: [(&str, &str); 7] = [
    ("neighbours[].battle.", "war.battle."),
    ("bands[].battle.", "war.battle."),
    ("strongpoints[][].", "war.battle.works."),
    ("characters[].relations.", "war.relations."),
    ("war.squad_post.relations.", "war.relations."),
    ("sector.relations.", "war.relations."),
    ("war.in_charge.", "sector.units[].in_charge."),
];

fn known_as(name: &str) -> String {
    for (from, to) in THE_SAME {
        if let Some(rest) = name.strip_prefix(from) {
            return format!("{to}{rest}");
        }
    }
    name.into()
}

/// What a value belongs to. Another one of these has values of its own, so they can't be compared.
fn belongs_to((name, all): &Place, stored: &BTreeMap<Place, Value>) -> Vec<Option<Value>> {
    let on_the_ground = ["site.", "war.battle.works.site.", "war.battle.tasks[]"];
    let (whose, numbers): (&[&str], _) = if name.starts_with("neighbours[]") {
        // Fights close to the player come and go, and another one takes the number of one that is over.
        if name.contains(".site.") {
            // The platoon's next fight can be on other ground.
            let ground = &[
                "neighbours[].platoon",
                "neighbours[].site.middle.east",
                "neighbours[].site.middle.north",
                "neighbours[].site.facing",
            ];
            (ground, vec![all[0]])
        } else {
            (&["neighbours[].platoon"], vec![all[0]])
        }
    } else if name.starts_with("bands[]") {
        (&["bands[].who"], vec![all[0]])
    } else if on_the_ground.iter().any(|it| name.starts_with(it)) {
        // Away from the strongpoints, the ground goes along with the player, and places are measured from it.
        let ground = &["site.middle.east", "site.middle.north", "site.facing"];
        (ground, Vec::new())
    } else {
        (&[], Vec::new())
    };
    let whose = whose.iter();
    let mut whose: Vec<_> = whose
        .map(|it| stored.get(&(it.to_string(), numbers.clone())).cloned())
        .collect();
    // Whoever leaves a fight makes room, and the men after him move up.
    let men = "battle.fighters[]";
    if let Some(at) = name.find(men) {
        let his = &name[..at + men.len()];
        let number = all[..his.matches("[]").count()].to_vec();
        whose.push(stored.get(&(format!("{his}.person"), number)).cloned());
    }
    whose
}

/// Whether an event of theirs can tell of a change there, while the player is with this platoon.
fn is_told_by(who: Who, (name, numbers): &Place, (unit, platoon): (usize, usize)) -> bool {
    let is_ours = matches!(who, Who::Squad(its, index, _) | Who::Platoon(its, index)
        if (its, index) == (unit, platoon));
    if name.starts_with("sector.units[].platoons[]") {
        who == Who::Platoon(numbers[0], numbers[1]) || who == Who::Company(numbers[0])
    } else if name.starts_with("sector.superiors[]") {
        who == Who::Superior(numbers[0])
    } else if name.starts_with("sector.units[].regard") {
        who == Who::Company(numbers[0])
    } else if name == "sector.units[].men_here"
        && matches!(who, Who::Platoon(its, _) if its == numbers[0])
    {
        // The reserve that joins a platoon is there for its company too.
        true
    } else if name == "sector.units[].prisoners" && matches!(who, Who::Platoon(..)) {
        // Its platoons are who surrenders.
        matches!(who, Who::Platoon(its, _) if its == numbers[0])
    } else if name.starts_with("sector.units[]") {
        who == Who::Company(numbers[0]) || who == Who::General
    } else if name.starts_with("sector.army.groups[]") {
        who == Who::Soviets(numbers[0])
    } else if name.starts_with("war.battle.fighters[]") {
        is_ours || matches!(who, Who::Soviets(_))
    } else if name.starts_with("war.") {
        is_ours || matches!(who, Who::General | Who::SovietCommander)
    } else {
        true
    }
}

/// Whether these are the tasks in a fight nearby whose platoon has just ended its last one. The next fight
/// gives its squads tasks of its own.
fn is_in_a_new_fight(
    (name, numbers): &Place,
    now: &BTreeMap<Place, Value>,
    news: &BTreeSet<(Who, String)>,
) -> bool {
    let whose = name
        .starts_with("neighbours[].battle.tasks")
        .then(|| &now[&("neighbours[].platoon".to_string(), vec![numbers[0]])]);
    news.iter().any(|(who, what)| match who {
        Who::Platoon(unit, index) => {
            what == "FightEnds" && whose == Some(&serde_json::json!([unit, index]))
        }
        _ => false,
    })
}

/// The events that can still go on. A known one that differs has gone on since then.
type Latest = BTreeMap<usize, Happening>;

fn latest(trace: &Trace, now: u64) -> Latest {
    let latest = trace.all().filter(|(_, event)| event.until >= now);
    latest
        .map(|(id, event)| (id.number(), event.clone()))
        .collect()
}

/// The names of everything that has happened since then, and to whom.
fn news(trace: &Trace, known: usize, latest: &Latest, since: u64) -> BTreeSet<(Who, String)> {
    let new = trace.all().filter(|(id, event)| {
        let has_changed = latest.get(&id.number()).is_none_or(|it| it != *event);
        id.number() >= known || event.until >= since && has_changed
    });
    new.map(|(_, event)| {
        let what = format!("{:?}", event.what);
        let name = what.split(|it: char| !it.is_alphanumeric()).next();
        (event.who, name.unwrap().to_string())
    })
    .collect()
}

const LIST: &str = include_str!("../../../docs/monitored.md");

/// How the changes of a value are monitored.
#[derive(Debug, PartialEq)]
enum Monitored {
    /// One of these events comes with every change.
    By(Vec<&'static str>),
    /// It never changes.
    Fixed,
    /// The list says why its changes aren't noted.
    Otherwise,
}

/// Every value on the list. Its three parts come in this order.
fn listed() -> BTreeMap<&'static str, Monitored> {
    let mut listed = BTreeMap::new();
    let mut part = "";
    for line in LIST.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            part = title;
        }
        let Some(line) = line.strip_prefix("- `") else {
            continue;
        };
        let (name, events) = line.split_once('`').expect("a name ends with `");
        let how = match part {
            "Noted" => {
                let events = events.trim_start_matches(": ").split(", ");
                Monitored::By(events.collect())
            }
            "Never changes" => Monitored::Fixed,
            "Not noted" => Monitored::Otherwise,
            _ => panic!("{name} stands in no part of the list"),
        };
        assert_eq!(listed.insert(name, how), None, "{name} is listed twice");
    }
    listed
}

/// How the changes of a value with this name are monitored. If it isn't on the list, something there may
/// stand for all that it holds, because nothing of what it holds is on the list and it isn't noted.
fn found<'a>(listed: &'a BTreeMap<&str, Monitored>, name: &str) -> Option<&'a Monitored> {
    let inside = |of: &str, name: &str| {
        let rest = name.strip_prefix(of);
        rest.is_some_and(|rest| rest.starts_with(['.', '[']))
    };
    let stands_for_it = || {
        let mut holders = listed.iter().filter(|(holder, _)| inside(holder, name));
        holders.find_map(|(holder, how)| {
            let is_told_apart = listed.keys().any(|other| inside(holder, other));
            (*how == Monitored::Otherwise && !is_told_apart).then_some(how)
        })
    };
    listed.get(name).or_else(stands_for_it)
}

/// What the list doesn't account for.
#[derive(Debug, Default, PartialEq)]
struct Missing {
    /// Stored, but not on the list.
    unknown: BTreeSet<String>,
    /// Changed without any of its events, or at all if it never should.
    silent: BTreeSet<String>,
}

/// Compares what is stored now with what was stored when the trace had only so many events.
struct Monitor {
    listed: BTreeMap<&'static str, Monitored>,
    before: BTreeMap<Place, Value>,
    known: usize,
    latest: Latest,
    since: u64,
    /// What changed without an event at the last look, and may still get one.
    late: BTreeSet<Place>,
    missing: Missing,
}

impl Monitor {
    fn of(front: &mut Front) -> Self {
        let mut monitor = Self {
            listed: listed(),
            before: BTreeMap::new(),
            known: 0,
            latest: Latest::new(),
            since: 0,
            late: BTreeSet::new(),
            missing: Missing::default(),
        };
        monitor.looks(front);
        monitor
    }

    fn looks(&mut self, front: &mut Front) {
        let now = stored(front);
        let news = news(&front.sector.trace, self.known, &self.latest, self.since);
        let late = std::mem::take(&mut self.late);
        for (place, value) in &now {
            let name = known_as(&place.0);
            let Some(monitored) = found(&self.listed, &name) else {
                self.missing.unknown.insert(name);
                continue;
            };
            let is_the_same = belongs_to(place, &self.before) == belongs_to(place, &now);
            let before = self.before.get(place).filter(|_| is_the_same);
            let has_changed = before.is_some_and(|before| before != value);
            let is_late = late.contains(place);
            if !has_changed && !is_late {
                continue;
            }
            let is_told = match monitored {
                Monitored::By(events) => news.iter().any(|(who, what)| {
                    is_told_by(*who, place, front.platoon()) && events.contains(&what.as_str())
                }),
                Monitored::Fixed => false,
                Monitored::Otherwise => true,
            };
            if is_told || is_in_a_new_fight(place, &now, &news) {
                continue;
            }
            // The sector hears of what happens there up to five seconds later.
            let is_heard_later = ["neighbours[]", "bands[]", "war.battle.fighters[]"]
                .iter()
                .any(|it| place.0.starts_with(it));
            if is_heard_later && !is_late {
                self.late.insert(place.clone());
            } else {
                self.missing.silent.insert(name);
            }
        }
        (self.before, self.known) = (now, front.sector.trace.len());
        self.since = front.sector.steps();
        self.latest = latest(&front.sector.trace, self.since);
    }

    #[track_caller]
    fn finds_everything(self) {
        let Missing { unknown, silent } = self.missing;
        assert!(
            unknown.is_empty(),
            "Say in docs/monitored.md how these are monitored: {unknown:#?}"
        );
        assert!(
            silent.is_empty(),
            "These changed and the trace doesn't say why: {silent:#?}"
        );
    }
}

/// Plays on from this hour with these commands, and looks at everything after every five seconds.
fn plays(mut front: Front, commands: impl Fn(&mut Front, u64), hour: u64, pieces: u64) -> Monitor {
    while front.sector.steps() < hour * HOUR {
        goes_on(&mut front);
    }
    let mut monitor = Monitor::of(&mut front);
    for piece in 0..pieces {
        commands(&mut front, piece);
        for _ in 0..UnitBattle::PIECE {
            goes_on(&mut front);
        }
        monitor.looks(&mut front);
    }
    monitor
}

fn goes_on(front: &mut Front) {
    front.step();
    // For a player, the day is also over once the own platoon has lost its line.
    let is_over_for_the_player = front.is_led() && front.war().ending().is_some();
    if front.sector.ending().is_some() || is_over_for_the_player {
        front.next_day();
    }
}

/// Everything that a Branch General can do, for one company after the other.
fn as_general(front: &mut Front, piece: u64) {
    if !piece.is_multiple_of(10) {
        return;
    }
    let unit = (piece / 10 % 9) as usize;
    let place = PlaceOnTheMap {
        east: 3_100,
        north: 2_300,
    };
    for command in [
        SectorCommand::Order {
            unit,
            task: Task::Attack(place),
        },
        SectorCommand::Shell(place),
        SectorCommand::SendEngineers(unit),
        SectorCommand::SendRadio(unit, RadioHelp::Both),
        SectorCommand::Prioritise(unit, Priority::High),
    ] {
        front.command_sector(command);
    }
}

fn as_leader(front: &mut Front, piece: u64) {
    let squad = (piece % 3) as usize;
    let here = front.war().battle().leader().spot;
    front.command(match piece % 5 {
        0 => Command::SendSquad(squad, Spot::new(here.x + 10.0, here.z)),
        1 => Command::KeepDown(squad, piece.is_multiple_of(2)),
        2 => Command::CallSquad(squad),
        3 => Command::Answer(Answer::Obey),
        _ => Command::HoldFire(squad, false),
    });
}

#[test]
fn everything_a_general_can_change_is_monitored() {
    plays(Front::of_a_general(3), as_general, 9, 200).finds_everything();
}

#[test]
fn everything_a_platoon_leader_can_change_is_monitored() {
    plays(Front::new(1), as_leader, 9, 200).finds_everything();
}

#[test]
fn everything_a_squad_leader_can_change_is_monitored() {
    plays(Front::of_a_squad_leader(2), as_leader, 9, 200).finds_everything();
}

/// Everything that a soldier in the ranks can do.
fn as_soldier(front: &mut Front, piece: u64) {
    let step = if piece % 40 < 20 { -1.0 } else { 1.0 };
    front.command(match piece % 3 {
        0 => Command::Walk(Spot::new(0.0, step)),
        1 => Command::Crouch(piece.is_multiple_of(2)),
        _ => Command::Bandage,
    });
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { max_shrink_iters: 0, ..proptest::prelude::ProptestConfig::with_cases(2) })]

    #[test]
    fn everything_a_soldier_can_change_is_monitored(seed in 0..1_000_u64, hour in 7..15_u64) {
        let front = Front::at_a_post(seed, crate::Post::Soldier);
        plays(front, as_soldier, hour, 200).finds_everything();
    }
}

#[test]
fn everything_that_changes_at_midnight_is_monitored() {
    plays(Front::of_a_general(1), as_general, 23, 800).finds_everything();
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig { max_shrink_iters: 0, ..proptest::prelude::ProptestConfig::with_cases(2) })]

    #[test]
    fn everything_that_lent_tanks_change_is_monitored(
        seed in 0..1_000_u64,
        hour in 7..13_u64,
        tanks in 1..40_usize,
        place in (2_500..3_500_i32, 2_000..3_400_i32),
        goes_back in proptest::prelude::any::<bool>(),
        given_back in 100..800_u64,
    ) {
        let place = PlaceOnTheMap { east: place.0, north: place.1 };
        let task = if goes_back { Task::WithdrawTo(place) } else { Task::Attack(place) };
        let with_lent_tanks = |front: &mut Front, piece: u64| {
            if piece == 0 {
                let at = front.sector.land.ground.headquarters;
                front.sector.is_lent_tanks(tanks, at);
            } else if piece == 1 {
                front.command_sector(SectorCommand::OrderTanks { company: 0, task });
            } else if piece == given_back {
                front.sector.gives_tanks_back(0);
            }
        };
        plays(Front::of_a_general(seed), with_lent_tanks, hour, 800).finds_everything();
    }
}

#[test]
fn whatever_changes_without_an_event_is_found() {
    let men = "sector.army.groups[].men";
    assert_eq!(listed()["war.post"], Monitored::Fixed);
    let mut front = Front::of_a_general(1);
    let mut monitor = Monitor::of(&mut front);
    monitor.looks(&mut front);
    assert_eq!(monitor.missing, Missing::default());
    front.sector.army.groups[0].men -= 1;
    monitor.looks(&mut front);
    assert_eq!(monitor.missing.silent, BTreeSet::from([men.to_string()]));
    // The same with a reason is no surprise.
    monitor.missing = Missing::default();
    front.sector.army.groups[0].men -= 1;
    front.sector.group_fares(0, &[]);
    monitor.looks(&mut front);
    assert_eq!(monitor.missing, Missing::default());
    // Somebody adds something to the game and tells nobody.
    monitor.listed.remove(men);
    monitor.looks(&mut front);
    assert_eq!(monitor.missing.unknown, BTreeSet::from([men.to_string()]));
}

proptest::proptest! {
    #[test]
    fn works_change_in_silence_only_if_the_fight_is_elsewhere(
        (fight, was_built, is_built) in (0..4_usize, proptest::prelude::any::<bool>(), proptest::prelude::any::<bool>()),
        (here, there) in ([0..3_i32, 0..3, 0..3], [0..3_i32, 0..3, 0..3]),
    ) {
        let fights_at = |at: [i32; 3], is_built: bool| {
            let values = [
                ("platoon", serde_json::json!([0, 1])),
                ("site.middle.east", at[0].into()),
                ("site.middle.north", at[1].into()),
                ("site.facing", at[2].into()),
                ("site.is_built", is_built.into()),
                ("battle.works.site.is_built", is_built.into()),
            ];
            let values = values.map(|(name, value)| ((format!("neighbours[].{name}"), vec![fight]), value));
            BTreeMap::from(values)
        };
        let (before, now) = (fights_at(here, was_built), fights_at(there, is_built));
        for name in ["site.is_built", "battle.works.site.is_built"] {
            let works = (format!("neighbours[].{name}"), vec![fight]);
            let is_compared = belongs_to(&works, &before) == belongs_to(&works, &now);
            proptest::prop_assert_eq!(is_compared, here == there);
        }
    }

    #[test]
    fn only_whoever_it_happened_to_tells_of_prisoners_and_new_fights(
        (unit, index) in (0..5_usize, 0..6_usize),
        (other_unit, other_index) in (0..5_usize, 0..6_usize),
        (fight, squad) in (0..4_usize, 0..4_usize),
        ends in proptest::prelude::any::<bool>(),
        is_a_task in proptest::prelude::any::<bool>(),
    ) {
        let (whose, who) = ((unit, index), Who::Platoon(other_unit, other_index));
        let prisoners = ("sector.units[].prisoners".to_string(), vec![unit]);
        proptest::prop_assert_eq!(is_told_by(who, &prisoners, whose), other_unit == unit);
        proptest::prop_assert!(!is_told_by(Who::Soviets(unit), &prisoners, whose));

        let platoon = ("neighbours[].platoon".to_string(), vec![fight]);
        let now = BTreeMap::from([(platoon, serde_json::json!([unit, index]))]);
        let news = BTreeSet::from([(who, if ends { "FightEnds" } else { "Fares" }.to_string())]);
        let name = if is_a_task { "neighbours[].battle.tasks[]" } else { "neighbours[].battle.down" };
        let is_new = is_in_a_new_fight(&(name.to_string(), vec![fight, squad]), &now, &news);
        proptest::prop_assert_eq!(is_new, ends && is_a_task && (other_unit, other_index) == whose);
        let own = ("war.battle.tasks[]".to_string(), vec![squad]);
        proptest::prop_assert!(!is_in_a_new_fight(&own, &now, &news));
    }

    #[test]
    fn only_a_value_that_is_not_noted_and_stands_alone_stands_for_what_it_holds(
        (holder, field, other) in ("[a-z]{1,8}", "[a-z]{1,8}", "[a-z]{1,8}"),
        is_a_list in proptest::prelude::any::<bool>(),
        is_noted in proptest::prelude::any::<bool>(),
        is_told_apart in proptest::prelude::any::<bool>(),
    ) {
        proptest::prop_assume!(field != other);
        let part = |name: &str| format!("{holder}{}.{name}", if is_a_list { "[]" } else { "" });
        let (inside, sibling, neighbour) = (part(&field), part(&other), format!("{holder}{field}"));
        let how = if is_noted { Monitored::By(vec!["Fares"]) } else { Monitored::Otherwise };
        let mut listed = BTreeMap::from([(holder.as_str(), how)]);
        if is_told_apart {
            listed.insert(&sibling, Monitored::Otherwise);
        }
        proptest::prop_assert_eq!(found(&listed, &inside).is_some(), !is_noted && !is_told_apart);
        proptest::prop_assert!(found(&listed, &neighbour).is_none());
        listed.insert(&inside, Monitored::Fixed);
        proptest::prop_assert_eq!(found(&listed, &inside), Some(&Monitored::Fixed));
    }
}
