//! The coastal forts, whose guns nobody can move. Any general whose Sector is within their reach can ask them
//! to fire, as long as the Finns hold the fort and it has shells.

use serde::{Deserialize, Serialize};

use crate::calendar::{Calendar, Fort};
use crate::sector::{Mission, Sector};
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::{Place, Side};

/// What a Sector knows of a fort: how many shells it has, until when it fires at something else, and whether
/// the Finns hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Battery {
    /// Its number among all forts.
    pub fort: usize,
    pub shells: usize,
    free_at: u64,
    pub is_held: bool,
    /// Shells that this Sector has asked for since all Sectors last met.
    fired: usize,
    /// How many of its guns work.
    guns: usize,
    /// Shells that it doesn't fire at anything on land.
    keeps: usize,
}

/// A coastal fort that the Finns hold, as it is now.
#[derive(Clone, Copy, Debug)]
pub struct FortNow {
    pub fort: &'static Fort,
    pub shells: usize,
    /// How many of those are only for ships.
    pub for_ships: usize,
    /// How many of its guns work.
    pub guns: usize,
}

/// Every fort that reaches any place on the front of this Sector.
pub(crate) fn at_first(front: impl Iterator<Item = Point> + Clone) -> Vec<Battery> {
    let all = Calendar::get().forts.iter().enumerate();
    let near = all.filter(|(_, fort)| {
        let at = Point::from(fort.at);
        front.clone().any(|part| part.distance(at) <= fort.reach)
    });
    let new = near.map(|(number, fort)| Battery {
        fort: number,
        shells: fort.shells,
        free_at: 0,
        is_held: true,
        fired: 0,
        guns: fort.count,
        keeps: 0,
    });
    new.collect()
}

impl Battery {
    fn fort(&self) -> &'static Fort {
        &Calendar::get().forts[self.fort]
    }

    /// Where the fort with this number stands, and how far it reaches.
    pub fn stands_at(fort: usize) -> (Vec<Point>, f32) {
        let fort = &Calendar::get().forts[fort];
        (vec![fort.at.into()], fort.reach)
    }

    pub fn is_free(&self, now: u64) -> bool {
        now >= self.free_at
    }

    pub fn is_busy_until(&mut self, then: u64) {
        self.free_at = self.free_at.max(then);
    }

    pub fn has_guns(&mut self, guns: usize) {
        self.guns = guns;
    }

    /// It fires at land targets only with what it has beyond these.
    pub fn keeps_for_ships(&mut self, shells: usize) {
        self.keeps = shells;
    }

    /// For how long one mission keeps it busy. Fewer guns need longer to load and fire as many shells.
    fn needs(&self) -> u64 {
        Mission::LASTS * self.fort().count as u64 / self.guns.max(1) as u64
    }

    /// Whether it can fire at this place now.
    fn can_fire_at(&self, at: Place, now: u64) -> bool {
        let fort = self.fort();
        let away = Point::from(fort.at).distance(at.into());
        self.is_held
            && self.guns > 0
            && self.shells >= fort.shells_a_mission + self.keeps
            && self.is_free(now)
            && away <= fort.reach
    }
}

impl Sector {
    /// The forts that reach this Sector and are still held.
    pub fn forts(&self) -> impl Iterator<Item = FortNow> {
        let held = self.forts.iter().filter(|it| it.is_held);
        held.map(|it| FortNow {
            fort: it.fort(),
            shells: it.shells,
            for_ships: it.keeps.min(it.shells),
            guns: it.guns,
        })
    }

    /// The fort with the biggest guns that can fire at this place now, by its number here.
    pub(crate) fn fort_for(&self, at: Place) -> Option<usize> {
        let all = self.forts.iter().enumerate();
        let can = all.filter(|(_, it)| it.can_fire_at(at, self.steps));
        let biggest = can.max_by(|(_, a), (_, b)| a.fort().shell_kg.total_cmp(&b.fort().shell_kg));
        biggest.map(|(number, _)| number)
    }

    /// Whether any fort can fire at this place now.
    pub fn a_fort_can_fire_at(&self, at: Place) -> bool {
        self.fort_for(at).is_some()
    }

    pub(crate) fn asks_a_fort(&mut self, at: Place) {
        let Some(number) = self.fort_for(at) else {
            return;
        };
        let takes = self.random.pick(crate::dispatches::STAFF_TAKES);
        let begins_at = self.steps + takes;
        let battery = &mut self.forts[number];
        let shells = battery.fort().shells_a_mission;
        battery.shells -= shells;
        battery.fired += shells;
        battery.free_at = begins_at + battery.needs();
        let fort = battery.fort;
        self.guns.missions.push(Mission {
            at,
            begins_at,
            fort: Some(fort),
        });
        let id = self.decides(Who::General, What::AsksAFort(at));
        self.trace.is_because(Thing::Shells(begins_at), [id]);
    }
}

