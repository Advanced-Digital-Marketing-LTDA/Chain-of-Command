//! What changed on which day of the real war on the Isthmus: who commanded, who arrived, how many
//! replacements there were. Everyone who was there on the first day is in `isthmus_war`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Deserializer, de};

use crate::day::DAY;
use crate::setting::{Commander, Land};
use crate::tactics::Mastery;
use crate::{Place, Side};

const FILE: &str = include_str!("../sectors/long_war.json");
/// An officer whom nobody has heard of, once no real one is left.
const INVENTED: f32 = 0.25;

/// So many days after 30 November 1939.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Day(pub u64);

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        Self::of(&text).ok_or_else(|| de::Error::custom(format!("{text} is no day of the war")))
    }
}

impl Day {
    /// 13 March 1940.
    pub(crate) const THE_WAR_ENDED: Self = Self(104);

    /// The day that these steps since the first midnight are in.
    pub(crate) fn at(steps: u64) -> Self {
        Self(steps / DAY)
    }

    /// The day with this date, such as 1940-02-19.
    fn of(date: &str) -> Option<Self> {
        let mut parts = date.splitn(3, '-').map(str::parse::<u64>);
        let (year, month, day) = (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        );
        // Days from 30 November to the day before the first of the month.
        let before = match (year, month) {
            (1939, 11) => return (day == 30).then_some(Self(0)),
            (1939, 12) => 0,
            (1940, 1) => 31,
            (1940, 2) => 62,
            (1940, 3) => 91,
            _ => return None,
        };
        Some(Self(before + day))
    }
}

/// Someone who has a Post from this day on.
#[derive(Debug, Deserialize)]
struct Term {
    from: Day,
    name: String,
    skill: Mastery,
}

/// What became of a division.
#[derive(Debug, Default, Deserialize)]
struct Career {
    /// Who led it after its first general, one after the other.
    #[serde(default)]
    generals: Vec<Term>,
    /// Who was next in its chain of command.
    #[serde(default)]
    next: Vec<String>,
    /// Whom it was under later, from the closest to the highest.
    #[serde(default)]
    under: Vec<Under>,
    renamed: Option<Renamed>,
}

#[derive(Debug, Deserialize)]
struct Under {
    from: Day,
    posts: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Renamed {
    from: Day,
    name: String,
    regiments: Vec<String>,
}

/// A change among those who command the Soviets against these divisions.
#[derive(Debug, Deserialize)]
struct SovietCommand {
    from: Day,
    against: Vec<String>,
    commander: Option<String>,
    above: Option<Vec<String>>,
}

/// A Soviet division that arrives.
#[derive(Debug, Deserialize)]
pub(crate) struct SovietArrival {
    pub from: Day,
    /// The Finnish division that it comes at.
    pub against: String,
    leads: String,
    name: String,
    skill: Mastery,
    pub men: usize,
    pub tanks: usize,
}

/// Finnish tanks that are lent to a division, at one of its Strategic Points.
#[derive(Debug, Deserialize)]
pub(crate) struct TankArrival {
    pub from: Day,
    pub with: String,
    pub at: String,
    pub tanks: usize,
}

/// So many men a day from this day on.
#[derive(Debug, Deserialize)]
struct Rate {
    from: Day,
    men: usize,
}

#[derive(Debug, Deserialize)]
struct Rates {
    finns: Vec<Rate>,
    /// For each army.
    soviets: BTreeMap<String, Vec<Rate>>,
}

/// Guns on the coast that nobody can move.
#[derive(Debug, Deserialize)]
pub struct Fort {
    pub name: String,
    /// The division that it is with, and the Strategic Point there with which it falls.
    pub(crate) of: String,
    pub point: String,
    pub at: Place,
    pub guns: String,
    /// How many guns those are.
    pub count: usize,
    /// How far they fire, in metres.
    pub reach: f32,
    /// What one shell weighs.
    pub(crate) shell_kg: f32,
    /// Shells that they have for the whole war, and how many they fire at one place.
    pub(crate) shells: usize,
    pub(crate) shells_a_mission: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Calendar {
    /// Who tells the General of the Army what to do.
    supreme_commander: Commander,
    finnish_posts: BTreeMap<String, Vec<Term>>,
    divisions: BTreeMap<String, Career>,
    invented_officers: Vec<String>,
    soviet_posts: BTreeMap<String, Vec<Term>>,
    soviet_sectors: Vec<SovietCommand>,
    pub soviet_arrivals: Vec<SovietArrival>,
    replacements: Rates,
    pub finnish_tanks: Vec<TankArrival>,
    pub forts: Vec<Fort>,
}

/// Who commands in a Sector on some day, and what the division there is called.
#[derive(Clone, Debug, PartialEq, serde::Serialize, Deserialize)]
pub struct Roll {
    pub name: String,
    pub regiments: Vec<String>,
    pub general: Commander,
    /// Who commands the general, from the closest to the highest.
    pub above: Vec<Commander>,
    /// Who leads the Soviets here, who commands them, from the closest to the highest, and the generals
    /// under them.
    pub(crate) soviets: Option<Commander>,
    pub(crate) soviets_above: Vec<Commander>,
    soviet_divisions: Vec<Commander>,
    /// Those who cover the main line are companies too.
    pub(crate) companies: usize,
    /// How many generals the division has had before this one.
    pub(crate) served: usize,
    /// Where the General of the Army has put the division themselves.
    #[serde(default)]
    pub(crate) assigned: Option<Assigned>,
    /// Those who had to take over from someone above the division before their time.
    #[serde(default)]
    pub(crate) successors: Vec<Successor>,
}

/// The General of the Army has put a division somewhere else. That counts until the real war puts it under
/// others than it did then.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct Assigned {
    instead_of: Vec<String>,
    /// Straight under the army without one.
    corps: Option<String>,
}

/// Someone who has taken over from a general above the division, until the real one after him comes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct Successor {
    pub leads: String,
    pub instead_of: String,
    pub name: String,
    /// How many have had to take over from this Post before.
    pub before: usize,
}

