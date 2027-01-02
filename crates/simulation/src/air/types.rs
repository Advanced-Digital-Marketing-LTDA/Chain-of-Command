//! The types of aircraft that the Finns flew in this War: how many they had, when others came from abroad, and how
//! each of them fought.

use std::ops::{AddAssign, SubAssign};

use serde::{Deserialize, Serialize};

use super::{Aircraft, records};
use crate::SeededRandom;
use crate::calendar::Day;

/// A type of aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AircraftType {
    FokkerDXxi,
    BristolBulldog,
    GlosterGladiator,
    FiatG50,
    MoraneSaulnier,
    HawkerHurricane,
    BlenheimI,
    BlenheimIv,
    /// The Fokker C.V and C.X.
    OlderFokkers,
    /// The Finns had none that carried Supply.
    Transport,
}

/// What the records say about a type.
#[derive(Debug, Deserialize)]
pub(super) struct Record {
    name: String,
    kind: Aircraft,
    /// How many of them can fly, from 0 to 1. The others are being repaired.
    fit: f64,
    /// How its squadrons did in the War. Without it, they fight as all fighters did on the whole.
    fights: Option<Fights>,
    come: Vec<Come>,
}

/// So many sorties in the War, how many enemy aircraft they shot down, and how many were lost to those.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct Fights {
    sorties: f32,
    shot_down: f32,
    lost: f32,
}

/// So many aircraft come on this day.
#[derive(Debug, Deserialize)]
struct Come {
    from: Day,
    aircraft: usize,
    /// The country that they come from, if the Finns didn't have them when the War began.
    abroad: Option<String>,
}

/// Aircraft from abroad that haven't come yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub model: AircraftType,
    pub aircraft: usize,
    pub country: &'static str,
    /// In steps, like every time.
    pub comes_at: u64,
}

impl AircraftType {
    pub const ALL: [Self; 10] = [
        Self::FokkerDXxi,
        Self::BristolBulldog,
        Self::GlosterGladiator,
        Self::FiatG50,
        Self::MoraneSaulnier,
        Self::HawkerHurricane,
        Self::BlenheimI,
        Self::BlenheimIv,
        Self::OlderFokkers,
        Self::Transport,
    ];

    fn record(self) -> &'static Record {
        &records().finnish_aircraft.types[&self]
    }

    pub fn name(self) -> &'static str {
        &self.record().name
    }

    pub fn kind(self) -> Aircraft {
        self.record().kind
    }

    /// Every type of this kind.
    pub(super) fn of(kind: Aircraft) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |it| it.kind() == kind)
    }

    /// Whether any come in this War.
    pub(super) fn is_there(self) -> bool {
        !self.record().come.is_empty()
    }

    /// How many come after that day, or on any if there is none, up to this one.
    pub(super) fn come(self, after: Option<u64>, until: Day) -> usize {
        let all = self.record().come.iter();
        let new = all.filter(|it| it.from <= until && Some(it.from.0) > after);
        new.map(|it| it.aircraft).sum()
    }

    /// How often one of them shoots an enemy down, and how often it is shot down, for each time that a fighter does on
    /// the whole.
    pub(super) fn fights(self) -> (f32, f32) {
        let all = records().finnish_aircraft.all_fighters;
        let own = self.record().fights.unwrap_or(all);
        let often = |it: fn(&Fights) -> f32| (it(&own) / own.sorties) / (it(&all) / all.sorties);
        (often(|it| it.shot_down), often(|it| it.lost))
    }
}

impl Delivery {
    /// Every one that is still to come, the next one first.
    pub fn after(now: u64) -> Vec<Self> {
        let today = Day::at(now);
        let each = AircraftType::ALL.into_iter().flat_map(|model| {
            let come = model.record().come.iter().filter(move |it| it.from > today);
            come.filter_map(move |it| {
                Some(Self {
                    model,
                    aircraft: it.aircraft,
                    country: it.abroad.as_deref()?,
                    comes_at: it.from.0 * crate::day::DAY,
                })
            })
        });
        let mut all: Vec<Self> = each.collect();
        all.sort_by_key(|it| it.comes_at);
        all
    }
}

/// How many aircraft of each type there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mix([u16; AircraftType::ALL.len()]);

impl Mix {
    pub(super) fn only(model: AircraftType, many: usize) -> Self {
        let mut all = Self::default();
        all.0[model as usize] = u16::try_from(many).expect("there are few aircraft");
        all
    }

