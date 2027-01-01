//! What happens where two Sectors meet: those who see each other, and Soviets who go over to the other one.

use serde::{Deserialize, Serialize};

use crate::army::Army;
use crate::commander::targets;
use crate::soviets::Doing;
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::{Group, Place, Sector, Unit};

/// Soviets who attack go for whichever Finns are nearest, in this Sector or the next, if they are this
/// close. In metres.
const GOES_FOR: f32 = 1_000.0;
/// Others have to be this much closer before they change over, so that nobody goes back and forth.
const WORTH_A_CHANGE: f32 = 200.0;
/// A Sector knows everyone of the others who is this close to its own men or its own enemies.
const KNOWS_WITHIN: f32 = 2_000.0;
/// Whoever is this close to the player stays in the player's Sector, where every man of theirs is real.
const CLOSE_TO_THE_PLAYER: f32 = 1_300.0;
/// Groups from another Sector keep to themselves in a new one: their detachments are numbered from here.
const DETACHMENTS_FROM_ELSEWHERE: usize = 1_000;

/// Everyone of other Sectors who is close, as they were when the Sectors last met.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Beyond {
    /// Where platoons are, and how many men they have.
    pub finns: Vec<(Point, usize)>,
    pub soviets: Vec<Group>,
}

/// Finns whom Soviets can go for, and whether the player leads them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Prey {
    pub at: Point,
    by_the_player: bool,
}

/// How strongly Finns draw a group here: how far they are, if that is close enough.
fn draw(from: Point, finns: &[Prey]) -> Option<f32> {
    let away = finns.iter().filter_map(|finns| {
        let away = finns.at.distance(from);
        if finns.by_the_player && away <= CLOSE_TO_THE_PLAYER {
            Some(f32::NEG_INFINITY)
        } else {
            (away <= GOES_FOR).then_some(away)
        }
    });
    away.min_by(f32::total_cmp)
}

/// Whether a group that is here belongs to another Sector, by the Finns of both.
fn belongs_there(from: Point, own: &[Prey], theirs: &[Prey]) -> bool {
    let Some(theirs) = draw(from, theirs) else {
        return false;
    };
    draw(from, own).is_none_or(|own| theirs < own - WORTH_A_CHANGE)
}

/// A rectangle around some points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    from: Point,
    to: Point,
}

impl Area {
    fn around(points: impl Iterator<Item = Point>) -> Option<Self> {
        points
            .map(|at| Self { from: at, to: at })
            .reduce(|all, it| Self {
                from: Point {
                    east: all.from.east.min(it.from.east),
                    north: all.from.north.min(it.from.north),
                },
                to: Point {
                    east: all.to.east.max(it.to.east),
                    north: all.to.north.max(it.to.north),
                },
            })
    }

    fn is_near(self, at: Point, within: f32) -> bool {
        let is_in = |from: f32, it: f32, to: f32| (from - within..=to + within).contains(&it);
        is_in(self.from.east, at.east, self.to.east)
            && is_in(self.from.north, at.north, self.to.north)
    }
}

impl Group {
    /// Whether it can go over to another Sector now.
    fn can_change_over(&self) -> bool {
        self.doing == Doing::Attacking && self.is_there() && !self.fights && !self.is_busy
    }
}

impl Army {
    /// This group doesn't belong to them any more.
    fn lets_go(&mut self, group: usize) -> Group {
        let gone = self.groups[group].clone();
        self.groups[group].is_left_behind();
        self.men_came -= gone.men;
        self.tanks_came -= gone.tanks;
        gone
    }

    fn takes_in(&mut self, group: Group) {
        self.men_came += group.men;
        self.tanks_came += group.tanks;
        self.groups.push(group);
    }
}

impl Sector {
    /// The Finns of this Sector whom Soviets can go for.
    pub(crate) fn prey(&self) -> Vec<Prey> {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let standing = platoons.filter(|platoon| platoon.men > 0 && !platoon.gets_away());
        let prey = standing.map(|platoon| Prey {
            at: platoon.at,
            by_the_player: platoon.by_hand,
        });
        prey.collect()
    }

