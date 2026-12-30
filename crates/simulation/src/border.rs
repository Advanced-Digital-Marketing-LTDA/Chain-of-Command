//! What happens at the border between two Sectors: those who see each other across it, and Soviets who
//! go over to the other side.

use serde::{Deserialize, Serialize};

use crate::army::Army;
use crate::bearings::Bearings;
use crate::commander::targets;
use crate::soviets::Doing;
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::{Group, Land, Place, Sector, Terrain, Unit};

/// Soviets who attack go for whichever Finns are nearest, in this Sector or the next, if they are this
/// close. In metres.
const GOES_FOR: f32 = 1_000.0;
/// Others have to be this much closer before they change over, so that nobody goes back and forth.
const WORTH_A_CHANGE: f32 = 200.0;
/// Whoever finds nobody belongs to the Sector whose ground they are on, once they are this far into it.
const INTO_IT: f32 = 100.0;
/// Whoever is this close to the player stays in the player's Sector, where every man of theirs is real.
const CLOSE_TO_THE_PLAYER: f32 = 1_300.0;
/// Groups from another Sector keep to themselves in a new one: their detachments are numbered from here.
const DETACHMENTS_FROM_ELSEWHERE: usize = 1_000;

/// Everyone on the known ground of the neighbours, as they were when the Sectors last met.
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

