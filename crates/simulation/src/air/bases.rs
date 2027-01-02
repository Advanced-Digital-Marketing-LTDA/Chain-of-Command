//! The airfields that the aircraft of each corps fly from, and how they move to another one.

use serde::{Deserialize, Serialize};

use super::plans::{STAYS_AHEAD, TAKES_OFF_IN};
use super::raids::never_flies_in;
use super::{AirForce, AirMission, Aircraft, AircraftType, Flight, Mix, Refusal};
use crate::airfields::Airfield;
use crate::day::HOUR;
use crate::sector::Sector;
use crate::supreme::Sent;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::whole_front::MEETS_EVERY;
use crate::{Place, Side};

/// How long the ground crew takes to load its trucks, and to unload them and get everyone ready again.
const PACKS: u64 = 2 * HOUR;
const UNPACKS: u64 = 2 * HOUR;
/// How fast the trucks go on winter roads, in metres a second, and how much longer a road is than the straight way.
const TRUCKS_GO: f32 = 30.0 / 3.6;
const ROADS_ARE_LONGER: f32 = 1.3;
/// The Staffs move aircraft to another airfield if it is so much closer to their corps, in metres.
const WORTH_A_MOVE: f32 = 30_000.0;
/// How far the area that fighters cover is looked for, in metres, in steps of so many, and in how many directions.
const LOOKS_WITHIN: f32 = 200_000.0;
const LOOKS_EACH: f32 = 1_000.0;
const DIRECTIONS: usize = 72;

/// Aircraft on their way to another airfield. They fly over once the trucks have been loaded, and can fly again once
/// those are there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Move {
    pub(super) to: usize,
    flies_at: u64,
    ready_at: u64,
    has_flown: bool,
}

/// Aircraft of a corps that stand at another airfield, because theirs was closed when they landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Guests {
    /// The division that answers for them, as for a flight.
    pub(super) division: usize,
    pub(super) model: AircraftType,
    pub(super) many: usize,
    /// The airfield that they belong to, and the one where they stand.
    pub(super) from: Place,
    pub(super) at: Place,
}

/// The aircraft of one type that stand at an airfield and came with the same division.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Parked {
    pub(super) division: usize,
    pub(super) model: AircraftType,
    pub(super) many: usize,
    /// Which guests they are, if they don't belong there.
    guests: Option<usize>,
}

/// Where the aircraft of one kind stand that came with a division.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station {
    pub division: usize,
    pub aircraft: Aircraft,
    pub many: usize,
    pub types: Mix,
    /// The number of the airfield.
    pub at: usize,
    /// The airfield that they move to, and when they can fly from there.
    pub moves: Option<(usize, u64)>,
}

/// Aircraft that the Supreme Commander has sent to another corps. They can fly again once they are there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnTheWay {
    pub to: String,
    pub aircraft: Aircraft,
    types: Mix,
    pub arrives_at: u64,
    /// The division that answers for them once they are there, if it is still under that corps.
    with: usize,
}

impl OnTheWay {
    pub fn many(&self) -> usize {
        self.types.all()
    }
}

/// The ground around an airfield that its fighters cover.
#[derive(Clone, Debug, PartialEq)]
pub struct AirCover {
    pub airfield: usize,
    /// All around it. Nothing if the Soviets are so close that the fighters are never in time.
    pub edge: Vec<Point>,
}

/// How long it takes until aircraft that move can fly from the other airfield.
fn takes(from: &Airfield, to: &Airfield) -> u64 {
    let road = ROADS_ARE_LONGER * from.at().distance(to.at());
    PACKS + steps_in((road / TRUCKS_GO) as u64) + UNPACKS
}

