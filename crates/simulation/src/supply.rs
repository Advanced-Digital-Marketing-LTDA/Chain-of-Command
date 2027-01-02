//! What units use up, what they have left of it, and what the lack of it does to them.

use std::ops::{AddAssign, Index, IndexMut, SubAssign};

use serde::{Deserialize, Serialize};

/// What a man eats and wears out in a day, in kg. The Finnish field ration weighed about this much.
const FOOD_A_DAY: f32 = 1.5;
/// Felt boots, gloves, blankets, and stoves with what they burn.
const WINTER_A_DAY: f32 = 0.3;
/// Rifle rounds in a kg, with the crates they come in.
const ROUNDS_IN_A_KG: f32 = 40.0;
/// One fire ration, in rounds for each man.
const FIRE_RATION: f32 = 55.0;
/// How much a unit keeps with it: fire rations, and days of food and winter equipment.
const FIRE_RATIONS_KEPT: f32 = 4.0;
const DAYS_KEPT: f32 = 2.0;
/// What a tank holds, and burns in a day in kg. In the cold its engine is started every hour.
const TANK_HOLDS: f32 = 200.0;
const TANK_BURNS_A_DAY: f32 = 120.0;
/// A 76 mm shell with its charge and its crate, in kg.
pub(crate) const A_SHELL_WEIGHS: f32 = 10.0;

/// With less than this part of what it keeps, a unit runs short, and its men fire less to make it last.
pub(crate) const RUNS_SHORT_BELOW: f32 = 0.25;
const DAY_IN_MINUTES: f32 = 24.0 * 60.0;
/// Who has eaten nothing for a whole day, or has been cold for one, needs half a day to recover.
const RECOVERS: f32 = 2.0;
/// The part of the men who fall sick in a day if they are starving, and as many again if they freeze.
const SICK_IN_A_DAY: f32 = 0.05;

/// Whatever is tracked on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Good {
    /// For rifles and machine guns.
    Ammunition,
    Food,
    /// Whatever keeps men warm.
    Winter,
    Fuel,
    Shells,
}

impl Good {
    pub const ALL: [Self; 5] = [
        Self::Ammunition,
        Self::Food,
        Self::Winter,
        Self::Fuel,
        Self::Shells,
    ];
}

/// How much there is of each, in kg.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Goods([f32; Good::ALL.len()]);

impl Index<Good> for Goods {
    type Output = f32;

    fn index(&self, good: Good) -> &f32 {
        &self.0[good as usize]
    }
}

impl IndexMut<Good> for Goods {
    fn index_mut(&mut self, good: Good) -> &mut f32 {
        &mut self.0[good as usize]
    }
}

impl AddAssign for Goods {
    fn add_assign(&mut self, more: Self) {
        for good in Good::ALL {
            self[good] += more[good];
        }
    }
}

impl SubAssign for Goods {
    fn sub_assign(&mut self, less: Self) {
        for good in Good::ALL {
            self[good] -= less[good];
        }
    }
}

impl Goods {
    pub(crate) fn of(good: Good, kg: f32) -> Self {
        let mut goods = Self::default();
        goods[good] = kg;
        goods
    }

    /// What so many men and tanks keep with them.
    pub(crate) fn kept_by(men: usize, tanks: usize) -> Self {
        let men = men as f32;
        let mut goods = Self::default();
        goods[Good::Ammunition] = men * FIRE_RATIONS_KEPT * FIRE_RATION / ROUNDS_IN_A_KG;
        goods[Good::Food] = men * DAYS_KEPT * FOOD_A_DAY;
        goods[Good::Winter] = men * DAYS_KEPT * WINTER_A_DAY;
        goods[Good::Fuel] = tanks as f32 * TANK_HOLDS;
        goods
    }

    /// What so many men and tanks need for a day, with so many fire rations.
    pub(crate) fn for_a_day(men: usize, tanks: usize, fire_rations: f32) -> Self {
        let men = men as f32;
        let mut goods = Self::default();
        goods[Good::Ammunition] = men * fire_rations * FIRE_RATION / ROUNDS_IN_A_KG;
        goods[Good::Food] = men * FOOD_A_DAY;
        goods[Good::Winter] = men * WINTER_A_DAY;
        goods[Good::Fuel] = tanks as f32 * TANK_BURNS_A_DAY;
        goods
    }

