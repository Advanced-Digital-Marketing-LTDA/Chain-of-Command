//! Where the artillery of both sides stands, and how far it reaches from there. Each line that a division can
//! hold has its own positions, so the guns go wherever the front goes.

use crate::area::line_of;
use crate::forts::Battery;
use crate::long_war::middle;
use crate::sector::Sector;
use crate::terrain::Point;
use crate::unit::Unit;
use crate::water::Frozen;
use crate::{Land, Mission, Place, Side};

/// How far the 76 mm field guns of each side fire, in metres: the 76 K/02 of the Finns with its trail dug in, and
/// the 76 mm model 1902/30 with the long barrel.
const FINNS_REACH: f32 = 10_600.0;
const SOVIETS_REACH: f32 = 13_500.0;
/// The long guns of the Soviet corps are the 152 mm ML-20.
pub(crate) const LONG_GUNS_REACH: f32 = 17_230.0;
/// Guns stand about a third of their range away from the line, so that two thirds of it lie beyond.
const FINNS_BEHIND: f32 = 3_500.0;
const SOVIETS_BEHIND: f32 = 4_500.0;
/// The artillery regiment of a division has this many battalions, each in a position of its own. A smaller
/// formation with fewer shells a day has fewer.
const BATTALIONS: usize = 3;
const SHELLS_OF_A_BATTALION: usize = 400;
/// The covering group has one battalion.
const BATTALIONS_AHEAD: usize = 1;
/// Nobody fires a gun while the enemy is this close to it.
const OVERRUN_WITHIN: f32 = 1_000.0;

impl Land {
    /// So many positions, spread evenly along this line, and this far to the rear of it. Those of the enemy are as
    /// far on the other side.
    fn gun_positions(self, count: usize, back: f32) -> impl Iterator<Item = Point> {
        let parts = &self.setting().front.parts;
        (0..count).map(move |number| {
            let part = parts[(2 * number + 1) * parts.len() / (2 * count)];
            let there = self.beside(part.into(), (0.0, back));
            self.ground.shore(there, Frozen::OPEN)
        })
    }

    fn artillery_battalions(self) -> usize {
        let shells = self.finns.shells_a_day;
        shells.div_ceil(SHELLS_OF_A_BATTALION).min(BATTALIONS)
    }

    fn soviet_gun_positions(self) -> Vec<Point> {
        // Around Summa they have a place of their own, which the Finns can take.
        if self.ground.region.is_none() {
            return vec![self.soviets.guns.into()];
        }
        self.gun_positions(BATTALIONS, -SOVIETS_BEHIND).collect()
    }
}

impl Sector {
    /// The line that the covering group holds, if it is ahead of the division's own.
    fn line_ahead(&self) -> Option<Land> {
        let covering = self.units.iter();
        let covering = covering.filter(|unit| unit.is_covering() && unit.standing() > 0);
        let men: Vec<Point> = covering.map(Unit::command_post).collect();
        let ahead = middle(men.iter().copied()).filter(|at| !self.land.is_behind_the_line(*at))?;
        let line = line_of(self.land, &men);
        // Once it is home, it is as close to the division's line as to any other.
        let is_ahead = self.land.away_from_the_line(ahead) > line.away_from_the_line(ahead);
        (line != self.land && is_ahead).then_some(line)
    }

    fn has_enemies_of(&self, side: Side, at: Point) -> bool {
        let is_near = |it: Point| it.is_within(OVERRUN_WITHIN, at);
        match side {
            Side::Finns => {
                let groups = self.army.groups.iter().chain(&self.beyond.soviets);
                let mut there = groups.filter(|it| it.is_there());
                there.any(|it| is_near(it.at))
            }
            Side::Soviets => {
                let platoons = self.units.iter().flat_map(Unit::platoons);
                let mut platoons = platoons.filter(|it| it.men > 0);
                let mut beyond = self.beyond.finns.iter();
                platoons.any(|it| is_near(it.at)) || beyond.any(|(it, _)| is_near(*it))
            }
        }
    }

