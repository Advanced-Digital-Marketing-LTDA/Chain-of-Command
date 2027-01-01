use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::commander::{Aim, Sender};
use crate::day::DAY;
use crate::footing::{Digging, Footing};
use crate::jobs::Gunners;
use crate::links::GroupRadio;
use crate::morale::Morale;
use crate::platoon::Attackers;
use crate::supply::Stores;
use crate::tactics::SovietDrill;
use crate::terrain::{Mover, Point};
use crate::unit_battle::hits;
use crate::war::steps_in;
use crate::water::Frozen;
use crate::{Land, Place, SeededRandom};

/// How long a detachment gathers in the woods before it attacks.
const GATHERS: RangeInclusive<u64> = steps_in(50 * 60)..=steps_in(80 * 60);
/// How long a beaten group rests before it can be sent out again, and the fewest men who can.
const RESTS: RangeInclusive<u64> = steps_in(10 * 60)..=steps_in(30 * 60);
const COMES_AGAIN: usize = 25;
/// How much faster tanks are without their infantry.
pub(crate) const FASTER_ALONE: f32 = 1.5;
/// How long its men run from cover to cover after someone has shot at them.
const TAKES_COVER_FOR: u64 = steps_in(120);
/// Trust in the Soviet officers.
const TRUST: i32 = 50;

/// Fifty men, some with tanks, who move and fight as one until the tanks go on alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub(crate) land: Land,
    pub(crate) men: usize,
    pub(crate) tanks: usize,
    pub(crate) at: Point,
    /// The rest of the way, with the next point last.
    way: Vec<Point>,
    pub(crate) gathers_at: Point,
    pub(crate) crosses_at: Point,
    /// What its commander wants it to do.
    pub(crate) aim: Aim,
    /// Which groups it goes with, and its place among them.
    pub(crate) detachment: usize,
    pub(crate) beside: usize,
    pub(crate) doing: Doing,
    /// Whether the guns still have a barrage for its first attack.
    pub(crate) has_a_barrage: bool,
    /// Whether it is in a fight.
    pub(crate) fights: bool,
    /// When someone has last shot at it outside a fight.
    shot_at: Option<u64>,
    /// Whether its men shoot at Finns close to the player, or look for them.
    pub(crate) is_busy: bool,
    /// Whether it attacks in the dark.
    pub(crate) by_night: bool,
    /// Whether it stays behind to guard its target.
    pub(crate) guards: bool,
    pub(crate) radio: GroupRadio,
    pub(crate) gunners: Gunners,
    /// Where its commander wants it to go and defend, and when it hears of it.
    pub(crate) told: Option<(u64, Place)>,
    pub(crate) digging: Digging,
    pub(crate) morale: Morale,
    /// What it has with it.
    pub(crate) stores: Stores,
    /// Since when no way has led back to its base.
    pub(crate) surrounded_since: Option<u64>,
    /// The places of those whom the player shot today, which nobody takes.
    pub(crate) gaps: Vec<usize>,
}

/// Where a group goes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    pub aim: Aim,
    pub gathers_at: Point,
    pub crosses_at: Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Doing {
    /// Waiting for its commander to send it out, which doesn't happen before this.
    Waiting(u64),
    Gathering(u64),
    Attacking,
    /// It has reached its target.
    Holding,
    Retreating,
    /// Too few to come again, it has left the map.
    Gone,
}

impl Group {
    /// Men who stay to guard this place.
    pub(crate) fn guarding(land: Land, men: usize, place: Point) -> Self {
        let aim = Aim::directly(place.into());
        Self {
            land,
            men,
            tanks: 0,
            at: place,
            way: Vec::new(),
            gathers_at: place,
            crosses_at: place,
            aim,
            detachment: 0,
            beside: 0,
            doing: Doing::Holding,
            has_a_barrage: false,
            fights: false,
            shot_at: None,
            is_busy: false,
            by_night: false,
            guards: true,
            radio: GroupRadio::new(men),
            gunners: Gunners::trained(men),
            told: None,
            surrounded_since: None,
            digging: Digging::DONE,
            gaps: Vec::new(),
            morale: Self::usual_morale(1.0),
            stores: Stores::full(men, 0),
        }
    }

