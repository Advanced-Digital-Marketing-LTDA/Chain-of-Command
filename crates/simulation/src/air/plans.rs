//! What a general orders an Air Mission to be: how many aircraft go, when, and what they do if the weather is bad.
//! Whoever is planned is set aside on the ground until then.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::raids::destroys;
use super::{
    AirForce, AirMission, AirOutlook, Aircraft, Flight, Mix, Refusal, Target, chance_in,
    is_good_to_fly, kind, never_flies_in, reach_of, sorties_on,
};
use crate::airfields::part_on_the_strip;
use crate::calendar::Day;
use crate::day::{DAY, HOUR};
use crate::terrain::Point;
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Land, Place, Sector, Side};

/// Fighters that wait on the ground do so for this long, take off this long after they have heard of enemies who go
/// to a place this close to the one they guard, in metres, and get there this much earlier. They stay on the ground if
/// the bombers would be there first.
const WAITS_FOR: u64 = 12 * HOUR;
pub(super) const TAKES_OFF_IN: u64 = steps_in(3 * 60);
pub const GUARDS_WITHIN: f32 = 30_000.0;
pub(super) const STAYS_AHEAD: u64 = steps_in(60);

/// What aircraft do if the weather is bad when they should fly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InBadWeather {
    /// They look again every day at the same time.
    Waits,
    StaysHome,
    /// They go in everything but a storm or the worst cold.
    Flies,
}

impl InBadWeather {
    pub const ALL: [Self; 3] = [Self::Waits, Self::StaysHome, Self::Flies];
}

/// One Air Mission as it was ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirPlan {
    pub mission: AirMission,
    pub at: Place,
    /// Whether bombers go for the houses there, even if there is a depot or a railway too.
    pub goes_for_houses: bool,
    /// So many go, or all that can if those are fewer.
    pub aircraft: usize,
    /// The fighters that go along with bombers.
    pub escort: usize,
    /// When they shall be there, in steps. Without a time, as soon as they can.
    pub over_at: Option<u64>,
    pub in_bad_weather: InBadWeather,
}

impl AirPlan {
    /// As many Finns as usually fly together, at once and in good weather.
    pub fn usual(mission: AirMission, at: Place) -> Self {
        Self {
            mission,
            at,
            goes_for_houses: false,
            aircraft: kind(Side::Finns, mission).aircraft,
            escort: 0,
            over_at: None,
            in_bad_weather: InBadWeather::StaysHome,
        }
    }
}

/// An Air Mission that is still to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedMission {
    pub id: u32,
    /// The division that it is for, whose corps sends it.
    pub division: usize,
    /// Whether that division has asked for it.
    pub was_asked_for: bool,
    pub plan: AirPlan,
    /// When they are there as things stand, or wait on the ground from then on.
    pub over_at: u64,
    /// How often the weather has put it off.
    pub put_off: u32,
    /// The number of the airfield that they start from.
    pub base: usize,
}

/// The same, with what only the air force needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Planned {
    pub(super) it: PlannedMission,
    /// They set out then, and are back or stop waiting by the end.
    pub(super) from: u64,
    until: u64,
}

impl Planned {
    /// The flight says how long the way takes.
    fn new(it: PlannedMission, way: &Flight) -> Self {
        let (from, until) = if it.plan.mission == AirMission::Interception {
            (it.over_at, it.over_at + WAITS_FOR)
        } else {
            let from = it.over_at - way.arrives_at().min(it.over_at);
            (from, from + way.lands_at())
        };
        Self { it, from, until }
    }

    /// How many aircraft of this kind are set aside for it.
    pub(super) fn of(&self, aircraft: Aircraft) -> usize {
        let plan = self.it.plan;
        let mut its = 0;
        if plan.mission.aircraft() == aircraft {
            its += plan.aircraft;
        }
        if aircraft == Aircraft::Fighters {
            its += plan.escort;
        }
        its
    }

    fn overlaps(&self, from: u64, until: u64) -> bool {
        self.from <= until && from <= self.until
    }

    /// Whether these fighters are on the ground and ready now.
    fn waits_at(&self, now: u64) -> bool {
        self.it.plan.mission == AirMission::Interception && (self.from..self.until).contains(&now)
    }
}

impl AirForce {
    /// What every corps has planned, in the order in which it was.
    pub fn planned(&self) -> impl Iterator<Item = &PlannedMission> {
        self.planned.iter().map(|it| &it.it)
    }

    /// The plans of the corps with this name.
    fn plans_of<'a>(&'a self, corps: &'a str) -> impl Iterator<Item = &'a Planned> {
        let its = self.planned.iter();
        its.filter(move |it| self.corps[it.it.division].as_deref() == Some(corps))
    }

    /// How many flights of these aircraft are left on the day of this time, and how many that day has. Whatever flies
    /// more than a day has is missing on the next one.
    fn on_that_day(
        &self,
        corps: &str,
        aircraft: Aircraft,
        from: u64,
        but: Option<u32>,
        now: u64,
    ) -> (usize, usize) {
        let fleet = self.fleet(corps, aircraft, now);
        let booked_on = |day: Day, before: usize| {
            let others = self.plans_of(corps).filter(|it| Some(it.it.id) != but);
            let others = others.filter(|it| Day::at(it.from) == day);
            before + others.map(|it| it.of(aircraft)).sum::<usize>()
        };
        let all = |day| sorties_on(day, aircraft, fleet.types);
        let (today, then) = (Day::at(now), Day::at(from));
        let before = (today.0..then.0).map(Day).fold(fleet.flown, |before, day| {
            booked_on(day, before).saturating_sub(all(day))
        });
        (all(then).saturating_sub(booked_on(then, before)), all(then))
    }

    /// A day is over. Whoever has flown more than it had begins the next one with what is too much.
    pub(super) fn is_rested(&mut self, ended: Day) {
        for aircraft in Aircraft::ALL {
            let corps: BTreeSet<&Option<String>> = self.corps.iter().collect();
            for corps in corps {
                let its = self.corps.iter().zip(&mut self.squadrons);
                let its = its.filter(|(of, _)| *of == corps);
                let mut its: Vec<_> = its.map(|(_, all)| &mut all[aircraft as usize]).collect();
                let all: Mix = its.iter().map(|it| it.types).sum();
                let mut rest = sorties_on(ended, aircraft, all);
                for squadron in &mut its {
                    let rests = squadron.flown_today.min(rest);
                    squadron.flown_today -= rests;
                    rest -= rests;
                }
            }
        }
    }

