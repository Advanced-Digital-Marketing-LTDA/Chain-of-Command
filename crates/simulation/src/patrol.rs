use serde::{Deserialize, Serialize};

use crate::soviets::advance;
use crate::terrain::{Mover, Point};
use crate::unit_battle::hits;
use crate::war::steps_in;
use crate::water::Frozen;
use crate::{Land, Place, SeededRandom, Sighting};

pub(crate) const MEN: usize = 10;
/// Whoever sends a Patrol keeps at least this many men.
pub(crate) const LEAVES_BEHIND: usize = 15;
/// How long it looks around once it is there.
const LOOKS_FOR: u64 = steps_in(10 * 60);
/// It sees this much farther than men in the line, because it looks for enemies and moves for a
/// better view.
pub(crate) const SEES_FARTHER: f32 = 1.5;
/// It goes no closer to enemies than this.
const KEEPS_AWAY: f32 = 250.0;
/// Soviets this close can catch it, by day and by night. The chance is for every minute.
const CAUGHT_WITHIN: f32 = 300.0;
const CAUGHT_WITHIN_AT_NIGHT: f32 = 220.0;
const IS_CAUGHT: f32 = 0.3;
/// Chance that nobody gets away then. Otherwise half of them do.
const ALL_ARE_LOST: f32 = 0.5;
/// At night it raids Soviets who rest this close to it. These are the chances for each of its men to hit
/// someone, and to fall.
const RAIDS_WITHIN: f32 = 250.0;
const A_RAIDER_HITS: f32 = 0.35;
const A_RAIDER_FALLS: f32 = 0.1;
/// Enemies this close together are the same ones, seen again.
const SAME_ENEMIES: f32 = 500.0;

/// A few men who leave their company, look around at a place and come back. Nobody hears from them
/// before that.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patrol {
    land: Land,
    men: usize,
    at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    doing: Doing,
    /// When their company gives them up.
    overdue_at: u64,
    /// What they have really seen.
    seen: Vec<Sighting>,
    has_raided: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Doing {
    OnTheWay,
    Looking { until: u64 },
    ComingBack,
}

impl Patrol {
    pub(crate) fn moves_to(&mut self, land: Land) {
        self.land = land;
    }

    pub(crate) fn new(land: Land, from: Point, to: Place, now: u64) -> Self {
        let to = to.into();
        let mut way = land
            .ground
            .way_for_men(from, to, Mover::Skis, land.ice(now));
        // Nobody misses them before they have had twice the time it takes to go there and back.
        let there = seconds_for(land, from, &way);
        way.reverse();
        Self {
            land,
            men: MEN,
            at: from,
            way,
            doing: Doing::OnTheWay,
            overdue_at: now + LOOKS_FOR + 4 * steps_in(there as u64),
            seen: Vec::new(),
            has_raided: false,
        }
    }