    /// The groups that belong to another Sector now, if its Finns are these.
    pub(crate) fn who_goes_over(&self, own: &[Prey], theirs: &[Prey]) -> Vec<usize> {
        let Some(there) = Area::around(theirs.iter().map(|prey| prey.at)) else {
            return Vec::new();
        };
        let groups = self.army.groups.iter().enumerate();
        let near = groups.filter(|(_, group)| there.is_near(group.at, CLOSE_TO_THE_PLAYER));
        let going = near
            .filter(|(_, group)| group.can_change_over() && belongs_there(group.at, own, theirs));
        going.map(|(number, _)| number).collect()
    }

    /// A group goes over to the Sector with this number.
    pub(crate) fn goes_over(&mut self, group: usize, to: usize) -> (Group, EventId) {
        let soviets = Who::Soviets(group);
        let because = self.trace.why(Thing::Post(soviets));
        let id = self.happens(soviets, What::GoesOver(to), because);
        let gone = self.army.lets_go(group);
        self.group_fares(group, &[id]);
        (gone, id)
    }

    /// A group comes over from the Sector with this number, and goes for the nearest place that its new
    /// commander wants. There, this event was the last of it.
    pub(crate) fn comes_over(&mut self, from: usize, (group, left): (Group, EventId)) {
        let mut group = group.in_the_sector(self.land);
        group.detachment += DETACHMENTS_FROM_ELSEWHERE * (from + 1);
        group.gaps.clear();
        // Those who would go on to a place beyond the Sector at once came past the next Finns there and back.
        let wanted = targets(&self.holders, None);
        let away = |place: Place| Point::from(place).distance(group.at);
        let nearest = wanted
            .iter()
            .min_by(|a, b| away(a.place).total_cmp(&away(b.place)));
        // Where nothing is left to take, it stays with the Finns whom it came for.
        let target = nearest.map_or(group.at.into(), |target| target.place);
        group.defends(target, self.steps());
        self.army.takes_in(group);
        self.someone_new_is_there(What::ComesOver {
            from,
            because: left,
        });
    }

    /// Where everyone of this Sector is.
    pub(crate) fn area(&self) -> Option<Area> {
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let finns = platoons.filter(|platoon| platoon.men > 0);
        let groups = self.army.groups.iter().filter(|group| group.is_there());
        Area::around(
            finns
                .map(|platoon| platoon.at)
                .chain(groups.map(|group| group.at)),
        )
    }

    /// Everyone here whom a Sector knows of whose people are in this area.
    pub(crate) fn known_to(&self, theirs: Area, beyond: &mut Beyond) {
        let knows = |at: Point| theirs.is_near(at, KNOWS_WITHIN);
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let finns = platoons.filter(|platoon| platoon.men > 0 && !platoon.flees);
        let finns = finns.map(|platoon| (platoon.at, platoon.men));
        beyond.finns.extend(finns.filter(|(at, _)| knows(*at)));
        let groups = self.army.groups.iter().filter(|group| group.is_there());
        let near = groups.filter(|group| knows(group.at));
        beyond.soviets.extend(near.cloned());
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Land, Side};

    fn somewhere() -> impl Strategy<Value = Point> {
        (-2_000.0f32..2_000.0, -2_000.0f32..2_000.0).prop_map(|(east, north)| Point { east, north })
    }

    fn finns() -> impl Strategy<Value = Vec<Prey>> {
        let one = (somewhere(), prop::bool::weighted(0.1));
        let one = one.prop_map(|(at, by_the_player)| Prey { at, by_the_player });
        prop::collection::vec(one, 0..4)
    }

