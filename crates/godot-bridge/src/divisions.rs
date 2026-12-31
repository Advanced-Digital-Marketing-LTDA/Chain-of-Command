//! Who fights where on the Isthmus, and how the player gets from one division to another.

use godot::prelude::*;
use simulation::{Commander, Land, Post, Seat, Side};

use crate::causes::company;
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
        "name" => land.name(),
        "general" => &describe(setting.general()),
        "above" => &above.collect::<Array<VarDictionary>>(),
        "soviets" => &soviets.collect::<Array<VarDictionary>>(),
        "regiments" => &regiments.collect::<Array<GString>>(),
        "companies" => count(setting.companies()),
        "covering_group" => setting.covering_group().unwrap_or_default(),
    }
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

    /// Whether the player's company covers the main line. A general above the division commands it.
    #[func]
    fn covers_the_main_line(&self) -> bool {
        let front = self.session.front();
        let (unit, _) = front.platoon();
        front.post() != Post::BranchGeneral && front.sector().units()[unit].is_covering()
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
                "division" => land.name(),
            }
        };
        lost.map(describe).collect()
    }
}