impl AirForce {
    /// Where the aircraft of the corps with this name stand.
    pub fn stations(&self, corps: &str) -> Vec<Station> {
        let all = self.squadrons.iter().enumerate();
        let its = all.filter(|(it, _)| self.corps[*it].as_deref() == Some(corps));
        let each = its.flat_map(|(division, all)| {
            Aircraft::ALL.map(|aircraft| {
                let it = &all[aircraft as usize];
                Station {
                    division,
                    aircraft,
                    many: it.left(),
                    types: it.types,
                    at: it.base,
                    moves: it.moves.map(|it| (it.to, it.ready_at)),
                }
            })
        });
        each.filter(|it| it.many > 0).collect()
    }

    /// How many aircraft of this corps belong to this airfield at that time, and don't move then.
    pub(super) fn based_at(
        &self,
        corps: &str,
        aircraft: Aircraft,
        airfield: usize,
        then: u64,
    ) -> Mix {
        let its = self.corps.iter().zip(&self.squadrons);
        let its = its.filter(|(of, _)| of.as_deref() == Some(corps));
        let its = its.map(|(_, all)| &all[aircraft as usize]);
        let there = its.filter(|it| match it.moves {
            Some(moves) => moves.to == airfield && moves.ready_at <= then,
            None => it.base == airfield,
        });
        there.map(|it| it.types).sum()
    }

    /// How many aircraft of this division's corps belong to this airfield, wherever they are now.
    pub(super) fn belong_to(&self, division: usize, aircraft: Aircraft, airfield: usize) -> Mix {
        let its = self.corps.iter().zip(&self.squadrons);
        let its = its.filter(|(of, _)| **of == self.corps[division]);
        let its = its.map(|(_, all)| &all[aircraft as usize]);
        its.filter(|it| it.base == airfield)
            .map(|it| it.types)
            .sum()
    }