    /// Where the Finnish artillery can fire from now.
    pub fn gun_positions(&self) -> Vec<Point> {
        let own = self.land.artillery_battalions();
        let ahead = self.line_ahead().into_iter();
        let ahead = ahead.flat_map(|line| line.gun_positions(BATTALIONS_AHEAD, FINNS_BEHIND));
        let all = self.land.gun_positions(own, FINNS_BEHIND).chain(ahead);
        all.filter(|at| !self.has_enemies_of(Side::Finns, *at))
            .collect()
    }

    /// Where the Soviet artillery can fire from now. It only comes up behind its own infantry.
    pub(crate) fn soviet_gun_positions(&self) -> Vec<Point> {
        let lines = [Some(self.land), self.line_ahead()].into_iter().flatten();
        let all = lines.flat_map(|line| {
            let positions = line.soviet_gun_positions().into_iter();
            positions.map(move |at| (line, at))
        });
        let has_infantry_ahead = |(line, at): &(Land, Point)| {
            let mut groups = self.army.groups.iter();
            line.ground.region.is_none()
                || groups
                    .any(|it| it.is_there() && it.men > 0 && line.seen_from(*at, it.at).1 >= 0.0)
        };
        all.filter(has_infantry_ahead)
            .map(|(_, at)| at)
            .filter(|at| !self.holders.is_finnish(*at))
            .filter(|at| !self.has_enemies_of(Side::Soviets, *at))
            .collect()
    }

    /// How far the Finnish artillery fires, in metres.
    pub const GUNS_REACH: f32 = FINNS_REACH;

    /// Whether any of the division's guns can fire at this place now.
    pub fn guns_reach(&self, at: Place) -> bool {
        reaches(&self.gun_positions(), FINNS_REACH, at.into())
    }

    /// Whether the guns of the Soviet divisions can fire at this place now.
    pub(crate) fn soviet_guns_reach(&self, at: Point) -> bool {
        reaches(&self.soviet_gun_positions(), SOVIETS_REACH, at)
    }

    /// Which places those who fire this mission can fire at now.
    pub(crate) fn reach_of(&self, mission: Mission) -> impl Fn(Point) -> bool + use<> {
        let (from, reach) = match mission.fort {
            Some(fort) => Battery::stands_at(fort),
            None => (self.gun_positions(), FINNS_REACH),
        };
        move |at| reaches(&from, reach, at)
    }
}