    /// All of it together, in kg.
    pub fn weight(self) -> f32 {
        self.0.iter().sum()
    }

    pub(crate) fn times(self, factor: f32) -> Self {
        Self(self.0.map(|kg| kg * factor))
    }

    /// The smaller amount of each.
    pub(crate) fn at_most(self, other: Self) -> Self {
        Self(std::array::from_fn(|good| self.0[good].min(other.0[good])))
    }

    pub(crate) fn plus(mut self, more: Self) -> Self {
        self += more;
        self
    }

    /// What this has more of than the other.
    pub(crate) fn beyond(self, other: Self) -> Self {
        Self(std::array::from_fn(|good| {
            (self.0[good] - other.0[good]).max(0.0)
        }))
    }

    /// How much there is of each good that `kept` has any of, from 0 to 1.
    pub(crate) fn parts_of(self, kept: Self) -> impl Iterator<Item = (Good, f32)> {
        let kept_ones = Good::ALL.into_iter().filter(move |good| kept[*good] > 0.0);
        kept_ones.map(move |good| (good, (self[good] / kept[good]).min(1.0)))
    }

    /// Rifle rounds in it.
    pub fn rounds(self) -> f32 {
        self[Good::Ammunition] * ROUNDS_IN_A_KG
    }

    /// For how many days so many men can live on it.
    pub fn days_of_food(self, men: usize) -> f32 {
        self[Good::Food] / (men as f32 * FOOD_A_DAY)
    }

    /// What so many men with this much left run short of.
    pub fn runs_short(self, men: usize) -> impl Iterator<Item = Good> {
        let parts = self.parts_of(Self::kept_by(men, 0));
        parts
            .filter(|(_, part)| *part < RUNS_SHORT_BELOW)
            .map(|(good, _)| good)
    }
}

/// Splits everything that these need together by how much each of them counts. Whoever counts as much as everyone
/// else gets what they need.
pub(crate) fn shared_out(needs: &[(Goods, usize)]) -> Vec<Goods> {
    let counts = |(goods, weighs): &(Goods, usize)| goods.times(*weighs as f32);
    let all = |goods: &mut dyn Iterator<Item = Goods>| goods.fold(Goods::default(), Goods::plus);
    let needed = all(&mut needs.iter().map(|(goods, _)| *goods));
    let counted = all(&mut needs.iter().map(counts));
    let part = |its: &(Goods, usize)| {
        let its = counts(its);
        Goods(std::array::from_fn(|good| {
            if counted.0[good] > 0.0 {
                needed.0[good] * (its.0[good] / counted.0[good])
            } else {
                0.0
            }
        }))
    };
    needs.iter().map(part).collect()
}

/// How much of each, in kg, added up over a whole War.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally([f64; Good::ALL.len()]);

impl Index<Good> for Tally {
    type Output = f64;

    fn index(&self, good: Good) -> &f64 {
        &self.0[good as usize]
    }
}

impl AddAssign<Goods> for Tally {
    fn add_assign(&mut self, more: Goods) {
        for (sum, more) in self.0.iter_mut().zip(more.0) {
            *sum += f64::from(more);
        }
    }
}

impl SubAssign<Goods> for Tally {
    fn sub_assign(&mut self, less: Goods) {
        *self += less.times(-1.0);
    }
}

impl AddAssign for Tally {
    fn add_assign(&mut self, more: Self) {
        for (sum, more) in self.0.iter_mut().zip(more.0) {
            *sum += more;
        }
    }
}

/// What became of everything that a side has had since the War began. Whatever came is still there, or was
/// used or lost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Books {
    pub came: Tally,
    pub there: Tally,
    pub used: Tally,
    pub lost: Tally,
}

impl AddAssign for Books {
    fn add_assign(&mut self, more: Self) {
        self.came += more.came;
        self.there += more.there;
        self.used += more.used;
        self.lost += more.lost;
    }
}

/// What a company or a group of Soviets has with it, and how it has fared.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stores {
    pub goods: Goods,
    /// For how many days its men have eaten nothing, and have been cold.
    hunger: f32,
    cold: f32,
    /// What it has used since someone last counted it.
    used: Goods,
}

impl Stores {
    /// What it has used since this was last asked.
    pub fn counts(&mut self) -> Goods {
        std::mem::take(&mut self.used)
    }

