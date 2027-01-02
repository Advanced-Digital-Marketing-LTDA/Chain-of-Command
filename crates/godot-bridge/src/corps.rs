//! What lies on the desk of the player as a Corps General, and what they do about it.

use godot::prelude::*;
use simulation::{
    ArmyAnswer, Commander, CorpsCommand, CorpsOrder, Desk, DivisionReport, FromAbove, Goal, Judged,
    Land, Place, Post, Roll, Seat, Side, Told, Word,
};

use crate::causes;
use crate::divisions::{describe, describe_goal, describe_line};
use crate::{WarSession, count, whole};

pub fn at(place: Place) -> Vector2i {
    Vector2i::new(place.east, place.north)
}

pub fn word_name(word: Word) -> &'static str {
    match word {
        Word::Holds => "holds",
        Word::NeedsHelp => "needs_help",
        Word::BrokenThrough => "broken_through",
        Word::AsksForRelief => "asks_for_relief",
        Word::Obeys => "obeys",
        Word::PutsOff => "puts_off",
        Word::Refuses => "refuses",
        Word::NowhereToGo => "nowhere_to_go",
        Word::TakesOver => "takes_over",
        Word::HasLied => "has_lied",
        Word::HasThePlace => "has_the_place",
    }
}

/// What the player has told a division, in words, and the place on the map if it is one.
fn describe_order(order: CorpsOrder, division: Land, rolls: &[Roll]) -> VarDictionary {
    match order {
        CorpsOrder::Hold(line) => describe_goal(Goal::Hold(line), &[division]),
        CorpsOrder::Attack(_, place) => describe_goal(Goal::Attack(place), &[division]),
        CorpsOrder::Relieve(other) => {
            let goal = format!("take over the line of the {}", rolls[other].name);
            vdict! { "goal" => goal.as_str() }
        }
        CorpsOrder::WaitBehind(other) => {
            let goal = format!("leave the front and wait behind the {}", rolls[other].name);
            vdict! { "goal" => goal.as_str() }
        }
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// Every corps on the front: its `name`, its `general`, whether it is the player's, and whether the player
    /// can become its general now.
    fn every_corps(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let own = front.other_sectors().and_then(|it| it.desk().corps());
        let describe_it = |it: &Commander| {
            vdict! {
                "name" => it.leads.as_str(),
                "general" => &describe(it),
                "is_own" => own == Some(it.leads.as_str()),
                "can_be_taken" => front.where_to_take_corps(&it.leads).is_some(),
            }
        };
        front.every_corps().into_iter().map(describe_it).collect()
    }

    #[func]
    fn is_corps_general(&self) -> bool {
        self.session.post() == Post::CorpsGeneral
    }

    /// The player becomes the general of this corps in the same war, and pauses it.
    #[func]
    fn take_corps(&mut self, name: GString) {
        if let Some(division) = self.session.front().where_to_take_corps(&name.to_string()) {
            self.session.take_in(division, Seat::CorpsGeneral);
        }
    }

    /// Everything that the player knows as a Corps General: the name of the corps, every corps on the front with
    /// its `name`, its `general`, and whether the player leads it or can lead it now, who they are, their
    /// Standing, the Order of the General of the Army and how the last one turned out, what that general
    /// answered, the Strategic Points, and every division with its Reports. Empty for anyone else.
    #[func]
    fn corps(&self) -> VarDictionary {
        let front = self.session.front();
        let Some((others, name)) = front
            .other_sectors()
            .and_then(|others| Some((others, others.desk().corps()?)))
        else {
            return VarDictionary::new();
        };
        let (desk, rolls) = (others.desk(), front.rolls());
        let numbers = || (0..rolls.len()).filter(|it| desk.commands(&rolls[*it]));
        let Some(first) = numbers().next() else {
            return VarDictionary::new();
        };
        let above = &rolls[first].above;
        let lands: Vec<Land> = numbers().map(|it| others.lands()[it]).collect();
        let divisions = numbers().map(|it| self.describe_division(desk, rolls, others.lands(), it));
        let points = numbers().flat_map(|it| {
            let points = others.lands()[it].setting().points.iter();
            points.map(move |point| {
                vdict! {
                    "name" => point.name.as_str(),
                    "at" => at(point.place),
                    "is_finnish" => point.belongs_to == Side::Finns,
                    "is_major" => point.is_major,
                    "division" => count(it),
                }
            })
        });
        let (answer, lends) = match desk.answer() {
            None => ("", ""),
            Some(ArmyAnswer::Lends(division)) => ("lends", rolls[division].name.as_str()),
            Some(ArmyAnswer::NobodyIsFree) => ("nobody_is_free", ""),
            Some(ArmyAnswer::IsNotNeeded) => ("is_not_needed", ""),
            Some(ArmyAnswer::HasNoConfidence) => ("has_no_confidence", ""),
        };
        vdict! {
            "name" => name,
            "every_corps" => &self.every_corps(),
            "general" => &describe(&above[0]),
            "army" => &describe(above.last().expect("a corps is under an army")),
            "standing" => desk.standing(),
            "order" => &self.describe_from_above(desk.from_the_army(), &lands),
            "judged" => &describe_what_was_judged(desk.judged(), &lands),
            "waits_for_an_answer" => desk.waits_for_an_answer(),
            "answer" => answer,
            "lends" => lends,
            "divisions" => &divisions.collect::<Array<VarDictionary>>(),
            "points" => &points.collect::<Array<VarDictionary>>(),
        }
    }

    /// Holds this one of the division's `lines`.
    #[func]
    fn corps_holds(&mut self, division: i32, line: i32) {
        let lands = self.session.front().other_sectors().map(|it| it.lands());
        let land = lands.expect("there are other divisions")[whole(division)];
        let line = land.lines()[whole(line)].line();
        self.orders(division, CorpsOrder::Hold(line));
    }

    /// Takes one of the `points` of the corps.
    #[func]
    fn corps_attacks(&mut self, division: i32, of: i32, place: Vector2i) {
        let place = Place {
            east: place.x,
            north: place.y,
        };
        self.orders(division, CorpsOrder::Attack(whole(of), place));
    }

    /// Takes over the line of another division, which fills up behind the front.
    #[func]
    fn corps_relieves(&mut self, division: i32, other: i32) {
        self.orders(division, CorpsOrder::Relieve(whole(other)));
    }

    /// Leaves the front, and waits behind this division.
    #[func]
    fn corps_waits_behind(&mut self, division: i32, other: i32) {
        self.orders(division, CorpsOrder::WaitBehind(whole(other)));
    }

    /// Takes the division away from its general.
    #[func]
    fn corps_removes(&mut self, division: i32) {
        self.session
            .command_corps(CorpsCommand::Remove(whole(division)));
    }

    /// Asks the General of the Army for a division of the army's reserve.
    #[func]
    fn corps_asks_for_a_division(&mut self) {
        self.session.command_corps(CorpsCommand::AskForADivision);
    }
}

/// How the last Order from above turned out.
pub fn describe_what_was_judged(judged: Option<&Judged>, divisions: &[Land]) -> VarDictionary {
    let Some(it) = judged else {
        return VarDictionary::new();
    };
    let mut told = describe_goal(it.goal, divisions);
    told.set("was_obeyed", it.was_obeyed);
    told.set("went_well", it.went_well);
    told.set("standing", it.standing);
    told
}

impl WarSession {
    fn orders(&mut self, division: i32, order: CorpsOrder) {
        self.session
            .command_corps(CorpsCommand::Order(whole(division), order));
    }

    /// What those above the player want, and why.
    pub fn describe_from_above(
        &self,
        order: Option<&FromAbove>,
        divisions: &[Land],
    ) -> VarDictionary {
        let Some(it) = order else {
            return VarDictionary::new();
        };
        let mut told = describe_goal(it.goal, divisions);
        told.set("reason", causes::reason(it.reason));
        told.set("written_at", self.time_at(it.written_at));
        told.set("arrived_at", self.time_at(it.arrives_at));
        told
    }

    fn describe_division(
        &self,
        desk: &Desk,
        rolls: &[Roll],
        lands: &[Land],
        division: usize,
    ) -> VarDictionary {
        let (roll, land) = (&rolls[division], lands[division]);
        let lines = land.lines().into_iter().map(|line| {
            let course = line.setting().course().iter();
            let course = course.map(|at| Vector2::new(at.east as f32, at.north as f32));
            let mut told = describe_line(line.line_name(), line.line());
            told.set("course", &course.collect::<PackedVector2Array>());
            told
        });
        let now = self.steps();
        let reports = desk
            .reports(division, now)
            .map(|it| self.describe_report(it, land));
        let it = desk.subordinate(division);
        let told = it.and_then(|it| it.told).map(|it: Told| {
            let mut told = describe_order(it.order, land, rolls);
            told.set("written_at", self.time_at(it.written_at));
            told
        });
        vdict! {
            "number" => count(division),
            "name" => roll.name.as_str(),
            "front" => land.front(),
            "companies" => count(land.setting().companies()),
            "general" => &describe(&roll.general),
            "standing" => it.map_or(0, |it| it.regard.standing),
            "has_offended" => it.is_some_and(|it| it.has_offended),
            "told" => &told.unwrap_or_default(),
            "lines" => &lines.collect::<Array<VarDictionary>>(),
            "reports" => &reports.collect::<Array<VarDictionary>>(),
        }
    }

    fn describe_report(&self, it: &DivisionReport, division: Land) -> VarDictionary {
        vdict! {
            "word" => word_name(it.word),
            "line" => Land::name_of_line(it.line, &[division]),
            "at" => &it.at.map(at).into_iter().collect::<Array<Vector2i>>(),
            "men" => count(it.men),
            "losses" => count(it.losses_today),
            "enemies" => count(it.enemies),
            "surrounded" => count(it.surrounded),
            "lost" => &it.lost.iter().copied().map(at).collect::<Array<Vector2i>>(),
            "taken" => &it.taken.iter().copied().map(at).collect::<Array<Vector2i>>(),
            "written_at" => self.time_at(it.written_at),
            "arrived_at" => self.time_at(it.arrives_at),
        }
    }
}
