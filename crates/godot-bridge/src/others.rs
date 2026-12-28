//! Everyone the Platoon Leader can see beyond their own fight: other platoons, Soviets and the dead.

use godot::prelude::*;
use simulation::{Dead, Formation, Front, Point, Side, UnitBattle};

use crate::land::{drawn, facing};
use crate::{WarSession, buffer, by_name, side_name};

/// Whoever is further than this from where they were a moment ago is someone else.
const SAME_WITHIN: f32 = 150.0;
/// Men in a trench stand this far below the ground.
pub const IN_A_TRENCH: f32 = -0.5;

/// The sector moves everyone every few seconds. Until it does again, they are drawn on their way from
/// where they were before.
#[derive(Default)]
pub struct Others {
    moved_at: u64,
    were: Vec<Formation>,
    are: Vec<Formation>,
}

impl Others {
    pub fn follow(&mut self, front: &Front) {
        let moved_at = front.sector().steps() / UnitBattle::PIECE;
        if self.are.is_empty() || moved_at != self.moved_at {
            self.moved_at = moved_at;
            self.were = std::mem::replace(&mut self.are, front.others_in_sight());
        }
    }

    /// Everyone with where the middle of them is now. `part` is how much of the time until the next move
    /// is over.
    fn now(&self, part: f32) -> impl Iterator<Item = (&Formation, Point)> {
        self.are.iter().map(move |now| {
            let same = |it: &&Formation| (it.side, it.number) == (now.side, now.number);
            let was = self.were.iter().find(same).map(|it| it.at);
            let was = was.filter(|was| was.distance(now.at) < SAME_WITHIN);
            (now, was.map_or(now.at, |was| was.towards(now.at, part)))
        })
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// The men of one side within so many metres of a drawn x and z, for a life-size mesh that faces -z.
    /// They are the buffer of a MultiMesh, and so are the others below.
    #[func]
    fn other_men(&self, side: GString, around: Vector2, within: f32) -> PackedFloat32Array {
        let side = by_name(&side, &[Side::Finns, Side::Soviets], side_name);
        let near = self.near(around, within).filter(|(it, _)| it.side == side);
        buffer(near.flat_map(|(it, middle)| {
            let above = if it.in_a_trench { IN_A_TRENCH } else { 0.0 };
            it.men_around(middle)
                .map(move |man| Transform3D::new(facing(it.faces), drawn(man, above)))
        }))
    }

    #[func]
    fn other_tanks(&self, around: Vector2, within: f32) -> PackedFloat32Array {
        let near = self.near(around, within);
        buffer(near.flat_map(|(it, middle)| {
            it.tanks_around(middle)
                .map(move |tank| Transform3D::new(facing(it.faces), drawn(tank, 0.0)))
        }))
    }

    /// Those of one side who fell today, lying on their backs.
    #[func]
    fn other_dead(&self, side: GString, around: Vector2, within: f32) -> PackedFloat32Array {
        let side = by_name(&side, &[Side::Finns, Side::Soviets], side_name);
        let around = crate::land::point_under(around.x, around.y);
        let near = |it: &&Dead| it.side == side && it.at.distance(around) <= within;
        let dead = self.session.front().others_dead().iter().filter(near);
        buffer(dead.map(|it| {
            // Each one lies his own way.
            let turn = it.at.east * 7.0 + it.at.north * 3.0;
            Transform3D::new(lying(facing(turn)), drawn(it.at, LIES_AT))
        }))
    }
}

/// How high the middle of someone lies who has fallen.
pub const LIES_AT: f32 = 0.2;

pub fn lying(facing: Basis) -> Basis {
    facing * Basis::from_axis_angle(Vector3::RIGHT, std::f32::consts::FRAC_PI_2)
}

impl WarSession {
    fn near(&self, around: Vector2, within: f32) -> impl Iterator<Item = (&Formation, Point)> {
        let around = crate::land::point_under(around.x, around.y);
        let steps = self.session.sector().steps() % UnitBattle::PIECE;
        let part = (steps as f32 + self.session.part_of_step()) / UnitBattle::PIECE as f32;
        let all = self.others.now(part);
        all.filter(move |(_, middle)| middle.distance(around) <= within)
    }
}