/// Sectors that meet agree on whom each fort fires for and what it has left, and hear who holds it.
pub(crate) fn forts_are_shared(sectors: &mut [&mut Sector]) {
    for (number, fort) in Calendar::get().forts.iter().enumerate() {
        let owner = sectors.iter().find(|it| it.land.division() == fort.of);
        let is_held = owner.is_some_and(|sector| {
            let mut points = sector.holders.each();
            let own = points.find(|(point, _)| point.name == fort.point);
            own.expect("the fort is at a Strategic Point").1 == Side::Finns
        });
        let all = sectors.iter().enumerate();
        let all = all.flat_map(|(sector, it)| it.forts.iter().map(move |it| (sector, it)));
        let all = all.filter(|(_, it)| it.fort == number);
        // Several can ask at once, and it does what it can begin with first.
        let asked = all.filter(|(_, it)| it.fired > 0);
        let first = asked.min_by_key(|(_, it)| it.free_at);
        let first = first.map(|(sector, it)| (sector, it.fired, it.free_at));
        for (index, sector) in sectors.iter_mut().enumerate() {
            let Some(it) = sector.forts.iter_mut().find(|it| it.fort == number) else {
                continue;
            };
            it.is_held = is_held;
            let Some((heard, fired, free_at)) = first else {
                continue;
            };
            let is_refused = it.fired > 0 && index != heard;
            let (was_free_at, needs) = (it.free_at, it.needs());
            it.shells = it.shells + it.fired - fired;
            (it.fired, it.free_at) = (0, free_at);
            if is_refused {
                let missions = &mut sector.guns.missions;
                missions
                    .retain(|it| it.fort != Some(number) || it.begins_at + needs != was_free_at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Land;

    fn front(seed: u64) -> Vec<Sector> {
        let lands = Land::on_the_first_day().iter();
        lands.map(|land| Sector::at(*land, seed)).collect()
    }

    fn meet(sectors: &mut [Sector]) {
        let mut all: Vec<&mut Sector> = sectors.iter_mut().collect();
        forts_are_shared(&mut all);
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Whoever asks for its fire, a fort never fires more shells than it had, and everyone it reaches
        /// knows what is left. If several ask at once, it fires for one of them. One that is lost never fires
        /// again.
        #[test]
        fn a_fort_fires_what_it_has_and_no_more(
            seed: u64, asks in prop::collection::vec((prop::collection::vec((0..6_usize, any::<prop::sample::Index>()), 1..4), 0..4_u64), 1..16),
            few in 0..200_usize, is_lost: bool,
        ) {
            let mut sectors = front(seed);
            for sector in &mut sectors {
                for battery in &mut sector.forts {
                    battery.shells = few;
                }
                if is_lost {
                    sector.holders.are_known_from(|_| Side::Soviets);
                }
            }
            meet(&mut sectors);
            let mut fired = vec![0; Calendar::get().forts.len()];
            let missions = |sectors: &[Sector], fort: usize| {
                let all = sectors.iter().flat_map(|it| it.guns.missions.clone());
                all.filter(|it| it.fort == Some(fort)).count()
            };
            for (at_once, hours) in asks {
                let before: Vec<_> = (0..fired.len()).map(|it| missions(&sectors, it)).collect();
                let mut asked = vec![false; fired.len()];
                for (number, at) in at_once {
                    let sector = &mut sectors[number];
                    let place = at.get(&sector.land.points).place;
                    let can = sector.a_fort_can_fire_at(place);
                    let known = sector.guns.missions.len();
                    sector.asks_a_fort(place);
                    prop_assert_eq!(sector.guns.missions.len(), known + usize::from(can));
                    if can {
                        prop_assert!(!is_lost);
                        let mission = sector.guns.missions.last().unwrap();
                        let fort = mission.fort.unwrap();
                        let its = &Calendar::get().forts[fort];
                        prop_assert!(Point::from(its.at).distance(place.into()) <= its.reach);
                        prop_assert!(!sector.forts.iter().any(|it| it.fort == fort && it.can_fire_at(place, sector.steps)), "it is busy now");
                        asked[fort] = true;
                    }
                }
                meet(&mut sectors);
                for (fort, asked) in asked.into_iter().enumerate() {
                    fired[fort] += usize::from(asked) * Calendar::get().forts[fort].shells_a_mission;
                    prop_assert_eq!(missions(&sectors, fort), before[fort] + usize::from(asked));
                }
                for sector in &mut sectors {
                    for battery in &sector.forts {
                        prop_assert_eq!(battery.shells, few - fired[battery.fort]);
                    }
                    sector.steps += hours * crate::day::HOUR;
                }
            }
        }
    }
}