    /// Men who have just arrived here, and wait for a plan.
    pub(crate) fn arriving(land: Land, men: usize, tanks: usize, at: Point) -> Self {
        Self {
            tanks,
            doing: Doing::Waiting(u64::MAX),
            guards: false,
            digging: Digging::default(),
            stores: Stores::full(men, tanks),
            ..Self::guarding(land, men, at)
        }
    }

    pub(crate) fn follows(&mut self, plan: Plan) {
        self.gathers_at = plan.gathers_at;
        self.crosses_at = plan.crosses_at;
        self.aim = plan.aim;
    }

    /// Stays where it is until its commander sends it out, at this time or later.
    pub(crate) fn waits_until(&mut self, sets_out: u64, by_night: bool) {
        self.by_night = by_night;
        self.doing = Doing::Waiting(sets_out);
        self.way.clear();
    }

    pub(crate) fn is_waiting(&self) -> bool {
        matches!(self.doing, Doing::Waiting(_)) && self.is_there() && !self.fights && !self.guards
    }

    /// Whether it can be sent out now.
    pub(crate) fn sets_out(&self, now: u64) -> bool {
        let waits = matches!(self.doing, Doing::Waiting(until) if now >= until);
        waits && self.is_there() && !self.fights && !self.is_surrounded()
    }

    /// Goes to the woods in front of the line.
    pub(crate) fn goes_to_gather(&mut self, now: u64, random: &mut SeededRandom) {
        self.doing = Doing::Gathering(now + random.pick(GATHERS));
        self.set_out(self.gathers_at, now);
    }

    /// Goes straight to one of the Soviets' own places and stays there.
    pub(crate) fn defends(&mut self, place: Place, now: u64) {
        self.aim = Aim::directly(place);
        self.crosses_at = place.into();
        self.doing = Doing::Attacking;
        self.set_out(self.crosses_at, now);
    }

    /// Everyone in it is elsewhere now, and only its number is left.
    pub(crate) fn is_left_behind(&mut self) {
        (self.men, self.tanks, self.doing) = (0, 0, Doing::Gone);
        self.way.clear();
        self.stores = self.stores.none_left();
    }

    /// The same group in a neighbouring Sector, where it has no plan yet.
    pub(crate) fn in_the_sector(&self, land: Land) -> Self {
        Self {
            land,
            way: Vec::new(),
            crosses_at: self.at,
            aim: Aim::directly(self.at.into()),
            told: None,
            surrounded_since: None,
            ..self.clone()
        }
    }

    /// Whether tanks can drive all the way.
    pub(crate) fn can_drive(&self, plan: &Plan, now: u64) -> bool {
        let terrain = &self.land.ground;
        let drives = |from, to| {
            terrain
                .route(from, to, Mover::Tanks, self.land.ice(now))
                .is_some()
        };
        drives(self.at, plan.crosses_at) && drives(plan.crosses_at, plan.aim.target.into())
    }

    pub(crate) fn usual_morale(supply: f32) -> Morale {
        Morale::usual(TRUST, supply).abroad()
    }

    /// The frost takes this part of its men, if they aren't in a fight. Returns how many.
    pub(crate) fn is_frostbitten(&mut self, part: f32, random: &mut SeededRandom) -> usize {
        if self.fights {
            return 0;
        }
        let bitten = hits(self.men as f32, part, random).min(self.men);
        self.men -= bitten;
        bitten
    }

    /// Its men eat and keep warm for this long, for which they need so many times the usual. Those who can't fall sick.
    pub(crate) fn lives_on_its_stores(
        &mut self,
        minutes: f32,
        warmth: f32,
        random: &mut SeededRandom,
    ) {
        self.stores.last(minutes, self.men, self.tanks, warmth);
        let chance = self.stores.sickens(minutes);
        if chance > 0.0 && !self.fights {
            self.men -= hits(self.men as f32, chance, random).min(self.men);
        }
    }

    /// Others attack together with it.
    pub(crate) fn is_joined_by(&mut self, men: usize, tanks: usize, stores: &mut Stores) {
        self.stores.is_joined_by(stores);
        self.men += men;
        self.tanks += tanks;
        self.radio.is_joined_by(men);
    }