    /// How many aircraft of this kind the corps could send out from this airfield then, for so long, if it planned
    /// nothing with the number `but`. Or why it has none.
    pub(super) fn free(
        &self,
        corps: &str,
        aircraft: Aircraft,
        base: usize,
        (from, until): (u64, u64),
        but: Option<u32>,
        now: u64,
    ) -> Result<usize, Refusal> {
        let fleet = self.fleet(corps, aircraft, now);
        if fleet.left == 0 {
            return Err(Refusal::Lost);
        }
        let there = self.based_at(corps, aircraft, base, from);
        if there.all() == 0 {
            return Err(Refusal::OnTheMove);
        }
        // What an airfield can send today says nothing about another day.
        let airfield = &self.airfields[base];
        let fuelled = if Day::at(from) > Day::at(now) {
            usize::MAX
        } else if airfield.can_send(1) {
            airfield.loads()
        } else {
            return Err(Refusal::NoAirfield);
        };
        let others = || self.plans_of(corps).filter(|it| Some(it.it.id) != but);
        let (can_fly, _) = self.on_that_day(corps, aircraft, from, but, now);
        if can_fly == 0 {
            return Err(Refusal::NoneLeft);
        }
        let set_aside = others().filter(|it| it.it.base == base && it.overlaps(from, until));
        let set_aside: usize = set_aside.map(|it| it.of(aircraft)).sum();
        // Whoever leaves soon needs aircraft that have landed by now.
        let is_soon = from <= now + *crate::dispatches::STAFF_TAKES.end();
        let is_away = |it: &Flight| is_soon || it.lands_at() >= from;
        let there = self.on_the_ground(Some(corps), aircraft, (base, there), is_away);
        match there.all().saturating_sub(set_aside) {
            0 => Err(self.why_all_are_away(Some(corps), aircraft, base)),
            there => Ok(there.min(fuelled)),
        }
    }

    /// What Headquarters expects if this corps sends them now.
    pub fn outlook(&self, corps: &str, plan: AirPlan, land: Land, now: u64) -> AirOutlook {
        let wanted = (plan.mission.aircraft(), plan.aircraft);
        let soon = plan.over_at.unwrap_or(now).max(now);
        let at_once = (soon, soon + HOUR);
        let best = self.base_for(corps, wanted, plan.at, at_once, None, now);
        let base = best.map_or_else(|_| self.closest_base(corps, plan), |it| it.0);
        let flight = self.route_from(base, (plan.mission, plan.at), 0, plan.aircraft);
        let soonest = now + *crate::dispatches::STAFF_TAKES.end() + flight.arrives_at();
        let over_at = plan.over_at.map_or(soonest, |it| it.max(soonest));
        let planned = Planned::new(
            PlannedMission {
                id: 0,
                division: 0,
                was_asked_for: false,
                plan,
                over_at,
                put_off: 0,
                base,
            },
            &flight,
        );
        let when = (planned.from, planned.until);
        let most = (plan.mission.aircraft(), usize::MAX);
        let most = self.base_for(corps, most, plan.at, when, None, now);
        let with = self.free(corps, Aircraft::Fighters, base, when, None, now);
        let weather = land.expects(plan.at.into(), now, over_at);
        let is_dark = land.is_dark(over_at);
        let target = Target::of(land, plan);
        let chance = chance_in(weather, is_dark);
        let flight = Flight {
            aircraft: plan.aircraft,
            ..flight
        };
        let bombs = flight.whole_bombs() as f32 * chance;
        let reach = reach_of(Side::Finns, plan.mission, target);
        AirOutlook {
            arrives_at: over_at,
            lands_at: planned.until,
            target,
            has_houses: Target::houses(land, plan.at).is_some(),
            is_dark,
            clear: chance_in(weather, false),
            chance,
            is_good: is_good_to_fly(weather),
            can_fly: !never_flies_in(weather),
            bombs: bombs.round() as usize,
            craters: (target == Target::Airfield).then(|| bombs * part_on_the_strip(reach)),
            destroys: destroys(target, bombs, reach).filter(|_| bombs > 0.0),
            free: most.map_or(0, |(_, free)| free),
            free_escort: if plan.mission.can_have_an_escort() {
                with.unwrap_or(0)
            } else {
                0
            },
            base,
            race: (plan.mission == AirMission::Interception).then(|| self.race_to(base, plan.at)),
        }
    }

    /// The Staff takes up this plan. Returns when they are there, or why nobody comes. Whoever asks has to have some
    /// Standing for the last ones, and the corps itself doesn't.
    pub(super) fn takes_up(
        &mut self,
        (division, plan, was_asked_for): (usize, AirPlan, bool),
        standing: Option<i32>,
        sector: &Sector,
        now: u64,
    ) -> Result<u64, Refusal> {
        let corps = self.corps[division].clone().ok_or(Refusal::Lost)?;
        let soonest = now + self.random.pick(crate::dispatches::STAFF_TAKES);
        let wanted = (plan.mission.aircraft(), plan.aircraft);
        let soon = plan.over_at.unwrap_or(soonest).max(soonest);
        let (base, _) = self.base_for(&corps, wanted, plan.at, (soon, soon + HOUR), None, now)?;
        let flight = self.route_from(base, (plan.mission, plan.at), 0, plan.aircraft);
        let soonest_there = if plan.mission == AirMission::Interception {
            soonest
        } else {
            soonest + flight.arrives_at()
        };
        let id = self.next_id;
        self.next_id += 1;
        let mut planned = Planned::new(
            PlannedMission {
                id,
                division,
                was_asked_for,
                plan,
                over_at: plan
                    .over_at
                    .map_or(soonest_there, |it| it.max(soonest_there)),
                put_off: 0,
                base,
            },
            &flight,
        );
        let when = (planned.from, planned.until);
        let free = self.free(&corps, plan.mission.aircraft(), base, when, None, now)?;
        let (left, all) =
            self.on_that_day(&corps, plan.mission.aircraft(), planned.from, None, now);
        if standing.is_some_and(|it| !super::is_served(it, left, all)) {
            return Err(Refusal::OthersFirst);
        }
        let with = self
            .free(&corps, Aircraft::Fighters, base, when, None, now)
            .unwrap_or(0);
        planned.it.plan.aircraft = plan.aircraft.min(free);
        planned.it.plan.escort = if plan.mission.can_have_an_escort() {
            plan.escort.min(with)
        } else {
            0
        };
        if planned.it.plan.aircraft == 0 {
            return Err(Refusal::NoneLeft);
        }
        if planned.from <= now + *crate::dispatches::STAFF_TAKES.end() {
            self.sets_out(planned, sector, now)
        } else {
            self.planned.push(planned);
            Ok(planned.it.over_at)
        }
    }

