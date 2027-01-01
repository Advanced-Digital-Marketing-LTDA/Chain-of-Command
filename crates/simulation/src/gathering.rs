//! Where companies go that are sent to one place together: close to it and to each other, and only where
//! they can stand.

use crate::sector::{BATTALION, Sector, SectorCommand};
use crate::terrain::{Mover, Point};
use crate::{Frozen, Land, Place, Task};

/// Companies side by side are this far apart, and those behind others this far behind them.
const BESIDE: f32 = 750.0;
const BEHIND: f32 = 500.0;
/// How much rather a company goes beside the others than behind them, or in front of them.
const RATHER_THAN_BEHIND: f32 = 1.25;
const RATHER_THAN_AHEAD: f32 = 3.0;

impl Land {
    /// The same command for the closest dry place, if it sends anyone onto water.
    pub(crate) fn on_dry_land(self, command: SectorCommand) -> SectorCommand {
        let for_a = |mover: Mover, task: Task| {
            let dry = |to: Place| self.ground.shore_for(to.into(), mover, Frozen::OPEN).into();
            task.place().map_or(task, |to| task.elsewhere(dry(to)))
        };
        match command {
            SectorCommand::Order { unit, task } => SectorCommand::Order {
                unit,
                task: for_a(Mover::Foot, task),
            },
            SectorCommand::OrderBattalion { battalion, task } => SectorCommand::OrderBattalion {
                battalion,
                task: for_a(Mover::Foot, task),
            },
            SectorCommand::OrderRegiment { regiment, task } => SectorCommand::OrderRegiment {
                regiment,
                task: for_a(Mover::Foot, task),
            },
            SectorCommand::OrderTanks { company, task } => SectorCommand::OrderTanks {
                company,
                task: for_a(Mover::Tanks, task),
            },
            _ => command,
        }
    }

    /// Dry places for so many companies, as close to this one as they have room. They stand side by side, and
    /// whoever has no room there stands behind the others. All of them can get to each other.
    pub(crate) fn gather_at(self, to: Point, companies: usize) -> Vec<Point> {
        let between = |one: Point, other: Point| {
            let (right, back) = self.seen_from(one, other);
            (right / BESIDE, back / BEHIND)
        };
        let costs = |at: Point| {
            let (right, back) = between(to, at);
            right.hypot((back * RATHER_THAN_BEHIND).max(-back * RATHER_THAN_AHEAD))
        };
        let mut spots: Vec<Point> = Vec::with_capacity(companies);
        for at in self.ground.dry_land_around(to, costs) {
            let has_room = spots.iter().all(|it| {
                let (right, back) = between(*it, at);
                right.hypot(back) >= 1.0
            });
            if has_room {
                spots.push(at);
            }
            if spots.len() == companies {
                break;
            }
        }
        spots
    }
}

