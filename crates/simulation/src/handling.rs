//! How a weapon moves in the player's hands: it lags behind a turn, sways, and kicks. The bullet goes where its
//! barrel points, so a miss always has a cause that the player can see. All of it is the same for frames of
//! any length.

use std::f32::consts::TAU;

use crate::Arm;

/// A turn to the left and up, in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
    pub left: f32,
    pub up: f32,
}

/// How a weapon of 4 kg swings back to where the player looks: how often in a second, and how soon it rests.
/// A heavier one takes longer.
const SWINGS: f32 = 14.0;
const SETTLES: f32 = 0.65;
const USUAL_WEIGHT: f32 = 4.0;
/// How much of a turn the barrel stays behind, and how far it can be behind, in radians.
const LAGS: f32 = 0.35;
const LAGS_AT_MOST: f32 = 0.07;
/// How far a weapon turns up for each metre a second at which a round pushes it back, in radians.
const TURNS_UP: f32 = 0.022;
/// How much of that stays until the player pulls it down, and how fast the view follows, in parts of what is
/// left for each second. The rest comes back by itself.
const STAYS: f32 = 0.5;
const VIEW_FOLLOWS: f32 = 18.0;
const COMES_BACK: f32 = 16.0;
/// How far it goes aside at most, as part of how far it goes up. Someone right-handed is pushed to the right
/// more often.
const GOES_ASIDE: f32 = 0.35;
const TO_THE_RIGHT: f32 = 0.6;
/// How far a hit throws the barrel off, in radians. As much of it stays as of a kick.
const HIT_THROWS: f32 = 0.24;
/// For how long someone can hold their breath, and how long they need for the next time, in seconds.
const HOLDS_FOR: f32 = 6.0;
const GETS_IT_BACK_IN: f32 = 9.0;
/// How much of the sway is left then, and how much more there is for someone who has none left.
const HELD: f32 = 0.25;
const GASPS: f32 = 0.9;
/// How fast sway grows and shrinks, in parts of the difference for each second.
const STEADIES: f32 = 5.0;
/// The movements of the barrel: how often in a second to the side and up, and how much of it each makes up.
/// The first is breathing and the last a shiver. They never come together in the same way twice.
const MOVEMENTS: [(f32, f32, f32, f32); 3] = [
    (0.13, 0.55, 0.24, 0.6),
    (0.37, 0.3, 0.41, 0.25),
    (1.7, 0.15, 1.9, 0.15),
];

impl Turn {
    pub fn new(left: f32, up: f32) -> Self {
        Self { left, up }
    }

    pub fn far(self) -> f32 {
        self.left.hypot(self.up)
    }

    fn and(self, other: Self) -> Self {
        Self::new(self.left + other.left, self.up + other.up)
    }

    fn times(self, by: f32) -> Self {
        Self::new(self.left * by, self.up * by)
    }

    fn at_most(self, far: f32) -> Self {
        if self.far() > far {
            self.times(far / self.far())
        } else {
            self
        }
    }
}

/// A weight on a spring that comes back to the middle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Swing {
    at: Turn,
    goes: Turn,
}

impl Swing {
    /// Exactly where it is so many seconds later, however often that is asked in between.
    fn after(self, seconds: f32, often: f32, settles: f32) -> Self {
        let slows = settles * often;
        let turns = often * (1.0 - settles * settles).sqrt();
        let (sin, cos) = (turns * seconds).sin_cos();
        let left = (-slows * seconds).exp();
        let one = |at: f32, goes: f32| {
            let other = (goes + slows * at) / turns;
            (
                left * (at * cos + other * sin),
                left * (goes * cos - (slows * other + turns * at) * sin),
            )
        };
        let (aside, up) = (
            one(self.at.left, self.goes.left),
            one(self.at.up, self.goes.up),
        );
        Self {
            at: Turn::new(aside.0, up.0),
            goes: Turn::new(aside.1, up.1),
        }
    }
}

/// The weapon in the player's hands. Nothing of it is part of the War.
#[derive(Clone, Copy, Debug)]
pub struct Handling {
    lag: Swing,
    /// What comes back of each kick by itself, and what the view still has to follow.
    kicked: Turn,
    climbs: Turn,
    seconds: f32,
    /// How much breath is left to hold, from 0 to 1, and whether the player has to let go first.
    air: f32,
    is_spent: bool,
    /// How much of the sway there is, and how far it goes now, in radians.
    calm: f32,
    sways: f32,
}