    pub fn of(&self, model: AircraftType) -> usize {
        self.0[model as usize].into()
    }

    /// Every type that there is some of, and how many.
    pub fn each(self) -> impl Iterator<Item = (AircraftType, usize)> {
        let all = AircraftType::ALL
            .into_iter()
            .map(move |it| (it, self.of(it)));
        all.filter(|it| it.1 > 0)
    }

    pub fn all(&self) -> usize {
        self.0.iter().map(|it| usize::from(*it)).sum()
    }

    /// Only those of this kind.
    pub(super) fn of_kind(self, kind: Aircraft) -> Self {
        let its = self.each().filter(|(model, _)| model.kind() == kind);
        its.map(|(model, many)| Self::only(model, many)).sum()
    }

    /// Without the others, as far as they are there.
    pub(super) fn without(self, others: Self) -> Self {
        self.with_each(others, u16::saturating_sub)
    }

    /// As many of each type as both have.
    pub(super) fn in_both(self, other: Self) -> Self {
        self.with_each(other, u16::min)
    }

    fn with_each(self, other: Self, of: fn(u16, u16) -> u16) -> Self {
        Self(std::array::from_fn(|it| of(self.0[it], other.0[it])))
    }

    /// Whether the other has all of these.
    pub(super) fn is_in(self, other: Self) -> bool {
        self.without(other) == Self::default()
    }

    /// How many of them can fly, without those that are being repaired.
    pub(super) fn able_to_fly(self) -> f64 {
        let fit = self.each().map(|(it, many)| it.record().fit * many as f64);
        fit.sum()
    }

    /// So many of them, or all if there are fewer. Types of which more can fly are more likely to go.
    pub(super) fn draws(mut self, wanted: usize, random: &mut SeededRandom) -> Self {
        let mut drawn = Self::default();
        for _ in 0..wanted.min(self.all()) {
            let mut picked = random.unit() * self.able_to_fly() as f32;
            let mut all = self.each();
            let first = all.next().expect("some are left").0;
            let mut one = first;
            picked -= Self::only(first, self.of(first)).able_to_fly() as f32;
            for (model, many) in all {
                if picked < 0.0 {
                    break;
                }
                one = model;
                picked -= Self::only(model, many).able_to_fly() as f32;
            }
            self -= Self::only(one, 1);
            drawn += Self::only(one, 1);
        }
        drawn
    }
}

impl AddAssign for Mix {
    fn add_assign(&mut self, other: Self) {
        *self = self.with_each(other, |a, b| a + b);
    }
}

impl SubAssign for Mix {
    fn sub_assign(&mut self, other: Self) {
        *self = self.with_each(other, |a, b| a - b);
    }
}

