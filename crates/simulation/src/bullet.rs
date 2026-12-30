//! The way of a bullet from the player's rifle, and whom or what it meets on it.

use crate::battle::{Battle, Fighter, Spot};
use crate::footwork::Stance;
use crate::terrain::Point;
use crate::wounds::Part;
use crate::{Cover, Formation, Hit, Place, Side, Site, Terrain};

/// How much lower the floor of a trench is.
pub(crate) const IN_A_TRENCH: f32 = -0.5;
/// How wide a man is to either side, and how high he reaches on his feet and lying down.
const HALF_A_MAN: f32 = 0.3;
const ON_HIS_FEET: f32 = 1.75;
const KNEELING: f32 = 1.1;
const LYING: f32 = 0.6;
const HALF_A_TANK: f32 = 1.4;
const TANK_REACHES: f32 = 2.4;
const HALF_A_TRUNK: f32 = 0.25;
/// Trees stand one to a square this wide.
const TREES_APART: i32 = 4;
/// How far the player's bullets fly, in metres.
const REACH: f32 = 400.0;

/// What a bullet meets first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Struck {
    Fighter(usize, Part),
    /// Someone in another fight that is fought man by man.
    Stranger(usize, Part),
    /// Someone outside the platoon's own fight.
    Other(Hit),
    /// The ground, a tree, a tank or nothing at all.
    Nobody,
}

/// A bullet's way, from the eyes of whoever fires it.
#[derive(Clone, Copy)]
pub(crate) struct Line {
    pub from: Spot,
    pub eye: f32,
    pub heading: f32,
    pub pitch: f32,
}

impl Line {
    pub(crate) fn at(&self, metres: f32) -> Spot {
        let (sin, cos) = self.heading.sin_cos();
        Spot::new(self.from.x - sin * metres, self.from.z - cos * metres)
    }

    pub(crate) fn height(&self, metres: f32) -> f32 {
        self.eye + self.pitch.tan() * metres
    }

    /// How far along something this wide and high is hit, if it is.
    fn meets(&self, spot: Spot, half: f32, (low, high): (f32, f32)) -> Option<f32> {
        let (sin, cos) = self.heading.sin_cos();
        let (x, z) = (spot.x - self.from.x, spot.z - self.from.z);
        let (along, aside) = (-sin * x - cos * z, cos * x - sin * z);
        let height = self.height(along);
        let is_hit = along > 0.0 && aside.abs() <= half && (low..=high).contains(&height);
        is_hit.then_some(along)
    }

    /// Where a man there is hit who reaches from his feet to his head.
    pub(crate) fn strikes(&self, spot: Spot, metres: f32, (feet, head): (f32, f32)) -> Part {
        const HIPS: f32 = 0.45;
        const CHEST: f32 = 0.2;
        if self.height(metres) < feet + (head - feet) * HIPS {
            Part::Leg
        } else if self.at(metres).distance(spot) > CHEST {
            Part::Arm
        } else {
            Part::Vital
        }
    }
}

impl Battle {
    pub(crate) fn floor(&self, spot: Spot) -> f32 {
        if self.works.cover_at(spot) == Cover::Trench {
            IN_A_TRENCH
        } else {
            0.0
        }
    }

    /// How far above everything his feet and his head are.
    pub(crate) fn reaches_from_to(&self, man: &Fighter) -> (f32, f32) {
        let feet = self.height_of(man.spot) + self.floor(man.spot);
        let height = if self.keeps_down(man) {
            LYING
        } else {
            height_in(self.stance(man))
        };
        (feet, feet + height)
    }

    pub(crate) fn height_of(&self, spot: Spot) -> f32 {
        let point = |site: &Site| site.point(spot).within_the_map();
        self.works
            .site()
            .map_or(0.0, |site| Terrain::height(point(site)))
    }