    /// The time has come. They go, wait for another day or stay at home. Returns when they are there.
    fn sets_out(&mut self, planned: Planned, sector: &Sector, now: u64) -> Result<u64, Refusal> {
        let PlannedMission {
            id,
            division,
            plan,
            over_at,
            ..
        } = planned.it;
        let weather = sector.land.weather(plan.at.into(), over_at);
        let goes = match plan.in_bad_weather {
            InBadWeather::Flies => !never_flies_in(weather),
            _ => is_good_to_fly(weather),
        };
        if !goes {
            if plan.in_bad_weather != InBadWeather::Waits {
                return Err(Refusal::Weather);
            }
            let tomorrow = Planned::new(
                PlannedMission {
                    over_at: over_at + DAY,
                    put_off: planned.it.put_off + 1,
                    ..planned.it
                },
                &self.route_from(planned.it.base, (plan.mission, plan.at), 0, plan.aircraft),
            );
            self.planned.push(tomorrow);
            return Ok(tomorrow.it.over_at);
        }
        if plan.mission == AirMission::Interception {
            self.planned.push(planned);
            return Ok(over_at);
        }
        let corps = self.corps[division].as_deref().ok_or(Refusal::Lost)?;
        let when = (planned.from, planned.until);
        let (kind, base) = (plan.mission.aircraft(), planned.it.base);
        let free = self.free(corps, kind, base, when, Some(id), now)?;
        let with = self.free(corps, Aircraft::Fighters, base, when, Some(id), now);
        let route = self.route_from(base, (plan.mission, plan.at), 0, plan.aircraft.min(free));
        let aircraft = route.aircraft;
        // The bombers come first if there isn't fuel for everyone.
        let fuelled = self.airfields[base].loads() - aircraft;
        let escort = plan.escort.min(with.unwrap_or(0)).min(fuelled);
        let target = Target::of(sector.land, plan);
        let flight = Flight {
            // An airfield that is farther away than the one they were to leave makes them late.
            leaves_at: planned.from.max(over_at.saturating_sub(route.arrives_at())),
            division: Some(division),
            aims_at: target,
            reach: reach_of(Side::Finns, plan.mission, target) as u32,
            chance: (100.0 * chance_in(weather, sector.land.is_dark(over_at))) as u32,
            aircraft,
            sent: aircraft,
            escort,
            escort_sent: escort,
            supplies: (plan.mission == AirMission::SupplyDrop).then_some(division),
            height: if plan.mission == AirMission::SupplyDrop {
                sector.height_for_a_drop(Side::Finns)
            } else {
                route.height
            },
            was_asked_for: planned.it.was_asked_for,
            ..route
        };
        self.leaves(flight, base);
        Ok(flight.arrives_at())
    }

    fn leaves(&mut self, flight: Flight, base: usize) {
        let division = flight.division.expect("it is a Finnish one");
        let flight = self.gets_aircraft(flight, division, base);
        for aircraft in Aircraft::ALL {
            self.squadrons[division][aircraft as usize].flown_today += flight.of(aircraft);
        }
        self.departs(flight);
    }

    /// Whoever stands at this airfield, and belongs there gets ready for this flight.
    pub(super) fn gets_aircraft(
        &mut self,
        mut flight: Flight,
        division: usize,
        base: usize,
    ) -> Flight {
        flight.types = Mix::default();
        for aircraft in Aircraft::ALL {
            let corps = self.corps[division].as_deref();
            let there = corps.map_or(Mix::default(), |corps| {
                self.based_at(corps, aircraft, base, flight.leaves_at)
            });
            let ready = self.on_the_ground(corps, aircraft, (base, there), |_| true);
            flight.types += ready.draws(flight.of(aircraft), &mut self.random);
        }
        debug_assert_eq!(
            flight.types.all(),
            flight.all(),
            "no more go than are there"
        );
        flight.types_sent = flight.types;
        flight
    }

    /// The airfield closest to the target where this corps has aircraft for it, even if none of them can go.
    fn closest_base(&self, corps: &str, plan: AirPlan) -> usize {
        let away = |it: &usize| self.airfields[*it].at().distance(plan.at.into());
        let own = (0..self.airfields.len()).filter(|it| self.airfields[*it].side() == Side::Finns);
        let its = self.stations(corps);
        let has_some = |it: &usize| {
            let mut its = its.iter();
            its.any(|its| its.at == *it && its.aircraft == plan.mission.aircraft())
        };
        let closest = own.min_by(|a, b| {
            let first = has_some(b).cmp(&has_some(a));
            first.then(away(a).total_cmp(&away(b)))
        });
        closest.expect("the Finns have airfields")
    }

