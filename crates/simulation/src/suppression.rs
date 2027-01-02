//! What bullets and shells do to those whom they only just miss. Both sides feel it alike, and so does the
//! player: whoever is under fire gets down, goes behind something, sees less and aims worse until it is quiet.

use crate::Site;
use crate::battle::{Battle, Fighter, Role, STORM, Spot, pace};
use crate::bullet::Bullet;
use crate::footwork::{Stance, beside, cover_near};
use crate::neighbours::Stranger;
use crate::skill::grown;
use crate::war::steps_in;

/// How close a bullet and a shell of 76 mm have to come, in metres.
const A_BULLET_WITHIN: f32 = 4.0;
const A_SHELL_WITHIN: f32 = 30.0;
/// How much of his nerve it costs a new man who has the one or the other right beside him.
const A_BULLET: f32 = 0.3;
const A_SHELL: f32 = 0.8;
/// How much of that somebody feels who is dug in.
const DUG_IN: f32 = 0.25;
/// Whoever is dug in keeps his head down for so long after a shell that close.
const DUCKS_FOR: u64 = steps_in(6);
/// How much of it is left one step later. Half of it is gone after three and a half seconds.
const LASTS: f32 = 0.99;
/// Below this he has forgotten it.
const FORGOTTEN: f32 = 0.02;
/// From here on he gets down, and from here on he goes nowhere.
const GETS_DOWN: f32 = 0.15;
const PINNED: f32 = 0.82;
/// How much worse he aims at worst, and how much less far he sees.
const AIMS_WORSE: f32 = 0.6;
const SEES_LESS: f32 = 0.4;
/// How far he goes for cover, and how far from his place it may be, in metres.
const COVER_WITHIN: f32 = 8.0;
const NEAR_HIS_PLACE: f32 = 10.0;
const RUNS_FOR_COVER: f32 = pace(3.0);
/// Nobody hides where someone else already does, and he is there this close to it.
const TAKEN_WITHIN: f32 = 0.8;
const IS_THERE: f32 = 0.1;

/// A bullet or a shell has come this close to someone, where 1 is right beside him.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scare {
    pub startles: f32,
    /// Where it came from.
    pub from: Spot,
}

/// How close something is, from 1 right beside someone to 0 from so many metres on.
fn closeness(metres: f32, within: f32) -> f32 {
    (1.0 - metres / within).max(0.0)
}

impl Fighter {
    /// How much near misses trouble him now, from 0 to 1.
    pub fn startled(&self) -> f32 {
        self.startled
    }

    /// How much of his aim and his sight they leave him.
    pub(crate) fn aims_under_fire(&self) -> f32 {
        1.0 - AIMS_WORSE * self.startled
    }

    pub(crate) fn sees_under_fire(&self) -> f32 {
        1.0 - SEES_LESS * self.startled
    }

    /// Whether he keeps behind his cover now.
    fn is_at_his_cover(&self) -> Option<Stance> {
        let (spot, stance) = self.cover?;
        (self.spot.distance(spot) <= IS_THERE).then_some(stance)
    }
}

impl Battle {
    /// Everyone whom a bullet goes past between these two, or beside whom it strikes, hears it.
    pub(crate) fn goes_past(&mut self, bullet: &Bullet, (from, to): (f32, f32), strikes: bool) {
        let line = bullet.line();
        let startles = |spot: Spot, reaches: (f32, f32)| {
            let along = line.along(spot);
            // Whoever it has already passed has heard it, and whoever is further on will.
            let is_his = along >= from && (along < to || strikes);
            let at = along.min(to);
            let height = line.height(at);
            let above = height - height.clamp(reaches.0, reaches.1);
            let metres = line.at(at).distance(spot).hypot(above);
            if is_his {
                closeness(metres, A_BULLET_WITHIN)
            } else {
                0.0
            }
        };
        let scare = |near: f32| Scare {
            startles: A_BULLET * near,
            from: line.at(0.0),
        };
        for index in 0..self.fighters.len() {
            let man = &self.fighters[index];
            if man.role.is_soviet() == bullet.by.is_soviet || man.fallen || !man.is_here() {
                continue;
            }
            let near = startles(man.spot, self.reaches_from_to(man));
            if near > 0.0 {
                self.is_startled(index, scare(near));
            }
        }
        let is_enemy = |it: &&Stranger| it.is_soviet != bullet.by.is_soviet;
        for (at, it) in self.crossfire.strangers.iter().enumerate() {
            let near = startles(it.spot, it.reaches);
            if is_enemy(&it) && near > 0.0 {
                self.crossfire.scares.push((at, scare(near)));
            }
        }
    }

