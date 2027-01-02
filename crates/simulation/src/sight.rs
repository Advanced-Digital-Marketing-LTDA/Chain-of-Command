//! Who can see whom over the ground. Everyone sees as far as the player does: not through the ground, not through the
//! branches of spruces, and not through boulders and trunks.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Mutex;

use crate::battle::{Battle, Fighter};
use crate::footwork::height_from_afar;
use crate::land::{Lying, Obstacle};
use crate::terrain::Point;
use crate::{Holes, Site, Spot, Terrain};

/// How high the eyes of someone on his feet are, in metres.
const EYES: f32 = 1.5;
/// How far below the top of his head a man's eyes are, in metres.
const BELOW_THE_TOP: f32 = 0.2;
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
    pub(crate) fn stands_between(
        &self,
        holes: &Holes,
        (from, to): (Point, Point),
        within: f32,
    ) -> Vec<Obstacle> {
        let metres = from.distance(to);
        let count = (metres / CIRCLES).ceil().max(1.0) as usize;
        let half = metres / count as f32 / 2.0;
        let mut all = Vec::new();
        for circle in 0..count {
            let middle = from.towards(to, (circle as f32 + 0.5) / count as f32);
            let there = holes.what_is_left_near(self, middle, half + within);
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
        (ground, holes): (impl Fn(Point) -> f32, &Holes),
        (from, eyes): Above,
        (to, top): Above,
    ) -> bool {
        let metres = from.distance(to);
        if metres <= 2.0 * LOOKS_PAST {
            return true;
        }
        let height = |metre: f32| eyes + (top - eyes) * metre / metres;
        let hides = |it: Obstacle| {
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
            let above = height(part * metres) - ground(at);
            match it {
                Obstacle::Tree(tree) => away < tree.hides(above),
                Obstacle::Lying(it) => away < it.nearest_to(at).1 && above < it.height(),
            }
        };
        // From the one who looks on, because most are hidden by what is close to him.
        let circles = (metres / CIRCLES).ceil() as usize;
        let wide = metres / circles as f32;
        let is_open = |circle: usize| {
            let begins = circle as f32 * wide;
            let middle = from.towards(to, (begins + wide / 2.0) / metres);
            let steps = (begins / STEP).ceil().max(1.0) as usize..;
            let mut steps = steps
                .map(|step| step as f32 * STEP)
                .take_while(|metre| *metre < (begins + wide).min(metres));
            steps.all(|metre| height(metre) > ground(from.towards(to, metre / metres)))
                && !holes
                    .what_is_left_near(self, middle, (wide / 2.0).hypot(Lying::REACHES))
                    .any(hides)
        };
        (0..circles).all(is_open)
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

/// Someone who can be seen: where he is, how far he reaches up from where he stands, and how far that is above the
/// ground, if that is known.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shown {
    pub spot: Spot,
    pub tall: f32,
    pub stands_at: Option<f32>,
}

/// Where someone looks from, how high above where he stands, and how far that is above the ground, if that is known.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Eyes {
    pub spot: Spot,
    pub high: f32,
    pub stands_at: Option<f32>,
}

/// Someone on his feet.
impl From<Spot> for Eyes {
    fn from(spot: Spot) -> Self {
        Self {
            spot,
            high: EYES,
            stands_at: None,
        }
    }
}

/// From where to where someone looks, in whole metres on the map, and for both how high and where
/// they stand, in so many parts of a metre.
type Look = ([i32; 4], [i8; 4]);
const PARTS: f32 = 8.0;

/// Who sees whom. Men look for each other all the time and rarely move far, so what was found out once is kept for
/// everyone who looks from there. It is only ever a shorter way to the same answer.
#[derive(Debug, Default)]
pub(crate) struct Sights(Mutex<Known>);

#[derive(Debug, Default)]
struct Known {
    /// How many trenches had been dug, and the mark of the holes.
    dug: usize,
    holes: u64,
    seen: HashMap<Look, bool, BuildHasherDefault<Mixes>>,
}

/// No more than this is kept.
const KEPT: usize = 50_000;

impl Clone for Sights {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Sights {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Mixes a few small numbers, which is enough here and much quicker than what maps do by themselves.
#[derive(Debug, Default)]
struct Mixes(u64);

impl Hasher for Mixes {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }

    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut all = [0; 8];
            all[..part.len()].copy_from_slice(part);
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(all))
                .wrapping_mul(0x517C_C1B7_2722_0A95);
        }
    }
}

impl Battle {
    /// Whoever keeps low sees less, just as he is seen less.
    pub(crate) fn eyes_of(&self, man: &Fighter) -> Eyes {
        Eyes {
            spot: man.spot,
            high: self.shows(man).tall - BELOW_THE_TOP,
            stands_at: self.in_his_own_hole(man.spot),
        }
    }

