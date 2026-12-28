use serde::{Deserialize, Serialize};

use crate::day::DAY;
use crate::relations::COMMANDER_REMOVED_BELOW;
use crate::terrain::Point;
use crate::unit::Whereabouts;
use crate::war::steps_in;
use crate::{Claim, Mission, Place, Sector, SectorCommand, Side, Sighting, Task, Terrain};

/// Fewer enemies than this are not worth shells.
const WORTH_SHELLS: usize = 40;
/// Shells never fall this close to where the general thinks that Finns are.
const TOO_CLOSE: f32 = 350.0;
/// Enemies this close to the line are worth shells.
const NEAR_THE_LINE: i32 = 1_400;
/// A company stays where it was sent for this long, and one with fewer men than this isn't sent to
/// help.
const STAYS_FOR: u64 = steps_in(70 * 60);
const FIT_TO_HELP: usize = 60;
/// Help isn't sent twice to the same place within this time.
const HELPS_AGAIN_AFTER: u64 = steps_in(60 * 60);
const SAME_PLACE: f32 = 600.0;
/// A company this close to its post is there.
const AT_ITS_POST: f32 = 300.0;
/// Where a company stands each morning, from the most to the least important place.
const POSTS: [Place; 6] = [
    Terrain::SUMMA_VILLAGE,
    Terrain::LAHDE,
    Place {
        east: 3_100,
        north: 2_310,
    },
    Place {
        east: 5_250,
        north: 2_400,
    },
    Place {
        east: 6_050,
        north: 2_350,
    },
    Place {
        east: 1_250,
        north: 2_320,
    },
];

/// The Branch General when a Platoon Leader is played. They know only what Reports tell them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct General {
    /// When each company was last sent somewhere.
    sent_at: Vec<Option<u64>>,
    /// Where each company belongs.
    posts: Vec<Option<Place>>,
    /// Where help was sent, and when.
    helped: Vec<(Place, u64)>,
}

impl General {
    /// They begin by putting one of the companies behind the line in Summa.
    pub fn new(sector: &mut Sector) -> Self {
        let mut general = Self {
            sent_at: vec![None; sector.units().len()],
            posts: vec![None; sector.units().len()],
            helped: Vec::new(),
        };
        general.plan_the_day(sector);
        general
    }

    fn send(&mut self, sector: &mut Sector, unit: usize, task: Task) {
        self.sent_at[unit] = Some(sector.steps());
        sector.command(SectorCommand::Order { unit, task });
    }

    /// Gives each post to the nearest company that has none yet, at the start of a day. What was
    /// lost has to be taken back.
    pub fn plan_the_day(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        self.removes_commanders(sector);
        let units = sector.units().iter();
        let mut free: Vec<(usize, Place)> = units
            .map(|unit| middle(&unit.believed_at(now)))
            .enumerate()
            .filter_map(|(unit, at)| Some((unit, at?)))
            .collect();
        for post in POSTS {
            let away = |(_, at): &(usize, Place)| distance(*at, post);
            let nearest =
                (0..free.len()).min_by(|a, b| away(&free[*a]).total_cmp(&away(&free[*b])));
            let Some(nearest) = nearest else {
                return;
            };
            let company = free.swap_remove(nearest);
            self.posts[company.0] = Some(post);
            let is_lost = sector
                .known_holders()
                .any(|(point, holder)| point.place == post && holder == Side::Soviets);
            if is_lost {
                self.send(sector, company.0, Task::Attack(post));
            } else if away(&company) > AT_ITS_POST {
                self.send(sector, company.0, Task::Defend(post));
            }
        }
    }

    /// Whoever has lost the general's confidence is replaced.
    fn removes_commanders(&self, sector: &mut Sector) {
        for unit in 0..sector.units().len() {
            if sector.units()[unit].regard().standing < COMMANDER_REMOVED_BELOW {
                sector.command(SectorCommand::RemoveCommander(unit));
            }
        }
    }

    /// Acts on the Reports that arrive now.
    pub fn reads(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        for unit in 0..sector.units().len() {
            for report in sector.units()[unit].dispatches().arriving(now) {
                match report.read.claim {
                    Claim::Spotted(seen) | Claim::PatrolSaw(seen) => self.shells(sector, seen),
                    Claim::NeedRadio(help) => sector.command(SectorCommand::SendRadio(unit, help)),
                    Claim::NeedEngineers => sector.command(SectorCommand::SendEngineers(unit)),
                    Claim::NeedHelp
                    | Claim::BrokenThrough
                    | Claim::Withdrawing
                    | Claim::MenRan
                    | Claim::Surrendered => {
                        self.helps(sector, unit, report.read.claim);
                    }
                    _ => {}
                }
            }
        }
    }

    fn shells(&self, sector: &mut Sector, seen: Sighting) {
        let units = sector.units().iter();
        let believed = units.flat_map(|unit| unit.believed_at(sector.steps()).platoons);
        let mut finns = believed.flatten();
        let is_safe = finns.all(|at| distance(at, seen.at) > TOO_CLOSE);
        let mut missions = sector.guns().missions().iter();
        let is_new = missions.all(|it| distance(it.at, seen.at) > Mission::REACH as f32);
        if seen.men >= WORTH_SHELLS && seen.at.north > NEAR_THE_LINE && is_safe && is_new {
            sector.command(SectorCommand::Shell(seen.at));
        }
    }

