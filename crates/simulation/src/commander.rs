use serde::{Deserialize, Serialize};

use crate::closed_ways::cuts_off;
use crate::day::{DAY, HOUR};
use crate::dispatches::STAFF_TAKES;
use crate::footing::{Digging, Footing};
use crate::links::runner_takes;
use crate::points::{Holders, Side, StrategicPoint};
use crate::tactics::Mastery;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Cover, Land, Place, SeededRandom};

/// Soviets write about the Finns they see this often.
pub(crate) const WRITES_EVERY: u64 = steps_in(10 * 60);
/// Some of their runners never arrive.
const RUNNER_IS_LOST: f32 = 0.1;
/// When scouts look at the front each day, and the chance that those who look at a part of it come
/// back.
pub(crate) const SCOUTS_LOOK_AT: u64 = 5 * HOUR;
const SCOUTS_COME_BACK: f32 = 0.4;
/// How wide each part of the front is.
const PART: f32 = 500.0;
/// An attack on the front begins about this many metres before it.
const ATTACKS_FROM: f32 = 110.0;
/// Finns this close to a place are counted as being there.
const NEAR: f32 = 350.0;
/// How many Finns are expected where nobody has looked for a day.
const EXPECTED: f32 = 220.0;
/// An attack that was beaten back counts like this many more Finns there, for a day.
const BEATEN_BACK: f32 = 35.0;
/// How much the commander's judgement can be off, in men, and how much weaker another part has to be
/// before a detachment that already has a plan is sent there.
const MISJUDGES: f32 = 150.0;
const WORTH_A_NEW_PLAN: f32 = 165.0;
/// Every kilometre to the side counts like this many more Finns.
const EVERY_KILOMETRE: f32 = 35.0;
const EVERY_KILOMETRE_OF_DETOUR: f32 = 55.0;
/// So does every kilometre that they have to march before they are this close to the front, in metres.
const CLOSE_TO_THE_LINE: f32 = 5_000.0;
/// Every detachment that is already on its way to a point before the main line counts like this many
/// Finns there.
const EVERY_OTHER_DETACHMENT: f32 = 60.0;
/// A place that cuts all the Finns off from their supplies, or keeps all the Soviets from theirs, is worth an attack
/// on this many more Finns. One that does so to a part of them is worth that part of it.
const CUTS_THEM_ALL_OFF: f32 = 50.0;
/// Scouts go no further than this from what the Soviets hold, in metres.
const SCOUTS_GO: f32 = 8_000.0;
/// They attack only with this many men for every Finn they expect, and never with fewer than this.
const MEN_FOR_EACH_FINN: f32 = 1.5;
const FEWEST_TO_ATTACK: usize = 500;
/// They don't wait for more men for longer than this many days in a row.
const WAITS_FOR: u32 = 2;
/// This many Finns close to one of their own major points have to be driven off. The news of them is
/// old after this long.
const A_THREAT: usize = 20;
const THREATENS_FOR: u64 = 2 * HOUR;

/// How their men reach the commander, and the other way round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sender {
    Radio,
    /// From this many metres in front of the base.
    Runner(f32),
}

impl Sender {
    /// How long it takes until a message has been passed on.
    pub fn takes(self, random: &mut SeededRandom) -> u64 {
        let on_the_way = match self {
            Self::Radio => 0,
            Self::Runner(metres) => runner_takes(metres),
        };
        on_the_way + random.pick(STAFF_TAKES)
    }

    fn gets_through(self, random: &mut SeededRandom) -> bool {
        self == Self::Radio || !random.chance(RUNNER_IS_LOST)
    }
}

/// The Soviet commander of the sector. They know only what their own men report, and decide where to
/// attack, when to wait for more men, and what to defend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Commander {
    land: Land,
    /// What they believe about each part of the front, and then about each of their own major points and
    /// supply points.
    known: Vec<Option<Known>>,
    on_the_way: Vec<News>,
    /// Days in a row on which they have waited for more men.
    waited: u32,
    pub mastery: Mastery,
    /// Whatever the Soviets hold. Their staffs follow the front.
    holds: Vec<Place>,
}

/// The Finns that someone saw near a place, and when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Known {
    finns: usize,
    written_at: u64,
    /// When an attack there was last beaten back.
    beaten_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct News {
    arrives_at: u64,
    place: usize,
    written_at: u64,
    /// Nothing if an attack was beaten back there.
    finns: Option<usize>,
}