impl Default for Handling {
    fn default() -> Self {
        Self {
            lag: Swing::default(),
            kicked: Turn::default(),
            climbs: Turn::default(),
            seconds: 0.0,
            air: 1.0,
            is_spent: false,
            calm: 1.0,
            sways: 0.0,
        }
    }
}

impl Handling {
    /// The player turns, and the barrel stays behind for a moment.
    pub fn turn(&mut self, by: Turn) {
        self.lag.at = self.lag.at.and(by.times(-LAGS)).at_most(LAGS_AT_MOST);
    }

    /// The weapon fires. `chance` is from 0 to 1, and `steadied` how much of the kick whatever holds the
    /// weapon lets through.
    pub fn kick(&mut self, arm: Arm, steadied: f32, chance: f32) {
        let up = TURNS_UP * arm.pushes_back() * steadied;
        self.is_pushed(Turn::new(
            up * GOES_ASIDE * (1.0 - TO_THE_RIGHT - chance),
            up,
        ));
    }

    /// Something hits the player, and throws their aim off. `chance` from 0 to 1 says to which side.
    pub fn is_hit(&mut self, chance: f32) {
        let (up, left) = (chance * TAU).sin_cos();
        self.is_pushed(Turn::new(left, up).times(HIT_THROWS));
    }

    fn is_pushed(&mut self, all: Turn) {
        self.kicked = self.kicked.and(all.times(1.0 - STAYS));
        self.climbs = self.climbs.and(all.times(STAYS));
    }

    /// So many seconds pass for someone whose barrel sways up to `sways` radians to each side. Returns how far
    /// the view has followed the kick.
    pub fn goes_on(&mut self, seconds: f32, arm: Arm, sways: f32, holds_breath: bool) -> Turn {
        self.seconds += seconds;
        let often = SWINGS * (USUAL_WEIGHT / arm.weighs()).sqrt();
        self.lag = self.lag.after(seconds, often, SETTLES);
        self.kicked = self.kicked.times((-COMES_BACK * seconds).exp());
        let follows = self.climbs.times(1.0 - (-VIEW_FOLLOWS * seconds).exp());
        self.climbs = self.climbs.and(follows.times(-1.0));
        self.breathes(seconds, holds_breath);
        let left = (-STEADIES * seconds).exp();
        let wanted = if self.is_holding(holds_breath) {
            HELD
        } else {
            1.0 + GASPS * (1.0 - self.air)
        };
        self.calm = wanted + (self.calm - wanted) * left;
        self.sways = sways + (self.sways - sways) * left;
        follows
    }

    fn breathes(&mut self, seconds: f32, holds: bool) {
        if !holds {
            self.is_spent = false;
        }
        let by = if self.is_holding(holds) {
            -seconds / HOLDS_FOR
        } else {
            seconds / GETS_IT_BACK_IN
        };
        self.air = (self.air + by).clamp(0.0, 1.0);
        self.is_spent |= holds && self.air == 0.0;
    }

    /// Whether the breath is held now, if the player wants that.
    pub fn is_holding(&self, wants: bool) -> bool {
        wants && !self.is_spent
    }

    /// How much breath is left to hold, from 0 to 1.
    pub fn air(&self) -> f32 {
        self.air
    }

    /// How far sway alone turns the barrel away from where the player looks.
    pub fn sway(&self) -> Turn {
        let wave = |often: f32, share: f32| share * (self.seconds * often * TAU).sin();
        let moves =
            MOVEMENTS.map(|(aside, much, up, high)| Turn::new(wave(aside, much), wave(up, high)));
        let all = moves.into_iter().fold(Turn::default(), Turn::and);
        all.times(self.sways * self.calm)
    }

