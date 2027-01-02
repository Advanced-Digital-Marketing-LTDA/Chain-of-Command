//! What aircraft do to one Sector: their bombs, whom they see, and the guns that fire at them. Every Sector
//! knows all flights and counts only what happens to its own men.

use serde::{Deserialize, Serialize};

use crate::air::{
    AirAnswer, AirMission, AirPlan, Asked, BOMBS_REACH, Deeds, Emplacement, Flak, Flight, Target,
    destroyed,
};
use crate::causes::at;
use crate::day::{DAY, HOUR};
use crate::sector::{Falling, LOOKS_EVERY, is_known};
use crate::terrain::Point;
use crate::trace::{EventId, Thing, What, Who};
use crate::unit::PLATOONS;
use crate::unit_battle::UnitBattle;
use crate::{Alert, Place, Refusal, Sector, Side, Sighting};

/// Men are seen from above this much farther away than from the ground.
const FROM_ABOVE: f32 = 1.5;
/// Whoever finds out that bombs have hit something has to be this close, in metres.
const HEARS_BOMBS_WITHIN: f32 = 1_500.0;

/// What a Sector knows of the air war.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Sky {
    /// What its general has asked the corps for and has no answer to.
    pub asked: Vec<Asked>,
    /// What the corps has answered since midnight.
    pub answers: Vec<AirAnswer>,
    has_an_answer: bool,
    /// Everything that flies anywhere on the front.
    pub flights: Vec<Flight>,
    /// Who was shot down here since the Sectors last met: how many aircraft of which flight.
    pub shot_down: Vec<(u32, usize)>,
    /// What the Finnish flights in the air have done here so far, by their numbers.
    deeds: Vec<(u32, Deeds)>,
    /// Enemies whom the crews have seen in the last hour.
    pub seen: Vec<Sighting>,
    pub flak: Vec<Flak>,
    /// Where the Soviets have bombed last, and when.
    pub bombed: Option<(Place, u64)>,
    /// For each side, when an aircraft with its Supply was last shot down here, and when any came last.
    pub supply_shot_down: [Option<u64>; 2],
    pub supply_came: [Option<u64>; 2],
    /// What the lookouts of its coastal fort have to tell its general.
    pub ships: Vec<Alert>,
}

impl Sky {
    pub fn over(flak: Vec<Flak>) -> Self {
        Self {
            asked: Vec::new(),
            answers: Vec::new(),
            has_an_answer: false,
            flights: Vec::new(),
            shot_down: Vec::new(),
            deeds: Vec::new(),
            seen: Vec::new(),
            flak,
            bombed: None,
            supply_shot_down: [None; 2],
            supply_came: [None; 2],
            ships: Vec::new(),
        }
    }

    /// These are in the air now, and whatever others have done was told.
    pub fn knows_of(&mut self, flights: &[Flight]) {
        self.flights.clear();
        self.flights.extend(flights);
        let is_flying = |id: u32| flights.iter().any(|it| it.id == id);
        self.deeds.retain(|(id, _)| is_flying(*id));
    }

    /// The Finnish flight with this number has done this too.
    pub fn has_done(&mut self, flight: u32, deeds: Deeds) {
        match self.deeds.iter_mut().find(|(id, _)| *id == flight) {
            Some((_, before)) => before.add(deeds),
            None => self.deeds.push((flight, deeds)),
        }
    }

    pub fn deeds_of(&self, flight: u32) -> Deeds {
        let its = self.deeds.iter().find(|(id, _)| *id == flight);
        its.map_or_else(Deeds::default, |(_, deeds)| deeds.clone())
    }

    /// Whether a crew has just seen enemies.
    pub fn seen_just_now(&self, now: u64) -> bool {
        self.seen.iter().any(|seen| seen.seen_at == now)
    }

    /// Interrupts whoever has asked for aircraft.
    pub fn takes_the_answer(&mut self) -> Option<Alert> {
        std::mem::take(&mut self.has_an_answer).then_some(Alert::AircraftAnswered)
    }
}

/// Whether someone at this place is seen from an aircraft over another one, if the light and the weather leave this
/// part of how far its crew sees.
fn is_seen_from(land: crate::Land, from: Point, place: Point, sees: f32) -> bool {
    from.distance(place) <= land.ground.ground(place).seen_from() * FROM_ABOVE * sees
}