/// Where the Soviets try to get to, and between which parts of the front they cross it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Target {
    pub place: Place,
    /// The others are where the supplies of the Finns come through.
    pub is_major: bool,
    /// Whether it lies before the main line. Until all of those are taken, each detachment goes for
    /// whatever is closest to it.
    pub is_covered: bool,
    /// What part of either side it cuts off from its supplies, from 0 to 1.
    pub cuts_off: f32,
    crossings: Vec<usize>,
}

/// Where a detachment crosses the front on the way to its target.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Aim {
    pub target: Place,
    pub crosses_at: Point,
}

fn own_points(land: Land) -> impl Iterator<Item = &'static StrategicPoint> {
    let all = land.setting().points.iter();
    all.filter(move |point| point.belongs_to == Side::Soviets && matters(land, point))
}

/// Whether losing this point loses the battle or a part of the supplies, or whether it is on the way to
/// the main line.
pub(crate) fn matters(land: Land, point: &StrategicPoint) -> bool {
    let brings_supplies = point.brings_supplies() && !land.is_far_behind(point);
    point.is_major || brings_supplies || land.is_covered(point)
}

/// How much harder than usual the ground in front of this part of the front makes an attack, and the
/// cover there makes it to hit anyone who has dug in.
fn ground_at(land: Land, part: usize) -> f32 {
    let middle = middle_of(land, part);
    let line = land
        .ground
        .trench_near(middle, PART / 2.0)
        .unwrap_or(middle);
    let in_front = land.beside(line, (0.0, -ATTACKS_FROM));
    let footing = |at| Footing::of_infantry(land, at, Digging::DONE);
    let in_a_trench = 2.0 - Cover::Trench.chance_left();
    (2.0 - footing(line).hit) / in_a_trench / footing(in_front).attack
}

fn middle_of(land: Land, part: usize) -> Point {
    land.front.parts[part].into()
}

fn is_near(finns: Point, place: Point) -> bool {
    finns.distance(place) <= NEAR
}

/// Everywhere that the commander wants to know about.
fn places(land: Land) -> impl Iterator<Item = Point> {
    let own = own_points(land).map(|point| point.place.into());
    let parts = 0..land.front.parts.len();
    parts.map(move |part| middle_of(land, part)).chain(own)
}

impl Commander {
    pub fn new(land: Land, mastery: Mastery) -> Self {
        Self {
            land,
            mastery,
            known: vec![None; places(land).count()],
            on_the_way: Vec::new(),
            waited: 0,
            holds: Vec::new(),
        }
    }

    /// The Finns hold another line by now. Whatever is known about a place there that was already watched
    /// still counts.
    pub fn moves_to(&mut self, land: Land) {
        let before: Vec<Point> = places(self.land).collect();
        let watched = |at: Point| {
            let near = before.iter().map(|it| it.distance(at)).enumerate();
            let nearest = near.min_by(|(_, a), (_, b)| a.total_cmp(b));
            nearest
                .filter(|(_, away)| *away <= NEAR)
                .map(|(place, _)| place)
        };
        let now: Vec<Option<usize>> = places(land).map(watched).collect();
        let known = std::mem::take(&mut self.known);
        self.known = now.iter().map(|it| known[(*it)?]).collect();
        self.on_the_way.retain_mut(|news| {
            let place = now.iter().position(|it| *it == Some(news.place));
            place.map(|place| news.place = place).is_some()
        });
        self.land = land;
    }

    /// The staffs move to whatever is held by now.
    pub fn follows_the_front(&mut self, holders: &Holders) {
        let held = holders.each().filter(|(_, side)| *side == Side::Soviets);
        self.holds = held.map(|(point, _)| point.place).collect();
    }

    /// How far it is from here to the nearest staff, in metres.
    pub fn away_from_the_base(&self, at: Point) -> f32 {
        let held = self
            .holds
            .iter()
            .map(|place| Point::from(*place).distance(at));
        held.fold(self.land.base_near(at).distance(at), f32::min)
    }

    /// Before dawn, scouts go up to each part of the front and count. Not all of them come back.
    pub fn scouts_report(&mut self, now: u64, finns: &[(Point, usize)], random: &mut SeededRandom) {
        for part in 0..self.land.front.parts.len() {
            let away = self.away_from_the_base(middle_of(self.land, part));
            if away <= SCOUTS_GO && random.chance(SCOUTS_COME_BACK) {
                let from = Sender::Runner(away);
                self.counts(now, from, part, finns, random);
            }
        }
    }

