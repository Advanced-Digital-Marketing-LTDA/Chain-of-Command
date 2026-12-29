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
