//! What the player's rifle hits in first person: whatever is in the way first.

use crate::battle::{Battle, Fighter, Shot, Spot, Weapon};
use crate::terrain::Point;
use crate::wounds::Part;
use crate::{Cover, Formation, Hit, SeededRandom, Side, Site, Terrain};
use crate::{Place, tank::THROWS_WITHIN};
use serde::{Deserialize, Serialize};

/// Where the player's eyes are above the ground, in metres.
const STANDS: f32 = 1.6;
const CROUCHES: f32 = 1.0;
/// How much lower the floor of a trench is.
pub(crate) const IN_A_TRENCH: f32 = -0.5;
/// How wide a man is to either side, and how high he reaches on his feet and lying down.
const HALF_A_MAN: f32 = 0.3;
const ON_HIS_FEET: f32 = 1.75;
const LYING: f32 = 0.6;
const HALF_A_TANK: f32 = 1.4;
const TANK_REACHES: f32 = 2.4;
const HALF_A_TRUNK: f32 = 0.25;
/// Trees stand one to a square this wide.
const TREES_APART: i32 = 4;
/// How far the shots of someone average go astray on their feet, in radians, and what crouching, moving
/// and not using the sights do to that.
const ASTRAY: f32 = 0.008;
const STEADIER: f32 = 0.6;
const ON_THE_MOVE: f32 = 3.0;
const FROM_THE_HIP: f32 = 4.0;
/// How far the player's bullets fly, in metres.
const REACH: f32 = 400.0;
/// A charge can be thrown at a tank this far from where the player looks, in radians.
const AHEAD: f32 = 0.5;

/// Where someone looks, in radians to the left of -z and up from the level, and whether over the sights.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub heading: f32,
    pub pitch: f32,
    pub sights: bool,
}

/// What a bullet meets first.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Struck {
    Fighter(usize, Part),
    /// Someone outside the platoon's own fight.
    Other(Hit),
    /// The ground, a tree, a tank or nothing at all.
    Nobody,
}

/// A bullet's way, from the eyes of whoever fires it.
#[derive(Clone, Copy)]
struct Line {
    from: Spot,
    eye: f32,
    heading: f32,
    pitch: f32,
}

impl Line {
    fn at(&self, metres: f32) -> Spot {
        let (sin, cos) = self.heading.sin_cos();
        Spot::new(self.from.x - sin * metres, self.from.z - cos * metres)
    }