    /// Everything that so many men and tanks keep.
    pub fn full(men: usize, tanks: usize) -> Self {
        Self {
            goods: Goods::kept_by(men, tanks),
            hunger: 0.0,
            cold: 0.0,
            used: Goods::default(),
        }
    }

    /// Everything that it has goes to someone else.
    pub fn gives_all(&mut self) -> Self {
        let all = *self;
        *self = self.none_left();
        all
    }

    /// The same without any goods.
    pub fn none_left(self) -> Self {
        Self {
            goods: Goods::default(),
            used: Goods::default(),
            ..self
        }
    }

    /// So many men eat and keep warm for this many minutes, and tanks keep their engines from freezing. To
    /// keep warm they need so many times what they usually do.
    pub fn last(&mut self, minutes: f32, men: usize, tanks: usize, warmth: f32) {
        let days = minutes / DAY_IN_MINUTES;
        let mut needs = Goods::for_a_day(men, tanks, 0.0).times(days);
        needs[Good::Winter] *= warmth;
        let gets = self.goods.at_most(needs);
        self.goods -= gets;
        self.used += gets;
        for (good, lacks) in [
            (Good::Food, &mut self.hunger),
            (Good::Winter, &mut self.cold),
        ] {
            if gets[good] < needs[good] {
                *lacks += days;
            } else {
                *lacks = (*lacks - RECOVERS * days).max(0.0);
            }
        }
    }

    /// How much of what they need to feel well men have had, from 0 to 1.
    pub fn comfort(&self) -> f32 {
        1.0 - (self.hunger.min(1.0) + self.cold.min(1.0)) / 2.0
    }

    /// Chance for each man to fall sick in this many minutes.
    pub fn sickens(&self, minutes: f32) -> f32 {
        2.0 * (1.0 - self.comfort()) * SICK_IN_A_DAY * minutes / DAY_IN_MINUTES
    }

    /// How much so many men fire, compared with those who have enough. They make the last rounds last.
    pub fn firepower(&self, men: usize) -> f32 {
        let kept = Goods::kept_by(men, 0)[Good::Ammunition] * RUNS_SHORT_BELOW;
        if kept > 0.0 {
            (self.goods[Good::Ammunition] / kept).min(1.0)
        } else {
            1.0
        }
    }

    /// This many rounds are fired, as far as there are any.
    pub fn fires(&mut self, rounds: f32) {
        let left = &mut self.goods[Good::Ammunition];
        let fired = left.min(rounds / ROUNDS_IN_A_KG);
        *left -= fired;
        self.used[Good::Ammunition] += fired;
    }

    pub fn rounds(&self) -> f32 {
        self.goods.rounds()
    }

    pub fn has_fuel(&self) -> bool {
        self.goods[Good::Fuel] > 0.0
    }

    /// So many men and tanks fill up from here, as far as they have room.
    pub fn takes_from(&mut self, goods: &mut Goods, men: usize, tanks: usize) {
        let room = Goods::kept_by(men, tanks).beyond(self.goods);
        let takes = goods.at_most(room);
        self.goods += takes;
        *goods -= takes;
    }

    /// Others join with theirs.
    pub fn is_joined_by(&mut self, others: &mut Self) {
        self.goods += std::mem::take(&mut others.goods);
        self.used += others.counts();
    }

    /// The tanks go on alone, with all the fuel.
    pub fn splits_off_the_tanks(&mut self) -> Self {
        let fuel = std::mem::take(&mut self.goods[Good::Fuel]);
        Self {
            goods: Goods::of(Good::Fuel, fuel),
            used: Goods::default(),
            ..*self
        }
    }
}

/// Rifle rounds that both sides of a fight can get, or have used, besides those in their pockets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Rations {
    pub ours: u32,
    pub theirs: u32,
}

impl Rations {
    /// For a fight on its own, without the sector.
    pub const PLENTY: Self = Self {
        ours: u32::MAX,
        theirs: u32::MAX,
    };

    pub fn of(&mut self, is_soviet: bool) -> &mut u32 {
        if is_soviet {
            &mut self.theirs
        } else {
            &mut self.ours
        }
    }
}