/// The last of these that counts on this day.
fn last<T>(all: &[T], day: Day, from: impl Fn(&T) -> Day) -> Option<&T> {
    all.iter().rev().find(|it| from(it) <= day)
}

impl Calendar {
    pub fn get() -> &'static Self {
        static CALENDAR: LazyLock<Calendar> =
            LazyLock::new(|| serde_json::from_str(FILE).expect("the file is in order"));
        &CALENDAR
    }

    /// Whoever has this Post on this day, if anyone new has got it since the first day.
    fn holder(posts: &BTreeMap<String, Vec<Term>>, leads: &str, day: Day) -> Option<Commander> {
        let term = last(posts.get(leads)?, day, |it| it.from)?;
        Some(Commander {
            name: term.name.clone(),
            leads: leads.to_owned(),
            skill: term.skill,
        })
    }

    /// How many men a day the armies of a side get for all the divisions together. The Soviets get
    /// them army by army.
    pub fn replacements(&self, side: Side, army: &str, day: Day) -> usize {
        let rates = match side {
            Side::Finns => Some(&self.replacements.finns),
            Side::Soviets => self.replacements.soviets.get(army),
        };
        let rate = rates.and_then(|rates| last(rates, day, |it| it.from));
        rate.map_or(0, |it| it.men)
    }
}

impl Commander {
    fn who_leads(self, leads: &str) -> Self {
        Self {
            leads: leads.to_owned(),
            ..self
        }
    }
}

impl Roll {
    /// Who commands here on this day, after what the generals above have changed themselves.
    pub(crate) fn after(self, land: Land, day: Day, served: usize) -> Self {
        let mut roll = Self::on(land, day, served);
        if let Some(it) = self
            .assigned
            .filter(|it| it.instead_of == roll.chain_of_posts())
        {
            let corps = it.corps.iter();
            let corps = corps.map(|corps| Self::who_really_leads(corps, day));
            roll.above = corps.chain(roll.above.pop()).collect();
            roll.assigned = Some(it);
        }
        for it in &self.successors {
            let above = roll.above.iter_mut();
            for general in above.filter(|general| general.leads == it.leads) {
                if general.name == it.instead_of {
                    general.name.clone_from(&it.name);
                    general.skill = INVENTED.into();
                }
            }
        }
        roll.successors = self.successors;
        roll
    }

    /// The general of the corps that the division is under, if any.
    pub fn corps(&self) -> Option<&Commander> {
        let (_, below) = self.above.split_last()?;
        below.first()
    }

    /// The general of the army that the division is under.
    pub fn army(&self) -> Option<&Commander> {
        self.above.last()
    }

    /// The same, if someone stands between the corps and the Supreme Commander.
    pub fn army_general(&self) -> Option<&Commander> {
        let supreme = Self::supreme_commander();
        self.army().filter(|it| it.leads != supreme.leads)
    }

