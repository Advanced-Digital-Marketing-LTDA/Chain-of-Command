//! What is broken, who repairs it, and the airfields with their anti-aircraft guns.

use godot::prelude::*;
use simulation::{
    Airfield, Broken, CorpsCommand, GunsAt, Harm, Place, Post, Progress, Repair, Roll, Side,
    WaitsFor,
};

use crate::map::vector;
use crate::supplies::cut_name;
use crate::{WarSession, count, whole};

fn what_name(what: Broken) -> &'static str {
    match what {
        Broken::Bunker(Harm::Damaged) => "damaged_bunker",
        Broken::Bunker(Harm::Destroyed) => "destroyed_bunker",
        Broken::Wire(_) => "wire",
        Broken::Railway(_) => "railway",
        Broken::Road(_) => "road",
        Broken::Runway(_) => "runway",
    }
}

fn progress_name(progress: Progress) -> &'static str {
    match progress {
        Progress::Goes => "goes",
        Progress::Works => "works",
        Progress::Waits(WaitsFor::ACrew) => "waits_for_a_crew",
        Progress::Waits(WaitsFor::Enemies) => "waits_for_enemies",
        Progress::Waits(WaitsFor::Darkness) => "waits_for_darkness",
        Progress::Waits(WaitsFor::AnOrder) => "waits_for_an_order",
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// Everything broken under the player that someone can repair: `what` it is, where, since when, how many `men`
    /// are on it, its `progress`, and when it is `done_at`, or 0 if nobody can say. `division` is the name of the
    /// division whose crews it is for, and empty for an airfield. A `wire` has the number of its `company`, a
    /// `runway` its `craters` and its `airfield`, and a `railway` or `road` what it is `cut_by`.
    #[func]
    fn repairs(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let sector = self.session.sector();
        let Some(others) = front.other_sectors() else {
            let own = sector.repairs();
            let described = own.iter().map(|it| self.describe_repair(it, ""));
            return described.collect();
        };
        let (rolls, own) = (front.rolls(), others.own());
        let mut all: Vec<(Repair, &str)> = Vec::new();
        let mut gets = |its: &[Repair], name| {
            for it in its {
                // The crews of several divisions can have to do with one cut. Whoever works on it has it.
                match all.iter_mut().find(|(had, _)| is_the_same(had, it)) {
                    Some(had) if had.0.men == 0 && it.men > 0 => *had = (*it, name),
                    Some(_) => {}
                    None => all.push((*it, name)),
                }
            }
        };
        for (number, roll) in rolls.iter().enumerate() {
            if own == Some(number) {
                if self.leads(number, roll) {
                    gets(&others.railways().all_repairs(number, sector), &roll.name);
                }
            } else if self.leads(number, roll) {
                gets(others.repairs(number), &roll.name);
            }
        }
        if self.session.post() != Post::BranchGeneral {
            let now = sector.steps();
            let fields =
                finnish(others.airfields()).filter_map(|(_, it)| it.repair(sector.land(), now));
            gets(&fields.collect::<Vec<_>>(), "");
        }
        all.iter()
            .map(|(it, name)| self.describe_repair(it, name))
            .collect()
    }

    /// How many platoons of engineers the player's division has, and how many of them have nothing to do.
    #[func]
    fn engineers(&self) -> VarDictionary {
        let (free, all) = self.session.sector().engineers();
        vdict! { "free" => count(free), "all" => count(all) }
    }

    /// Lets the repair crews of the player's division find their own work, or has them wait for the player.
    #[func]
    fn automate_repairs(&mut self, is_automatic: bool) {
        self.session.automates_repairs(is_automatic);
    }

    #[func]
    fn are_repairs_automatic(&self) -> bool {
        self.session.sector().automation().are_repairs_automatic()
    }

    /// Whether anything can be repaired close enough to this place.
    #[func]
    fn can_mend_at(&self, at: Vector2i) -> bool {
        let at = crate::map::place(at);
        let cut = self
            .railways()
            .is_some_and(|it| it.is_cut_near(Side::Finns, at));
        cut || self.session.sector().has_a_ruin_near(at)
    }

    /// Every Finnish airfield: its `number`, name and place, whether aircraft can use it, its craters, whether the
    /// ice bears aircraft, whether enemies are close, the aircraft that stand there, how much of its `stores` of fuel
    /// and bombs is left from 0 to 1, and its `guns`.
    #[func]
    fn airfields(&self) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let now = self.session.sector().steps();
        let describe = |(number, field): (usize, &Airfield)| {
            let guns = field.guns().map(|(mm, guns, from)| {
                vdict! {
                    "mm" => mm,
                    "guns" => count(guns),
                    "is_there" => from <= now,
                    "comes_at" => self.time_at(from),
                }
            });
            vdict! {
                "number" => count(number),
                "name" => field.name(),
                "at" => vector(field.place()),
                "is_open" => field.is_open(),
                "craters" => count(field.craters()),
                "has_ice" => field.has_ice(),
                "is_under_threat" => field.is_under_threat(),
                "aircraft" => count(field.parked()),
                "stores" => field.stores(),
                "guns" => &guns.collect::<Array<VarDictionary>>(),
            }
        };
        finnish(others.airfields()).map(describe).collect()
    }

    /// The anti-aircraft guns of the divisions in the player's corps that can be moved: the number and name of the
    /// `division`, the `number` of the guns there, where they are, how large they are and how many.
    #[func]
    fn corps_guns(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let Some(others) = front.other_sectors() else {
            return Array::new();
        };
        let (rolls, own) = (front.rolls(), others.own());
        let desk = others.desk();
        let commanded = rolls.iter().enumerate().filter(|(_, it)| desk.commands(it));
        let guns = commanded.flat_map(|(division, roll)| {
            let its = if own == Some(division) {
                self.session.sector().guns_to_move().collect()
            } else {
                others.guns_to_move(division).to_vec()
            };
            its.into_iter()
                .map(move |(number, at, mm, guns): (usize, Place, u32, usize)| {
                    vdict! {
                        "division" => count(division),
                        "name" => roll.name.as_str(),
                        "number" => count(number),
                        "at" => vector(at),
                        "mm" => mm,
                        "guns" => count(guns),
                    }
                })
        });
        guns.collect()
    }

    /// The Corps General sends the anti-aircraft guns with this number from a division to an airfield.
    #[func]
    fn guns_go_to_an_airfield(&mut self, division: i32, number: i32, airfield: i32) {
        self.moves_guns(
            GunsAt::Division(whole(division)),
            number,
            GunsAt::Airfield(whole(airfield)),
        );
    }

    /// The same from one airfield to another.
    #[func]
    fn guns_go_between_airfields(&mut self, from: i32, number: i32, to: i32) {
        self.moves_guns(
            GunsAt::Airfield(whole(from)),
            number,
            GunsAt::Airfield(whole(to)),
        );
    }

    /// The same from an airfield to a division.
    #[func]
    fn guns_go_to_a_division(&mut self, airfield: i32, number: i32, division: i32) {
        self.moves_guns(
            GunsAt::Airfield(whole(airfield)),
            number,
            GunsAt::Division(whole(division)),
        );
    }
}

