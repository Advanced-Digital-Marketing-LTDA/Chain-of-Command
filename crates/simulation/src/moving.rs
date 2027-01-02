//! How the player gets about on their own feet: how fast, how soon they are at that pace, and over what. Men
//! of the AI have their own rules in `footwork`.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Fighter, MARCH, Spot, pace};
use crate::footwork::Stance;
use crate::terrain::Ground;
use crate::war::steps_in;

const JOGS: f32 = pace(3.5);
pub(crate) const SPRINTS: f32 = pace(5.0);
/// The same for someone who crouches, and for someone who crawls.
const CROUCHED: [f32; 3] = [pace(0.9), pace(1.4), pace(2.2)];
const CROUCHING_ON_A_MARCH: f32 = 0.4;
const CRAWLS: [f32; 3] = [pace(0.4), pace(0.7), pace(0.9)];
/// How much faster the player gets in each step, and how much slower once they want to stop.
const SPEEDS_UP: f32 = pace(0.45);
const SLOWS_DOWN: f32 = pace(0.7);
/// Whoever is faster than this loses their breath.
const TIRES_FROM: f32 = pace(2.0);
/// From how many centimetres on snow is deep, and how many more are the worst there is.
const DEEP_SNOW: f32 = 40.0;
const DEEPEST: f32 = 40.0;
/// How much of the pace the deepest snow takes, and how much more of the breath.
const SNOW_SLOWS: f32 = 0.5;
const SNOW_TIRES: f32 = 1.0;
/// How long it takes to climb out of a trench, and with a jump.
const CLIMBS: u64 = steps_in(1);
const CLIMBS_WITH_A_JUMP: u64 = CLIMBS / 2;
/// How long a jump takes, how high it goes, in metres, and the breath that it costs.
const JUMP_TAKES: u64 = 14;
const JUMPS: f32 = 0.45;
const JUMP_COSTS: f32 = 0.06;
/// How far to the side someone's head is who leans, in metres, and how much of that they get there in a step.
const LEANS: f32 = 0.4;
const LEANS_IN_A_STEP: f32 = 0.2;

/// How fast the player wants to go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gait {
    Walks,
    #[default]
    Jogs,
    Sprints,
}

/// What the player does with their legs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Moves {
    gait: Gait,
    lies: bool,
    /// How far they have got in a step, and which way.
    speed: Spot,
    /// For how many steps they have been climbing out, or have been in the air.
    climbs: u64,
    jumps: u64,
    /// From -1 to the left to 1 to the right, now and in the end.
    leans: f32,
    wants_to_lean: f32,
}

impl Moves {
    fn pace(&self, crouches: bool) -> f32 {
        let gait = self.gait as usize;
        match () {
            () if self.lies => CRAWLS[gait],
            () if crouches => CROUCHED[gait],
            () => [MARCH, JOGS, SPRINTS][gait],
        }
    }

    /// Nothing that they did somewhere else goes on.
    pub(crate) fn stand_still(&mut self) {
        *self = Self::default();
    }

    /// The ground is measured from elsewhere now, and turned by this much.
    pub(crate) fn are_turned(&mut self, turned: impl Fn(Spot) -> Spot) {
        let (from, to) = (turned(Spot::new(0.0, 0.0)), turned(self.speed));
        self.speed = Spot::new(to.x - from.x, to.z - from.z);
    }
}

/// From one speed towards another, by no more than this.
fn eased(from: Spot, to: Spot, by: f32) -> Spot {
    let off = from.distance(to);
    if off <= by {
        to
    } else {
        from.between(to, by / off)
    }
}

impl Battle {
    pub(crate) fn goes_at(&mut self, gait: Gait) {
        self.moves.gait = gait;
    }

    /// Whoever lies down doesn't crouch any more.
    pub(crate) fn lie_down(&mut self, lies: bool) {
        self.moves.lies = lies;
        self.crouches &= !lies;
    }

    /// Whether the player has lain down.
    pub fn lies(&self) -> bool {
        self.moves.lies
    }

    /// -1 is as far to the left as anyone can, and 1 to the right.
    pub(crate) fn lean(&mut self, side: f32) {
        self.moves.wants_to_lean = side.clamp(-1.0, 1.0);
    }

    /// How far the player leans now, and how far that puts their head to the side, in metres.
    pub fn leans(&self) -> f32 {
        self.moves.leans
    }

    pub fn leans_by(&self) -> f32 {
        self.moves.leans * LEANS
    }