    /// Who tells the General of the Army what to do.
    pub fn supreme_commander() -> &'static Commander {
        &Calendar::get().supreme_commander
    }

    fn chain_of_posts(&self) -> Vec<String> {
        self.above.iter().map(|it| it.leads.clone()).collect()
    }

    /// The General of the Army puts the division under this corps, or straight under themselves. It counts from
    /// when its commands change next.
    pub(crate) fn is_assigned(&mut self, land: Land, day: Day, corps: Option<String>) {
        self.assigned = Some(Assigned {
            instead_of: Self::on(land, day, self.served).chain_of_posts(),
            corps,
        });
    }

    /// Someone unknown takes over from the general of this corps or army.
    pub(crate) fn someone_else_leads(&mut self, leads: &str, day: Day) {
        let mut others = self.successors.iter();
        let before = others.find(|it| it.leads == leads);
        let before = before.map_or(0, |it| it.before + 1);
        self.successors.retain(|it| it.leads != leads);
        self.successors.push(Successor {
            leads: leads.to_owned(),
            instead_of: Self::who_really_leads(leads, day).name,
            name: Self::invented(leads, before),
            before,
        });
    }

    /// Who leads this corps or army on this day, if nobody has been removed.
    fn who_really_leads(corps: &str, day: Day) -> Commander {
        let posts = &Calendar::get().finnish_posts;
        let first = || {
            let mut all = Land::whole_war()
                .iter()
                .flat_map(|it| &it.setting().finns.above);
            all.find(|it| it.leads == corps).cloned()
        };
        let holder = Calendar::holder(posts, corps, day).or_else(first);
        holder.expect("someone leads it")
    }

    /// Who takes over after so many others when someone above a division is removed.
    fn invented(leads: &str, served: usize) -> String {
        let officers = &Calendar::get().invented_officers;
        let number = served + leads.bytes().map(usize::from).sum::<usize>();
        officers[number % officers.len()].clone()
    }

    /// Who commands here when the War begins.
    pub fn at_first(land: Land) -> Self {
        Self::on(land, Day::default(), 0)
    }

    /// Who commands here on this day, if this many generals have served before. Whoever has his Post
    /// from a date has it then at the latest.
    pub(crate) fn on(land: Land, day: Day, served: usize) -> Self {
        let calendar = Calendar::get();
        let (finns, soviets) = (&land.setting().finns, &land.setting().soviets);
        // A Sector that is played alone has nobody who comes and goes by date.
        if finns.above.is_empty() {
            return Self {
                name: land.division().to_owned(),
                regiments: finns.regiments.clone(),
                general: finns.general.clone(),
                above: Vec::new(),
                soviets: soviets.commander.clone(),
                soviets_above: soviets.above.clone(),
                soviet_divisions: soviets.divisions.clone(),
                companies: finns.companies.len(),
                served,
                assigned: None,
                successors: Vec::new(),
            };
        }
        let nothing = Career::default();
        let career = calendar.divisions.get(land.division()).unwrap_or(&nothing);
        let by_now = career.generals.iter().filter(|it| it.from <= day).count();
        let served = served.max(by_now);
        let renamed = career.renamed.as_ref().filter(|it| it.from <= day);
        let name = renamed.map_or(land.division(), |it| &it.name);
        let general = Self::general(land, career, served).who_leads(name);
        let finnish = |leads: &String| Calendar::holder(&calendar.finnish_posts, leads, day);
        let above = match last(&career.under, day, |it| it.from) {
            Some(under) => {
                let was = |leads: &String| {
                    let first = finns.above.iter().find(|it| it.leads == *leads);
                    first.expect("someone leads it").clone()
                };
                let posts = under.posts.iter();
                posts
                    .map(|leads| finnish(leads).unwrap_or_else(|| was(leads)))
                    .collect()
            }
            None => {
                let above = finns.above.iter();
                above
                    .map(|it| finnish(&it.leads).unwrap_or_else(|| it.clone()))
                    .collect()
            }
        };
        let theirs = |leads: &str| Calendar::holder(&calendar.soviet_posts, leads, day);
        let now = |it: &Commander| theirs(&it.leads).unwrap_or_else(|| it.clone());
        let changes = calendar.soviet_sectors.iter().filter(|it| {
            it.from <= day
                && it
                    .against
                    .iter()
                    .any(|division| division == land.division())
        });
        let mut commander = soviets.commander.as_ref().map(now);
        let mut soviets_above: Vec<_> = soviets.above.iter().map(now).collect();
        let mut soviet_divisions: Vec<_> = soviets.divisions.iter().map(now).collect();
        for change in changes {
            if let Some(leads) = &change.commander {
                soviet_divisions.extend(commander.take());
                commander = theirs(leads);
            }
            if let Some(posts) = &change.above {
                let was = |leads: &String| {
                    let first = soviets.above.iter().find(|it| it.leads == *leads);
                    first.expect("someone leads it").clone()
                };
                let posts = posts.iter();
                let posts = posts.map(|leads| theirs(leads).unwrap_or_else(|| was(leads)));
                soviets_above = posts.collect();
            }
        }
        let arrived = calendar.soviet_arrivals.iter();
        let arrived = arrived.filter(|it| it.from <= day && it.against == land.division());
        soviet_divisions.extend(arrived.map(|it| {
            now(&Commander {
                name: it.name.clone(),
                leads: it.leads.clone(),
                skill: it.skill,
            })
        }));
        Self {
            name: name.to_owned(),
            regiments: renamed.map_or(&finns.regiments, |it| &it.regiments).clone(),
            general,
            above,
            soviets: commander,
            soviets_above,
            soviet_divisions,
            companies: finns.companies.len(),
            served,
            assigned: None,
            successors: Vec::new(),
        }
    }

    /// The general after so many others: first the real ones, then whoever was next in the chain of
    /// command, and then someone invented.
    fn general(land: Land, career: &Career, served: usize) -> Commander {
        let Some(later) = served.checked_sub(1) else {
            return land.finns.general.clone();
        };
        let leads = String::new();
        if let Some(term) = career.generals.get(later) {
            return Commander {
                name: term.name.clone(),
                leads,
                skill: term.skill,
            };
        }
        let later = later - career.generals.len();
        if let Some(name) = career.next.get(later) {
            return Commander {
                name: name.clone(),
                leads,
                skill: crate::sector::NEW_GENERAL.into(),
            };
        }
        let officers = &Calendar::get().invented_officers;
        let number =
            later - career.next.len() + land.division().bytes().map(usize::from).sum::<usize>();
        Commander {
            name: officers[number % officers.len()].clone(),
            leads,
            skill: INVENTED.into(),
        }
    }

    /// How many companies the general has, with those who cover the main line.
    pub fn companies(&self) -> usize {
        self.companies
    }

    /// The Soviet army that sends its men here, if there is any.
    pub(crate) fn soviet_army(&self) -> Option<&str> {
        self.soviets_above.first().map(|it| it.leads.as_str())
    }

    /// Whoever leads the Soviets here, and then the generals under them.
    pub(crate) fn soviet_generals_here(&self) -> impl Iterator<Item = &Commander> {
        self.soviets.iter().chain(&self.soviet_divisions)
    }

    /// The Soviet generals here, the highest first.
    pub fn soviet_generals(&self) -> impl Iterator<Item = &Commander> {
        let commanders = self.soviets_above.iter().rev();
        commanders.chain(self.soviet_generals_here())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::Index;

    use super::*;

    fn a_land() -> impl Strategy<Value = Land> {
        prop::sample::select(Land::whole_war().to_vec())
    }

    proptest! {
        /// The next date is always one day later, over the ends of months and of the year too.
        #[test]
        fn dates_follow_each_other(day in 0..122_u64) {
            let lengths = [(1939, 11, 30, 30), (1939, 12, 1, 31), (1940, 1, 1, 31), (1940, 2, 1, 29), (1940, 3, 1, 31)];
            let all = lengths.iter().flat_map(|(year, month, first, last)| {
                (*first..=*last).map(move |day| format!("{year}-{month:02}-{day:02}"))
            });
            let dates: Vec<String> = all.collect();
            prop_assert_eq!(Day::of(&dates[day as usize]), Some(Day(day)));
        }

        /// Real generals take over one after the other, whether on their date or early for one who fell.
        #[test]
        fn nobody_who_has_led_a_division_leads_it_again(
            land in a_land(), steps in prop::collection::vec((0..20_u64, any::<bool>()), 1..12),
        ) {
            let mut roll = Roll::at_first(land);
            let mut led = vec![roll.general.name.clone()];
            let mut day = 0;
            let mut fell = 0;
            for (later, falls) in steps {
                day += later;
                let next = Roll::on(land, Day(day), roll.served + usize::from(falls));
                fell += usize::from(falls);
                prop_assert_eq!(next.served > roll.served, next.general.name != roll.general.name);
                prop_assert!(!falls || next.served > roll.served);
                if next.served > roll.served {
                    // Invented officers are the last, and there are only so many of them.
                    let is_known = led.contains(&next.general.name);
                    prop_assert!(!is_known || fell > Calendar::get().invented_officers.len());
                    led.push(next.general.name.clone());
                }
                roll = next;
            }
        }

        /// Once the real ones are gone, an unknown officer has less skill than any of them.
        #[test]
        fn whoever_comes_last_knows_least(land in a_land(), day in 0..105_u64, more in 0..20_usize) {
            let calendar = Calendar::get();
            let career = calendar.divisions.get(land.division());
            let real = career.map_or(0, |it| it.generals.len() + it.next.len());
            let skill = |served: usize| Roll::on(land, Day(day), served).general.skill();
            let invented = skill(real + 1 + more);
            for served in 0..=real {
                prop_assert!(invented < skill(served));
            }
        }

        /// Everyone who is removed is followed by someone else, who stays until the next real general comes.
        #[test]
        fn every_removal_brings_someone_else(land in a_land(), day in 0..105_u64, removals in 1..6_usize, later in 0..30_u64) {
            let day = Day(day);
            let mut roll = Roll::on(land, day, 0);
            for place in 0..roll.above.len() {
                let leads = roll.above[place].leads.clone();
                let mut names = vec![roll.above[place].name.clone()];
                let others = roll.above.clone();
                for _ in 0..removals {
                    roll.someone_else_leads(&leads, day);
                    roll = roll.after(land, day, 0);
                    prop_assert!(!names.contains(&roll.above[place].name));
                    names.push(roll.above[place].name.clone());
                }
                let untouched = (0..others.len()).filter(|it| *it != place);
                for other in untouched {
                    prop_assert_eq!(&roll.above[other], &others[other]);
                }
                let (then, real) = (roll.clone().after(land, Day(day.0 + later), 0), |day| Roll::who_really_leads(&leads, day).name);
                if let Some(now) = then.above.iter().find(|it| it.leads == leads) {
                    let has_come = real(day) != real(Day(day.0 + later));
                    let expected = if has_come { real(Day(day.0 + later)) } else { names.pop().unwrap() };
                    prop_assert_eq!(&now.name, &expected);
                }
            }
        }

        /// A division stays where the General of the Army has put it, until the real war puts it somewhere else.
        #[test]
        fn a_division_stays_where_it_was_put(land in a_land(), day in 0..105_u64, later in 0..60_u64, to in prop::option::of(any::<Index>())) {
            let (day, later) = (Day(day), Day(day + later));
            let mut roll = Roll::on(land, day, 0);
            let all = Land::whole_war().iter().map(|it| Roll::on(*it, day, 0));
            let all: Vec<String> = all.filter_map(|it| it.corps().map(|it| it.leads.clone())).collect();
            let to = to.map(|it| it.get(&all).clone());
            roll.is_assigned(land, day, to.clone());
            let now = roll.after(land, day, 0);
            let leads = |it: Option<&Commander>| it.map(|it| it.leads.clone());
            prop_assert_eq!(leads(now.corps()), to.clone());
            let (before, real) = (Roll::on(land, day, 0), Roll::on(land, later, 0));
            prop_assert_eq!(now.army(), before.army());
            let then = now.after(land, later, 0);
            if before.chain_of_posts() == real.chain_of_posts() {
                prop_assert_eq!(leads(then.corps()), to);
                prop_assert_eq!(then.army(), real.army());
            } else {
                prop_assert_eq!(then.above, real.above);
            }
        }

        /// Nobody is ever without a general above, and a rename changes no more than names.
        #[test]
        fn a_day_later_everyone_still_has_a_place(land in a_land(), day in 0..200_u64) {
            let (first, now) = (Roll::at_first(land), Roll::on(land, Day(day), 0));
            prop_assert!(now.above.len() >= first.above.len());
            // Only the real war puts a division under someone else.
            let highest = |roll: &Roll| roll.above.last().map(|it| it.leads.clone());
            let career = Calendar::get().divisions.get(land.division());
            let orders = career.and_then(|it| last(&it.under, Day(day), |it| it.from));
            let under = orders.map_or(highest(&first), |it| it.posts.last().cloned());
            prop_assert_eq!(highest(&now), under);
            prop_assert_eq!(now.regiments.len(), first.regiments.len());
            prop_assert_eq!(now.companies(), first.companies());
            prop_assert_eq!(&now.general.leads, &now.name);
            let mut above: Vec<&str> = now.above.iter().map(|it| it.name.as_str()).collect();
            above.push(&now.general.name);
            above.sort_unstable();
            above.dedup();
            prop_assert_eq!(above.len(), now.above.len() + 1, "nobody has two Posts");
        }
    }
}