    /// The Soviet nearest to this spot who fights others, with where he is and his group.
    pub(crate) fn nearest_of_the_others<'a>(
        &self,
        aim: Spot,
        others: &'a [Formation],
    ) -> Option<(Spot, &'a Formation, Hit)> {
        let site = self.works.site()?;
        let soviets = others.iter().filter(|group| group.side == Side::Soviets);
        let men = soviets.flat_map(|group| {
            let men = group.men_in_it().enumerate();
            men.map(move |(man, at)| (site.spot(at), group, man))
        });
        let nearest = men.min_by(|a, b| a.0.distance(aim).total_cmp(&b.0.distance(aim)));
        nearest.map(|(spot, group, man)| (spot, group, group.hit(man)))
    }

    /// Whom or what of these others the bullet meets, and how far away. It harms only the Soviets.
    fn meets_others(&self, line: &Line, others: &[Formation]) -> Vec<(Struck, f32)> {
        const WIDEST: f32 = 150.0;
        let Some(site) = self.works.site() else {
            return Vec::new();
        };
        let mut met = Vec::new();
        let near = |it: &&Formation| site.spot(it.at).distance(line.from) <= REACH + WIDEST;
        for group in others.iter().filter(near) {
            let floor = if group.in_a_trench { IN_A_TRENCH } else { 0.0 };
            for (man, at) in group.men_in_it().enumerate() {
                let spot = site.spot(at);
                let feet = self.height_of(spot) + floor;
                let height = height_in(group.stance_of(man));
                if let Some(metres) = line.meets(spot, HALF_A_MAN, (feet, feet + height)) {
                    let struck = if group.side == Side::Soviets {
                        Struck::Other(group.hit(man))
                    } else {
                        Struck::Nobody
                    };
                    met.push((struck, metres));
                }
            }
            for at in group.tanks_in_it() {
                let spot = site.spot(at);
                let ground = self.height_of(spot);
                let hull = line.meets(spot, HALF_A_TANK, (ground, ground + TANK_REACHES));
                met.extend(hull.map(|metres| (Struck::Nobody, metres)));
            }
        }
        met
    }

    /// Whom a bullet hits, if anyone, and how far it gets.
    pub(crate) fn first_on(&self, line: &Line, but: usize, others: &[Formation]) -> (Struck, f32) {
        let body = |man: &Fighter| {
            let reaches = self.reaches_from_to(man);
            let metres = line.meets(man.spot, HALF_A_MAN, reaches)?;
            Some((line.strikes(man.spot, metres, reaches), metres))
        };
        let own = self.fighters.iter().enumerate();
        let own = own.filter(|(index, man)| *index != but && !man.fallen && man.is_here());
        let men = own.filter_map(|(index, man)| {
            let (part, metres) = body(man)?;
            Some((Struck::Fighter(index, part), metres))
        });
        let hull = |spot: Spot| {
            let ground = self.height_of(spot);
            line.meets(spot, HALF_A_TANK, (ground, ground + TANK_REACHES))
        };
        let tanks = self.tanks.iter().filter_map(|tank| hull(tank.spot));
        let tanks = tanks.map(|metres| (Struck::Nobody, metres));
        let strangers = self.crossfire.strangers.iter().enumerate();
        let strangers = strangers.filter_map(|(index, it)| {
            let metres = line.meets(it.spot, HALF_A_MAN, it.reaches)?;
            let part = line.strikes(it.spot, metres, it.reaches);
            Some((Struck::Stranger(index, part), metres))
        });
        let all = men
            .chain(tanks)
            .chain(strangers)
            .chain(self.meets_others(line, others));
        let reach = self.reaches(line);
        let first = all.filter(|(_, metres)| *metres < reach);
        first
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((Struck::Nobody, reach))
    }

    /// How far a bullet gets before it strikes the ground or a tree.
    fn reaches(&self, line: &Line) -> f32 {
        const STEP: f32 = 0.5;
        let Some(site) = self.works.site() else {
            return REACH;
        };
        let mut square = None;
        for step in 1..(REACH / STEP) as u32 {
            let metres = step as f32 * STEP;
            let spot = line.at(metres);
            if line.height(metres) < self.height_of(spot) {
                return metres;
            }
            let here = square_of_trees(site.point(spot));
            if square == Some(here) {
                continue;
            }
            square = Some(here);
            for tree in Terrain::trees(here, TREES_APART) {
                let stands = site.under(Spot::new(tree.x, tree.z));
                let ground = self.height_of(stands);
                let trunk = line.meets(stands, HALF_A_TRUNK, (ground, ground + tree.height));
                if let Some(metres) = trunk {
                    return metres;
                }
            }
        }
        REACH
    }
}

fn height_in(stance: Stance) -> f32 {
    match stance {
        Stance::Up => ON_HIS_FEET,
        Stance::Kneels => KNEELING,
        Stance::Lies => LYING,
    }
}

fn square_of_trees(point: Point) -> Place {
    let corner = |metres: f32| (metres as i32).div_euclid(TREES_APART) * TREES_APART;
    let point = point.within_the_map();
    Place {
        east: corner(point.east),
        north: corner(point.north),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Works;
    use crate::aim::tests::alone;

    #[test]
    fn hills_and_trees_stop_bullets() {
        let mut battle = alone();
        assert_eq!(
            battle.first_on(&level(&battle, 0.0), 0, &[]),
            (Struck::Nobody, REACH)
        );
        // Between the trees of the woods, nobody sees far.
        let areas = Terrain::AREAS.iter();
        let mut middles =
            areas.map(|area| Point::from(area.corners[0]).towards(area.corners[2].into(), 0.5));
        let is_woods = |at: &Point| Terrain::exactly(*at) == crate::Ground::Woods;
        let at = middles.find(is_woods).expect("there are woods");
        battle.works = Works::on(Site::in_the_country(at, 0.0));
        let mean = (0..40)
            .map(|way| {
                battle
                    .first_on(&level(&battle, way as f32 * 0.157), 0, &[])
                    .1
            })
            .sum::<f32>()
            / 40.0;
        assert!((5.0..150.0).contains(&mean), "{mean}");
        // Down into the snow.
        let down = Line {
            pitch: -0.5,
            ..level(&battle, 0.0)
        };
        assert!(battle.first_on(&down, 0, &[]).1 < 6.0);
    }

    fn level(battle: &Battle, heading: f32) -> Line {
        Line {
            from: battle.player().spot,
            eye: battle.height_of(battle.player().spot) + battle.player_eyes(),
            heading,
            pitch: 0.0,
        }
    }
}
