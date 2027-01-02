//! What lies on the desk of the player as the General of the Army, and what they do about it.

use godot::prelude::*;
use simulation::{
    ArmyCommand, ArmyDesk, ArmyOrder, CorpsReport, CorpsTold, Goal, Land, Place, Post, Roll, Side,
};

use crate::corps::{at, describe_what_was_judged, word_name};
use crate::divisions::{describe, describe_goal, describe_line};
use crate::{WarSession, count, whole};

fn describe_order(order: ArmyOrder, divisions: &[Land]) -> VarDictionary {
    let goal = match order {
        ArmyOrder::Hold(line) => Goal::Hold(line),
        ArmyOrder::Attack(place) => Goal::Attack(place),
    };
    describe_goal(goal, divisions)
}

/// The name of a corps, and none for the army's reserve.
fn corps_or_reserve(name: &GString) -> Option<String> {
    (!name.is_empty()).then(|| name.to_string())
}

pub(crate) fn course(land: &Land) -> PackedVector2Array {
    let course = land.setting().course().iter();
    course
        .map(|at| Vector2::new(at.east as f32, at.north as f32))
        .collect()
}

/// Every division under the player, by its number.
fn commanded<'a>(desk: &ArmyDesk, rolls: &'a [Roll]) -> Vec<(usize, &'a Roll)> {
    let all = rolls.iter().enumerate();
    all.filter(|(_, roll)| desk.commands(roll)).collect()
}

#[godot_api(secondary)]
impl WarSession {
    #[func]
    fn is_army_general(&self) -> bool {
        self.session.post() == Post::ArmyGeneral
    }

    /// Everything that the player knows as the General of the Army: the name of the army, who they are, who
    /// commands them, their Standing, the Order from above and how the last one turned out, where the main effort
    /// is, the Strategic Points, every corps with its Reports, and every division with the corps that it is
    /// under. Empty for anyone else.
    #[func]
    fn army(&self) -> VarDictionary {
        let front = self.session.front();
        let Some((others, name)) = front
            .other_sectors()
            .and_then(|others| Some((others, others.army_desk().army()?)))
        else {
            return VarDictionary::new();
        };
        let (desk, rolls, lands) = (others.army_desk(), front.rolls(), others.lands());
        let all = commanded(desk, rolls);
        let Some(general) = all.first().and_then(|(_, roll)| roll.army()) else {
            return VarDictionary::new();
        };
        let its: Vec<Land> = all.iter().map(|(number, _)| lands[*number]).collect();
        let corps = desk.corps(rolls.iter());
        let described = corps
            .iter()
            .map(|corps| self.describe_corps(desk, rolls, lands, corps));
        let everyone: Vec<&Roll> = rolls.iter().collect();
        let divisions = all.iter().map(|(number, roll)| {
            describe_division(desk, &everyone, &lands[*number], *number, roll)
        });
        let points = all.iter().flat_map(|(number, _)| {
            let points = lands[*number].setting().points.iter();
            points.map(|point| {
                vdict! {
                    "name" => point.name.as_str(),
                    "at" => at(point.place),
                    "is_finnish" => point.belongs_to == Side::Finns,
                    "is_major" => point.is_major,
                }
            })
        });
        vdict! {
            "name" => name,
            "general" => &describe(general),
            "supreme_commander" => &describe(Roll::supreme_commander()),
            "standing" => desk.standing(),
            "order" => &self.describe_from_above(desk.from_above(), &its),
            "judged" => &describe_what_was_judged(desk.judged(), &its),
            "main_effort" => desk.main_effort().unwrap_or_default(),
            "corps" => &described.collect::<Array<VarDictionary>>(),
            "divisions" => &divisions.collect::<Array<VarDictionary>>(),
            "points" => &points.collect::<Array<VarDictionary>>(),
        }
    }

    /// The corps holds this one of its `lines`.
    #[func]
    fn army_holds(&mut self, corps: GString, line: i32) {
        let corps = corps.to_string();
        let front = self.session.front();
        let others = front.other_sectors().expect("there are other divisions");
        let front = front.rolls().iter().zip(others.lands());
        let line = others.army_desk().lines(&corps, front)[whole(line)];
        self.tells_the_army(ArmyCommand::Order(corps, ArmyOrder::Hold(line)));
    }

    /// The corps takes one of the `points`.
    #[func]
    fn army_attacks(&mut self, corps: GString, place: Vector2i) {
        let place = Place {
            east: place.x,
            north: place.y,
        };
        let order = ArmyOrder::Attack(place);
        self.tells_the_army(ArmyCommand::Order(corps.to_string(), order));
    }

    /// Puts a division under this corps, or keeps it as the army's reserve if there is no name.
    #[func]
    fn army_gives(&mut self, division: i32, corps: GString) {
        let to = corps_or_reserve(&corps);
        self.tells_the_army(ArmyCommand::Give(whole(division), to));
    }