    /// Whether someone who looks from there sees somebody.
    pub(crate) fn sees(&self, from: impl Into<Eyes>, whom: Shown) -> bool {
        let Eyes {
            spot: from,
            high,
            stands_at,
        } = from.into();
        let Some(site) = self.works.site() else {
            return true;
        };
        let metre = |spot: Spot| {
            let at = site.point(spot);
            [at.east.round() as i32, at.north.round() as i32]
        };
        let parts = |metres: f32| (metres * PARTS).round() as i8;
        let ([east, north], [to_east, to_north]) = (metre(from), metre(whom.spot));
        let stands = |at: Option<f32>| at.map_or(i8::MIN, parts);
        let look = (
            [east, north, to_east, to_north],
            [
                parts(high),
                stands(stands_at),
                parts(whom.tall),
                stands(whom.stands_at),
            ],
        );
        let mut known = self.sights.0.lock().expect("nobody stops while he looks");
        if known.dug != self.works.dug.len() || known.holes != self.holes.mark() {
            *known = Known {
                dug: self.works.dug.len(),
                holes: self.holes.mark(),
                seen: HashMap::default(),
            };
        }
        if known.seen.len() >= KEPT {
            known.seen.clear();
        }
        *known
            .seen
            .entry(look)
            .or_insert_with(|| self.looks(site, look))
    }

    fn looks(
        &self,
        site: &Site,
        ([east, north, to_east, to_north], [eyes, looks_at, tall, stands_at]): Look,
    ) -> bool {
        let place = |east: i32, north: i32| Point {
            east: east as f32,
            north: north as f32,
        };
        let metres = |parts: i8| f32::from(parts) / PARTS;
        let (from, to) = (place(east, north), place(to_east, to_north));
        let land = site.land();
        let ground = |at: Point| height_from_afar(&land.ground, at) + self.holes.rise(at);
        let floor = |at: Point, stands_at: i8| {
            let above = if stands_at == i8::MIN {
                self.floor_without_foxholes(site.spot(at))
            } else {
                metres(stands_at)
            };
            height_from_afar(&land.ground, at) + above
        };
        let top = floor(to, stands_at) + metres(tall) - ENOUGH;
        land.ground.is_seen_from(
            (ground, &self.holes),
            (from, floor(from, looks_at) + metres(eyes)),
            (to, top),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::aim::tests::alone;
    use crate::footwork::what_stands_near;
    use crate::{Battlefield, Hole, Land, Tree, Works};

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
            let found = ground().stands_between(&Holes::default(), (from, to), within);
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
            let is_seen = ground().is_seen_from((|at| ground().height(at), &Holes::default()), (from, eyes), (to, top));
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
                prop_assert!(!ground().is_seen_from((|at| ground().height(at), &Holes::default()), (here, half_up), (there, half_up)));
                // High above it nothing hides them.
                let high = half_up + 100.0;
                prop_assert!(ground().is_seen_from((|at| ground().height(at), &Holes::default()), (here, high), (there, high)));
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

        /// Whoever has looked around for long sees the same as someone who has just come, also after a shell has left
        /// a hole. Nobody is seen through the ground.
        #[test]
        fn what_was_found_out_before_is_still_true(
            (from, to) in two_places(),
            looks in prop::collection::vec(((-40.0..40.0_f32, -40.0..40.0_f32), 0.3..1.8_f32), 1..12),
            radius in 1.0..=2.5_f32,
        ) {
            let mut battle = alone();
            let site = Site::in_the_country(Land::summa(), from, 0.0);
            battle.works = Works::on(site);
            let there = site.spot(to);
            let whoever = looks.iter().map(|((x, z), tall)| Shown {
                spot: Spot::new(there.x + x, there.z + z),
                tall: *tall,
                stands_at: None,
            });
            let whoever: Vec<Shown> = whoever.collect();
            let here = Spot::new(0.0, 0.0);
            let all = |battle: &Battle| whoever.iter().map(|it| battle.sees(here, *it)).collect::<Vec<_>>();
            let first = all(&battle);
            prop_assert_eq!(&all(&battle), &first);
            prop_assert_eq!(&all(&battle.clone()), &first);
            let hole = Hole { at: site.point(whoever[0].spot), radius };
            battle.holes = [hole].into_iter().collect();
            prop_assert_eq!(all(&battle), all(&battle.clone()));
            let buried = Shown { stands_at: Some(-3.0), ..whoever[0] };
            prop_assume!(buried.spot.distance(here) > 5.0);
            prop_assert!(!battle.sees(here, buried));
        }

        #[test]
        fn the_ground_is_nearly_as_high_from_afar(
            east in -50.0..Terrain::WIDTH as f32 + 50.0, north in -50.0..Terrain::DEPTH as f32 + 50.0,
        ) {
            let at = ground().within(Point { east, north });
            let off = height_from_afar(ground(), at) - ground().height(at);
            prop_assert!(off.abs() < 0.15, "{off}");
        }
    }
}