    /// What a fight has left of it.
    /// The next point on its way, if it is on one.
    pub(crate) fn goes_to(&self) -> Option<Point> {
        self.way.last().copied()
    }

    pub(crate) fn has_left(&mut self, men: usize, tanks: usize) {
        self.morale.loses(self.men - men, self.men.max(1));
        (self.men, self.tanks) = (men, tanks);
    }

    /// Whether it can be sent somewhere else.
    pub(crate) fn is_free(&self) -> bool {
        let waits = matches!(
            self.doing,
            Doing::Waiting(_) | Doing::Gathering(_) | Doing::Retreating
        );
        waits && self.is_there() && !self.fights && !self.guards && !self.is_surrounded()
    }

    pub(crate) fn is_surrounded(&self) -> bool {
        self.surrounded_since.is_some()
    }

    /// It is surrounded, and digs in where it is.
    pub(crate) fn holds_out(&mut self, now: u64) {
        self.surrounded_since = self.surrounded_since.or(Some(now));
        self.aim = Aim::directly(self.at.into());
        (self.gathers_at, self.crosses_at, self.told) = (self.at, self.at, None);
        self.doing = Doing::Holding;
        self.way.clear();
    }

    /// It fights its way back to its base. Tanks without fuel stay where they are.
    pub(crate) fn breaks_out(&mut self, now: u64) {
        if !self.stores.has_fuel() {
            self.tanks = 0;
        }
        self.defends(self.land.base_near(self.at).into(), now);
    }

    /// A way leads to its base again, and its commander can send it out.
    pub(crate) fn is_free_again(&mut self, now: u64) {
        self.surrounded_since = None;
        self.waits_until(now, false);
    }

    /// How much its men lack of all that lets them hold out, from 0 to 1.
    pub(crate) fn is_in_need(&self) -> f32 {
        1.0 - self.stores.comfort() * self.stores.firepower(self.men)
    }

    /// Whether its men rest, so that a Patrol can surprise them at night.
    pub(crate) fn rests(&self) -> bool {
        let stays = matches!(
            self.doing,
            Doing::Waiting(_) | Doing::Gathering(_) | Doing::Holding
        );
        stays && !self.fights && self.men > 0
    }

    /// Whether it has taken this place and stays there.
    pub(crate) fn holds(&self, place: Place) -> bool {
        self.doing == Doing::Holding && !self.fights && !self.guards && self.aim.target == place
    }

    /// Whether everyone who is left has gone back to the Soviet base, or nobody is left.
    pub(crate) fn is_gone(&self) -> bool {
        !self.fights && !self.is_there()
    }

    pub(crate) fn footing(&self) -> Footing {
        Footing::of_infantry(self.land, self.at, self.digging)
    }

    /// How it reaches its commander.
    pub(crate) fn sender(&self, away_from_the_base: f32) -> Sender {
        if self.radio.works() {
            Sender::Radio
        } else {
            Sender::Runner(away_from_the_base)
        }
    }

    /// It goes to defend a place once it hears that it should, even if it has set out to attack by then.
    /// Whoever fights goes when that is over.
    pub(crate) fn hears(&mut self, now: u64) {
        if self.fights || !self.is_there() {
            return;
        }
        if let Some((_, place)) = self.told.take_if(|(at, _)| now >= *at) {
            self.defends(place, now);
        }
    }

    pub(crate) fn as_attackers(&self) -> Attackers {
        Attackers {
            men: self.men,
            tanks: self.tanks,
            experience: self.morale.experience(),
            on_foot: self.footing(),
            in_tanks: Footing::of_tanks(self.land, self.at),
            behind_tanks: false,
            drill: SovietDrill::default(),
            gunners: self.gunners.craft,
        }
    }

    pub fn men(&self) -> usize {
        self.men
    }

