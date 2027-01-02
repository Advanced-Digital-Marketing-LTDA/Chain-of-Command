//! The groups that cover the ground between the border and the main line. Their first Order is to delay the
//! enemy: they make a stand at one line after the other, and go back before they are lost. They do so until
//! the General of the division sends them somewhere else.

use crate::points::{Side, StrategicPoint};
use crate::terrain::Point;
use crate::unit::Unit;
use crate::{Land, Place, Sector, Sighting};

/// Whatever lies this far before the main line, in metres, belongs to the ground that is covered.
const BEFORE_THE_LINE: f32 = 1_000.0;
/// A company goes back before this many enemies for each of its men.
const TOO_MANY: f32 = 2.0;
/// A tank counts like this many men.
const A_TANK_COUNTS: f32 = 10.0;
/// What mines and roadblocks leave of the pace of whoever advances against a covering group. All of
/// these had gone back to the main line by 6 December.
const MINES_LEAVE: f32 = 0.15;
/// It also goes back when the enemy holds a Strategic Point behind it that is no further aside than this,
/// in metres. The further behind it that is, the further aside it can be.
const PASSED_WITHIN: f32 = 10_000.0;
/// What lies further behind the line than this, in metres, is for the lines behind it. No supplies come to
/// those who hold this one from there, and no Soviets raid it.
const FAR_BEHIND: f32 = 40_000.0;

impl Land {
    /// Whether this Finnish Strategic Point lies between the border and the main line.
    pub(crate) fn is_covered(self, point: &StrategicPoint) -> bool {
        point.belongs_to == Side::Finns && self.lies_before_the_line(point.place.into())
    }

    fn lies_before_the_line(self, at: Point) -> bool {
        let line = self.front.parts[self.part_at(at)];
        self.seen_from(line.into(), at).1 < -BEFORE_THE_LINE
    }

    /// Where the company with this number makes its stands, one place after the other.
    pub(crate) fn stands_of(self, unit: usize) -> &'static [Place] {
        let finns = &self.setting().finns;
        let others = finns.companies.len() - finns.covering.len();
        let covers = unit.checked_sub(others);
        covers.map_or(&[], |unit| &finns.covering[unit])
    }

    /// Whether this Finnish Strategic Point lies so far behind the line that it doesn't matter yet. Whatever
    /// supplies the division from closest by always does.
    pub(crate) fn is_far_behind(self, point: &StrategicPoint) -> bool {
        let away = |point: &StrategicPoint| self.away_from_the_line(point.place.into());
        let is_ours = |it: &StrategicPoint| it.belongs_to == Side::Finns && !self.is_covered(it);
        if !is_ours(point) || away(point) <= FAR_BEHIND {
            return false;
        }
        let depots = self
            .points
            .iter()
            .filter(|it| is_ours(it) && it.is_a_depot());
        !point.is_a_depot() || depots.into_iter().any(|it| away(it) < away(point))
    }

    /// Whether goods for this side come through here. Nothing comes to the Finns from before their line.
    pub(crate) fn supplies_come_through(self, point: &StrategicPoint) -> bool {
        point.brings_supplies() && !self.is_covered(point) && !self.is_far_behind(point)
    }
}

impl Unit {
    /// Whether it still goes from stand to stand before the main line. An Order to go anywhere ends that.
    pub fn is_covering(&self) -> bool {
        !self.stands.is_empty()
    }

    /// Whether these are too many for it to stay.
    fn is_outnumbered(&self, seen: &[Sighting]) -> bool {
        let strong = |it: &Sighting| it.men as f32 + it.tanks as f32 * A_TANK_COUNTS;
        let enemies: f32 = seen.iter().map(strong).sum();
        enemies >= self.standing() as f32 * TOO_MANY
    }
}

impl Sector {
    /// Those who cover the main line go back to their next stand when they have to.
    pub(crate) fn covering_groups_look_around(&mut self) {
        let now = self.steps();
        for unit in 0..self.units.len() {
            let company = &self.units[unit];
            if company.is_covering()
                && !company.is_manual
                && company.standing() > 0
                && !company.is_on_the_way_back()
                && (self.is_passed(unit) || company.is_outnumbered(&self.seen_by(unit)))
            {
                self.units[unit].leaves_its_stand(now);
            }
        }
    }

    /// Whether the enemy holds something behind this company.
    fn is_passed(&self, unit: usize) -> bool {
        let at = self.units[unit].command_post();
        self.holders().any(|(point, holder)| {
            let (aside, back) = self.land.seen_from(at, point.place.into());
            holder == Side::Soviets
                && point.belongs_to == Side::Finns
                && back > 0.0
                && aside.abs() <= PASSED_WITHIN + back
        })
    }