    /// Everyone close to where a shell bursts feels it, whoever fired it.
    pub(crate) fn bursts_beside_them(&mut self, at: Spot, throws: f32) {
        for index in 0..self.fighters.len() {
            let man = &self.fighters[index];
            let near = closeness(man.spot.distance(at), A_SHELL_WITHIN * throws);
            if near > 0.0 && !man.fallen && man.is_here() {
                let scare = Scare {
                    startles: A_SHELL * near,
                    from: at,
                };
                self.fighters[index].ducks_for = DUCKS_FOR;
                self.is_startled(index, scare);
            }
        }
    }

    /// Whether he has ducked to the bottom of his foxhole or trench because shells fall around him.
    pub(crate) fn hides_from_shells(&self, man: &Fighter) -> bool {
        man.ducks_for > 0
            && man.spot == man.was
            && !man.flees
            && !self.is_the_player(man)
            && self.works.is_dug_in(man.spot)
    }

    /// Seasoned men keep their heads. Whoever has to get down looks for something to get behind.
    pub(crate) fn is_startled(&mut self, index: usize, scare: Scare) {
        let man = self.fighters[index];
        let is_dug_in = self.works.is_dug_in(man.spot);
        let felt = if is_dug_in { DUG_IN } else { 1.0 };
        let more = scare.startles * felt / grown(man.morale.experience());
        let startled = (man.startled + more).min(1.0);
        self.fighters[index].startled = startled;
        let gets_down = man.startled < GETS_DOWN && startled >= GETS_DOWN;
        if gets_down && !is_dug_in && !self.is_the_player(&man) && man.is_at_his_cover().is_none() {
            self.fighters[index].cover = self.cover_from(index, scare.from);
        }
    }

    /// A place to hide from someone who fires from there, if nobody else is behind it. Nobody runs towards
    /// the enemy for it, except for his foxhole.
    fn cover_from(&self, index: usize, enemy: Spot) -> Option<(Spot, Stance)> {
        let site = self.works.site()?;
        let man = &self.fighters[index];
        let (here, there) = (site.point(man.spot), site.point(enemy));
        let who = crate::footwork::own(index, man.section);
        let (bearing, ground) = (Site::bearing(here, there), &site.land().ground);
        let foxhole = self.works.foxhole_near(man.spot, COVER_WITHIN);
        let place = foxhole.map(|spot| (spot, Stance::Up)).or_else(|| {
            let behind = beside(here, bearing, -COVER_WITHIN / 2.0, 0.0);
            let cover = cover_near(
                ground,
                behind,
                bearing,
                COVER_WITHIN / 2.0,
                &self.holes,
                who,
            );
            cover.map(|(place, stance)| (site.spot(place), stance))
        });
        let (spot, stance) = place?;
        let others = self.fighters.iter().enumerate();
        let mut others = others.filter(|(other, it)| *other != index && !it.fallen);
        let is_taken = others.any(|(_, it)| {
            let hides = it.cover.map(|(hides, _)| hides);
            hides
                .into_iter()
                .chain([it.spot])
                .any(|at| at.distance(spot) <= TAKEN_WITHIN)
        });
        (!is_taken).then_some((spot, stance))
    }

    /// One step later it is a little quieter.
    pub(crate) fn everyone_calms_down(&mut self) {
        let is_over = !self.is_attacked() && self.crossfire.strangers.is_empty();
        for man in &mut self.fighters {
            man.ducks_for = man.ducks_for.saturating_sub(1);
            man.down_for = man.down_for.saturating_sub(1);
            man.startled *= LASTS;
            if man.startled < FORGOTTEN {
                man.startled = 0.0;
                // Whoever holds a place stays behind his cover for as long as there are enemies.
                if is_over || man.role.is_soviet() {
                    man.cover = None;
                }
            }
        }
    }