    /// Sends a company behind this one, or to the village or junction it leaves open.
    fn helps(&mut self, sector: &mut Sector, unit: usize, claim: Claim) {
        let now = sector.steps();
        let Some(at) = middle(&sector.units()[unit].believed_at(now)) else {
            return;
        };
        let to = if claim == Claim::NeedHelp {
            at
        } else {
            let [summa, lahde] = [Terrain::SUMMA_VILLAGE, Terrain::LAHDE];
            if distance(at, summa) < distance(at, lahde) {
                summa
            } else {
                lahde
            }
        };
        self.helped
            .retain(|(_, sent_at)| now < sent_at + HELPS_AGAIN_AFTER);
        let mut helped = self.helped.iter();
        if helped.any(|(place, _)| distance(*place, to) < SAME_PLACE) {
            return;
        }
        let Some(helper) = self.nearest_to(sector, to, now) else {
            return;
        };
        if helper != unit {
            self.helped.push((to, now));
            self.send(sector, helper, Task::Defend(to));
        }
    }

    /// The closest company behind the line that is strong enough and hasn't just been sent
    /// somewhere, as far as Reports say.
    fn nearest_to(&self, sector: &Sector, place: Place, now: u64) -> Option<usize> {
        let can_go = |unit: &usize| {
            let rested = self.sent_at[*unit].is_none_or(|at| now > at + STAYS_FOR);
            rested && self.can_help(sector, *unit)
        };
        let from = |unit: usize| middle(&sector.units()[unit].believed_at(now));
        (0..sector.units().len())
            .filter(can_go)
            .filter_map(|unit| Some((unit, distance(from(unit)?, place))))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(unit, _)| unit)
    }

    fn can_help(&self, sector: &Sector, unit: usize) -> bool {
        let now = sector.steps();
        let is_needed = self.posts[unit].is_some_and(|post| POSTS[..4].contains(&post));
        let unit = &sector.units()[unit];
        let reports = unit.dispatches().reports().iter();
        let today = reports.filter(|it| it.has_arrived(now) && it.written_at + DAY > now);
        let lost = today.map(|report| report.read.losses);
        !is_needed && unit.men() - lost.max().unwrap_or(0).min(unit.men()) >= FIT_TO_HELP
    }
}

fn middle(known: &Whereabouts) -> Option<Place> {
    let [first, middle, last] = known.platoons;
    middle.or(first).or(last)
}

fn distance(a: Place, b: Place) -> f32 {
    Point::from(a).distance(b.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn missions_after(seen: &[(i32, i32, usize)]) -> usize {
        let sector = &mut Sector::new(1);
        let general = General::new(sector);
        for (east, north, men) in seen.iter().copied() {
            let at = Place { east, north };
            general.shells(
                sector,
                Sighting {
                    at,
                    men,
                    tanks: 0,
                    seen_at: 0,
                },
            );
        }
        sector.guns().missions().len()
    }

    #[test]
    fn only_a_crowd_near_the_line_and_away_from_finns_is_shelled() {
        assert_eq!(missions_after(&[(3_300, 1_700, 40)]), 1);
        assert_eq!(missions_after(&[(3_300, 1_700, 39)]), 0);
        assert_eq!(missions_after(&[(3_300, 1_401, 40)]), 1);
        assert_eq!(missions_after(&[(3_300, 1_400, 40)]), 0);
        let Place { east, north } = Terrain::SUMMA_VILLAGE;
        assert_eq!(missions_after(&[(east, north, 40)]), 0);
    }

    #[test]
    fn the_same_place_is_not_shelled_twice() {
        assert_eq!(missions_after(&[(3_300, 1_700, 40), (3_500, 1_700, 40)]), 1);
        assert_eq!(missions_after(&[(3_300, 1_700, 40), (3_501, 1_700, 40)]), 2);
    }

    #[test]
    fn a_company_that_broke_gets_help_at_the_closer_of_summa_and_lahde() {
        let [summa, lahde] = [Terrain::SUMMA_VILLAGE, Terrain::LAHDE];
        let mut sent_to = Vec::new();
        for unit in 0..Sector::new(1).units().len() {
            let sector = &mut Sector::new(1);
            let mut general = General::new(sector);
            let at = middle(&sector.units()[unit].believed_at(0)).expect("it is there");
            general.helps(sector, unit, Claim::BrokenThrough);
            general.helps(sector, unit, Claim::BrokenThrough);
            let is_near_summa = distance(at, summa) < distance(at, lahde);
            let closer = if is_near_summa { summa } else { lahde };
            assert!(general.helped.len() <= 1);
            assert!(general.helped.iter().all(|(to, _)| *to == closer));
            sent_to.extend(general.helped);
        }
        assert!([summa, lahde].iter().all(|it| sent_to.contains(&(*it, 0))));
    }
}