    /// The aircraft of this corps that don't stand where they belong, and where that is: those of the flights that
    /// count, and those that stand at another airfield.
    fn are_away<'a>(
        &'a self,
        corps: Option<&'a str>,
        aircraft: Aircraft,
        counts: impl Fn(&Flight) -> bool + 'a,
    ) -> impl Iterator<Item = (Place, Mix)> + 'a {
        let of_the_corps = move |it: usize| self.corps[it].as_deref() == corps;
        let flights = self.flights.iter().filter(move |it| counts(it));
        let flights = flights.filter(move |it| it.division.is_some_and(of_the_corps));
        let flights = flights.map(move |it| (it.from, it.types.of_kind(aircraft)));
        flights.chain(self.guests_of(corps, aircraft))
    }

    /// The aircraft of this corps that stand at another airfield than theirs, and where they belong.
    fn guests_of<'a>(
        &'a self,
        corps: Option<&'a str>,
        aircraft: Aircraft,
    ) -> impl Iterator<Item = (Place, Mix)> + 'a {
        let all = self.guests.iter().filter(move |it| {
            it.model.kind() == aircraft && self.corps[it.division].as_deref() == corps
        });
        all.map(|it| (it.from, Mix::only(it.model, it.many)))
    }

    /// How many aircraft of this kind the corps of this division has in the air or at another airfield than theirs.
    pub(super) fn away(&self, division: usize, aircraft: Aircraft) -> Mix {
        let corps = self.corps[division].as_deref();
        let all = self.are_away(corps, aircraft, |_| true);
        all.map(|it| it.1).sum()
    }

    /// How many aircraft of this corps stand at another airfield, because this one was closed when they landed.
    fn guests_from(&self, corps: Option<&str>, aircraft: Aircraft, airfield: usize) -> Mix {
        let from = self.airfields[airfield].place();
        let its = self.guests_of(corps, aircraft).filter(|it| it.0 == from);
        its.map(|it| it.1).sum()
    }

    /// Why none of this corps can leave from this airfield, though it has some who belong there.
    pub(super) fn why_all_are_away(
        &self,
        corps: Option<&str>,
        aircraft: Aircraft,
        airfield: usize,
    ) -> Refusal {
        if self.guests_from(corps, aircraft, airfield).all() > 0 {
            Refusal::Elsewhere
        } else {
            Refusal::InTheAir
        }
    }

    /// Those who have landed at another airfield than theirs stand there from now on.
    pub(super) fn stays_where_it_landed(&mut self, flight: &Flight) {
        let Some(division) = flight.division.filter(|_| flight.home != flight.from) else {
            return;
        };
        let all = flight.types.each().map(|(model, many)| Guests {
            division,
            model,
            many,
            from: flight.from,
            at: flight.home,
        });
        self.guests.extend(all);
    }

    /// Those who stand at another airfield fly to theirs once it is open, if the one where they stand and the weather
    /// let them.
    pub(super) fn guests_fly_back(&mut self, now: u64, sectors: &[&mut Sector]) {
        for index in 0..self.guests.len() {
            let Guests {
                division,
                model,
                from,
                ..
            } = self.guests[index];
            let aircraft = model.kind();
            // The others of their corps may all have gone to another airfield or another corps.
            let belongs_to = |base: usize| self.belong_to(division, aircraft, base).of(model) > 0;
            if !belongs_to(self.airfield_at(from)) {
                let base = self.squadrons[division][aircraft as usize].base;
                self.guests[index].from = self.airfields[base].place();
            }
        }
        let guests = std::mem::take(&mut self.guests);
        let stay = guests.into_iter().filter(|it| {
            let (from, at) = (self.airfield_at(it.from), self.airfield_at(it.at));
            let (from, at) = (&self.airfields[from], &self.airfields[at]);
            let land = sectors[it.division].land;
            let is_bad = |it: &Airfield| never_flies_in(land.weather(it.at(), now));
            let can_go = from.is_open() && at.can_be_left() && !is_bad(from) && !is_bad(at);
            it.from != it.at && !can_go
        });
        self.guests = stay.collect();
    }

    /// The number of the airfield at this place.
    pub(super) fn airfield_at(&self, place: Place) -> usize {
        let is_it = |it: &Airfield| it.place() == place;
        let number = self.airfields.iter().position(is_it);
        number.expect("aircraft only stand at airfields")
    }

    /// Everyone who still belongs to this airfield, but has nobody left there, belongs to the other one.
    pub(super) fn guests_go_along(
        &mut self,
        division: usize,
        aircraft: Aircraft,
        (old, new): (usize, usize),
    ) {
        let corps = self.corps[division].clone();
        let away = self.flying_from(corps.as_deref(), aircraft, old);
        let mut go = away.without(self.belong_to(division, aircraft, old));
        let (old, new) = (self.airfields[old].place(), self.airfields[new].place());
        for index in 0..self.guests.len() {
            let it = self.guests[index];
            if it.model.kind() != aircraft || it.from != old || self.corps[it.division] != corps {
                continue;
            }
            let many = it.many.min(go.of(it.model));
            go -= Mix::only(it.model, many);
            self.guests[index].many -= many;
            let goes = Guests {
                many,
                from: new,
                ..it
            };
            self.guests.push(goes);
        }
        self.guests.retain(|it| it.many > 0);
    }

    /// How many aircraft of this corps that belong to this airfield are in the air, have an Order to fly, or stand at
    /// another airfield.
    pub(super) fn flying_from(
        &self,
        corps: Option<&str>,
        aircraft: Aircraft,
        airfield: usize,
    ) -> Mix {
        let from = self.airfields[airfield].place();
        let all = self.are_away(corps, aircraft, |_| true);
        all.filter(|it| it.0 == from).map(|it| it.1).sum()
    }

    /// How many aircraft of this corps that belong to this airfield are on the ground. A division that came from
    /// another corps may have brought some that are in the air from elsewhere, so the corps never has more on the ground
    /// than it has left without all who are away. `counts` says which flights still are in the air.
    pub(super) fn on_the_ground(
        &self,
        corps: Option<&str>,
        aircraft: Aircraft,
        (airfield, there): (usize, Mix),
        counts: impl Fn(&Flight) -> bool,
    ) -> Mix {
        let place = self.airfields[airfield].place();
        let (mut from_here, mut all) = (Mix::default(), Mix::default());
        for (from, many) in self.are_away(corps, aircraft, counts) {
            all += many;
            if from == place {
                from_here += many;
            }
        }
        let squadrons = self.corps.iter().zip(&self.squadrons);
        let squadrons = squadrons.filter(|(of, _)| of.as_deref() == corps);
        let left: Mix = squadrons.map(|(_, it)| it[aircraft as usize].types).sum();
        there.without(from_here).in_both(left.without(all))
    }

    /// The aircraft of each division that stand at this airfield, of each kind. Those that wait for their takeoff
    /// stand there too, and so do those of other airfields that have landed here.
    pub(super) fn parked_at(&self, airfield: usize, now: u64) -> Vec<Parked> {
        let place = self.airfields[airfield].place();
        let guests = self.guests.iter().enumerate();
        let guests = guests.filter(|(_, it)| it.at == place);
        let mut parked: Vec<Parked> = guests
            .map(|(number, it)| Parked {
                division: it.division,
                model: it.model,
                many: it.many,
                guests: Some(number),
            })
            .collect();
        for aircraft in Aircraft::ALL {
            let mut counted = Vec::new();
            for (division, all) in self.squadrons.iter().enumerate() {
                let it = &all[aircraft as usize];
                if it.base != airfield {
                    continue;
                }
                let corps = self.corps[division].as_deref();
                let known = counted.iter().position(|(of, _)| *of == corps);
                let known = known.unwrap_or_else(|| {
                    let its = self.corps.iter().zip(&self.squadrons);
                    let its = its.filter(|(of, _)| of.as_deref() == corps);
                    let its = its.map(|(_, all)| &all[aircraft as usize]);
                    let its = its.filter(|it| it.base == airfield);
                    let there: Mix = its.map(|it| it.types).sum();
                    let has_left = |it: &Flight| it.leaves_at <= now;
                    let stand = self.on_the_ground(corps, aircraft, (airfield, there), has_left);
                    counted.push((corps, there.without(stand)));
                    counted.len() - 1
                });
                let flying = &mut counted[known].1;
                let gone = it.types.in_both(*flying);
                *flying -= gone;
                let stand = it.types.without(gone).each();
                parked.extend(stand.map(|(model, many)| Parked {
                    division,
                    model,
                    many,
                    guests: None,
                }));
            }
        }
        parked
    }

    /// One of those who stand there is destroyed.
    pub(super) fn one_is_destroyed(&mut self, which: &mut Parked) {
        which.many -= 1;
        if let Some(number) = which.guests {
            self.guests[number].many -= 1;
            let one = Mix::only(which.model, 1);
            self.corps_loses(which.division, self.guests[number].from, one);
            return;
        }
        let squadron = &mut self.squadrons[which.division][which.model.kind() as usize];
        squadron.types -= Mix::only(which.model, 1);
        squadron.lost += 1;
    }

    /// The airfield of the corps from which the most of these aircraft can go, up to as many as are wanted, and of
    /// those the closest one to the place. Or why there is none.
    pub(super) fn base_for(
        &self,
        corps: &str,
        (aircraft, wanted): (Aircraft, usize),
        to: Place,
        when: (u64, u64),
        but: Option<u32>,
        now: u64,
    ) -> Result<(usize, usize), Refusal> {
        let away = |it: usize| self.airfields[it].at().distance(to.into());
        let mut best: Result<(usize, usize), Refusal> = Err(Refusal::Lost);
        for base in 0..self.airfields.len() {
            if self.airfields[base].side() != Side::Finns {
                continue;
            }
            let free = self.free(corps, aircraft, base, when, but, now);
            best = match (best, free) {
                (Ok((than, most)), Ok(free)) => {
                    let (most_go, go) = (most.min(wanted), free.min(wanted));
                    let is_better = go > most_go || go == most_go && away(base) < away(than);
                    Ok(if is_better {
                        (base, free)
                    } else {
                        (than, most)
                    })
                }
                (Ok(best), Err(_)) => Ok(best),
                (Err(_), Ok(free)) => Ok((base, free)),
                // Whoever stands at an airfield says more about why than an empty one.
                (Err(Refusal::Lost | Refusal::OnTheMove), Err(why)) => Err(why),
                (Err(why), Err(_)) => Err(why),
            };
        }
        best
    }

    /// So many aircraft would fly there from this airfield, or as many as it has fuel and bombs for.
    pub(super) fn route_from(
        &self,
        base: usize,
        (mission, target): (AirMission, Place),
        leaves_at: u64,
        aircraft: usize,
    ) -> Flight {
        let from = &self.airfields[base];
        let aircraft = aircraft.min(from.loads());
        Flight {
            aircraft,
            sent: aircraft,
            ..Flight::new(0, (Side::Finns, mission, target), leaves_at, from.place())
        }
    }

    /// The airfield that is best for this corps: the closest one to its divisions that can be used.
    fn best_base(&self, corps: Option<&str>, sectors: &[&mut Sector]) -> usize {
        let its = self.corps.iter().zip(sectors);
        let its = its.filter(|(of, _)| of.as_deref() == corps);
        let all: Vec<Point> = its.map(|(_, it)| it.middle_of(Side::Finns)).collect();
        let away = |it: usize| -> f32 {
            let at = self.airfields[it].at();
            all.iter().map(|to| at.distance(*to)).sum()
        };
        let own = (0..self.airfields.len()).filter(|it| self.airfields[*it].side() == Side::Finns);
        let best = own.min_by(|a, b| {
            let is_bad = |it: usize| !self.airfields[it].can_be_lived_in();
            is_bad(*a)
                .cmp(&is_bad(*b))
                .then(away(*a).total_cmp(&away(*b)))
        });
        best.expect("the Finns have airfields")
    }

    /// A division that has no aircraft yet gets its first ones where those of its corps are.
    pub(super) fn bases_are_chosen(&mut self, sectors: &[&mut Sector]) {
        for division in 0..self.squadrons.len() {
            for aircraft in Aircraft::ALL {
                let kind = aircraft as usize;
                if self.squadrons[division][kind].left() > 0 {
                    continue;
                }
                let corps = self.corps[division].clone();
                let its = self.corps.iter().zip(&self.squadrons);
                let its = its.filter(|(of, all)| **of == corps && all[kind].left() > 0);
                let most = its.max_by_key(|(_, all)| all[kind].left());
                let base = most.map(|(_, all)| all[kind].base);
                let base = base.unwrap_or_else(|| self.best_base(corps.as_deref(), sectors));
                let squadron = &mut self.squadrons[division][kind];
                (squadron.base, squadron.moves) = (base, None);
            }
        }
    }

    /// The airfields that aircraft can move to from this one, and how long that takes.
    pub fn moves_from(&self, base: usize) -> impl Iterator<Item = (usize, u64)> {
        let from = &self.airfields[base];
        let all = self.airfields.iter().enumerate();
        let others = all.filter(move |(number, it)| {
            *number != base && it.side() == Side::Finns && it.can_be_lived_in()
        });
        others.map(|(number, it)| (number, takes(from, it)))
    }

    /// Aircraft get the Order to move to another airfield.
    pub(super) fn moves(&mut self, division: usize, aircraft: Aircraft, to: usize, now: u64) {
        let squadron = &self.squadrons[division][aircraft as usize];
        let is_own = self
            .airfields
            .get(to)
            .is_some_and(|it| it.side() == Side::Finns);
        if squadron.base == to || squadron.moves.is_some() || !is_own {
            return;
        }
        let ready_at = now + takes(&self.airfields[squadron.base], &self.airfields[to]);
        self.squadrons[division][aircraft as usize].moves = Some(Move {
            to,
            flies_at: now + PACKS,
            ready_at,
            has_flown: false,
        });
    }

    /// Everyone who is on the way to another corps.
    pub fn on_the_way(&self) -> Vec<OnTheWay> {
        self.sent.clone()
    }

    /// Of each of these, as many as the corps has on the ground leave it for the other one. That takes as long as a
    /// move to its airfield. Those who have arrived join the division there that has the fewest.
    pub fn sends_elsewhere(&mut self, sent: Vec<Sent>, now: u64) {
        for it in self.sent.extract_if(.., |it| it.arrives_at <= now) {
            let there = self.corps.iter().enumerate();
            let there = there.filter(|(_, of)| of.as_deref() == Some(&it.to));
            let has = |division: &usize| self.squadrons[*division][it.aircraft as usize].left();
            let fewest = there.map(|(division, _)| division).min_by_key(has);
            let joins = fewest.unwrap_or(it.with);
            self.squadrons[joins][it.aircraft as usize].types += it.types;
        }
        for it in sent {
            let Sent {
                from,
                to,
                aircraft,
                many,
            } = it;
            let kind = aircraft as usize;
            let under = |corps: &str| {
                let all =
                    (0..self.corps.len()).filter(|it| self.corps[*it].as_deref() == Some(corps));
                all.collect::<Vec<usize>>()
            };
            let (there, here) = (under(&to), under(&from));
            let (Some(with), Some(first)) = (there.first().copied(), here.first()) else {
                continue;
            };
            if from == to {
                continue;
            }
            let new_base = self.squadrons[with][kind].base;
            let left: usize = here.iter().map(|it| self.squadrons[*it][kind].left()).sum();
            let mut goes = many.min(left.saturating_sub(self.away(*first, aircraft).all()));
            for division in here {
                let squadron = self.squadrons[division][kind];
                if squadron.moves.is_some() {
                    continue;
                }
                let there = self.belong_to(division, aircraft, squadron.base);
                let can =
                    self.on_the_ground(Some(&from), aircraft, (squadron.base, there), |_| true);
                let ready = squadron.types.in_both(can);
                let types = ready.draws(goes, &mut self.random);
                if types.all() == 0 {
                    continue;
                }
                goes -= types.all();
                self.squadrons[division][kind].types -= types;
                let takes = if squadron.base == new_base {
                    PACKS + UNPACKS
                } else {
                    takes(&self.airfields[squadron.base], &self.airfields[new_base])
                };
                self.sent.push(OnTheWay {
                    to: to.clone(),
                    aircraft,
                    types,
                    arrives_at: now + takes,
                    with,
                });
            }
        }
    }

    /// Whoever moves flies over as soon as both airfields and the weather let them, and everyone who belongs to the
    /// old one is back. Those who stand at a third airfield fly on to the new one later.
    pub(super) fn moves_go_on(&mut self, now: u64, sectors: &[&mut Sector]) {
        for division in 0..self.squadrons.len() {
            for aircraft in Aircraft::ALL {
                let squadron = self.squadrons[division][aircraft as usize];
                let Some(mut moves) = squadron.moves else {
                    continue;
                };
                if !moves.has_flown && now >= moves.flies_at {
                    let (from, to) = (&self.airfields[squadron.base], &self.airfields[moves.to]);
                    let corps = self.corps[division].as_deref();
                    let mut others = corps.map_or(Mix::default(), |corps| {
                        self.based_at(corps, aircraft, squadron.base, now)
                    });
                    others += self.guests_from(corps, aircraft, squadron.base);
                    let land = sectors[division].land;
                    let is_bad = |it: &Airfield| never_flies_in(land.weather(it.at(), now));
                    if from.can_be_left()
                        && to.is_open()
                        && !is_bad(from)
                        && !is_bad(to)
                        && self
                            .flying_from(corps, aircraft, squadron.base)
                            .is_in(others)
                    {
                        moves.has_flown = true;
                        self.squadrons[division][aircraft as usize].base = moves.to;
                        self.guests_go_along(division, aircraft, (squadron.base, moves.to));
                    }
                }
                if !moves.has_flown {
                    // Nobody knows yet when they get there.
                    moves.ready_at = moves.ready_at.max(now + UNPACKS);
                }
                let is_ready = moves.has_flown && now >= moves.ready_at;
                self.squadrons[division][aircraft as usize].moves = (!is_ready).then_some(moves);
            }
        }
    }

    /// Everyone leaves an airfield that the enemy has come close to. The Staffs also move their aircraft to an airfield
    /// that is much closer to their corps.
    pub(super) fn staffs_choose_bases(&mut self, sectors: &[&mut Sector], now: u64) {
        for division in 0..self.squadrons.len() {
            let corps = self.corps[division].clone();
            let best = self.best_base(corps.as_deref(), sectors);
            let middle = sectors[division].middle_of(Side::Finns);
            let is_the_players = sectors[division].has_its_aircraft_from_the_player();
            for aircraft in Aircraft::ALL {
                let squadron = self.squadrons[division][aircraft as usize];
                let base = &self.airfields[squadron.base];
                let is_worth_it = {
                    let away = |it: &Airfield| it.at().distance(middle);
                    !base.has_ice() || away(base) > away(&self.airfields[best]) + WORTH_A_MOVE
                };
                if squadron.left() > 0
                    && (base.is_under_threat() || !is_the_players && is_worth_it)
                    && self.airfields[best].can_be_lived_in()
                {
                    self.moves(division, aircraft, best, now);
                }
            }
        }
    }

    /// How long fighters from this airfield need to be over a place in time, from when they hear of bombers there, and
    /// how long the bombers need from the closest airfield of theirs that is open.
    pub(super) fn race_to(&self, base: usize, to: Place) -> (u64, Option<u64>) {
        let way = |mission, side, from: &Airfield| {
            Flight::new(0, (side, mission, to), 0, from.place()).arrives_at()
        };
        let ours = way(AirMission::Interception, Side::Finns, &self.airfields[base]);
        // They hear of it when the Sectors meet next.
        let ours = MEETS_EVERY + TAKES_OFF_IN + ours + STAYS_AHEAD;
        let open = self.airfields.iter();
        let open = open.filter(|it| it.side() == Side::Soviets && it.is_open());
        let theirs = open.map(|it| way(AirMission::Interdiction, Side::Soviets, it));
        (ours, theirs.min())
    }

    fn is_in_time(&self, base: usize, to: Place) -> bool {
        let (ours, theirs) = self.race_to(base, to);
        theirs.is_none_or(|theirs| ours <= theirs)
    }

    /// The ground that the fighters of this corps cover from each of their airfields: wherever they are before bombers
    /// who set out from the closest Soviet airfield.
    pub fn covers(&self, corps: &str, now: u64) -> Vec<AirCover> {
        let all = (0..self.airfields.len())
            .filter(|it| self.based_at(corps, Aircraft::Fighters, *it, now).all() > 0);
        let cover = |airfield: usize| {
            let middle = self.airfields[airfield].at();
            let turns = std::f32::consts::TAU / DIRECTIONS as f32;
            let edge = (0..DIRECTIONS).map(|number| {
                let (sin, cos) = (number as f32 * turns).sin_cos();
                let at = |away: f32| Point {
                    east: middle.east + sin * away,
                    north: middle.north + cos * away,
                };
                let steps = (LOOKS_WITHIN / LOOKS_EACH) as u32;
                let in_time = (1..=steps).map(|it| at(it as f32 * LOOKS_EACH));
                let in_time = in_time.take_while(|it| self.is_in_time(airfield, (*it).into()));
                in_time.last()
            });
            let edge: Vec<Option<Point>> = edge.collect();
            let is_any = edge.iter().any(Option::is_some);
            AirCover {
                airfield,
                edge: if is_any {
                    edge.into_iter().map(|it| it.unwrap_or(middle)).collect()
                } else {
                    Vec::new()
                },
            }
        };
        all.map(cover).collect()
    }
}