    /// Men write how many Finns they see near each place that they can see. `seen` holds where the Finns
    /// are whom they see, and how many are there.
    pub fn is_told(
        &mut self,
        now: u64,
        from: Sender,
        seen: &[(Point, usize)],
        can_see: impl Fn(Point) -> bool,
        random: &mut SeededRandom,
    ) {
        for (place, at) in places(self.land).enumerate() {
            if can_see(at) || seen.iter().any(|(finns, _)| is_near(*finns, at)) {
                self.counts(now, from, place, seen, random);
            }
        }
    }

    /// Where there are Finns, as far as they have been told in the last day.
    pub fn knows_of_finns_at(&self, now: u64) -> impl Iterator<Item = Place> {
        let all = places(self.land).zip(&self.known);
        let there = all.filter(move |(_, known)| {
            known.is_some_and(|it| it.finns > 0 && it.written_at + DAY > now)
        });
        there.map(|(at, _)| at.into())
    }

    fn counts(
        &mut self,
        now: u64,
        from: Sender,
        place: usize,
        finns: &[(Point, usize)],
        random: &mut SeededRandom,
    ) {
        let at = places(self.land)
            .nth(place)
            .expect("it is one of the places");
        let near = finns.iter().filter(|(finns, _)| is_near(*finns, at));
        let men: usize = near.map(|(_, men)| men).sum();
        let guess = (men as f32 * random.between(0.7, 1.4)) as usize;
        self.write(now, from, place, Some(guess), random);
    }

    /// An attack on the Finns here was beaten back.
    pub fn is_beaten_back(&mut self, now: u64, from: Sender, at: Point, random: &mut SeededRandom) {
        self.write(now, from, self.land.part_at(at), None, random);
    }

    fn write(
        &mut self,
        now: u64,
        from: Sender,
        place: usize,
        finns: Option<usize>,
        random: &mut SeededRandom,
    ) {
        let arrives_at = now + from.takes(random);
        if from.gets_through(random) {
            self.on_the_way.push(News {
                arrives_at,
                place,
                written_at: now,
                finns,
            });
        }
    }

    /// Reads what has arrived by now.
    pub fn reads(&mut self, now: u64) {
        for news in self.on_the_way.extract_if(.., |it| it.arrives_at <= now) {
            let known = &mut self.known[news.place];
            let before = known.unwrap_or(Known {
                finns: EXPECTED as usize,
                written_at: 0,
                beaten_at: None,
            });
            *known = Some(match news.finns {
                None => Known {
                    beaten_at: before.beaten_at.max(Some(news.written_at)),
                    ..before
                },
                Some(finns) if news.written_at >= before.written_at => Known {
                    finns,
                    written_at: news.written_at,
                    ..before
                },
                Some(_) => before,
            });
        }
    }

    fn kilometres_aside(&self, from: Point, to: Point) -> f32 {
        self.land.seen_from(from, to).0.abs() / 1_000.0
    }

    /// How hard they think it is to get through this part of the front.
    fn resistance(&self, part: usize, now: u64) -> f32 {
        let lately = |at: u64| at + DAY > now;
        let known = self.known[part];
        let finns = known
            .filter(|known| lately(known.written_at))
            .map_or(EXPECTED, |known| known.finns as f32);
        let was_beaten = known.is_some_and(|known| known.beaten_at.is_some_and(lately));
        finns * ground_at(self.land, part) + if was_beaten { BEATEN_BACK } else { 0.0 }
    }

    /// Where they would send men from here who go for this target, and how hard they think it is.
    fn weakest(
        &self,
        target: &Target,
        from: Option<Point>,
        now: u64,
        random: &mut SeededRandom,
    ) -> (Aim, f32) {
        let mut weakest = None;
        for &part in &target.crossings {
            let crosses_at = middle_of(self.land, part);
            let aside = from.map_or(0.0, |from| self.kilometres_aside(from, crosses_at));
            let detour = self.kilometres_aside(crosses_at, target.place.into());
            let march = from.map_or(0.0, |from| from.distance(crosses_at) - CLOSE_TO_THE_LINE);
            let hard = self.resistance(part, now)
                + march.max(0.0) / 1_000.0 * EVERY_KILOMETRE
                + aside * EVERY_KILOMETRE
                + detour * EVERY_KILOMETRE_OF_DETOUR
                + random.between(0.0, MISJUDGES * self.mastery.misjudges());
            if weakest.is_none_or(|(_, least)| hard < least) {
                let aim = Aim {
                    target: target.place,
                    crosses_at,
                };
                weakest = Some((aim, hard));
            }
        }
        // Whatever isn't behind the front is gone for directly.
        let away = from.map_or(0.0, |from| from.distance(target.place.into()));
        let directly = Aim::directly(target.place);
        weakest.unwrap_or((directly, away / 1_000.0 * EVERY_KILOMETRE))
    }

