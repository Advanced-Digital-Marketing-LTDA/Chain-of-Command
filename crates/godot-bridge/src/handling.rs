//! The weapon in the player's hands, and how it moves there.

use godot::prelude::*;
use simulation::{Handling, Turn};

use crate::WarSession;

/// Turns are to the left and up, in radians.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct WeaponHandling {
    handling: Handling,
}

fn vector(turn: Turn) -> Vector2 {
    Vector2::new(turn.left, turn.up)
}

#[godot_api]
impl WeaponHandling {
    /// The player turns their head.
    #[func]
    fn turn(&mut self, by: Vector2) {
        self.handling.turn(Turn::new(by.x, by.y));
    }

    /// The player's weapon fires. `chance` is from 0 to 1.
    #[func]
    fn kick(&mut self, war: Gd<WarSession>, sights: bool, rests: bool, chance: f32) {
        let war = war.bind();
        let steadied = war.lets_a_kick_through(sights, rests);
        self.handling.kick(war.kit().arm, steadied, chance);
    }

    /// The player is hit. `chance` from 0 to 1 says to which side that throws their aim.
    #[func]
    fn is_hit(&mut self, chance: f32) {
        self.handling.is_hit(chance);
    }

    /// So many seconds pass. Returns how far the view follows the last kicks.
    #[func]
    fn goes_on(
        &mut self,
        seconds: f32,
        war: Gd<WarSession>,
        sights: bool,
        rests: bool,
        holds_breath: bool,
    ) -> Vector2 {
        let war = war.bind();
        let sways = war.sways(sights, rests);
        let arm = war.kit().arm;
        vector(self.handling.goes_on(seconds, arm, sways, holds_breath))
    }

    /// Where the barrel points, seen from where the player looks.
    #[func]
    fn barrel(&self) -> Vector2 {
        vector(self.handling.barrel())
    }

    /// How much breath is left to hold, from 0 to 1.
    #[func]
    fn air(&self) -> f32 {
        self.handling.air()
    }

    #[func]
    fn is_holding_breath(&self, wants: bool) -> bool {
        self.handling.is_holding(wants)
    }
}