impl Sector {
    /// Every company of these battalions gets an Order for a place of its own close to the one that is
    /// meant. Whoever is farthest west goes to the west, and whoever is farthest back stays behind.
    pub(crate) fn orders_together(&mut self, battalions: &[usize], task: Task) {
        let companies = Self::companies_of;
        let now = self.steps;
        let Some(to) = task.place() else {
            for unit in battalions.iter().flat_map(|it| companies(*it)) {
                self.gives(unit, task);
            }
            return;
        };
        let to = Point::from(to);
        // How far to the right of the place it is, and how far behind it, in whole metres.
        let from_there = |at: Point| {
            let (right, back) = self.land.seen_from(to, at);
            (right as i32, back as i32)
        };
        let is_at = |unit: usize| {
            let at = self.units[unit].believed_at(now).middle();
            at.map_or((0, 0), |at| from_there(at.into()))
        };
        let mut from_the_left = battalions.to_vec();
        from_the_left.sort_by_key(|it| companies(*it).map(|unit| is_at(unit).0).sum::<i32>());
        let mut spots = self.land.gather_at(to, battalions.len() * BATTALION);
        spots.sort_by_key(|spot| from_there(*spot).0);
        let mut orders = Vec::new();
        for (battalion, spots) in from_the_left.into_iter().zip(spots.chunks_mut(BATTALION)) {
            let mut its: Vec<usize> = companies(battalion).collect();
            its.sort_by_key(|unit| is_at(*unit).1);
            spots.sort_by_key(|spot| from_there(*spot).1);
            let last = BATTALION - 1;
            its[..last].sort_by_key(|unit| is_at(*unit).0);
            spots[..last].sort_by_key(|spot| from_there(*spot).0);
            orders.extend(its.into_iter().zip(spots.iter().copied()));
        }
        for (unit, to) in orders {
            self.gives(unit, task.elsewhere(to.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::sector::REGIMENT;
    use crate::terrain::tests::on_the_water;
    use crate::{Ground, Terrain};

    fn a_division() -> impl Strategy<Value = Land> {
        prop::sample::select(Land::isthmus())
    }

    /// Any place on the map. Half of them are on water.
    fn anywhere() -> impl Strategy<Value = Point> {
        let (wide, deep) = Terrain::of_the_isthmus().size();
        let anywhere = (0..wide, 0..deep).prop_map(|(east, north)| Place { east, north }.into());
        prop_oneof![anywhere, on_the_water()]
    }

    /// A place without any water within two kilometres.
    fn with_room() -> impl Strategy<Value = Point> {
        let ground = Terrain::of_the_isthmus();
        let around = |at: Point| {
            let each = || (-20..=20).map(|it| (it * 100) as f32);
            each().flat_map(move |east| {
                each().map(move |north| Point {
                    east: at.east + east,
                    north: at.north + north,
                })
            })
        };
        anywhere().prop_filter("there is water", move |at| {
            around(*at).all(|it| ground.shore(it, Frozen::OPEN) == it)
        })
    }

    fn a_task() -> impl Strategy<Value = fn(Place) -> Task> {
        prop::sample::select(vec![
            Task::Defend as fn(Place) -> Task,
            Task::Attack,
            Task::WithdrawTo,
            Task::Patrol,
        ])
    }

    fn is_dry(land: Land, at: Point) -> bool {
        land.ground.ground(at) != Ground::Ice && land.ground.shore(at, Frozen::OPEN) == at
    }

    fn ordered_to(sector: &Sector, unit: usize) -> Point {
        let order = sector.units[unit].dispatches().orders().last();
        let order = order.expect("it was written");
        order.task.place().expect("it names one").into()
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 64, ..Default::default() })]

        /// Wherever the general points, each company gets a dry place of its own, and can get from there to all
        /// the others.
        #[test]
        fn companies_gather_where_they_can_stand(
            land in a_division(), at in anywhere(), companies in 1..=18_usize,
        ) {
            let to = land.ground.shore(at, Frozen::OPEN);
            let spots = land.gather_at(to, companies);
            prop_assert_eq!(spots.len(), companies);
            prop_assert_eq!(spots[0], to);
            for (number, spot) in spots.iter().enumerate() {
                prop_assert!(is_dry(land, *spot));
                let way = land.ground.route(to, *spot, Mover::Skis, Frozen::OPEN);
                prop_assert!(way.is_some());
                for other in &spots[..number] {
                    let (right, back) = land.seen_from(*spot, *other);
                    prop_assert!((right / BESIDE).hypot(back / BEHIND) >= 0.999);
                }
            }
        }

        /// Where no water is near, they are no further apart than they have to be, beside each other rather
        /// than behind, and nobody is a whole row in front.
        #[test]
        fn companies_stay_close_together_where_they_have_room(
            land in a_division(), to in with_room(), companies in 1..=9_usize,
        ) {
            let spots = land.gather_at(to, companies).into_iter().map(|it| land.seen_from(to, it));
            let spots: Vec<(f32, f32)> = spots.collect();
            let between = |of: fn(&(f32, f32)) -> f32| {
                let (least, most) = spots.iter().map(of).fold((0.0_f32, 0.0_f32), |(a, b), it| (a.min(it), b.max(it)));
                (least, most, most - least)
            };
            let (_, _, wide) = between(|it| it.0);
            let (ahead, _, deep) = between(|it| it.1);
            prop_assert!(spots.iter().all(|(right, back)| right.hypot(*back) <= 2.5 * BESIDE));
            prop_assert!(-ahead < BEHIND);
            prop_assert!(companies == 1 || wide > deep);
        }

        /// The same goes for a single company or platoon, a battalion, a regiment and tanks.
        #[test]
        fn nobody_is_sent_onto_water(
            land in a_division(), seed: u64, at in anywhere(), task in a_task(), which in any::<prop::sample::Index>(),
            platoon in 0..crate::unit::PLATOONS, attacks: bool,
        ) {
            let sector = Sector::at(land, seed);
            let place = Place::from(at);
            let task = task(place);
            let unit = which.index(sector.units.len());
            let battalion = unit / BATTALION;
            // Whoever is in no regiment goes together as well.
            let regiment = (battalion / REGIMENT).min(sector.roll.regiments.len());
            let sends = Task::SendPlatoon { platoon, to: place, attacks };
            for command in [
                SectorCommand::Order { unit, task },
                SectorCommand::Order { unit, task: sends },
                SectorCommand::OrderBattalion { battalion, task },
                SectorCommand::OrderRegiment { regiment, task },
            ] {
                let mut sector = sector.clone();
                sector.command(command);
                let to = ordered_to(&sector, unit);
                prop_assert!(is_dry(land, to));
                if matches!(command, SectorCommand::Order { .. }) {
                    prop_assert_eq!(to, land.ground.shore(place.into(), Frozen::OPEN));
                }
            }
            prop_assert!(is_dry(land, land.ground.position(place)));
            let tanks = land.on_dry_land(SectorCommand::OrderTanks { company: 0, task });
            let SectorCommand::OrderTanks { task, .. } = tanks else { unreachable!() };
            let to = Point::from(task.place().unwrap());
            prop_assert_eq!(land.ground.shore_for(to, Mover::Tanks, Frozen::OPEN), to);
        }

        /// Companies of a battalion get places next to each other, and nobody crosses in front of the others:
        /// whoever was further to the west goes further to the west.
        #[test]
        fn battalions_stay_in_their_order_from_west_to_east(
            land in a_division(), seed: u64, at in anywhere(), which in any::<prop::sample::Index>(),
        ) {
            let mut sector = Sector::at(land, seed);
            let regiment = which.index(sector.roll.regiments.len());
            let battalions: Vec<usize> = (regiment * REGIMENT..(regiment + 1) * REGIMENT).collect();
            let to = land.ground.shore(at, Frozen::OPEN);
            let right = |at: Point| land.seen_from(to, at).0;
            let now = sector.steps;
            let middle = |sector: &Sector, battalion: usize| -> f32 {
                let its = Sector::companies_of(battalion);
                its.map(|it| {
                    let at = sector.units[it].believed_at(now).middle();
                    at.map_or(0.0, |at| right(at.into()))
                }).sum()
            };
            let before: Vec<f32> = battalions.iter().map(|it| middle(&sector, *it)).collect();
            sector.command(SectorCommand::OrderRegiment { regiment, task: Task::Defend(at.into()) });
            let edges = |battalion: usize| {
                let its = Sector::companies_of(battalion).map(|it| right(ordered_to(&sector, it)));
                its.fold((f32::INFINITY, f32::NEG_INFINITY), |(from, to), it| (from.min(it), to.max(it)))
            };
            for (one, was) in battalions.iter().zip(&before) {
                for (other, other_was) in battalions.iter().zip(&before) {
                    if was + 10.0 < *other_was {
                        prop_assert!(edges(*one).1 <= edges(*other).0 + 2.0);
                    }
                }
            }
        }
    }
}