    /// The target that looks easiest from everything they have been told.
    pub fn picks<'a>(
        &self,
        targets: &'a [Target],
        now: u64,
        random: &mut SeededRandom,
    ) -> &'a Target {
        let mut ranked: Vec<_> = targets
            .iter()
            .map(|target| {
                let hard = self.weakest(target, None, now, random).1;
                (target, hard - target.cuts_off * CUTS_THEM_ALL_OFF)
            })
            .collect();
        ranked.sort_by(|(_, a), (_, b)| a.total_cmp(b));
        ranked[0].0
    }

    /// What a detachment here goes for while there is still something to take before the main line.
    /// `sent` says where the others go.
    pub fn advances_on<'a>(
        &self,
        targets: &'a [Target],
        sent: &[Place],
        from: Point,
        now: u64,
        random: &mut SeededRandom,
    ) -> &'a Target {
        let hard = |target: &Target| {
            let others = sent.iter().filter(|it| **it == target.place).count();
            others as f32 * EVERY_OTHER_DETACHMENT - target.cuts_off * CUTS_THEM_ALL_OFF
        };
        let wanted = targets.iter().filter(|it| it.is_major || it.is_covered);
        let wanted = wanted.map(|target| {
            let (_, march) = self.weakest(target, Some(from), now, random);
            (target, march + hard(target))
        });
        let easiest = wanted.min_by(|(_, a), (_, b)| a.total_cmp(b));
        easiest.expect("something is left to take").0
    }

    pub fn aims(
        &self,
        target: &Target,
        from: Option<Point>,
        now: u64,
        random: &mut SeededRandom,
    ) -> Aim {
        self.weakest(target, from, now, random).0
    }

    /// Another aim for men who are about to set out from here, if one looks much easier by now.
    pub fn thinks_again(
        &self,
        aim: Aim,
        targets: &[Target],
        from: Point,
        now: u64,
        random: &mut SeededRandom,
    ) -> Option<Aim> {
        let still_wanted = targets.iter().any(|target| target.place == aim.target);
        let part = (0..self.land.front.parts.len())
            .find(|part| middle_of(self.land, *part) == aim.crosses_at);
        let hard = part.map_or(0.0, |part| self.resistance(part, now));
        let majors = targets
            .iter()
            .filter(|target| target.is_major || target.is_covered);
        let easiest = majors
            .map(|target| self.weakest(target, Some(from), now, random))
            .min_by(|(_, a), (_, b)| a.total_cmp(b));
        easiest
            .filter(|(_, easy)| !still_wanted || easy + WORTH_A_NEW_PLAN < hard)
            .map(|(aim, _)| aim)
    }

    /// Whether they wait today because they have too few men for an attack.
    pub fn waits(&mut self, men: usize, targets: &[Target], now: u64) -> bool {
        let parts = targets.iter().flat_map(|target| &target.crossings);
        let least = parts.map(|part| self.resistance(*part, now));
        let needed = least.fold(f32::INFINITY, f32::min) * MEN_FOR_EACH_FINN;
        let too_few = men < FEWEST_TO_ATTACK || needed.is_finite() && (men as f32) < needed;
        if too_few && self.waited < WAITS_FOR {
            self.waited += 1;
            true
        } else {
            self.waited = 0;
            false
        }
    }

    /// One of their own points with Finns close to it, and how many those are.
    pub fn threatened(&self, now: u64) -> Option<(Place, usize)> {
        let known = own_points(self.land).zip(&self.known[self.land.front.parts.len()..]);
        let threats = known.filter_map(|(point, known)| {
            let known = known.filter(|it| it.written_at + THREATENS_FOR > now)?;
            (known.finns >= A_THREAT).then_some((point.place, known.finns))
        });
        threats.max_by_key(|(_, finns)| *finns)
    }
}

