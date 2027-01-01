//! What the corps, the armies and the Supreme Commander know of the enemy. Every Staff passes on what it is told to
//! the one above it. On the way it takes time, and can get lost, be read wrong, or be changed by a general who
//! exaggerates or lies.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::army_desk::ArmyDesk;
use crate::calendar::Roll;
use crate::corps::Desk;
use crate::day::HOUR;
use crate::dispatches::{HUMAN_ERROR, STAFF_TAKES, garble_sighting};
use crate::sector::{ON_THE_MAP_FOR, the_newest_of};
use crate::sightings::{Discovery, Enemy, EnemyUnit, Finder, Named, Size, add_up};
use crate::temperament::Temperament;
use crate::whole_front::MEETS_EVERY;
use crate::{Land, Regard, Sector, SeededRandom};

/// Chance that one Staff never gets what another has sent.
const LOST: f32 = 0.05;
/// Nobody above a division learns where anyone is more exactly than this, in metres.
const ROUGHLY: i32 = 1_000;
/// So many parts of a corps or an army have to be known before it is.
const KNOWN_FROM: usize = 2;

/// What someone is told of the enemy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum News {
    Seen(Discovery),
    Name(Named),
}

/// On its way to whoever leads this corps or army.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Message {
    news: News,
    /// The number of the division that it comes from.
    division: usize,
    to: String,
    arrives_at: u64,
}

/// The map of one general.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Chart {
    /// The largest units that they think in.
    largest: Size,
    told: Vec<Discovery>,
    names: Vec<Named>,
    signs: Vec<EnemyUnit>,
}

/// How a general changes the numbers in what they pass on.
#[derive(Clone, Copy, Debug)]
struct Passes {
    times: f32,
    lies: bool,
}

/// What all of them know, whoever the player is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Intelligence {
    random: SeededRandom,
    on_the_way: Vec<Message>,
    /// By what each of them leads.
    charts: BTreeMap<String, Chart>,
}

impl Size {
    /// How long a sign stays on a map. The larger a unit is, the longer it takes to move.
    pub fn lasts(self) -> u64 {
        match self {
            Self::Platoon => HOUR,
            Self::Company => 2 * HOUR,
            Self::Battalion => 4 * HOUR,
            Self::Regiment => 6 * HOUR,
            Self::Division | Self::Corps | Self::Army => 12 * HOUR,
        }
    }
}

impl Chart {
    fn new(largest: Size) -> Self {
        Self {
            largest,
            told: Vec::new(),
            names: Vec::new(),
            signs: Vec::new(),
        }
    }

    fn hears(&mut self, news: News, now: u64) {
        match news {
            News::Seen(found) => self.told.push(Discovery {
                told_at: now,
                ..found
            }),
            News::Name(name) => self.names.push(name),
        }
    }

    /// Adds up what it has been told lately. What it finds takes the place of signs there that aren't larger, and
    /// is a part of those that are.
    fn is_drawn(&mut self, now: u64) {
        self.forgets(now);
        let fresh = the_newest_of(self.told.iter().copied(), |it| it.seen);
        let mut new = add_up(&fresh, self.largest.min(Size::Division), ROUGHLY);
        let is_a_part =
            |new: &EnemyUnit, old: &EnemyUnit| old.size > new.size && old.covers(new.at);
        new.retain(|new| !self.signs.iter().any(|old| is_a_part(new, old)));
        let is_seen_again = |old: &EnemyUnit| {
            new.iter()
                .any(|it| it.size >= old.size && it.covers(old.at))
        };
        self.signs.retain(|old| !is_seen_again(old));
        self.signs.append(&mut new);
        EnemyUnit::are_named(&mut self.signs, &self.names);
    }

    fn forgets(&mut self, now: u64) {
        self.told.retain(|it| now < it.told_at + ON_THE_MAP_FOR);
        self.signs.retain(|it| now < it.seen_at + it.size.lasts());
        self.names
            .retain(|it| now < it.told_at + Size::Division.lasts());
    }