    /// The main effort is with this corps from now on, or nowhere if there is no name.
    #[func]
    fn army_puts_the_main_effort(&mut self, corps: GString) {
        self.tells_the_army(ArmyCommand::MainEffort(corps_or_reserve(&corps)));
    }

    /// Takes the corps away from its general.
    #[func]
    fn army_removes(&mut self, corps: GString) {
        self.tells_the_army(ArmyCommand::Remove(corps.to_string()));
    }
}

/// A division in the army: the corps that it is under, the one that it goes to if it does, and where else it
/// could go. Only what is straight under the army is known without a Report.
fn describe_division(
    desk: &ArmyDesk,
    rolls: &[&Roll],
    land: &Land,
    number: usize,
    roll: &Roll,
) -> VarDictionary {
    let corps = roll.corps().map(|it| it.leads.as_str());
    let all = desk.corps(rolls.iter().copied());
    let everywhere = all.into_iter().map(Some).chain([None]);
    let open = everywhere.filter(|to| desk.can_give(number, *to, rolls));
    let mut told = vdict! {
        "number" => count(number),
        "name" => roll.name.as_str(),
        "general" => &describe(&roll.general),
        "corps" => corps.unwrap_or_default(),
        "can_go_to" => &open.map(|to| GString::from(to.unwrap_or_default())).collect::<PackedStringArray>(),
    };
    if let Some(it) = desk.transfers().iter().find(|it| it.division == number) {
        told.set("goes_to", it.to.as_deref().unwrap_or_default());
    }
    if corps.is_none() {
        told.set("line", land.line_name());
        told.set("course", &course(land));
    }
    told
}

impl WarSession {
    fn tells_the_army(&mut self, command: ArmyCommand) {
        self.session.command_army(command);
    }

    pub(crate) fn describe_corps(
        &self,
        desk: &ArmyDesk,
        rolls: &[Roll],
        lands: &[Land],
        name: &str,
    ) -> VarDictionary {
        let its: Vec<(&Roll, &Land)> = commanded(desk, rolls)
            .into_iter()
            .map(|(number, roll)| (roll, &lands[number]))
            .filter(|(roll, _)| roll.corps().is_some_and(|it| it.leads == name))
            .collect();
        let general = its[0].0.corps().expect("it is under this corps");
        let divisions: Vec<Land> = its.iter().map(|(_, land)| **land).collect();
        let lines = desk.lines(name, its.iter().copied());
        let lines = lines.into_iter().map(|line| {
            let courses = its.iter().map(|(_, land)| course(&land.or_ahead(line)));
            // Each division holds its own part of it, which has a name of its own.
            let names = its.iter().map(|(_, land)| land.or_ahead(line).line_name());
            let mut told = describe_line(&Land::name_of_line(line, &divisions), line);
            told.set("courses", &courses.collect::<Array<PackedVector2Array>>());
            told.set(
                "names",
                &names.map(GString::from).collect::<PackedStringArray>(),
            );
            told
        });
        let it = desk.general(name);
        let told = it.and_then(|it| it.told).map(|it: CorpsTold| {
            let mut told = describe_order(it.order, &divisions);
            told.set("written_at", self.time_at(it.written_at));
            told
        });
        let reports = desk.reports(name);
        let reports = reports.map(|it| self.describe_corps_report(it, &divisions));
        vdict! {
            "name" => name,
            "general" => &describe(general),
            "standing" => it.map_or(0, |it| it.regard.standing),
            "has_offended" => it.is_some_and(|it| it.has_offended),
            "told" => &told.unwrap_or_default(),
            "lines" => &lines.collect::<Array<VarDictionary>>(),
            "reports" => &reports.collect::<Array<VarDictionary>>(),
        }
    }

    fn describe_corps_report(&self, it: &CorpsReport, divisions: &[Land]) -> VarDictionary {
        let mut told = vdict! {
            "word" => word_name(it.word),
            "line" => Land::name_of_line(it.line, divisions),
            "at" => &it.at.map(at).into_iter().collect::<Array<Vector2i>>(),
            "men" => count(it.men),
            "losses" => count(it.losses_today),
            "enemies" => count(it.enemies),
            "surrounded" => count(it.surrounded),
            "lost" => &it.lost.iter().copied().map(at).collect::<Array<Vector2i>>(),
            "taken" => &it.taken.iter().copied().map(at).collect::<Array<Vector2i>>(),
            "written_at" => self.time_at(it.written_at),
            "arrived_at" => self.time_at(it.arrives_at),
        };
        if let Some(objective) = it.objective {
            told.set("objective", objective.cast_signed());
        }
        told
    }
}
