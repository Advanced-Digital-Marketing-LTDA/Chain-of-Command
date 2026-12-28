use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::MEN_IN_A_WAVE;
use crate::day::HOUR;
use crate::points::{Holders, Side, StrategicPoint};
use crate::soviets::{Group, Plan};
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Place, SeededRandom, Terrain};

/// Soviets and tanks on the first day, besides those who guard their major points.
const MEN_AT_FIRST: usize = 1_500;
const TANKS_AT_FIRST: usize = 50;
/// The real attack was strongest in tanks on the second day.
const MORE_TANKS_THE_FIRST_NIGHT: f32 = 11.0;
/// Those who arrive each midnight, if the Soviets hold as much as on the first day.
const MEN_A_NIGHT: f32 = 200.0;
const TANKS_A_NIGHT: f32 = 6.0;
/// Groups that guard each major point.
const GUARDS: usize = 3;

/// Groups that move together, in a detachment, go side by side, this far apart.
const IN_A_DETACHMENT: usize = 3;
const SIDE_BY_SIDE: f32 = 180.0;
/// When each wave sets out for the woods in front of the line.
const FIRST_LIGHT: u64 = 7 * HOUR + HOUR / 3;
const WAVES_SET_OUT: [RangeInclusive<u64>; 3] = [
    FIRST_LIGHT..=FIRST_LIGHT + steps_in(10 * 60),
    FIRST_LIGHT + steps_in(70 * 60)..=FIRST_LIGHT + steps_in(110 * 60),
    FIRST_LIGHT + steps_in(150 * 60)..=FIRST_LIGHT + steps_in(190 * 60),
];
/// Chance that a detachment attacks by surprise in the night, from the second day on, and when it
/// sets out.
const ATTACKS_BY_NIGHT: f32 = 0.35;
const SETS_OUT_BY_NIGHT: RangeInclusive<u64> = HOUR..=3 * HOUR;
/// Chance that a detachment goes for the day's main target.
const MAIN_TARGET: f32 = 0.7;

/// The Soviets in the sector: those on the map, and those who wait behind it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Army {
    pub groups: Vec<Group>,
    men_behind: usize,
    tanks_behind: usize,
    /// Everyone and every tank that ever came.
    men_came: usize,
    tanks_came: usize,
}

impl Army {
    pub fn new(random: &mut SeededRandom) -> Self {
        let own = StrategicPoint::ALL.iter();
        let own = own.filter(|point| point.is_major && point.belongs_to == Side::Soviets);
        let guards = own.flat_map(|point| {
            (0..GUARDS).map(|_| Group::guarding(MEN_IN_A_WAVE, point.place.into()))
        });
        let groups: Vec<Group> = guards.collect();
        let mut army = Self {
            men_came: groups.len() * MEN_IN_A_WAVE,
            groups,
            men_behind: 0,
            tanks_behind: 0,
            tanks_came: 0,
        };
        army.arrive(MEN_AT_FIRST, TANKS_AT_FIRST);
        army.plan_the_day(0, &Holders::at_first(), random);
        army
    }

    fn arrive(&mut self, men: usize, tanks: usize) {
        self.men_behind += men;
        self.men_came += men;
        self.tanks_behind += tanks;
        self.tanks_came += tanks;
    }

    /// Soviets who have fallen since the first day.
    pub fn losses(&self) -> usize {
        self.men_came - self.standing()
    }

    pub fn tanks_destroyed(&self) -> usize {
        let on_the_map: usize = self.groups.iter().map(Group::tanks).sum();
        self.tanks_came - self.tanks_behind - on_the_map
    }

    pub fn standing(&self) -> usize {
        self.men_behind + self.groups.iter().map(Group::men).sum::<usize>()
    }

    /// Groups that don't fight calm down. The Soviets fear and trust their officers about as much as
    /// anyone.
    pub fn rests(&mut self, steps: u64, holders: &Holders) {
        let usual = Group::usual_morale(holders.supply(Side::Soviets));
        for group in self.groups.iter_mut().filter(|group| !group.fights) {
            group.morale.rests(steps, usual, 0);
        }
    }

    /// Whatever gets through at midnight, and what everyone does that day.
    pub fn new_day(&mut self, midnight: u64, holders: &Holders, random: &mut SeededRandom) {
        let supply = holders.supply(Side::Soviets) * random.between(0.75, 1.25);
        let mut tanks = TANKS_A_NIGHT * supply;
        if midnight == crate::day::DAY {
            tanks += MORE_TANKS_THE_FIRST_NIGHT * supply;
        }
        self.arrive((MEN_A_NIGHT * supply) as usize, tanks as usize);
        self.plan_the_day(midnight, holders, random);
    }