impl Sector {
    /// Asks the corps for aircraft over a place.
    pub(crate) fn asks_for_aircraft(&mut self, plan: AirPlan) {
        let (mission, place) = (plan.mission, plan.at);
        self.sky.asked.push(Asked {
            plan,
            standing: self.relations().standing,
            asked_at: self.steps,
            says: None,
        });
        let id = self.decides(Who::General, What::AsksForAircraft(mission, place));
        self.trace.is_because(Thing::Aircraft(mission, place), [id]);
    }

    /// The player decides about a request, as the general of the corps.
    pub(crate) fn is_answered_for_aircraft(&mut self, mission: AirMission, plan: Option<AirPlan>) {
        let mut asked = self.sky.asked.iter_mut();
        if let Some(asked) = asked.find(|it| it.plan.mission == mission) {
            asked.says = Some(plan.ok_or(Refusal::CorpsRefuses));
        }
    }

    pub(crate) fn hears_from_the_air_force(&mut self, answer: AirAnswer) {
        self.aircraft_are_decided_on(answer);
        self.sky.answers.push(answer);
        self.sky.has_an_answer = true;
    }

    /// Aircraft come to somewhere around here or don't, because someone wanted them.
    pub(crate) fn aircraft_are_decided_on(&mut self, answer: AirAnswer) {
        let thing = Thing::Aircraft(answer.mission, answer.at);
        let mut because = self.trace.why(thing);
        // It may have been planned many days ago.
        if because.is_empty() {
            because = self.trace.why(Thing::Day);
        }
        let what = match answer.answer {
            Ok(_) => What::AircraftAreSent(answer.mission, answer.at),
            Err(refusal) => What::AircraftAreRefused(answer.mission, refusal),
        };
        let id = self.happens(Who::Above(0), what, because);
        self.trace.is_because(thing, [id]);
    }

    /// What the corps has answered today.
    pub fn air_answers(&self) -> &[AirAnswer] {
        &self.sky.answers
    }

    /// Everything that is in the air now.
    pub fn flights(&self) -> &[Flight] {
        &self.sky.flights
    }

    /// Enemies whom crews have seen in the last hour.
    pub fn seen_from_the_air(&self) -> &[Sighting] {
        &self.sky.seen
    }

    /// Whether the general has asked for this kind today. Each can be asked for once a day, and it doesn't count if
    /// nobody could fly then.
    pub fn has_asked_for_aircraft(&self, mission: AirMission) -> bool {
        let counts = |it: &AirAnswer| {
            let cannot = [Refusal::Weather, Refusal::InTheAir];
            it.answer.err().is_none_or(|why| !cannot.contains(&why))
        };
        let mut answers = self.sky.answers.iter();
        self.waits_for_aircraft(mission) || answers.any(|it| it.mission == mission && counts(it))
    }

    /// Whether the corps still has to answer a request for this kind.
    pub fn waits_for_aircraft(&self, mission: AirMission) -> bool {
        let mut asked = self.sky.asked.iter();
        asked.any(|it| it.plan.mission == mission)
    }

    /// Whether this kind was refused so lately that it makes no sense to try again yet.
    pub(crate) fn has_just_been_refused(&self, mission: AirMission) -> bool {
        let mut answers = self.sky.answers.iter();
        answers.any(|it| {
            it.mission == mission && it.answer.is_err() && self.steps < it.answered_at + HOUR
        })
    }

    /// Where the Finnish anti-aircraft guns stand, how large they are in millimetres, and how many.
    pub fn anti_aircraft_guns(&self) -> impl Iterator<Item = (Place, u32, usize)> {
        self.guns_to_move().map(|(_, at, mm, guns)| (at, mm, guns))
    }

    /// The same, with the number that an Order to move them names.
    pub fn guns_to_move(&self) -> impl Iterator<Item = (usize, Place, u32, usize)> {
        let all = self.sky.flak.iter().enumerate();
        let own = all.filter(|(_, it)| it.side() == Side::Finns);
        own.filter_map(|(number, it)| Some((number, self.emplacement(it)?.into(), it.mm, it.guns)))
    }

