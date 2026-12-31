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

    /// The groups that belong to another Sector now, if its Finns are these.
    pub(crate) fn who_goes_over(&self, own: &[Prey], theirs: &[Prey]) -> Vec<usize> {
        let Some(there) = Area::around(theirs.iter().map(|prey| prey.at)) else {
            return Vec::new();
        };
        let groups = self.army.groups.iter().enumerate();
        let near = groups.filter(|(_, group)| there.is_near(group.at, GOES_FOR));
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
        let wanted = targets(&self.holders);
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

