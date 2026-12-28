use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::{Battlefield, Site, Spot};

/// Where the platoon's line runs, just inside its trees.
pub(crate) const LINE: f32 = Battlefield::FIELD_WIDTH / 2.0 + 3.0;
/// How far the trench reaches to the front and to the rear.
const TRENCH: RangeInclusive<f32> = LINE - 1.0..=LINE + 2.5;
/// The trench and the barbed wire end this far from the middle.
const WORKS_END: f32 = 58.0;
/// The barbed wire crosses the open field here.
pub(crate) const BARBED_WIRE: RangeInclusive<f32> = 6.0..=8.0;
/// A tank flattens the barbed wire this far to each side.
const FLATTENED: f32 = 2.5;
const BUNKERS: [Spot; 2] = [Spot::new(-36.0, LINE - 0.5), Spot::new(36.0, LINE - 0.5)];
const INSIDE_A_BUNKER: f32 = 2.5;

/// What the platoon has built to fight from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Works {
    bunkers: Vec<Bunker>,
    /// Where tanks have flattened the barbed wire, by x.
    gaps: Vec<f32>,
    /// The ground, if this is somewhere on the map of the sector.
    site: Option<Site>,
}

/// A log bunker with a machine gun, which fires while someone inside can work it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bunker {
    pub spot: Spot,
    pub destroyed: bool,
    pub(crate) ready_at: u64,
    /// Its fire gives it away to the tanks until then.
    pub(crate) seen_until: u64,
}

impl Bunker {
    pub(crate) fn holds(&self, spot: Spot) -> bool {
        !self.destroyed && self.spot.distance(spot) <= INSIDE_A_BUNKER
    }
}

/// A shell hits as many men in the open as if it hit everyone this close, on average for the guns of the
/// time. About 40 shells on 100 by 100 yards then hit one man in five, as British studies of the war
/// found. By then most of them were lying down.
const IN_THE_OPEN: f32 = 4.2;
/// The same for men on their feet. A shell of a 76 mm gun, the most common on both sides, hit half of
/// those on 450 square metres.
const ON_THEIR_FEET: f32 = 9.5;
/// Beyond so many times that distance, nobody is hit.
const REACHES: f32 = 3.0;

/// What someone stands in or behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    None,
    Trees,
    Trench,
    Bunker,
}

impl Cover {
    /// How much of the chance to be hit by a bullet is left.
    pub(crate) fn chance_left(self) -> f32 {
        match self {
            Self::None => 1.0,
            Self::Trees => 0.35,
            Self::Trench => 0.2,
            Self::Bunker => 0.08,
        }
    }

    /// A shell hits as many men behind this as if it hit everyone this close.
    fn shell_reaches(self) -> f32 {
        match self {
            Self::None => IN_THE_OPEN,
            Self::Trees => 3.8,
            Self::Trench => 1.2,
            Self::Bunker => 0.0,
        }
    }

    /// How much of the ground on which a shell kills in the open is left.
    pub(crate) fn shells_left(self) -> f32 {
        (self.shell_reaches() / IN_THE_OPEN).powi(2)
    }

    /// The chance that a shell hits a man who is this far from where it lands. Splinters spread out, so
    /// it falls with the distance.
    pub(crate) fn hit_by_a_shell(self, metres: f32, on_his_feet: bool) -> f32 {
        let is_low = matches!(self, Self::Trench | Self::Bunker);
        let reach = if on_his_feet && !is_low {
            ON_THEIR_FEET * self.shells_left().sqrt()
        } else {
            self.shell_reaches()
        };
        if metres < reach * REACHES {
            (-(metres / reach).powi(2)).exp()
        } else {
            0.0
        }
    }
}

/// The chance that at least one of these shells kills a man, if they fall anywhere in an area of this
/// many square metres. `left` is how much his cover leaves of the ground on which a shell kills.
pub(crate) fn hit_by_shells(left: f32, shells: f32, area: f32) -> f32 {
    let deadly = left * std::f32::consts::PI * IN_THE_OPEN.powi(2);
    1.0 - (1.0 - deadly / area).powf(shells)
}

impl Works {
    pub(crate) fn new() -> Self {
        let bunker = |spot| Bunker {
            spot,
            destroyed: false,
            ready_at: 0,
            seen_until: 0,
        };
        Self {
            bunkers: BUNKERS.map(bunker).to_vec(),
            gaps: Vec::new(),
            site: None,
        }
    }

    /// What was built here: a platoon's part of a trench, or nothing but the ground itself.
    pub(crate) fn on(site: Site) -> Self {
        let mut works = Self::new();
        if !site.is_built {
            works.bunkers.clear();
        }
        Self {
            site: Some(site),
            ..works
        }
    }

    /// Whether the platoon is somewhere that nothing was built.
    pub fn are_missing(&self) -> bool {
        self.site.is_some_and(|site| !site.is_built)
    }

    pub fn bunkers(&self) -> &[Bunker] {
        &self.bunkers
    }

    /// Engineers rebuild one bunker in a night.
    pub(crate) fn rebuild_a_bunker(&mut self) {
        if let Some(bunker) = self.bunkers.iter_mut().find(|bunker| bunker.destroyed) {
            bunker.destroyed = false;
        }
    }

