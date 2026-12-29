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

/// What a company or a group of Soviets has with it, and how it has fared.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stores {
    pub goods: Goods,
    /// For how many days its men have eaten nothing, and have been cold.
    hunger: f32,
    cold: f32,
}

impl Stores {
    /// Everything that so many men and tanks keep.
    pub fn full(men: usize, tanks: usize) -> Self {
        Self {
            goods: Goods::kept_by(men, tanks),
            hunger: 0.0,
            cold: 0.0,
        }
    }

    /// So many men eat and keep warm for this many minutes, and tanks keep their engines from freezing.
    pub fn last(&mut self, minutes: f32, men: usize, tanks: usize) {
        let days = minutes / DAY_IN_MINUTES;
        let needs = Goods::for_a_day(men, tanks, 0.0).times(days);
        let gets = self.goods.at_most(needs);
        self.goods -= gets;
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
        *left = (*left - rounds / ROUNDS_IN_A_KG).max(0.0);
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
    }

    /// The tanks go on alone, with all the fuel.
    pub fn splits_off_the_tanks(&mut self) -> Self {
        let fuel = std::mem::take(&mut self.goods[Good::Fuel]);
        Self {
            goods: Goods::of(Good::Fuel, fuel),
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
    use super::*;

    const COMPANY: usize = 240;

    #[test]
    fn a_company_without_supplies_lasts_two_days_and_then_starves_and_freezes() {
        let mut stores = Stores::full(COMPANY, 0);
        for _ in 0..47 {
            stores.last(60.0, COMPANY, 0);
        }
        assert_eq!((stores.comfort(), stores.sickens(60.0)), (1.0, 0.0));
        for _ in 0..14 {
            stores.last(60.0, COMPANY, 0);
        }
        // Hungry and cold for half a day.
        assert!((0.4..0.55).contains(&stores.comfort()), "{stores:?}");
        for _ in 0..24 {
            stores.last(60.0, COMPANY, 0);
        }
        assert_eq!((stores.comfort(), stores.goods[Good::Food]), (0.0, 0.0));
        // One in ten falls sick every day then.
        assert!((stores.sickens(DAY_IN_MINUTES) - 0.1).abs() < 0.001);
        // Food alone makes up for half of it.
        stores.goods[Good::Food] = 1_000.0;
        for _ in 0..19 {
            stores.last(60.0, COMPANY, 0);
        }
        assert!((stores.comfort() - 0.5).abs() < 0.01, "{stores:?}");
    }

    #[test]
    fn men_fire_less_once_they_run_short_of_rounds_and_nothing_without_any() {
        let mut stores = Stores::full(COMPANY, 0);
        let all = stores.rounds();
        assert_eq!(all, 240.0 * 220.0);
        stores.fires(all * 0.75);
        assert_eq!(stores.firepower(COMPANY), 1.0);
        assert_eq!(stores.goods.runs_short(COMPANY).count(), 0);
        stores.fires(all * 0.125);
        assert_eq!(stores.firepower(COMPANY), 0.5);
        // Fewer men make them last longer.
        assert_eq!(stores.firepower(COMPANY / 2), 1.0);
        let short: Vec<_> = stores.goods.runs_short(COMPANY).collect();
        assert_eq!(short, [Good::Ammunition]);
        stores.fires(all);
        assert_eq!((stores.rounds(), stores.firepower(COMPANY)), (0.0, 0.0));
        assert_eq!(stores.firepower(0), 1.0);
    }

    #[test]
    fn a_tank_without_fuel_stops_after_its_own_is_burnt() {
        let mut stores = Stores::full(0, 3);
        assert_eq!(stores.goods.weight(), 600.0);
        stores.last(1.6 * DAY_IN_MINUTES, 0, 3);
        assert!(stores.has_fuel());
        stores.last(0.1 * DAY_IN_MINUTES, 0, 3);
        assert!(!stores.has_fuel());
    }

    #[test]
    fn goods_are_shared_out_without_losing_any() {
        let mut men = Stores::full(50, 2);
        let mut others = Stores::full(30, 0);
        let all = men.goods.weight() + others.goods.weight();
        men.is_joined_by(&mut others);
        assert_eq!((men.goods.weight(), others.goods.weight()), (all, 0.0));
        let tanks = men.splits_off_the_tanks();
        assert_eq!((tanks.goods.weight(), men.has_fuel()), (400.0, false));
        assert!(tanks.has_fuel());
        assert_eq!(men.goods.weight(), all - 400.0);
        let kept = Goods::kept_by(10, 0);
        assert_eq!(kept.beyond(kept.times(0.25)), kept.times(0.75));
        assert_eq!(kept.at_most(kept.times(2.0)), kept);
    }
}
