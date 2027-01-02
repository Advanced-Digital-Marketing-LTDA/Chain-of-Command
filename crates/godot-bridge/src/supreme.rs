//! What lies on the desk of the player as the Supreme Commander, and what they do about it.

use std::collections::BTreeSet;

use godot::prelude::*;
use simulation::{
    Aim, Aircraft, Charged, Frontier, Goal, Land, Line, Objective, Post, Roll, Sent, Share, Side,
    SupremeCommand, SupremeDesk, WholeFront,
};

use crate::air::aircraft_name;
use crate::army::course;
use crate::corps::{at, word_name};
use crate::divisions::{describe, describe_goal, describe_line};
use crate::map::place;
use crate::{WarSession, by_name, count, whole};

const DAY: u64 = simulation::DAY;

fn part_name(part: Frontier) -> &'static str {
    match part {
        Frontier::Isthmus => "isthmus",
        Frontier::LadogaKarelia => "ladoga_karelia",
        Frontier::North => "north",
    }
}

fn share_name(share: Share) -> &'static str {
    match share {
        Share::Nothing => "nothing",
        Share::Less => "less",
        Share::Usual => "usual",
        Share::More => "more",
    }
}

fn names(corps: &PackedStringArray) -> BTreeSet<String> {
    corps.as_slice().iter().map(GString::to_string).collect()
}

fn day(number: i32) -> u32 {
    u32::try_from(number).expect("the War has no day before its first")
}

/// What an objective is, as GDScript gives it: the `line` to hold by its place among the `lines`, or the place to
/// attack (`to`), with the days `from` and `until` if it has any.
fn aim_from(told: &VarDictionary, lines: &[Line]) -> Aim {
    if let Some(line) = told.get("line") {
        return Aim::Hold(lines[whole(line.to())]);
    }
    let place = place(told.at("to").to());
    match told.get("from") {
        None => Aim::Attack(place),
        Some(from) => Aim::Capture {
            place,
            from: day(from.to()),
            until: day(told.at("until").to()),
        },
    }
}

/// Every line that someone on the front can hold.
fn every_line(lands: &[Land]) -> Vec<Line> {
    let all = lands.iter().flat_map(|land| land.lines());
    let all: BTreeSet<Line> = all.map(Land::line).collect();
    all.into_iter().collect()
}

#[godot_api(secondary)]
impl WarSession {
    #[func]
    fn is_supreme_commander(&self) -> bool {
        self.session.post() == Post::SupremeCommander
    }

