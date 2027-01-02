//! Everyone the Platoon Leader can see beyond their own fight: other platoons, Soviets and the dead.

use godot::prelude::*;
use simulation::{
    Battle, Formation, Into, Model, Others, Point, Shot, Side, Site, Spot, TankState, War, Weapon,
};

use crate::land::{drawn, facing, shown};
use crate::{WarSession, buffer, by_name, on_the_ground, side_name};

/// Men in a trench stand this far below the ground.
pub const IN_A_TRENCH: f32 = -0.5;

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
        // The Vickers is what the T-26 was built from.
        let mut parts = Vec::new();
        let own = (self.session.war().battle(), self.session.front().site());
        let close_by = self.real_ones_near(around, within);
        for (battle, site) in std::iter::once(own).chain(close_by) {
            for tank in battle.tanks() {
                let is_shown = if destroyed {
                    tank.state == TankState::Destroyed
                } else {
                    tank.runs()
                };
                if is_shown && (tank.model == Model::T28) == medium {
                    let heading = if turret { tank.turret } else { tank.heading };
                    let at = shown(site, tank.drawn_at(self.session.part_of_step()));
                    let basis = Basis::from_axis_angle(Vector3::UP, heading + site.turn());
                    parts.push(Transform3D::new(basis, on_the_ground(at, 0.0)));
                }
            }
        }
        if !destroyed {
            for it in self.near(around, within) {
                let tanks = it.tanks_in_it().enumerate();
                let tanks = tanks.filter(|(tank, _)| (it.model_of(*tank) == Model::T28) == medium);
                parts.extend(
                    tanks.map(|(_, at)| Transform3D::new(facing(it.faces), drawn(at, 0.0))),
                );
            }
        } else {
            let under = crate::land::point_under(around.x, around.y);
            let all = self.session.front().wrecks().iter();
            let near = all
                .filter(|it| (it.model == Model::T28) == medium && it.at.distance(under) <= within);
            parts.extend(near.map(|it| Transform3D::new(facing(it.faces), drawn(it.at, 0.0))));
        }
        buffer(parts.into_iter())
    }

    /// Where bullets have just struck something hard or the snow, five numbers each: where, how many seconds
    /// ago, and 0 for snow, 1 for wood and 2 for steel.
    #[func]
    fn landings(&self, around: Vector2, within: f32) -> PackedFloat32Array {
        let part = self.session.part_of_step();
        let front = self.session.front();
        let war = self.session.war();
        let own = std::iter::once((war.battle(), front.site(), war.steps()));
        let steps = self.session.sector().steps();
        let near = self.real_ones_near(around, within);
        let all = own.chain(near.map(|(battle, site)| (battle, site, steps)));
        let rows = all.flat_map(|(battle, site, now)| {
            let struck = battle.landings().iter().filter_map(move |it| {
                let into = match it.into {
                    Into::Snow => 0.0,
                    Into::Wood => 1.0,
                    Into::Steel => 2.0,
                    Into::Stone => 3.0,
                    Into::Body => return None,
                };
                let at = on_the_ground(shown(site, it.spot), it.above);
                let age = (it.age(now) as f32 + part) / War::STEPS_PER_SECOND as f32;
                Some([at.x, at.y, at.z, age, into])
            });
            struck.collect::<Vec<_>>()
        });
        rows.flatten().collect()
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
            let from = on_the_ground(shown(site, shot.from), above);
            let to = on_the_ground(shown(site, shot.to), shot.ends_above);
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
}

/// Whether anyone of these or their middle is this close by. Its last men can be far behind the first ones.
pub fn is_near(group: &Formation, around: Point, within: f32) -> bool {
    let middle = std::iter::once(group.at);
    let mut all = middle.chain(group.men_in_it()).chain(group.tanks_in_it());
    all.any(|at| at.distance(around) <= within)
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
        all.filter(move |it| is_near(it, around, within))
    }

    /// The fights this close by, and everyone else who is real.
    pub fn real_ones_near(
        &self,
        around: Vector2,
        within: f32,
    ) -> impl Iterator<Item = (&Battle, &Site)> {
        let around = crate::land::point_under(around.x, around.y);
        let front = self.session.front();
        let fights = front.neighbours().iter().map(|it| (it.battle(), it.site()));
        let bands = front.bands().iter().map(|it| (it.battle(), it.site()));
        // Men and tanks go on far from where their fight began.
        let is_near = move |(battle, site): &(&Battle, &Site)| {
            let men = battle.fighters().iter().map(|man| man.spot);
            let tanks = battle.tanks().iter().map(|tank| tank.spot);
            let middle = std::iter::once(Spot::new(0.0, 0.0));
            let mut all = middle.chain(men).chain(tanks);
            all.any(|spot| site.point(spot).distance(around) <= within)
        };
        fights.chain(bands).filter(is_near)
    }

    fn others_now(&self) -> impl Iterator<Item = Formation> {
        self.others_with_strides()
            .into_iter()
            .map(|it| it.formation)
    }

    /// Everyone else, and how each man of them moves.
    pub fn others_with_strides(&self) -> Vec<Others> {
        self.session.front().others(self.session.part_of_step())
    }

    /// Has the player shoot from above at whoever is drawn there now.
    pub fn shoots_among_others(&mut self, aim: Spot) {
        let others: Vec<Formation> = self.others_now().collect();
        self.session.shoots(aim, &others);
    }
}