impl Aim {
    pub fn directly(target: Place) -> Self {
        Self {
            target,
            crosses_at: target.into(),
        }
    }
}

/// The major points that the Finns hold, and where their supplies come through. Once the last major point is
/// taken, `further` is a place beyond the Sector to go for instead.
pub(crate) fn targets(holders: &Holders, further: Option<Place>) -> Vec<Target> {
    let wanted = holders
        .each()
        .filter(|(point, holder)| *holder == Side::Finns && matters(holders.land(), point));
    let held_by = |side: Side, is_wanted: fn(&StrategicPoint) -> bool| -> Vec<Point> {
        let held = holders.each().filter(|(_, holder)| *holder == side);
        let held = held.filter(|(point, _)| is_wanted(point));
        held.map(|(point, _)| point.place.into()).collect()
    };
    let depots = [Side::Finns, Side::Soviets].map(|side| held_by(side, StrategicPoint::is_a_depot));
    let parts = &holders.land().setting().front.parts;
    let line: Vec<Point> = parts.iter().map(|part| (*part).into()).collect();
    let taken = held_by(Side::Soviets, |_| true);
    let target = |(point, _): (&StrategicPoint, Side)| Target {
        cuts_off: {
            let at = point.place.into();
            cuts_off(at, &depots[0], &line).max(cuts_off(at, &depots[1], &taken))
        },
        place: point.place,
        is_major: point.is_major,
        is_covered: holders.land().is_covered(point),
        crossings: match point.belongs_to {
            Side::Finns => holders.land().crossings_to(point.place),
            // Behind their own front.
            Side::Soviets => Vec::new(),
        },
    };
    let mut all: Vec<Target> = wanted.map(target).collect();
    if !all.iter().any(Target::is_an_aim) {
        all.extend(further.map(|place| Target {
            place,
            is_major: true,
            is_covered: false,
            cuts_off: 0.0,
            crossings: Vec::new(),
        }));
    }
    all
}