    /// Everyone on it, in the units that its general thinks in.
    fn shows(&self, now: u64) -> Vec<EnemyUnit> {
        let signs = self.signs.iter();
        let signs = signs.filter(|it| now < it.seen_at + it.size.lasts());
        let mut signs: Vec<EnemyUnit> = signs.cloned().collect();
        let steps: [(Size, fn(&Enemy) -> Option<&String>); 2] = [
            (Size::Corps, |it| it.corps.as_ref()),
            (Size::Army, |it| it.army.as_ref()),
        ];
        for (size, whole) in steps.into_iter().filter(|(size, _)| *size <= self.largest) {
            signs = belong_together(signs, size, whole);
        }
        signs
    }
}

/// Puts everyone into the corps or army that they are known to belong to, if enough of it is known.
fn belong_together(
    signs: Vec<EnemyUnit>,
    size: Size,
    whole: impl Fn(&Enemy) -> Option<&String>,
) -> Vec<EnemyUnit> {
    let mut known: BTreeMap<String, Vec<EnemyUnit>> = BTreeMap::new();
    let mut others = Vec::new();
    for sign in signs {
        match sign.who.as_ref().and_then(&whole) {
            Some(name) => known.entry(name.clone()).or_default().push(sign),
            None => others.push(sign),
        }
    }
    for its in known.into_values() {
        let parts: BTreeSet<&str> = its.iter().filter_map(|it| it.part_of_a(size)).collect();
        if parts.len() >= KNOWN_FROM {
            others.push(EnemyUnit::together(size, &its, ROUGHLY));
        } else {
            others.extend(its);
        }
    }
    others
}

impl EnemyUnit {
    /// The part of a corps or an army that is known once this is. An army has corps, and divisions that are straight
    /// under it.
    fn part_of_a(&self, whole: Size) -> Option<&str> {
        let who = self.who.as_ref()?;
        match &who.corps {
            Some(corps) if whole == Size::Army => (self.size == Size::Corps).then_some(corps),
            _ => Some(&who.division),
        }
    }
}

/// Everyone above this division, from the closest to the highest, with the largest units that they think in.
fn above(roll: &Roll) -> Vec<(&str, Size)> {
    let supreme = &*Roll::supreme_commander().leads;
    let corps = roll.corps().map(|it| (&*it.leads, Size::Division));
    let army = roll.army_general().map(|it| (&*it.leads, Size::Corps));
    let all = corps.into_iter().chain(army);
    all.chain([(supreme, Size::Army)]).collect()
}

impl Intelligence {
    pub fn new(seed: u64) -> Self {
        Self {
            random: SeededRandom::new(seed),
            on_the_way: Vec::new(),
            charts: BTreeMap::new(),
        }
    }

    /// What whoever leads this corps or army knows of the enemy.
    pub fn known_to(&self, leads: &str, now: u64) -> Vec<EnemyUnit> {
        let chart = self.charts.get(leads);
        chart.map_or_else(Vec::new, |it| it.shows(now))
    }

