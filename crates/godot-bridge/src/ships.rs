//! The Soviet battleships off the coast, as Godot sees them.

use godot::prelude::*;
use simulation::{SeaFight, SeaFightEnd, WholeFront};

use crate::map::vector;
use crate::{WarSession, count};

fn end_name(end: SeaFightEnd) -> &'static str {
    match end {
        SeaFightEnd::GoesHome => "goes_home",
        SeaFightEnd::IsDrivenOff => "is_driven_off",
        SeaFightEnd::Sinks => "sinks",
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// Every battleship that the lookouts of the fort see: what happened to it since it sailed, as `sea_fights`
    /// describes it, where it is `at`, where bombers should go, whether it fires or turns back, and which part of it
    /// is `left`, from 0 to 1.
    #[func]
    fn ships_in_sight(&self) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let now = self.session.sector().steps();
        let all = others.ships_in_sight(now).map(|it| {
            let mut ship = self.describe_sea_fight(&it.fight);
            ship.set("at", Vector2::new(it.at.east, it.at.north));
            ship.set("goes_to", vector(it.goes_to));
            ship.set("is_firing", it.is_firing);
            ship.set("turns_back", it.turns_back);
            ship.set("left", it.left);
            ship
        });
        all.collect()
    }

    /// How many shells and bombs that land close to a battleship drive it off.
    #[func]
    fn near_misses_drive_off() -> i32 {
        count(WholeFront::near_misses_drive_off())
    }

    /// What every battleship did that has sailed and isn't at sea any more, the last one first: its `name`, how many
    /// `shells` it fired and how many guns they `silenced`, how many the fort fired with how many `fort_hits` and
    /// `fort_near`, the same for bombs, and when and how it `ended`.
    #[func]
    fn sea_fights(&self) -> Array<VarDictionary> {
        let others = self.session.front().other_sectors();
        let all = others.map_or(&[][..], WholeFront::sea_fights);
        let all = all.iter().rev();
        all.map(|it| self.describe_sea_fight(it)).collect()
    }

    fn describe_sea_fight(&self, fight: &SeaFight) -> VarDictionary {
        let mut all = vdict! {
            "name" => WholeFront::ship_name(fight.ship),
            "sailed_at" => self.time_at(fight.sailed_at),
            "shells" => count(fight.shells),
            "silenced" => count(fight.guns_silenced),
            "fort_shells" => count(fight.fort_shells),
            "fort_hits" => count(fight.fort_hits),
            "fort_near" => count(fight.fort_near),
            "bomb_hits" => count(fight.bomb_hits),
            "bombs_near" => count(fight.bombs_near),
        };
        if let Some((at, end)) = fight.ended {
            all.set("ended_at", self.time_at(at));
            all.set("ended", end_name(end));
        }
        all
    }
}
