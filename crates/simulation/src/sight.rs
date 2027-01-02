//! Who can see whom over the ground. Everyone sees as far as the player does: not through the ground, not through the
//! branches of spruces, and not through boulders and trunks.

use crate::battle::Battle;
use crate::footwork::what_stands_near;
use crate::land::{Lying, Obstacle};
use crate::terrain::Point;
use crate::{Spot, Terrain};

/// How high the eyes of someone who looks out for others are, in metres.
const EYES: f32 = 1.5;
/// Seeing this much of a man's head is enough.
const ENOUGH: f32 = 0.15;
/// The heights of the ground are looked at this far apart.
const STEP: f32 = 2.0;
/// Everyone looks past whatever is this close to themselves, and finds others beside whatever is this close to them.
const LOOKS_PAST: f32 = 1.5;
/// The woods between two places are looked at in circles this far apart.
const CIRCLES: f32 = 10.0;

/// A place, and how high above everything something there is.
pub(crate) type Above = (Point, f32);

impl Terrain {
    /// Whatever stands or lies this close to the straight way between two places.
    pub(crate) fn stands_between(&self, from: Point, to: Point, within: f32) -> Vec<Obstacle> {
        let metres = from.distance(to);
        let count = (metres / CIRCLES).ceil().max(1.0) as usize;
        let half = metres / count as f32 / 2.0;
        let mut all = Vec::new();
        for circle in 0..count {
            let middle = from.towards(to, (circle as f32 + 0.5) / count as f32);
            let there = what_stands_near(self, middle, half + within);
            all.extend(there.filter(|it| {
                let at = it.at();
                let along = along(from, to, at);
                let nearest = from.towards(to, along);
                // Each belongs to one circle only.
                let its_circle = ((along * count as f32) as usize).min(count - 1);
                its_circle == circle && nearest.distance(at) <= within
            }));
        }
        all
    }

    /// Whether nothing hides what is there from eyes that are here, over ground that is so high.
    pub(crate) fn is_seen_from(
        &self,
        ground: impl Fn(Point) -> f32,
        (from, eyes): Above,
        (to, top): Above,
    ) -> bool {
        let metres = from.distance(to);
        if metres <= 2.0 * LOOKS_PAST {
            return true;
        }
        let height = |part: f32| eyes + (top - eyes) * part;
        let hides = |it: &Obstacle| {
            let at = match it {
                Obstacle::Tree(tree) => tree.at(),
                Obstacle::Lying(it) => it.nearest_to(from.towards(to, along(from, to, it.at))).0,
            };
            let part = along(from, to, at);
            let away = from.towards(to, part).distance(at);
            if away > Lying::REACHES
                || !(LOOKS_PAST..=metres - LOOKS_PAST).contains(&(part * metres))
            {
                return false;
            }
            let above = height(part) - self.height(at);
            match it {
                Obstacle::Tree(tree) => away < tree.hides(above),
                Obstacle::Lying(it) => away < it.nearest_to(at).1 && above < it.height(),
            }
        };
        let is_over_the_ground = |step: usize| {
            let part = step as f32 * STEP / metres;
            height(part) > ground(from.towards(to, part))
        };
        !self
            .stands_between(from, to, Lying::REACHES)
            .iter()
            .any(hides)
            && (1..(metres / STEP).ceil() as usize).all(is_over_the_ground)
    }
}

/// How much of the way between two places lies before the point on it that is closest to another.
fn along(from: Point, to: Point, at: Point) -> f32 {
    let (east, north) = (to.east - from.east, to.north - from.north);
    let square = east * east + north * north;
    if square == 0.0 {
        return 0.0;
    }
    let there = (at.east - from.east) * east + (at.north - from.north) * north;
    (there / square).clamp(0.0, 1.0)
}

impl Battle {
    /// Whether someone who looks out for others from this spot sees whoever reaches so high above everything there.
    pub(crate) fn sees(&self, from: Spot, there: Spot, top: f32) -> bool {
        self.sees_from(from, EYES, there, top)
    }

