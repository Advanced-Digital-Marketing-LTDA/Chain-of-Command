use serde::{Deserialize, Serialize};

use crate::terrain::Point;
use crate::{Cover, Ground, Terrain};

/// What the ground under someone does for them in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Footing {
    /// How much of their fire counts when they attack.
    pub attack: f32,
    /// How much of the chance to be hit is left.
    pub hit: f32,
}

/// On a hill, compared with the same ground below it.
const UPHILL: Footing = Footing {
    attack: 0.8,
    hit: 0.75,
};
const TANKS_UPHILL: Footing = Footing {
    attack: 0.7,
    hit: 1.3,
};
/// Trenches and bunkers hide tanks too.
const TANKS_IN_WORKS: f32 = 0.6;

impl Footing {
    /// Ground that neither helps nor hinders.
    pub const EVEN: Self = Self::new(1.0, 1.0);

    const fn new(attack: f32, hit: f32) -> Self {
        Self { attack, hit }
    }

    fn and(self, other: Self) -> Self {
        Self::new(self.attack * other.attack, self.hit * other.hit)
    }

    pub fn of_infantry(at: Point) -> Self {
        let footing = match Terrain::summa().fought_over(at) {
            Ground::Woods => Self::new(1.0, Cover::Trees.chance_left()),
            Ground::Village => Self::new(0.75, 0.3),
            Ground::Swamp => Self::new(0.7, 0.6),
            Ground::Open | Ground::Ice | Ground::Road => Self::new(1.0, Cover::None.chance_left()),
        };
        let footing = if Terrain::is_on_a_hill(at) {
            footing.and(UPHILL)
        } else {
            footing
        };
        let hit = if Terrain::is_entrenched(at) {
            footing.hit.min(Cover::Trench.chance_left())
        } else {
            footing.hit
        };
        Self { hit, ..footing }
    }

    pub fn of_tanks(at: Point) -> Self {
        let footing = match Terrain::summa().fought_over(at) {
            Ground::Woods | Ground::Village => Self::new(0.6, 1.5),
            Ground::Swamp => Self::new(0.6, 1.0),
            Ground::Open | Ground::Ice | Ground::Road => Self::new(1.0, 1.0),
        };
        let footing = if Terrain::is_on_a_hill(at) {
            footing.and(TANKS_UPHILL)
        } else {
            footing
        };
        if Terrain::is_entrenched(at) {
            footing.and(Self::new(1.0, TANKS_IN_WORKS))
        } else {
            footing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place with this ground that is on a hill or not, away from trenches and roads.
    fn place(ground: Ground, hill: bool) -> Point {
        let terrain = Terrain::summa();
        let all = (0..70).flat_map(|east| (0..60).map(move |north| (east, north)));
        let mut points = all.map(|(east, north)| Point {
            east: east as f32 * 100.0 + 50.0,
            north: north as f32 * 100.0 + 50.0,
        });
        let is_it = |at: &Point| {
            terrain.ground(*at) == ground
                && Terrain::is_on_a_hill(*at) == hill
                && !Terrain::is_entrenched(*at)
        };
        points.find(is_it).expect("there is some")
    }

    #[test]
    fn the_ground_helps_or_hinders_infantry_and_tanks() {
        let infantry = |ground| Footing::of_infantry(place(ground, false));
        let tanks = |ground| Footing::of_tanks(place(ground, false));
        let normal = infantry(Ground::Swamp).hit;
        assert_eq!(infantry(Ground::Open).attack, 1.0);
        assert!(infantry(Ground::Open).hit > normal);
        assert!(infantry(Ground::Woods).hit < normal);
        assert!(infantry(Ground::Swamp).attack < 1.0);
        assert!(infantry(Ground::Village).hit < normal && infantry(Ground::Village).attack < 1.0);
        assert_eq!(tanks(Ground::Open), Footing::new(1.0, 1.0));
        for ground in [Ground::Woods, Ground::Village] {
            assert!(tanks(ground).attack < 1.0 && tanks(ground).hit > 1.0);
        }
        assert!(tanks(Ground::Swamp).attack < 1.0 && tanks(Ground::Swamp).hit == 1.0);
        for ground in [Ground::Open, Ground::Woods] {
            let (up, down) = (place(ground, true), place(ground, false));
            let (above, below) = (Footing::of_infantry(up), Footing::of_infantry(down));
            assert!(above.attack < below.attack && above.hit < below.hit);
            let (above, below) = (Footing::of_tanks(up), Footing::of_tanks(down));
            assert!(above.attack < below.attack && above.hit > below.hit);
        }
    }

    #[test]
    fn trenches_protect_infantry_and_tanks() {
        // In the open, in front of Summa.
        let trench = Point {
            east: 3_050.0,
            north: 2_300.0,
        };
        assert!(Terrain::is_entrenched(trench));
        let outside = place(Ground::Open, false);
        assert!(Footing::of_infantry(trench).hit < 0.5 * Footing::of_infantry(outside).hit);
        assert!(Footing::of_tanks(trench).hit < Footing::of_tanks(outside).hit);
    }
}
