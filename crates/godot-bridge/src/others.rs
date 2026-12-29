//! Everyone the Platoon Leader can see beyond their own fight: other platoons, Soviets and the dead.

use godot::prelude::*;
use simulation::{
    Battle, Dead, Formation, Front, Hit, Model, Session, Shot, Side, Site, Spot, TankState,
    UnitBattle, War, Weapon,
};

use crate::land::{drawn, facing};
use crate::{WarSession, buffer, by_name, on_the_ground, side_name, vector};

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

    /// The player has hit one of them, who falls at once.
    fn lose(&mut self, hit: Hit) {
        let mut soviets = self.are.iter_mut().filter(|it| it.side == Side::Soviets);
        if let Some(group) = soviets.find(|it| it.number == hit.number) {
            group.loses(hit);
        }
    }

    /// Everyone where they are now. `part` is how much of the time until the next move is over.
    fn now(&self, part: f32) -> impl Iterator<Item = Formation> {
        self.are.iter().map(move |now| {
            let same = |it: &&Formation| (it.side, it.number) == (now.side, now.number);
            let was = self.were.iter().find(same);
            let was = was.filter(|was| was.at.distance(now.at) < SAME_WITHIN);
            was.map_or_else(|| now.clone(), |was| was.on_the_way_to(now, part))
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
        let near = self.near(around, within).filter(|it| it.side == side);
        let men = near.flat_map(|it| {
            let (basis, above) = if it.lies_down {
                (prone(facing(it.faces)), LIES_AT)
            } else if it.runs_back {
                (facing(it.faces + std::f32::consts::PI), 0.0)
            } else {
                let above = if it.in_a_trench { IN_A_TRENCH } else { 0.0 };
                (facing(it.faces), above)
            };
            let men: Vec<_> = it.men_in_it().collect();
            men.into_iter()
                .map(move |man| Transform3D::new(basis, drawn(man, above)))
        });
        let real = self.real_ones_near(around, within).flat_map(|it| {
            let men = it.0.fighters().iter();
            let men = men.filter(|man| !man.fallen && man.is_here());
            let men = men.filter(|man| man.role.is_soviet() == (side == Side::Soviets));
            men.map(move |man| self.transform_in(it, man))
        });
        buffer(men.chain(real))
    }

    /// The hulls or the turrets of all T-26 or T-28 tanks, or what is left of them.
    #[func]
    fn tank_parts(
        &self,
        medium: bool,
        turret: bool,
        destroyed: bool,
        around: Vector2,
        within: f32,
    ) -> PackedFloat32Array {
        let model = if medium { Model::T28 } else { Model::T26 };
        let mut parts = Vec::new();
        let own = (self.session.war().battle(), self.session.front().site());
        let close_by = self.real_ones_near(around, within);
        for (battle, site) in std::iter::once(own).chain(close_by) {
            for tank in battle.tanks() {
                let shown = if destroyed {
                    tank.state == TankState::Destroyed
                } else {
                    tank.runs()
                };
                if shown && tank.model == model {
                    let heading = if turret { tank.turret } else { tank.heading };
                    let at = vector(site.drawn(tank.drawn_at(self.session.part_of_step())));
                    let basis = Basis::from_axis_angle(Vector3::UP, heading + site.turn());
                    parts.push(Transform3D::new(basis, on_the_ground(at, 0.0)));
                }
            }
        }
        if !destroyed {
            for it in self.near(around, within) {
                let tanks = it.tanks_in_it().enumerate();
                let tanks = tanks.filter(|(tank, _)| it.model_of(*tank) == model);
                parts.extend(
                    tanks.map(|(_, at)| Transform3D::new(facing(it.faces), drawn(at, 0.0))),
                );
            }
        }
        buffer(parts.into_iter())
    }

    /// Every shot that can be seen now, eight numbers each: from where, to where, how many seconds ago,
    /// and 0 for a rifle, 1 for a machine gun, 2 for a cannon, 3 for a charge and 4 for a grenade. The player's own rifle
    /// is left out if they see through its sights.
    #[func]
    fn gunfire(&self, around: Vector2, within: f32, in_first_person: bool) -> PackedFloat32Array {
        let part = self.session.part_of_step();
        let row = |from: Vector3, to: Vector3, weapon: Weapon, age: u64| {
            let age = (age as f32 + part) / War::STEPS_PER_SECOND as f32;
            [
                from.x,
                from.y,
                from.z,
                to.x,
                to.y,
                to.z,
                age,
                weapon as u8 as f32,
            ]
        };
        let war = self.session.war();
        let battle = war.battle();
        let at = battle.player().spot;
        let is_seen = |shot: &&Shot| {
            !(in_first_person && shot.weapon == Weapon::Rifle && shot.from.distance(at) < 0.5)
        };
        let seen = |battle: &Battle, site: &Site, shot: &Shot, now: u64| {
            let mut tanks = battle.tanks().iter();
            let of_a_tank = tanks.any(|tank| tank.spot.distance(shot.from) < 1.0);
            let above = if of_a_tank { 1.9 } else { 0.9 };
            let from = on_the_ground(vector(site.drawn(shot.from)), above);
            let to = on_the_ground(vector(site.drawn(shot.to)), shot.ends_above);
            row(from, to, shot.weapon, shot.age(now))
        };
        let site = self.session.front().site();
        let own = battle.shots().iter().filter(is_seen);
        let own = own.map(|shot| seen(battle, site, shot, war.steps()));
        let mut all: Vec<f32> = own.flatten().collect();
        for it in self.real_ones_near(around, within) {
            let now = self.session.sector().steps();
            let shots = it.0.shots().iter();
            all.extend(shots.flat_map(|shot| seen(it.0, it.1, shot, now)));
        }
        let others: Vec<Formation> = self.near(around, within).collect();
        let now = self.session.sector().steps();
        for one in &others {
            let fights = |it: &&Formation| it.side != one.side && one.fights == Some(it.number);
            if let Some(enemy) = others.iter().find(fights) {
                all.extend(one.shots_at(enemy, now).flat_map(|shot| {
                    let (from, to) = (drawn(shot.from, shot.above), drawn(shot.to, 0.6));
                    row(from, to, shot.weapon, shot.age)
                }));
            }
        }
        all.into_iter().collect()
    }

    /// Those of one side who fell today, lying on their backs.
    #[func]
    fn other_dead(&self, side: GString, around: Vector2, within: f32) -> PackedFloat32Array {
        let side = by_name(&side, &[Side::Finns, Side::Soviets], side_name);
        let real = self.real_ones_near(around, within).flat_map(|it| {
            let men = it.0.fighters().iter();
            let men = men.filter(|man| man.fallen && man.is_here());
            let men = men.filter(|man| man.role.is_soviet() == (side == Side::Soviets));
            men.map(move |man| self.transform_in(it, man))
        });
        let around = crate::land::point_under(around.x, around.y);
        let near = |it: &&Dead| it.side == side && it.at.distance(around) <= within;
        let dead = self.session.front().others_dead().iter().filter(near);
        let dead = dead.map(|it| {
            // Each one lies his own way.
            let turn = it.at.east * 7.0 + it.at.north * 3.0;
            Transform3D::new(lying(facing(turn)), drawn(it.at, LIES_AT))
        });
        buffer(dead.chain(real))
    }
}

/// How high the middle of someone lies who has fallen.
pub const LIES_AT: f32 = 0.2;

pub fn lying(facing: Basis) -> Basis {
    facing * Basis::from_axis_angle(Vector3::RIGHT, std::f32::consts::FRAC_PI_2)
}

/// On his front, with his head towards the enemy.
pub fn prone(facing: Basis) -> Basis {
    facing * Basis::from_axis_angle(Vector3::RIGHT, -std::f32::consts::FRAC_PI_2)
}

impl WarSession {
    fn near(&self, around: Vector2, within: f32) -> impl Iterator<Item = Formation> {
        let around = crate::land::point_under(around.x, around.y);
        let all = self.others_now();
        all.filter(move |it| it.at.distance(around) <= within)
    }

    /// The fights this close by, and everyone else who is real.
    fn real_ones_near(
        &self,
        around: Vector2,
        within: f32,
    ) -> impl Iterator<Item = (&Battle, &Site)> {
        let around = crate::land::point_under(around.x, around.y);
        let front = self.session.front();
        let fights = front.neighbours().iter().map(|it| (it.battle(), it.site()));
        let bands = front.bands().iter().map(|it| (it.battle(), it.site()));
        let is_near = move |site: &Site| site.point(Spot::new(0.0, 0.0)).distance(around) <= within;
        fights.chain(bands).filter(move |(_, site)| is_near(site))
    }

    fn others_now(&self) -> impl Iterator<Item = Formation> {
        let steps = self.session.sector().steps() % UnitBattle::PIECE;
        let part = (steps as f32 + self.session.part_of_step()) / UnitBattle::PIECE as f32;
        self.others.now(part)
    }

    /// Has the player shoot in some way at everyone where they are drawn now.
    pub fn shoots_among_others(
        &mut self,
        shoots: impl FnOnce(&mut Session, &[Formation]) -> Option<Hit>,
    ) {
        let others: Vec<Formation> = self.others_now().collect();
        if let Some(hit) = shoots(&mut self.session, &others) {
            self.others.lose(hit);
        }
    }
}