    /// Everything that the player knows as the Supreme Commander: who they are, which day of the War it is from 0,
    /// every part of the border with its shares of the new `men` and the `supply`, every corps with its part, its
    /// aircraft and its Reports, the armies with their generals, the divisions straight under an army, every line,
    /// the Strategic Points with the corps that can go there, the objectives with what each corps has answered,
    /// and the aircraft that are on their way to another corps. Empty for anyone else.
    #[func]
    fn supreme(&self) -> VarDictionary {
        let front = self.session.front();
        let Some(others) = front
            .other_sectors()
            .filter(|_| self.is_supreme_commander())
        else {
            return VarDictionary::new();
        };
        let (desk, rolls, lands) = (others.supreme_desk(), front.rolls(), others.lands());
        let parts = Frontier::ALL.into_iter().map(|part| {
            vdict! {
                "name" => part_name(part),
                "men" => share_name(desk.men().of(part)),
                "supply" => share_name(desk.supply().of(part)),
            }
        });
        let corps = desk.staff().corps(rolls.iter());
        let corps = corps.iter().map(|name| {
            let mut told = self.describe_corps(desk.staff(), rolls, lands, name);
            let its = rolls.iter().zip(lands);
            let mut its = its.filter(|(roll, _)| roll.corps().is_some_and(|it| it.leads == *name));
            let (roll, land) = its.next().expect("a corps has a division");
            told.set("part", part_name(Frontier::of(*land)));
            let army = roll.army_general().map_or("", |it| it.leads.as_str());
            told.set("army", army);
            told.set("aircraft", &self.describe_fleets(name));
            told
        });
        let mut armies: Vec<&simulation::Commander> = Vec::new();
        for army in rolls.iter().filter_map(Roll::army_general) {
            if !armies.iter().any(|it| it.leads == army.leads) {
                armies.push(army);
            }
        }
        let armies = armies.into_iter().map(describe);
        let divisions = rolls.iter().zip(lands).enumerate();
        let divisions = divisions.filter(|(_, (roll, _))| roll.corps().is_none());
        let divisions = divisions.map(|(number, (roll, land))| {
            vdict! {
                "number" => count(number),
                "name" => roll.name.as_str(),
                "corps" => "",
                "line" => land.line_name(),
                "course" => &course(land),
            }
        });
        let lines = every_line(lands).into_iter();
        let lines = lines.map(|line| describe_line(&Land::name_of_line(line, lands), line));
        let points = lands.iter().flat_map(|land| {
            land.setting().points.iter().map(|point| {
                let can_go = SupremeDesk::can_go_to(point.place, rolls.iter().zip(lands));
                let can_go = can_go.into_iter().map(GString::from);
                vdict! {
                    "name" => point.name.as_str(),
                    "at" => at(point.place),
                    "is_finnish" => point.belongs_to == Side::Finns,
                    "is_major" => point.is_major,
                    "corps" => &can_go.collect::<PackedStringArray>(),
                }
            })
        });
        let objectives = desk.objectives().iter();
        let objectives = objectives.map(|it| self.describe_objective(it, others, rolls));
        let on_the_way = others.aircraft_on_the_way().into_iter().map(|it| {
            vdict! {
                "to" => it.to.as_str(),
                "aircraft" => aircraft_name(it.aircraft),
                "many" => count(it.many()),
                "arrives_at" => self.time_at(it.arrives_at),
            }
        });
        vdict! {
            "general" => &describe(Roll::supreme_commander()),
            "today" => count(usize::try_from(self.steps() / DAY).expect("the War is short")),
            "began_at" => self.time_at(0),
            "main_effort" => "",
            "parts" => &parts.collect::<Array<VarDictionary>>(),
            "corps" => &corps.collect::<Array<VarDictionary>>(),
            "armies" => &armies.collect::<Array<VarDictionary>>(),
            "divisions" => &divisions.collect::<Array<VarDictionary>>(),
            "lines" => &lines.collect::<Array<VarDictionary>>(),
            "points" => &points.collect::<Array<VarDictionary>>(),
            "objectives" => &objectives.collect::<Array<VarDictionary>>(),
            "on_the_way" => &on_the_way.collect::<Array<VarDictionary>>(),
        }
    }

    /// These corps go after this from now on: the `line` to hold by its place among the `lines`, or the Strategic
    /// Point to take (`to`), with the days `from` and `until` if it has any.
    #[func]
    fn supreme_marks(&mut self, aim: VarDictionary, corps: PackedStringArray) {
        let aim = aim_from(&aim, &self.lines_of_everyone());
        self.tells_everyone(SupremeCommand::Mark(aim, names(&corps)));
    }

    /// The objective with this `id` is this one from now on, for these corps.
    #[func]
    fn supreme_changes(&mut self, id: i32, aim: VarDictionary, corps: PackedStringArray) {
        let aim = aim_from(&aim, &self.lines_of_everyone());
        self.tells_everyone(SupremeCommand::Change(
            id.cast_unsigned(),
            aim,
            names(&corps),
        ));
    }

    #[func]
    fn supreme_calls_off(&mut self, id: i32) {
        self.tells_everyone(SupremeCommand::CallOff(id.cast_unsigned()));
    }

    /// This part of the border gets this share of the new men from now on: nothing, less, usual or more.
    #[func]
    fn supreme_shares_men(&mut self, part: GString, share: GString) {
        let part = by_name(&part, &Frontier::ALL, part_name);
        let share = by_name(&share, &Share::ALL, share_name);
        self.tells_everyone(SupremeCommand::ShareMen(part, share));
    }

