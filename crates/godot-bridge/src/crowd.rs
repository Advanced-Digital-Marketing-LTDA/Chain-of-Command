//! Everyone as they are drawn: where each man is, in which pose, and how fast he moves.

use godot::prelude::*;
use simulation::{Battle, Cover, DEEP, Fighter, Others, Role, Side, Site, Stance, War};

use crate::land::{drawn, facing, point_under, shown};
use crate::others::{IN_A_TRENCH, is_near};
use crate::{WarSession, buffer, on_the_ground, rows};

/// The poses in the order that art/men.py gives them.
#[derive(Clone, Copy)]
enum Pose {
    Ready,
    Aims,
    InTrench,
    Crouches,
    Prone,
    /// The first of `WAYS_TO_LIE`.
    Dead,
    /// The first of eight moments, after those of walking and running.
    Digs = 25,
}

const WAYS_TO_LIE: u32 = 4;
/// Whoever is this close to the middle of a foxhole is in it, in metres.
const IN_A_HOLE: f32 = 0.7;
/// Less than this much of a hole hides nobody who stands in it.
const CROUCHES_BELOW: f32 = 0.5;
/// Where the feet of someone are who aims over the edge of his hole, in metres.
const LOOKS_OUT: f32 = -0.55;
/// Whoever stands or lies in a trench does so this far above the ground, on its floor.
const FLOOR: f32 = 0.05;
/// Metres a second below which nobody lifts his feet.
const STANDS: f32 = 0.15;
/// How far around a dead man the snow is red, in metres, at least and at most.
const BLEEDS: [f32; 2] = [0.6, 1.1];
/// How much bloodier each wound makes someone's clothes.
const A_WOUND: f32 = 0.45;

/// How much further off than asked for a fight or a group is still looked through, in metres.
const SPREADS: f32 = 250.0;

/// One man, ready to be drawn.
struct Man {
    at: Transform3D,
    pose: f32,
    /// In metres a second.
    speed: f32,
    /// From 0 to 1, always the same for him and different for the next one.
    who: f32,
    /// How bloody his clothes are, from 0 to 1.
    bloody: f32,
}

impl Man {
    fn is_dead(&self) -> bool {
        let first = Pose::Dead as u32 as f32;
        (first..first + WAYS_TO_LIE as f32).contains(&self.pose)
    }

    fn is_within(&self, around: Vector2, [nearest, furthest]: [f32; 2]) -> bool {
        let away = Vector2::new(self.at.origin.x, self.at.origin.z).distance_to(around);
        (nearest..furthest).contains(&away)
    }

    /// Someone who lies where he fell, his own way.
    fn dead(place: Vector3, turned: f32, who: f32) -> Self {
        let way = (who * 97.0).fract() * WAYS_TO_LIE as f32;
        Self {
            at: Transform3D::new(Basis::from_axis_angle(Vector3::UP, turned), place),
            pose: Pose::Dead as u8 as f32 + way.floor(),
            speed: 0.0,
            who,
            bloody: 1.0,
        }
    }
}

/// A number from 0 to 1 for this one and that one.
fn who(one: usize, other: usize) -> f32 {
    ((one * 31 + other) as f32 * 0.618_034).fract()
}

/// The rows of a MultiMesh with custom data: where he is, the pose, the speed and his own number.
fn numbers(men: impl Iterator<Item = Man>) -> PackedFloat32Array {
    let numbers = men.flat_map(|man| {
        let place = rows(man.at).into_iter().flatten();
        place.chain([man.pose, man.speed, man.who, man.bloody])
    });
    numbers.collect()
}

fn kind_of(fighter: &Fighter) -> &'static str {
    match fighter.role {
        _ if fighter.by_hand => "player",
        Role::Leader => "leader",
        _ if fighter.is_a_runner() => "runner",
        Role::Finn(_) | Role::Sergeant | Role::PlatoonRunner | Role::Engineer => "finn",
        Role::Runner => "runner",
        Role::Soviet(_) => "soviet",
    }
}

#[godot_api(secondary)]
impl WarSession {
    /// All men of one kind, dead or alive, whose distance from a drawn x and z is from the first up to the
    /// second one: "finn", "soviet", "runner" or "leader". They are the buffer of a MultiMesh with custom
    /// data: the pose, the speed and a number that is different for everyone.
    #[func]
    fn people(&self, kind: GString, around: Vector2, from: f32, to: f32) -> PackedFloat32Array {
        let men = self.men(&kind.to_string(), around, to).into_iter();
        let men = men.filter(|man| man.is_within(around, [from, to]));
        numbers(men)
    }