    pub(crate) fn bunkers_mut(&mut self) -> &mut [Bunker] {
        &mut self.bunkers
    }

    /// The front corner on one end of the trench and the rear corner on the other.
    pub fn trench() -> [Spot; 2] {
        [
            Spot::new(-WORKS_END, *TRENCH.start()),
            Spot::new(WORKS_END, *TRENCH.end()),
        ]
    }

    /// Whether trees had to go here to dig the trench.
    pub(crate) fn cleared(x: f32, z: f32) -> bool {
        const AROUND_IT: f32 = 1.0;
        x.abs() <= WORKS_END + AROUND_IT
            && (TRENCH.start() - AROUND_IT..=TRENCH.end() + AROUND_IT).contains(&z)
    }

    /// The same for the barbed wire.
    pub fn barbed_wire() -> [Spot; 2] {
        [
            Spot::new(-WORKS_END, *BARBED_WIRE.start()),
            Spot::new(WORKS_END, *BARBED_WIRE.end()),
        ]
    }

    pub fn gaps(&self) -> &[f32] {
        &self.gaps
    }

    pub const GAP_WIDTH: f32 = 2.0 * FLATTENED;

    pub fn cover_at(&self, spot: Spot) -> Cover {
        if self.bunkers.iter().any(|bunker| bunker.holds(spot)) {
            Cover::Bunker
        } else if let Some(site) = &self.site {
            if site.is_in_a_trench(spot) {
                Cover::Trench
            } else if site.has_cover(spot) {
                Cover::Trees
            } else {
                Cover::None
            }
        } else if spot.x.abs() <= WORKS_END && TRENCH.contains(&spot.z) {
            Cover::Trench
        } else if spot.among_trees() {
            Cover::Trees
        } else {
            Cover::None
        }
    }

    /// Whether barbed wire slows down someone on foot here.
    pub(crate) fn tangles(&self, spot: Spot) -> bool {
        !self.are_missing()
            && spot.x.abs() <= WORKS_END
            && BARBED_WIRE.contains(&spot.z)
            && !self
                .gaps
                .iter()
                .any(|gap| (gap - spot.x).abs() <= FLATTENED)
    }

    /// A tank drives over this spot.
    pub(crate) fn flatten(&mut self, spot: Spot) {
        if self.tangles(spot) {
            self.gaps.push(spot.x);
        }
    }

    /// The gap that an attacker here can use, if one is close and still ahead of them.
    pub(crate) fn gap_ahead(&self, spot: Spot) -> Option<f32> {
        const WORTH_A_DETOUR: f32 = 25.0;
        let distance = |gap: &f32| (gap - spot.x).abs();
        let ahead = (-25.0..=*BARBED_WIRE.end()).contains(&spot.z);
        let gaps = self.gaps.iter().copied().filter(|_| ahead);
        gaps.filter(|gap| distance(gap) <= WORTH_A_DETOUR)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Square metres on which a shell hits everyone, if they stand evenly around it.
    fn deadly(cover: Cover, on_his_feet: bool, within: f32) -> f32 {
        let step = 0.05;
        let rings = (0..(within / step) as usize).map(|ring| (ring as f32 + 0.5) * step);
        let around = |metres| 2.0 * std::f32::consts::PI * metres * step;
        rings
            .map(|metres| cover.hit_by_a_shell(metres, on_his_feet) * around(metres))
            .sum()
    }

    /// Splinters of a 76 mm shell hit half of the targets on 450 square metres.
    #[test]
    fn a_shell_hits_half_of_the_men_who_stand_close_to_it() {
        let within = (450.0 / std::f32::consts::PI).sqrt();
        let half = deadly(Cover::None, true, within) / 450.0;
        assert!((0.47..0.53).contains(&half), "{half}");
    }

    #[test]
    fn one_shell_hits_as_many_as_the_simplified_battle_says() {
        for cover in [Cover::None, Cover::Trees, Cover::Trench] {
            let one = hit_by_shells(cover.shells_left(), 1.0, 10_000.0) * 10_000.0;
            let man_by_man = deadly(cover, false, 60.0);
            assert!((man_by_man / one - 1.0).abs() < 0.02, "{man_by_man} {one}");
        }
    }

    #[test]
    fn a_shell_hits_fewer_men_further_away_and_behind_cover() {
        for on_his_feet in [true, false] {
            let chances = |cover: Cover| {
                [0.5, 1.0, 3.0, 8.0, 40.0].map(|metres| cover.hit_by_a_shell(metres, on_his_feet))
            };
            let open = chances(Cover::None);
            assert!(open.is_sorted_by(|near, far| near > far));
            assert_eq!(open[4], 0.0);
            for (more, fewer) in [
                (Cover::None, Cover::Trees),
                (Cover::Trees, Cover::Trench),
                (Cover::Trench, Cover::Bunker),
            ] {
                assert!(
                    chances(more)[..2]
                        .iter()
                        .zip(chances(fewer))
                        .all(|(a, b)| *a > b)
                );
            }
        }
        assert_eq!(Cover::Bunker.hit_by_a_shell(0.0, false), 0.0);
        let trench = |on_his_feet| Cover::Trench.hit_by_a_shell(1.0, on_his_feet);
        assert_eq!(trench(true), trench(false));
    }
}
