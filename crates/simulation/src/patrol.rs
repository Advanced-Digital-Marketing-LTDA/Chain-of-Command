use serde::{Deserialize, Serialize};

use crate::day::is_dark;
use crate::soviets::advance;
use crate::terrain::{Mover, Point};
use crate::unit_battle::hits;
use crate::war::steps_in;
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
    pub(crate) fn new(land: Land, from: Point, to: Place, now: u64) -> Self {
        let to = to.into();
        let mut way = land.ground.way_for_men(from, to, Mover::Skis, now);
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
        if !is_dark(now) || !can || nearest > RAIDS_WITHIN {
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
        self.at = advance(self.land, self.at, &mut self.way, Mover::Skis, seconds);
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

    fn turns_back(&mut self, company: Point, now: u64) {
        self.doing = Doing::ComingBack;
        let ground = &self.land.ground;
        self.way = ground.way_for_men(self.at, company, Mover::Skis, now);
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
        let within = if is_dark(now) {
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

    /// Goes on by a minute at a time, and says when it has come this far.
    fn goes_on_until(patrol: &mut Patrol, now: &mut u64, is_far: impl Fn(&Patrol) -> bool) {
        while !is_far(patrol) {
            assert!(!patrol.goes_on(*now, 60.0, HOME));
            *now += steps_in(60);
            assert!(*now < steps_in(6 * 60 * 60));
        }
    }

    fn looks(patrol: &Patrol) -> bool {
        matches!(patrol.doing, Doing::Looking { .. })
    }

    #[test]
    fn it_goes_there_looks_around_for_ten_minutes_and_comes_back() {
        let (mut patrol, mut now) = (on_its_way(), 0);
        goes_on_until(&mut patrol, &mut now, looks);
        assert_eq!(patrol.place(), THERE);
        let there = now;
        goes_on_until(&mut patrol, &mut now, |it| it.doing == Doing::ComingBack);
        assert!((steps_in(10 * 60)..=steps_in(12 * 60)).contains(&(now - there)));
        while !patrol.goes_on(now, 60.0, HOME) {
            now += steps_in(60);
        }
        assert!(patrol.at().distance(HOME) <= 50.0);
        assert!(now < patrol.overdue_at && patrol.overdue_at < 3 * now);
    }

    #[test]
    fn it_stops_short_of_enemies_and_leaves_when_they_come_closer() {
        let mut patrol = on_its_way();
        patrol.keeps_away(250.1, 0, HOME);
        assert_eq!(patrol, on_its_way());
        patrol.keeps_away(250.0, 0, HOME);
        assert!(looks(&patrol) && patrol.at() == HOME);
        patrol.keeps_away(250.0, 0, HOME);
        assert_eq!(patrol.doing, Doing::ComingBack);
        patrol.keeps_away(10.0, 0, HOME);
        assert_eq!(patrol.doing, Doing::ComingBack);
    }

    /// Midnight or noon.
    fn at(dark: bool) -> u64 {
        if dark { 0 } else { crate::day::DAY / 2 }
    }

    /// How many of 4,000 Patrols are caught in a minute, and how many of those are lost.
    fn caught(nearest: f32, dark: bool, hides: f32) -> (usize, usize) {
        let random = &mut SeededRandom::new(1);
        let (mut caught, mut lost) = (0, 0);
        for _ in 0..4_000 {
            let mut patrol = on_its_way();
            patrol.may_be_caught(nearest, at(dark), hides, HOME, random);
            match patrol.men() {
                MEN => assert_eq!(patrol.doing, Doing::OnTheWay),
                0 => {
                    caught += 1;
                    lost += 1;
                }
                left => {
                    caught += 1;
                    assert_eq!((left, patrol.doing), (MEN / 2, Doing::ComingBack));
                }
            }
        }
        (caught, lost)
    }

    #[test]
    fn only_enemies_close_by_catch_it() {
        for (nearest, dark, hides) in [(300.0, false, 1.0), (220.0, true, 1.0), (200.0, false, 1.5)]
        {
            let (caught, lost) = caught(nearest, dark, hides);
            assert!((1_080..1_320).contains(&caught), "{caught}");
            assert!((caught * 2 / 5..caught * 3 / 5).contains(&lost), "{lost}");
        }
        for (nearest, dark, hides) in [(301.0, false, 1.0), (221.0, true, 1.0), (201.0, false, 1.5)]
        {
            assert_eq!(caught(nearest, dark, hides), (0, 0));
        }
    }

    #[test]
    fn its_company_gives_up_on_it_only_when_it_is_long_overdue() {
        let mut patrol = on_its_way();
        let overdue_at = patrol.overdue_at;
        assert!(!patrol.is_missed(overdue_at));
        patrol.men = 0;
        assert!(!patrol.is_missed(overdue_at - 1) && patrol.is_missed(overdue_at));
        let gone = patrol.clone();
        assert!(!patrol.goes_on(0, 60.0, HOME));
        assert_eq!(patrol, gone);
    }

    #[test]
    fn it_remembers_the_most_it_has_seen_of_the_same_enemies() {
        let seen = |east, men| Sighting {
            at: Place { east, north: 1_000 },
            men,
            tanks: 0,
            seen_at: 0,
        };
        let mut patrol = on_its_way();
        patrol.sees(vec![seen(3_000, 50)]);
        patrol.sees(vec![seen(3_500, 40)]);
        assert_eq!(patrol.seen(), [seen(3_000, 50)]);
        patrol.sees(vec![seen(3_500, 50)]);
        assert_eq!(patrol.seen(), [seen(3_500, 50)]);
        patrol.sees(vec![seen(4_001, 20)]);
        assert_eq!(patrol.seen(), [seen(3_500, 50), seen(4_001, 20)]);
    }

    #[test]
    fn a_patrol_raids_a_camp_close_by_once_and_only_in_the_dark() {
        let random = &mut SeededRandom::new(1);
        let company = Point::from(Land::summa().ground.towns[0]);
        let to = Place {
            east: 3_000,
            north: 1_800,
        };
        let mut fallen = [0, 0];
        for _ in 0..500 {
            let mut patrol = Patrol::new(Land::summa(), company, to, 0);
            assert_eq!(patrol.raids(250.0, at(false), company, random), None);
            assert_eq!(patrol.raids(251.0, at(true), company, random), None);
            assert!(!patrol.has_raided());
            fallen[0] += patrol.raids(250.0, at(true), company, random).unwrap();
            fallen[1] += MEN - patrol.men();
            assert!(patrol.has_raided() && patrol.doing == Doing::ComingBack);
            assert_eq!(patrol.raids(100.0, at(true), company, random), None);
        }
        assert!((1_600..1_900).contains(&fallen[0]), "{fallen:?}");
        assert!((430..570).contains(&fallen[1]), "{fallen:?}");
    }
}
