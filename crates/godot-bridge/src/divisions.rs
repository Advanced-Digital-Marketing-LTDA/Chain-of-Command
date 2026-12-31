//! Who fights where on the Isthmus, and how the player gets from one division to another.

use godot::prelude::*;
use simulation::{Commander, Goal, Land, Line, Seat, Side};

use crate::causes::{self, company};
use crate::{WarSession, count, whole};

fn describe(commander: &Commander) -> VarDictionary {
    vdict! {
        "name" => commander.name.as_str(),
        "leads" => commander.leads.as_str(),
        "skill" => count(commander.skill() as usize),
    }
}

/// Who leads both sides of a Sector, and what the Finns there consist of.
fn describe_land(land: Land) -> VarDictionary {
    let setting = land.setting();
    let above = setting.above().iter().map(describe);
    let soviets = setting.soviet_generals().map(describe);
    let regiments = setting.regiments().iter().map(GString::from);
    vdict! {
        "name" => land.division(),
        "general" => &describe(setting.general()),
        "above" => &above.collect::<Array<VarDictionary>>(),
        "soviets" => &soviets.collect::<Array<VarDictionary>>(),
        "regiments" => &regiments.collect::<Array<GString>>(),
        "companies" => count(setting.companies()),
        "covering_group" => setting.covering_group().unwrap_or_default(),
    }
}

/// What the division has to do in words, and the place on the map if it is one.
fn describe_goal(goal: Goal) -> VarDictionary {
    let mut told = vdict! { "goal" => causes::goal(goal).as_str() };
    if let Goal::Attack(place) = goal {
        told.set("to", Vector2i::new(place.east, place.north));
    }
    told
}

#[godot_api(secondary)]
impl WarSession {
    /// Every division on the Isthmus on 30 November 1939, from the west to the east: its name, its general,
    /// who is above him from the closest to the highest, the Soviet generals who come at it, its regiments,
    /// how many companies they have together, and the group that covers the main line. Its companies come
    /// after the others.
    #[func]
    fn divisions() -> Array<VarDictionary> {
        Land::isthmus().iter().copied().map(describe_land).collect()
    }

    /// The same for the Sector that the player is in.
    #[func]
    fn own_forces(&self) -> VarDictionary {
        describe_land(self.session.sector().land())
    }

    /// What each company of the player's Sector is called.
    #[func]
    fn company_names(&self) -> PackedStringArray {
        let sector = self.session.sector();
        let names = (0..sector.units().len()).map(|unit| company(sector.land(), unit));
        names.map(|name| GString::from(&name)).collect()
    }

    /// The number of the player's division, or -1 in Summa.
    #[func]
    fn division(&self) -> i32 {
        self.session.front().division().map_or(-1, count)
    }

    /// Whether the player can become the general of this division now.
    #[func]
    fn can_go_over_to(&self, division: i32) -> bool {
        let front = self.session.front();
        front.can_take_in(whole(division), Seat::BranchGeneral)
    }

    /// The player becomes the general of this division in the same war, and pauses it.
    #[func]
    fn go_over_to(&mut self, division: i32) {
        self.session.take_in(whole(division), Seat::BranchGeneral);
    }

    /// The Strategic Points that the Soviets have just taken anywhere on the front: the name of each, and of
    /// the division that lost it.
    #[func]
    fn points_lost(&self) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let lost = others.taken().iter().filter(|it| it.by == Side::Soviets);
        let describe = |taken: &simulation::Taken| {
            let land = others.lands()[taken.sector];
            vdict! {
                "name" => land.setting().points[taken.point].name.as_str(),
                "division" => land.division(),
            }
        };
        lost.map(describe).collect()
    }

    /// The Order from above that counts for the player's division, or nothing before the first one has
    /// arrived: what to do, why, who gave it, and when it was written and came in.
    #[func]
    fn order_from_above(&self) -> VarDictionary {
        let sector = self.session.sector();
        let Some(it) = sector.directives().next_back() else {
            return VarDictionary::new();
        };
        let mut told = describe_goal(it.goal);
        told.extend_dictionary(
            &vdict! {
                "reason" => causes::reason(it.reason),
                "from" => sector.land().setting().above()[it.from].name.as_str(),
                "written_at" => sector.unix_time_at(it.written_at),
                "arrived_at" => sector.unix_time_at(it.arrives_at),
            },
            true,
        );
        told
    }

    /// Every Order from above that the last day was judged by: whether the division did it, whether that
    /// ended well, and what it did to the Standing of its general.
    #[func]
    fn judged_from_above(&self) -> Array<VarDictionary> {
        let judged = self.session.sector().judged().iter().map(|it| {
            let mut told = describe_goal(it.goal);
            told.set("was_obeyed", it.was_obeyed);
            told.set("went_well", it.went_well);
            told.set("standing", it.standing);
            told
        });
        judged.collect()
    }

    /// The line that the player's division holds, and every other one from the main line to the rear: its name, its course on
    /// the map, and whether the division holds it.
    #[func]
    fn lines(&self) -> Array<VarDictionary> {
        let land = self.session.sector().land();
        let describe = |line: Land| {
            let course = line.setting().course().iter();
            let course = course.map(|at| Vector2::new(at.east as f32, at.north as f32));
            vdict! {
                "name" => line.line().to_string(),
                "course" => &course.collect::<PackedVector2Array>(),
                "is_held" => line == land,
            }
        };
        let lines = land.lines().into_iter();
        let shown = lines.filter(|line| *line == land || line.line() >= Line::Main);
        shown.map(describe).collect()
    }

    /// Whether the Finnish generals above the divisions plan by themselves.
    #[func]
    fn generals_plan(&self) -> bool {
        let others = self.session.front().other_sectors();
        others.is_some_and(|others| others.is_automatic())
    }

    /// They plan from now on, or don't.
    #[func]
    fn let_generals_plan(&mut self, they_do: bool) {
        self.session.plans_by_itself(they_do);
    }
}
