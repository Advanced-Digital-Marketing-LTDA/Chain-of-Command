//! The enemies on the map of each general: units that what was found adds up to.

use std::collections::BTreeMap;

use godot::prelude::*;
use simulation::{EnemyUnit, Finder, Post, Sector, Size, War};

use crate::map::vector;
use crate::{WarSession, by_name, count};

fn size_name(size: Size) -> &'static str {
    match size {
        Size::Platoon => "platoon",
        Size::Company => "company",
        Size::Battalion => "battalion",
        Size::Regiment => "regiment",
        Size::Division => "division",
        Size::Corps => "corps",
        Size::Army => "army",
    }
}

/// Who of a division found them, by the numbers of the companies.
#[derive(Default)]
struct Finders {
    patrols: Vec<i32>,
    companies: Vec<i32>,
}

#[godot_api(secondary)]
impl WarSession {
    /// The enemies that the player has been told of as a Corps General, the General of the Army or the Supreme Commander, in the largest
    /// units that they add up to, as `enemies_as()` describes them.
    #[func]
    fn enemy_units(&self) -> Array<VarDictionary> {
        let others = self.session.front().other_sectors();
        let others = others.expect("only the Isthmus has anyone above the divisions");
        let leads = match self.session.post() {
            Post::CorpsGeneral => others.desk().corps(),
            Post::SupremeCommander => others.supreme_desk().staff().army(),
            _ => others.army_desk().army(),
        };
        let units = others.enemies_known_to(leads.expect("the player leads it"));
        let units = units.iter();
        units
            .map(|it| self.describe_enemy_unit(it, it.size.lasts()))
            .collect()
    }

    /// The enemies on the map of the Division General as units of up to this `size`: platoon, company, battalion
    /// or regiment. Each has where it is and how far around that, in metres, how many, how far off that can be in
    /// percent, when it was last seen and for how many seconds that stays on the map, what it is called and whom
    /// it is under if anyone knows, the divisions that are known of a corps or an army, and who found it.
    #[func]
    fn enemies_as(&self, size: GString) -> Array<VarDictionary> {
        let sizes = [
            Size::Platoon,
            Size::Company,
            Size::Battalion,
            Size::Regiment,
        ];
        let units = self
            .session
            .sector()
            .enemy_units(by_name(&size, &sizes, size_name));
        let units = units.iter();
        units
            .map(|it| self.describe_enemy_unit(it, Sector::ENEMIES_LAST))
            .collect()
    }
}

impl WarSession {
    fn describe_enemy_unit(&self, unit: &EnemyUnit, lasts: u64) -> VarDictionary {
        let mut finders: BTreeMap<usize, Finders> = BTreeMap::new();
        let mut by_aircraft = false;
        for (division, finder) in &unit.found_by {
            let (company, is_a_patrol) = match finder {
                Finder::Aircraft => {
                    by_aircraft = true;
                    continue;
                }
                Finder::Patrol(company) => (company, true),
                Finder::Company(company) => (company, false),
            };
            let its = finders.entry(*division).or_default();
            let found = if is_a_patrol {
                &mut its.patrols
            } else {
                &mut its.companies
            };
            found.push(count(*company));
        }
        let rolls = self.session.front().rolls();
        let found_by = finders.into_iter().map(|(division, its)| {
            vdict! {
                "division" => rolls[division].name.as_str(),
                "patrols" => &PackedInt32Array::from(its.patrols),
                "companies" => &PackedInt32Array::from(its.companies),
            }
        });
        let parts = unit.parts.iter().map(GString::from);
        vdict! {
            "size" => size_name(unit.size),
            "at" => vector(unit.at),
            "reach" => unit.reach,
            "men" => count(unit.men),
            "tanks" => count(unit.tanks),
            "off_by" => i64::from(unit.off_by),
            "seen_at" => self.time_at(unit.seen_at),
            "lasts" => (lasts / u64::from(War::STEPS_PER_SECOND)) as i64,
            "name" => unit.name().unwrap_or_default(),
            "under" => unit.under().unwrap_or_default(),
            "parts" => &parts.collect::<PackedStringArray>(),
            "by_aircraft" => by_aircraft,
            "found_by" => &found_by.collect::<Array<VarDictionary>>(),
        }
    }
}
