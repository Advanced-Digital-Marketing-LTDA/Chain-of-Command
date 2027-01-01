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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Claim, Place, Sighting};

    const MINUTE: u64 = MEETS_EVERY;
    const NOW: u64 = 600 * MINUTE;
    /// Further than any unit reaches, in metres.
    const FAR: i32 = 30_000;

    fn a_sighting() -> impl Strategy<Value = Sighting> {
        let at = (20_000..90_000, 20_000..90_000);
        (at, 10..8_000_usize, 0..60_usize).prop_map(|((east, north), men, tanks)| Sighting {
            at: Place { east, north },
            men: men / 10 * 10,
            tanks,
            seen_at: NOW,
        })
    }

    fn found(seen: Sighting) -> Discovery {
        Discovery {
            seen,
            by: Finder::Aircraft,
            division: 0,
            told_at: seen.seen_at,
            off_by: 50,
        }
    }

    fn with_men(seen: Sighting, men: usize) -> Sighting {
        Sighting {
            men,
            tanks: 0,
            ..seen
        }
    }

    fn moved(seen: Sighting, times: usize) -> Sighting {
        let east = seen.at.east + times as i32 * FAR;
        Sighting {
            at: Place { east, ..seen.at },
            ..seen
        }
    }

    /// The map of someone who has just been told all this.
    fn chart(largest: Size, told: &[Sighting], names: &[(Place, Enemy)]) -> Chart {
        let mut chart = Chart::new(largest);
        for seen in told {
            chart.hears(News::Seen(found(*seen)), NOW);
        }
        for (at, who) in names {
            chart.hears(
                News::Name(Named {
                    who: who.clone(),
                    at: *at,
                    told_at: NOW,
                }),
                NOW,
            );
        }
        chart.is_drawn(NOW);
        chart
    }

    fn men(signs: &[EnemyUnit]) -> usize {
        signs.iter().map(|it| it.men).sum()
    }

    fn is_on(signs: &[EnemyUnit], size: Size) -> bool {
        signs.iter().any(|it| it.size == size)
    }

    /// Full divisions far from each other. Each is under the corps with its number here.
    fn divisions(at: Sighting, corps: &[usize]) -> (Vec<Sighting>, Vec<(Place, Enemy)>) {
        let all = corps.iter().enumerate().map(|(number, corps)| {
            let seen = moved(with_men(at, 2 * Size::Division.at_least()), number);
            let who = Enemy {
                division: format!("Division {number}"),
                corps: Some(format!("Corps {corps}")),
                army: Some("Army".to_owned()),
            };
            (seen, (seen.at, who))
        });
        all.unzip()
    }

    proptest! {
        /// A sign stays longer the larger it is, and then it is gone.
        #[test]
        fn larger_signs_last_longer(seen in a_sighting(), more in 0..8_000_usize, later in 0..13 * HOUR) {
            let of = |men| chart(Size::Division, &[with_men(seen, men)], &[]).shows(NOW).remove(0);
            let (small, large) = (of(seen.men), of(seen.men + more));
            prop_assert!(large.size >= small.size);
            prop_assert_eq!(large.size.lasts() > small.size.lasts(), large.size > small.size);
            let shown = chart(Size::Division, &[with_men(seen, seen.men)], &[]).shows(NOW + later);
            prop_assert_eq!(shown.is_empty(), later >= small.size.lasts());
        }

        /// Whoever is seen again is still the same, only larger if more of them are seen. Someone else has another sign.
        #[test]
        fn whoever_is_seen_again_is_the_same(seen in a_sighting(), again in 0..8_000_usize, late: bool, far: bool) {
            let mut chart = chart(Size::Division, &[seen], &[]);
            let before = chart.shows(NOW);
            // By then it is only a sign, and nobody knows any more who made it up.
            let now = if late { NOW + ON_THE_MAP_FOR } else { NOW + 1 };
            let new = Sighting { seen_at: now, ..moved(with_men(seen, again), usize::from(far)) };
            chart.hears(News::Seen(found(new)), now);
            chart.is_drawn(now);
            let after = chart.shows(now);
            let has_gone = now >= NOW + before[0].size.lasts();
            prop_assert_eq!(after.len(), if far && !has_gone { 2 } else { 1 });
            if !far && !has_gone {
                prop_assert!([seen.men, again].contains(&men(&after)));
                prop_assert!(after[0].size >= before[0].size || !late);
            }
            prop_assert!(!far || after.iter().any(|it| it.men == again && it.covers(new.at)));
        }

        /// A corps is known once two of its divisions are, and an army once two of its corps are. Nobody sees larger
        /// units than they think in, and no man is counted twice.
        #[test]
        fn a_whole_is_known_by_two_of_its_parts(at in a_sighting(), corps in prop::collection::vec(0..3_usize, 1..7), names: bool) {
            let (seen, who) = divisions(at, &corps);
            let who = if names { &who[..] } else { &[] };
            let known = |corps_number| corps.iter().filter(|it| **it == corps_number).count() >= 2;
            let corps_known = if names { (0..3).filter(|it| known(*it)).count() } else { 0 };
            for (largest, has_corps, has_army) in [
                (Size::Division, false, false),
                (Size::Corps, corps_known > 0, false),
                (Size::Army, corps_known == 1, corps_known > 1),
            ] {
                let shown = chart(largest, &seen, who).shows(NOW);
                prop_assert_eq!(men(&shown), seen.iter().map(|it| it.men).sum::<usize>());
                prop_assert_eq!(is_on(&shown, Size::Corps), has_corps);
                prop_assert_eq!(is_on(&shown, Size::Army), has_army);
                let of_a_corps = |it: &&EnemyUnit| it.size == Size::Corps;
                prop_assert!(shown.iter().filter(of_a_corps).all(|it| it.parts.len() >= 2));
            }
        }

        /// Divisions straight under an army make it known as well.
        #[test]
        fn an_army_is_known_by_divisions_without_a_corps(at in a_sighting(), number in 1..5_usize) {
            let (seen, mut who) = divisions(at, &vec![0; number]);
            who.iter_mut().for_each(|(_, who)| who.corps = None);
            prop_assert_eq!(is_on(&chart(Size::Army, &seen, &who).shows(NOW), Size::Army), number >= 2);
        }

        /// A general changes only numbers, and lies only out of fear.
        #[test]
        fn a_name_is_passed_on_as_it_is(seed: u64, at in a_sighting(), fear in 0..=100) {
            let mut staff = Intelligence::new(seed);
            let regard = Regard { standing: 50, trust: 50, fear };
            let (_, who) = divisions(at, &[0]);
            let name = News::Name(Named { who: who[0].1.clone(), at: at.at, told_at: NOW });
            for temperament in [Temperament::Cautious, Temperament::Steady, Temperament::Stubborn] {
                let of_a_name = staff.passes(&name, Some((temperament, regard)));
                prop_assert!(!of_a_name.lies && of_a_name.times == 1.0);
                let tries = 400;
                let lies = (0..tries).filter(|_| staff.passes(&News::Seen(found(at)), Some((temperament, regard))).lies).count();
                let expected = regard.lies() * tries as f32;
                prop_assert!((lies as f32 - expected).abs() <= 120.0 && (expected > 0.0 || lies == 0));
                prop_assert_eq!(staff.passes(&News::Seen(found(at)), Some((temperament, regard))).times, temperament.counts_enemies());
            }
            prop_assert!(!staff.passes(&News::Seen(found(at)), None).lies);
        }

        /// Most of what a Staff sends arrives as it was sent, some of it is wrong and some of it never comes.
        #[test]
        fn messages_get_lost_and_are_read_wrong(seed: u64, seen in a_sighting(), times in 0.5..1.5_f32, lies: bool) {
            const SENT: usize = 1_000;
            let mut staff = Intelligence::new(seed);
            let land = Land::on_the_first_day()[0];
            let men = with_men(seen, seen.men.max(100));
            let of = |times: f32| (men.men as f32 * times / 10.0).round() as usize * 10;
            for _ in 0..SENT {
                staff.sends(News::Seen(found(men)), (0, land), "II Corps", (Passes { times, lies }, NOW));
            }
            let arrived = &staff.on_the_way;
            prop_assert!(SENT * 8 / 10 < arrived.len() && arrived.len() < SENT);
            let expected = with_men(men, if lies { of(times * 0.5) } else { of(times) });
            let wrong = arrived.iter().filter(|it| it.news != News::Seen(found(expected))).count();
            prop_assert!(0 < wrong && wrong < arrived.len() / 4, "{wrong}");
            prop_assert!(arrived.iter().all(|it| (it.arrives_at, it.division, &*it.to) == (NOW, 0, "II Corps")));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Nobody knows anything before they are told. Crews tell the corps at once, and everyone else takes time.
        /// From there it goes up step by step, and nowhere else.
        #[test]
        fn news_goes_up_the_chain(
            seed: u64, which in 0..Land::on_the_first_day().len(), seen in a_sighting(), from_above: bool,
        ) {
            // Its neighbour can be under someone else.
            let lands = Land::on_the_first_day();
            let (which, all) = (which % 2, lands.chunks(2).nth(which / 2).unwrap());
            let mut sectors: Vec<Sector> = all.iter().map(|it| Sector::at(*it, seed)).collect();
            let everyone: BTreeSet<String> = sectors.iter().flat_map(|it| above(&it.roll)).map(|(leads, _)| leads.to_owned()).collect();
            let chain: Vec<String> = above(&sectors[which].roll).into_iter().map(|(leads, _)| leads.to_owned()).collect();
            let mut staff = Intelligence::new(seed);
            let (mut desk, mut army_desk) = (Desk::new(seed), ArmyDesk::new(seed));
            let mut told_at = NOW;
            sectors[which].steps = NOW;
            if from_above {
                sectors[which].sky.seen = vec![seen];
            } else {
                sectors[which].report(0, Claim::Spotted(seen), &[]);
                let report = sectors[which].units()[0].dispatches().reports().last().unwrap();
                prop_assume!(!report.is_lost());
                told_at = report.arrives_at.next_multiple_of(MINUTE);
            }
            let mut knew_since: BTreeMap<String, u64> = BTreeMap::new();
            for now in (NOW - MINUTE..told_at + ON_THE_MAP_FOR).step_by(MINUTE as usize) {
                if now == NOW - MINUTE && !from_above {
                    continue;
                }
                let is_there = now >= NOW;
                let hidden = if is_there { Vec::new() } else { std::mem::take(&mut sectors[which].sky.seen) };
                sectors.iter_mut().for_each(|it| it.steps = now);
                staff.goes_on(now, &sectors.iter_mut().collect::<Vec<_>>(), &mut desk, &mut army_desk);
                if !is_there {
                    sectors[which].sky.seen = hidden;
                }
                for leads in &everyone {
                    if !staff.known_to(leads, now).is_empty() {
                        knew_since.entry(leads.clone()).or_insert(now);
                    }
                }
            }
            let order: Vec<&String> = chain.iter().filter(|it| knew_since.contains_key(*it)).collect();
            prop_assert_eq!(order.len(), knew_since.len(), "only those above the division know of it");
            prop_assert!(order.iter().zip(&chain).all(|(one, other)| *one == other), "nobody is left out on the way");
            prop_assert!(knew_since.values().all(|it| *it >= told_at));
            prop_assert!(order.windows(2).all(|it| knew_since[it[0]] < knew_since[it[1]]));
            if from_above {
                prop_assert_eq!(knew_since.get(&chain[0]), Some(&NOW));
                let signs = staff.known_to(&chain[0], NOW);
                prop_assert!(signs.iter().any(|it| it.covers(seen.at) && (it.men, it.tanks) == (seen.men, seen.tanks)));
            } else {
                prop_assert!(knew_since.get(&chain[0]).is_none_or(|it| *it > told_at));
            }
            let saved = serde_json::to_string(&staff).unwrap();
            prop_assert_eq!(serde_json::from_str::<Intelligence>(&saved).unwrap(), staff);
        }
    }
}