    /// The same from so high above the ground.
    pub(crate) fn sees_from(&self, from: Spot, eyes: f32, there: Spot, top: f32) -> bool {
        self.works.site().is_none_or(|site| {
            let eyes = self.height_of(from) + self.floor(from) + eyes;
            let (here, there, ground) = (
                site.point(from),
                site.point(there),
                self.ground_between(site, from, there),
            );
            site.land()
                .ground
                .is_seen_from(ground, (here, eyes), (there, top - ENOUGH))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::{Battlefield, Land, Tree};

    fn ground() -> &'static Terrain {
        static LAND: LazyLock<Land> = LazyLock::new(Land::summa);
        &LAND.ground
    }

    /// Two places in the country, up to 150 metres apart.
    fn two_places() -> impl Strategy<Value = (Point, Point)> {
        let at = (200..Terrain::WIDTH - 200, 200..Terrain::DEPTH - 200);
        (at, 0.0..6.3_f32, 0.0..150.0_f32).prop_map(|((east, north), bearing, metres)| {
            let from = Point {
                east: east as f32,
                north: north as f32,
            };
            let to = Point {
                east: from.east + bearing.sin() * metres,
                north: from.north + bearing.cos() * metres,
            };
            (from, to)
        })
    }

    fn a_tree() -> impl Strategy<Value = Tree> {
        prop_oneof![Battlefield::TREE_HEIGHTS, Battlefield::YOUNG_HEIGHTS].prop_map(|height| Tree {
            x: 0.0,
            z: 0.0,
            height,
        })
    }

    proptest! {
        #[test]
        fn what_stands_between_two_places_is_all_that_is_close_to_the_way(
            (from, to) in two_places(), within in 0.5..6.0_f32,
        ) {
            let steps = (from.distance(to) * 4.0).ceil().max(1.0);
            let away = |at: Point| {
                let away = (0..=steps as usize).map(|step| from.towards(to, step as f32 / steps).distance(at));
                away.fold(f32::MAX, f32::min)
            };
            let found = ground().stands_between(from, to, within);
            prop_assert!(found.iter().all(|it| away(it.at()) < within + 0.2));
            let middle = from.towards(to, 0.5);
            let around = what_stands_near(ground(), middle, from.distance(to) / 2.0 + within + 1.0);
            for it in around.filter(|it| away(it.at()) < within - 0.01) {
                prop_assert_eq!(found.iter().filter(|other| **other == it).count(), 1, "{:?}", it);
            }
        }

        /// Looked at much more closely: nothing is in the way of someone who is seen, and something is of someone who isn't.
        #[test]
        fn only_the_ground_and_whatever_stands_on_it_hide_someone(
            (from, to) in two_places(), (eyes, top) in (0.3..3.0_f32, 0.3..3.0_f32),
        ) {
            const ROUNDING: f32 = 0.1;
            let eyes = ground().height(from) + eyes;
            let top = ground().height(to) + top;
            let metres = from.distance(to);
            let is_seen = ground().is_seen_from(|at| ground().height(at), (from, eyes), (to, top));
            let around: Vec<Obstacle> =
                what_stands_near(ground(), from.towards(to, 0.5), metres / 2.0 + Lying::REACHES + 1.0).collect();
            // By how much the way is clear at each place on it, and whether it is clear of whatever isn't close to them.
            let steps = (metres * 10.0) as usize;
            let mut is_hidden_for_sure = false;
            let mut may_be_hidden = false;
            for step in 1..steps {
                let part = step as f32 / steps as f32;
                let (at, height) = (from.towards(to, part), eyes + (top - eyes) * part);
                let over = height - ground().height(at);
                may_be_hidden |= over < ROUNDING;
                is_hidden_for_sure |= over < -0.5;
                let off_the_ends = (part * metres).min((1.0 - part) * metres);
                for it in &around {
                    let hides = |margin: f32| match it {
                        Obstacle::Tree(tree) => {
                            let above = height - ground().height(tree.at());
                            let wide = [-margin, 0.0, margin].map(|off| tree.hides(above + off.abs() * off.signum()));
                            let wide = wide.into_iter().fold(0.0, f32::max);
                            wide > 0.0 && tree.at().distance(at) < wide + margin
                        }
                        Obstacle::Lying(lying) => {
                            let (nearest, reach) = lying.nearest_to(at);
                            let above = height - ground().height(nearest);
                            nearest.distance(at) < reach + margin && above < lying.height() + 2.0 * margin
                        }
                    };
                    may_be_hidden |= off_the_ends > LOOKS_PAST - 0.5 - Lying::REACHES && hides(ROUNDING);
                }
            }
            prop_assert!(!is_seen || !is_hidden_for_sure);
            prop_assert!(is_seen || may_be_hidden);
        }

        /// A tree exactly between two places hides one from the other at the height of its branches and its trunk.
        #[test]
        fn nobody_sees_through_the_trunk_of_a_tree(
            (at, _) in two_places(), bearing in 0.0..6.3_f32, (near, far) in (2.0..20.0_f32, 2.0..20.0_f32),
        ) {
            let trees = what_stands_near(ground(), at, 30.0).filter_map(Obstacle::tree);
            for tree in trees.take(3) {
                let beside = |metres: f32| Point {
                    east: tree.at().east + bearing.sin() * metres,
                    north: tree.at().north + bearing.cos() * metres,
                };
                let half_up = ground().height(tree.at()) + tree.height / 2.0;
                let (here, there) = (beside(near), beside(-far));
                prop_assert!(!ground().is_seen_from(|at| ground().height(at), (here, half_up), (there, half_up)));
                // High above it nothing hides them.
                let high = half_up + 100.0;
                prop_assert!(ground().is_seen_from(|at| ground().height(at), (here, high), (there, high)));
            }
        }

        /// The branches of a spruce reach less far the higher they are, and those of a pine leave its trunk bare.
        #[test]
        fn trees_hide_what_is_behind_their_branches(tree in a_tree(), low in 0.0..1.0_f32, high in 0.0..1.0_f32) {
            let (low, high) = (low.min(high), low.max(high));
            let hides = |part: f32| tree.hides(part * tree.height);
            prop_assert!(hides(high) >= tree.half_a_trunk() && hides(high) <= Lying::REACHES);
            prop_assert_eq!([hides(-0.01), hides(1.01)], [0.0, 0.0]);
            if tree.is_a_pine() {
                prop_assert!(Battlefield::TREE_HEIGHTS.contains(&tree.height));
                prop_assert_eq!(hides(low * 0.3), tree.half_a_trunk());
                prop_assert!(hides(0.6) > 2.0 * tree.half_a_trunk());
            } else {
                prop_assert!(hides(low) >= hides(high));
                prop_assert!(hides(0.0) > 2.0 * tree.half_a_trunk());
            }
        }
    }
}