    /// Where the player's head and weapon are if they look this way.
    pub(crate) fn leans_to(&self, heading: f32) -> Spot {
        let (sin, cos) = heading.sin_cos();
        let (spot, by) = (self.player().spot, self.leans_by());
        Spot::new(spot.x + cos * by, spot.z - sin * by)
    }

    /// Someone who crouches or lies gets up first.
    pub(crate) fn jump(&mut self) {
        let player = self.player_index();
        if self.crouches || self.moves.lies {
            (self.crouches, self.moves.lies) = (false, false);
            return;
        }
        let man = &mut self.fighters[player];
        if self.moves.jumps == 0 && !man.is_down() && man.breath >= JUMP_COSTS {
            man.breath -= JUMP_COSTS;
            self.moves.jumps = 1;
        }
    }

    /// How high the player is above the ground because they jump, in metres.
    pub fn jumps_by(&self) -> f32 {
        let part = self.moves.jumps as f32 / JUMP_TAKES as f32;
        4.0 * JUMPS * part * (1.0 - part)
    }

    /// How much of their climb out of a trench the player has behind them, from 0 to 1.
    pub(crate) fn climbed(&self) -> f32 {
        self.moves.climbs as f32 / CLIMBS as f32
    }

    /// How deep the snow is for someone here, from 0 where it doesn't hinder them to 1.
    pub(crate) fn deep_snow(&self, spot: Spot, now: u64) -> f32 {
        let Some(site) = self.works.site().filter(|_| !self.works.is_dug_in(spot)) else {
            return 0.0;
        };
        let (land, at) = (site.land(), site.point(spot));
        let is_clear = matches!(
            land.ground.ground(at),
            Ground::Road | Ground::Village | Ground::Ice
        );
        if is_clear {
            return 0.0;
        }
        ((land.weather(at, now).snow - DEEP_SNOW) / DEEPEST).clamp(0.0, 1.0)
    }

    /// Where the player is going in this step if they want to go this way, how fast, and how hard it is for
    /// them, where a sprint is 1. On a march they keep the pace of the others.
    pub(crate) fn player_goes(
        &mut self,
        man: &Fighter,
        way: Spot,
        marches: Option<f32>,
        now: u64,
    ) -> (Spot, f32, f32) {
        let here = man.spot;
        let ahead = |by: Spot| Spot::new(here.x + by.x, here.z + by.z);
        let moves = &mut self.moves;
        moves.jumps = (moves.jumps + u64::from(moves.jumps > 0)) % JUMP_TAKES;
        let can_lean = !moves.lies && moves.gait != Gait::Sprints && !man.is_down();
        let leans = if can_lean { moves.wants_to_lean } else { 0.0 };
        let off = leans - moves.leans;
        moves.leans += off.clamp(-LEANS_IN_A_STEP, LEANS_IN_A_STEP);
        if let Some(pace) = marches {
            (moves.speed, moves.climbs) = (Spot::new(0.0, 0.0), 0);
            let slow = match self.players_stance() {
                Stance::Up => 1.0,
                _ => CROUCHING_ON_A_MARCH,
            };
            return (self.on_the_ground(ahead(way)), pace * slow, 0.0);
        }
        let far = way.x.hypot(way.z);
        let wants = if far > 0.0 && !man.is_down() {
            self.moves.pace(self.crouches)
        } else {
            0.0
        };
        let snow = self.deep_snow(here, now);
        let pace = wants * (1.0 - SNOW_SLOWS * snow);
        let wanted = Spot::new(
            way.x / far.max(f32::EPSILON) * pace,
            way.z / far.max(f32::EPSILON) * pace,
        );
        // In the air nobody can turn or stop.
        if self.moves.jumps == 0 {
            let by = if wants > 0.0 { SPEEDS_UP } else { SLOWS_DOWN };
            self.moves.speed = eased(self.moves.speed, wanted, by);
        }
        let there = self.on_the_ground(ahead(self.moves.speed));
        let climbs_out = self.works.is_dug_in(here) && !self.works.is_dug_in(there);
        if climbs_out {
            let takes = if self.moves.jumps > 0 {
                CLIMBS_WITH_A_JUMP
            } else {
                CLIMBS
            };
            self.moves.climbs += 1;
            if self.moves.climbs < takes {
                return (here, 0.0, 1.0);
            }
        }
        self.moves.climbs = 0;
        let hard = (wants - TIRES_FROM).max(0.0) / (SPRINTS - TIRES_FROM);
        let wades = if wants > 0.0 { SNOW_TIRES * snow } else { 0.0 };
        let speed = self.moves.speed;
        (
            there,
            speed.x.hypot(speed.z),
            (hard * hard) * (1.0 + wades) + 0.2 * wades,
        )
    }

