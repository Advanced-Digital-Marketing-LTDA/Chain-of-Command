use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::arms::{Arm, Kit};
use crate::foxholes::Foxhole;
use crate::tank_gun::TankGun;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Battlefield, Site, Spot};

/// Where the platoon's line runs, just inside its trees.
pub(crate) const LINE: f32 = Battlefield::FIELD_WIDTH / 2.0 + 3.0;
/// How far the trench reaches to the front and to the rear.
const TRENCH: RangeInclusive<f32> = LINE - 1.0..=LINE + 2.5;
/// The trench and the barbed wire end this far from the middle.
const WORKS_END: f32 = 58.0;
/// The barbed wire crosses the open field here.
pub(crate) const BARBED_WIRE: RangeInclusive<f32> = 6.0..=8.0;
/// Barbed wire is open this far to each side of where a tank, a shell or wire cutters went through.
const FLATTENED: f32 = 2.5;
/// A shell tears the barbed wire if it lands this close to it.
const TORN_WITHIN: f32 = 2.0;
/// How long one man would need to cut a gap.
pub(crate) const CUTTING_TAKES: u32 = steps_in(60) as u32;
const BUNKERS: [Spot; 2] = [Spot::new(-36.0, LINE - 0.5), Spot::new(36.0, LINE - 0.5)];
const INSIDE_A_BUNKER: f32 = 2.5;
const CACHED_CHARGES: u32 = 2;

/// What the platoon has built to fight from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Works {
    bunkers: Vec<Bunker>,
    /// One of the regiment's anti-tank guns, if it has one here.
    pub tank_gun: Option<TankGun>,
    /// Where the barbed wire is open, by x.
    gaps: Vec<f32>,
    /// Where men are cutting it, by x, and for how many steps of one man they have.
    cuts: Vec<(f32, u32)>,
    /// The ground, if this is somewhere on the map of the sector.
    site: Option<Site>,
    /// Trenches that were dug here during the War, and squares whose houses have burnt.
    pub(crate) dug: Vec<[Point; 2]>,
    pub(crate) burnt: Vec<Point>,
    /// Holes that men have dug for themselves.
    pub(crate) foxholes: Vec<Foxhole>,
}

