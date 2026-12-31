//! The way of a bullet from the player's rifle, and whom or what it meets on it.

use crate::battle::{Battle, Fighter, Spot};
use crate::footwork::Stance;
use crate::terrain::Point;
use crate::wounds::Part;
use crate::{Cover, Formation, Hit, Place, Side};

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
        if self.works.dug_in_at(spot) == Some(Cover::Trench) {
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
        self.works
            .site()
            .map_or(0.0, |site| site.land().ground.height(site.here(spot)))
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
            let here = square_of_trees(site.here(spot));
            if square == Some(here) {
                continue;
            }
            square = Some(here);
            for tree in site.land().ground.trees(here, TREES_APART) {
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
    Place {
        east: corner(point.east),
        north: corner(point.north),
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use proptest::prelude::*;

    use super::*;
    use crate::aim::tests::alone;
    use crate::ground::LINE;
    use crate::neighbours::Stranger;
    use crate::scene::Standing;
    use crate::tank::Tank;
    use crate::terrain::Terrain;
    use crate::{Land, Role, Site, Works};

    impl std::fmt::Debug for Line {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let all = (self.from, self.eye, self.heading, self.pitch);
            f.debug_tuple("Line").field(&all).finish()
        }
    }

    /// From so many tenths to so many.
    fn tenths(from: i32, to: i32) -> impl Strategy<Value = f32> {
        (from..=to).prop_map(|it| it as f32 / 10.0)
    }

    fn line() -> impl Strategy<Value = Line> {
        (tenths(-900, 900), tenths(-900, 900), tenths(1, 20), -PI..PI).prop_map(
            |(x, z, eye, heading)| Line {
                from: Spot::new(x, z),
                eye,
                heading,
                pitch: 0.0,
            },
        )
    }

    /// So far along a line, and so far to its side.
    fn beside(line: &Line, along: f32, aside: f32) -> Spot {
        let way = Line {
            from: line.at(along),
            heading: line.heading + PI / 2.0,
            ..*line
        };
        way.at(aside)
    }

    /// The player anywhere in the Sector, and a line that starts above the ground where they are.
    fn in_the_country() -> impl Strategy<Value = (Battle, Line)> {
        let along = |side: i32| (0..side).prop_map(|it| it as f32);
        let at = (along(Terrain::WIDTH), along(Terrain::DEPTH));
        (at, -PI..PI, -PI..PI, tenths(5, 20)).prop_map(|((east, north), faces, heading, eye)| {
            let mut battle = alone();
            let site = Site::in_the_country(Land::summa(), Point { east, north }, faces);
            battle.works = Works::on(site);
            let from = battle.player().spot;
            let eye = height_of(&battle, from) + eye;
            let pitch = 0.0;
            (
                battle,
                Line {
                    from,
                    eye,
                    heading,
                    pitch,
                },
            )
        })
    }

    /// How high the ground is there, as the map of the Sector says.
    fn height_of(battle: &Battle, spot: Spot) -> f32 {
        let site = battle.works.site().expect("it is in the country");
        site.land().ground.height(site.here(spot))
    }

    /// Someone or something that a bullet can meet.
    #[derive(Clone, Copy, Debug)]
    enum What {
        Man(Role),
        Stranger,
        Tank,
        /// These are in nobody's way any more.
        Dead,
        Away,
    }

    fn what() -> impl Strategy<Value = What> {
        prop::sample::select(vec![
            What::Man(Role::Soviet(0)),
            What::Man(Role::Finn(0)),
            What::Stranger,
            What::Tank,
            What::Dead,
            What::Away,
        ])
    }

    proptest! {
        #[test]
        fn a_bullet_flies_straight(line in line(), pitch in -1.0..1.0_f32, metres in 0.0..REACH, more in 0.1..50.0_f32) {
            let line = Line { pitch, ..line };
            let (near, far) = (line.at(metres), line.at(metres + more));
            prop_assert!((line.from.distance(near) - metres).abs() < 0.01);
            prop_assert!((near.distance(far) - more).abs() < 0.01);
            let off = (line.from.heading_to(far) - line.heading).abs();
            prop_assert!(off.min(2.0 * PI - off) < 0.01);
            prop_assert_eq!(line.height(0.0), line.eye);
            let rises = (line.height(metres + more) - line.height(metres)).atan2(more);
            prop_assert!((rises - pitch).abs() < 0.01, "{rises}");
        }

        #[test]
        fn a_bullet_meets_only_what_is_in_its_way(
            line in line(), pitch in -0.1..0.1_f32, along in tenths(-1_000, 1_000), aside in tenths(-30, 30),
            half in tenths(1, 20), low in tenths(-60, 60), high in tenths(1, 30),
        ) {
            let line = Line { pitch, ..line };
            let height = line.height(along);
            // Rounding decides about whatever is just touched.
            let gaps = [along, aside.abs() - half, height - low, height - low - high];
            let is_touched = gaps.iter().any(|gap| gap.abs() < 0.01);
            let meets = line.meets(beside(&line, along, aside), half, (low, low + high));
            let is_in_the_way = along > 0.0 && aside.abs() < half && (low..low + high).contains(&height);
            prop_assert!(is_touched || meets.is_some() == is_in_the_way);
            prop_assert!(meets.is_none_or(|metres| (metres - along).abs() < 0.01));
        }

        #[test]
        fn where_a_man_is_hit_depends_on_how_high_and_how_far_aside(
            line in line(), along in tenths(10, 1_000), feet in tenths(-20, 20), tall in tenths(5, 20),
            part in 0.0..=1.0_f32, higher in 0.0..=1.0_f32, aside in 0.0..=1.0_f32, further in 0.0..=1.0_f32,
            left: bool,
        ) {
            // A bullet that comes in at this part of his height, and this far from his middle.
            let hit = |part: f32, aside: f32| {
                let line = Line { eye: feet + tall * part, ..line };
                let aside = if left { -aside } else { aside } * HALF_A_MAN;
                line.strikes(beside(&line, along, aside), along, (feet, feet + tall))
            };
            prop_assert_eq!([hit(0.0, aside), hit(1.0, 0.0), hit(1.0, 1.0)], [Part::Leg, Part::Vital, Part::Arm]);
            let is_leg = |part| hit(part, aside) == Part::Leg;
            prop_assert!(is_leg(part) || !is_leg(part.max(higher)));
            prop_assert_eq!(is_leg(part), hit(part, further) == Part::Leg);
            // The further from his middle, the less it hits what kills him.
            prop_assert!(hit(part, aside) == Part::Vital || hit(part, aside.max(further)) != Part::Vital);
        }

        #[test]
        fn a_bullet_hits_whoever_is_first_in_its_way(
            line in line(),
            all in prop::collection::vec((what(), 1..450_i32, any::<bool>()), 0..8),
            behind in any::<bool>(),
        ) {
            let line = Line { eye: LYING / 2.0, ..line };
            let mut battle = alone();
            let shooter = 0;
            // The one who fires is in nobody's way, least of all his own.
            battle.fighters[shooter].spot = line.at(0.5);
            let mut in_its_way = vec![(Struck::Nobody, REACH)];
            for (what, metres, is_aside) in all {
                let metres = metres as f32;
                let half = if matches!(what, What::Tank) { HALF_A_TANK } else { HALF_A_MAN };
                let way = if behind { -metres } else { metres };
                let spot = beside(&line, way, half * if is_aside { 1.1 } else { 0.9 });
                let role = if let What::Man(role) = what { role } else { Role::Soviet(0) };
                let mut man = Fighter::new(role, spot, 0);
                let struck = match what {
                    What::Man(_) | What::Dead | What::Away => {
                        if matches!(what, What::Away) {
                            man.is_nobody();
                            man.fallen = false;
                        }
                        man.fallen = matches!(what, What::Dead);
                        battle.fighters.push(man);
                        let reaches = battle.reaches_from_to(&man);
                        // Trenches are for another test.
                        if reaches.0 < 0.0 {
                            battle.fighters.pop();
                            continue;
                        }
                        let who = battle.fighters.len() - 1;
                        Struck::Fighter(who, line.strikes(spot, metres, reaches))
                    }
                    What::Stranger => {
                        let stranger = Stranger::in_the_open(spot, true);
                        battle.crossfire.strangers.push(stranger);
                        let who = battle.crossfire.strangers.len() - 1;
                        Struck::Stranger(who, line.strikes(spot, metres, stranger.reaches))
                    }
                    What::Tank => {
                        battle.tanks.push(Tank::that_stays(spot, 0));
                        Struck::Nobody
                    }
                };
                let is_there = !behind && !is_aside && !matches!(what, What::Dead | What::Away);
                if is_there && metres <= REACH {
                    in_its_way.push((struck, metres));
                }
            }
            let (struck, metres) = battle.first_on(&line, shooter, &[]);
            let nearest = in_its_way.iter().map(|it| it.1).fold(REACH, f32::min);
            prop_assert!((metres - nearest).abs() < 0.01, "{metres} {nearest}");
            // Any of those who are equally close can be the one.
            prop_assert!(in_its_way.contains(&(struck, nearest)), "{struck:?}");
        }

        #[test]
        fn whoever_gets_down_is_harder_to_hit(x in tenths(-500, 500), z in tenths(-200, 200), keeps_down: bool) {
            let mut battle = alone();
            battle.down = vec![keeps_down; battle.down.len()];
            let height = |role: Role, spot: Spot, stance: Stance| {
                let mut man = Fighter::new(role, spot, 0);
                (man.was, man.stops) = (spot, stance);
                battle.reaches_from_to(&man)
            };
            let there = Spot::new(x, z);
            let stances = [Stance::Up, Stance::Kneels, Stance::Lies];
            let all = stances.map(|stance| height(Role::Finn(0), there, stance));
            prop_assert!(all.iter().all(|(feet, head)| *feet == 0.0 && head > feet));
            if keeps_down {
                // Nobody gets lower than that.
                prop_assert!(all.iter().all(|it| *it == all[2]));
            } else {
                prop_assert!(all[0].1 > all[1].1 && all[1].1 > all[2].1);
            }
            // A trench hides part of him, whatever he does.
            let in_a_trench = height(Role::Finn(0), Spot::new(x / 2.0, LINE + 1.0), Stance::Kneels);
            let up = if keeps_down { all[2] } else { all[0] };
            prop_assert!(in_a_trench.0 < 0.0 && in_a_trench.1 < up.1);
            prop_assert!((in_a_trench.1 - in_a_trench.0 - up.1).abs() < 1e-4);
        }

        #[test]
        fn hills_and_trees_stop_bullets((battle, line) in in_the_country(), pitch in -0.2..0.1_f32, lower in 0.0..0.2_f32) {
            let line = Line { pitch, ..line };
            let (struck, metres) = battle.first_on(&line, 0, &[]);
            prop_assert_eq!(struck, Struck::Nobody);
            // A tree in the last square of its way can be a little further off than it flies.
            let furthest = REACH + TREES_APART as f32;
            prop_assert!(metres > 0.0 && metres <= furthest, "{metres}");
            let above = |metres: f32| line.height(metres) - height_of(&battle, line.at(metres));
            // Half a metre is as exactly as the ground is looked at.
            let mut on_the_way = (1..).map(|it| it as f32 / 2.0).take_while(|it| *it < metres - 0.5);
            prop_assert!(on_the_way.all(|it| above(it) >= -0.01));

            let site = battle.works.site().expect("it is in the country");
            let from = site.here(line.from);
            let square = |metres: f32| (metres / TREES_APART as f32).floor() as i32 * TREES_APART;
            let around = (metres as i32 / TREES_APART + 2) * TREES_APART;
            let corner = Place { east: square(from.east) - around, north: square(from.north) - around };
            let trees = site.land().ground.trees(corner, 2 * around + TREES_APART);
            let trunks: Vec<f32> = trees
                .iter()
                .filter_map(|tree| {
                    let stands = site.under(Spot::new(tree.x, tree.z));
                    let ground = height_of(&battle, stands);
                    // Just a little thinner than it is, so that rounding doesn't decide.
                    line.meets(stands, HALF_A_TRUNK - 0.01, (ground, ground + tree.height - 0.01))
                })
                .collect();
            prop_assert!(trunks.iter().all(|trunk| *trunk > metres - 0.5), "{metres} {trunks:?}");
            let is_a_trunk = trees.iter().any(|tree| {
                let stands = site.under(Spot::new(tree.x, tree.z));
                stands.distance(line.at(metres)) < HALF_A_TRUNK + 0.01
            });
            prop_assert!(metres == REACH || is_a_trunk || above(metres) < 0.01);

            // The lower it is aimed, the sooner it is stopped.
            let lower = Line { pitch: pitch - lower, ..line };
            let stopped = battle.first_on(&lower, 0, &[]).1.min(REACH);
            prop_assert!(stopped <= metres + 0.51, "{stopped} {metres}");
        }

        #[test]
        fn a_bullet_hits_soviets_who_fight_others_and_stops_at_everyone_else(
            (battle, line) in in_the_country(), along in tenths(20, 4_500), place in 0..50_usize,
            who in 0..3_u8, is_aside: bool, in_a_trench: bool, stance in prop::sample::select(vec![Stance::Up, Stance::Kneels, Stance::Lies]),
        ) {
            let site = battle.works.site().expect("it is in the country");
            let half = if who == 2 { HALF_A_TANK } else { HALF_A_MAN };
            let spot = beside(&line, along, half * if is_aside { 1.2 } else { 0.8 });
            let at = site.point(spot);
            let ground = height_of(&battle, site.spot(at));
            let floor = if in_a_trench && who < 2 { IN_A_TRENCH } else { 0.0 };
            // Close to the top of his head, as far down as he is.
            let tall = if who == 2 { TANK_REACHES } else { height_in(stance) };
            let aims_at = ground + floor + 0.9 * tall;
            let line = Line { pitch: ((aims_at - line.eye) / along).atan(), ..line };
            let stand = vec![Standing { place, at, stance }];
            let side = if who == 0 { Side::Soviets } else { Side::Finns };
            let nobody = Formation { in_a_trench, ..Formation::of(side, 7, 0, at) };
            let group = if who == 2 {
                Formation { tanks: 1, tanks_stand: stand, ..nobody.clone() }
            } else {
                Formation { men: 1, stand, ..nobody.clone() }
            };
            let without = battle.first_on(&line, 0, std::slice::from_ref(&nobody));
            let (struck, metres) = battle.first_on(&line, 0, std::slice::from_ref(&group));
            let is_hit = (metres - along).abs() < 0.05
                && struck == if who == 0 { Struck::Other(group.hit(0)) } else { Struck::Nobody };
            let is_the_same = (struck, metres) == without;
            if is_aside || without.1 < along - 0.05 {
                prop_assert!(is_the_same, "{struck:?} {metres}");
                return Ok(());
            }
            // Rounding decides which of two comes first if they are at the same place.
            let is_a_tie = (without.1 - along).abs() <= 0.05;
            prop_assert!(is_hit || is_a_tie && is_the_same, "{struck:?} {metres} {along}");

            // It passes over whoever is lower than that.
            if who < 2 {
                let over = ground + floor + height_in(stance) + 0.05;
                let line = Line { pitch: ((over - line.eye) / along).atan(), ..line };
                let without = battle.first_on(&line, 0, std::slice::from_ref(&nobody));
                prop_assert_eq!(battle.first_on(&line, 0, std::slice::from_ref(&group)), without);
            }
        }

        #[test]
        fn the_nearest_soviet_is_found_among_all_others(
            (battle, line) in in_the_country(),
            groups in prop::collection::vec((any::<bool>(), 0..20_usize, tenths(-2_000, 2_000), tenths(-2_000, 2_000)), 0..5),
        ) {
            let site = battle.works.site().expect("it is in the country");
            let groups: Vec<Formation> = groups
                .into_iter()
                .enumerate()
                .map(|(number, (is_soviet, men, x, z))| {
                    let side = if is_soviet { Side::Soviets } else { Side::Finns };
                    Formation::of(side, number, men, site.point(Spot::new(x, z)))
                })
                .collect();
            let aim = line.at(10.0);
            let soviets = groups.iter().filter(|it| it.side == Side::Soviets);
            let mut away = soviets.flat_map(Formation::men_in_it).map(|at| site.spot(at).distance(aim));
            match battle.nearest_of_the_others(aim, &groups) {
                None => prop_assert!(away.next().is_none()),
                Some((spot, group, hit)) => {
                    prop_assert!(away.all(|it| it >= spot.distance(aim)));
                    prop_assert_eq!((group.side, group.number), (Side::Soviets, hit.number));
                    prop_assert_eq!(site.spot(hit.at), spot);
                    let places: Vec<_> = group.ranks().map(|it| (it.place, it.at)).collect();
                    prop_assert!(places.contains(&(hit.place, hit.at)));
                }
            }
            // On the strongpoint's own ground there are no others.
            prop_assert!(alone().nearest_of_the_others(aim, &groups).is_none());
        }
    }
}
