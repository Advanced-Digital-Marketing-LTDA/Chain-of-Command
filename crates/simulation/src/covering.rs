//! The groups that cover the ground between the border and the main line. A Corps General has told them to
//! delay the enemy: they make a stand at one line after the other, and go back before they are lost.

use crate::points::{Side, StrategicPoint};
use crate::terrain::Point;
use crate::unit::Unit;
use crate::{Land, Place, Sector, SectorCommand, Sighting};

/// Whatever lies this far before the main line, in metres, belongs to the ground that is covered.
const BEFORE_THE_LINE: f32 = 1_000.0;
/// A company goes back before this many enemies for each of its men.
const TOO_MANY: f32 = 2.0;
/// A tank counts like this many men.
const A_TANK_COUNTS: f32 = 10.0;
/// What mines and roadblocks leave of the pace of whoever advances against a covering group. All of
/// these had gone back to the main line by 6 December.
const MINES_LEAVE: f32 = 0.35;
/// It also goes back when the enemy holds a Strategic Point behind it that is no further aside than this,
/// in metres.
const PASSED_WITHIN: f32 = 10_000.0;

impl Land {
    /// Whether this Finnish Strategic Point lies between the border and the main line.
    pub(crate) fn is_covered(self, point: &StrategicPoint) -> bool {
        point.belongs_to == Side::Finns && self.lies_before_the_line(point.place.into())
    }

    fn lies_before_the_line(self, at: Point) -> bool {
        let line = self.front.parts[self.part_at(at)];
        self.from_here(line.into(), at).1 < -BEFORE_THE_LINE
    }

    /// Where the company with this number makes its stands, one place after the other.
    pub(crate) fn stands_of(self, unit: usize) -> &'static [Place] {
        let finns = &self.setting().finns;
        let others = finns.companies.len() - finns.covering.len();
        let covers = unit.checked_sub(others);
        covers.map_or(&[], |unit| &finns.covering[unit])
    }

    /// Whether goods for this side come through here. Nothing comes to the Finns from before their line.
    pub(crate) fn supplies_come_through(self, point: &StrategicPoint) -> bool {
        point.brings_supplies() && !self.is_covered(point)
    }
}

impl Unit {
    /// Whether it covers the ground before the main line, and the General of the division can't command
    /// it.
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
            let (aside, back) = self.land.from_here(at, point.place.into());
            holder == Side::Soviets
                && point.belongs_to == Side::Finns
                && back > 0.0
                && aside.abs() <= PASSED_WITHIN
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
        !self.army.tactics.keeps_tanks_with_infantry && !self.land.lies_before_the_line(target.into())
    }

    /// Whether this is for companies that the division doesn't command.
    pub(crate) fn is_for_the_corps(&self, command: SectorCommand) -> bool {
        let covers = |unit: usize| self.units[unit].is_covering();
        match command {
            SectorCommand::Order { unit, .. }
            | SectorCommand::RemoveCommander(unit)
            | SectorCommand::ExecuteCommander(unit)
            | SectorCommand::SendEngineers(unit)
            | SectorCommand::SendRadio(unit, _)
            | SectorCommand::Prioritise(unit, _) => covers(unit),
            SectorCommand::OrderBattalion { battalion, .. } => {
                Self::companies_of(battalion).any(covers)
            }
            SectorCommand::OrderRegiment { .. }
            | SectorCommand::OrderTanks { .. }
            | SectorCommand::Shell(_)
            | SectorCommand::Surrender => false,
        }
    }
}