/// Whether a group that is here belongs to a neighbour, whose ground lies by these bearings. The Finns of
/// both are given by where they are on the Sector's own map.
fn belongs_there(from: Point, own: &[Prey], bearings: Bearings, theirs: &[Prey]) -> bool {
    match (draw(from, own), draw(from, theirs)) {
        (Some(own), Some(theirs)) => theirs < own - WORTH_A_CHANGE,
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (None, None) => {
            let there = bearings.there(from);
            Terrain::inside(from).distance(from) >= INTO_IT && Terrain::inside(there) == there
        }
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
        let its = &mut self.groups[group];
        (its.men, its.tanks, its.doing) = (0, 0, Doing::Gone);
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

    /// The groups that belong to a neighbour now, if their Finns are these.
    pub(crate) fn who_goes_over(
        &self,
        own: &[Prey],
        bearings: Bearings,
        theirs: &[Prey],
    ) -> Vec<usize> {
        let theirs = theirs.iter().map(|prey| Prey {
            at: bearings.here(prey.at),
            ..*prey
        });
        let theirs: Vec<Prey> = theirs.collect();
        let groups = self.army.groups.iter().enumerate();
        let going = groups.filter(|(_, group)| {
            group.can_change_over() && belongs_there(group.at, own, bearings, &theirs)
        });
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

    /// A group comes over from the Sector with this number, whose ground lies by these bearings, and goes
    /// for whatever its new commander wants most. There, this event was the last of it.
    pub(crate) fn comes_over(
        &mut self,
        from: usize,
        bearings: Bearings,
        (group, left): (Group, EventId),
    ) {
        let mut group = group.on_the_map_of(self.land, |at| bearings.here(at));
        group.detachment += DETACHMENTS_FROM_ELSEWHERE * (from + 1);
        group.gaps.clear();
        let wanted = targets(&self.holders);
        let away = |place: Place| Point::from(place).distance(group.at);
        let nearest = wanted
            .iter()
            .filter(|target| target.is_major)
            .min_by(|a, b| away(a.place).total_cmp(&away(b.place)));
        let target = nearest.expect("the Finns still hold something").place;
        group.defends(target);
        self.army.takes_in(group);
        self.someone_new_is_there(What::ComesOver {
            from,
            because: left,
        });
    }

    /// Everyone whom a neighbour knows of here, on the map of that neighbour. This Sector lies by these
    /// bearings on it.
    pub(crate) fn known_to(&self, land: Land, bearings: Bearings, beyond: &mut Beyond) {
        let knows = |at: &Point| land.ground.within(*at) == *at;
        let platoons = self.units.iter().flat_map(Unit::platoons);
        let finns = platoons.filter(|platoon| platoon.men > 0 && !platoon.flees);
        let finns = finns.map(|platoon| (bearings.here(platoon.at), platoon.men));
        beyond.finns.extend(finns.filter(|(at, _)| knows(at)));
        let groups = self.army.groups.iter().filter(|group| group.is_there());
        let near = groups.filter(|group| knows(&bearings.here(group.at)));
        let soviets = near.map(|group| group.on_the_map_of(land, |at| bearings.here(at)));
        beyond.soviets.extend(soviets);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Side;
    use crate::army::Army;

    const TO_THE_EAST: Bearings = Bearings {
        east: Terrain::WIDTH,
        north: 0,
        turned: 0,
    };
    const TO_THE_WEST: Bearings = Bearings {
        east: -Terrain::WIDTH,
        north: 0,
        turned: 0,
    };

    fn at(east: f32) -> Point {
        Point {
            east,
            north: 2_500.0,
        }
    }

    fn finns(east: f32) -> Prey {
        Prey {
            at: at(east),
            by_the_player: false,
        }
    }

    fn player(east: f32) -> Prey {
        Prey {
            by_the_player: true,
            ..finns(east)
        }
    }

    #[test]
    fn soviets_belong_where_the_nearest_finns_are() {
        let border = Terrain::WIDTH as f32;
        let goes = |from, own: &[Prey], theirs: &[Prey]| {
            belongs_there(at(border + from), own, TO_THE_EAST, theirs)
        };
        let (here, there) = (finns(border - 600.0), finns(border + 600.0));
        assert!(goes(0.0, &[], &[there]) && !goes(0.0, &[here], &[]));
        // Only if they are much closer.
        assert!(!goes(0.0, &[here], &[there]) && !goes(90.0, &[here], &[there]));
        assert!(goes(110.0, &[here], &[there]));
        // Whoever is further away than a kilometre draws nobody.
        assert!(goes(-300.0, &[], &[there]) && !goes(-500.0, &[], &[there]));
        // Then the ground counts, but not yet at its edge.
        assert!(!goes(50.0, &[], &[]) && goes(150.0, &[], &[]) && !goes(-50.0, &[], &[]));
    }

    #[test]
    fn soviets_close_to_the_player_belong_to_the_players_sector() {
        let border = Terrain::WIDTH as f32;
        let goes = |own: &[Prey], theirs: &[Prey]| {
            belongs_there(at(border + 500.0), own, TO_THE_EAST, theirs)
        };
        let next_to_them = finns(border + 510.0);
        assert!(!goes(&[player(border - 700.0)], &[next_to_them]));
        assert!(goes(&[player(border - 900.0)], &[next_to_them]));
        let before_them = finns(border + 490.0);
        assert!(goes(&[before_them], &[player(border + 1_700.0)]));
        assert!(!goes(&[before_them], &[player(border + 1_900.0)]));
    }

    proptest! {
        #[test]
        fn nobody_goes_back_and_forth(
            from in 6_000.0_f32..8_000.0,
            own in prop::collection::vec(5_000.0_f32..9_000.0, 0..3),
            theirs in prop::collection::vec(5_000.0_f32..9_000.0, 0..3),
        ) {
            let map = |all: &[f32], by: f32| all.iter().map(|it| finns(it - by)).collect::<Vec<_>>();
            let wide = Terrain::WIDTH as f32;
            let goes = belongs_there(at(from), &map(&own, 0.0), TO_THE_EAST, &map(&theirs, 0.0));
            let goes_back =
                belongs_there(at(from - wide), &map(&theirs, wide), TO_THE_WEST, &map(&own, wide));
            prop_assert!(!(goes && goes_back));
        }
    }

    #[test]
    fn a_group_keeps_its_men_when_it_changes_over() {
        let land = Land::summa().beside(&[(TO_THE_EAST, Land::summa())]);
        let mut from = Sector::at(land, 1);
        let mut to = Sector::at(Land::summa().beside(&[(TO_THE_WEST, Land::summa())]), 2);
        let group = (0..from.army.groups.len())
            .find(|it| from.army.groups[*it].tanks > 0)
            .expect("some have tanks");
        from.army.groups[group].at = at(Terrain::WIDTH as f32 + 200.0);
        let count = |sector: &Sector| {
            let groups = sector.army.groups.iter();
            groups.fold((0, 0), |sum, it| (sum.0 + it.men, sum.1 + it.tanks))
        };
        let came = |army: &Army| (army.men_came, army.tanks_came);
        let before = (count(&from), count(&to), came(&from.army), came(&to.army));
        let (men, tanks) = (from.army.groups[group].men, from.army.groups[group].tanks);

        let gone = from.goes_over(group, 1);
        let left = gone.1;
        to.comes_over(0, TO_THE_WEST, gone);

        let less = |(a, b): (usize, usize)| (a - men, b - tanks);
        let more = |(a, b): (usize, usize)| (a + men, b + tanks);
        assert_eq!(count(&from), less(before.0));
        assert_eq!(count(&to), more(before.1));
        assert_eq!(came(&from.army), less(before.2));
        assert_eq!(came(&to.army), more(before.3));
        assert!(!from.army.groups[group].is_there());
        let new = to.army.groups.last().unwrap();
        assert!(new.at.distance(at(200.0)) < 1.0, "{:?}", new.at);
        // It goes for something that the Finns hold there.
        let place = new.aim.target;
        let points = to.land.setting().points.iter();
        let point = points.clone().find(|it| it.place == place);
        assert_eq!(point.expect("it is a point").belongs_to, Side::Finns);

        let what = |sector: &Sector, wanted: fn(What) -> bool| {
            let found = sector.trace().all().rev().find(|(_, it)| wanted(it.what));
            found
                .map(|(id, it)| (id, it.what, it.causes.len()))
                .unwrap()
        };
        let went = what(&from, |it| matches!(it, What::GoesOver(_)));
        assert_eq!((went.0, went.1), (left, What::GoesOver(1)));
        assert!(went.2 > 0);
        let came = what(&to, |it| matches!(it, What::ComesOver { .. }));
        let known = What::ComesOver {
            from: 0,
            because: left,
        };
        assert_eq!(came.1, known);
        assert!(came.2 > 0);
    }

    #[test]
    fn whoever_fights_or_waits_stays() {
        let mut sector = Sector::at(Land::summa(), 3);
        let group = &mut sector.army.groups[0];
        (group.doing, group.fights, group.is_busy) = (Doing::Attacking, false, false);
        assert!(group.can_change_over());
        for change in [
            |it: &mut Group| it.fights = true,
            |it: &mut Group| it.is_busy = true,
            |it: &mut Group| it.doing = Doing::Waiting(0),
            |it: &mut Group| it.men = 0,
        ] {
            let mut other = group.clone();
            other.tanks = 0;
            change(&mut other);
            assert!(!other.can_change_over());
        }
    }

    #[test]
    fn neighbours_know_only_those_close_to_their_border() {
        let mut sector = Sector::at(Land::summa(), 4);
        sector.army.groups[0].at = at(6_900.0);
        sector.army.groups[1].at = at(4_000.0);
        for unit in &mut sector.units {
            for platoon in &mut unit.platoons {
                platoon.at = at(3_000.0);
            }
        }
        sector.units[0].platoons[0].at = at(5_100.0);
        let land = Land::summa().beside(&[(TO_THE_WEST, Land::summa())]);
        let mut beyond = Beyond::default();
        sector.known_to(land, TO_THE_WEST, &mut beyond);
        let men = sector.units[0].platoons[0].men;
        assert_eq!(beyond.finns, [(at(-1_900.0), men)]);
        let places: Vec<Point> = beyond.soviets.iter().map(|it| it.at).collect();
        assert!(places.contains(&at(-100.0)) && !places.contains(&at(-3_000.0)));
    }
}