    /// New men set out from the base. Everyone else goes on from where they are.
    fn plan_the_day(&mut self, midnight: u64, holders: &Holders, random: &mut SeededRandom) {
        self.go_home();
        let targets = targets(holders);
        if targets.is_empty() {
            return;
        }
        let mut free: Vec<usize> = (0..self.groups.len())
            .filter(|index| self.groups[*index].is_free())
            .collect();
        free.extend(self.not_needed_where_they_are(&targets));
        let old = free.len();
        free.extend(self.form_groups());
        let detachments = free.len().div_ceil(IN_A_DETACHMENT);
        let main = random.pick(0..=targets.len() as u64 - 1) as usize;
        let night = midnight > 0 && random.chance(ATTACKS_BY_NIGHT);
        for (number, groups) in free.chunks(IN_A_DETACHMENT).enumerate() {
            let target = if random.chance(MAIN_TARGET) {
                main
            } else {
                (main + 1) % targets.len()
            };
            let by_night = night && number == 0;
            let sets_out = if by_night {
                random.pick(SETS_OUT_BY_NIGHT)
            } else {
                let wave = number * WAVES_SET_OUT.len() / detachments;
                random.pick(WAVES_SET_OUT[wave].clone())
            };
            let is_new = |beside| number * IN_A_DETACHMENT + beside >= old;
            let route = Route::draw(&targets[target], midnight + sets_out, by_night, random);
            for (beside, group) in groups.iter().enumerate() {
                self.sends(*group, is_new(beside), &route, beside);
            }
        }
    }

    /// Has a group go with its detachment. A new one appears at the base.
    fn sends(&mut self, group: usize, is_new: bool, route: &Route, beside: usize) {
        let group = &mut self.groups[group];
        let plan = route.plan(beside);
        if is_new {
            group.at = route.start(beside);
            if group.tanks > 0 && !group.can_drive(&plan) {
                self.tanks_behind += std::mem::take(&mut group.tanks);
            }
        }
        group.follows(plan);
    }

    /// Whoever went back joins those who wait behind.
    fn go_home(&mut self) {
        for group in self.groups.iter_mut().filter(|group| group.is_gone()) {
            self.men_behind += std::mem::take(&mut group.men);
            self.tanks_behind += std::mem::take(&mut group.tanks);
        }
    }

    /// A detachment stays in a place that was taken, and the others there go on.
    fn not_needed_where_they_are(&self, targets: &[Target]) -> Vec<usize> {
        let taken = StrategicPoint::ALL.iter().filter(|point| {
            point.is_major && targets.iter().all(|target| target.place != point.place)
        });
        let others = taken.flat_map(|point| {
            let there = (0..self.groups.len())
                .filter(|index| self.groups[*index].holds(point.place.into()));
            there.skip(IN_A_DETACHMENT)
        });
        others.collect()
    }

    /// Turns those who wait behind into groups, which take the places of groups that are gone.
    fn form_groups(&mut self) -> Vec<usize> {
        let new = self.men_behind / MEN_IN_A_WAVE;
        self.men_behind -= new * MEN_IN_A_WAVE;
        let mut formed = Vec::new();
        for left in (1..=new).rev() {
            let tanks = self.tanks_behind.div_ceil(left);
            self.tanks_behind -= tanks;
            let base = Point {
                east: 0.0,
                north: 0.0,
            };
            let group = Group::arriving(MEN_IN_A_WAVE, tanks, base);
            let empty = self.groups.iter().position(Group::is_gone);
            if let Some(index) = empty {
                self.groups[index] = group;
                formed.push(index);
            } else {
                formed.push(self.groups.len());
                self.groups.push(group);
            }
        }
        formed
    }
}

/// Where the Soviets try to get to, and where they cross the front on the way.
struct Target {
    place: Place,
    crossings: RangeInclusive<u64>,
    crosses_at: f32,
}

/// How a detachment gets to its target. Its groups go side by side.
struct Route {
    sets_out: u64,
    by_night: bool,
    /// The middle of the detachment, in metres east.
    crossing: f32,
    starts: f32,
    gathers: f32,
    crosses_at: f32,
    target: Place,
}

impl Route {
    fn draw(target: &Target, sets_out: u64, by_night: bool, random: &mut SeededRandom) -> Self {
        let crossing = random.pick(target.crossings.clone()) as f32;
        let gathers = random.between(1_600.0, 1_900.0);
        Self {
            sets_out,
            by_night,
            crossing,
            starts: random.between(200.0, 800.0),
            gathers,
            crosses_at: target.crosses_at,
            target: target.place,
        }
    }