    /// How low the player keeps, if it is their own choice.
    pub(crate) fn players_stance(&self) -> Stance {
        match () {
            () if self.moves.lies => Stance::Lies,
            () if self.crouches => Stance::Kneels,
            () => Stance::Up,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::aim::tests::alone;
    use crate::terrain::Point;
    use crate::{Land, SeededRandom, Site, Works};

    const NOW: u64 = 1_000;

    fn gait() -> impl Strategy<Value = Gait> {
        prop::sample::select(vec![Gait::Walks, Gait::Jogs, Gait::Sprints])
    }

    fn stance() -> impl Strategy<Value = Stance> {
        prop::sample::select(vec![Stance::Up, Stance::Kneels, Stance::Lies])
    }

    fn keeps(stance: Stance) -> Battle {
        let mut battle = alone();
        battle.next_wave_at = u64::MAX;
        battle.crouch(stance == Stance::Kneels);
        battle.lie_down(stance == Stance::Lies);
        battle
    }

    fn goes(battle: &mut Battle, way: Spot, steps: u64) -> f32 {
        let from = battle.player().spot;
        battle.walk(way);
        (0..steps).for_each(|step| battle.move_everyone(NOW + step));
        battle.player().spot.distance(from)
    }

    fn towards(heading: f32) -> Spot {
        Spot::new(heading.sin(), heading.cos())
    }

    proptest! {
        #[test]
        fn a_faster_gait_and_a_higher_stance_get_further_and_cost_more_breath(
            gait in gait(), stance in stance(), heading in -3.0..3.0_f32, steps in 20..100_u64,
        ) {
            let after = |gait: Gait, stance: Stance| {
                let mut battle = keeps(stance);
                battle.goes_at(gait);
                (goes(&mut battle, towards(heading), steps), battle.player_breath())
            };
            let (far, breath) = after(gait, stance);
            if gait != Gait::Sprints {
                let (further, less) = after(if gait == Gait::Walks { Gait::Jogs } else { Gait::Sprints }, stance);
                prop_assert!(further > far && less <= breath);
            }
            if stance != Stance::Up {
                let higher = if stance == Stance::Lies { Stance::Kneels } else { Stance::Up };
                let (further, less) = after(gait, higher);
                prop_assert!(further > far && less <= breath);
            }
            prop_assert_eq!(breath < 1.0, stance == Stance::Up && gait != Gait::Walks || stance == Stance::Kneels && gait == Gait::Sprints);
        }

        /// The pace changes a little in each step, so that starting, turning and stopping take a moment.
        #[test]
        fn nobody_starts_turns_or_stops_at_once(
            gait in gait(), ways in proptest::collection::vec((any::<bool>(), -3.0..3.0_f32), 1..6), steps in 1..20_u64,
        ) {
            let mut battle = keeps(Stance::Up);
            battle.goes_at(gait);
            let mut last = Spot::new(0.0, 0.0);
            for (goes_on, heading) in ways {
                battle.walk(if goes_on { towards(heading) } else { Spot::new(0.0, 0.0) });
                for step in 0..steps {
                    battle.move_everyone(NOW + step);
                    let man = battle.player();
                    let now = Spot::new(man.spot.x - man.was.x, man.spot.z - man.was.z);
                    prop_assert!(now.distance(last) <= SLOWS_DOWN + 1e-4);
                    last = now;
                }
            }
            goes(&mut battle, Spot::new(0.0, 0.0), 20);
            prop_assert_eq!(battle.player().spot, battle.player().was);
        }

        /// Snow that isn't deep hinders nobody.
        #[test]
        fn deeper_snow_slows_and_tires(
            (east, north) in (500..3_500_i32, 500..3_500_i32), seed in 0..50_u64, day in 0..100_u64, steps in 20..60_u64,
        ) {
            let land = Land::summa().in_the_winter_of(seed);
            let at = Point { east: east as f32, north: north as f32 };
            let now = day * crate::day::DAY;
            let mut battle = keeps(Stance::Up);
            battle.works = Works::on(Site::in_the_country(land, at, 0.0));
            let (from, clear) = (battle.player().spot, goes(&mut keeps(Stance::Up), towards(0.0), steps));
            let deep = battle.deep_snow(from, now);
            let lies = land.weather(battle.works.site().unwrap().point(from), now).snow;
            prop_assert!(lies > DEEP_SNOW || deep == 0.0);
            battle.walk(towards(0.0));
            let mut hard = 0.0;
            for _ in 0..steps {
                let man = *battle.player();
                let (to, _, effort) = battle.player_goes(&man, towards(0.0), None, now);
                let player = battle.player_index();
                battle.fighters[player].spot = to;
                hard = effort;
            }
            let far = battle.player().spot.distance(from);
            if deep > 0.0 {
                prop_assert!(far < clear);
            }
            let usual = ((JOGS - TIRES_FROM) / (SPRINTS - TIRES_FROM)).powi(2);
            prop_assert!(hard >= usual - 1e-4);
        }

        #[test]
        fn climbing_out_of_a_trench_takes_time_and_less_with_a_jump(gait in gait(), jumps: bool) {
            let out_after = |jumps: bool| {
                let mut battle = keeps(Stance::Up);
                let player = battle.player_index();
                let edge = crate::Works::trench()[0].z;
                battle.fighters[player].spot = Spot::new(0.0, edge + 0.3);
                battle.goes_at(gait);
                battle.walk(Spot::new(0.0, -1.0));
                let mut eyes = battle.player_eyes();
                for step in 0..100 {
                    if jumps && battle.climbed() > 0.0 {
                        battle.jump();
                    }
                    battle.move_everyone(NOW + step);
                    if !battle.works.is_dug_in(battle.player().spot) {
                        return step;
                    }
                    // They get higher on the way.
                    assert!(battle.player_eyes() >= eyes - 1e-4 || jumps);
                    eyes = battle.player_eyes();
                }
                unreachable!()
            };
            prop_assert!(out_after(false) >= CLIMBS);
            prop_assert!(out_after(true) < out_after(false));
            let mut inside = keeps(Stance::Up);
            let player = inside.player_index();
            inside.fighters[player].spot = Spot::new(0.0, crate::Works::trench()[0].z - 0.3);
            inside.goes_at(gait);
            // Nobody has to climb to get in.
            goes(&mut inside, Spot::new(0.0, 1.0), CLIMBS);
            prop_assert!(inside.works.is_dug_in(inside.player().spot));
        }

        #[test]
        fn a_jump_goes_up_and_comes_down_once_and_costs_breath(stance in stance(), down: bool, breath in 0.0..1.0_f32) {
            let mut battle = keeps(stance);
            let player = battle.player_index();
            battle.fighters[player].breath = breath;
            battle.fighters[player].down_for = if down { 1_000 } else { 0 };
            battle.jump();
            let (left, jumps) = (battle.player_breath(), stance == Stance::Up && !down && breath >= JUMP_COSTS);
            prop_assert_eq!(left < breath, jumps);
            // Whoever was low has got up.
            prop_assert_eq!(battle.players_stance(), Stance::Up);
            let heights: Vec<f32> = (0..2 * JUMP_TAKES).map(|step| {
                battle.move_everyone(NOW + step);
                battle.jumps_by()
            }).collect();
            let highest = heights.iter().copied().fold(0.0, f32::max);
            prop_assert_eq!(highest > 0.8 * JUMPS, jumps);
            prop_assert!(highest <= JUMPS && heights[JUMP_TAKES as usize..].iter().all(|it| *it == 0.0));
        }

        /// The bullet then starts from there.
        #[test]
        fn whoever_leans_has_their_head_to_that_side(
            side in -2.0..2.0_f32, heading in -3.0..3.0_f32, stance in stance(), gait in gait(),
        ) {
            let mut battle = keeps(stance);
            battle.goes_at(gait);
            battle.lean(side);
            goes(&mut battle, Spot::new(0.0, 0.0), 10);
            let can = stance != Stance::Lies && gait != Gait::Sprints;
            let by = if can { side.clamp(-1.0, 1.0) * LEANS } else { 0.0 };
            prop_assert!((battle.leans_by() - by).abs() < 1e-4);
            battle.player_fires(crate::Look { heading, pitch: 0.0 }, NOW, &mut SeededRandom::new(1));
            let from = battle.shots.last().unwrap().from;
            let (here, ahead) = (battle.player().spot, Spot::new(-heading.sin(), -heading.cos()));
            let off = Spot::new(from.x - here.x, from.z - here.z);
            // To the right of where they look, and never ahead.
            prop_assert!((off.x * -ahead.z + off.z * ahead.x - by).abs() < 1e-3);
            prop_assert!((off.x * ahead.x + off.z * ahead.z).abs() < 1e-3);
            battle.lean(0.0);
            goes(&mut battle, Spot::new(0.0, 0.0), 10);
            prop_assert_eq!(battle.leans_by(), 0.0);
        }
    }
}
