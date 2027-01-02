//! Who fights where on the Isthmus, and how the player gets from one division to another.

use std::collections::BTreeMap;

use godot::prelude::*;
use simulation::{
    Commander, Goal, Land, Leader, Line, Mixture, Roll, Rung, Seat, Sector, Side, Whom,
};

use crate::causes::{self, company, ordinal};
use crate::{WarSession, claim_name, count, whole};

pub fn describe(commander: &Commander) -> VarDictionary {
    vdict! {
        "name" => commander.name.as_str(),
        "leads" => commander.leads.as_str(),
        "skill" => count(commander.skill() as usize),
    }
}

/// Who leads both sides of a Sector, and what the Finns there consist of.
fn describe_land(land: Land, roll: &Roll) -> VarDictionary {
    let setting = land.setting();
    let above = roll.above.iter().map(describe);
    let soviets = roll.soviet_generals().map(describe);
    let regiments = roll.regiments.iter().map(GString::from);
    vdict! {
        "name" => roll.name.as_str(),
        "front" => land.front(),
        "general" => &describe(&roll.general),
        "above" => &above.collect::<Array<VarDictionary>>(),
        "is_in_an_army" => roll.army_general().is_some(),
        "soviets" => &soviets.collect::<Array<VarDictionary>>(),
        "regiments" => &regiments.collect::<Array<GString>>(),
        "companies" => count(setting.companies()),
        "line" => land.line_name(),
        "covering_group" => setting.covering_group().unwrap_or_default(),
    }
}

/// A line that a division can hold: its `name`, such as "Summa", and which of its lines it is.
pub fn describe_line(name: &str, line: Line) -> VarDictionary {
    vdict! { "name" => name, "kind" => line.to_string() }
}

/// What these divisions have to do in words, and the place on the map if it is one.
pub fn describe_goal(goal: Goal, divisions: &[Land]) -> VarDictionary {
    let mut told = vdict! { "goal" => causes::goal(goal, divisions).as_str() };
    if let Goal::Attack(place) | Goal::FillUp(place) = goal {
        told.set("to", Vector2i::new(place.east, place.north));
    }
    told
}

#[godot_api(secondary)]
impl WarSession {
    /// Every division on the Isthmus on 30 November 1939, from the west to the east: its name, its general,
    /// who is above him from the closest to the highest, the Soviet generals who come at it, its regiments,
    /// how many companies they have together, the name of the line that it begins in, and the group that covers the main line. Its companies come
    /// after the others.
    #[func]
    fn divisions() -> Array<VarDictionary> {
        let all = Land::on_the_first_day().iter();
        all.map(|land| describe_land(*land, &Roll::at_first(*land)))
            .collect()
    }

    /// The same for every division that is on the front now, in the order of their numbers. Those that have come
    /// since the first day are the last ones. Empty in Summa.
    #[func]
    fn divisions_now(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let lands = front.other_sectors().map_or(&[][..], |it| it.lands());
        let all = lands.iter().zip(front.rolls());
        all.map(|(land, roll)| describe_land(*land, roll)).collect()
    }

    /// The same for the Sector that the player is in.
    #[func]
    fn own_forces(&self) -> VarDictionary {
        let sector = self.session.sector();
        describe_land(sector.land(), sector.roll())
    }

