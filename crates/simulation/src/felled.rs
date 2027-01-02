//! The trees that shells break. Each falls away from the shell, and its trunk stays there beside what is left of it.

use crate::footwork::what_stands_near;
use crate::land::{Lying, LyingKind, Obstacle};
use crate::{Battlefield, Holes, Point, Site, Terrain, Tree};

/// A shell breaks every tree that is this close to its hole, for each metre of the radius of the hole.
const BREAKS_WITHIN: f32 = 1.8;
/// So much of a tree is so thick that it stops bullets and hides men once it lies there.
const THICK: f32 = 0.8;
/// Nothing of a broken tree that counts lies further from where it stood than this, in metres.
const FALLS: f32 = 2.0 * Lying::REACHES;

/// A tree that a shell has broken, and in which direction it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felled {
    pub tree: Tree,
    pub bearing: f32,
}

impl Felled {
    /// What is left standing, and the trunk, unless it was a thin one.
    fn leaves(self) -> impl Iterator<Item = Obstacle> {
        let stood = self.tree.at();
        let [shortest, longest] = Lying::TRUNKS;
        let half = (self.tree.height * THICK / 2.0).clamp(shortest, longest);
        let (sin, cos) = self.bearing.sin_cos();
        let middle = Point {
            east: stood.east + sin * half,
            north: stood.north + cos * half,
        };
        let stump = Lying {
            at: stood,
            kind: LyingKind::Stump,
        };
        let trunk = Lying {
            at: middle,
            kind: LyingKind::Trunk(half, self.bearing),
        };
        let is_thick = self.tree.height >= *Battlefield::TREE_HEIGHTS.start();
        [Some(stump), Some(trunk)]
            .into_iter()
            .filter(move |_| is_thick)
            .flatten()
            .map(Obstacle::Lying)
    }
}