    /// Men who are left.
    pub fn men(&self) -> usize {
        self.men
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    pub(crate) fn at(&self) -> Point {
        self.at
    }

    pub(crate) fn is_looking(&self) -> bool {
        self.men > 0 && matches!(self.doing, Doing::Looking { .. })
    }

    pub(crate) fn seen(&self) -> &[Sighting] {
        &self.seen
    }

    pub(crate) fn has_raided(&self) -> bool {
        self.has_raided
    }

    /// Goes for Soviets who rest this close by, if it is dark and it hasn't done so before. Returns how
    /// many of them fall. Some of its own men may too.
    pub(crate) fn raids(
        &mut self,
        nearest: f32,
        now: u64,
        company: Point,
        random: &mut SeededRandom,
    ) -> Option<usize> {
        let can = self.men > 0 && !self.has_raided && self.doing != Doing::ComingBack;
        if !self.land.is_dark(now) || !can || nearest > RAIDS_WITHIN {
            return None;
        }
        self.has_raided = true;
        let fallen = hits(self.men as f32, A_RAIDER_HITS, random);
        self.men -= hits(self.men as f32, A_RAIDER_FALLS, random);
        self.turns_back(company, now);
        Some(fallen)
    }

    /// Whether nobody is left, and their company has given up on them.
    pub(crate) fn is_missed(&self, now: u64) -> bool {
        self.men == 0 && now >= self.overdue_at
    }

    /// Goes on for this many seconds, back to where its company is now. Returns whether it is back.
    pub(crate) fn goes_on(&mut self, now: u64, seconds: f32, company: Point) -> bool {
        const BACK_WITHIN: f32 = 50.0;
        if self.men == 0 {
            return false;
        }
        self.at = advance(self.land, self.at, &mut self.way, Mover::Skis, now, seconds);
        if !self.way.is_empty() {
            return false;
        }
        match self.doing {
            Doing::OnTheWay => {
                self.doing = Doing::Looking {
                    until: now + LOOKS_FOR,
                };
            }
            Doing::Looking { until } if now >= until => self.turns_back(company, now),
            Doing::Looking { .. } => {}
            Doing::ComingBack if self.at.distance(company) <= BACK_WITHIN => return true,
            Doing::ComingBack => self.turns_back(company, now),
        }
        false
    }

    #[cfg(test)]
    pub(crate) fn goes_to(&self) -> Option<Point> {
        self.way.last().copied()
    }

    pub(crate) fn plans_again(&mut self, ice: (Frozen, Frozen)) {
        let ground = &self.land.ground;
        ground.plans_again(&mut self.way, self.at, Mover::Skis, ice);
    }

    fn turns_back(&mut self, company: Point, now: u64) {
        self.doing = Doing::ComingBack;
        let ground = &self.land.ground;
        self.way = ground.way_for_men(self.at, company, Mover::Skis, self.land.ice(now));
        self.way.reverse();
    }

    /// Remembers these enemies. Newer news of the same ones takes the place of older.
    pub(crate) fn sees(&mut self, enemies: Vec<Sighting>) {
        for new in enemies {
            let is_same = |old: &Sighting| old.is_same_kind_near(new, SAME_ENEMIES);
            let is_known = |old: &Sighting| is_same(old) && old.is_stronger_than(new);
            if !self.seen.iter().any(is_known) {
                self.seen.retain(|old| !is_same(old));
                self.seen.push(new);
            }
        }
    }

    /// Looks from here if enemies are this close, or gets away if they have come closer since.
    pub(crate) fn keeps_away(&mut self, nearest: f32, now: u64, company: Point) {
        if self.men == 0 || nearest > KEEPS_AWAY {
            return;
        }
        match self.doing {
            Doing::OnTheWay => {
                self.way.clear();
                self.doing = Doing::Looking {
                    until: now + LOOKS_FOR,
                };
            }
            Doing::Looking { .. } => self.turns_back(company, now),
            Doing::ComingBack => {}
        }
    }

    /// Soviets this close may catch it in this minute. The better it hides, the closer they have to be.
    pub(crate) fn may_be_caught(
        &mut self,
        nearest: f32,
        now: u64,
        hides: f32,
        company: Point,
        random: &mut SeededRandom,
    ) {
        let within = if self.land.is_dark(now) {
            CAUGHT_WITHIN_AT_NIGHT
        } else {
            CAUGHT_WITHIN
        };
        if self.men == 0 || nearest > within / hides || !random.chance(IS_CAUGHT) {
            return;
        }
        self.men = if random.chance(ALL_ARE_LOST) {
            0
        } else {
            self.men / 2
        };
        if self.men > 0 && self.doing != Doing::ComingBack {
            self.turns_back(company, now);
        }
    }
}

/// How long men on skis need for this way.
pub(crate) fn seconds_for(land: Land, mut from: Point, way: &[Point]) -> f32 {
    let mut seconds = 0.0;
    for &to in way {
        let pace = land.ground.ground(from).pace(Mover::Skis);
        seconds += from.distance(to) / pace.expect("skiers can go anywhere");
        from = to;
    }
    seconds
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const HOME: Point = Point {
        east: 5_400.0,
        north: 2_400.0,
    };
    const THERE: Place = Place {
        east: 5_400,
        north: 1_300,
    };

    fn on_its_way() -> Patrol {
        Patrol::new(Land::summa(), HOME, THERE, 0)
    }

    fn sighting() -> impl Strategy<Value = Sighting> {
        let near = || (0..12).prop_map(|it| it * 100);
        (near(), near(), 0..4_usize, 0..3_usize, 0..100_u64).prop_map(
            |(east, north, men, tanks, seen_at)| Sighting {
                at: Place { east, north },
                men: men * 10,
                tanks,
                seen_at,
            },
        )
    }

    proptest! {
        #[test]
        fn it_forgets_enemies_only_for_newer_news_of_the_same(
            news in prop::collection::vec(sighting(), 1..15), together in 1..4_usize,
        ) {
            let mut patrol = on_its_way();
            let mut expected: Vec<Sighting> = Vec::new();
            for enemies in news.chunks(together) {
                for new in enemies {
                    let is_same = |old: &Sighting| {
                        let (east, north) = (old.at.east - new.at.east, old.at.north - new.at.north);
                        (old.men == 0) == (new.men == 0)
                            && f64::from(east).hypot(f64::from(north)) <= f64::from(SAME_ENEMIES)
                    };
                    let is_stronger = |old: &Sighting| (old.men, old.tanks) > (new.men, new.tanks);
                    if !expected.iter().any(|old| is_same(old) && is_stronger(old)) {
                        expected.retain(|old| !is_same(old));
                        expected.push(*new);
                    }
                }
                patrol.sees(enemies.to_vec());
                prop_assert_eq!(patrol.seen(), &expected[..]);
            }
        }
    }

    fn at(east: i32, north: i32) -> Point {
        Point::from(Place { east, north })
    }

    fn anywhere() -> impl Strategy<Value = Point> {
        (1_000..6_000, 500..5_500).prop_map(|(east, north)| at(east, north))
    }

    /// How far away the nearest Soviets are, often exactly this far.
    fn nearest(limit: f32) -> impl Strategy<Value = f32> {
        prop_oneof![
            Just(limit),
            (0..=800).prop_map(move |it| limit * it as f32 / 400.0)
        ]
    }

    const NOW: u64 = 1_000_000;

    /// Midnight or noon.
    fn when(dark: bool) -> u64 {
        if dark { 0 } else { crate::day::DAY / 2 }
    }

    /// A Patrol on its way, looking around or coming back.
    fn patrol(men: impl Strategy<Value = usize>) -> impl Strategy<Value = Patrol> {
        (men, 0..3_usize, 0..=2 * LOOKS_FOR, any::<bool>()).prop_map(
            |(men, doing, until, has_raided)| Patrol {
                men,
                doing: [
                    Doing::OnTheWay,
                    Doing::Looking {
                        until: NOW + until - LOOKS_FOR,
                    },
                    Doing::ComingBack,
                ][doing],
                has_raided,
                ..on_its_way()
            },
        )
    }

    /// Whether so many of these tries came true by chance, within six standard deviations.
    fn is_likely(came_true: usize, tries: usize, chance: f32) -> bool {
        let (tries, chance) = (tries as f32, chance);
        let spread = (tries * chance * (1.0 - chance)).sqrt();
        (came_true as f32 - tries * chance).abs() <= 6.0 * spread + 1.0
    }

    fn comes_back_to(patrol: &Patrol, company: Point) -> bool {
        patrol.doing == Doing::ComingBack && patrol.way.first() == Some(&company)
    }

    proptest! {
        // It finds its way across the Sector and back in every case.
        #![proptest_config(ProptestConfig::with_cases(ProptestConfig::default().cases.div_ceil(4)))]

        #[test]
        fn it_goes_there_looks_around_and_comes_back_to_where_its_company_is(
            home in anywhere(), there in anywhere(), moves_to in prop::option::of(anywhere()),
            seconds in 20..200_u32, start in 0..NOW,
        ) {
            let land = Land::summa();
            let mut patrol = Patrol::new(land, home, there.into(), start);
            prop_assert_eq!((patrol.men(), patrol.at()), (MEN, home));
            // In one go, it is there after the time that the way takes and not before.
            let way: Vec<Point> = patrol.way.iter().rev().copied().collect();
            let takes = seconds_for(land, home, &way);
            for (part, is_there) in [(0.99, there == home), (1.01, true)] {
                let mut patrol = patrol.clone();
                patrol.goes_on(start, takes * part, home);
                prop_assert_eq!(patrol.at() == there, is_there);
            }
            let overdue_at = patrol.overdue_at;
            let (step, mut now) = (steps_in(u64::from(seconds)), start);
            let mut goes_on = |patrol: &mut Patrol, company| {
                let is_back = patrol.goes_on(now, seconds as f32, company);
                now += step;
                (is_back, now)
            };
            let arrived_at = loop {
                let (is_back, now) = goes_on(&mut patrol, home);
                prop_assert!(!is_back);
                if patrol.doing != Doing::OnTheWay {
                    break now;
                }
                prop_assert!(now < start + NOW);
            };
            prop_assert_eq!(patrol.place(), Place::from(there));

            // It looks around for a while without moving.
            let company = moves_to.unwrap_or(home);
            let left_at = loop {
                let (is_back, now) = goes_on(&mut patrol, company);
                prop_assert!(!is_back);
                prop_assert_eq!(patrol.place(), Place::from(there));
                if patrol.doing == Doing::ComingBack {
                    break now;
                }
                prop_assert!(now < arrived_at + NOW);
            };
            prop_assert!((LOOKS_FOR..=LOOKS_FOR + step).contains(&(left_at - arrived_at)));
            let mut back_at = left_at;
            loop {
                let (is_back, now) = goes_on(&mut patrol, company);
                if is_back {
                    break;
                }
                back_at = now;
                prop_assert!(now < left_at + NOW);
            }
            prop_assert_eq!(patrol.at(), company);
            prop_assert_eq!(patrol.men(), MEN);
            if moves_to.is_none() {
                // Nobody has given it up yet, unless it stops too seldom to be on time.
                let steps_lost = 3 * step;
                prop_assert!(back_at < overdue_at + steps_lost);
                prop_assert!(overdue_at - start <= 3 * (back_at - start) + steps_lost);
            }
        }

        #[test]
        fn it_follows_a_company_that_has_moved_away_since(first in anywhere(), then in anywhere()) {
            let mut patrol = on_its_way();
            patrol.at = first;
            patrol.way.clear();
            patrol.doing = Doing::ComingBack;
            let is_back = patrol.goes_on(NOW, 0.0, then);
            // It is back once it is almost there.
            prop_assert_eq!(is_back, first.distance(then) <= 50.0);
            prop_assert!(is_back || comes_back_to(&patrol, then));
        }
    }

    proptest! {
        #[test]
        fn it_stops_short_of_enemies_and_leaves_when_they_are_still_there(
            mut patrol in patrol(0..=MEN), nearest in nearest(KEEPS_AWAY),
        ) {
            let before = patrol.clone();
            patrol.keeps_away(nearest, NOW, HOME);
            let is_near = before.men > 0 && nearest <= KEEPS_AWAY;
            match before.doing {
                Doing::OnTheWay if is_near => {
                    let doing = Doing::Looking { until: NOW + LOOKS_FOR };
                    prop_assert_eq!(patrol, Patrol { doing, way: Vec::new(), ..before });
                }
                Doing::Looking { .. } if is_near => {
                    prop_assert!(comes_back_to(&patrol, HOME));
                    prop_assert_eq!(Patrol { doing: before.doing, way: before.way.clone(), ..patrol }, before);
                }
                _ => prop_assert_eq!(patrol, before),
            }
        }

        #[test]
        fn a_patrol_of_which_nobody_is_left_is_missed_once_it_is_overdue(
            patrol in patrol(0..=2_usize), later in prop_oneof![Just(-1), Just(0), -100..100_i64], seconds in 0..600_u16,
        ) {
            let now = patrol.overdue_at.strict_add_signed(later);
            prop_assert_eq!(patrol.is_missed(now), patrol.men == 0 && later >= 0);
            let mut on = patrol.clone();
            let is_back = on.goes_on(now, f32::from(seconds), HOME);
            prop_assert!(patrol.men > 0 || !is_back && on == patrol);
        }

        #[test]
        fn it_raids_a_camp_close_by_once_and_only_in_the_dark(
            mut patrol in patrol(0..=MEN), nearest in nearest(RAIDS_WITHIN), dark: bool, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let before = patrol.clone();
            let can = before.men > 0 && !before.has_raided && before.doing != Doing::ComingBack;
            let raids = can && dark && nearest <= RAIDS_WITHIN;
            let fallen = patrol.raids(nearest, when(dark), HOME, random);
            prop_assert_eq!(fallen.is_some(), raids);
            prop_assert_eq!(patrol.has_raided(), before.has_raided || raids);
            if !raids {
                prop_assert_eq!(patrol, before);
                return Ok(());
            }
            prop_assert!(fallen.unwrap() <= before.men && patrol.men() <= before.men);
            prop_assert!(comes_back_to(&patrol, HOME));
            prop_assert_eq!(patrol.raids(0.0, when(true), HOME, random), None);
        }

        #[test]
        fn only_soviets_close_by_catch_it_and_those_who_get_away_go_back(
            mut patrol in patrol(0..=MEN), dark: bool, hides in (4..=12).prop_map(|it| it as f32 / 4.0),
            (at_the_limit, part) in (any::<bool>(), 1..=200), seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let limit = if dark { CAUGHT_WITHIN_AT_NIGHT } else { CAUGHT_WITHIN } / hides;
            let nearest = if at_the_limit { limit } else { limit * part as f32 / 100.0 };
            let before = patrol.clone();
            // Until something happens, or it is clear that nothing will.
            for _ in 0..200 {
                patrol.may_be_caught(nearest, when(dark), hides, HOME, random);
                if patrol != before {
                    break;
                }
            }
            prop_assert_eq!(patrol != before, before.men > 0 && nearest <= limit);
            if patrol.men == 0 || patrol == before {
                prop_assert_eq!(Patrol { men: before.men, ..patrol }, before);
                return Ok(());
            }
            prop_assert_eq!(patrol.men, before.men / 2);
            if before.doing == Doing::ComingBack {
                prop_assert_eq!(Patrol { men: before.men, ..patrol }, before);
            } else {
                prop_assert!(comes_back_to(&patrol, HOME));
            }
        }

        #[test]
        fn as_many_are_caught_hit_and_fall_as_the_chances_say(seed: u64, nearest in 0..=100_i32, dark: bool) {
            const TIMES: usize = 1_000;
            let random = &mut SeededRandom::new(seed);
            let (mut caught, mut lost, mut hit, mut fell) = (0, 0, 0, 0);
            let away = Patrol { way: Vec::new(), doing: Doing::ComingBack, ..on_its_way() };
            for _ in 0..TIMES {
                let mut patrol = away.clone();
                patrol.may_be_caught(nearest as f32, when(dark), 1.0, HOME, random);
                caught += usize::from(patrol.men() < MEN);
                lost += usize::from(patrol.men() == 0);
                let mut raiders = Patrol { doing: Doing::Looking { until: NOW }, ..away.clone() };
                hit += raiders.raids(nearest as f32, when(true), HOME, random).unwrap();
                fell += MEN - raiders.men();
            }
            prop_assert!(is_likely(caught, TIMES, IS_CAUGHT), "{caught} caught");
            prop_assert!(is_likely(lost, caught, ALL_ARE_LOST), "{lost} of {caught} lost");
            prop_assert!(is_likely(hit, TIMES * MEN, A_RAIDER_HITS), "{hit} hit");
            prop_assert!(is_likely(fell, TIMES * MEN, A_RAIDER_FALLS), "{fell} fell");
        }
    }
}