    pub(crate) fn is_the_player(&self, man: &Fighter) -> bool {
        man.by_hand || man.role == Role::Leader && self.plays_the_leader()
    }

    /// Where someone goes under fire, and how fast, who wanted to go there. Whoever has cover close to his
    /// place runs for it, as everyone does for a foxhole while shells fall, and whoever is pinned goes no
    /// further than that. Attackers go on before they are calm again. Nobody leaves a trench for it, goes
    /// forward for it once his platoon withdraws, or stops in the barbed wire, right before the enemy, as
    /// a Runner or on his way home.
    pub(crate) fn goes_under_fire(
        &self,
        man: &Fighter,
        (wants, pace): (Spot, f32),
    ) -> Option<(Spot, f32)> {
        let withdraws = self.is_withdrawing(man);
        let cover = man.cover.map(|(spot, _)| spot);
        let cover = cover.filter(|at| !withdraws || at.z >= man.spot.z);
        let has_a_hole = cover.is_some_and(|at| self.works.is_in_a_foxhole(at));
        let hides = has_a_hole && man.ducks_for > 0;
        let stays = !self.is_attacking(man);
        let there = match cover {
            Some(cover) if hides || stays && cover.distance(wants) <= NEAR_HIS_PLACE => cover,
            _ if man.startled >= PINNED => cover.unwrap_or(man.spot),
            _ => return None,
        };
        // At the edge of his hole he isn't all the way in.
        let goes_on = pace >= STORM
            || man.goes_home
            || man.is_a_runner()
            || man.cuts.is_some()
            || self.works.tangles(man.spot)
            || self.works.is_dug_in(man.spot) && !has_a_hole;
        (!goes_on).then_some((there, RUNS_FOR_COVER))
    }