impl WarSession {
    fn moves_guns(&mut self, from: GunsAt, number: i32, to: GunsAt) {
        let number = whole(number);
        self.session
            .command_corps(CorpsCommand::MoveGuns { from, number, to });
    }

    /// Whether this division is under the player.
    fn leads(&self, number: usize, roll: &Roll) -> bool {
        let Some(others) = self.session.front().other_sectors() else {
            return true;
        };
        match self.session.post() {
            Post::CorpsGeneral => others.desk().commands(roll),
            Post::SupremeCommander => true,
            Post::ArmyGeneral => others.army_desk().commands(roll),
            _ => others.own() == Some(number),
        }
    }

    fn describe_repair(&self, it: &Repair, division: &str) -> VarDictionary {
        let mut described = vdict! {
            "what" => what_name(it.what),
            "division" => division,
            "at" => vector(it.at),
            "since" => self.time_at(it.since),
            "men" => count(it.men),
            "progress" => progress_name(it.progress),
            "done_at" => it.done_at.map_or(0, |at| self.time_at(at)),
        };
        match it.what {
            Broken::Bunker(_) => {}
            Broken::Wire(company) => described.set("company", count(company)),
            Broken::Railway(by) | Broken::Road(by) => described.set("cut_by", cut_name(by)),
            Broken::Runway(craters) => {
                described.set("craters", count(craters));
                let others = self.session.front().other_sectors();
                let mut all = others.into_iter().flat_map(|it| it.airfields());
                let field = all.find(|field| field.place() == it.at);
                described.set("airfield", field.map_or("", Airfield::name));
            }
        }
        described
    }
}

fn is_the_same(a: &Repair, b: &Repair) -> bool {
    matches!(a.what, Broken::Railway(_) | Broken::Road(_)) && (a.what, a.at) == (b.what, b.at)
}

fn finnish(all: &[Airfield]) -> impl Iterator<Item = (usize, &Airfield)> {
    let all = all.iter().enumerate();
    all.filter(|(_, it)| it.side() == Side::Finns)
}
