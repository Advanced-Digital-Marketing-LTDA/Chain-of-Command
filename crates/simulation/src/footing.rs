use serde::{Deserialize, Serialize};

use crate::fieldworks::TRENCH_TAKES;
use crate::foxholes::can_be_dug;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Cover, Ground, Land};

/// What the ground under someone does for them in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Footing {
    /// How much of their fire counts when they attack.
    pub attack: f32,
    /// How much of the chance to be hit is left.
    pub hit: f32,
    /// How much of the ground on which a shell kills in the open is left.
    pub shells: f32,
}

/// Infantry that stays where it is has dug in after this long.
pub(crate) const DIGS_FOR: u64 = steps_in(2 * 60 * 60);

/// How long someone has stayed in one place, up to the time it takes to dig a trench, and what men have made
/// of the ground there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Digging {
    stayed: u64,
    is_in_a_trench: bool,
    is_burnt: bool,
}

impl Digging {
    pub const DONE: Self = Self {
        stayed: DIGS_FOR,
        is_in_a_trench: false,
        is_burnt: false,
    };

    pub fn goes_on(&mut self, stays: bool, steps: u64) {
        self.stayed = if stays {
            (self.stayed + steps).min(TRENCH_TAKES)
        } else {
            0
        };
    }

    /// Nobody begins a hole with enemies around. Whoever already has one digs on towards a trench.
    pub fn goes_on_if_quiet(&mut self, stays: bool, is_quiet: bool, steps: u64) {
        let waits = stays && !is_quiet && !self.is_done();
        self.goes_on(stays, if waits { 0 } else { steps });
    }

    /// How deep the holes are that its men have dug for themselves here, from 0 to 1. In a trench and in a
    /// village they need none.
    pub fn foxholes(self, land: Land, at: Point) -> f32 {
        let needs_none = self.is_in_a_trench
            || land.ground.is_entrenched(at)
            || !can_be_dug(land, at, self.is_burnt);
        if needs_none {
            0.0
        } else {
            (self.stayed as f32 / DIGS_FOR as f32).min(1.0)
        }
    }

    pub fn is_done(self) -> bool {
        self.stayed >= DIGS_FOR
    }

    /// Whether there has been enough time for a trench.
    pub fn has_a_trench(self) -> bool {
        self.stayed >= TRENCH_TAKES
    }

    /// What is here now: a trench that was dug during the War, and houses that burn or have burnt down.
    pub fn finds(&mut self, trench: bool, burnt: bool) {
        (self.is_in_a_trench, self.is_burnt) = (trench, burnt);
    }
}

/// On a hill, compared with the same ground below it.
const UPHILL: Footing = Footing::new(0.8, 0.75, 1.0);
const TANKS_UPHILL: Footing = Footing::new(0.7, 1.3, 1.0);
/// Trenches and bunkers hide tanks too.
const TANKS_IN_WORKS: f32 = 0.6;

impl Footing {
    /// Ground that neither helps nor hinders.
    pub const EVEN: Self = Self::new(1.0, 1.0, 1.0);

    pub const fn new(attack: f32, hit: f32, shells: f32) -> Self {
        Self {
            attack,
            hit,
            shells,
        }
    }

    fn and(self, other: Self) -> Self {
        Self::new(
            self.attack * other.attack,
            self.hit * other.hit,
            self.shells * other.shells,
        )
    }

    fn at_most(self, hit: f32, shells: f32) -> Self {
        Self::new(self.attack, self.hit.min(hit), self.shells.min(shells))
    }

    /// Infantry in some cover, on ground that doesn't hinder it.
    pub fn behind(cover: Cover) -> Self {
        Self::new(1.0, cover.chance_left(), cover.shells_left())
    }

    /// Infantry here, which is harder to hit once it has dug in.
    pub fn of_infantry(land: Land, at: Point, digging: Digging) -> Self {
        let footing = match land.ground.fought_over(at) {
            Ground::Woods => Self::behind(Cover::Trees),
            Ground::Village if digging.is_burnt => Self::behind(Cover::None),
            // Walls stop most splinters.
            Ground::Village => Self::new(0.75, 0.3, 0.4),
            // Shells sink into soft ground before they burst.
            Ground::Swamp => Self::new(0.7, 0.6, 0.6),
            Ground::Open | Ground::Ice | Ground::Road => Self::behind(Cover::None),
        };
        let footing = if land.ground.is_on_a_hill(at) {
            footing.and(UPHILL)
        } else {
            footing
        };
        let trench = Self::behind(Cover::Trench);
        // In a village they dig in under the houses. Nobody gets into ice.
        let has_foxholes = digging.is_done() && land.ground.fought_over(at) != Ground::Ice;
        if land.ground.is_entrenched(at) || digging.is_in_a_trench || has_foxholes {
            footing.at_most(trench.hit, trench.shells)
        } else {
            footing
        }
    }