    /// Whether he keeps low because of what flies around him, and how.
    pub(crate) fn gets_low(&self, man: &Fighter) -> Option<Stance> {
        let is_low = self.is_the_player(man) && self.lies();
        if man.is_down() || is_low {
            return Some(Stance::Lies);
        }
        if man.spot != man.was || self.is_the_player(man) {
            return None;
        }
        let stance = man
            .is_at_his_cover()
            .or((man.startled >= GETS_DOWN).then_some(Stance::Lies))?;
        (!self.works.is_dug_in(man.spot)).then_some(stance)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;
    use std::sync::LazyLock;

    use proptest::prelude::*;

    use super::*;
    use crate::battle::{MARCH, Task};
    use crate::bullet::{Line, Shooter};
    use crate::flight::Load;
    use crate::foxholes::Foxhole;
    use crate::people::Person;
    use crate::terrain::{Place, Point, Terrain};
    use crate::{Land, SeededRandom, Works};

    const FROM: Spot = Spot::new(0.0, 0.0);
    const MAN: usize = 1;
    const EYE: f32 = 1.2;

    /// A man in the open, with nobody else but the player, who is dead.
    fn stands(is_soviet: bool, spot: Spot) -> Battle {
        let mut battle = crate::aim::tests::alone();
        battle.fighters[0].is_nobody();
        let role = if is_soviet {
            Role::Soviet(0)
        } else {
            Role::Finn(0)
        };
        battle.fighters.push(Fighter::new(role, spot, 0));
        battle
    }

    /// The same somewhere in the Sector, where there are trees.
    fn in_the_country(is_soviet: bool, east: i32, north: i32) -> Battle {
        let mut battle = stands(is_soviet, FROM);
        let at = Point {
            east: east as f32,
            north: north as f32,
        };
        battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
        battle
    }

    /// The houses of the Sector that have no trees around them.
    static HOUSES: LazyLock<Vec<Point>> = LazyLock::new(|| {
        let ground = &Land::summa().ground;
        let mut houses = ground.houses(Place::default(), Terrain::WIDTH);
        houses.retain(|house| {
            trees_around(*house)
                .iter()
                .all(|it| it.distance(*house) > 20.0)
        });
        houses
    });

    fn trees_around(at: Point) -> Vec<Point> {
        let corner = |metres: f32| (metres as i32).div_euclid(4) * 4 - 20;
        let corner = Place {
            east: corner(at.east),
            north: corner(at.north),
        };
        let trees = Land::summa().ground.trees(corner, 44).into_iter();
        let on_the_map = trees.map(|tree| Point {
            east: -tree.x,
            north: tree.z,
        });
        on_the_map.collect()
    }

    /// Somewhere a man can hide from someone who fires along this bearing, and where he is then: in front of
    /// a tree, or beside a house.
    fn beside_cover() -> impl Strategy<Value = (Point, Point)> {
        let anywhere = (500..3_500_i32, 500..3_500_i32);
        let tree = anywhere.prop_filter_map("no trees there", |(east, north)| {
            let at = Point {
                east: east as f32,
                north: north as f32,
            };
            trees_around(at).first().copied()
        });
        let tree = (tree, 0.5..6.5_f32, -1.5..1.5_f32);
        let side = prop::sample::select(vec![-1.0, 1.0_f32]);
        let house = prop::sample::select(HOUSES.clone());
        let house = (house, -2.0..3.0_f32, (5.0..6.0_f32, side));
        let house = house.prop_map(|(house, before, (aside, side))| (house, before, aside * side));
        let cover = prop_oneof![tree, house];
        (cover, -PI..PI).prop_map(|((cover, before, aside), bearing)| {
            let man = Point {
                east: cover.east + before * bearing.sin() + aside * bearing.cos(),
                north: cover.north + before * bearing.cos() - aside * bearing.sin(),
            };
            let enemy = Point {
                east: man.east + 100.0 * bearing.sin(),
                north: man.north + 100.0 * bearing.cos(),
            };
            (man, enemy)
        })
    }

    /// A level bullet flies along -z until it meets something.
    fn fires(battle: &mut Battle, is_soviet: bool) {
        let by = Shooter {
            person: Person::default(),
            is_soviet,
            by_hand: false,
        };
        let line = Line::new(FROM, EYE, (0.0, 0.0), Load::Finnish);
        battle.flies_along(line, by, 0);
        (1..100).for_each(|now| battle.bullets_fly(now, &mut SeededRandom::new(1)));
    }

    fn scare(startles: f32, from: Spot) -> Scare {
        Scare { startles, from }
    }

    proptest! {
        #[test]
        fn a_bullet_startles_enemies_once_and_more_the_closer_it_comes(
            is_soviet: bool, along in 5.0..60.0_f32, near in 0.4..6.0_f32, further in 0.0..6.0_f32,
            experience in 0.0..1.0_f32, falls: bool,
        ) {
            let startled = |aside: f32, by_soviets: bool, experience: f32, falls: bool| {
                let mut battle = stands(is_soviet, Spot::new(aside, -along));
                let man = &mut battle.fighters[MAN];
                man.morale = man.morale.with_experience(experience);
                man.fallen = falls;
                fires(&mut battle, by_soviets);
                battle.fighters[MAN].startled()
            };
            let here = startled(near, !is_soviet, experience, falls);
            prop_assert_eq!(here > 0.0, !falls && near < A_BULLET_WITHIN);
            prop_assert!(here <= A_BULLET);
            prop_assert!((here - startled(-near, !is_soviet, experience, falls)).abs() < 1e-4);
            prop_assert!(startled(near + further, !is_soviet, experience, falls) <= here);
            prop_assert!(startled(near, !is_soviet, 0.0, falls) >= here);
            prop_assert_eq!(startled(near, is_soviet, experience, falls), 0.0);
        }

        /// It strikes the snow before it gets to whoever is much further on, and never goes back.
        #[test]
        fn nobody_hears_a_bullet_that_did_not_come_near_him(behind in 5.0..50.0_f32, short in 5.0..40.0_f32) {
            for z in [behind, -short - 5.0] {
                let mut battle = stands(false, Spot::new(0.5, z));
                let pitch = (-EYE / short).atan();
                let line = Line::new(FROM, EYE, (0.0, pitch), Load::Finnish);
                let by = Shooter { person: Person::default(), is_soviet: true, by_hand: false };
                battle.flies_along(line, by, 0);
                let mut here = battle.clone();
                here.fighters[MAN].spot = Spot::new(1.0, -short);
                for battle in [&mut battle, &mut here] {
                    (1..100).for_each(|now| battle.bullets_fly(now, &mut SeededRandom::new(1)));
                }
                prop_assert_eq!(battle.fighters[MAN].startled(), 0.0);
                // Beside where it strikes, someone does.
                prop_assert!(here.fighters[MAN].startled() > 0.0);
            }
        }

        #[test]
        fn a_shell_startles_everyone_more_the_closer_and_the_bigger_it_is(
            is_soviet: bool, metres in 0.0..60.0_f32, closer in 0.0..1.0_f32, throws in 0.2..2.0_f32,
        ) {
            let startled = |metres: f32, throws: f32| {
                let mut battle = stands(is_soviet, Spot::new(metres, 0.0));
                battle.bursts_beside_them(FROM, throws);
                prop_assert_eq!(battle.fighters[0].startled(), 0.0);
                Ok(battle.fighters[MAN].startled())
            };
            let here = startled(metres, throws)?;
            prop_assert_eq!(here > 0.0, metres < A_SHELL_WITHIN * throws);
            prop_assert!(startled(metres * closer, throws)? >= here);
            prop_assert!(startled(metres, 2.0 * throws)? >= here);
        }

        /// It never goes beyond the worst, wears off by itself, and takes aim and sight along until then.
        #[test]
        fn men_aim_and_see_worse_until_they_have_calmed_down(
            scares in prop::collection::vec(0.0..1.0_f32, 1..6), is_soviet: bool, goes_on: bool,
        ) {
            let mut battle = stands(is_soviet, FROM);
            battle.wave_fighting = goes_on;
            battle.next_wave_at = u64::MAX;
            let calm = battle.fighters[MAN];
            battle.fighters[MAN].cover = Some((FROM, Stance::Kneels));
            for startles in scares {
                let before = battle.fighters[MAN];
                battle.is_startled(MAN, scare(startles, Spot::new(0.0, -50.0)));
                let man = battle.fighters[MAN];
                prop_assert!(man.startled >= before.startled && man.startled <= 1.0);
                prop_assert!(man.shoots() <= before.shoots() && man.shoots() > 0.0);
                prop_assert!(man.sees_under_fire() <= before.sees_under_fire() && man.sees_under_fire() > 0.0);
            }
            let mut steps = 0;
            while battle.fighters[MAN].startled > 0.0 {
                let before = battle.fighters[MAN].startled;
                battle.everyone_calms_down();
                prop_assert!(battle.fighters[MAN].startled < before);
                steps += 1;
                prop_assert!(steps < crate::war::steps_in(60));
            }
            battle.everyone_calms_down();
            let man = battle.fighters[MAN];
            prop_assert_eq!((man.shoots(), man.sees_under_fire()), (calm.shoots(), 1.0));
            prop_assert_eq!(man.cover.is_some(), goes_on && !is_soviet);
        }

        #[test]
        fn whoever_is_shot_at_in_the_open_lies_down_and_is_harder_to_hit(
            is_soviet: bool, startled in 0.0..1.0_f32, moves: bool, by_hand: bool,
        ) {
            let mut battle = stands(is_soviet, FROM);
            let calm = battle.exposed(&battle.fighters[MAN], 0);
            let man = &mut battle.fighters[MAN];
            (man.startled, man.by_hand) = (startled, by_hand);
            man.was.x += if moves { 0.1 } else { 0.0 };
            let man = battle.fighters[MAN];
            let lies = startled >= GETS_DOWN && !moves && !by_hand;
            prop_assert_eq!(battle.stance(&man) == Stance::Lies, lies);
            prop_assert_eq!(battle.exposed(&man, 0) < calm, lies);
        }

        /// Whoever has a tree behind him or a house beside him finds cover there. It is close to him, nobody
        /// else's, and on the other side from the enemy.
        #[test]
        fn whoever_is_shot_at_near_cover_goes_behind_it(
            (at, fires_from) in beside_cover(), is_soviet: bool, by_hand: bool,
        ) {
            let site = Site::in_the_country(Land::summa(), at, 0.0);
            let (here, enemy) = (site.spot(at), site.spot(fires_from));
            let mut battle = stands(is_soviet, here);
            battle.works = Works::on(site);
            battle.fighters[MAN].by_hand = by_hand;
            let mut next = battle.fighters[MAN];
            next.by_hand = false;
            battle.is_startled(MAN, scare(GETS_DOWN / 2.0, enemy));
            prop_assert_eq!(battle.fighters[MAN].cover, None);
            battle.is_startled(MAN, scare(GETS_DOWN, enemy));
            let found = battle.fighters[MAN].cover;
            // Whoever is in one of the Sector's trenches is behind cover already.
            prop_assert_eq!(found.is_some(), !by_hand && !battle.works.is_dug_in(here));
            let Some((cover, _)) = found else {
                return Ok(());
            };
            prop_assert!(cover.distance(here) <= COVER_WITHIN + 0.01);
            prop_assert!(cover.distance(enemy) >= here.distance(enemy) - 0.01);
            let behind = cover.between(enemy, 0.8 / cover.distance(enemy));
            prop_assert!(battle.is_by_a_trunk(behind, 0.1) || !battle.is_by_a_trunk(cover, 1.0));
            // Once he is there, he keeps behind it, and the next man has to find another place.
            battle.fighters[MAN].spot = cover;
            battle.fighters[MAN].was = cover;
            prop_assert!(battle.gets_low(&battle.fighters[MAN]).is_some());
            next.spot = here;
            battle.fighters.push(next);
            battle.is_startled(MAN + 1, scare(GETS_DOWN, enemy));
            let other = battle.fighters[MAN + 1].cover;
            prop_assert!(other.is_none_or(|(other, _)| other.distance(cover) > TAKEN_WITHIN));
        }

        #[test]
        fn pinned_men_go_no_further_than_their_cover(
            startled in 0.0..1.0_f32, wants in 0.0..50.0_f32, hides in 0.0..8.0_f32, has_cover: bool,
            storms: bool, goes_home: bool, attacks: bool,
        ) {
            let mut battle = in_the_country(true, 1_000, 1_000);
            let cover = has_cover.then_some(Spot::new(hides, 0.0));
            let man = &mut battle.fighters[MAN];
            (man.startled, man.goes_home) = (startled, goes_home);
            man.goal = Spot::new(0.0, if attacks { 200.0 } else { -200.0 });
            man.cover = cover.map(|spot| (spot, Stance::Kneels));
            let wants = Spot::new(0.0, wants);
            let way = (wants, if storms { STORM } else { MARCH });
            let goes = battle.goes_under_fire(&battle.fighters[MAN], way);
            let is_near = cover.is_some_and(|it| it.distance(wants) <= NEAR_HIS_PLACE);
            // Whoever attacks goes on as soon as he can.
            let hides_now = (is_near && !attacks || startled >= PINNED) && !storms && !goes_home;
            prop_assert_eq!(goes.map(|(there, _)| there), hides_now.then_some(cover.unwrap_or(FROM)));
        }

        #[test]
        fn nobody_goes_forward_for_cover_once_the_platoon_withdraws(
            startled in 0.0..1.0_f32, (x, z) in (-5.0..5.0_f32, -5.0..5.0_f32), withdraws: bool,
            ducks_for in 0..10_u64,
        ) {
            let mut battle = in_the_country(false, 1_000, 1_000);
            let hole = Spot::new(x, z);
            prop_assume!(hole.distance(FROM) > 1.0 && !battle.works.is_dug_in(FROM));
            battle.works.foxholes = vec![Foxhole { spot: hole, dug: 1.0 }];
            battle.tasks[0] = Task::Hold(FROM);
            if withdraws {
                battle.withdraw();
            }
            let Some(Task::Hold(wants)) = battle.tasks.first().copied() else {
                unreachable!()
            };
            let man = &mut battle.fighters[MAN];
            (man.startled, man.ducks_for) = (startled, ducks_for);
            man.cover = Some((hole, Stance::Up));
            let goes = battle.goes_under_fire(&battle.fighters[MAN], (wants, MARCH));
            let goes_there = goes.is_some_and(|(there, _)| there == hole);
            let looks_for_it = !withdraws || ducks_for > 0 || startled >= PINNED;
            prop_assert_eq!(goes_there, looks_for_it && (!withdraws || z >= 0.0));
        }

        #[test]
        fn a_runner_goes_on_under_fire(startled in PINNED..=1.0_f32, has_cover: bool, runs: bool) {
            let mut battle = in_the_country(false, 1_000, 1_000);
            if runs {
                battle.send_runners(0, &[false], 100);
            }
            let man = &mut battle.fighters[MAN];
            man.startled = startled;
            man.cover = has_cover.then_some((Spot::new(3.0, 0.0), Stance::Kneels));
            let way = (Spot::new(0.0, 90.0), MARCH);
            let stops = battle.goes_under_fire(&battle.fighters[MAN], way).is_some();
            prop_assert_eq!(stops, !runs);
        }

        /// Only for a while, and only if he has something to hide in.
        #[test]
        fn whoever_is_dug_in_hides_while_shells_fall(
            metres in 0.0..60.0_f32, is_soviet: bool, is_dug_in: bool, moves: bool, by_hand: bool,
        ) {
            let mut battle = in_the_country(is_soviet, 1_000, 1_000);
            battle.works.foxholes = Vec::new();
            if is_dug_in {
                battle.has_dug(1.0);
            }
            let man = &mut battle.fighters[MAN];
            man.by_hand = by_hand;
            man.was.x += if moves { 1.0 } else { 0.0 };
            let in_his_hole = battle.exposed(&battle.fighters[MAN], 0);
            battle.bursts_beside_them(Spot::new(metres, 0.0), 1.0);
            let hides = metres < A_SHELL_WITHIN && is_dug_in && !moves && !by_hand;
            prop_assert_eq!(battle.keeps_down(&battle.fighters[MAN]), hides);
            if hides {
                prop_assert!(battle.exposed(&battle.fighters[MAN], 0) < in_his_hole);
            }
            (0..DUCKS_FOR).for_each(|_| battle.everyone_calms_down());
            prop_assert!(!battle.keeps_down(&battle.fighters[MAN]));
        }

        /// He doesn't look for a tree if there is a hole for him.
        #[test]
        fn men_beside_their_foxholes_run_for_them_when_shells_fall(
            (east, north) in (500..3_500_i32, 500..3_500_i32), (x, z) in (-5.0..5.0_f32, -5.0..5.0_f32),
            metres in 0.0..10.0_f32,
        ) {
            let mut battle = in_the_country(false, east, north);
            let hole = Spot::new(x, z);
            prop_assume!(hole.distance(FROM) > 1.0 && !battle.works.is_dug_in(FROM));
            battle.works.foxholes = vec![Foxhole { spot: hole, dug: 1.0 }];
            battle.tasks[0] = Task::Hold(FROM);
            battle.bursts_beside_them(Spot::new(metres, 0.0), 1.0);
            for now in 0..steps_in(5) {
                battle.move_everyone(now);
            }
            prop_assert_eq!(battle.fighters[MAN].spot, hole);
            prop_assert!(battle.keeps_down(&battle.fighters[MAN]));
        }

        /// The same on his feet, as he moves in a fight.
        #[test]
        fn a_man_under_fire_runs_for_his_cover_and_stays_there(
            (x, z) in (-6.0..6.0_f32, -6.0..6.0_f32), is_soviet: bool,
        ) {
            let mut battle = in_the_country(is_soviet, 1_000, 1_000);
            battle.tasks[0] = Task::Hold(FROM);
            let cover = Spot::new(x, z);
            let man = &mut battle.fighters[MAN];
            man.goal = Spot::new(0.0, 200.0);
            man.cover = Some((cover, Stance::Kneels));
            man.startled = 1.0;
            for now in 0..crate::war::steps_in(20) {
                battle.move_everyone(now);
            }
            prop_assert!(battle.fighters[MAN].spot.distance(cover) < 0.01);
            prop_assert_eq!(battle.stance(&battle.fighters[MAN]), Stance::Kneels);
        }
    }
}