    fn point(&self, beside: usize, north: f32) -> Point {
        Point {
            east: self.crossing + (beside as f32 - 1.0) * SIDE_BY_SIDE,
            north,
        }
    }

    fn start(&self, beside: usize) -> Point {
        self.point(beside, self.starts)
    }

    fn plan(&self, beside: usize) -> Plan {
        Plan {
            sets_out: self.sets_out,
            gathers_at: self.point(beside, self.gathers),
            crosses_at: self.point(beside, self.crosses_at),
            target: self.target.into(),
            by_night: self.by_night,
        }
    }
}

/// The major points that the Finns hold.
fn targets(holders: &Holders) -> Vec<Target> {
    let wanted = holders
        .each()
        .filter(|(point, holder)| point.is_major && *holder == Side::Finns);
    let target = |(point, _): (&StrategicPoint, Side)| {
        let (crossings, crosses_at) = match point.place {
            Terrain::SUMMA_VILLAGE => (1_100..=3_900, 2_350.0),
            Terrain::LAHDE => (5_000..=6_500, 2_350.0),
            Place { east, north } => {
                let east = u64::from(east.unsigned_abs());
                (east..=east, north as f32)
            }
        };
        Target {
            place: point.place,
            crossings,
            crosses_at,
        }
    };
    wanted.map(target).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::DAY;
    use crate::soviets::Doing;

    /// The fewest and the most that arrive on this night, out of many.
    fn arrivals(midnight: u64, holders: &Holders) -> [(usize, usize); 2] {
        let random = &mut SeededRandom::new(1);
        let army = Army::new(random);
        let nights: Vec<(usize, usize)> = (0..200)
            .map(|_| {
                let mut later = army.clone();
                later.new_day(midnight, holders, random);
                assert_eq!((later.losses(), later.tanks_destroyed()), (0, 0));
                (
                    later.men_came - army.men_came,
                    later.tanks_came - army.tanks_came,
                )
            })
            .collect();
        let range = |of: fn(&(usize, usize)) -> usize| {
            let each = || nights.iter().map(of);
            (each().min().unwrap(), each().max().unwrap())
        };
        [range(|night| night.0), range(|night| night.1)]
    }

    fn assert_range((least, most): (usize, usize), should_be: (usize, usize)) {
        let slack = 1 + should_be.1 / 25;
        assert!(
            least >= should_be.0 && least <= should_be.0 + slack,
            "{least}"
        );
        assert!(most <= should_be.1 && most + slack >= should_be.1, "{most}");
    }

    fn all_held_by(side: Side) -> Holders {
        let mut holders = Holders::at_first();
        holders.change(|near, _, _| near == side);
        holders
    }

    #[test]
    fn what_the_soviets_hold_decides_how_many_arrive() {
        let at_first = Holders::at_first();
        let [men, tanks] = arrivals(DAY, &at_first);
        assert_range(men, (150, 250));
        assert_range(tanks, (12, 21));
        assert_range(arrivals(2 * DAY, &at_first)[1], (4, 7));
        // They bring 23, and those that the Soviets begin with bring 10.
        let [men, tanks] = arrivals(DAY, &all_held_by(Side::Soviets));
        assert_range(men, (345, 575));
        assert_range(tanks, (29, 48));
        assert_eq!(arrivals(DAY, &all_held_by(Side::Finns)), [(0, 0); 2]);
    }

    #[test]
    fn a_detachment_stays_where_it_won_and_the_others_go_on() {
        let mut army = Army::new(&mut SeededRandom::new(1));
        army.groups.clear();
        let mut holders = Holders::at_first();
        let summa: Point = Terrain::SUMMA_VILLAGE.into();
        holders.change(|side, at, _| side == Side::Soviets && at == summa);
        let hill = StrategicPoint::ALL.iter().find(|point| !point.is_major);
        let hill: Point = hill.expect("some points are minor").place.into();
        for place in [summa, Terrain::LAHDE.into(), hill] {
            for _ in 0..5 {
                let mut group = Group::guarding(MEN_IN_A_WAVE, place);
                group.guards = false;
                army.groups.push(group);
            }
        }
        assert_eq!(army.not_needed_where_they_are(&targets(&holders)), [3, 4]);
    }

    #[test]
    fn those_who_wait_behind_share_their_tanks_evenly() {
        let mut army = Army::new(&mut SeededRandom::new(1));
        army.groups.clear();
        (army.men_behind, army.tanks_behind) = (3 * MEN_IN_A_WAVE + 7, 8);
        assert_eq!(army.form_groups(), [0, 1, 2]);
        let formed = army.groups.iter().map(|group| (group.men, group.tanks));
        assert!(formed.eq([3, 3, 2].map(|tanks| (MEN_IN_A_WAVE, tanks))));
        assert_eq!((army.men_behind, army.tanks_behind), (7, 0));
    }

    #[test]
    fn losses_are_those_who_came_and_are_gone() {
        let mut army = Army::new(&mut SeededRandom::new(1));
        let attacker = army.groups.iter().position(|group| group.tanks > 0);
        let group = &mut army.groups[attacker.expect("some bring tanks")];
        let tanks = group.tanks;
        group.has_left(MEN_IN_A_WAVE - 10, tanks - 1);
        assert_eq!((army.losses(), army.tanks_destroyed()), (10, 1));
    }

    /// The attackers, by detachment.
    fn detachments(army: &Army) -> Vec<Vec<&Group>> {
        let attackers: Vec<&Group> = army.groups.iter().filter(|group| !group.guards).collect();
        attackers
            .chunks(IN_A_DETACHMENT)
            .map(<[_]>::to_vec)
            .collect()
    }

    /// In minutes after midnight.
    fn sets_out(group: &Group, midnight: u64) -> u64 {
        let Doing::Waiting(until) = group.doing else {
            panic!("it has not set out yet");
        };
        (until - midnight) * 60 / HOUR
    }

    #[test]
    fn three_waves_of_detachments_set_out_side_by_side() {
        for seed in 0..50 {
            let army = Army::new(&mut SeededRandom::new(seed));
            let detachments = detachments(&army);
            assert_eq!(detachments.len(), 10);
            for (number, groups) in detachments.iter().enumerate() {
                let window = match number {
                    0..=3 => 440..=450,
                    4..=6 => 510..=550,
                    _ => 590..=630,
                };
                let middle = groups[1];
                assert!(window.contains(&sets_out(middle, 0)));
                assert!((1_100.0..=6_500.0).contains(&middle.gathers_at.east));
                for (group, beside) in groups.iter().zip([-180.0, 0.0, 180.0]) {
                    assert_eq!(group.doing, middle.doing);
                    assert_eq!(group.gathers_at.east, middle.gathers_at.east + beside);
                    assert_eq!(group.gathers_at.north, middle.gathers_at.north);
                    assert_eq!(group.at.east, group.gathers_at.east);
                    assert!((200.0..=800.0).contains(&group.at.north));
                    assert!(!group.by_night);
                }
            }
        }
    }

    #[test]
    fn a_later_day_moves_old_groups_on_and_may_begin_with_an_attack_by_night() {
        let random = &mut SeededRandom::new(1);
        let mut nights = 0;
        for _ in 0..400 {
            let mut army = Army::new(random);
            let old = army.groups.clone();
            army.new_day(DAY, &Holders::at_first(), random);
            assert!(
                old.iter()
                    .zip(&army.groups)
                    .all(|(was, is)| was.at == is.at)
            );
            assert!(army.groups.len() > old.len());
            for group in &army.groups[old.len()..] {
                assert!((200.0..=800.0).contains(&group.at.north));
            }
            let detachments = detachments(&army);
            assert!(
                detachments[1..]
                    .iter()
                    .flatten()
                    .all(|group| !group.by_night)
            );
            if detachments[0][0].by_night {
                nights += 1;
                assert!((60..=180).contains(&sets_out(detachments[0][0], DAY)));
            }
        }
        assert!((110..=170).contains(&nights), "{nights} of 400");
    }

    #[test]
    fn whoever_went_back_waits_behind_again() {
        let mut army = Army::new(&mut SeededRandom::new(1));
        let (men, tanks) = (army.men_behind, army.tanks_behind);
        let group = &mut army.groups[0];
        (group.men, group.tanks, group.doing) = (10, 2, Doing::Gone);
        army.go_home();
        assert_eq!((army.men_behind, army.tanks_behind), (men + 10, tanks + 2));
        assert!(!army.groups[0].is_there());
    }

    #[test]
    fn only_groups_that_do_not_fight_calm_down() {
        let mut army = Army::new(&mut SeededRandom::new(1));
        army.groups[0].fights = true;
        for group in &mut army.groups {
            group.morale.falls(40.0);
        }
        let before = army.groups[0].morale.left();
        army.rests(HOUR, &Holders::at_first());
        assert_eq!(army.groups[0].morale.left(), before);
        assert!((army.groups[1].morale.left() - before - 10.0).abs() < 0.01);
    }
}