    /// Finnish guns leave for somewhere else, from the place where they were.
    pub(crate) fn gives_guns(&mut self, number: usize) -> Option<(Flak, Point)> {
        let its = self.sky.flak.get(number)?;
        if its.side() != Side::Finns {
            return None;
        }
        let at = self.emplacement(its)?;
        Some((self.sky.flak.remove(number), at))
    }

    /// Where these guns can fire from now, if anywhere.
    fn emplacement(&self, flak: &Flak) -> Option<Point> {
        if !flak.is_there(self.steps) {
            return None;
        }
        match flak.at {
            Emplacement::Headquarters => Some(self.land.ground.headquarters.into()),
            Emplacement::Point(place) => {
                let place = Point::from(place);
                (self.holders.holder_at(place) == Side::Finns).then_some(place)
            }
            // Its airfield or ship counts them.
            Emplacement::Airfield(_) | Emplacement::Ship => None,
            Emplacement::BehindTheSoviets(number) => {
                let held = self
                    .holders
                    .each()
                    .filter(|(_, side)| *side == Side::Soviets);
                let mut held: Vec<Point> = held.map(|(point, _)| point.place.into()).collect();
                let to_the_line = |at: &Point| self.land.away_from_the_line(*at);
                held.sort_by(|a, b| to_the_line(a).total_cmp(&to_the_line(b)));
                // With fewer places than that, they stand together at the last one.
                held.get(number.min(held.len().checked_sub(1)?)).copied()
            }
        }
    }

    pub(crate) fn aircraft_go_on(&mut self) {
        if self.steps.is_multiple_of(DAY) {
            self.sky.answers.clear();
            self.sky.flak.iter_mut().for_each(Flak::gets_shells);
        }
        let lately = |seen: &Sighting| self.steps < seen.seen_at + crate::sector::ON_THE_MAP_FOR;
        self.sky.seen.retain(lately);
        for index in 0..self.sky.flights.len() {
            let flight = self.sky.flights[index];
            let Some(at) = flight.is_at(self.steps) else {
                continue;
            };
            if flight.is_bombing(self.steps) {
                self.bombs_fall(flight);
            }
            match flight.side {
                Side::Finns => self.finns_look_down(flight, at),
                Side::Soviets => self.soviets_look_down(flight, at),
            }
            self.guns_fire_at(index, at);
            if flight.mission == AirMission::SupplyDrop {
                self.supplies_go_on(index, at);
            }
        }
    }

    /// Why a flight is here.
    pub(crate) fn why_it_flies(&self, flight: Flight) -> Vec<EventId> {
        let why = match flight.side {
            Side::Finns => self
                .trace
                .why(Thing::Aircraft(flight.mission, flight.target)),
            Side::Soviets if flight.mission == AirMission::SupplyDrop => {
                self.trace.why(Thing::Pocket)
            }
            Side::Soviets => self.trace.why(Thing::Plan),
        };
        // Another general has sent for it.
        if why.is_empty() {
            self.trace.why(Thing::Day)
        } else {
            why
        }
    }

    /// The bombs of this flight, as one event for all of them.
    pub(crate) fn drops_bombs(&mut self, flight: Flight) -> EventId {
        let thing = Thing::Bombs(flight.id);
        if let Some(known) = self.trace.why(thing).first() {
            return *known;
        }
        let because = self.why_it_flies(flight);
        let what = What::AircraftBomb(flight.side, flight.target);
        let id = self.happens(Self::staff_of(flight.side), what, because);
        self.trace.is_because(thing, [id]);
        id
    }

    /// Whether anything of this division is where the bombs fall.
    fn is_bombed_at(&self, middle: Point) -> bool {
        let near = |at: Point| at.distance(middle) <= HEARS_BOMBS_WITHIN;
        let mut platoons = self.units.iter().flat_map(crate::Unit::platoons);
        let mut groups = self.army.groups.iter();
        let mut points = self.land.setting().points.iter();
        platoons.any(|it| it.men > 0 && near(it.at))
            || groups.any(|it| it.is_there() && near(it.at))
            || points.any(|it| near(it.place.into()))
            || self.convoys.stations().any(near)
    }

