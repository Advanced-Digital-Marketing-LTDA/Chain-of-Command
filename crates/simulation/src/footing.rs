use serde::{Deserialize, Serialize};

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
const DIGS_FOR: u64 = steps_in(2 * 60 * 60);
/// What holes in the ground leave of the chance to be hit, where there is no trench.
const DUG_IN: f32 = 0.6;

/// How long someone has stayed in one place, up to the time it takes to dig in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Digging(u64);

impl Digging {
    pub const DONE: Self = Self(DIGS_FOR);

    pub fn goes_on(&mut self, stays: bool, steps: u64) {
        self.0 = if stays {
            (self.0 + steps).min(DIGS_FOR)
        } else {
            0
        };
    }

    pub fn is_done(self) -> bool {
        self == Self::DONE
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
        if land.ground.is_entrenched(at) {
            footing.at_most(trench.hit, trench.shells)
        } else if digging.is_done() {
            let hit = (footing.hit * DUG_IN).max(trench.hit);
            footing.at_most(hit, trench.shells)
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
    use super::*;
    use crate::ground::hit_by_shells;

    /// A place with this ground that is on a hill or not, away from trenches and roads.
    fn place(ground: Ground, hill: bool) -> Point {
        let terrain = &Land::summa().setting().ground;
        let all = (0..70).flat_map(|east| (0..60).map(move |north| (east, north)));
        let mut points = all.map(|(east, north)| Point {
            east: east as f32 * 100.0 + 50.0,
            north: north as f32 * 100.0 + 50.0,
        });
        let is_it = |at: &Point| {
            terrain.ground(*at) == ground
                && Land::summa().ground.is_on_a_hill(*at) == hill
                && !Land::summa().ground.is_entrenched(*at)
        };
        points.find(is_it).expect("there is some")
    }

    #[test]
    fn the_ground_helps_or_hinders_infantry_and_tanks() {
        let infantry =
            |ground| Footing::of_infantry(Land::summa(), place(ground, false), Digging::default());
        let tanks = |ground| Footing::of_tanks(Land::summa(), place(ground, false));
        let normal = infantry(Ground::Swamp).hit;
        assert_eq!(infantry(Ground::Open).attack, 1.0);
        assert!(infantry(Ground::Open).hit > normal);
        assert!(infantry(Ground::Woods).hit < normal);
        assert!(infantry(Ground::Swamp).attack < 1.0);
        assert!(infantry(Ground::Village).hit < normal && infantry(Ground::Village).attack < 1.0);
        assert_eq!(tanks(Ground::Open), Footing::EVEN);
        for ground in [Ground::Woods, Ground::Village] {
            assert!(tanks(ground).attack < 1.0 && tanks(ground).hit > 1.0);
        }
        assert!(tanks(Ground::Swamp).attack < 1.0 && tanks(Ground::Swamp).hit == 1.0);
        let moving = |at| Footing::of_infantry(Land::summa(), at, Digging::default());
        for ground in [Ground::Open, Ground::Woods] {
            let (up, down) = (place(ground, true), place(ground, false));
            let (above, below) = (moving(up), moving(down));
            assert!(above.attack < below.attack && above.hit < below.hit);
            let (above, below) = (
                Footing::of_tanks(Land::summa(), up),
                Footing::of_tanks(Land::summa(), down),
            );
            assert!(above.attack < below.attack && above.hit > below.hit);
        }
    }

    #[test]
    fn whoever_stays_for_two_hours_digs_in_until_he_moves() {
        let mut digging = Digging::default();
        digging.goes_on(true, DIGS_FOR - 1);
        assert!(!digging.is_done());
        digging.goes_on(true, 5);
        assert!(digging.is_done());
        for ground in [Ground::Open, Ground::Woods, Ground::Swamp, Ground::Village] {
            let at = place(ground, false);
            let (before, after) = (
                Footing::of_infantry(Land::summa(), at, Digging::default()),
                Footing::of_infantry(Land::summa(), at, digging),
            );
            assert!(after.hit < before.hit && after.shells < 0.5 * before.shells);
            assert!(after.hit >= Cover::Trench.chance_left());
        }
        digging.goes_on(false, 5);
        assert_eq!(digging, Digging::default());
    }

    #[test]
    fn a_shell_kills_fewer_men_where_there_is_cover() {
        let left = |ground| {
            Footing::of_infantry(Land::summa(), place(ground, false), Digging::default()).shells
        };
        assert_eq!(left(Ground::Open), 1.0);
        for (more, fewer) in [
            (Ground::Open, Ground::Woods),
            (Ground::Woods, Ground::Swamp),
            (Ground::Swamp, Ground::Village),
        ] {
            assert!(left(more) > left(fewer));
        }
    }

    /// British studies of the war: 40 shells of a 25-pounder on 100 by 100 yards hit 20% of the men
    /// in the open, and 2% of those in weapon pits.
    #[test]
    fn shells_kill_as_many_as_they_did_in_the_war() {
        let area = 91.44_f32.powi(2);
        let killed = |cover| hit_by_shells(Footing::behind(cover).shells, 40.0, area);
        assert!((0.18..0.26).contains(&killed(Cover::None)));
        assert!((0.015..0.03).contains(&killed(Cover::Trench)));
        assert_eq!(killed(Cover::Bunker), 0.0);
    }

    #[test]
    fn trenches_protect_infantry_and_tanks() {
        // In the open, in front of Summa.
        let trench = Point {
            east: 3_050.0,
            north: 2_300.0,
        };
        assert!(Land::summa().ground.is_entrenched(trench));
        let outside = place(Ground::Open, false);
        let moving = |at| Footing::of_infantry(Land::summa(), at, Digging::default());
        assert!(moving(trench).hit < 0.5 * moving(outside).hit);
        assert!(moving(trench).shells < 0.1 * moving(outside).shells);
        assert!(
            Footing::of_tanks(Land::summa(), trench).hit
                < Footing::of_tanks(Land::summa(), outside).hit
        );
    }
}