impl Target {
    /// Whether an attack goes for it, and not only a raid.
    pub fn is_an_aim(&self) -> bool {
        self.is_major || self.is_covered
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Land;

    /// Summa's.
    const PARTS: usize = 11;
    const BETWEEN_THE_VILLAGES: i32 = 4_000;

    fn new_commander() -> Commander {
        Commander::new(
            Land::summa(),
            Land::summa().soviets.commander.as_ref().unwrap().skill,
        )
    }

    const NOW: u64 = 10 * HOUR;

    fn told(places: &[(usize, usize)]) -> Commander {
        let mut commander = new_commander();
        for &(place, finns) in places {
            commander.known[place] = Some(Known {
                finns,
                written_at: NOW,
                beaten_at: None,
            });
        }
        commander
    }

    fn all_targets() -> Vec<Target> {
        targets(&Holders::at_first(Land::summa()), None)
    }

    #[test]
    fn they_know_nothing_before_a_report_arrives() {
        let random = &mut SeededRandom::new(1);
        let mut commander = new_commander();
        let at = middle_of(Land::summa(), 3);
        for _ in 0..5 {
            commander.is_told(
                NOW,
                Sender::Runner(1_000.0),
                &[(at, 100)],
                |_| false,
                random,
            );
        }
        commander.reads(NOW + runner_takes(1_000.0) + STAFF_TAKES.start() - 1);
        assert_eq!(commander, {
            let on_the_way = commander.on_the_way.clone();
            Commander {
                on_the_way,
                ..new_commander()
            }
        });
        commander.reads(NOW + steps_in(40 * 60));
        assert!((70..=140).contains(&commander.known[3].unwrap().finns));
        assert!(commander.on_the_way.is_empty() && commander.known[2].is_none());
    }

    #[test]
    fn an_older_report_that_arrives_later_changes_nothing() {
        let mut commander = told(&[(3, 100)]);
        commander.on_the_way.push(News {
            arrives_at: NOW + 1,
            place: 3,
            written_at: NOW - 1,
            finns: Some(5),
        });
        commander.reads(NOW + 1);
        assert_eq!(commander.known[3].unwrap().finns, 100);
        for (arrives_at, written_at) in [(NOW + 2, NOW), (NOW + 3, NOW - 1)] {
            commander.on_the_way.push(News {
                arrives_at,
                place: 3,
                written_at,
                finns: None,
            });
            commander.reads(arrives_at);
            assert_eq!(commander.known[3].unwrap().beaten_at, Some(NOW));
        }
    }

    proptest! {
        /// A commander who never misjudges goes where hardly any Finns are, if there are many everywhere else.
        #[test]
        fn they_go_where_the_fewest_finns_are_reported(
            weak in 0..PARTS, few in 0..20_usize, many in 400..900_usize, seed: u64,
        ) {
            let targets = all_targets();
            let part = middle_of(Land::summa(), weak);
            prop_assume!(targets.iter().any(|it| it.crossings.contains(&weak)));
            let everywhere: Vec<_> = (0..PARTS).map(|it| (it, if it == weak { few } else { many })).collect();
            let commander = Commander { mastery: 1.0.into(), ..told(&everywhere) };
            let random = &mut SeededRandom::new(seed);
            let target = commander.picks(&targets, NOW, random);
            prop_assert_eq!(commander.aims(target, None, NOW, random).crosses_at, part);
        }

        /// The more of anyone's supplies a place cuts off, the sooner they go for it, from the base and from
        /// anywhere else.
        #[test]
        fn they_go_for_places_that_cut_someone_off(
            which in any::<prop::sample::Index>(), parts in prop::array::uniform2(0..=100_u8), seed: u64,
            east in 0..7_000_i16,
        ) {
            let commander = new_commander();
            let from = Point { east: f32::from(east), north: 500.0 };
            let at_first = all_targets();
            let wanted = which.index(at_first.len());
            let picked = |part: u8| {
                let mut targets = at_first.clone();
                targets.iter_mut().for_each(|it| (it.is_major, it.cuts_off) = (true, 0.0));
                targets[wanted].cuts_off = f32::from(part) / 100.0;
                let place = targets[wanted].place;
                [
                    commander.picks(&targets, NOW, &mut SeededRandom::new(seed)).place == place,
                    commander.advances_on(&targets, &[], from, NOW, &mut SeededRandom::new(seed)).place == place,
                ]
            };
            let [less, more] = [parts[0].min(parts[1]), parts[0].max(parts[1])].map(picked);
            prop_assert!(less[0] <= more[0] && less[1] <= more[1]);
        }

        /// A target cuts someone off exactly if it lies between them and their closest depot.
        #[test]
        fn a_target_counts_whom_it_cuts_off(taken in prop::collection::vec(any::<prop::sample::Index>(), 0..5)) {
            let mut holders = Holders::at_first(Land::summa());
            for it in taken {
                let at = Point::from(it.get(&Land::summa().setting().points).place);
                holders.change(|side, there, _| side == Side::Soviets && there == at);
            }
            let points = |side: Side| {
                let held = holders.each().filter(move |(_, holder)| *holder == side);
                held.map(|(it, _)| (Point::from(it.place), it.is_a_depot())).collect::<Vec<_>>()
            };
            let line: Vec<Point> = places(Land::summa()).take(PARTS).collect();
            let soviets: Vec<Point> = points(Side::Soviets).iter().map(|it| it.0).collect();
            for target in targets(&holders, None) {
                let at = Point::from(target.place);
                let is_past = |side: Side, men: Point| {
                    let depots = points(side).into_iter().filter(|(it, is_a_depot)| *is_a_depot && *it != at);
                    let depot = depots.min_by(|a, b| a.0.distance(men).total_cmp(&b.0.distance(men)));
                    depot.is_some_and(|(it, _)| crate::closed_ways::lies_between(at, (it, men)))
                };
                let anyone = line.iter().any(|it| is_past(Side::Finns, *it))
                    || soviets.iter().any(|it| is_past(Side::Soviets, *it));
                prop_assert_eq!(target.cuts_off > 0.0, anyone);
                prop_assert!((0.0..=1.0).contains(&target.cuts_off));
            }
        }
    }

    #[test]
    fn a_plan_changes_only_for_a_much_weaker_part() {
        let random = &mut SeededRandom::new(3);
        let targets = &all_targets()[..1];
        let aim = Aim {
            target: Land::summa().ground.towns[0],
            crosses_at: middle_of(Land::summa(), 2),
        };
        let mut finns: Vec<_> = (0..PARTS).map(|part| (part, 400)).collect();
        let again = |finns: &[(usize, usize)], random: &mut SeededRandom| {
            told(finns).thinks_again(aim, targets, aim.crosses_at, NOW, random)
        };
        assert_eq!(again(&finns, random), None);
        finns[3].1 = 10;
        assert_eq!(
            again(&finns, random).unwrap().crosses_at.east,
            middle_of(Land::summa(), 3).east
        );
    }

    #[test]
    fn a_part_where_they_were_beaten_back_looks_harder_for_a_day() {
        let random = &mut SeededRandom::new(4);
        let mut commander = told(&[(3, 40)]);
        while commander.on_the_way.is_empty() {
            commander.is_beaten_back(NOW, Sender::Radio, middle_of(Land::summa(), 3), random);
        }
        commander.reads(NOW + HOUR);
        assert_eq!(
            commander.resistance(3, NOW + HOUR),
            40.0 * ground_at(Land::summa(), 3) + BEATEN_BACK
        );
        assert_eq!(
            commander.resistance(3, NOW + DAY),
            EXPECTED * ground_at(Land::summa(), 3)
        );
    }

    #[test]
    fn a_radio_is_faster_than_a_runner_and_always_gets_through() {
        let random = &mut SeededRandom::new(5);
        let arrive = |from, random: &mut SeededRandom| {
            let mut commander = new_commander();
            for _ in 0..400 {
                commander.write(NOW, from, 0, Some(1), random);
            }
            let news = commander.on_the_way.iter().map(|it| it.arrives_at - NOW);
            (commander.on_the_way.len(), news.min().unwrap())
        };
        let (by_radio, fast) = arrive(Sender::Radio, random);
        let (by_runner, slow) = arrive(Sender::Runner(2_000.0), random);
        assert_eq!(by_radio, 400);
        assert!((340..380).contains(&by_runner), "{by_runner}");
        assert!(slow >= fast + steps_in(900), "{fast} {slow}");
    }

    #[test]
    fn they_know_where_the_supplies_come_through_and_which_ground_is_hard() {
        let targets = all_targets();
        assert_eq!(targets.iter().filter(|it| it.is_major).count(), 2);
        assert_eq!(targets.len(), 6);
        // They cross in front of Summa or Lähde, whichever is on the way.
        for target in &targets {
            let is_west = target.place.east < BETWEEN_THE_VILLAGES;
            assert_eq!(target.crossings.contains(&0), is_west);
        }
        // A plan that no longer makes sense changes to a major point.
        let gone = Aim::directly(own_points(Land::summa()).next().unwrap().place);
        let random = &mut SeededRandom::new(6);
        let again =
            new_commander().thinks_again(gone, &targets, middle_of(Land::summa(), 3), NOW, random);
        let to = again.unwrap().target;
        assert!([Land::summa().ground.towns[0], Land::summa().ground.towns[1]].contains(&to));
        let hard = |part| ground_at(Land::summa(), part);
        let grounds: Vec<f32> = (0..PARTS).map(hard).collect();
        assert!(
            grounds.iter().any(|it| (it - 1.0).abs() > 0.01),
            "{grounds:?}"
        );
    }

    #[test]
    fn they_wait_for_more_men_but_not_forever() {
        let targets = all_targets();
        let mut commander = new_commander();
        assert!(!commander.waits(FEWEST_TO_ATTACK, &targets, NOW));
        assert!(commander.waits(FEWEST_TO_ATTACK - 1, &targets, NOW));
        assert!(commander.waits(FEWEST_TO_ATTACK - 1, &targets, NOW));
        assert!(!commander.waits(FEWEST_TO_ATTACK - 1, &targets, NOW));
        let full: Vec<_> = (0..PARTS).map(|part| (part, 500)).collect();
        let parts = targets.iter().flat_map(|it| it.crossings.clone());
        let easiest = parts
            .map(|part| ground_at(Land::summa(), part))
            .fold(f32::INFINITY, f32::min);
        let needed = 750.0 * easiest;
        assert!(told(&full).waits(needed as usize - 1, &targets, NOW));
        assert!(!told(&full).waits(needed as usize + 1, &targets, NOW));
    }

    #[test]
    fn finns_close_to_their_guns_are_a_threat_for_a_while() {
        let guns = own_points(Land::summa()).next().unwrap().place;
        assert_eq!(told(&[(PARTS, 19)]).threatened(NOW), None);
        let commander = told(&[(PARTS, 40), (PARTS + 1, 30)]);
        assert_eq!(commander.threatened(NOW), Some((guns, 40)));
        assert_eq!(commander.threatened(NOW + THREATENS_FOR), None);
    }
}