    /// One piece of the time in which its bombs fall.
    fn bombs_fall(&mut self, flight: Flight) {
        let middle = Point::from(flight.target);
        if !self.is_bombed_at(middle) {
            return;
        }
        let drops = self.drops_bombs(flight);
        let pieces = flight.bombs_fall_for() / UnitBattle::PIECE;
        let reach = flight.reach as f32;
        // Troops spread out around whatever stands there, so closer bombs hit no more of them.
        let bombs = Falling {
            middle,
            reach: reach.min(BOMBS_REACH),
            shells: flight.bombs() * flight.sees() / pieces as f32
                * (reach.min(BOMBS_REACH) / reach.max(BOMBS_REACH)).powi(2),
            is_ours: flight.side == Side::Finns,
        };
        let mut deeds = self.fall_on_everyone(bombs, drops);
        if self.steps - flight.arrives_at() < UnitBattle::PIECE {
            let hits = flight.whole_bombs() as f32 * flight.sees();
            let (goods, houses) = destroyed(hits, reach);
            deeds.burns = self.sets_fire_to(middle, reach, houses, drops);
            deeds.add(self.depots_are_bombed(middle, reach, goods, drops));
            if let Target::Houses(reach) = flight.aims_at {
                deeds.destroyed = self.burnt_within(middle, reach as f32);
            }
            self.trace
                .is_because(Thing::Bombed(flight.side.other()), [drops]);
            if flight.side == Side::Soviets {
                self.sky.bombed = Some((flight.target, self.steps));
            }
        }
        if flight.side == Side::Finns {
            self.sky.has_done(flight.id, deeds);
        }
    }

    /// Headquarters hears of every enemy that a crew sees, and of every platoon.
    fn finns_look_down(&mut self, flight: Flight, from: Point) {
        let land = self.land;
        let mut deeds = Deeds::default();
        for seen in self.bodies(|group| is_seen_from(land, from, group.at, flight.sees())) {
            let mut known = self.sky.seen.iter();
            if let Some(known) = known.find(|before| is_known(seen, **before)) {
                deeds.sees(*known);
                continue;
            }
            let seen = self.estimate(seen, 1.0);
            self.sky.seen.push(seen);
            deeds.sees(seen);
            let because = self.why_it_flies(flight);
            let what = What::AircraftSpot(Side::Finns, seen.at);
            let id = self.happens(Who::General, what, because);
            self.trace.is_because(at(seen.at), [id]);
        }
        self.sky.has_done(flight.id, deeds);
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                let platoon = &self.units[unit].platoons[index];
                if platoon.men > 0 && is_seen_from(land, from, platoon.at, flight.sees()) {
                    self.units[unit].is_seen(index, self.steps);
                }
            }
        }
    }

    /// The crews tell the Soviet commander what they saw on the way.
    fn soviets_look_down(&mut self, flight: Flight, from: Point) {
        if !self.steps.is_multiple_of(LOOKS_EVERY) && self.steps != first_piece(flight) {
            return;
        }
        let land = self.land;
        let platoons = self.units.iter().flat_map(crate::Unit::platoons);
        let standing = platoons.filter(|it| it.men > 0).map(|it| (it.at, it.men));
        let finns = standing.chain(self.beyond.finns.iter().copied());
        let seen: Vec<_> = finns
            .filter(|(place, _)| is_seen_from(land, from, *place, flight.sees()))
            .collect();
        let can_see = |place| is_seen_from(land, from, place, flight.sees());
        self.army
            .is_told_by_aircraft(self.steps, &seen, can_see, &mut self.random);
    }

    /// The anti-aircraft guns of the other side fire at a flight within their reach.
    fn guns_fire_at(&mut self, index: usize, at: Point) {
        for number in 0..self.sky.flak.len() {
            let flight = self.sky.flights[index];
            let guns = self.sky.flak[number];
            if flight.aircraft == 0 || guns.side() == flight.side {
                continue;
            }
            let Some(stands) = self.emplacement(&guns) else {
                continue;
            };
            let shots = self.sky.flak[number].fires(stands.distance(at), flight.height());
            if shots == 0 || !self.random.chance(guns.hits(shots) * flight.sees()) {
                continue;
            }
            self.shoots_one_down(index);
        }
    }

    /// One aircraft of this flight falls to the enemy on the ground.
    pub(crate) fn shoots_one_down(&mut self, index: usize) {
        let flight = self.sky.flights[index];
        self.sky.flights[index].aircraft -= 1;
        self.sky.shot_down.push((flight.id, 1));
        if flight.mission == AirMission::SupplyDrop {
            self.sky.supply_shot_down[flight.side as usize] = Some(self.steps);
        }
        let because = self.why_it_flies(flight);
        let what = What::ShootsDownAircraft(flight.side);
        self.happens(Self::staff_of(flight.side.other()), what, because);
    }
}