    fn height(&self, metres: f32) -> f32 {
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
    fn strikes(&self, spot: Spot, metres: f32, (feet, head): (f32, f32)) -> Part {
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
    /// How high the player's eyes are above the snow.
    pub fn player_eyes(&self) -> f32 {
        let above = if self.crouches() { CROUCHES } else { STANDS };
        above + self.floor(self.player().spot)
    }

    fn floor(&self, spot: Spot) -> f32 {
        if self.works.cover_at(spot) == Cover::Trench {
            IN_A_TRENCH
        } else {
            0.0
        }
    }

    fn height_of(&self, spot: Spot) -> f32 {
        let point = |site: &Site| site.point(spot).within_the_map();
        self.works
            .site()
            .map_or(0.0, |site| Terrain::height(point(site)))
    }

    /// The player fires where they look, or throws a charge at a tank there that is close enough.
    /// Returns who was hit of those who fight others.
    pub(crate) fn player_fires(
        &mut self,
        look: Look,
        others: &[Formation],
        now: u64,
        random: &mut SeededRandom,
    ) -> Option<Hit> {
        let Look { heading, pitch, .. } = look;
        let index = self.player_index();
        let player = self.fighters[index];
        if player.fallen || player.ready_at > now {
            return None;
        }
        self.fighters[index].heading = heading;
        let is_ahead = |spot: Spot| {
            let off = Spot::new(0.0, 0.0)
                .heading_to(Spot::new(spot.x - player.spot.x, spot.z - player.spot.z))
                - heading;
            off.cos() >= AHEAD.cos() && spot.distance(player.spot) <= THROWS_WITHIN
        };
        let mut tanks = 0..self.tanks.len();
        let tank =
            tanks.find(|it| is_ahead(self.tanks[*it].spot) && self.can_throw(index, *it, now));
        if let Some(tank) = tank {
            self.throw(index, tank, now, random);
            return None;
        }
        if player.rounds_left(now) == 0 {
            return None;
        }
        self.fires(index, now, None);
        let astray = self.goes_astray(look.sights);
        let line = Line {
            from: player.spot,
            eye: self.height_of(player.spot) + self.player_eyes(),
            heading: heading + random.between(-astray, astray),
            pitch: pitch + random.between(-astray, astray),
        };
        let (struck, metres) = self.first_on(&line, index, others);
        let ends = line.at(metres);
        self.shots.push(Shot {
            from: player.spot,
            to: ends,
            weapon: Weapon::Rifle,
            at: now,
            ends_above: line.height(metres) - self.height_of(ends),
        });
        if self.wave_is_near(line.at(metres)) {
            self.last_fire_at = now;
        }
        match struck {
            Struck::Fighter(man, part) => {
                self.fighters[man].is_hit(part, random);
                None
            }
            Struck::Other(hit) => Some(hit),
            Struck::Nobody => None,
        }
    }

    /// How far the player's next shot may go astray to any side, in radians. Better shots with steady
    /// nerves keep closer to where they aim.
    pub fn goes_astray(&self, sights: bool) -> f32 {
        let player = self.player();
        let stance = if self.crouches() { STEADIER } else { 1.0 };
        let moves = if player.spot == player.was {
            1.0
        } else {
            ON_THE_MOVE
        };
        let aims = if sights { 1.0 } else { FROM_THE_HIP };
        ASTRAY * player.kit.arm.kicks() * stance * moves * aims
            / (player.shoots() * player.morale.steadiness())
    }

    /// Bullets that strike this close to Soviets hold their tanks back.
    fn wave_is_near(&self, spot: Spot) -> bool {
        const NEAR: f32 = 10.0;
        let soviets = self.fighters.iter().filter(|man| man.role.is_soviet());
        soviets
            .filter(|man| !man.fallen)
            .any(|man| man.spot.distance(spot) <= NEAR)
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
            let height = if group.lies_down { LYING } else { ON_HIS_FEET };
            for (man, at) in group.men_in_it().enumerate() {
                let spot = site.spot(at);
                let feet = self.height_of(spot) + floor;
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
    fn first_on(&self, line: &Line, but: usize, others: &[Formation]) -> (Struck, f32) {
        let body = |man: &Fighter| {
            let feet = self.height_of(man.spot) + self.floor(man.spot);
            let is_low = self.keeps_down(man) || self.lies_down(man);
            let head = feet + if is_low { LYING } else { ON_HIS_FEET };
            let metres = line.meets(man.spot, HALF_A_MAN, (feet, head))?;
            Some((line.strikes(man.spot, metres, (feet, head)), metres))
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
        let all = men.chain(tanks).chain(self.meets_others(line, others));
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
    use crate::battle::Role;
    use crate::morale::Morale;
    use crate::skill::Skills;
    use crate::tank::{Tank, TankState};
    use crate::war::steps_in;
    use crate::{Fighter, Works};

    /// The player alone in the open, looking towards -z.
    fn alone() -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.truncate(1);
        let player = &mut battle.fighters[0];
        (player.spot, player.was) = (Spot::new(0.0, -10.0), Spot::new(0.0, -10.0));
        battle
    }

    fn with_a_soviet(metres: f32) -> Battle {
        let mut battle = alone();
        let soviet = Fighter::new(Role::Soviet(0), Spot::new(0.0, -10.0 - metres), 0);
        battle.fighters.push(soviet);
        battle
    }

    fn is_struck(battle: &Battle, man: usize) -> bool {
        battle.fighters[man].fallen || battle.fighters[man].wounds.hits > 0
    }

    #[test]
    fn it_matters_where_a_bullet_hits() {
        let line = Line {
            from: Spot::new(0.0, 0.0),
            eye: 1.6,
            heading: 0.0,
            pitch: 0.0,
        };
        let there = |x: f32| Spot::new(x, -20.0);
        for (x, height, part) in [
            (0.0, (0.0, 1.75), Part::Vital),
            (0.15, (0.0, 1.75), Part::Vital),
            (0.25, (0.0, 1.75), Part::Arm),
            (-0.25, (0.0, 1.75), Part::Arm),
            // He stands higher up, so the same bullet hits his legs.
            (0.0, (1.0, 2.75), Part::Leg),
            (0.25, (1.0, 2.75), Part::Leg),
        ] {
            assert_eq!(line.strikes(there(x), 20.0, height), part, "{x} {height:?}");
        }
    }

    #[test]
    fn a_man_shot_in_the_legs_limps_on() {
        let random = &mut SeededRandom::new(1);
        let mut battle = with_a_soviet(20.0);
        battle.player_fires(looks(0.0, -0.06), &[], 1, random);
        let man = battle.fighters[1];
        assert!(!man.fallen && man.wounds.leg);
    }

    fn looks(heading: f32, pitch: f32) -> Look {
        Look {
            heading,
            pitch,
            sights: true,
        }
    }

    /// How many of 400 shots at the middle of a man this far away hit him.
    fn hits(metres: f32, change: impl Fn(&mut Battle), sights: bool) -> usize {
        let random = &mut SeededRandom::new(5);
        let shots = (0..400).filter(|_| {
            let mut battle = with_a_soviet(metres);
            change(&mut battle);
            let pitch = ((0.9 - battle.player_eyes()) / metres).atan();
            let look = Look {
                sights,
                ..looks(0.0, pitch)
            };
            battle.player_fires(look, &[], 1, random);
            is_struck(&battle, 1)
        });
        shots.count()
    }

    #[test]
    fn a_bullet_goes_where_the_player_looks() {
        let random = &mut SeededRandom::new(1);
        for (heading, pitch, falls) in [
            (0.0, -0.02, true),
            (0.05, -0.02, false),
            (-0.05, -0.02, false),
            (0.0, 0.05, false),
            (std::f32::consts::PI, -0.02, false),
        ] {
            let mut battle = with_a_soviet(20.0);
            battle.player_fires(looks(heading, pitch), &[], 1, random);
            assert_eq!(is_struck(&battle, 1), falls, "{heading} {pitch}");
            assert_eq!(battle.fighters[0].heading, heading);
            assert_eq!(battle.shots().len(), 1);
        }
    }

    #[test]
    fn a_bullet_stops_at_whoever_is_first_in_its_way() {
        let random = &mut SeededRandom::new(1);
        let mut battle = with_a_soviet(40.0);
        let friend = Fighter::new(Role::Finn(0), Spot::new(0.0, -20.0), 0);
        battle.fighters.push(friend);
        battle.player_fires(looks(0.0, -0.02), &[], 1, random);
        let fallen: Vec<_> = (0..3).map(|man| is_struck(&battle, man)).collect();
        assert_eq!(fallen, [false, false, true]);
        assert!((battle.shots()[0].to.z + 20.0).abs() < 0.1);
        // A tank stops it too, and is none the worse for it.
        let mut battle = with_a_soviet(40.0);
        battle
            .tanks
            .push(Tank::that_stays(Spot::new(0.0, -30.0), 0));
        battle.player_fires(looks(0.0, -0.02), &[], 1, random);
        assert!(!battle.fighters[1].fallen && battle.tanks[0].runs());
    }

    /// The player on open ground, looking at the belt of the first man of this group 20 metres ahead.
    fn in_front_of(change: impl Fn(&mut Formation)) -> (Battle, Look, Formation) {
        let site = Site::in_the_country(Point::from(Terrain::HEADQUARTERS), 0.0);
        let mut battle = alone();
        let there = Spot::new(0.0, battle.player().spot.z - 20.0);
        let mut group = Formation {
            side: Side::Soviets,
            number: 7,
            men: 1,
            tanks: 0,
            at: site.point(there),
            faces: 0.0,
            in_a_trench: false,
            tanks_ahead: 0.0,
            wire: None,
            bunkers: 0,
            fights: None,
            shoots: true,
            lies_down: false,
            runs_back: false,
            gaps: Vec::new(),
        };
        change(&mut group);
        battle.works = Works::on(site);
        let eye = battle.height_of(battle.player().spot) + battle.player_eyes();
        let pitch = ((battle.height_of(there) + 0.9 - eye) / 20.0).atan();
        (battle, looks(0.0, pitch), group)
    }

    #[test]
    fn a_bullet_hits_soviets_who_fight_others_and_stops_at_everyone_else() {
        let random = &mut SeededRandom::new(1);
        let hit = |battle: &mut Battle, look: Look, group: Formation, now: u64| {
            battle.player_fires(look, &[group], now, &mut SeededRandom::new(1))
        };
        let (mut battle, look, group) = in_front_of(|_| {});
        let first = hit(&mut battle, look, group.clone(), 1).expect("he is right there");
        assert_eq!((first.number, first.place, first.at), (7, 0, group.at));
        let struck = battle.shots()[0].to;
        assert!((struck.distance(battle.player().spot) - 20.0).abs() < 0.1);
        // The rifle isn't ready again so soon.
        assert_eq!(hit(&mut battle, look, group.clone(), 2), None);
        // Whoever looks past him misses, and so does a shot over someone who lies down.
        let aside = Look {
            heading: 0.1,
            ..look
        };
        let (mut battle, ..) = in_front_of(|_| {});
        assert_eq!(hit(&mut battle, aside, group.clone(), 1), None);
        let (mut battle, look, group) = in_front_of(|group| group.lies_down = true);
        assert_eq!(hit(&mut battle, look, group, 1), None);
        for change in [
            |group: &mut Formation| group.side = Side::Finns,
            |group: &mut Formation| {
                (group.men, group.tanks) = (0, 1);
            },
        ] {
            let (mut battle, look, group) = in_front_of(change);
            assert_eq!(battle.player_fires(look, &[group], 1, random), None);
            let struck = battle.shots()[0].to;
            assert!((struck.distance(battle.player().spot) - 20.0).abs() < 0.1);
        }
        // Someone of the platoon's own fight who is closer is hit instead.
        let (mut battle, look, group) = in_front_of(|_| {});
        let closer = Spot::new(0.0, battle.player().spot.z - 10.0);
        let man = Fighter::new(Role::Soviet(0), closer, 0);
        battle.fighters.push(man);
        assert_eq!(hit(&mut battle, look, group, 1), None);
        assert!(is_struck(&battle, 1));
    }

    #[test]
    fn a_shot_from_above_can_hit_soviets_who_fight_others() {
        let hits = |off_by: f32, change: fn(&mut Formation)| {
            let shots = (0..400).filter(|seed| {
                let (mut battle, _, group) = in_front_of(change);
                let aim = Spot::new(off_by, battle.player().spot.z - 20.0);
                let hit = battle.player_shoots(aim, &[group], 1, &mut SeededRandom::new(*seed));
                hit.is_some()
            });
            shots.count()
        };
        let standing = hits(3.0, |_| {});
        assert!((100..240).contains(&standing), "{standing}");
        let lying = hits(3.0, |group| group.lies_down = true);
        assert!(lying < standing * 4 / 5, "{lying} {standing}");
        assert_eq!(hits(5.0, |_| {}), 0);
        assert_eq!(hits(0.0, |group| group.side = Side::Finns), 0);
    }

    #[test]
    fn better_shots_hit_more_often() {
        let as_good_as = |shooting: f32, experience: f32| {
            hits(
                100.0,
                |battle| {
                    let player = &mut battle.fighters[0];
                    player.skills = Skills {
                        shooting,
                        ..Skills::AVERAGE
                    };
                    player.morale = Morale::usual(100, 1.0).with_experience(experience);
                },
                true,
            )
        };
        let (poor, good, veteran) = (
            as_good_as(0.8, 0.0),
            as_good_as(1.2, 0.0),
            as_good_as(1.2, 1.0),
        );
        assert!(
            poor * 5 < good * 4 && good * 5 < veteran * 4,
            "{poor} {good} {veteran}"
        );
        assert!(poor > 40 && veteran < 380, "{poor} {veteran}");
    }

    #[test]
    fn sights_crouching_and_standing_still_steady_the_aim() {
        let mut battle = alone();
        let standing = battle.goes_astray(true);
        let is = |battle: &Battle, sights: bool, times: f32| {
            let astray = battle.goes_astray(sights);
            assert!(
                (astray / standing - times).abs() < 0.001,
                "{astray} {times}"
            );
        };
        is(&battle, false, FROM_THE_HIP);
        battle.crouch(true);
        is(&battle, true, STEADIER);
        battle.crouch(false);
        battle.fighters[0].was.x += 0.1;
        is(&battle, true, ON_THE_MOVE);
        let near = |sights| hits(60.0, |_| {}, sights);
        assert!(near(false) * 2 < near(true));
    }

    #[test]
    fn a_rifle_holds_five_rounds_and_then_needs_a_clip() {
        let random = &mut SeededRandom::new(1);
        let mut battle = alone();
        let mut fired_at = Vec::new();
        for now in 1..steps_in(40) {
            let before = battle.shots().len();
            battle.player_fires(looks(0.0, 0.0), &[], now, random);
            if battle.shots().len() > before {
                fired_at.push(now);
            }
        }
        let waits: Vec<_> = fired_at.windows(2).map(|two| two[1] - two[0]).collect();
        let (bolt, clip) = (steps_in(2), steps_in(7));
        assert_eq!(waits[..6], [bolt, bolt, bolt, bolt, clip, bolt]);
    }

    #[test]
    fn a_rifle_that_is_not_empty_is_filled_up_round_by_round() {
        let random = &mut SeededRandom::new(1);
        let mut battle = alone();
        battle.reload(0);
        assert!(!battle.is_reloading(0));
        battle.player_fires(looks(0.0, 0.0), &[], 1, random);
        battle.player_fires(looks(0.0, 0.0), &[], 1 + steps_in(2), random);
        let now = 1 + steps_in(4);
        assert_eq!(battle.player().rounds_left(now), 5 - 2);
        battle.reload(now);
        assert_eq!(battle.player().rounds_left(now + steps_in(3)), 5);
        assert!(battle.is_reloading(now + steps_in(3) - 1));
        assert!(!battle.is_reloading(now + steps_in(3)));
    }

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

    #[test]
    fn a_charge_goes_to_a_tank_close_ahead() {
        let random = &mut SeededRandom::new(1);
        for (metres, heading, thrown) in [(5.0, 0.0, 1), (7.0, 0.0, 0), (5.0, 1.0, 0)] {
            let mut battle = alone();
            let tank = Tank::that_stays(Spot::new(0.0, -10.0 - metres), 0);
            battle.tanks.push(tank);
            let before = battle.player().charges;
            battle.player_fires(looks(heading, 0.0), &[], 1, random);
            assert_eq!(battle.player().charges, before - thrown);
            assert!(thrown == 1 || battle.tanks[0].state != TankState::Destroyed);
        }
    }

    #[test]
    fn crouching_lowers_the_eyes_and_hides_the_player_until_they_fire() {
        let random = &mut SeededRandom::new(1);
        let mut battle = alone();
        assert_eq!(battle.player_eyes(), STANDS);
        battle.crouch(true);
        assert_eq!(battle.player_eyes(), CROUCHES);
        battle.step(steps_in(60), random);
        assert!(battle.keeps_down(battle.player()));
        battle.player_fires(looks(0.0, 0.0), &[], steps_in(60), random);
        battle.step(steps_in(61), random);
        assert!(!battle.keeps_down(battle.player()));
    }
}