    /// The same for the Soviets, without the living whom no Finn sees. This is how far a Finn sees, in metres.
    #[func]
    fn soviets_seen(&self, around: Vector2, from: f32, to: f32, sight: f32) -> PackedFloat32Array {
        let finns = ["finn", "leader", "runner", "player"].iter();
        let finns = finns.flat_map(|kind| self.men(kind, around, to + sight));
        let eyes: Vec<Vector3> = finns
            .filter(|man| !man.is_dead())
            .map(|man| man.at.origin)
            .collect();
        let soviets = self.men("soviet", around, to).into_iter();
        let soviets = soviets.filter(|man| {
            let at = man.at.origin;
            let is_seen = man.is_dead() || eyes.iter().any(|eye| eye.distance_to(at) <= sight);
            is_seen && man.is_within(around, [from, to])
        });
        numbers(soviets)
    }

    /// Where the snow is red around the dead, for a flat mesh one metre in radius. It is the buffer of a
    /// MultiMesh.
    #[func]
    fn blood(&self, around: Vector2, within: f32) -> PackedFloat32Array {
        let kinds = ["finn", "soviet", "runner", "leader"];
        let men = kinds.iter().flat_map(|kind| self.men(kind, around, within));
        let dead = men.filter(|man| man.is_dead() && man.is_within(around, [0.0, within]));
        buffer(dead.map(|man| {
            let size = BLEEDS[0] + (BLEEDS[1] - BLEEDS[0]) * (man.who * 13.0).fract();
            let turned = Basis::from_axis_angle(Vector3::UP, man.who * 50.0);
            Transform3D::new(
                turned * Basis::from_scale(Vector3::new(size, 1.0, size)),
                man.at.origin,
            )
        }))
    }

    /// The holes that men have dug for themselves this close by, for a mesh as deep as a finished one that
    /// faces -z.
    #[func]
    fn foxholes(&self, around: Vector2, within: f32) -> Array<Transform3D> {
        let hole = |at: Vector2, turned: f32, dug: f32| {
            let size = Basis::from_scale(Vector3::new(1.0, dug, 1.0));
            let turned = Basis::from_axis_angle(Vector3::UP, turned);
            Transform3D::new(turned * size, on_the_ground(at, 0.0))
        };
        let own = (self.session.war().battle(), self.session.front().site());
        let fights = std::iter::once(own).chain(self.real_ones_near(around, within));
        let mut holes: Vec<Transform3D> = Vec::new();
        for (battle, site) in fights {
            let its = battle.works().foxholes().iter();
            holes.extend(its.map(|it| hole(shown(site, it.spot), site.turn(), it.dug)));
        }
        for it in self.near_with_strides(around, within + SPREADS) {
            let formation = &it.formation;
            if formation.digs == 0.0 {
                continue;
            }
            let men = formation.men_in_it().zip(&it.strides);
            let stand = men.filter(|(_, (speed, _))| *speed <= STANDS);
            holes.extend(stand.map(|(man, _)| {
                let at = drawn(man, 0.0);
                hole(
                    Vector2::new(at.x, at.z),
                    std::f32::consts::PI - formation.faces,
                    formation.digs,
                )
            }));
        }
        let is_near = |hole: &Transform3D| {
            Vector2::new(hole.origin.x, hole.origin.z).distance_to(around) <= within
        };
        holes.into_iter().filter(is_near).collect()
    }

    /// How long the war of this day has gone on, in seconds, from 0 again after each hour.
    #[func]
    fn seconds(&self) -> f64 {
        let hour = u64::from(War::STEPS_PER_SECOND) * 3600;
        let steps = (self.session.war().steps() % hour) as f64;
        (steps + f64::from(self.session.part_of_step())) / f64::from(War::STEPS_PER_SECOND)
    }
}

impl WarSession {
    /// Everyone this close by, and some who are further off.
    fn men(&self, kind: &str, around: Vector2, within: f32) -> Vec<Man> {
        let within = within + SPREADS;
        let side = match kind {
            "finn" => Some(Side::Finns),
            "soviet" => Some(Side::Soviets),
            _ => None,
        };
        let own = (self.session.war().battle(), self.session.front().site());
        let close_by = self.real_ones_near(around, within);
        let fights = std::iter::once(own).chain(close_by);
        let mut men = Vec::new();
        for (fight, (battle, site)) in fights.enumerate() {
            let fighters = battle.fighters().iter().enumerate();
            let wanted = fighters.filter(|(_, man)| {
                // In the other fights nobody is told apart from his platoon.
                let its_kind = match kind_of(man) {
                    "soviet" => "soviet",
                    _ if fight > 0 => "finn",
                    own => own,
                };
                its_kind == kind && man.is_here()
            });
            men.extend(wanted.map(|(index, man)| self.fighter(battle, site, index, man)));
        }
        if let Some(side) = side {
            let near = self.near_with_strides(around, within);
            let near = near.filter(|it| it.formation.side == side);
            men.extend(near.flat_map(|it| in_formation(&it)));
            let dead = self.session.front().others_dead().iter();
            let here = point_under(around.x, around.y);
            // There are hundreds of them, and this is asked several times for each frame.
            let dead = dead.filter(|it| it.side == side && it.at.distance(here) <= within);
            men.extend(dead.map(|it| {
                let turned = it.at.east * 7.0 + it.at.north * 3.0;
                // Whoever lies here looks the same when others have gone.
                let who = (it.at.east * 0.618_034 + it.at.north * 0.414_214).rem_euclid(1.0);
                Man::dead(drawn(it.at, 0.0), turned, who)
            }));
        }
        men
    }