pub(crate) fn reaches(from: &[Point], reach: f32, at: Point) -> bool {
    from.iter().any(|gun| gun.distance(at) <= reach)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::SectorCommand;
    use crate::soviets::Group;

    type Index = prop::sample::Index;

    /// Any line that any division can hold, where the division has guns.
    fn a_line() -> impl Strategy<Value = Land> {
        let armed = Land::on_the_first_day().iter().copied();
        let armed = armed.filter(|land| land.artillery_battalions() > 0);
        let mut lands: Vec<Land> = armed.flat_map(Land::lines).collect();
        lands.push(Land::summa());
        prop::sample::select(lands)
    }

    /// A sector with only its guns: no enemy, and nobody ahead of the line.
    fn quiet(land: Land, seed: u64) -> Sector {
        let mut sector = Sector::at(land, seed);
        sector.army.groups.clear();
        for unit in sector.units.iter_mut().filter(|unit| unit.is_covering()) {
            unit.platoons.iter_mut().for_each(|it| it.men = 0);
        }
        sector
    }

    fn away(from: Point, metres: f32, turn: f32) -> Point {
        let (sin, cos) = turn.sin_cos();
        Point {
            east: from.east + metres * sin,
            north: from.north + metres * cos,
        }
    }

    fn soviets(land: Land, at: Point) -> Group {
        Group::arriving(land, 50, 0, at)
    }

    fn a_turn() -> impl Strategy<Value = f32> {
        0.0..std::f32::consts::TAU
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        /// Wherever the line is, the guns stand behind it, and close enough to fire over it.
        #[test]
        fn guns_stand_behind_the_line_and_reach_beyond_it(land in a_line(), seed in 0..9_u64) {
            let positions = quiet(land, seed).gun_positions();
            prop_assert!(!positions.is_empty());
            for at in positions {
                prop_assert!(land.is_behind_the_line(at), "{at:?}");
                prop_assert!(land.away_from_the_line(at) < FINNS_REACH);
                prop_assert_eq!(land.ground.shore(at, Frozen::OPEN), at);
            }
        }

        /// Shells fall only where a gun reaches, on either side of the line, and cost nothing where none does.
        #[test]
        fn the_guns_fire_no_further_than_they_reach(
            land in a_line(), seed in 0..9_u64, gun: Index, part in 0.0..2.0_f32, turn in a_turn(),
        ) {
            let mut sector = quiet(land, seed);
            let positions = sector.gun_positions();
            let at = Place::from(away(*gun.get(&positions), part * FINNS_REACH, turn));
            let nearest = positions.iter().map(|it| it.distance(at.into())).fold(f32::INFINITY, f32::min);
            sector.guns.get(Mission::SHELLS);
            let before = sector.guns().shells();
            sector.command(SectorCommand::Shell(at));
            let fires = !sector.guns().missions().is_empty();
            prop_assert_eq!(fires, nearest <= FINNS_REACH);
            prop_assert_eq!(before - sector.guns().shells(), if fires { Mission::SHELLS } else { 0 });
        }

        /// The enemy silences a position by coming close to it, and no other one.
        #[test]
        fn guns_that_are_overrun_are_silent(
            land in a_line(), seed in 0..9_u64, gun: Index, part in 0.0..2.0_f32, turn in a_turn(),
            (men, tanks) in prop_oneof![Just((50, 0)), Just((0, 5)), Just((50, 5))],
        ) {
            let mut sector = quiet(land, seed);
            let all = sector.gun_positions();
            let enemy = away(*gun.get(&all), part * OVERRUN_WITHIN, turn);
            sector.army.groups.push(Group::arriving(land, men, tanks, enemy));
            let left = sector.gun_positions();
            for at in all {
                prop_assert_eq!(left.contains(&at), at.distance(enemy) > OVERRUN_WITHIN);
            }
        }

        /// The Soviet guns come up behind their infantry, stay on their own side of the line, and reach no further
        /// than they do.
        #[test]
        fn soviet_guns_follow_their_infantry(
            land in a_line(), seed in 0..9_u64, part: Index, beyond in 0.0..2.0_f32, turn in a_turn(),
        ) {
            prop_assume!(land.ground.region.is_some());
            let mut sector = quiet(land, seed);
            for unit in &mut sector.units {
                unit.platoons.iter_mut().for_each(|it| it.men = 0);
            }
            let line = Point::from(*part.get(&land.front.parts));
            prop_assert!(!sector.soviet_guns_reach(line));
            // All of them are still on the way.
            sector.army.groups = vec![soviets(land, land.beside(line, (0.0, -60_000.0)))];
            prop_assert!(!sector.soviet_guns_reach(line));
            sector.army.groups = vec![soviets(land, land.beside(line, (0.0, 20_000.0)))];
            let positions = sector.soviet_gun_positions();
            prop_assert!(!positions.is_empty());
            for at in &positions {
                prop_assert!(!land.is_behind_the_line(*at));
                let there = away(*at, beyond * SOVIETS_REACH, turn);
                let nearest = positions.iter().map(|it| it.distance(there)).fold(f32::INFINITY, f32::min);
                prop_assert_eq!(sector.soviet_guns_reach(there), nearest <= SOVIETS_REACH);
            }
        }

        /// Finns who come close to a Soviet position silence it too.
        #[test]
        fn soviet_guns_that_are_overrun_are_silent(land in a_line(), seed in 0..9_u64, gun: Index, part in 0.0..2.0_f32, turn in a_turn()) {
            let mut sector = quiet(land, seed);
            sector.army.groups = vec![soviets(land, land.beside(land.front.parts[0].into(), (0.0, 20_000.0)))];
            for unit in &mut sector.units {
                unit.platoons.iter_mut().for_each(|it| it.men = 0);
            }
            let all = sector.soviet_gun_positions();
            prop_assume!(!all.is_empty());
            let finns = away(*gun.get(&all), part * OVERRUN_WITHIN, turn);
            (sector.units[0].platoons[0].at, sector.units[0].platoons[0].men) = (finns, 30);
            let left = sector.soviet_gun_positions();
            for at in all {
                prop_assert_eq!(left.contains(&at), at.distance(finns) > OVERRUN_WITHIN);
            }
        }

        /// Those who cover the main line have guns behind them as long as they are ahead of it.
        #[test]
        fn a_covering_group_has_guns_of_its_own(land in a_line(), seed in 0..9_u64) {
            let mut sector = Sector::at(land, seed);
            sector.army.groups.clear();
            let ahead = sector.line_ahead();
            let all = sector.gun_positions();
            sector.units.iter_mut().filter(|it| it.is_covering()).for_each(|unit| {
                unit.platoons.iter_mut().for_each(|it| it.men = 0);
            });
            let own = sector.gun_positions();
            prop_assert!(all.starts_with(&own));
            prop_assert_eq!(all.len() > own.len(), ahead.is_some());
            for at in &all[own.len()..] {
                let line = ahead.unwrap();
                prop_assert!(line.is_behind_the_line(*at) && line.away_from_the_line(*at) < FINNS_REACH);
            }
        }

        /// A mission goes on only as long as some gun still reaches it, whether it has begun yet or not.
        #[test]
        fn guns_that_are_overrun_end_their_missions(
            land in a_line(), seed in 0..9_u64, gun: Index, part in 0.0..1.0_f32, turn in a_turn(),
            overrun in prop::collection::vec(any::<bool>(), BATTALIONS), into in 0..Mission::LASTS,
        ) {
            let mut sector = quiet(land, seed);
            let positions = sector.gun_positions();
            let at = Place::from(away(*gun.get(&positions), part * (FINNS_REACH - 2.0), turn));
            sector.guns.get(Mission::SHELLS);
            sector.command(SectorCommand::Shell(at));
            prop_assert_eq!(sector.guns().missions().len(), 1);
            let lost = positions.iter().zip(overrun).filter(|(_, it)| *it);
            sector.army.groups = lost.map(|(at, _)| soviets(land, *at)).collect();
            let reaches = sector.guns_reach(at);
            sector.steps = sector.guns().missions()[0].begins_at + into;
            sector.fire_the_guns();
            prop_assert_eq!(!sector.guns().missions().is_empty(), reaches);
        }

        /// Observers move shells onto the enemy, but never to where the guns don't reach.
        #[test]
        fn nobody_moves_the_shells_out_of_reach(
            land in a_line(), seed in 0..9_u64, gun: Index, turn in a_turn(), off_by in -350.0..350.0_f32,
        ) {
            let mut sector = quiet(land, seed);
            let positions = sector.gun_positions();
            let from = *gun.get(&positions);
            let aim = away(from, FINNS_REACH - 20.0, turn);
            let enemy = away(from, FINNS_REACH + off_by, turn);
            let nearest = positions.iter().map(|it| it.distance(enemy)).fold(f32::INFINITY, f32::min);
            prop_assume!((nearest - FINNS_REACH).abs() > 2.0);
            sector.army.groups = vec![soviets(land, enemy)];
            let observer = &mut sector.units[0].platoons[0];
            observer.at = away(enemy, 300.0, turn);
            sector.guns.missions = vec![Mission { at: aim.into(), begins_at: sector.steps, fort: None }];
            sector.fire_the_guns();
            let is_moved = sector.guns().missions()[0].at != Place::from(aim);
            prop_assert!(!is_moved || nearest <= FINNS_REACH);
        }
    }
}