    /// The same for everything that the trains bring.
    #[func]
    fn supreme_shares_supply(&mut self, part: GString, share: GString) {
        let part = by_name(&part, &Frontier::ALL, part_name);
        let share = by_name(&share, &Share::ALL, share_name);
        self.tells_everyone(SupremeCommand::ShareSupply(part, share));
    }

    /// So many aircraft of this kind go from one corps to another.
    #[func]
    fn supreme_sends_aircraft(&mut self, from: GString, to: GString, aircraft: GString, many: i32) {
        self.tells_everyone(SupremeCommand::SendAircraft(Sent {
            from: from.to_string(),
            to: to.to_string(),
            aircraft: by_name(&aircraft, &Aircraft::ALL, aircraft_name),
            many: whole(many),
        }));
    }

    /// Takes the corps or the army with this name away from its general.
    #[func]
    fn supreme_removes(&mut self, leads: GString) {
        self.tells_everyone(SupremeCommand::Remove(leads.to_string()));
    }
}

impl WarSession {
    fn tells_everyone(&mut self, command: SupremeCommand) {
        self.session.command_as_supreme(command);
    }

    fn lines_of_everyone(&self) -> Vec<Line> {
        let others = self.session.front().other_sectors();
        every_line(others.expect("there are other divisions").lands())
    }

    fn describe_objective(
        &self,
        it: &Objective,
        others: &WholeFront,
        rolls: &[Roll],
    ) -> VarDictionary {
        let goal = match it.aim {
            Aim::Hold(line) => Goal::Hold(line),
            Aim::Attack(place) | Aim::Capture { place, .. } => Goal::Attack(place),
        };
        let charged = |roll: &Roll| {
            let corps = roll.corps();
            corps.is_some_and(|corps| it.corps().any(|(name, _)| name == corps.leads))
        };
        let its = rolls.iter().zip(others.lands());
        let its: Vec<Land> = its
            .filter(|(roll, _)| charged(roll))
            .map(|(_, land)| *land)
            .collect();
        let mut told = describe_goal(goal, &its);
        let corps = it
            .corps()
            .map(|(name, charged)| self.describe_charged(it, others.supreme_desk(), name, charged));
        told.extend_dictionary(
            &vdict! {
                "id" => it.id.cast_signed(),
                "is_called_off" => it.is_called_off,
                "written_at" => self.time_at(it.written_at),
                "corps" => &corps.collect::<Array<VarDictionary>>(),
            },
            true,
        );
        if let Some(place) = it.aim.place() {
            let points = others
                .lands()
                .iter()
                .flat_map(|land| &land.setting().points);
            let point = points.into_iter().find(|it| it.place == place);
            told.set("place", point.map_or("", |it| it.name.as_str()));
        }
        match it.aim {
            Aim::Hold(line) => {
                let lines = every_line(others.lands());
                let number = lines.iter().position(|it| *it == line);
                told.set("line", number.map_or(-1, count));
            }
            Aim::Attack(_) => {}
            Aim::Capture { from, until, .. } => {
                told.set("from", from.cast_signed());
                told.set("until", until.cast_signed());
            }
        }
        told
    }

    /// The last that this corps has written about it, if anything, and whether it did it in time once the last day
    /// is over.
    fn describe_charged(
        &self,
        objective: &Objective,
        desk: &SupremeDesk,
        name: &str,
        charged: &Charged,
    ) -> VarDictionary {
        let mut told = vdict! { "name" => name };
        if let Some(answer) = desk.answer(objective, name) {
            told.set("word", word_name(answer.word));
            told.set("written_at", self.time_at(answer.written_at));
        }
        if let Some((was_obeyed, is_taken)) = charged.judged {
            told.set("was_obeyed", was_obeyed);
            told.set("is_taken", is_taken);
        }
        told
    }
}