    /// What each company of the player's Sector is called.
    #[func]
    fn company_names(&self) -> PackedStringArray {
        let sector = self.session.sector();
        let names =
            (0..sector.units().len()).map(|unit| company(sector.land(), sector.roll(), unit));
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

    /// When the Soviets win the War if they keep all of Helsinki until then, in seconds from 1970. Nothing while
    /// they don't have all of it.
    #[func]
    fn viipuri_falls_at(&self) -> Variant {
        let others = self.session.front().other_sectors();
        let falls_at = others.and_then(|others| others.city_falls_at());
        falls_at.map_or(Variant::nil(), |steps| self.time_at(steps).to_variant())
    }

    /// Whether the player is a general on the Isthmus who leaves everything to the AI, so that the War goes on by
    /// itself.
    #[func]
    fn goes_by_itself(&self) -> bool {
        self.session.front().goes_by_itself()
    }

    /// What the War has cost both sides on the whole front so far.
    #[func]
    fn cost_of_the_war(&self) -> VarDictionary {
        let own = self.session.sector();
        let others = self.session.front().other_sectors();
        let cost = |sector: &Sector| {
            [
                sector.losses(),
                sector.soviet_losses(),
                sector.tanks_destroyed(),
            ]
        };
        let sectors = others.map_or(0, simulation::WholeFront::sectors);
        let all = (0..sectors).filter_map(|number| others?.look_at(number, cost));
        let all = all.fold(cost(own), |sum, its| {
            [sum[0] + its[0], sum[1] + its[1], sum[2] + its[2]]
        });
        vdict! {
            "finns" => count(all[0]),
            "soviets" => count(all[1]),
            "tanks" => count(all[2]),
        }
    }

    /// The Strategic Points that the Soviets have just taken anywhere on the front: the name of each, and of
    /// the division that lost it.
    #[func]
    fn points_lost(&self) -> Array<VarDictionary> {
        let Some(others) = self.session.front().other_sectors() else {
            return Array::new();
        };
        let rolls = others.rolls();
        let lost = others.taken().iter().filter(|it| it.by == Side::Soviets);
        let describe = |taken: &simulation::Taken| {
            let land = others.lands()[taken.sector];
            vdict! {
                "name" => land.setting().points[taken.point].name.as_str(),
                "division" => rolls[taken.sector].name.as_str(),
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
        let mut told = describe_goal(it.goal, &[sector.land()]);
        told.extend_dictionary(
            &vdict! {
                "reason" => causes::reason(it.reason),
                "from" => sector.roll().above[it.from].name.as_str(),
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
        let sector = self.session.sector();
        let judged = sector.judged().iter().map(|it| {
            let mut told = describe_goal(it.goal, &[sector.land()]);
            told.set("was_obeyed", it.was_obeyed);
            told.set("went_well", it.went_well);
            told.set("standing", it.standing);
            told
        });
        judged.collect()
    }

    /// Every line that the player's division can hold, from the border to the rear: its name, which one it is, its
    /// course on the map, and whether the division holds it.
    #[func]
    fn lines(&self) -> Array<VarDictionary> {
        let land = self.session.sector().land();
        let describe = |line: Land| {
            let course = line.setting().course().iter();
            let course = course.map(|at| Vector2::new(at.east as f32, at.north as f32));
            let mut told = describe_line(line.line_name(), line.line());
            told.set("course", &course.collect::<PackedVector2Array>());
            told.set("is_held", line == land);
            told
        };
        land.lines().into_iter().map(describe).collect()
    }

    /// What is wrong at which companies, as Headquarters has just read.
    #[func]
    fn troubles(&self) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let describe = |(unit, claim)| {
            vdict! {
                "unit" => count(unit),
                "claim" => claim_name(claim),
            }
        };
        sector.troubles().map(describe).collect()
    }

    /// Everyone who leads on the front, whoever is above first: what they lead, on which level, who does if
    /// that is known, and the place in this list of whoever is above them, or -1.
    #[func]
    fn leaders(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let own = [front.sector().land()];
        let lands = front.other_sectors().map_or(&own[..], |it| it.lands());
        let everyone = front.everyone_who_leads();
        let mut places = BTreeMap::new();
        let mut leaders = Array::new();
        for (place, chain) in everyone.iter().enumerate() {
            let (above, leads, name) = describe_leader(lands, front.rolls(), chain);
            let above = places.get(above).copied();
            leaders.push(&vdict! {
                "leads" => leads.as_str(),
                "name" => name.as_str(),
                "level" => rung_name(chain[chain.len() - 1].rung()),
                "above" => above.map_or(-1, count),
            });
            places.insert(chain.as_slice(), place);
        }
        leaders
    }

    /// How each of the `leaders()` acts together with everyone below them: "automatic", "manual" or "mixed", or
    /// "you" if there is nobody but the player.
    #[func]
    fn who_is_automatic(&self) -> PackedStringArray {
        let front = self.session.front();
        let mixtures = front.mixtures();
        let everyone = front.everyone_who_leads().into_iter();
        let each = everyone.map(|it| mixture_name(mixtures.get(&Whom::One(it))));
        each.map(GString::from).collect()
    }

    /// Whether this one of the `leaders()` acts by themselves, and whether it is the player.
    #[func]
    fn how_a_leader_acts(&self, leader: i32) -> VarDictionary {
        let front = self.session.front();
        let chain = &front.everyone_who_leads()[whole(leader)];
        vdict! {
            "is_automatic" => front.is_automatic(chain),
            "is_the_player" => front.is_led_in_person(chain),
        }
    }

    /// The same as `who_is_automatic()` for everyone on each level, for the levels that there are.
    #[func]
    fn levels(&self) -> VarDictionary {
        let mixtures = self.session.front().mixtures();
        let mut levels = VarDictionary::new();
        for rung in RUNGS {
            if let Some(mixture) = mixtures.get(&Whom::All(rung)) {
                levels.set(rung_name(rung), mixture_name(Some(mixture)));
            }
        }
        levels
    }

    /// This one of the `leaders()` and everyone below them act by themselves from now on, or don't.
    #[func]
    fn automate(&mut self, leader: i32, is_automatic: bool) {
        let mut everyone = self.session.front().everyone_who_leads();
        let whom = Whom::One(everyone.swap_remove(whole(leader)));
        self.session.automates(whom, is_automatic);
    }

    /// The same for everyone on this level.
    #[func]
    fn automate_all(&mut self, level: GString, is_automatic: bool) {
        let rung = RUNGS.into_iter().find(|it| level == rung_name(*it));
        let rung = rung.expect("it is a level");
        self.session.automates(Whom::All(rung), is_automatic);
    }
}

const RUNGS: [Rung; 7] = [
    Rung::Supreme,
    Rung::Army,
    Rung::Corps,
    Rung::Division,
    Rung::Company,
    Rung::Platoon,
    Rung::Squad,
];

fn rung_name(rung: Rung) -> &'static str {
    match rung {
        Rung::Supreme => "supreme",
        Rung::Army => "army",
        Rung::Corps => "corps",
        Rung::Division => "division",
        Rung::Company => "company",
        Rung::Platoon => "platoon",
        Rung::Squad => "squad",
    }
}

fn mixture_name(mixture: Option<&Mixture>) -> &'static str {
    match mixture {
        Some(Mixture::Automatic) => "automatic",
        Some(Mixture::Manual) => "manual",
        Some(Mixture::Mixed) => "mixed",
        None => "you",
    }
}

/// Everyone above the last one of these, and what this one leads and is called, if anyone knows.
fn describe_leader<'a>(
    lands: &[Land],
    rolls: &[Roll],
    chain: &'a [Leader],
) -> (&'a [Leader], String, String) {
    let (last, above) = chain.split_last().expect("someone leads");
    let division = chain.iter().find_map(|it| match it {
        Leader::Division(number) => Some((lands[*number], &rolls[*number])),
        _ => None,
    });
    let (leads, name) = match last {
        Leader::Supreme => {
            let general = Roll::supreme_commander();
            (general.leads.clone(), general.name.clone())
        }
        Leader::Army(leads) | Leader::Corps(leads) => {
            let mut generals = rolls.iter().flat_map(|it| &it.above);
            let general = generals.find(|it| it.leads == *leads);
            (
                leads.clone(),
                general.expect("someone leads it").name.clone(),
            )
        }
        Leader::Division(number) => {
            let roll = &rolls[*number];
            (roll.name.clone(), roll.general.name.clone())
        }
        Leader::Company(unit) => {
            let (land, roll) = division.expect("a company is in a division");
            (company(land, roll, *unit), String::new())
        }
        Leader::Platoon(index) => (format!("{} Platoon", ordinal(*index)), String::new()),
        Leader::Squad(index) => (format!("{} Squad", ordinal(*index)), String::new()),
    };
    (above, leads, name)
}