    /// Whoever is due sets out. A general hears of it if they don't.
    pub(super) fn plans_go_on(&mut self, sectors: &mut [&mut Sector], now: u64) {
        // Those who wait on the ground set out only once somebody comes.
        let is_due = |it: &Planned| it.from < now + MEETS_EVERY && !it.waits_at(now);
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.planned)
            .into_iter()
            .partition(is_due);
        self.planned = waiting;
        for planned in due {
            if planned.until <= now {
                continue;
            }
            if let Err(refusal) = self.sets_out(planned, sectors[planned.it.division], now) {
                self.stays_at_home(planned.it, refusal, sectors, now);
            }
        }
        self.interceptors_take_off(sectors, now);
    }

    /// Fighters that wait on the ground go for Soviets who come close to what they guard, each of them once.
    fn interceptors_take_off(&mut self, sectors: &[&mut Sector], now: u64) {
        let leaves_at = now + TAKES_OFF_IN;
        let ready: Vec<Planned> = self.planned.clone();
        for planned in ready.into_iter().filter(|it| it.waits_at(now)) {
            let PlannedMission {
                id, division, plan, ..
            } = planned.it;
            let guarded = Point::from(plan.at);
            let travels = |to: Place| {
                let way = self.route_from(planned.it.base, (plan.mission, to), 0, plan.aircraft);
                way.arrives_at()
            };
            let can_catch = |it: &&Flight| {
                let to = Point::from(it.target);
                it.side == Side::Soviets
                    && it.all() > 0
                    && it.mission.aircraft() == Aircraft::Bombers
                    && guarded.distance(to) <= GUARDS_WITHIN
                    && leaves_at + travels(it.target) + STAYS_AHEAD <= it.arrives_at()
            };
            // Whoever is hunted by others already is left to them.
            let is_hunted = |target: Place| {
                let mut ours = self.flights.iter().filter(|it| it.side == Side::Finns);
                ours.any(|it| it.mission == AirMission::Interception && it.target == target)
            };
            let coming = self.flights.iter().filter(can_catch);
            let coming = coming.filter(|it| !is_hunted(it.target));
            let Some(enemy) = coming.min_by_key(|it| it.arrives_at()).copied() else {
                continue;
            };
            let land = sectors[division].land;
            let weather = land.weather(enemy.target.into(), enemy.arrives_at());
            let corps = self.corps[division].as_deref();
            let free = corps.and_then(|corps| {
                let when = (leaves_at, planned.until);
                let free = self.free(
                    corps,
                    Aircraft::Fighters,
                    planned.it.base,
                    when,
                    Some(id),
                    now,
                );
                free.ok()
            });
            let Some(free) = free.filter(|_| !never_flies_in(weather)) else {
                continue;
            };
            // They don't wait in the air for bombers who are far away still.
            let leaves_at = enemy.arrives_at() - travels(enemy.target) - STAYS_AHEAD;
            let what = (plan.mission, enemy.target);
            let route = self.route_from(planned.it.base, what, leaves_at, plan.aircraft.min(free));
            self.planned.retain(|it| it.it.id != id);
            let flight = Flight {
                division: Some(division),
                chance: (100.0 * chance_in(weather, land.is_dark(enemy.arrives_at()))) as u32,
                ..route
            };
            self.leaves(flight, planned.it.base);
        }
    }

    /// Whoever ordered this may think again.
    pub(super) fn is_called_off(&mut self, id: u32, is_theirs: impl Fn(usize) -> bool) {
        self.planned
            .retain(|it| it.it.id != id || !is_theirs(it.it.division));
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::super::AirCover;
    use super::super::tests::{
        a_place, air_is_automatic, can_fly, front, leads_the_corps_of, meets_with,
    };
    use super::*;
    use crate::SeededRandom;
    use crate::airfields::Airfield;
    use crate::corps::{CorpsCommand, Desk};

    /// How often an airfield is attacked to see what comes of it on the whole, and how many aircraft stand there.
    const RAIDS: u32 = 40;
    const PARKED: usize = 50;

    /// What the player can order at once.
    fn a_plan() -> impl Strategy<Value = AirPlan> {
        let mission = prop::sample::select(vec![
            AirMission::CloseSupport,
            AirMission::Interdiction,
            AirMission::Patrol,
            AirMission::Reconnaissance,
        ]);
        (mission, a_place(), 1..40_usize, 0..20_usize).prop_map(
            |(mission, at, aircraft, escort)| AirPlan {
                aircraft,
                escort,
                in_bad_weather: InBadWeather::Flies,
                ..AirPlan::usual(mission, at)
            },
        )
    }

    /// The division whose corps the player commands, with everything that the force did with this plan.
    struct Corps {
        sectors: Vec<Sector>,
        force: AirForce,
        desk: Desk,
        now: u64,
    }

    impl Corps {
        /// It is this time, and nobody else of this corps has flown yet.
        fn on_the_isthmus(seed: u64, in_a_war: bool, now: u64) -> Self {
            let (mut sectors, mut force) = (front(seed, in_a_war), AirForce::new(seed));
            let desk = leads_the_corps_of(0, &mut sectors);
            air_is_automatic(&mut sectors, false);
            can_fly(&mut force, &mut sectors, 0, AirMission::Patrol);
            Self {
                sectors,
                force,
                desk,
                now,
            }
        }

        fn name(&self) -> String {
            self.desk.corps().expect("it is led").to_owned()
        }

        fn fleet(&self, aircraft: Aircraft) -> super::super::Fleet {
            self.force.fleet(&self.name(), aircraft, self.now)
        }

        fn orders(&mut self, command: CorpsCommand) {
            self.desk.command(command, self.now);
            self.waits(1);
        }

        fn waits(&mut self, minutes: u64) {
            for _ in 0..minutes {
                meets_with(&mut self.desk, &mut self.force, self.now, &mut self.sectors);
                self.now += MEETS_EVERY;
            }
        }

        /// How they would fly, from the airfield where all aircraft of the corps stand.
        fn way_of(&self, plan: AirPlan) -> Flight {
            let base = self.force.closest_base(&self.name(), plan);
            self.force
                .route_from(base, (plan.mission, plan.at), 0, plan.aircraft)
        }

        fn own_flights(&self) -> Vec<Flight> {
            let corps = self.name();
            let its = self.force.flights.iter().filter(|it| {
                it.division
                    .is_some_and(|it| self.force.corps[it].as_ref() == Some(&corps))
            });
            its.copied().collect()
        }

        fn own_plans(&self) -> Vec<PlannedMission> {
            self.force.plans_of(&self.name()).map(|it| it.it).collect()
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// As many go as were ordered, or all that can if those are fewer, and so do the fighters along with them, but
        /// only with bombers.
        #[test]
        fn as_many_go_as_were_ordered(seed: u64, plan in a_plan(), more in 1..20_usize) {
            let sent = |aircraft| {
                let mut corps = Corps::on_the_isthmus(seed, false, 11 * HOUR);
                let (own, fighters) = (corps.fleet(plan.mission.aircraft()), corps.fleet(Aircraft::Fighters));
                corps.orders(CorpsCommand::SendAircraft(AirPlan { aircraft, ..plan }));
                (corps.own_flights(), own, fighters)
            };
            let (flights, own, fighters) = sent(plan.aircraft);
            let Ok(can_go) = own.ready() else {
                prop_assert!(flights.is_empty());
                return Ok(());
            };
            prop_assert_eq!(flights.len(), 1);
            let flight = flights[0];
            prop_assert_eq!((flight.aircraft, flight.sent), (plan.aircraft.min(can_go), flight.aircraft));
            let with = fighters.ready().unwrap_or(0);
            let escort = if plan.mission.can_have_an_escort() { plan.escort.min(with) } else { 0 };
            prop_assert_eq!((flight.escort, flight.escort_sent), (escort, escort));
            let (larger, ..) = sent(plan.aircraft + more);
            prop_assert!(larger[0].aircraft > flight.aircraft || flight.aircraft == can_go);
        }

        /// Nobody brings Supply for a side that has no aircraft for it. With some, as many go as were ordered or are
        /// there, and for the division that it is for.
        #[test]
        fn supply_comes_from_the_air_only_with_aircraft_for_it(
            seed: u64, at in a_place(), aircraft in 1..12_usize, there in 0..12_usize,
        ) {
            let mut corps = Corps::on_the_isthmus(seed, false, 11 * HOUR);
            corps.force.squadrons[0][Aircraft::Transports as usize].types = Mix::only(crate::AircraftType::Transport, there);
            let plan = AirPlan { aircraft, in_bad_weather: InBadWeather::Flies, ..AirPlan::usual(AirMission::SupplyDrop, at) };
            corps.orders(CorpsCommand::SendAircraft(plan));
            let flights = corps.own_flights();
            prop_assert_eq!(flights.iter().map(|it| it.aircraft).sum::<usize>(), aircraft.min(there));
            prop_assert!(flights.iter().all(|it| it.supplies == it.division));
        }

        /// All can go at once, whatever a day usually has. Over the days nobody flies more often for it.
        #[test]
        fn sending_everyone_borrows_from_the_next_days(seed: u64, at in a_place(), days in 2..12_u64) {
            let mut corps = Corps::on_the_isthmus(seed, false, 0);
            let plan = AirPlan {
                aircraft: 1_000, in_bad_weather: InBadWeather::Flies, ..AirPlan::usual(AirMission::Interdiction, at)
            };
            let (mut flown, mut usual) = (0, 0);
            for day in 0..days {
                for time in [0, 11 * HOUR] {
                    corps.now = day * DAY + time;
                    corps.waits(1);
                }
                let bombers = corps.fleet(Aircraft::Bombers);
                usual += bombers.today;
                corps.orders(CorpsCommand::SendAircraft(plan));
                let sent: usize = corps.own_flights().iter().map(|it| it.aircraft).sum();
                prop_assert_eq!(sent, if bombers.can_fly > 0 { bombers.left } else { 0 });
                flown += sent;
                prop_assert!(flown < usual + bombers.left.max(1));
                corps.force.flights.clear();
            }
        }

        /// Whoever is planned stays on the ground until they have to leave, is over the place at the time that was
        /// ordered, and can't be sent anywhere else at that hour. Called off, they are free again and never leave.
        #[test]
        fn a_planned_mission_is_there_on_time(
            seed: u64, plan in a_plan(), days in 0..3_u64, minute in 0..24 * 60_u64, is_called_off: bool,
        ) {
            let mut corps = Corps::on_the_isthmus(seed, false, 0);
            let over_at = days * DAY + steps_in(60 * minute);
            let travel = corps.way_of(plan).arrives_at();
            let soonest = corps.now + *crate::dispatches::STAFF_TAKES.end() + travel + 2 * MEETS_EVERY;
            prop_assume!(over_at > soonest);
            let plan = AirPlan { over_at: Some(over_at), ..plan };
            corps.orders(CorpsCommand::SendAircraft(plan));
            let planned = corps.own_plans();
            prop_assume!(!planned.is_empty());
            prop_assert_eq!((planned.len(), planned[0].over_at, planned[0].put_off), (1, over_at, 0));
            prop_assert!(corps.own_flights().is_empty());
            let kind = plan.mission.aircraft();
            prop_assert_eq!(corps.fleet(kind).planned >= planned[0].plan.aircraft, true);
            let name = corps.name();
            let base = planned[0].base;
            let free = |corps: &Corps| {
                let when = (over_at, over_at + HOUR);
                corps.force.free(&name, kind, base, when, None, corps.now).unwrap_or(0)
            };
            let but_for_it = corps.force.free(&name, kind, base, (over_at, over_at + HOUR), Some(planned[0].id), corps.now);
            prop_assert!(free(&corps) < but_for_it.unwrap());
            if is_called_off {
                corps.orders(CorpsCommand::CallOffAircraft(planned[0].id));
                prop_assert!(corps.own_plans().is_empty());
                prop_assert_eq!(free(&corps), but_for_it.unwrap());
            }
            corps.now = (over_at - travel) / MEETS_EVERY * MEETS_EVERY - MEETS_EVERY;
            corps.waits(1);
            prop_assert!(corps.own_flights().is_empty(), "it is too early");
            corps.waits(3);
            let flights = corps.own_flights();
            prop_assert_eq!(flights.len(), usize::from(!is_called_off));
            for flight in flights {
                prop_assert_eq!(flight.arrives_at(), over_at);
                prop_assert_eq!((flight.mission, flight.target), (plan.mission, plan.at));
                // Nobody is kept at home by the dark, but it halves the chance.
                let is_dark = corps.sectors[0].land.is_dark(over_at);
                let by_day = chance_in(corps.sectors[0].land.weather(plan.at.into(), over_at), false);
                let expected = by_day * if is_dark { 50.0 } else { 100.0 };
                prop_assert!((flight.chance as f32 - expected).abs() <= 1.0);
            }
        }

        /// In bad weather they wait for the same time on another day, stay at home or go anyway, as they were told,
        /// and nobody flies in a storm.
        #[test]
        fn bad_weather_does_what_was_chosen(
            seed: u64, plan in a_plan(), hour in 24..90 * 24_u64, choice in prop::sample::select(InBadWeather::ALL.to_vec()),
        ) {
            let over_at = hour * HOUR;
            let mut corps = Corps::on_the_isthmus(seed, true, 0);
            let travel = corps.way_of(plan).arrives_at();
            let plan = AirPlan { over_at: Some(over_at), in_bad_weather: choice, ..plan };
            corps.orders(CorpsCommand::SendAircraft(plan));
            prop_assume!(!corps.own_plans().is_empty());
            let land = corps.sectors[0].land;
            corps.now = (over_at - travel) / MEETS_EVERY * MEETS_EVERY;
            corps.waits(1);
            let weather = land.weather(plan.at.into(), over_at);
            let goes = is_good_to_fly(weather) || choice == InBadWeather::Flies && !never_flies_in(weather);
            let refused = corps.force.orders().iter().filter(|it| it.answer.answer == Err(Refusal::Weather)).count();
            let waits = corps.own_plans();
            if goes {
                prop_assert!(waits.is_empty() && refused == 0);
            } else if choice == InBadWeather::Waits {
                prop_assert_eq!(waits.len(), 1);
                prop_assert_eq!((waits[0].over_at, waits[0].put_off), (over_at + DAY, 1));
            } else {
                prop_assert!(waits.is_empty() && refused == 1, "the general hears of it");
            }
            prop_assert!(goes || corps.own_flights().is_empty());
        }

        /// Aircraft that move are somewhere all the time, but fly nowhere until their trucks are at the new airfield,
        /// which takes longer the further it is. Nobody else has to wait for them.
        #[test]
        fn aircraft_take_their_time_to_move(
            seed: u64, which: prop::sample::Index, mission in prop::sample::select(vec![AirMission::Interdiction, AirMission::Patrol]),
            at in a_place(), to in 0..5_usize,
        ) {
            let mut corps = Corps::on_the_isthmus(seed, false, 0);
            let name = corps.name();
            let kind = mission.aircraft();
            let its: Vec<_> = corps.force.stations(&name).into_iter().filter(|it| it.aircraft == kind).collect();
            prop_assume!(!its.is_empty());
            let moved = *which.get(&its);
            let old: usize = its.iter().filter(|it| it.at == moved.at).map(|it| it.many).sum();
            let has_ice = corps.force.airfields[to].has_ice();
            corps.orders(CorpsCommand::MoveAircraft(moved.division, kind, to));
            let goes = to != moved.at;
            // All of them may be lost before they get there.
            let squadron = |corps: &Corps| corps.force.squadrons[moved.division][kind as usize];
            prop_assert_eq!(squadron(&corps).moves.map(|it| it.to), goes.then_some(to));
            let free_at = |corps: &Corps, base| corps.force.based_at(&name, kind, base, corps.now - MEETS_EVERY).all();
            prop_assert_eq!(free_at(&corps, moved.at), if goes { old - moved.many } else { old });
            let plan = AirPlan { aircraft: 100, in_bad_weather: InBadWeather::Flies, ..AirPlan::usual(mission, at) };
            corps.orders(CorpsCommand::SendAircraft(plan));
            let sent: usize = corps.own_flights().iter().map(|it| it.aircraft).sum();
            prop_assert!(sent <= free_at(&corps, moved.at));
            prop_assume!(goes && has_ice);
            // Who stands there already, without those who are moving.
            let others = |corps: &Corps| -> usize {
                let all = corps.force.stations(&name).into_iter();
                let its = all.filter(|it| it.aircraft == kind && it.at == to && it.division != moved.division);
                its.map(|it| it.many).sum()
            };
            let everyone = |corps: &Corps| corps.fleet(kind).left + corps.fleet(kind).lost;
            let (all, began) = (everyone(&corps), corps.now);
            while squadron(&corps).moves.is_some() {
                let it = squadron(&corps);
                prop_assert!(it.base == moved.at || it.base == to);
                prop_assert_eq!(free_at(&corps, to), others(&corps));
                let parked: usize = (0..9).flat_map(|it| corps.force.parked_at(it, corps.now)).filter(|it| it.division == moved.division && it.model.kind() == kind).map(|it| it.many).sum();
                prop_assert!(parked <= it.left());
                prop_assert_eq!(everyone(&corps), all);
                corps.waits(10);
                prop_assert!(corps.now < began + 4 * DAY, "they never get there");
            }
            let arrived = squadron(&corps);
            prop_assert_eq!(free_at(&corps, to), others(&corps) + arrived.left());
            // Only a move that nobody is left for ends before they are there.
            prop_assume!(arrived.left() > 0);
            prop_assert_eq!(arrived.base, to);
            let straight = corps.force.airfields[to].at().distance(corps.force.airfields[moved.at].at());
            // Nobody drives a loaded truck faster than this over a winter road.
            prop_assert!((corps.now - began) as f32 > straight / 10.0 * steps_in(1) as f32);
        }

        /// Everyone takes off from the airfield that they belong to, and a planner who wants more aircraft than one
        /// airfield has gets no more than that.
        #[test]
        fn aircraft_fly_from_where_they_stand(seed: u64, plan in a_plan(), bases in prop::collection::vec(0..9_usize, 3)) {
            let mut corps = Corps::on_the_isthmus(seed, false, 11 * HOUR);
            corps.waits(1);
            let name = corps.name();
            let own: Vec<usize> = (0..9).filter(|it| {
                let it = &corps.force.airfields[*it];
                it.side() == Side::Finns && it.is_open()
            }).collect();
            corps.force.flights.clear();
            for (division, base) in corps.force.allies(0).collect::<Vec<_>>().into_iter().zip(bases) {
                corps.force.squadrons[division].iter_mut().for_each(|it| it.base = own[base % own.len()]);
            }
            let kind = plan.mission.aircraft();
            prop_assume!(corps.fleet(kind).ready().is_ok());
            let plan = AirPlan { aircraft: 1_000, ..plan };
            corps.orders(CorpsCommand::SendAircraft(plan));
            let there = |aircraft, it: usize| corps.force.based_at(&name, aircraft, it, corps.now).all();
            let most = own.iter().map(|it| there(kind, *it)).max().unwrap();
            let flights = corps.own_flights();
            prop_assert_eq!(flights.len(), 1);
            let from = *own.iter().find(|it| corps.force.airfields[**it].place() == flights[0].from).unwrap();
            prop_assert_eq!((flights[0].aircraft, there(kind, from)), (most, most));
            let fighters = flights[0].of(Aircraft::Fighters);
            prop_assert!(fighters <= there(Aircraft::Fighters, from));
        }

        /// Fighters are in time everywhere inside the area that the map shows, and too late right outside of it. The
        /// bombers' airfields make it smaller on their side, and one that is closed doesn't.
        #[test]
        fn fighters_cover_what_they_reach_before_the_bombers(seed: u64, part in 0.1..0.99_f32, which in 0..72_usize, closed in 0..9_usize) {
            let mut corps = Corps::on_the_isthmus(seed, false, 0);
            corps.waits(1);
            let covers = corps.force.covers(&corps.name(), corps.now);
            prop_assume!(!covers.is_empty());
            let wins = |corps: &Corps, base, at: Point| {
                let (ours, theirs) = corps.force.race_to(base, at.into());
                theirs.is_none_or(|theirs| ours <= theirs)
            };
            let before = covers.clone();
            for AirCover { airfield, edge } in covers {
                let middle = corps.force.airfields[airfield].at();
                prop_assume!(!edge.is_empty());
                let at = |part: f32| Point {
                    east: middle.east + part * (edge[which].east - middle.east),
                    north: middle.north + part * (edge[which].north - middle.north),
                };
                let away = middle.distance(edge[which]);
                prop_assert!(away < 2_000.0 || wins(&corps, airfield, at(part.min(1.0 - 1_000.0 / away))));
                prop_assert!(away < 2_000.0 || away > 199_000.0 || !wins(&corps, airfield, at(1.0 + 1_100.0 / away)));
            }
            let field = &mut corps.force.airfields[closed];
            prop_assume!(field.side() == Side::Soviets);
            let middle = field.at();
            field.is_bombed(&[middle], 0, &mut SeededRandom::new(seed));
            for (before, after) in before.iter().zip(corps.force.covers(&corps.name(), corps.now)) {
                let middle = corps.force.airfields[after.airfield].at();
                for (less, more) in before.edge.iter().zip(&after.edge) {
                    prop_assert!(middle.distance(*more) >= middle.distance(*less) - 1.0);
                }
            }
        }

        /// Fighters that wait on the ground take off once, only for bombers that come to somewhere around what they
        /// guard, and only if they aren't far too late. Until then they use no flight of the day.
        #[test]
        fn interceptors_wait_for_bombers(
            seed: u64, at in a_place(), (east, north) in (-60_000..60_000_i32, -60_000..60_000_i32),
            comes in 0..2 * HOUR, is_a_fighter: bool,
        ) {
            let mut corps = Corps::on_the_isthmus(seed, false, 11 * HOUR);
            let plan = AirPlan { in_bad_weather: InBadWeather::Flies, ..AirPlan::usual(AirMission::Interception, at) };
            prop_assume!(corps.fleet(Aircraft::Fighters).can_fly >= plan.aircraft);
            corps.orders(CorpsCommand::SendAircraft(plan));
            prop_assert_eq!(corps.own_plans().len(), 1);
            prop_assert_eq!(corps.fleet(Aircraft::Fighters).flown, 0);
            corps.now += 16 * MEETS_EVERY;
            corps.force.flights.clear();
            let target = Place { east: at.east + east, north: at.north + north };
            let theirs = if is_a_fighter { AirMission::Patrol } else { AirMission::Interdiction };
            let enemy = corps.force.route((Side::Soviets, theirs, target), corps.now + comes, 9).unwrap();
            let enemy = Flight { id: 1_000_000, ..enemy };
            corps.force.flights.push(enemy);
            let sectors: Vec<&mut Sector> = corps.sectors.iter_mut().collect();
            corps.force.interceptors_take_off(&sectors, corps.now);
            let flights = corps.own_flights();
            let way = corps.way_of(AirPlan { at: target, ..plan });
            let there = corps.now + TAKES_OFF_IN + way.arrives_at();
            let is_near = Point::from(target).distance(at.into()) <= GUARDS_WITHIN;
            let should = !is_a_fighter && is_near && there + STAYS_AHEAD <= enemy.arrives_at();
            prop_assert_eq!(flights.len(), usize::from(should));
            prop_assert_eq!(corps.own_plans().len(), usize::from(!should));
            for flight in flights {
                // They are there just ahead of the bombers, neither late nor so early that they have to wait for long.
                prop_assert_eq!((flight.target, flight.arrives_at() + STAYS_AHEAD), (target, enemy.arrives_at()));
                prop_assert!(flight.leaves_at >= corps.now + TAKES_OFF_IN);
                prop_assert_eq!(corps.fleet(Aircraft::Fighters).flown, flight.aircraft);
            }
        }

        /// What Headquarters expects is what happens if the forecast is right: more bombers destroy more of something
        /// that can be destroyed, and no more can go than there are.
        #[test]
        fn more_bombers_are_expected_to_destroy_more(
            seed: u64, which: prop::sample::Index, aircraft in 1..60_usize, more in 1..60_usize, hours in 1..100_u64,
        ) {
            let corps = Corps::on_the_isthmus(seed, true, 0);
            let depots: Vec<Place> = corps.sectors[0].land.points.iter()
                .filter(|it| it.brings_supplies()).map(|it| it.place).collect();
            let at = *which.get(&depots);
            let plan = |aircraft| AirPlan {
                aircraft, over_at: Some(hours * HOUR), ..AirPlan::usual(AirMission::Interdiction, at)
            };
            let land = corps.sectors[0].land;
            let expected = |aircraft| corps.force.outlook(&corps.name(), plan(aircraft), land, 0);
            let (few, many) = (expected(aircraft), expected(aircraft + more));
            prop_assert_eq!(few.target, Target::Depot);
            prop_assert!(many.destroys.unwrap() > few.destroys.unwrap() || few.destroys == Some(1.0));
            prop_assert!(few.free <= corps.fleet(Aircraft::Bombers).left);
            prop_assert!(few.free_escort <= corps.fleet(Aircraft::Fighters).left);
            let halved = few.clear * if few.is_dark { 0.5 } else { 1.0 };
            prop_assert!((few.chance - halved).abs() < 1e-6);
        }

        /// An attack on an airfield does on the whole what Headquarters expects of it, and more bombers destroy more
        /// aircraft, more supplies and more of the runway.
        #[test]
        fn more_bombers_destroy_more_of_an_airfield(
            seed: u64, which in 0..9_usize, aircraft in 5..25_usize, more in 15..40_usize, chance in 50..=100_u32,
        ) {
            let corps = Corps::on_the_isthmus(seed, false, 0);
            let airfield = &corps.force.airfields[which];
            let plan = |aircraft| AirPlan { aircraft, ..AirPlan::usual(AirMission::AirfieldAttack, airfield.place()) };
            let does = |aircraft| {
                let outlook = corps.force.outlook(&corps.name(), plan(aircraft), corps.sectors[0].land, 0);
                let bombs = (aircraft * kind(Side::Finns, AirMission::AirfieldAttack).bombs) as f32;
                let reach = reach_of(Side::Finns, AirMission::AirfieldAttack, Target::Airfield);
                let flight = Flight {
                    aircraft, sent: aircraft, reach: reach as u32, chance, aims_at: Target::Airfield,
                    ..corps.way_of(plan(aircraft))
                };
                let mut random = SeededRandom::new(seed);
                let (mut destroyed, mut burnt, mut craters) = (0, 0.0, 0);
                for id in 0..RAIDS {
                    let bombs: Vec<Point> = Flight { id, ..flight }.craters().collect();
                    let mut it = airfield.clone();
                    it.has_parked(PARKED);
                    let raid = it.is_bombed(&bombs, 0, &mut random);
                    destroyed += raid.aircraft;
                    craters += raid.craters;
                    burnt += 1.0 - it.stores();
                }
                let each = |all: f32| all / RAIDS as f32;
                let done = (each(destroyed as f32) / PARKED as f32, each(burnt), each(craters as f32));
                let scale = chance as f32 / 100.0 / outlook.chance;
                let expected = destroys(Target::Airfield, bombs * chance as f32 / 100.0, reach).unwrap();
                (done, expected, outlook.craters.unwrap() * scale)
            };
            let (few, expected, craters) = does(aircraft);
            prop_assert!((few.0 - expected).abs() < 0.05, "{} of the aircraft, {expected} expected", few.0);
            prop_assert!((few.1 - expected).abs() < 0.07, "{} of the supplies, {expected} expected", few.1);
            prop_assert!((few.2 - craters).abs() < 0.3 * craters + 0.5, "{} craters, {craters} expected", few.2);
            let (many, ..) = does(aircraft + more);
            prop_assert!(many.0 > few.0 && many.1 > few.1 && many.2 > few.2, "{many:?} {few:?}");
        }

        /// Whoever takes off uses up the fuel and bombs of one airfield, and no more go than it has enough for. Bombers
        /// come before their escort.
        #[test]
        fn nobody_flies_without_fuel(seed: u64, plan in a_plan(), left in 0..60_usize) {
            let mut corps = Corps::on_the_isthmus(seed, false, 11 * HOUR);
            corps.waits(1);
            prop_assume!(corps.fleet(plan.mission.aircraft()).ready().is_ok());
            corps.force.flights.clear();
            for it in &mut corps.force.airfields {
                it.sends(it.loads().saturating_sub(left));
            }
            let loads = |corps: &Corps| corps.force.airfields.iter().map(Airfield::loads).sum::<usize>();
            let had = loads(&corps);
            let wants = corps.fleet(plan.mission.aircraft()).ready().unwrap().min(plan.aircraft);
            corps.desk.command(CorpsCommand::SendAircraft(plan), corps.now);
            corps.waits(1);
            let flights = corps.own_flights();
            let gone: usize = corps.force.flights.iter().map(Flight::all).sum();
            prop_assert_eq!(had - loads(&corps), gone);
            prop_assert_eq!(flights.is_empty(), left == 0);
            for flight in flights {
                prop_assert!(flight.all() <= left);
                prop_assert_eq!(flight.aircraft, wants.min(left));
            }
        }

        /// A Corps General who wants to hears once a day that it has become good to fly, and never in the dark or in
        /// bad weather.
        #[test]
        fn good_flying_weather_is_told_once_a_day(seed: u64, day in 0..100_u64, wants: bool, is_automatic: bool) {
            let mut corps = Corps::on_the_isthmus(seed, true, day * DAY);
            air_is_automatic(&mut corps.sectors, is_automatic);
            corps.desk.command(CorpsCommand::HearOfFlyingWeather(wants), 0);
            let land = corps.sectors[0].land;
            let (mut told, mut was_ever_good) = (0, false);
            for _ in 0..24 * 60 {
                let now = corps.now;
                let all: Vec<&mut Sector> = corps.sectors.iter_mut().collect();
                corps.force.says_when_it_is_good(now, &all, &mut corps.desk);
                let is_good = !land.is_dark(now) && is_good_to_fly(land.weather_here(now));
                was_ever_good |= is_good;
                for alert in corps.desk.takes_news() {
                    prop_assert!(alert == crate::Alert::GoodToFly && is_good);
                    told += 1;
                }
                corps.now += MEETS_EVERY;
            }
            prop_assert_eq!(told, usize::from(was_ever_good && wants && !is_automatic));
        }
    }
}