    pub fn of_tanks(land: Land, at: Point) -> Self {
        let footing = match land.ground.fought_over(at) {
            Ground::Woods | Ground::Village => Self::new(0.6, 1.5, 1.0),
            Ground::Swamp => Self::new(0.6, 1.0, 1.0),
            Ground::Open | Ground::Ice | Ground::Road => Self::EVEN,
        };
        let footing = if land.ground.is_on_a_hill(at) {
            footing.and(TANKS_UPHILL)
        } else {
            footing
        };
        if land.ground.is_entrenched(at) {
            footing.and(Self::new(1.0, TANKS_IN_WORKS, 1.0))
        } else {
            footing
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::ground::hit_by_shells;
    use crate::terrain::Terrain;

    /// What is under a place: its ground, and whether it is on a hill and in a trench.
    type Kind = (Ground, bool, bool);

    fn kind(at: Point) -> Kind {
        let ground = Land::summa().ground.fought_over(at);
        let (hill, trench) = (
            Land::summa().ground.is_on_a_hill(at),
            Land::summa().ground.is_entrenched(at),
        );
        (ground, hill, trench)
    }

    /// Places all over the map by what is under them, so that rare kinds come up as often as others.
    static PLACES: LazyLock<Vec<(Kind, Vec<Point>)>> = LazyLock::new(|| {
        const APART: i32 = 25;
        let mut kinds: Vec<(Kind, Vec<Point>)> = Vec::new();
        for east in 0..Terrain::WIDTH / APART {
            for north in 0..Terrain::DEPTH / APART {
                let at = Point {
                    east: (east * APART) as f32,
                    north: (north * APART) as f32,
                };
                let kind = kind(at);
                match kinds.iter_mut().find(|(other, _)| *other == kind) {
                    Some((_, places)) => places.push(at),
                    None => kinds.push((kind, vec![at])),
                }
            }
        }
        kinds
    });

    fn places() -> impl Strategy<Value = (Kind, Point)> {
        prop::sample::select(&PLACES[..])
            .prop_flat_map(|(kind, places)| (Just(kind), prop::sample::select(places)))
    }

    /// Two places where only what this says is different.
    fn pairs(differ: fn(Kind, Kind) -> bool) -> impl Strategy<Value = (Point, Point)> {
        let all = || PLACES.iter();
        let pairs = all().flat_map(|one| all().map(move |other| (one, other)));
        let pairs: Vec<_> = pairs
            .filter(|(one, other)| differ(one.0, other.0))
            .map(|(one, other)| (one.1.as_slice(), other.1.as_slice()))
            .collect();
        prop::sample::select(pairs)
            .prop_flat_map(|(one, other)| (prop::sample::select(one), prop::sample::select(other)))
    }

    fn infantry(at: Point) -> Footing {
        Footing::of_infantry(Land::summa(), at, Digging::default())
    }

    fn dug_in(at: Point) -> Footing {
        Footing::of_infantry(Land::summa(), at, Digging::DONE)
    }

    fn tanks(at: Point) -> Footing {
        Footing::of_tanks(Land::summa(), at)
    }

    /// How well each kind of ground does something, from the tables in `docs/situation-map.md`. Those with the
    /// same number do it equally well.
    #[derive(Clone, Copy)]
    struct Ranks {
        attacks: u8,
        hides: u8,
        stops_shells: u8,
    }

    fn for_infantry(ground: Ground) -> Ranks {
        let (attacks, hides, stops_shells) = match ground {
            Ground::Open | Ground::Ice | Ground::Road => (2, 0, 0),
            Ground::Swamp => (0, 1, 2),
            Ground::Woods => (2, 2, 1),
            Ground::Village => (1, 3, 3),
        };
        Ranks {
            attacks,
            hides,
            stops_shells,
        }
    }

    fn for_tanks(ground: Ground) -> Ranks {
        let (attacks, hides) = match ground {
            Ground::Open | Ground::Ice | Ground::Road => (1, 1),
            Ground::Swamp => (0, 1),
            Ground::Woods | Ground::Village => (0, 0),
        };
        Ranks {
            attacks,
            hides,
            stops_shells: 0,
        }
    }

    proptest! {
        #[test]
        fn the_ground_helps_and_hinders_as_the_map_says(
            (one, other) in pairs(|one, other| one.1 == other.1 && !one.2 && !other.2),
        ) {
            let grounds = [one, other].map(|at| kind(at).0);
            for (footing, ranks) in [
                ([one, other].map(infantry), grounds.map(for_infantry)),
                ([one, other].map(tanks), grounds.map(for_tanks)),
            ] {
                let [here, there] = footing;
                let [its, others] = ranks;
                let order = |a: f32, b: f32| a.total_cmp(&b);
                prop_assert_eq!(order(here.attack, there.attack), its.attacks.cmp(&others.attacks));
                prop_assert_eq!(order(there.hit, here.hit), its.hides.cmp(&others.hides));
                prop_assert_eq!(order(there.shells, here.shells), its.stops_shells.cmp(&others.stops_shells));
            }
        }

        #[test]
        fn a_hill_hides_men_and_shows_tanks_and_hinders_every_attack(
            (up, down) in pairs(|up, down| up.0 == down.0 && up.2 == down.2 && up.1 && !down.1),
        ) {
            let in_a_trench = kind(up).2;
            let (above, below) = (infantry(up), infantry(down));
            prop_assert!(above.attack < below.attack);
            prop_assert!(above.hit < below.hit || in_a_trench && above.hit == below.hit);
            prop_assert_eq!(above.shells, below.shells);
            let (above, below) = (tanks(up), tanks(down));
            prop_assert!(above.attack < below.attack && above.hit > below.hit);
            prop_assert_eq!(above.shells, below.shells);
        }

        #[test]
        fn a_trench_protects_men_and_tanks_who_attack_as_before(
            (inside, outside) in pairs(|one, other| one.0 == other.0 && one.1 == other.1 && one.2 && !other.2),
        ) {
            let trench = Footing::behind(Cover::Trench);
            let (safe, before) = (infantry(inside), infantry(outside));
            prop_assert_eq!(safe.attack, before.attack);
            prop_assert_eq!(safe.hit, before.hit.min(trench.hit));
            prop_assert_eq!(safe.shells, before.shells.min(trench.shells));
            // Nobody digs a better one in there.
            prop_assert_eq!(dug_in(inside), safe);
            let (safe, before) = (tanks(inside), tanks(outside));
            prop_assert!(safe.hit < before.hit);
            prop_assert_eq!((safe.attack, safe.shells), (before.attack, before.shells));
        }

        #[test]
        fn men_who_dig_in_are_safer_but_never_more_than_in_a_trench((kind, at) in places()) {
            let (before, after) = (infantry(at), dug_in(at));
            let trench = Footing::behind(Cover::Trench);
            prop_assert_eq!(after.attack, before.attack);
            prop_assert!(after.hit >= trench.hit);
            // Nobody digs into ice, or a better hole than a trench.
            if kind.0 == Ground::Ice || kind.2 {
                prop_assert_eq!((after.hit, after.shells), (before.hit, before.shells));
            } else {
                prop_assert_eq!(after.shells, trench.shells);
                prop_assert!(after.hit < before.hit);
            }
            for footing in [before, after, tanks(at)] {
                prop_assert!(footing.attack > 0.0 && footing.hit > 0.0 && footing.shells > 0.0);
                prop_assert!(footing.attack <= 1.0 && footing.shells <= 1.0);
            }
        }

        #[test]
        fn whoever_stays_long_enough_digs_in_until_he_moves(
            days in prop::collection::vec((prop::bool::weighted(0.8), 1..=8_u64, 0..=2_u64), 1..20),
        ) {
            let mut digging = Digging::default();
            let mut stayed = 0;
            for (stays, eighths, more) in days {
                let steps = eighths * DIGS_FOR / 8 + more - 1;
                digging.goes_on(stays, steps);
                stayed = if stays { stayed + steps } else { 0 };
                prop_assert_eq!(digging.is_done(), stayed >= DIGS_FOR);
                prop_assert!(stays || digging == Digging::default());
            }
        }

        #[test]
        fn cover_keeps_men_alive_and_every_shell_counts(
            shells in 0..200_u8, more in 1..200_u8, side in 50.0..500.0_f32,
        ) {
            let covers = [Cover::None, Cover::Trees, Cover::Trench, Cover::Bunker];
            let killed = |cover, shells: f32| {
                hit_by_shells(Footing::behind(cover).shells, shells, side * side)
            };
            let (few, more) = (f32::from(shells), f32::from(more));
            for cover in covers {
                let survives = |shells| 1.0 - killed(cover, shells);
                prop_assert!((0.0..=1.0).contains(&survives(few)));
                prop_assert_eq!(killed(cover, 0.0), 0.0);
                prop_assert!((survives(few + more) - survives(few) * survives(more)).abs() < 1e-4);
            }
            for worse in covers.windows(2) {
                prop_assert!(killed(worse[0], more) > killed(worse[1], more));
                prop_assert!(Footing::behind(worse[0]).hit > Footing::behind(worse[1]).hit);
            }
            prop_assert_eq!(killed(Cover::Bunker, more), 0.0);
        }
    }

    #[test]
    fn the_map_has_every_kind_of_ground() {
        for ground in [
            Ground::Open,
            Ground::Ice,
            Ground::Swamp,
            Ground::Woods,
            Ground::Village,
        ] {
            assert!(
                PLACES.iter().any(|((it, ..), _)| *it == ground),
                "{ground:?}"
            );
        }
        assert!(PLACES.iter().any(|((_, hill, _), _)| *hill));
        assert!(PLACES.iter().any(|((.., trench), _)| *trench));
    }
}