impl Holes {
    /// How this tree was broken, if it was. It was the closest shell that did it.
    fn breaks(&self, tree: Tree) -> Option<Felled> {
        let at = tree.at();
        let close = self.near(at, Self::REACH * BREAKS_WITHIN);
        let close = close.filter(|hole| hole.at.distance(at) < hole.radius * BREAKS_WITHIN);
        let nearest = close.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))?;
        Some(Felled {
            tree,
            bearing: Site::bearing(nearest.at, at),
        })
    }

    /// Every broken tree that stood this close to a place.
    pub fn felled_near(&self, ground: &Terrain, at: Point, within: f32) -> Vec<Felled> {
        let mut all: Vec<Felled> = Vec::new();
        for hole in self.near(at, within + Self::REACH * BREAKS_WITHIN) {
            let around = what_stands_near(ground, hole.at, hole.radius * BREAKS_WITHIN);
            let broken = around.filter_map(|it| self.breaks(it.tree()?));
            let broken: Vec<Felled> = broken
                .filter(|it| it.tree.at().distance(at) <= within && !all.contains(it))
                .collect();
            all.extend(broken);
        }
        all
    }

    /// What stands and lies this close to a place, by its middle, after all of these shells.
    pub(crate) fn what_is_left_near(
        &self,
        ground: &Terrain,
        at: Point,
        within: f32,
    ) -> impl Iterator<Item = Obstacle> {
        let further = FALLS + Self::REACH * BREAKS_WITHIN;
        let fallen = if self.near(at, within + further).next().is_some() {
            self.felled_near(ground, at, within + FALLS)
        } else {
            Vec::new()
        };
        let whole = {
            let broken: Vec<Tree> = fallen.iter().map(|it| it.tree).collect();
            what_stands_near(ground, at, within)
                .filter(move |it| !it.tree().is_some_and(|tree| broken.contains(&tree)))
        };
        let fallen = fallen.into_iter().flat_map(Felled::leaves);
        whole.chain(fallen.filter(move |it| it.at().distance(at) <= within))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Hole, Land};

    /// Shells around a place in the woods.
    fn shelled() -> impl Strategy<Value = (Point, Vec<Hole>)> {
        let at = (1_500.0..5_500.0_f32, 1_500.0..4_500.0_f32);
        let hole = (-25.0..25.0_f32, -25.0..25.0_f32, 1.0..=2.5_f32);
        (at, prop::collection::vec(hole, 0..12)).prop_map(|((east, north), holes)| {
            let hole = |(aside, ahead, radius)| Hole {
                at: Point {
                    east: east + aside,
                    north: north + ahead,
                },
                radius,
            };
            (Point { east, north }, holes.into_iter().map(hole).collect())
        })
    }

    fn trees(all: &[Obstacle]) -> Vec<Tree> {
        all.iter().filter_map(|it| it.tree()).collect()
    }

    proptest! {
        /// Whatever no shell came close to stays as it was, and no tree stands where one did.
        #[test]
        fn shells_break_the_trees_beside_their_holes_and_nothing_else((at, holes) in shelled()) {
            let ground = &Land::summa().ground;
            let all: Holes = holes.iter().copied().collect();
            let before: Vec<Obstacle> = what_stands_near(ground, at, 40.0).collect();
            let after: Vec<Obstacle> = all.what_is_left_near(ground, at, 40.0).collect();
            let left = trees(&after);
            for it in &before {
                let parts = holes.iter().map(|hole| hole.at.distance(it.at()) / hole.radius);
                let part = parts.fold(f32::INFINITY, f32::min);
                let is_left = after.contains(it);
                prop_assert!(is_left || it.tree().is_some() && part < 2.0, "{:?} {}", it, part);
                prop_assert!(!is_left || it.tree().is_none() || part >= 1.5, "{:?} {}", it, part);
            }
            prop_assert!(left.iter().all(|it| trees(&before).contains(it)));
        }

        /// Each thick one leaves a stump and a trunk that begins there and points away from a shell.
        #[test]
        fn a_broken_tree_lies_away_from_the_shell((at, holes) in shelled()) {
            let ground = &Land::summa().ground;
            let all: Holes = holes.iter().copied().collect();
            let before: Vec<Obstacle> = what_stands_near(ground, at, 60.0).collect();
            let after: Vec<Obstacle> = all.what_is_left_near(ground, at, 60.0).collect();
            let fallen = all.felled_near(ground, at, 60.0);
            let thick = fallen.iter().filter(|it| it.tree.height >= *Battlefield::TREE_HEIGHTS.start());
            prop_assert_eq!(after.iter().filter(|it| !before.contains(it)).count(), 2 * thick.clone().count());
            for it in thick {
                let stood = it.tree.at();
                let new = after.iter().filter(|other| !before.contains(other)).filter_map(|it| it.lying());
                let new: Vec<Lying> = new.collect();
                prop_assert!(new.iter().any(|it| it.at == stood && it.kind == LyingKind::Stump));
                let trunk = new.iter().find(|other| matches!(other.kind, LyingKind::Trunk(_, bearing) if bearing == it.bearing));
                let trunk = trunk.expect("it lies there");
                prop_assert!(trunk.nearest_to(stood).0.distance(stood) < 0.01);
                let from_a_shell = |hole: &Hole| {
                    hole.at.distance(stood) < 5.0 && trunk.at.distance(hole.at) > stood.distance(hole.at)
                };
                prop_assert!(holes.iter().any(from_a_shell));
            }
        }

        /// It doesn't matter from where one looks at it.
        #[test]
        fn what_is_left_is_the_same_from_everywhere(
            (at, holes) in shelled(), (aside, ahead) in (-15.0..15.0_f32, -15.0..15.0_f32), within in 1.0..12.0_f32,
        ) {
            let ground = &Land::summa().ground;
            let all: Holes = holes.into_iter().collect();
            let there = Point { east: at.east + aside, north: at.north + ahead };
            let close: Vec<Obstacle> = all.what_is_left_near(ground, there, within).collect();
            let wide = all.what_is_left_near(ground, at, 45.0).filter(|it| it.at().distance(there) <= within);
            let wide: Vec<Obstacle> = wide.collect();
            prop_assert_eq!(close.len(), wide.len());
            prop_assert!(wide.iter().all(|it| close.contains(it)));
        }
    }
}