    /// Everything that the divisions have heard since the Sectors last met goes up, and what has arrived is drawn.
    pub fn goes_on(
        &mut self,
        now: u64,
        sectors: &[&mut Sector],
        desk: &mut Desk,
        army_desk: &mut ArmyDesk,
    ) {
        for (division, sector) in sectors.iter().enumerate() {
            self.leaves_the_division(now, (division, sector), desk);
        }
        // Whatever goes on from here arrives later.
        let arrived = self.on_the_way.extract_if(.., |it| it.arrives_at <= now);
        let arrived: Vec<Message> = arrived.collect();
        let mut drawn: Vec<String> = Vec::new();
        for message in arrived {
            let sector = &*sectors[message.division];
            let all = above(&sector.roll);
            // A division that is under someone else by now has told the old one in vain.
            let Some(place) = all.iter().position(|(leads, _)| *leads == message.to) else {
                continue;
            };
            let largest = all[place].1;
            if let Some((next, _)) = all.get(place + 1) {
                let passes = self.passes(
                    &message.news,
                    army_desk
                        .general(&message.to)
                        .filter(|_| army_desk.commands(&sector.roll))
                        .map(|it| (it.temperament, it.regard)),
                );
                if passes.lies {
                    army_desk.has_lied(&message.to, now);
                }
                let skill = sector.roll.above[place].skill;
                let takes = self.takes(skill.slows_the_staff());
                self.sends(
                    message.news.clone(),
                    (message.division, sector.land()),
                    next,
                    (passes, now + takes),
                );
            }
            let chart = self.charts.entry(message.to.clone());
            let chart = chart.or_insert_with(|| Chart::new(largest));
            chart.hears(message.news, now);
            drawn.push(message.to);
        }
        drawn.sort_unstable();
        drawn.dedup();
        for leads in drawn {
            let chart = self.charts.get_mut(&leads).expect("it has just heard news");
            chart.is_drawn(now);
        }
    }

    fn leaves_the_division(
        &mut self,
        now: u64,
        (division, sector): (usize, &Sector),
        desk: &mut Desk,
    ) {
        let is_new = |told_at: u64| told_at <= now && now < told_at + MEETS_EVERY;
        let found = sector.found().into_iter();
        let found = found.filter(|it| is_new(it.told_at)).map(News::Seen);
        let names = sector.names_found().into_iter();
        let names = names.filter(|it| is_new(it.told_at)).map(News::Name);
        let news: Vec<News> = found.chain(names).collect();
        if news.is_empty() {
            return;
        }
        let (to, _) = above(&sector.roll)[0];
        let its_general = desk
            .subordinate(division)
            .filter(|_| desk.commands(&sector.roll))
            .map(|it| (it.temperament, it.regard));
        for news in news {
            // The crews belong to the corps, and tell it themselves.
            if matches!(&news, News::Seen(found) if found.by == Finder::Aircraft) {
                self.on_the_way.push(Message {
                    news,
                    division,
                    to: to.to_owned(),
                    arrives_at: now,
                });
                continue;
            }
            let passes = self.passes(&news, its_general);
            if passes.lies {
                desk.has_lied(division, now);
            }
            let takes = self.takes(sector.roll.general.skill.slows_the_staff());
            self.sends(news, (division, sector.land()), to, (passes, now + takes));
        }
    }

    fn takes(&mut self, slowness: f32) -> u64 {
        (self.random.pick(STAFF_TAKES) as f32 * slowness) as u64
    }

    /// What a general makes of the numbers, if there are any, and if anyone knows what kind of person they are.
    fn passes(&mut self, news: &News, general: Option<(Temperament, Regard)>) -> Passes {
        let has_numbers = matches!(news, News::Seen(_));
        let Some((temperament, regard)) = general.filter(|_| has_numbers) else {
            return Passes {
                times: 1.0,
                lies: false,
            };
        };
        Passes {
            times: temperament.counts_enemies(),
            lies: self.random.chance(regard.lies()),
        }
    }

    fn sends(
        &mut self,
        news: News,
        (division, land): (usize, Land),
        to: &str,
        (passes, arrives_at): (Passes, u64),
    ) {
        let (is_lost, is_wrong) = (self.random.chance(LOST), self.random.chance(HUMAN_ERROR));
        if is_lost {
            return;
        }
        let news = match news {
            News::Seen(mut found) => {
                let times = passes.times * if passes.lies { 0.5 } else { 1.0 };
                found.seen.men = (found.seen.men as f32 * times / 10.0).round() as usize * 10;
                if is_wrong {
                    found.seen = garble_sighting(land, found.seen, &mut self.random);
                }
                News::Seen(found)
            }
            name => name,
        };
        self.on_the_way.push(Message {
            news,
            division,
            to: to.to_owned(),
            arrives_at,
        });
    }
}