    /// What is left of the pace of this group. The covering groups have mined the roads to whatever they
    /// still hold, felled trees over them and blown up the bridges.
    pub(crate) fn are_the_roads_mined(&self, group: usize) -> f32 {
        let target = self.army.groups[group].aim.target;
        let mut points = self.holders();
        let is_ahead = points.any(|(point, holder)| {
            point.place == target && holder == Side::Finns && self.land.is_covered(point)
        });
        if is_ahead { MINES_LEAVE } else { 1.0 }
    }

    /// Whether the tanks of this group leave their infantry behind once it is held up. On the march to the
    /// main line everyone stays together on the road.
    pub(crate) fn do_tanks_go_on_alone(&self, group: usize) -> bool {
        let target = self.army.groups[group].aim.target;
        !self.army.tactics.keeps_tanks_with_infantry
            && !self.land.lies_before_the_line(target.into())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::NOON;
    use crate::{Group, SectorCommand, Task};

    /// A division with a covering group, on the first day.
    fn a_division() -> impl Strategy<Value = Sector> {
        let covered = |land: &&Land| !land.finns.covering.is_empty();
        let lands: Vec<Land> = Land::on_the_first_day()
            .iter()
            .filter(covered)
            .copied()
            .collect();
        (prop::sample::select(lands), any::<u64>()).prop_map(|(land, seed)| {
            let mut sector = Sector::at(land, seed);
            sector.steps = NOON;
            sector
        })
    }

    fn who_covers(sector: &Sector) -> Vec<usize> {
        let units = 0..sector.units.len();
        units
            .filter(|unit| sector.units[*unit].is_covering())
            .collect()
    }

    /// Only so many Soviets with so many tanks are there, next to this company.
    fn are_met(sector: &mut Sector, unit: usize, men: usize, tanks: usize) {
        let at = sector.units[unit].command_post();
        sector.army.groups = vec![Group::arriving(sector.land, men, tanks, at)];
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        #[test]
        fn a_covering_group_goes_back_line_by_line_and_then_belongs_to_the_division(
            sector in a_division(), which in any::<prop::sample::Index>(),
        ) {
            let mut sector = sector;
            let unit = *which.get(&who_covers(&sector));
            let stands = sector.land.stands_of(unit);
            let mut at = Point::from(stands[0]);
            for (left, stand) in stands[1..].iter().enumerate() {
                prop_assert!(sector.units[unit].is_covering());
                are_met(&mut sector, unit, 6_000, 0);
                sector.covering_groups_look_around();
                prop_assert!(sector.units[unit].is_on_the_way_back());
                prop_assert_eq!(sector.units[unit].stands.len(), stands.len() - left - 2);
                // Nobody goes back twice before they are there.
                let before = sector.units[unit].clone();
                sector.covering_groups_look_around();
                prop_assert!(sector.units[unit] == before);
                // Each line is closer to the main line than the one before.
                let next = Point::from(*stand);
                prop_assert!(sector.land.seen_from(at, next).1 > 0.0);
                at = next;
                let its = &mut sector.units[unit];
                its.stance = crate::unit::Stance::Defending;
                for platoon in &mut its.platoons {
                    (platoon.at, platoon.way) = (at, Vec::new());
                }
            }
            prop_assert!(!sector.units[unit].is_covering());
        }

        #[test]
        fn the_more_enemies_there_are_the_sooner_they_leave(
            sector in a_division(), which in any::<prop::sample::Index>(),
            men in 0..600_usize, tanks in 0..30_usize, more in 0..600_usize, stronger: bool,
        ) {
            let unit = *which.get(&who_covers(&sector));
            let leaves = |men, tanks| {
                let mut sector = sector.clone();
                are_met(&mut sector, unit, men, tanks);
                sector.covering_groups_look_around();
                sector.units[unit].is_on_the_way_back()
            };
            let (more_men, more_tanks) = if stronger { (men + more, tanks) } else { (men, tanks + more) };
            prop_assert!(!leaves(men, tanks) || leaves(more_men, more_tanks));
            prop_assert!(!leaves(sector.units[unit].standing(), 0));
            prop_assert!(leaves(2 * sector.units[unit].standing(), 0));
        }

        #[test]
        fn a_manual_covering_group_stays_until_it_is_sent(
            sector in a_division(), which in any::<prop::sample::Index>(), men in 2_000..9_000_usize, is_manual: bool,
        ) {
            let unit = *which.get(&who_covers(&sector));
            let mut sector = sector;
            sector.units[unit].is_manual = is_manual;
            are_met(&mut sector, unit, men, 0);
            sector.covering_groups_look_around();
            prop_assert_eq!(sector.units[unit].is_on_the_way_back(), !is_manual);
        }

        #[test]
        fn they_leave_when_the_enemy_is_behind_them(
            sector in a_division(), which in any::<prop::sample::Index>(),
            point in any::<prop::sample::Index>(),
        ) {
            let mut sector = sector;
            sector.army.groups.clear();
            let unit = *which.get(&who_covers(&sector));
            let points = &sector.land.points;
            let lost = point.index(points.len());
            let place = Point::from(points[lost].place);
            sector.holders.change(|side, at, _| side == Side::Soviets && at == place);
            let (aside, back) = sector.land.seen_from(sector.units[unit].command_post(), place);
            let is_behind = back > 0.0 && aside.abs() <= PASSED_WITHIN + back;
            let was_ours = points[lost].belongs_to == Side::Finns;
            sector.covering_groups_look_around();
            prop_assert_eq!(sector.units[unit].is_on_the_way_back(), is_behind && was_ours);
        }

        #[test]
        fn the_general_of_the_division_commands_the_covering_groups_too(
            sector in a_division(), which in any::<prop::sample::Index>(),
            point in any::<prop::sample::Index>(), kind in 0..4_usize,
        ) {
            let place = point.get(&sector.land.points).place;
            let task = match kind {
                0 => Task::Attack(place),
                1 => Task::Defend(place),
                2 => Task::WithdrawTo(place),
                _ => Task::Patrol(place),
            };
            let unit = *which.get(&who_covers(&sector));
            let mut sector = sector;
            sector.army.groups.clear();
            sector.command(SectorCommand::Order { unit, task });
            let ordered = sector.units[unit].dispatches().orders().last().copied().expect("it was written");
            prop_assert_eq!(ordered.asked, task);
            // It goes on as before until the Order is there.
            prop_assert!(sector.units[unit].is_covering());
            let others = who_covers(&sector);
            sector.units[unit].does(task, sector.steps);
            // A Patrol is only a few men, and the company stays.
            prop_assert_eq!(sector.units[unit].is_covering(), kind == 3);
            let is_another = |it: &usize| *it != unit;
            let left: Vec<usize> = who_covers(&sector).into_iter().filter(is_another).collect();
            prop_assert_eq!(left, others.into_iter().filter(is_another).collect::<Vec<_>>());
        }

        #[test]
        fn one_order_reaches_everyone_in_a_regiment_or_in_the_covering_group_and_nobody_else(
            sector in a_division(), regiment in any::<prop::sample::Index>(),
            point in any::<prop::sample::Index>(),
        ) {
            let covers = who_covers(&sector);
            let regiments = sector.roll.regiments.len();
            let regiment = regiment.index(regiments + 1);
            let place = point.get(&sector.land.points).place;
            let before = sector.clone();
            let mut sector = sector;
            let task = Task::Defend(place);
            sector.command(SectorCommand::OrderRegiment { regiment, task });
            for unit in 0..sector.units.len() {
                let is_new = sector.units[unit].dispatches() != before.units[unit].dispatches();
                let is_meant = if regiment == regiments {
                    covers.contains(&unit)
                } else {
                    unit / (crate::sector::REGIMENT * crate::sector::BATTALION) == regiment && !covers.contains(&unit)
                };
                prop_assert_eq!(is_new, is_meant, "{}", unit);
            }
        }

        /// Every division has a depot from its first day, wherever its line is.
        #[test]
        fn only_places_behind_a_closer_depot_are_too_far_behind(
            division in any::<prop::sample::Index>(), line in any::<prop::sample::Index>(),
        ) {
            let lines = division.get(Land::whole_war()).lines();
            let land = *line.get(&lines);
            let away = |it: &StrategicPoint| land.away_from_the_line(it.place.into());
            let ours = || land.points.iter().filter(|it| it.belongs_to == Side::Finns);
            let depots: Vec<_> = ours().filter(|it| it.is_a_depot() && land.supplies_come_through(it)).collect();
            prop_assert!(!depots.is_empty());
            let farthest = depots.iter().map(|it| away(it)).fold(0.0, f32::max);
            for point in ours().filter(|it| land.is_far_behind(it)) {
                prop_assert!(away(point) > FAR_BEHIND);
                prop_assert!(!point.is_a_depot() || away(point) >= farthest);
            }
        }

        #[test]
        fn roads_are_mined_only_before_places_that_the_covering_groups_still_hold(
            sector in a_division(), point in any::<prop::sample::Index>(), is_lost: bool,
        ) {
            let mut sector = sector;
            let land = sector.land;
            let point = point.get(&land.points);
            let place = Point::from(point.place);
            if is_lost {
                sector.holders.change(|side, at, _| side == Side::Soviets && at == place);
            }
            are_met(&mut sector, 0, 100, 0);
            sector.army.groups[0].aim.target = point.place;
            let is_held = sector.holders.holder_at(place) == Side::Finns;
            let pace = sector.are_the_roads_mined(0);
            prop_assert!(pace > 0.0 && pace <= 1.0);
            prop_assert_eq!(pace < 1.0, is_held && sector.land.is_covered(point));
            // On the march to the main line, tanks wait for their infantry.
            prop_assert!(!sector.land.is_covered(point) || !sector.do_tanks_go_on_alone(0));
        }
    }
}