/// The piece in which a flight gets to its target.
pub(crate) fn first_piece(flight: Flight) -> u64 {
    flight.arrives_at().next_multiple_of(UnitBattle::PIECE)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::NOON;
    use crate::{General, Land, SectorCommand, Unit};

    /// A flight that is over this place now.
    fn over(at: Point, side: Side, mission: AirMission, now: u64) -> Flight {
        let flight = Flight::on_its_way(side, mission, at.into());
        Flight {
            leaves_at: now - flight.arrives_at(),
            ..flight
        }
    }

    /// Everyone is far away but one Finnish platoon and one Soviet group here.
    fn alone(land: Land, (finns, soviets): (Point, Point), seed: u64) -> Sector {
        let mut sector = Sector::at(land, seed);
        let far = |at: Point| Point {
            north: if at.north > 45_000.0 {
                1_000.0
            } else {
                80_000.0
            },
            ..at
        };
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.at = far(finns);
        }
        sector.units[0].platoons[0].at = finns;
        sector.army.groups = vec![crate::Group::arriving(land, 300, 0, soviets)];
        sector.steps = NOON;
        sector
    }

    fn a_spot() -> impl Strategy<Value = (Land, Point)> {
        let lands = Land::on_the_first_day();
        (0..lands.len(), any::<prop::sample::Index>()).prop_map(move |(land, part)| {
            let land = lands[land];
            (land, (*part.get(&land.front.parts)).into())
        })
    }

    fn off(at: Point, (east, north): (f32, f32)) -> Point {
        Point {
            east: at.east + east,
            north: at.north + north,
        }
    }

    fn offset(metres: f32) -> impl Strategy<Value = (f32, f32)> {
        (-metres..metres, -metres..metres)
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        /// Bombs hit everyone within their reach and nobody else, whoever drops them. Only Finnish ones count
        /// as the general's own fire.
        #[test]
        fn bombs_hit_whoever_is_below(
            (land, at) in a_spot(), finns in offset(500.0), soviets in offset(500.0),
            is_ours: bool, seed: u64,
        ) {
            let (finns, soviets) = (off(at, finns), off(at, soviets));
            let mut sector = alone(land, (finns, soviets), seed);
            sector.steps = NOON;
            let side = if is_ours { Side::Finns } else { Side::Soviets };
            let mut flight = over(at, side, AirMission::CloseSupport, NOON);
            let men = |sector: &Sector| {
                let platoons = sector.units.iter().flat_map(Unit::platoons);
                platoons.map(|it| (it.men, it.morale.left())).collect::<Vec<_>>()
            };
            let before = (men(&sector), sector.army.groups[0].men);
            // Enough to hit whoever can be hit.
            flight.aircraft = 300;
            for _ in 0..3 {
                sector.bombs_fall(flight);
                sector.steps += UnitBattle::PIECE;
            }
            let after = (men(&sector), sector.army.groups[0].men);
            let is_hit = |it: Point| it.distance(Point::from(Place::from(at))) <= BOMBS_REACH;
            prop_assert_eq!(after.0[0] != before.0[0], is_hit(finns));
            prop_assert_eq!(&after.0[1..], &before.0[1..]);
            prop_assert_eq!(after.1 != before.1, is_hit(soviets));
            let fallen = before.0[0].0 - after.0[0].0;
            prop_assert_eq!(sector.hit_by_our_guns(), if is_ours { fallen } else { 0 });
            prop_assert_eq!(sector.sky.bombed.is_some(), !is_ours);
            // Only Finnish crews tell, and they tell what happened.
            let deeds = sector.sky.deeds_of(flight.id);
            let told = (deeds.finns.men, deeds.soviets.men);
            prop_assert_eq!(told, if is_ours { (fallen, before.1 - after.1) } else { (0, 0) });
        }

        /// Headquarters knows of whoever a Finnish crew flies over, friend or enemy. The farther away
        /// someone is, the less is seen of him, and Soviet crews tell the Finns nothing.
        #[test]
        fn crews_see_whoever_is_below(
            (land, at) in a_spot(), finns in offset(1_500.0), soviets in offset(1_500.0),
            is_ours: bool, mission in prop_oneof![Just(AirMission::CloseSupport), Just(AirMission::Reconnaissance)],
            seed: u64,
        ) {
            let (finns, soviets) = (off(at, finns), off(at, soviets));
            let mut sector = alone(land, (finns, soviets), seed);
            sector.sky.flak.clear();
            let side = if is_ours { Side::Finns } else { Side::Soviets };
            let flight = over(at, side, mission, NOON);
            sector.sky.flights = vec![Flight { aircraft: 0, ..flight }, flight];
            let from = flight.is_at(NOON).unwrap();
            let sees = |it: Point| is_ours && is_seen_from(land, from, it, flight.sees());
            let known = sector.known_enemies().len();
            let known_by_aircraft = |sector: &Sector| sector.seen_from_the_air().len();
            sector.aircraft_go_on();
            prop_assert_eq!(known_by_aircraft(&sector), usize::from(sees(soviets)));
            prop_assert_eq!(sector.known_enemies().len() > known, sees(soviets));
            prop_assert_eq!(sector.sky.seen_just_now(NOON), sees(soviets));
            // Whoever flies over them later tells of them too, though they are no news any more.
            let later = Flight { id: flight.id + 1, ..flight };
            sector.sky.flights.push(later);
            sector.aircraft_go_on();
            for its in [flight, later] {
                prop_assert_eq!(sector.sky.deeds_of(its.id).seen.len(), usize::from(sees(soviets)));
            }
            sector.sky.flights.pop();
            let believed = sector.units[0].believed_at(NOON).platoons[0];
            prop_assert_eq!(believed == Some(finns.into()), sees(finns));
            for it in [finns, soviets] {
                let closer = Point {
                    east: f32::midpoint(from.east, it.east),
                    north: f32::midpoint(from.north, it.north),
                };
                let same_ground = land.ground.ground(closer) == land.ground.ground(it);
                prop_assert!(!same_ground || !sees(it) || sees(closer));
            }
            // The same enemies are not news again.
            sector.steps += UnitBattle::PIECE;
            sector.aircraft_go_on();
            prop_assert!(known_by_aircraft(&sector) <= 1);
        }

        /// Only guns that their side still has fire, at aircraft of the other side alone. Whoever they shoot
        /// down is missing from the flight at once, and is told to the air force.
        #[test]
        fn guns_fire_only_at_the_other_side(
            number in 0..Land::on_the_first_day().len(), side in prop_oneof![Just(Side::Finns), Just(Side::Soviets)],
            is_held: bool, seed: u64, day in 0..104_u64,
        ) {
            let land = Land::on_the_first_day()[number];
            let mut sector = Sector::at(land, seed);
            sector.steps = day * DAY + NOON;
            if !is_held {
                sector.holders.are_known_from(|_| side);
            }
            let other = if side == Side::Finns { Side::Soviets } else { Side::Finns };
            for guns in 0..sector.sky.flak.len() {
                let flak = sector.sky.flak[guns];
                let Some(at) = sector.emplacement(&flak) else {
                    let mut held = sector.holders.each();
                    let has_a_place = held.any(|(_, holder)| holder == flak.side());
                    prop_assert!(!flak.is_there(sector.steps) || !is_held && flak.side() == other || !has_a_place);
                    continue;
                };
                let is_lost = !is_held && flak.side() == other && flak.at != Emplacement::Headquarters;
                prop_assert!(!is_lost, "{flak:?} were lost");
                let flight = over(at, side, AirMission::CloseSupport, sector.steps);
                sector.sky.flights = vec![flight];
                let mut shells = sector.sky.flak[guns].shells;
                for _ in 0..100 {
                    sector.sky.flak.iter_mut().for_each(Flak::gets_shells);
                    sector.guns_fire_at(0, at);
                    shells = shells.min(sector.sky.flak[guns].shells);
                }
                prop_assert_eq!(shells < flak.shells, flak.side() == other);
                let lost: usize = sector.sky.shot_down.iter().map(|(_, it)| it).sum();
                prop_assert_eq!(flight.aircraft, sector.sky.flights[0].aircraft + lost);
                sector.sky.shot_down.clear();
            }
        }

        /// Requests reach the corps wherever aircraft fly, and nobody hears of them where it doesn't.
        #[test]
        fn requests_are_heard_only_where_aircraft_fly(
            on_the_isthmus: bool, seed: u64, mission in prop_oneof![
                Just(AirMission::CloseSupport), Just(AirMission::Patrol), Just(AirMission::Reconnaissance)
            ],
        ) {
            let land = if on_the_isthmus { Land::on_the_first_day()[seed as usize % Land::on_the_first_day().len()] } else { Land::summa() };
            let mut sector = Sector::at(land, seed);
            let place = land.ground.headquarters;
            sector.command(SectorCommand::AskForAircraft(AirPlan::usual(mission, place)));
            prop_assert_eq!(sector.sky.asked.len(), usize::from(on_the_isthmus));
            prop_assert!(on_the_isthmus || sector.sky.flak.is_empty());
        }

        /// A division gets one answer for each kind a day. It can ask again if nobody could fly, or on the next
        /// day.
        #[test]
        fn each_kind_can_be_asked_for_once_a_day(
            number in 0..Land::on_the_first_day().len(), seed: u64, asked in 0..3_usize, other in 0..3_usize, granted: bool,
            why in prop::sample::select(vec![
                Refusal::Weather, Refusal::Lost, Refusal::NoneLeft, Refusal::InTheAir,
                Refusal::OthersFirst, Refusal::CorpsRefuses,
            ]),
        ) {
            let mut sector = Sector::at(Land::on_the_first_day()[number], seed);
            sector.steps = NOON;
            let place = sector.land.ground.headquarters;
            let (asked, other) = (AirMission::FOR_DIVISIONS[asked], AirMission::FOR_DIVISIONS[other]);
            for _ in 0..2 {
                sector.command(SectorCommand::AskForAircraft(AirPlan::usual(asked, place)));
                prop_assert_eq!(sector.sky.asked.len(), 1, "once is enough");
                prop_assert!(sector.waits_for_aircraft(asked) && sector.has_asked_for_aircraft(asked));
                prop_assert_eq!(sector.has_asked_for_aircraft(other), other == asked);
            }
            sector.sky.asked.clear();
            sector.hears_from_the_air_force(AirAnswer {
                mission: asked, at: place, answered_at: NOON, answer: if granted { Ok(NOON + 1) } else { Err(why) },
            });
            let nobody_could = [Refusal::Weather, Refusal::InTheAir].contains(&why);
            let counts = granted || !nobody_could;
            sector.command(SectorCommand::AskForAircraft(AirPlan::usual(asked, place)));
            prop_assert_eq!(sector.sky.asked.len(), usize::from(!counts));
            sector.sky.asked.clear();
            sector.steps = DAY;
            sector.aircraft_go_on();
            prop_assert!(!sector.has_asked_for_aircraft(asked), "a new day");
        }

        /// The AI asks for fighters once Soviets have bombed its division by day, and not before. It asks
        /// for nothing twice, and for nothing more once it was refused.
        #[test]
        fn the_ai_asks_for_what_it_needs(
            number in 0..Land::on_the_first_day().len(), seed: u64, is_bombed: bool, is_refused: bool, hour in 0..24_u64,
        ) {
            let land = Land::on_the_first_day()[number];
            let mut sector = Sector::at(land, seed);
            let mut general = General::new(&mut sector);
            sector.steps = hour * crate::day::HOUR;
            let now = sector.steps;
            let place = land.ground.headquarters;
            sector.sky.bombed = is_bombed.then_some((place, now));
            for mission in [AirMission::Patrol, AirMission::Reconnaissance] {
                if is_refused {
                    sector.hears_from_the_air_force(AirAnswer {
                        mission, at: place, answered_at: now, answer: Err(crate::Refusal::NoneLeft),
                    });
                }
            }
            for _ in 0..3 {
                general.acts_on(&[], &mut sector);
            }
            let asked = |mission| sector.sky.asked.iter().filter(|it| it.plan.mission == mission).count();
            let can = !land.is_dark(now) && !is_refused;
            prop_assert_eq!(asked(AirMission::Patrol), usize::from(can && is_bombed));
            prop_assert_eq!(asked(AirMission::Reconnaissance), usize::from(can));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// The Staff of a general who does everything themselves asks for aircraft only if the player has left
        /// that to it, and gives nobody any Orders.
        #[test]
        fn the_staff_asks_only_for_aircraft_and_only_if_it_may(
            number in 0..Land::on_the_first_day().len(), seed: u64, is_bombed: bool, is_automatic: bool, hour in 0..24_u64,
        ) {
            let land = Land::on_the_first_day()[number];
            let mut sector = Sector::at(land, seed);
            let general = General::new(&mut sector);
            sector.automation.leaves_the_air_to_the_staffs(is_automatic);
            sector.steps = hour * crate::day::HOUR;
            let now = sector.steps;
            sector.sky.bombed = is_bombed.then_some((land.ground.headquarters, now));
            let orders = |sector: &Sector| {
                let units = sector.units.iter();
                units.map(|it| it.dispatches().orders().len()).collect::<Vec<_>>()
            };
            let before = orders(&sector);
            general.asks_for_aircraft_alone(&[Alert::ReportArrived], &mut sector);
            let can = is_automatic && !land.is_dark(now);
            for (mission, is_needed) in [(AirMission::Patrol, is_bombed), (AirMission::Reconnaissance, true)] {
                prop_assert_eq!(sector.waits_for_aircraft(mission), can && is_needed);
            }
            prop_assert_eq!(orders(&sector), before);
        }

        /// A flight that bombs a depot destroys goods there, whoever they belong to, and none out of reach.
        #[test]
        fn bombers_destroy_what_lies_in_a_depot(
            number in 0..Land::on_the_first_day().len(), seed: u64, side in prop_oneof![Just(Side::Finns), Just(Side::Soviets)],
            which in any::<prop::sample::Index>(), aside in 0..2_000_i32,
        ) {
            let mut sector = Sector::at(Land::on_the_first_day()[number], seed);
            sector.steps = NOON;
            let before = sector.convoys.depots_hold();
            let depot = Place::from(which.get(&before).0);
            let target = Place { north: depot.north + aside, ..depot };
            sector.bombs_fall(over(target.into(), side, AirMission::CloseSupport, NOON));
            for ((at, had), (_, has)) in before.into_iter().zip(sector.convoys.depots_hold()) {
                let is_hit = at.is_within(BOMBS_REACH, target.into()) && had > 0.0;
                prop_assert_eq!(has < had, is_hit);
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// The AI asks for bombs on many enemies whom a crew has just seen, and never close to its own men. What
        /// it asks for fewer of them, it also asks for more.
        #[test]
        fn the_ai_bombs_crowds_away_from_its_own_men(
            number in 0..Land::on_the_first_day().len(), seed: u64, part in any::<prop::sample::Index>(),
            away in offset(3_000.0), men in 0..400_usize, more in 0..400_usize, just_now: bool,
            only_the_air: bool,
        ) {
            let land = Land::on_the_first_day()[number];
            let asks = |at: Place, men| {
                let mut sector = Sector::at(land, seed);
                let mut general = General::new(&mut sector);
                sector.steps = NOON;
                let seen_at = if just_now { NOON } else { NOON - 1 };
                sector.sky.seen = vec![Sighting { at, men, tanks: 0, seen_at }];
                if only_the_air {
                    sector.automation.leaves_the_air_to_the_staffs(true);
                    general.asks_for_aircraft_alone(&[Alert::ReportArrived], &mut sector);
                } else {
                    general.acts_on(&[Alert::ReportArrived], &mut sector);
                }
                sector.sky.asked.iter().any(|it| it.plan.mission == AirMission::CloseSupport && it.plan.at == at)
            };
            let sector = Sector::at(land, seed);
            let units = sector.units.iter();
            let finns: Vec<Point> = units
                .flat_map(|unit| unit.believed_at(NOON).platoons)
                .flatten()
                .map(Point::from)
                .collect();
            let at = Place::from(off(*part.get(&finns), away));
            let closest = |at: Place| {
                let each = finns.iter().map(|it| it.distance(at.into()));
                each.fold(f32::INFINITY, f32::min)
            };
            let asked = asks(at, men);
            prop_assert!(!asked || just_now && closest(at) > BOMBS_REACH);
            prop_assert!(!asked || asks(at, men + more));
            prop_assert!(!asks(at, 0));
            let lonely = Place { east: 60_000, north: -20_000 };
            prop_assert_eq!(asks(lonely, 1_000), just_now);
        }
    }
}