impl std::iter::Sum for Mix {
    fn sum<I: Iterator<Item = Self>>(all: I) -> Self {
        all.fold(Self::default(), |mut sum, it| {
            sum += it;
            sum
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::super::tests::a_fighter;
    use super::super::{AirForce, AirMission, Flight, sorties_on};
    use super::*;
    use crate::day::{DAY, HOUR};
    use crate::{Place, Side};

    /// How often chance decides, to see what comes of it on the whole.
    const OFTEN: usize = 4_000;

    fn a_mix() -> impl Strategy<Value = Mix> {
        vec(0..20_u16, AircraftType::ALL.len()).prop_map(|it| Mix(it.try_into().unwrap()))
    }

    fn a_type() -> impl Strategy<Value = AircraftType> {
        prop::sample::select(AircraftType::ALL.to_vec())
    }

    /// How many Soviets these fighters shoot down, and how many of them are shot down, if they meet some again and
    /// again.
    fn fights(fighters: AircraftType, is_an_escort: bool, seed: u64) -> (usize, usize) {
        let mut force = AirForce::new(seed);
        let target = Place {
            east: 60_000,
            north: 60_000,
        };
        let many = OFTEN / 100;
        let mission = if is_an_escort {
            AirMission::Interdiction
        } else {
            AirMission::Patrol
        };
        let ours = Flight::on_its_way(Side::Finns, mission, target);
        let types = Mix::only(fighters, many);
        let (aircraft, escort) = if is_an_escort { (0, many) } else { (many, 0) };
        let ours = Flight {
            id: 0,
            aircraft,
            escort,
            types,
            ..ours
        };
        let soviets = Flight::on_its_way(Side::Soviets, AirMission::Interdiction, target);
        let soviets = Flight {
            id: 1,
            aircraft: 1_000,
            ..soviets
        };
        // Both are over the target then.
        let now = HOUR * 10;
        let there = |it: Flight| Flight {
            leaves_at: now - it.arrives_at(),
            ..it
        };
        let (mut shot_down, mut fell) = (0, 0);
        for _ in 0..200 {
            force.flights = vec![there(ours), there(soviets)];
            force.flights_meet(now);
            let left = force.flights[0];
            assert_eq!(left.types.all(), left.all());
            shot_down += left.shot_down;
            fell += many - left.all();
        }
        (shot_down, fell)
    }

    proptest! {
        /// As many go as are wanted or there, and only those who are there.
        #[test]
        fn only_aircraft_that_are_there_go(all in a_mix(), wanted in 0..250_usize, seed: u64) {
            let drawn = all.draws(wanted, &mut SeededRandom::new(seed));
            prop_assert_eq!(drawn.all(), wanted.min(all.all()));
            prop_assert!(drawn.is_in(all));
            prop_assert_eq!(all.without(drawn).all(), all.all() - drawn.all());
        }

        /// An aircraft more never means fewer flights, and a type that is repaired often adds fewer than another.
        #[test]
        fn aircraft_under_repair_do_not_fly(all in a_mix(), one in a_type(), other in a_type(), more in 1..200_usize, day in 0..104_u64) {
            let kind = one.kind();
            let with = |it: AircraftType| {
                let mut all = all.of_kind(kind);
                all += Mix::only(it, more);
                (all.able_to_fly(), sorties_on(Day(day), kind, all))
            };
            let before = all.of_kind(kind);
            prop_assert!(with(one).0 > before.able_to_fly() && with(one).0 <= (before.all() + more) as f64);
            prop_assert!(with(one).1 + 1 >= sorties_on(Day(day), kind, before));
            if one.record().fit > other.record().fit {
                prop_assert!(with(one).0 > with(other).0);
            }
        }

        /// What is on its way comes, in the order of the list, and is off it from that day on.
        #[test]
        fn everything_from_abroad_comes_once(day in 0..130_u64, later in 0..60_u64) {
            let (now, then) = (Delivery::after(day * DAY), Delivery::after((day + later) * DAY));
            prop_assert!(now.is_sorted_by_key(|it| it.comes_at));
            prop_assert!(now.iter().all(|it| it.comes_at > day * DAY && it.aircraft > 0));
            prop_assert_eq!(&now[now.len() - then.len()..], &then[..]);
            for it in AircraftType::ALL {
                let listed = |all: &[Delivery]| -> usize {
                    all.iter().filter(|one| one.model == it).map(|it| it.aircraft).sum()
                };
                prop_assert_eq!(listed(&now) - listed(&then), it.come(Some(day), Day(day + later)));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 16, ..Default::default() })]

        /// Of two types of which there are as many, the one that is repaired less often flies more.
        #[test]
        fn types_that_can_fly_go_more_often(one in a_fighter(), other in a_fighter(), many in 1..20_usize, seed: u64) {
            prop_assume!(one.record().fit > 1.3 * other.record().fit);
            let mut both = Mix::only(one, many);
            both += Mix::only(other, many);
            let mut random = SeededRandom::new(seed);
            let ones = (0..OFTEN).filter(|_| both.draws(1, &mut random).of(one) > 0).count();
            prop_assert!(ones > OFTEN / 2 && ones < OFTEN);
        }

        /// Types whose squadrons shot down clearly more in the War do so here, and those that lost more lose more,
        /// alone or along with bombers.
        #[test]
        fn better_fighters_win_more_often(one in a_fighter(), other in a_fighter(), is_an_escort: bool, seed: u64) {
            let (own, its) = (fights(one, is_an_escort, seed), fights(other, is_an_escort, seed));
            let (rate, other_rate) = (one.fights(), other.fights());
            if rate.0 > 1.5 * other_rate.0 {
                prop_assert!(own.0 > its.0);
            }
            if rate.1 > 2.0 * other_rate.1 {
                prop_assert!(own.1 > its.1);
            }
            prop_assert!(own.0 > own.1, "every type shot down more than it lost");
        }
    }
}