    fn fighter(&self, battle: &Battle, site: &Site, index: usize, fighter: &Fighter) -> Man {
        let place = fighter.drawn_at(self.session.part_of_step());
        let on_the_map = shown(site, place);
        let turned = fighter.heading + site.turn();
        let dug_in = matches!(
            battle.works().cover_at(place),
            Cover::Trench | Cover::Bunker
        );
        let floor = if dug_in { FLOOR } else { 0.0 };
        if fighter.fallen {
            return Man::dead(on_the_ground(on_the_map, floor), turned, who(index, 3));
        }
        let speed = fighter.was.distance(fighter.spot) * War::STEPS_PER_SECOND as f32;
        let moves = speed > STANDS;
        let stance = battle.stance(fighter);
        let foxhole = battle.works().foxholes().iter();
        let mut foxhole = foxhole.filter(|hole| hole.spot.distance(place) < IN_A_HOLE);
        let (pose, above) = if let Some(hole) = foxhole.next().filter(|_| !moves) {
            let (pose, floor) = in_a_foxhole(hole.dug, battle.is_quiet());
            if battle.keeps_down(fighter) {
                (Pose::Crouches, -DEEP * hole.dug)
            } else {
                (pose, floor)
            }
        } else if stance == Stance::Lies {
            (Pose::Prone, floor)
        } else if stance == Stance::Kneels {
            (Pose::Crouches, floor)
        } else if moves && dug_in {
            (Pose::Ready, IN_A_TRENCH)
        } else if battle.keeps_down(fighter) && !moves {
            (Pose::Crouches, floor)
        } else if dug_in {
            (Pose::InTrench, floor)
        } else if battle
            .shots()
            .iter()
            .any(|shot| shot.from.distance(fighter.spot) < 0.5)
        {
            (Pose::Aims, 0.0)
        } else {
            (Pose::Ready, 0.0)
        };
        Man {
            at: Transform3D::new(
                Basis::from_axis_angle(Vector3::UP, turned),
                on_the_ground(on_the_map, above),
            ),
            pose: pose as u8 as f32,
            speed,
            who: who(index, 3),
            bloody: (fighter.wounds.hits as f32 * A_WOUND).min(1.0),
        }
    }

    /// The groups this close by, and how each of their men moves.
    fn near_with_strides(&self, around: Vector2, within: f32) -> impl Iterator<Item = Others> {
        let around = point_under(around.x, around.y);
        let all = self.others_with_strides().into_iter();
        all.filter(move |it| is_near(&it.formation, around, within))
    }
}

/// How someone stands in his own hole, and how far above the ground his feet are. He digs on until it is done.
fn in_a_foxhole(dug: f32, is_quiet: bool) -> (Pose, f32) {
    let floor = -DEEP * dug;
    if dug < 1.0 && is_quiet {
        (Pose::Digs, floor)
    } else if dug < CROUCHES_BELOW {
        (Pose::Crouches, floor)
    } else {
        // His pose is made for a trench, whose floor is only half as deep.
        (Pose::InTrench, floor.max(LOOKS_OUT))
    }
}

fn in_formation(others: &Others) -> Vec<Man> {
    let formation = &others.formation;
    let men = formation.men_in_it().zip(&others.strides).enumerate();
    men.map(|(index, (man, (speed, ahead)))| {
        let moves = *speed > STANDS;
        let bearing = if moves { *ahead } else { formation.faces };
        let (pose, above) = if moves {
            let above = if formation.in_a_trench {
                IN_A_TRENCH
            } else {
                0.0
            };
            (Pose::Ready, above)
        } else if formation.digs > 0.0 {
            in_a_foxhole(formation.digs, formation.fights.is_none())
        } else if formation.stance_of(index) == Stance::Lies {
            (Pose::Prone, 0.0)
        } else if formation.stance_of(index) == Stance::Kneels {
            (Pose::Crouches, 0.0)
        } else if formation.in_a_trench {
            (Pose::InTrench, FLOOR)
        } else if formation.shoots {
            (Pose::Aims, 0.0)
        } else {
            (Pose::Ready, 0.0)
        };
        Man {
            at: Transform3D::new(facing(bearing), drawn(man, above)),
            pose: pose as u8 as f32,
            speed: *speed,
            who: who(formation.number, formation.stand[index].place),
            bloody: 0.0,
        }
    })
    .collect()
}