/// A log bunker with a machine gun, which fires while someone inside can work it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bunker {
    /// A small cache of weapons and what goes with them.
    pub(crate) cache: Kit,
    pub(crate) charges: u32,
    pub spot: Spot,
    /// Nobody can fight from it any more.
    pub destroyed: bool,
    /// Whether someone with charges did that, and not a tank.
    pub(crate) is_blown_up: bool,
    /// Whether the sector knows that it is lost.
    pub(crate) is_known: bool,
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
            cache: Kit::with(Arm::Suomi).of_a_leader(),
            charges: CACHED_CHARGES,
            spot,
            destroyed: false,
            is_blown_up: false,
            is_known: false,
            ready_at: 0,
            seen_until: 0,
        };
        Self {
            bunkers: BUNKERS.map(bunker).to_vec(),
            tank_gun: None,
            gaps: Vec::new(),
            cuts: Vec::new(),
            site: None,
            dug: Vec::new(),
            burnt: Vec::new(),
            foxholes: Vec::new(),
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

    /// The piece of the map that they are on.
    pub(crate) fn site(&self) -> Option<&Site> {
        self.site.as_ref()
    }

    /// Whether the platoon is somewhere that nothing was built.
    pub fn are_missing(&self) -> bool {
        self.site.is_some_and(|site| !site.is_built)
    }

    pub fn bunkers(&self) -> &[Bunker] {
        &self.bunkers
    }

    /// How many bunkers have been shot to pieces and blown up since the last time someone asked.
    pub(crate) fn newly_lost(&mut self) -> (usize, usize) {
        let news = self.bunkers.iter_mut();
        let news = news.filter(|it| it.destroyed && !it.is_known);
        let (mut damaged, mut destroyed) = (0, 0);
        for bunker in news {
            bunker.is_known = true;
            if bunker.is_blown_up {
                destroyed += 1;
            } else {
                damaged += 1;
            }
        }
        (damaged, destroyed)
    }

    /// Engineers have repaired some, or others were lost in a fight that nobody saw from here: now this many are.
    pub(crate) fn has_lost(&mut self, lost: usize) {
        let known = self.bunkers.iter().filter(|it| it.destroyed).count();
        let is_more = lost > known;
        let wrong = self.bunkers.iter_mut().filter(|it| it.destroyed != is_more);
        for bunker in wrong.take(lost.abs_diff(known)) {
            bunker.destroyed = is_more;
            (bunker.is_known, bunker.is_blown_up) = (is_more, false);
        }
    }

    /// Only so many bunkers still stand. The sector knows how many, and not which.
    pub(crate) fn has_bunkers(&mut self, left: usize) {
        let lost = self.bunkers.len().saturating_sub(left);
        for (index, bunker) in self.bunkers.iter_mut().enumerate() {
            bunker.destroyed = index < lost;
            (bunker.is_known, bunker.is_blown_up) = (bunker.destroyed, false);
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
        if let Some(dug_in) = self.dug_in_at(spot) {
            return dug_in;
        }
        let has_trees = match &self.site {
            Some(site) => site.has_cover(spot, self),
            None => spot.among_trees(),
        };
        if has_trees { Cover::Trees } else { Cover::None }
    }

    /// The bunker or trench that someone here is in. It takes far less to find than what else could hide
    /// them, and battles ask for every man all the time.
    pub(crate) fn dug_in_at(&self, spot: Spot) -> Option<Cover> {
        if self.bunkers.iter().any(|bunker| bunker.holds(spot)) {
            return Some(Cover::Bunker);
        }
        let is_in_it = self.is_in_a_trench(spot) || self.is_in_a_foxhole(spot);
        is_in_it.then_some(Cover::Trench)
    }

    /// Whether someone here is in a trench of the platoon or one that the engineers have dug.
    pub(crate) fn is_in_a_trench(&self, spot: Spot) -> bool {
        match &self.site {
            Some(site) => {
                site.is_in_a_trench(spot)
                    || !self.dug.is_empty() && self.is_in_a_dug_trench(site.point(spot))
            }
            None => spot.x.abs() <= WORKS_END && TRENCH.contains(&spot.z),
        }
    }

    pub(crate) fn is_dug_in(&self, spot: Spot) -> bool {
        self.dug_in_at(spot).is_some()
    }

    /// Whether barbed wire slows down someone on foot here.
    pub(crate) fn tangles(&self, spot: Spot) -> bool {
        !self.are_missing()
            && spot.x.abs() <= WORKS_END
            && BARBED_WIRE.contains(&spot.z)
            && !self.is_open_at(spot.x)
    }

    fn is_open_at(&self, x: f32) -> bool {
        self.gaps.iter().any(|gap| (gap - x).abs() <= FLATTENED)
    }

    /// Whether someone here who goes for the trench has the barbed wire in front of them.
    pub(crate) fn wire_is_ahead(&self, spot: Spot) -> bool {
        !self.are_missing() && spot.x.abs() <= WORKS_END && spot.z <= *BARBED_WIRE.end()
    }

    /// Whether nobody has opened the barbed wire straight ahead of someone here yet.
    pub(crate) fn needs_a_gap(&self, spot: Spot) -> bool {
        self.wire_is_ahead(spot) && !self.is_open_at(spot.x)
    }

    /// A tank drives over this spot.
    pub(crate) fn flatten(&mut self, spot: Spot) {
        if self.tangles(spot) {
            self.gaps.push(spot.x);
        }
    }

    /// Someone has opened the barbed wire here, if there is any.
    pub(crate) fn opens_at(&mut self, x: f32) {
        self.flatten(Spot::new(x, *BARBED_WIRE.start()));
    }

    /// A shell that lands here tears any barbed wire close by.
    pub(crate) fn shell_lands(&mut self, spot: Spot) {
        let within = BARBED_WIRE.start() - TORN_WITHIN..=BARBED_WIRE.end() + TORN_WITHIN;
        if within.contains(&spot.z) {
            self.opens_at(spot.x);
        }
    }

    /// One man cuts the barbed wire here for one step.
    pub(crate) fn is_cut(&mut self, x: f32) {
        let begun = self.cuts.iter().position(|(at, _)| *at == x);
        let cut = begun.unwrap_or_else(|| {
            self.cuts.push((x, 0));
            self.cuts.len() - 1
        });
        self.cuts[cut].1 += 1;
        if self.cuts[cut].1 >= CUTTING_TAKES {
            self.cuts.remove(cut);
            self.opens_at(x);
        }
    }

    /// The barbed wire is as open as it is there.
    pub(crate) fn has_the_wire_of(&mut self, other: &Self) {
        self.gaps.clone_from(&other.gaps);
        self.cuts.clone_from(&other.cuts);
    }

    /// The platoon closes every gap in its barbed wire.
    pub(crate) fn mend_the_wire(&mut self) {
        self.gaps.clear();
        self.cuts.clear();
    }

    /// Where the gap in the barbed wire is that is closest to someone here, by x.
    pub(crate) fn nearest_gap(&self, x: f32) -> Option<f32> {
        let distance = |gap: &f32| (gap - x).abs();
        let gaps = self.gaps.iter().copied();
        gaps.min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Land;
    use crate::drawn::quarters;

    /// From the worst to the best.
    const COVERS: [Cover; 4] = [Cover::None, Cover::Trees, Cover::Trench, Cover::Bunker];

    /// Along the works, and often close to where they end.
    fn along() -> impl Strategy<Value = f32> {
        let end = WORKS_END as i32;
        prop_oneof![
            2 => quarters(-end - 10, end + 10),
            1 => quarters(end - 2, end + 2),
            1 => quarters(-end - 2, 2 - end),
        ]
    }

    /// From before the barbed wire to behind the trench.
    fn deep() -> impl Strategy<Value = f32> {
        prop_oneof![quarters(-5, 15), quarters(LINE as i32 - 5, LINE as i32 + 8),]
    }

    fn spot() -> impl Strategy<Value = Spot> {
        (along(), deep()).prop_map(|(x, z)| Spot::new(x, z))
    }

    fn in_the_country() -> Works {
        let at = crate::terrain::Point {
            east: 3_000.0,
            north: 3_000.0,
        };
        Works::on(Site::in_the_country(Land::summa(), at, 0.0))
    }

    /// Square metres on which a shell hits everyone, if they stand evenly around it.
    fn deadly(cover: Cover, on_his_feet: bool) -> f32 {
        let (step, within) = (0.05, REACHES * ON_THEIR_FEET);
        let rings = (0..(within / step) as usize).map(|ring| (ring as f32 + 0.5) * step);
        let around = |metres| 2.0 * std::f32::consts::PI * metres * step;
        rings
            .map(|metres| cover.hit_by_a_shell(metres, on_his_feet) * around(metres))
            .sum()
    }

    proptest! {
        #[test]
        fn a_shell_hits_fewer_men_further_away_and_behind_cover(
            tenths in 1..600_u16, further in 0.1..20.0_f32, on_his_feet: bool,
        ) {
            let metres = f32::from(tenths) / 10.0;
            for cover in COVERS {
                let chance = |metres| cover.hit_by_a_shell(metres, on_his_feet);
                prop_assert!((0.0..=1.0).contains(&chance(metres)));
                let less = chance(metres + further);
                prop_assert!(less < chance(metres) || less == 0.0 && chance(metres) == 0.0);
                prop_assert_eq!(chance(REACHES * ON_THEIR_FEET), 0.0);
                prop_assert_eq!(chance(0.0) > 0.0, cover != Cover::Bunker);
                // Whoever lies down is safer, but nobody stands higher than his trench.
                let (stands, lies) = (cover.hit_by_a_shell(metres, true), cover.hit_by_a_shell(metres, false));
                let is_low = matches!(cover, Cover::Trench | Cover::Bunker);
                prop_assert!(stands >= lies);
                prop_assert_eq!(stands == lies, is_low || stands == 0.0);
            }
            for pair in COVERS.windows(2) {
                let [worse, better] = [pair[0], pair[1]].map(|it| it.hit_by_a_shell(metres, on_his_feet));
                prop_assert!(worse > better || worse == 0.0 && better == 0.0);
                prop_assert!(pair[0].chance_left() > pair[1].chance_left());
                prop_assert!(pair[0].shells_left() > pair[1].shells_left());
            }
        }

        #[test]
        fn men_on_their_feet_are_hit_like_others_closer_by(part in 0.0..4.0_f32) {
            let [stands, lies] = [(ON_THEIR_FEET, true), (IN_THE_OPEN, false)]
                .map(|(reach, on_his_feet)| Cover::None.hit_by_a_shell(part * reach, on_his_feet));
            prop_assert!((stands - lies).abs() < 1e-4 || (part - REACHES).abs() < 1e-3, "{stands} {lies}");
        }

        #[test]
        fn one_shell_hits_as_many_as_the_simplified_battle_says(side in 50.0..500.0_f32) {
            let area = side * side;
            for cover in [Cover::None, Cover::Trees, Cover::Trench] {
                let one = hit_by_shells(cover.shells_left(), 1.0, area) * area;
                let man_by_man = deadly(cover, false);
                prop_assert!((man_by_man / one - 1.0).abs() < 0.02, "{man_by_man} {one}");
                prop_assert!(deadly(cover, true) >= man_by_man);
            }
        }

        #[test]
        fn a_trench_and_bunkers_hide_whoever_is_in_them(
            spot in spot(), near in (quarters(-4, 4), quarters(-4, 4)), which in 0..BUNKERS.len(), lost: bool,
        ) {
            let at_a_bunker = Spot::new(BUNKERS[which].x + near.0, BUNKERS[which].z + near.1);
            let mut works = Works::new();
            works.bunkers_mut()[which].destroyed = lost;
            for spot in [spot, at_a_bunker] {
                let is_there = |it: &Bunker| !it.destroyed && it.spot.distance(spot) <= INSIDE_A_BUNKER;
                let [front, rear] = Works::trench();
                let in_the_trench =
                    (front.x..=rear.x).contains(&spot.x) && (front.z..=rear.z).contains(&spot.z);
                let expected = if works.bunkers().iter().any(is_there) {
                    Cover::Bunker
                } else if in_the_trench {
                    Cover::Trench
                } else if spot.among_trees() {
                    Cover::Trees
                } else {
                    Cover::None
                };
                prop_assert_eq!(works.cover_at(spot), expected);
                let is_low = matches!(expected, Cover::Trench | Cover::Bunker);
                prop_assert_eq!(works.is_dug_in(spot), is_low);
                // Trees had to go for a trench, and a bit around it.
                let beside = |x: f32, z: f32| {
                    (front.x - x..=rear.x + x).contains(&spot.x) && (front.z - z..=rear.z + z).contains(&spot.z)
                };
                prop_assert!(Works::cleared(spot.x, spot.z) || !beside(0.5, 0.5));
                let far = spot.x < front.x - 2.0 || spot.x > rear.x + 2.0
                    || spot.z < front.z - 2.0 || spot.z > rear.z + 2.0;
                prop_assert!(!(far && Works::cleared(spot.x, spot.z)));
            }
        }

        #[test]
        fn wire_stops_men_until_a_tank_or_a_shell_opens_it(
            spot in spot(), opened in spot(), beside in quarters(-4, 4), by_a_shell: bool,
        ) {
            let [front, rear] = Works::barbed_wire();
            let is_along = |x: f32| (front.x..=rear.x).contains(&x);
            let mut works = Works::new();
            let is_in_it = |spot: Spot| is_along(spot.x) && (front.z..=rear.z).contains(&spot.z);
            prop_assert_eq!(works.tangles(spot), is_in_it(spot));
            prop_assert_eq!(works.wire_is_ahead(spot), is_along(spot.x) && spot.z <= rear.z);
            prop_assert_eq!(works.needs_a_gap(spot), works.wire_is_ahead(spot));

            let reaches = if by_a_shell { TORN_WITHIN } else { 0.0 };
            let opens = is_along(opened.x) && (front.z - reaches..=rear.z + reaches).contains(&opened.z);
            for _ in 0..2 {
                if by_a_shell { works.shell_lands(opened) } else { works.flatten(opened) }
                // A second one finds nothing left to open.
                prop_assert_eq!(works.gaps(), if opens { &[opened.x][..] } else { &[] });
            }
            let close = Spot::new(opened.x + beside, spot.z);
            for at in [spot, close] {
                let is_open = opens && (at.x - opened.x).abs() <= Works::GAP_WIDTH / 2.0;
                prop_assert_eq!(works.tangles(at), is_in_it(at) && !is_open);
                prop_assert_eq!(works.needs_a_gap(at), works.wire_is_ahead(at) && !is_open);
            }
        }

        #[test]
        fn a_gap_takes_its_time_however_many_cut_it(
            places in prop::collection::hash_set(-8..=8_i32, 1..4), men in 1..5_u32, stops: bool,
        ) {
            // So far apart that no gap opens the wire for another.
            let places: Vec<f32> = places.into_iter().map(|it| it as f32 * 6.0).collect();
            let mut works = Works::new();
            let steps = CUTTING_TAKES.div_ceil(men);
            let cut = |works: &mut Works, steps: u32| {
                for _ in 0..steps * men {
                    places.iter().for_each(|x| works.is_cut(*x));
                }
            };
            cut(&mut works, steps - 1);
            prop_assert!(works.gaps().is_empty());
            if stops {
                // Whoever mends the wire undoes all of it.
                works.mend_the_wire();
                cut(&mut works, steps - 1);
                prop_assert!(works.gaps().is_empty());
            }
            cut(&mut works, 1);
            prop_assert_eq!(works.gaps(), &places[..]);
            let mut other = Works::new();
            other.has_the_wire_of(&works);
            prop_assert_eq!(&other, &works);
            works.mend_the_wire();
            prop_assert_eq!(works, Works::new());
        }

        #[test]
        fn men_find_the_nearest_gap(gaps in prop::collection::vec(along(), 0..6), from in along()) {
            let mut works = Works::new();
            gaps.iter().for_each(|x| works.opens_at(*x));
            let away = |gap: f32| (gap - from).abs();
            match works.nearest_gap(from) {
                None => prop_assert!(works.gaps().is_empty()),
                Some(nearest) => {
                    prop_assert!(works.gaps().contains(&nearest));
                    prop_assert!(works.gaps().iter().all(|gap| away(nearest) <= away(*gap)));
                }
            }
        }

        #[test]
        fn bunkers_are_lost_and_repaired_as_the_sector_counts_them(left in 0..5_usize, blown_up: [bool; 2], lost in 0..=2_usize) {
            let standing = |works: &Works| works.bunkers().iter().filter(|it| !it.destroyed).count();
            let mut works = Works::new();
            for left in [left, 0, left] {
                works.has_bunkers(left);
                prop_assert_eq!(standing(&works), left.min(BUNKERS.len()));
            }
            // What the sector has told is no news, and what happens here is news once.
            prop_assert_eq!(works.newly_lost(), (0, 0));
            works.has_lost(0);
            for (bunker, is_blown_up) in works.bunkers_mut().iter_mut().zip(blown_up) {
                (bunker.destroyed, bunker.is_blown_up) = (true, is_blown_up);
            }
            let many = blown_up.iter().filter(|it| **it).count();
            prop_assert_eq!(works.newly_lost(), (BUNKERS.len() - many, many));
            prop_assert_eq!(works.newly_lost(), (0, 0));
            for lost in [lost, 2, lost] {
                works.has_lost(lost);
                prop_assert_eq!(standing(&works), BUNKERS.len() - lost);
                prop_assert_eq!(works.newly_lost(), (0, 0));
            }
        }

        #[test]
        fn nothing_is_built_in_the_country(spot in spot()) {
            let mut works = in_the_country();
            prop_assert!(works.are_missing() && !Works::new().are_missing());
            prop_assert!(works.bunkers().is_empty() && works.site().is_some());
            prop_assert!(!works.tangles(spot) && !works.wire_is_ahead(spot) && !works.needs_a_gap(spot));
            works.flatten(spot);
            works.shell_lands(spot);
            prop_assert!(works.gaps().is_empty());
        }
    }

    #[test]
    fn attackers_cross_the_field_and_the_wire_before_they_reach_the_trench() {
        let [wire, behind_it] = Works::barbed_wire();
        let [trench, rear] = Works::trench();
        // The wire is out in the open, and the trench just inside the trees behind it.
        assert!(!wire.among_trees() && !behind_it.among_trees());
        assert!(wire.z < behind_it.z && behind_it.z < trench.z && trench.z < rear.z);
        assert!(trench.among_trees() && rear.z < Battlefield::SIDE / 2.0);
        // One bunker guards each half of the trench, from inside it.
        let [left, right] = BUNKERS;
        assert!(trench.x < left.x && left.x < 0.0 && 0.0 < right.x && right.x < rear.x);
        assert!(BUNKERS.iter().all(|it| (trench.z..=rear.z).contains(&it.z)));
    }
}