    /// Where the barrel points, seen from where the player looks.
    pub fn barrel(&self) -> Turn {
        self.sway().and(self.lag.at).and(self.kicked)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::aim::tests::any_arm;

    /// In radians.
    const SAME: f32 = 1e-4;

    fn any_turn() -> impl Strategy<Value = Turn> {
        (-0.2..0.2_f32, -0.2..0.2_f32).prop_map(|(left, up)| Turn::new(left, up))
    }

    fn is_near(one: Turn, other: Turn) -> bool {
        one.and(other.times(-1.0)).far() < SAME
    }

    /// Someone who has turned and fired a moment ago.
    fn any_handling() -> impl Strategy<Value = (Handling, Arm, f32)> {
        let parts = (
            any_arm(),
            any_turn(),
            0.0..1.0_f32,
            0.0..0.03_f32,
            0.0..20.0_f32,
        );
        parts.prop_map(|(arm, turn, chance, sways, seconds)| {
            let mut handling = Handling::default();
            handling.goes_on(seconds, arm, sways, false);
            handling.turn(turn);
            handling.kick(arm, 1.0, chance);
            (handling, arm, sways)
        })
    }

    proptest! {
        #[test]
        fn frames_of_any_length_come_to_the_same(
            (start, arm, sways) in any_handling(),
            seconds in 0.01..1.0_f32,
            part in 0.1..0.9_f32,
            holds in any::<bool>(),
        ) {
            let (mut once, mut twice) = (start, start);
            let all = once.goes_on(seconds, arm, sways, holds);
            let first = twice.goes_on(seconds * part, arm, sways, holds);
            let rest = twice.goes_on(seconds * (1.0 - part), arm, sways, holds);
            prop_assert!(is_near(all, first.and(rest)));
            prop_assert!((once.air() - twice.air()).abs() < SAME);
            // Someone who catches their breath changes how much they sway along the way.
            prop_assert!(once.barrel().and(twice.barrel().times(-1.0)).far() < SAME + sways * 0.15);
        }

        #[test]
        fn the_barrel_stays_behind_a_turn_and_then_comes_back(turn in any_turn(), arm in any_arm()) {
            prop_assume!(turn.far() > 0.01);
            let mut handling = Handling::default();
            handling.turn(turn);
            let behind = handling.barrel();
            prop_assert!(behind.left * turn.left + behind.up * turn.up < 0.0);
            prop_assert!(behind.far() < turn.far());
            prop_assert!(behind.far() <= LAGS_AT_MOST + SAME);
            handling.goes_on(3.0, arm, 0.0, false);
            prop_assert!(handling.barrel().far() < SAME);
        }

        #[test]
        fn however_often_someone_turns_the_barrel_is_never_far_behind(turns in prop::collection::vec(any_turn(), 1..50)) {
            let mut handling = Handling::default();
            for turn in turns {
                handling.turn(turn);
                prop_assert!(handling.barrel().far() <= LAGS_AT_MOST + SAME);
            }
        }

        #[test]
        fn a_heavier_weapon_takes_longer_to_follow(turn in any_turn(), one in any_arm(), other in any_arm()) {
            prop_assume!(turn.far() > 0.01 && one.weighs() > other.weighs() * 1.2);
            let after_a_moment = |arm: Arm| {
                let mut handling = Handling::default();
                handling.turn(turn);
                handling.goes_on(0.05, arm, 0.0, false);
                handling.barrel().far()
            };
            prop_assert!(after_a_moment(one) > after_a_moment(other));
        }

        #[test]
        fn a_kick_goes_up_and_part_of_it_stays_until_the_player_pulls_it_down(
            arm in any_arm(),
            chance in 0.0..1.0_f32,
            steadied in 0.2..0.9_f32,
        ) {
            let fires = |steadied: f32| {
                let mut handling = Handling::default();
                handling.kick(arm, steadied, chance);
                let at_once = handling.barrel();
                let stays = handling.goes_on(3.0, arm, 0.0, false);
                (at_once, stays, handling.barrel())
            };
            let (at_once, stays, later) = fires(1.0);
            prop_assert!(at_once.up > 0.0 && stays.up > 0.0);
            prop_assert!(stays.left.abs() < stays.up && at_once.left.abs() < at_once.up);
            prop_assert!(later.far() < SAME);
            let (softer, stays_lower, _) = fires(steadied);
            prop_assert!(softer.up < at_once.up && stays_lower.up < stays.up);
        }

        #[test]
        fn a_hit_throws_the_aim_off_to_any_side_and_further_than_a_kick(
            (before, arm, _) in any_handling(), chance in 0.0..1.0_f32, steadied in 0.0..1.0_f32,
        ) {
            let thrown = |hit: f32| {
                let mut handling = before;
                handling.is_hit(hit);
                let at_once = handling.barrel().and(before.barrel().times(-1.0));
                (at_once, handling.goes_on(3.0, arm, 0.0, false), handling.barrel())
            };
            let (at_once, stays, later) = thrown(chance);
            let mut fired = before;
            fired.kick(arm, steadied, chance);
            prop_assert!(at_once.far() > fired.barrel().and(before.barrel().times(-1.0)).far());
            prop_assert!(later.far() < SAME);
            // From the other side it throws the other way, and the player has to bring it back.
            let (opposite, back, _) = thrown((chance + 0.5) % 1.0);
            prop_assert!(at_once.and(opposite).far() < SAME);
            prop_assert!(stays.and(back.times(-1.0)).far() > at_once.far() / 2.0);
        }

        #[test]
        fn kicks_go_to_both_sides_but_more_often_to_the_right(arm in any_arm(), chance in 0.0..1.0_f32) {
            let aside = |chance: f32| {
                let mut handling = Handling::default();
                handling.kick(arm, 1.0, chance);
                handling.barrel().left
            };
            prop_assert!(aside(0.0) > 0.0 && aside(1.0) < 0.0);
            prop_assert!(aside(chance) + aside(1.0 - chance) < 0.0);
        }

        #[test]
        fn sway_never_goes_further_than_it_may_and_more_sway_goes_further(
            sways in 0.001..0.03_f32,
            more in 1.1..3.0_f32,
            seconds in 2.0..500.0_f32,
        ) {
            let sway = |sways: f32| {
                let mut handling = Handling::default();
                handling.goes_on(seconds, Arm::M27, sways, false);
                handling.sway()
            };
            let usual = sway(sways);
            prop_assert!(usual.left.abs() <= sways * 1.001 && usual.up.abs() <= sways * 1.001);
            prop_assert!(sway(sways * more).far() >= usual.far());
        }

        #[test]
        fn the_barrel_keeps_moving_to_every_side(sways in 0.001..0.03_f32, from in 0.0..500.0_f32) {
            let mut handling = Handling::default();
            handling.goes_on(from + 2.0, Arm::M27, sways, false);
            let mut sides = [false; 4];
            for _ in 0..200 {
                handling.goes_on(0.1, Arm::M27, sways, false);
                let Turn { left, up } = handling.sway();
                let far = sways * 0.3;
                for (side, is_there) in sides.iter_mut().zip([left > far, left < -far, up > far, up < -far]) {
                    *side |= is_there;
                }
            }
            prop_assert_eq!(sides, [true; 4]);
        }

        #[test]
        fn held_breath_steadies_the_barrel_until_it_runs_out_and_costs_more_sway_then(
            before in 0.0..100.0_f32,
            sways in 0.001..0.03_f32,
        ) {
            let start = |seconds: f32, holds: bool| {
                let mut handling = Handling::default();
                handling.goes_on(before, Arm::M27, sways, false);
                // In frames, because the breath runs out between two of them.
                for _ in 0..(seconds / 0.05) as u32 {
                    handling.goes_on(0.05, Arm::M27, sways, holds);
                }
                handling
            };
            let soon = HOLDS_FOR / 2.0;
            prop_assert!(start(soon, true).sway().far() <= start(soon, false).sway().far());
            prop_assert!(start(soon, true).air() < start(soon, false).air());
            let late = HOLDS_FOR + 1.0;
            let spent = start(late, true);
            prop_assert!(!spent.is_holding(true));
            prop_assert!(spent.sway().far() >= start(late, false).sway().far());
        }

        #[test]
        fn whoever_has_run_out_of_breath_has_to_let_go_before_the_next_time(rests in 0.1..20.0_f32) {
            let mut handling = Handling::default();
            handling.goes_on(HOLDS_FOR * 1.01, Arm::M27, 0.01, true);
            prop_assert!(!handling.is_holding(true));
            handling.goes_on(rests, Arm::M27, 0.01, true);
            prop_assert!(!handling.is_holding(true));
            let had = handling.air();
            handling.goes_on(rests, Arm::M27, 0.01, false);
            prop_assert!(handling.is_holding(true) && handling.air() >= had && handling.air() <= 1.0);
        }
    }
}