    /// The men and tanks on the map, and how many have ever come.
    fn counts(sector: &Sector) -> [usize; 4] {
        let groups = &sector.army.groups;
        [
            groups.iter().map(|it| it.men).sum(),
            groups.iter().map(|it| it.tanks).sum(),
            sector.army.men_came,
            sector.army.tanks_came,
        ]
    }

    proptest! {
        #[test]
        fn nobody_goes_back_and_forth(from in somewhere(), own in finns(), theirs in finns()) {
            // Only one platoon is the player's.
            prop_assume!(own.iter().chain(&theirs).filter(|it| it.by_the_player).count() <= 1);
            let goes = belongs_there(from, &own, &theirs);
            prop_assert!(!goes || !belongs_there(from, &theirs, &own));
            // Nobody goes where no Finns are.
            prop_assert!(!belongs_there(from, &own, &[]));
        }

        #[test]
        fn finns_draw_soviets_to_their_own_sector(
            from in somewhere(), own in finns(), theirs in finns(), new in finns(),
        ) {
            let with = |some: &[Prey]| [some, &new].concat();
            let goes = belongs_there(from, &own, &theirs);
            prop_assert!(!goes || belongs_there(from, &own, &with(&theirs)));
            prop_assert!(goes || !belongs_there(from, &with(&own), &theirs));
        }

        #[test]
        fn soviets_close_to_the_player_stay_with_them(
            from in somewhere(), own in finns(), theirs in finns(), player in somewhere(),
        ) {
            let player = Prey { at: player, by_the_player: true };
            let ai = |some: &[Prey]| -> Vec<Prey> {
                some.iter().map(|it| Prey { by_the_player: false, ..*it }).collect()
            };
            let (own, theirs) = (ai(&own), ai(&theirs));
            let is_close = player.at.distance(from) <= CLOSE_TO_THE_PLAYER;
            let with = |some: &[Prey]| [some, &[player]].concat();
            prop_assert!(!is_close || !belongs_there(from, &with(&own), &theirs));
            prop_assert!(!is_close || belongs_there(from, &own, &with(&theirs)));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        #[test]
        fn a_group_keeps_its_men_when_it_goes_over(
            seed: u64, group in any::<prop::sample::Index>(), number in 0..8_usize,
        ) {
            let mut from = Sector::at(Land::summa(), seed);
            let mut to = Sector::at(Land::summa(), seed.wrapping_add(1));
            let group = group.index(from.army.groups.len());
            let (men, tanks) = (from.army.groups[group].men, from.army.groups[group].tanks);
            let at = from.army.groups[group].at;
            let before = (counts(&from), counts(&to));

            let gone = from.goes_over(group, number);
            let left = gone.1;
            to.comes_over(number, gone);

            let moved = [men, tanks, men, tanks];
            for (index, moved) in moved.into_iter().enumerate() {
                prop_assert_eq!(counts(&from)[index], before.0[index] - moved);
                prop_assert_eq!(counts(&to)[index], before.1[index] + moved);
            }
            prop_assert!(!from.army.groups[group].is_there());
            let new = to.army.groups.last().unwrap();
            prop_assert_eq!(new.at, at);
            // It goes for something that the Finns hold there.
            prop_assert_eq!(to.holders.holder_at(new.aim.target.into()), Side::Finns);
            // Both sides of the border know why.
            let last = |sector: &Sector, wanted: What| {
                let mut all = sector.trace().all();
                all.any(|(_, it)| it.what == wanted && !it.causes.is_empty())
            };
            prop_assert!(last(&from, What::GoesOver(number)));
            let came = What::ComesOver { from: number, because: left };
            prop_assert!(last(&to, came));
        }

        /// Whoever comes where nothing is left to take stays with the Finns there, wherever its army goes on to.
        #[test]
        fn a_group_stays_where_it_came_over_if_nothing_is_left_to_take(
            seed: u64, group in any::<prop::sample::Index>(), further in prop::option::of((0..6_000, 0..5_000)),
            is_left: bool,
        ) {
            let mut from = Sector::at(Land::summa(), seed);
            let mut to = Sector::at(Land::summa(), seed.wrapping_add(1));
            to.army.further = further.map(|(east, north)| Place { east, north });
            if !is_left {
                to.holders.are_known_from(|_| Side::Soviets);
            }
            let group = group.index(from.army.groups.len());
            let at = from.army.groups[group].at;
            let gone = from.goes_over(group, 0);
            to.comes_over(1, gone);
            let target = to.army.groups.last().unwrap().aim.target;
            let is_a_place = to.holders.each().any(|(point, side)| point.place == target && side == Side::Finns);
            prop_assert_eq!(is_a_place, is_left);
            prop_assert!(is_left || target == Place::from(at));
        }

        #[test]
        fn only_those_who_attack_and_have_nothing_else_to_do_go_over(
            seed: u64, which in any::<prop::sample::Index>(), holds in 0..5_usize,
        ) {
            let mut sector = Sector::at(Land::summa(), seed);
            let index = which.index(sector.army.groups.len());
            let group = &mut sector.army.groups[index];
            (group.doing, group.fights, group.is_busy) = (Doing::Attacking, false, false);
            let theirs = [Prey { at: group.at, by_the_player: false }];
            match holds {
                1 => group.fights = true,
                2 => group.is_busy = true,
                3 => group.doing = Doing::Waiting(0),
                4 => (group.men, group.tanks) = (0, 0),
                _ => {}
            }
            let goes = sector.who_goes_over(&[], &theirs).contains(&index);
            prop_assert_eq!(goes, holds == 0);
        }

        #[test]
        fn everyone_goes_over_who_belongs_there(
            seed: u64, which in any::<prop::sample::Index>(), away in somewhere(), own in finns(),
            by_the_player: bool,
        ) {
            let mut sector = Sector::at(Land::summa(), seed);
            let index = which.index(sector.army.groups.len());
            let group = &mut sector.army.groups[index];
            (group.doing, group.fights, group.is_busy) = (Doing::Attacking, false, false);
            let at = group.at;
            let from_the_group = |by: Point| Point {
                east: at.east + by.east,
                north: at.north + by.north,
            };
            let theirs = [Prey { at: from_the_group(away), by_the_player }];
            let own: Vec<Prey> = own
                .iter()
                .map(|it| Prey { at: from_the_group(it.at), by_the_player: false })
                .collect();
            let goes = sector.who_goes_over(&own, &theirs).contains(&index);
            prop_assert_eq!(goes, belongs_there(at, &own, &theirs));
        }

        #[test]
        fn a_sector_knows_everyone_who_is_close_to_its_people(
            seed: u64, one in somewhere(), other in somewhere(),
        ) {
            let mut sector = Sector::at(Land::summa(), seed);
            let middle = Point { east: 3_000.0, north: 2_500.0 };
            let there = |at: Point| Point {
                east: middle.east + at.east,
                north: middle.north + at.north,
            };
            let area = Area::around([there(one), there(other)].into_iter()).unwrap();
            sector.army.groups[0].at = there(one);
            let mut beyond = Beyond::default();
            sector.known_to(area, &mut beyond);
            let is_close = |at: Point| {
                let (east, north) = (
                    at.east.clamp(area.from.east, area.to.east),
                    at.north.clamp(area.from.north, area.to.north),
                );
                (at.east - east).abs() <= KNOWS_WITHIN && (at.north - north).abs() <= KNOWS_WITHIN
            };
            let platoons = sector.units.iter().flat_map(Unit::platoons);
            let finns = platoons.filter(|it| it.men > 0 && is_close(it.at)).count();
            prop_assert_eq!(beyond.finns.len(), finns);
            let groups = sector.army.groups.iter();
            let soviets = groups.filter(|it| it.is_there() && is_close(it.at)).count();
            prop_assert_eq!(beyond.soviets.len(), soviets);
            prop_assert!(soviets > 0);
        }
    }
}