/// How soon the Staff sends a company what it asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl Priority {
    /// How much its needs count for.
    pub(crate) fn weighs(self) -> f32 {
        match self {
            Self::Low => 0.4,
            Self::Normal => 1.0,
            Self::High => 2.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// In minutes.
    const A_DAY: f32 = 1_440.0;
    const FOR_MEN: [Good; 3] = [Good::Ammunition, Good::Food, Good::Winter];

    /// Any amount of each, often none, in quarters of a kg so that sums are exact.
    fn goods() -> impl Strategy<Value = Goods> {
        let quarters = prop_oneof![1 => Just(0), 4 => 0..=4_000_u16];
        prop::array::uniform5(quarters).prop_map(|all| Goods(all.map(|it| f32::from(it) / 4.0)))
    }

    fn stores() -> impl Strategy<Value = Stores> {
        (goods(), 0..=8_u8, 0..=8_u8).prop_map(|(goods, hunger, cold)| Stores {
            goods,
            hunger: f32::from(hunger) / 4.0,
            cold: f32::from(cold) / 4.0,
            used: Goods::default(),
        })
    }

    fn hundredths(range: std::ops::RangeInclusive<u8>) -> impl Strategy<Value = f32> {
        range.prop_map(|it| f32::from(it) / 100.0)
    }

    fn is_close(one: f32, other: f32) -> bool {
        (one - other).abs() <= 1e-4 * one.abs().max(other.abs()).max(1.0)
    }

    fn are_close(one: Goods, other: Goods) -> bool {
        Good::ALL
            .into_iter()
            .all(|good| is_close(one[good], other[good]))
    }

    proptest! {
        /// However it is shared out, nothing is lost by it. Whoever counts for more gets no less, and whoever counts
        /// for nothing gets nothing.
        #[test]
        fn shares_add_up_to_what_everyone_needs(
            needs in prop::collection::vec((goods(), 0..5_usize), 1..12), which: prop::sample::Index, more in 1..4_usize,
        ) {
            let gets = shared_out(&needs);
            let sum = |all: &[Goods]| all.iter().fold(Goods::default(), |sum, it| sum.plus(*it));
            let needed = sum(&needs.iter().map(|it| it.0).collect::<Vec<_>>());
            for good in Good::ALL {
                let can_be_shared = needs.iter().any(|(goods, weighs)| goods[good] > 0.0 && *weighs > 0);
                let wanted = if can_be_shared { needed[good] } else { 0.0 };
                prop_assert!(is_close(sum(&gets)[good], wanted));
            }
            prop_assert!(needs.iter().zip(&gets).all(|((_, weighs), it)| *weighs > 0 || *it == Goods::default()));
            let which = which.index(needs.len());
            let mut others = needs.clone();
            others[which].1 += more;
            let now = shared_out(&others);
            for good in Good::ALL {
                prop_assert!(now[which][good] >= gets[which][good] * 0.9999);
            }
            let even: Vec<_> = needs.iter().map(|(goods, _)| (*goods, more)).collect();
            prop_assert!(needs.iter().zip(shared_out(&even)).all(|((goods, _), it)| are_close(*goods, it)));
        }

        #[test]
        fn goods_add_up_and_split_without_losing_any(
            one in goods(), other in goods(), times in 0..=8_u8, which in 0..Good::ALL.len(),
        ) {
            let both = one.plus(other);
            prop_assert_eq!(both.weight(), one.weight() + other.weight());
            let mut left = both;
            left -= other;
            prop_assert_eq!(left, one);

            let (shared, more) = (one.at_most(other), one.beyond(other));
            prop_assert_eq!(shared.plus(more), one);
            prop_assert_eq!(shared, other.at_most(one));
            for good in Good::ALL {
                prop_assert!(more[good] >= 0.0 && shared[good] <= other[good]);
                prop_assert!(more[good] == 0.0 || other.beyond(one)[good] == 0.0);
            }

            let repeated = (0..times).fold(Goods::default(), |sum, _| sum.plus(one));
            prop_assert_eq!(one.times(f32::from(times)), repeated);
            let good = Good::ALL[which];
            let alone = Goods::of(good, one[good]);
            prop_assert_eq!((alone[good], alone.weight()), (one[good], one[good]));
        }

        #[test]
        fn everyone_keeps_and_needs_the_same_and_only_tanks_need_fuel(
            men in 1..300_usize, more_men in 1..300_usize, tanks in 1..12_usize, more_tanks in 1..12_usize,
            fire_rations in 1..=8_u8,
        ) {
            let fire_rations = f32::from(fire_rations);
            let need = |men, tanks| Goods::for_a_day(men, tanks, fire_rations);
            for of in [&Goods::kept_by as &dyn Fn(usize, usize) -> Goods, &need] {
                let all = of(men + more_men, tanks + more_tanks);
                prop_assert!(are_close(all, of(men, tanks).plus(of(more_men, more_tanks))));
                for good in Good::ALL {
                    prop_assert_eq!(of(men, 0)[good] > 0.0, FOR_MEN.contains(&good));
                    prop_assert_eq!(of(0, tanks)[good] > 0.0, good == Good::Fuel);
                }
            }
            prop_assert_eq!(Goods::for_a_day(men, tanks, 0.0)[Good::Ammunition], 0.0);

            let kept = Goods::kept_by(men, tanks);
            let days = Goods::for_a_day(men, tanks, FIRE_RATIONS_KEPT / DAYS_KEPT).times(DAYS_KEPT);
            for good in FOR_MEN {
                prop_assert!(is_close(kept[good], days[good]), "{good:?}");
            }
            prop_assert!(is_close(kept.rounds(), men as f32 * FIRE_RATIONS_KEPT * FIRE_RATION));
            prop_assert!(is_close(kept.days_of_food(men), DAYS_KEPT));
            prop_assert!(is_close(kept.days_of_food(2 * men), DAYS_KEPT / 2.0));
        }

        #[test]
        fn units_use_up_what_they_need_as_far_as_they_have_it(
            before in stores(), men in 0..300_usize, tanks in 0..12_usize, minutes in 1..3_000_u16,
        ) {
            let minutes = f32::from(minutes);
            let mut after = before;
            after.last(minutes, men, tanks, 1.0);
            let needs = Goods::for_a_day(men, tanks, 0.0).times(minutes / A_DAY);
            prop_assert!(are_close(after.goods, before.goods.beyond(needs)));
            for good in [Good::Ammunition, Good::Shells] {
                prop_assert_eq!(after.goods[good], before.goods[good]);
            }
            prop_assert!(Good::ALL.iter().all(|&good| after.goods[good] >= 0.0));
            prop_assert_eq!(after.has_fuel(), after.goods[Good::Fuel] > 0.0);
        }

        #[test]
        fn men_are_well_for_as_long_as_their_goods_last_and_not_a_day_longer(
            men in 1..300_usize, tanks in 1..12_usize, part in hundredths(1..=99), steps in 1..20_u8,
        ) {
            let mut stores = Stores::full(men, tanks);
            let lasts = DAYS_KEPT * A_DAY;
            for _ in 0..steps {
                stores.last(part * lasts / f32::from(steps), men, tanks, 1.0);
            }
            prop_assert_eq!((stores.comfort(), stores.sickens(lasts)), (1.0, 0.0));
            stores.last((1.0 - part) * lasts + 1.0, men, tanks, 1.0);
            prop_assert!(stores.comfort() < 1.0 && stores.sickens(1.0) > 0.0);

            let mut stores = Stores::full(men, tanks);
            let burns = TANK_HOLDS / TANK_BURNS_A_DAY * A_DAY;
            stores.last(part * burns, men, tanks, 1.0);
            prop_assert!(stores.has_fuel());
            stores.last((1.0 - part) * burns + 1.0, men, tanks, 1.0);
            prop_assert!(!stores.has_fuel());
        }

        /// In the cold men burn and wear out more, but they eat the same.
        #[test]
        fn the_more_warmth_men_need_the_sooner_they_are_cold(
            men in 1..300_usize, minutes in 1..3_000_u16, warmth in hundredths(0..=200),
            more in hundredths(1..=100),
        ) {
            let minutes = f32::from(minutes);
            let after = |warmth: f32| {
                let mut stores = Stores::full(men, 0);
                stores.last(minutes, men, 0, warmth);
                stores
            };
            let (mild, cold) = (after(warmth), after(warmth + more));
            prop_assert!(mild.goods[Good::Winter] == 0.0 || cold.goods[Good::Winter] < mild.goods[Good::Winter]);
            prop_assert!(cold.comfort() <= mild.comfort());
            prop_assert_eq!(cold.goods[Good::Food], mild.goods[Good::Food]);
            prop_assert_eq!(after(0.0).goods[Good::Winter], Goods::kept_by(men, 0)[Good::Winter]);
        }

        #[test]
        fn hunger_and_cold_weigh_the_same_and_add_up(
            men in 1..300_usize, part in hundredths(1..=99), more in hundredths(1..=100),
        ) {
            let plenty = Goods::kept_by(men, 0).times(10.0);
            let after = |has: &[Good], days: f32| {
                let mut stores = Stores::full(men, 0);
                stores.goods = Goods::default();
                for &good in has {
                    stores.goods[good] = plenty[good];
                }
                stores.last(days * A_DAY, men, 0, 1.0);
                stores.comfort()
            };
            prop_assert_eq!(after(&[Good::Food, Good::Winter], part), 1.0);
            let (hungry, cold) = (after(&[Good::Winter], part), after(&[Good::Food], part));
            prop_assert!(hungry == cold && hungry < 1.0);
            prop_assert!(is_close(1.0 - after(&[], part), 2.0 * (1.0 - hungry)));
            prop_assert!(after(&[], (part + more).min(1.0)) < after(&[], part));
            prop_assert_eq!(after(&[], 1.0 + more), 0.0, "nobody can feel worse than after a day");
            prop_assert!(after(&[Good::Food], 1.0 + more) > 0.0);
        }

        #[test]
        fn men_recover_faster_than_they_suffered(
            men in 1..300_usize, suffered in hundredths(10..=200), part in hundredths(1..=95),
        ) {
            let mut stores = Stores::full(men, 0);
            stores.goods = Goods::default();
            stores.last(suffered * A_DAY, men, 0, 1.0);
            let worst = stores.comfort();
            stores.goods = Goods::kept_by(men, 0).times(10.0);
            let recovers = suffered / RECOVERS * A_DAY;
            stores.last(part * recovers, men, 0, 1.0);
            prop_assert!((worst..1.0).contains(&stores.comfort()));
            stores.last((1.0 - part) * recovers + 1.0, men, 0, 1.0);
            prop_assert_eq!(stores.comfort(), 1.0);
            prop_assert!(recovers < suffered * A_DAY);
        }

        #[test]
        fn men_fall_sick_the_more_the_worse_they_feel(
            stores in stores(), minutes in 1..=1_440_u16, longer in 1..1_000_u16,
        ) {
            let (minutes, longer) = (f32::from(minutes), f32::from(longer));
            let worst = Stores { hunger: 1.0, cold: 1.0, ..stores };
            let whole_day = worst.sickens(A_DAY);
            prop_assert!(is_close(whole_day, 2.0 * SICK_IN_A_DAY));
            let chance = stores.sickens(minutes);
            let is_well = stores.comfort() == 1.0;
            prop_assert_eq!(chance == 0.0, is_well);
            prop_assert!(is_close(
                1_000.0 * chance,
                1_000.0 * whole_day * (1.0 - stores.comfort()) * minutes / A_DAY,
            ));
            prop_assert!(stores.sickens(minutes + longer) > chance || is_well);
        }

        #[test]
        fn men_fire_less_once_they_run_short_and_make_the_last_rounds_last(
            men in 2..300_usize, part in hundredths(0..=100), more in hundredths(1..=100),
        ) {
            let with = |part: f32| {
                let mut stores = Stores::full(men, 0);
                stores.goods = stores.goods.times(part);
                stores
            };
            let fires = with(part).firepower(men);
            prop_assert_eq!(fires == 1.0, part >= RUNS_SHORT_BELOW);
            prop_assert_eq!(fires == 0.0, part == 0.0);
            prop_assert!((0.0..=1.0).contains(&fires));
            prop_assert!(with(part + more).firepower(men) > fires || fires == 1.0);
            let fewer = with(part).firepower(men / 2);
            prop_assert!(fewer > fires || fires == 1.0 || part == 0.0);
            prop_assert_eq!(with(part).firepower(0), 1.0);
            prop_assert_eq!(with(RUNS_SHORT_BELOW).firepower(men), 1.0);
        }

        #[test]
        fn men_run_short_of_exactly_what_they_have_too_little_of(
            men in 1..300_usize, tanks in 0..12_usize, parts in prop::array::uniform5(hundredths(0..=100)),
            is_on_the_line: bool,
        ) {
            let line = |part| if is_on_the_line { RUNS_SHORT_BELOW } else { part };
            let kept = Goods::kept_by(men, tanks);
            let mut has = Goods(parts.map(line));
            for good in Good::ALL {
                has[good] *= kept[good];
            }
            let short: Vec<_> = has.runs_short(men).collect();
            let too_little = FOR_MEN.into_iter().filter(|&it| line(parts[it as usize]) < RUNS_SHORT_BELOW);
            prop_assert_eq!(short, too_little.collect::<Vec<_>>());
            prop_assert_eq!(has.runs_short(0).count(), 0);

            let listed: Vec<_> = has.parts_of(kept).collect();
            let keeps = Good::ALL.into_iter().filter(|&good| kept[good] > 0.0);
            prop_assert_eq!(listed.iter().map(|it| it.0).collect::<Vec<_>>(), keeps.collect::<Vec<_>>());
            for (good, part) in listed {
                prop_assert!(is_close(part, line(parts[good as usize])));
            }
            prop_assert!(kept.times(3.0).parts_of(kept).all(|(_, part)| part == 1.0));
        }

        #[test]
        fn only_rounds_that_are_there_can_be_fired(before in stores(), tens in 0..5_000_u16) {
            // Ten weigh a quarter of a kg, so that the sums are exact.
            let rounds = 10.0 * f32::from(tens);
            let mut after = before;
            after.fires(rounds);
            prop_assert_eq!(after.rounds(), (before.rounds() - rounds).max(0.0));
            prop_assert_eq!(after.rounds(), after.goods.rounds());
            let fired = before.goods[Good::Ammunition] - after.goods[Good::Ammunition];
            prop_assert_eq!(after.counts(), Goods::of(Good::Ammunition, fired));
            after.goods[Good::Ammunition] = before.goods[Good::Ammunition];
            prop_assert_eq!(after, before);
        }

        #[test]
        fn units_fill_up_as_far_as_they_have_room_and_there_is_any(
            before in stores(), offered in goods(), men in 0..300_usize, tanks in 0..5_usize,
        ) {
            let (mut after, mut left) = (before, offered);
            after.takes_from(&mut left, men, tanks);
            let kept = Goods::kept_by(men, tanks);
            prop_assert!(are_close(after.goods.plus(left), before.goods.plus(offered)));
            for good in Good::ALL {
                let (had, has) = (before.goods[good], after.goods[good]);
                prop_assert!(has >= had && left[good] >= 0.0);
                let is_full = has >= kept[good] || is_close(has, kept[good]);
                prop_assert!(is_full || left[good] == 0.0, "{good:?} is left, but there is room");
                prop_assert!(has == had || has <= kept[good] || is_close(has, kept[good]));
            }
        }

        #[test]
        fn units_join_and_split_without_losing_goods(before in stores(), others in stores()) {
            let (mut all, mut joined) = (before, others);
            all.is_joined_by(&mut joined);
            prop_assert_eq!(all.goods, before.goods.plus(others.goods));
            prop_assert_eq!(joined.goods, Goods::default());

            let mut men = all;
            let tanks = men.splits_off_the_tanks();
            prop_assert_eq!(men.goods.plus(tanks.goods), all.goods);
            prop_assert_eq!(tanks.goods, Goods::of(Good::Fuel, all.goods[Good::Fuel]));
            prop_assert!(!men.has_fuel());
            prop_assert_eq!((men.comfort(), tanks.comfort()), (all.comfort(), all.comfort()));
        }

        #[test]
        fn each_side_has_its_own_rounds(ours: u32, theirs: u32, new: u32) {
            let before = Rations { ours, theirs };
            let mut after = before;
            *after.of(true) = new;
            prop_assert_eq!(after, Rations { ours, theirs: new });
            *after.of(false) = new;
            prop_assert_eq!(after, Rations { ours: new, theirs: new });
        }
    }

    #[test]
    fn a_higher_priority_counts_for_more() {
        let [low, normal, high] =
            [Priority::Low, Priority::Normal, Priority::High].map(Priority::weighs);
        assert!(0.0 < low && low < normal && normal < high);
    }
}