    pub fn tanks(&self) -> usize {
        self.tanks
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    /// Whether there is anyone left to see.
    pub(crate) fn is_there(&self) -> bool {
        (self.men > 0 || self.tanks > 0) && self.doing != Doing::Gone
    }

    /// Whether these are tanks without any infantry.
    pub(crate) fn is_only_tanks(&self) -> bool {
        self.men == 0 && self.tanks > 0
    }

    /// Its tanks drive on to its target alone, if there is a way for them.
    pub(crate) fn sends_its_tanks_on(&mut self, now: u64) -> Option<Self> {
        if self.tanks == 0 {
            return None;
        }
        let target = self.aim.target.into();
        let ground = &self.land.ground;
        let mut way = ground.route(self.at, target, Mover::Tanks, self.land.ice(now))?;
        way.reverse();
        Some(Self {
            men: 0,
            tanks: std::mem::take(&mut self.tanks),
            stores: self.stores.splits_off_the_tanks(),
            way,
            doing: Doing::Attacking,
            has_a_barrage: false,
            fights: false,
            ..self.clone()
        })
    }

    /// Whether it goes for any Finns it meets.
    pub(crate) fn attacks(&self) -> bool {
        matches!(self.doing, Doing::Attacking | Doing::Holding)
    }

    pub(crate) fn is_retreating(&self) -> bool {
        self.doing == Doing::Retreating
    }

    /// Decides what to do next, and moves for this many seconds.
    fn is_ready(&self, now: u64) -> bool {
        self.morale.is_calm()
            && (self.by_night || !self.land.is_dark(now))
            && !self.is_in_a_storm(now)
    }

    /// Whether it stays where it is until a snowstorm is over. Whoever goes back goes on.
    pub(crate) fn is_held_up(&self, now: u64) -> bool {
        self.doing == Doing::Attacking && self.is_in_a_storm(now)
    }

    fn is_in_a_storm(&self, now: u64) -> bool {
        self.land.weather(self.at, now).is_a_storm()
    }

    /// Whether nothing would come of going on now.
    pub(crate) fn has_to_wait(&self, now: u64) -> bool {
        let waits = match self.doing {
            Doing::Waiting(_) | Doing::Gone => true,
            Doing::Gathering(until) => now < until,
            _ => false,
        };
        waits && self.way.is_empty()
    }

    pub(crate) fn go_on(&mut self, now: u64, seconds: f32, random: &mut SeededRandom) {
        let target = self.aim.target.into();
        match self.doing {
            // Whoever arrives late still waits for a moment.
            Doing::Gathering(until)
                if now >= until && self.way.is_empty() && self.is_ready(now) =>
            {
                self.doing = Doing::Attacking;
                self.set_out(self.crosses_at, now);
            }
            Doing::Attacking if self.way.is_empty() => {
                if self.at.distance(target) < 1.0 {
                    self.doing = Doing::Holding;
                } else {
                    self.set_out(target, now);
                }
            }
            // Nobody is there to guard them at night.
            Doing::Holding if self.is_only_tanks() && self.land.is_dark(now) => self.retreats(now),
            // A fight can have drawn it away.
            Doing::Holding if self.way.is_empty() && self.at != target => {
                self.set_out(target, now);
            }
            Doing::Retreating if self.way.is_empty() => {
                self.doing = if self.is_spent() {
                    Doing::Gone
                } else {
                    Doing::Waiting(now + random.pick(RESTS))
                };
            }
            _ => {}
        }
        let faster = if self.is_only_tanks() {
            FASTER_ALONE
        } else {
            1.0
        };
        let has_fuel = !self.is_only_tanks() || self.stores.has_fuel();
        if has_fuel && !self.is_held_up(now) {
            self.moves_on(now, seconds * faster);
        }
    }

    fn moves_on(&mut self, now: u64, seconds: f32) {
        let (land, at, way) = (self.land, self.at, &mut self.way);
        self.at = if self.men == 0 {
            drive(land, at, way, now, seconds)
        } else {
            advance(land, at, way, Mover::Foot, now, seconds)
        };
    }

    /// Goes straight at these Finns, but not in a snowstorm.
    pub(crate) fn close_in(&mut self, on: Point, now: u64, seconds: f32) {
        if self.is_in_a_storm(now) {
            return;
        }
        self.way = vec![on];
        self.moves_on(now, seconds);
        // Whatever comes after the fight begins from here.
        self.way.clear();
    }

    /// Whether too few are left to go on with an attack.
    pub(crate) fn is_spent(&self) -> bool {
        self.men < COMES_AGAIN
    }

    /// Shells hit each of its men with this chance. Returns whether those who are left break.
    pub(crate) fn is_shelled(&mut self, chance: f32, now: u64, random: &mut SeededRandom) -> bool {
        self.is_under_fire(now);
        let fallen = hits(self.men as f32, chance, random);
        self.has_left(self.men - fallen, self.tanks);
        self.morale.is_shelled();
        let breaks = self.morale.breaks(0, random).is_some();
        !self.is_retreating() && (self.is_spent() || breaks)
    }

    /// Gives up to the Finns around it. Returns how many men that is.
    pub(crate) fn surrenders(&mut self) -> usize {
        self.tanks = 0;
        std::mem::take(&mut self.men)
    }

    /// Someone has just shot at it.
    pub(crate) fn is_under_fire(&mut self, now: u64) {
        self.shot_at = Some(now);
    }

    /// Whether it runs from cover to cover. Until it attacks or someone shoots at it, it walks.
    pub(crate) fn keeps_its_head_down(&self, now: u64) -> bool {
        self.fights
            || self
                .shot_at
                .is_some_and(|last| now < last + TAKES_COVER_FOR)
    }

    pub(crate) fn retreats(&mut self, now: u64) {
        self.by_night = false;
        self.doing = Doing::Retreating;
        let to = if self.is_spent() {
            self.land.base_near(self.gathers_at)
        } else {
            self.gathers_at
        };
        self.set_out(to, now);
    }

    /// This ice, as far as it bears all of them.
    fn borne_by(&self, ice: Frozen) -> Frozen {
        if self.tanks > 0 { ice.for_tanks() } else { ice }
    }

    pub(crate) fn plans_again(&mut self, (before, now): (Frozen, Frozen)) {
        let ice = (self.borne_by(before), self.borne_by(now));
        let ground = &self.land.ground;
        ground.plans_again(&mut self.way, self.at, Mover::Foot, ice);
    }

    fn set_out(&mut self, to: Point, now: u64) {
        let (terrain, ice) = (&self.land.ground, self.borne_by(self.land.ice(now)));
        // Tanks that followed their men in among the trees go back out the same way.
        let drives = (self.tanks > 0)
            .then(|| terrain.route(self.at, to, Mover::Tanks, ice))
            .flatten();
        let way = drives.or_else(|| terrain.route(self.at, to, Mover::Foot, ice));
        if let Some(way) = way {
            self.way = way;
            self.way.reverse();
        } else {
            // Its commander has to think of something else.
            self.waits_until(now + DAY, false);
        }
    }
}

/// Where someone gets to in this many seconds from now along a way whose next point is last.
pub(crate) fn advance(
    land: Land,
    at: Point,
    way: &mut Vec<Point>,
    mover: Mover,
    now: u64,
    seconds: f32,
) -> Point {
    goes_along(at, way, seconds, |at| land.pace(at, mover, now))
}

/// The same for tanks without infantry.
pub(crate) fn drive(land: Land, at: Point, way: &mut Vec<Point>, now: u64, seconds: f32) -> Point {
    goes_along(at, way, seconds, |at| land.pace_of_tanks(at, now))
}

fn goes_along(
    mut at: Point,
    way: &mut Vec<Point>,
    mut seconds: f32,
    pace: impl Fn(Point) -> Option<f32>,
) -> Point {
    while let Some(next) = way.last().copied() {
        let pace = pace(at).expect("nobody sets out where they can't go");
        let distance = at.distance(next);
        let takes = distance / pace;
        if takes > seconds {
            return at.towards(next, seconds / takes);
        }
        seconds -= takes;
        at = next;
        way.pop();
    }
    at
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::HOUR;
    use crate::supply::{Good, Goods};
    use crate::terrain::tests::{a_land_at, aside, close_to, on_the_isthmus, on_the_water};
    use crate::weather::tests::before_and_in_a_storm;
    use crate::{Ground, Ice, Water};

    #[test]
    fn an_order_to_defend_reaches_a_group_that_attacks_and_waits_for_the_end_of_its_fight() {
        let place = Land::summa().setting().ground.towns[1];
        let mut group = Group::arriving(
            Land::summa(),
            50,
            0,
            Point::from(Land::summa().ground.towns[0]),
        );
        group.doing = Doing::Attacking;
        group.told = Some((10, place));
        let before = group.clone();
        group.hears(9);
        assert_eq!(group, before);
        group.fights = true;
        group.hears(10);
        assert_eq!(group.told, Some((10, place)));
        group.fights = false;
        group.hears(11);
        assert_eq!((group.told, group.aim.target), (None, place));
    }

    #[test]
    fn tanks_without_fuel_stay_where_they_are_and_men_go_on() {
        for (men, tanks, fuel, goes) in [(0, 2, 0.0, false), (0, 2, 1.0, true), (50, 2, 0.0, true)]
        {
            let at = Point::from(Land::summa().ground.towns[1]);
            let mut group = Group::arriving(Land::summa(), men, tanks, at);
            group.stores.goods[Good::Fuel] = fuel;
            group.way = vec![Point {
                north: at.north + 500.0,
                ..at
            }];
            group.doing = Doing::Attacking;
            group.go_on(0, 10.0, &mut SeededRandom::new(1));
            assert_eq!(group.at != at, goes, "{men} {fuel}");
        }
    }

    #[test]
    fn soviets_without_food_fall_sick_unless_they_fight() {
        let random = &mut SeededRandom::new(1);
        let mut left = |food: f32, fights: bool| {
            let mut group = Group::arriving(
                Land::summa(),
                200,
                0,
                Point::from(Land::summa().ground.towns[1]),
            );
            group.stores.goods[Good::Food] = food;
            group.fights = fights;
            for _ in 0..3 * 24 * 60 {
                group.lives_on_its_stores(1.0, 1.0, random);
            }
            group.men
        };
        assert_eq!((left(5_000.0, false) < 200, left(0.0, true)), (true, 200));
        // Their winter equipment lasts for two days, so the third costs them some too.
        assert!(left(0.0, false) + 10 < left(5_000.0, false));
    }

    #[test]
    fn whoever_joins_brings_their_goods_and_tanks_that_leave_take_the_fuel() {
        let at = Point::from(Land::summa().ground.towns[1]);
        let mut group = Group::arriving(Land::summa(), 50, 0, at);
        let mut others = Group::arriving(Land::summa(), 50, 2, at);
        group.is_joined_by(others.men, others.tanks, &mut others.stores);
        assert_eq!((group.men, group.tanks), (100, 2));
        assert_eq!(group.stores.goods, Goods::kept_by(100, 2));
        assert_eq!(others.stores.goods, Goods::default());
        group.aim.target = Land::summa().ground.towns[0];
        let tanks = group.sends_its_tanks_on(0).unwrap();
        assert_eq!(tanks.stores.goods, Goods::kept_by(0, 2));
        assert_eq!(group.stores.goods, Goods::kept_by(100, 0));
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        /// Whoever goes back goes on, and the attack goes on after the storm.
        #[test]
        fn a_snowstorm_stops_an_attack(
            seed: u64, men in 1..200_usize, seconds in 10.0..60.0_f32, town in 0..2_usize,
        ) {
            let land = Land::summa().in_the_winter_of(seed);
            let at = Point::from(land.ground.towns[town]);
            let goes = |doing: Doing, now: u64| {
                let mut group = Group::arriving(land, men, 0, at);
                let ahead = Point { north: at.north + 500.0, ..at };
                (group.doing, group.way) = (doing, vec![ahead]);
                group.go_on(now, seconds, &mut SeededRandom::new(seed));
                group.at != at
            };
            let [calm, storm] = before_and_in_a_storm(seed, at);
            prop_assert!(goes(Doing::Attacking, calm) && !goes(Doing::Attacking, storm));
            prop_assert!(goes(Doing::Retreating, calm) && goes(Doing::Retreating, storm));
        }

        #[test]
        fn nobody_closes_in_on_finns_in_a_snowstorm(
            seed: u64, men in 1..200_usize, metres in 1.0..1_000.0_f32, seconds in 1.0..60.0_f32,
        ) {
            let land = Land::summa().in_the_winter_of(seed);
            let at = Point::from(land.ground.towns[0]);
            let finns = Point { north: at.north + metres, ..at };
            let closes_in = |now: u64| {
                let mut group = Group::arriving(land, men, 0, at);
                group.close_in(finns, now, seconds);
                group.at.distance(finns) < at.distance(finns)
            };
            prop_assert_eq!(before_and_in_a_storm(seed, at).map(closes_in), [true, false]);
        }

        /// At 30 cm of snow everyone goes as fast as usual.
        #[test]
        fn deep_snow_hinders_tanks_less_than_men_and_little_snow_helps_them_less(
            seed: u64, at in on_the_isthmus(), hour in 0..100 * 24_u64, closes_in: bool,
        ) {
            let land = a_land_at(at).in_the_winter_of(seed);
            let (now, weather) = (hour * HOUR, land.weather(at, hour * HOUR));
            let ahead = Point { north: at.north + 1_000.0, ..at };
            let goes = |men: usize, tanks: usize, faster: f32| {
                let mut group = Group::arriving(land, men, tanks, at);
                if closes_in {
                    group.close_in(ahead, now, 60.0);
                } else {
                    (group.doing, group.way) = (Doing::Retreating, vec![ahead]);
                    group.go_on(now, 60.0, &mut SeededRandom::new(seed));
                }
                group.at.distance(at) / faster
            };
            let (men, tanks) = (goes(50, 0, 1.0), goes(0, 3, if closes_in { 1.0 } else { FASTER_ALONE }));
            let is_hindered = !matches!(land.ground.ground(at), Ground::Road | Ground::Village);
            let differ = is_hindered && (weather.snow - 30.0).abs() > 1.0;
            if closes_in && weather.is_a_storm() {
                prop_assert_eq!((men, tanks), (0.0, 0.0));
            } else if differ {
                prop_assert_eq!(tanks > men, weather.snow > 30.0, "{} and {}", tanks, men);
            } else {
                prop_assert!((tanks / men - 1.0).abs() < 0.03, "{} and {}", tanks, men);
            }
        }

        /// Ice that bears only its men is no way for a group with tanks.
        #[test]
        fn a_group_only_goes_over_ice_that_bears_all_of_it(
            seed: u64, at in on_the_water(), aside in aside(), tanks in 0..3_usize, day in 0..100_u64,
        ) {
            let land = a_land_at(at).in_the_winter_of(seed);
            let needs = if tanks > 0 { Ice::Tanks } else { Ice::Men };
            let shore = land.ground.shore(at, Frozen::OPEN);
            let mut group = Group::arriving(land, 50, tanks, shore);
            group.set_out(close_to(at, aside), day * DAY);
            let ice = land.ice(day * DAY);
            prop_assert!(group.way.iter().all(|it| land.ground.bears(*it, ice) >= needs));

            let [thick, thin] = [100.0, 20.0].map(|thick| Frozen::of([thick; Water::ALL.len()]));
            (group.at, group.way) = (at, vec![shore]);
            group.plans_again((thick, thin));
            let next = group.way.last().expect("it goes on");
            prop_assert!(land.ground.bears(*next, thin) >= needs);
            group.at = at;
            group.way.clear();
            group.plans_again((thick, thin));
            prop_assert_eq!(group.way.is_empty(), tanks == 0);
        }

        #[test]
        fn nobody_sets_out_to_attack_in_a_snowstorm(seed: u64, men in 1..200_usize) {
            let land = Land::summa().in_the_winter_of(seed);
            let at = Point::from(land.ground.towns[0]);
            let sets_out = |now: u64| {
                let mut group = Group::arriving(land, men, 0, at);
                (group.doing, group.by_night) = (Doing::Gathering(0), true);
                group.way.clear();
                group.go_on(now, 1.0, &mut SeededRandom::new(seed));
                group.doing == Doing::Attacking
            };
            prop_assert_eq!(before_and_in_a_storm(seed, at).map(sets_out), [true, false]);
        }

        #[test]
        fn frost_takes_men_who_do_not_fight(
            seed: u64, men in 0..400_usize, part in 0.0..1.0_f32, fights: bool,
        ) {
            let at = Point::from(Land::summa().ground.towns[0]);
            let mut group = Group::arriving(Land::summa(), men, 0, at);
            group.fights = fights;
            let bitten = group.is_frostbitten(part, &mut SeededRandom::new(seed));
            prop_assert_eq!(group.men + bitten, men);
            prop_assert!(!fights || bitten == 0);
            group.fights = false;
            prop_assert_eq!(group.is_frostbitten(1.0, &mut SeededRandom::new(seed)), men - bitten);
        }
    }
}
