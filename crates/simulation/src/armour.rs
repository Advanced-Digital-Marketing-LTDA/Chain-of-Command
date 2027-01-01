//! Tanks against tanks, and the Finnish tank companies that higher Posts lend to a Division General. In the
//! field a tank fires at enemy tanks before anything else, whether anyone watches or not.

use serde::{Deserialize, Serialize};

use crate::day::DAY;
use crate::dispatches::Conditions;
use crate::heavy_fire::{FarShell, shells_in_a_piece, takes_longer};
use crate::jobs::Craft;
use crate::links::runner_takes;
use crate::sector::Sector;
use crate::soviets::{FASTER_ALONE, drive};
use crate::tank::{CANNON_MISSES_BY, Model};
use crate::tank_gun::{AGAINST_ANY_TANK, stops_at};
use crate::terrain::{Mover, Point};
use crate::trace::{EventId, Move, Shape, Thing, What, Who};
use crate::unit_battle::hits;
use crate::{Carrier, Dispatches, PLATOONS, Place, SeededRandom, Side, Task};

/// Finnish tanks that move and fight as one, under the Orders of the Division General.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TankCompany {
    pub(crate) tanks: usize,
    pub(crate) at: Point,
    /// The rest of the way, with the next point last.
    pub(crate) way: Vec<Point>,
    pub(crate) dispatches: Dispatches,
}

/// The chance for each tank to break down on a kilometre of a march. The tanks of the time went a few
/// hundred kilometres between repairs, and half of all that the Soviets lost in this war broke down.
const BREAKS_DOWN_ON_A_KM: f32 = 0.003;

impl TankCompany {
    pub fn tanks(&self) -> usize {
        self.tanks
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    /// Every Order to it.
    pub fn dispatches(&self) -> &Dispatches {
        &self.dispatches
    }

    /// It goes on with the Order that counts.
    pub(crate) fn begins_a_day(&mut self, now: u64) {
        self.dispatches.puts_away(now.saturating_sub(DAY), now);
    }

    /// Whoever goes back doesn't stop to fight.
    fn goes_back(&self, now: u64) -> bool {
        matches!(self.dispatches.order(now).task, Task::WithdrawTo(_))
    }
}

/// Those who fire at tanks, and what has become of the tanks.
struct Volley {
    at: Who,
    stopped: usize,
    fired: EventId,
}

/// How many of these tanks break down on so many metres of a march.
fn break_down(tanks: usize, driven: f32, random: &mut SeededRandom) -> usize {
    if tanks == 0 || driven <= 0.0 {
        return 0;
    }
    hits(tanks as f32, driven / 1_000.0 * BREAKS_DOWN_ON_A_KM, random)
}

impl Sector {
    /// The Finnish tank companies that the Division General has been lent.
    pub fn tank_companies(&self) -> &[TankCompany] {
        &self.tank_companies
    }

    /// A higher Post lends the Division General this many tanks, which are here from now on. Returns the
    /// number of their company.
    pub fn is_lent_tanks(&mut self, tanks: usize, at: Place) -> usize {
        let company = self.tank_companies.len();
        let seed = self.random.next_u64();
        self.tank_companies.push(TankCompany {
            tanks,
            at: at.into(),
            way: Vec::new(),
            dispatches: Dispatches::new(self.land, seed, Task::Defend(at), tanks),
        });
        let who = Who::Tanks(company);
        let because = self.trace.why(Thing::Day);
        let id = self.happens(who, What::Arrives, because);
        self.trace.is_because(Thing::Post(who), [id]);
        self.tank_company_fares(company, &[id]);
        company
    }

    /// The higher Post wants them back. Returns how many are left.
    pub fn gives_tanks_back(&mut self, company: usize) -> usize {
        let its = &mut self.tank_companies[company];
        let tanks = std::mem::take(&mut its.tanks);
        its.way.clear();
        let what = What::Moves(Move::Leaves, its.place());
        let because = self.trace.why(Thing::Day);
        let id = self.happens(Who::Tanks(company), what, because);
        self.tank_company_fares(company, &[id]);
        tanks
    }

    fn tank_company_fares(&mut self, company: usize, because: &[EventId]) {
        let shape = Shape {
            tanks: self.tank_companies[company].tanks,
            ..Shape::default()
        };
        let because = because.iter().copied();
        self.trace
            .fares(self.steps, Who::Tanks(company), shape, because);
    }

    pub(crate) fn tank_company_loses(&mut self, company: usize, lost: usize, because: &[EventId]) {
        let its = &mut self.tank_companies[company];
        its.tanks -= lost.min(its.tanks);
        self.tank_company_fares(company, because);
    }

    /// Its number among all Finns, after every platoon.
    pub(crate) fn number_of_tanks(&self, company: usize) -> usize {
        self.units().len() * PLATOONS + company
    }

    /// Which tank company has this number among all Finns, if one does.
    pub(crate) fn tanks_by_number(&self, number: usize) -> Option<usize> {
        number.checked_sub(self.units().len() * PLATOONS)
    }

    /// Whether these can carry out this Order at all: they are still there, and tanks can drive to the place.
    pub(crate) fn tanks_can(&self, company: usize, task: Task) -> bool {
        let its = &self.tank_companies[company];
        let goes = matches!(
            task,
            Task::Attack(_) | Task::Defend(_) | Task::WithdrawTo(_)
        );
        let to = task.place().filter(|_| goes && its.tanks > 0);
        to.is_some_and(|to| self.way_for_tanks(its.at, to.into()).is_some())
    }

    fn way_for_tanks(&self, from: Point, to: Point) -> Option<Vec<Point>> {
        self.land
            .ground
            .route(from, to, Mover::Tanks, self.land.ice(self.steps))
    }

    /// The Staff passes this on, and then a runner takes it there.
    pub(crate) fn orders_tanks(&mut self, company: usize, task: Task) {
        let slows = self.general_mastery().slows_the_staff();
        let dispatches = &mut self.tank_companies[company].dispatches;
        dispatches.give(task, self.steps, slows);
        let id = self.decides(Who::General, What::Orders(Who::Tanks(company), task));
        self.tank_companies[company].dispatches.newest_order_is(id);
    }

    /// Orders leave Headquarters and arrive. Those that arrive are carried out.
    pub(crate) fn tanks_receive(&mut self) {
        let now = self.steps;
        for company in 0..self.tank_companies.len() {
            let its = &mut self.tank_companies[company];
            if !its.dispatches.orders_move(now) {
                continue;
            }
            let away = its.at.distance(self.land.ground.headquarters.into());
            its.dispatches.move_orders(Conditions {
                now,
                carrier: Carrier::Runner,
                trip: runner_takes(away),
                shelling: false,
                attack: false,
                care: 1.0,
                on_the_radio: Craft::TRAINED,
            });
            self.tank_orders_have_moved(company);
        }
    }

    fn tank_orders_have_moved(&mut self, company: usize) {
        let (now, who) = (self.steps, Who::Tanks(company));
        for number in 0..self.tank_companies[company].dispatches.orders().len() {
            let its = &self.tank_companies[company];
            let order = its.dispatches.orders()[number];
            if order.leaves_at == now && order.arrives_at.is_none() {
                self.happens(who, What::OrderIsLost(order.task), order.event);
            } else if order.arrives_at == Some(now) {
                // One that was overtaken by a newer one changes nothing.
                let counts = its.dispatches.order(now) == order;
                let id = self.happens(who, What::OrderArrives(order.task), order.event);
                self.tank_companies[company].dispatches.order_is(number, id);
                if counts {
                    self.trace.is_because(Thing::Post(who), [id]);
                    self.tanks_set_out(company, order.task);
                }
            }
        }
    }

    fn tanks_set_out(&mut self, company: usize, task: Task) {
        let from = self.tank_companies[company].at;
        let to = task.place().expect("tanks are only sent to places");
        if let Some(mut way) = self.way_for_tanks(from, to.into()) {
            way.reverse();
            self.tank_companies[company].way = way;
        }
    }

    /// They drive as fast as Soviet tanks do without infantry. Enemy tanks stop those who don't go back.
    /// Nobody else does.
    pub(crate) fn move_the_tank_companies(&mut self, seconds: f32) {
        for company in 0..self.tank_companies.len() {
            let its = &self.tank_companies[company];
            if its.tanks == 0 || its.way.is_empty() {
                continue;
            }
            if !its.goes_back(self.steps) && self.enemy_tanks_in_sight(company).next().is_some() {
                continue;
            }
            let seconds = seconds * FASTER_ALONE * self.holders.haste(Side::Finns, its.at);
            let its = &mut self.tank_companies[company];
            let from = its.at;
            its.at = drive(self.land, its.at, &mut its.way, self.steps, seconds);
            let driven = from.distance(its.at);
            self.finnish_tanks_break_down(company, driven);
        }
    }

    fn finnish_tanks_break_down(&mut self, company: usize, driven: f32) {
        let tanks = self.tank_companies[company].tanks;
        let broken = break_down(tanks, driven, &mut self.random);
        if broken > 0 {
            let because = self.trace.why(Thing::Post(Who::Tanks(company)));
            let id = self.happens(Who::Tanks(company), What::TanksBreakDown(broken), because);
            self.tank_company_loses(company, broken, &[id]);
        }
    }

    /// Tanks of this group that break down on this many metres go back to where the others wait, and come
    /// again with a new group once they are repaired.
    pub(crate) fn soviet_tanks_break_down(&mut self, group: usize, driven: f32) {
        let its = &mut self.army.groups[group];
        let broken = break_down(its.tanks, driven, &mut self.random);
        if broken > 0 {
            its.tanks -= broken;
            self.army.tanks_behind += broken;
            let because = self.trace.why(Thing::Post(Who::Soviets(group)));
            let id = self.happens(Who::Soviets(group), What::TanksBreakDown(broken), because);
            self.group_fares(group, &[id]);
        }
    }

    /// The Soviets with tanks whom this company can see, and how far away they are.
    fn enemy_tanks_in_sight(&self, company: usize) -> impl Iterator<Item = (usize, f32)> {
        let at = self.tank_companies[company].at;
        let groups = self.army.groups.iter().enumerate();
        let there = groups.filter(|(_, group)| group.is_there() && group.tanks > 0);
        let there = there.map(move |(index, group)| (index, group.at.distance(at)));
        there.filter(|(_, away)| *away <= self.shells_see())
    }

    /// The nearest of them who are in no fight man by man.
    fn soviet_tanks_before(&self, company: usize) -> Option<usize> {
        let met = self.fought_by_hand();
        let free = self.enemy_tanks_in_sight(company);
        let free = free.filter(|(group, _)| !met.contains(group));
        free.min_by(|a, b| a.1.total_cmp(&b.1)).map(|it| it.0)
    }

    /// The nearest Finnish tanks that the tanks of this group can see.
    pub(crate) fn finnish_tanks_before(&self, group: usize) -> Option<usize> {
        let at = self.army.groups[group].at;
        let away = |company: &usize| self.tank_companies[*company].at.distance(at);
        let there = (0..self.tank_companies.len()).filter(|it| self.tank_companies[*it].tanks > 0);
        there
            .filter(|company| away(company) <= self.shells_see())
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Whether both of these are real, so that they fight each other man by man.
    fn are_both_real(&self, company: usize, group: usize) -> bool {
        let company = (Side::Finns, self.number_of_tanks(company));
        self.real.contains(&company) && self.real.contains(&(Side::Soviets, group))
    }

    /// Whether this company is real and sees Soviets who are real too, so that it fires at them man by man.
    fn sees_real_soviets(&self, company: usize) -> bool {
        let is_real = |who| self.real.contains(&who);
        let at = self.tank_companies[company].at;
        let met = self.fought_by_hand();
        let mut groups = self.army.groups.iter().enumerate();
        is_real((Side::Finns, self.number_of_tanks(company)))
            && groups.any(|(index, group)| {
                let is_there = group.is_there() && group.men > 0;
                let is_met = met.contains(&index) || is_real((Side::Soviets, index));
                is_there && is_met && group.at.distance(at) <= self.shells_see()
            })
    }

    /// Tanks of both sides fire at each other at the same time.
    pub(crate) fn tanks_fight_tanks(&mut self) {
        if self.tank_companies.iter().all(|it| it.tanks == 0) {
            return;
        }
        let met = self.fought_by_hand();
        let mut volleys = Vec::new();
        for company in 0..self.tank_companies.len() {
            let its = &self.tank_companies[company];
            let (tanks, from) = (its.tanks, its.at);
            let target = (tanks > 0).then(|| self.soviet_tanks_before(company));
            if let Some(group) = target.flatten()
                && !self.are_both_real(company, group)
            {
                let to = self.army.groups[group].at;
                let sides = (Who::Tanks(company), Who::Soviets(group));
                volleys.extend(self.fire_at_tanks(sides, tanks, (from, to), AGAINST_ANY_TANK));
            }
        }
        for group in 0..self.army.groups.len() {
            let its = &self.army.groups[group];
            if !its.is_there() || its.tanks == 0 || met.contains(&group) {
                continue;
            }
            let (tanks, from) = (its.tanks, its.at);
            if let Some(company) = self.finnish_tanks_before(group)
                && !self.are_both_real(company, group)
            {
                let to = self.tank_companies[company].at;
                let sides = (Who::Soviets(group), Who::Tanks(company));
                let left = Model::Vickers.lets_through();
                volleys.extend(self.fire_at_tanks(sides, tanks, (from, to), left));
            }
        }
        for volley in volleys {
            let Volley { stopped, fired, .. } = volley;
            match volley.at {
                Who::Tanks(company) => self.tank_company_loses(company, stopped, &[fired]),
                Who::Soviets(group) if stopped > 0 => {
                    for _ in 0..stopped.min(self.army.groups[group].tanks) {
                        self.loses_a_tank(group);
                    }
                    self.group_fares(group, &[fired]);
                }
                _ => {}
            }
        }
    }

    /// These tanks fire for one piece, if any of them is ready.
    fn fire_at_tanks(
        &mut self,
        (by, at): (Who, Who),
        tanks: usize,
        (from, to): (Point, Point),
        left: f32,
    ) -> Option<Volley> {
        let away = from.distance(to);
        let fires = shells_in_a_piece() / takes_longer(away);
        let shells = hits(tanks as f32, fires, &mut self.random);
        if shells == 0 {
            return None;
        }
        let fired = self.tanks_fire(by, at);
        self.far_shells.extend((0..shells).map(|_| FarShell {
            from,
            to,
            bursts: None,
            fired,
        }));
        let stopped = hits(shells as f32, stops_at(away) * left, &mut self.random);
        Some(Volley { at, stopped, fired })
    }

    /// Tanks of one side fire at tanks of the other, because of where both are.
    pub(crate) fn tanks_fire(&mut self, by: Who, at: Who) -> EventId {
        let because = self.trace.why_all([by, at].map(Thing::Post));
        self.happens(by, What::TanksFireAt(at), because)
    }

    /// Without enemy tanks in sight they shell the nearest Soviets whom someone sees.
    pub(crate) fn tank_companies_shell_infantry(&mut self) {
        for company in 0..self.tank_companies.len() {
            let its = &self.tank_companies[company];
            let (tanks, from) = (its.tanks, its.at);
            let fires_by_itself = self.sees_real_soviets(company);
            if tanks == 0 || fires_by_itself || self.soviet_tanks_before(company).is_some() {
                continue;
            }
            let shells = hits(tanks as f32, shells_in_a_piece(), &mut self.random);
            for _ in 0..shells {
                let misses = (CANNON_MISSES_BY, Model::Vickers.throws());
                if !self.gun_shells_infantry(from, misses, Who::Tanks(company)) {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use crate::Land;
    use crate::heavy_fire::FURTHEST_SHELL;

    use super::*;
    use crate::Ground;
    use crate::day::{HOUR, NOON};
    use crate::platoon::Attackers;
    use crate::soviets::{Doing, Group};
    use crate::tactics::FinnishDrill;
    use crate::terrain::tests::on_the_isthmus;
    use crate::war::steps_in;

    /// A sector with nothing but these tanks: Finns behind Summa, and Soviets this far south of them.
    fn duel(seed: u64, now: u64, finns: usize, soviets: usize, metres: f32) -> Sector {
        let mut sector = Sector::new(seed);
        sector.steps = now;
        for platoon in sector.units.iter_mut().flat_map(|unit| &mut unit.platoons) {
            platoon.men = 0;
        }
        let at = Point::from(sector.land.ground.headquarters);
        sector.is_lent_tanks(finns, at.into());
        let at = sector.tank_companies[0].at;
        let south = Point {
            north: at.north - metres,
            ..at
        };
        sector.army.groups = vec![Group::arriving(sector.land, 0, soviets, south)];
        // From here on the trace knows these Soviets.
        sector.group_fares(0, &[]);
        sector
    }

    /// How many Finnish and Soviet tanks are left after they have fired for this long.
    fn left(mut sector: Sector, pieces: usize) -> (usize, usize) {
        (0..pieces).for_each(|_| sector.tanks_fight_tanks());
        (sector.tank_companies[0].tanks, sector.army.groups[0].tanks)
    }

    fn time_of_day() -> impl Strategy<Value = u64> {
        prop::sample::select(vec![0, NOON])
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..Default::default() })]

        /// At 30 cm of snow everyone goes as fast as usual.
        #[test]
        fn deep_snow_hinders_our_tanks_less_than_men(
            seed: u64, at in on_the_isthmus(), hour in 0..100 * 24_u64,
        ) {
            let land = Land::isthmus()[0].in_the_winter_of(seed);
            let mut sector = Sector::at(land, 1);
            sector.steps = hour * HOUR;
            sector.army.groups.clear();
            let number = sector.is_lent_tanks(1, at.into());
            let company = &mut sector.tank_companies[number];
            (company.at, company.way) = (at, vec![Point { north: at.north + 1_000.0, ..at }]);
            sector.move_the_tank_companies(60.0);
            let driven = sector.tank_companies[number].at.distance(at);
            let of_men = land.pace(at, Mover::Foot, sector.steps).expect("it is on the shore");
            let men = 60.0 * FASTER_ALONE * sector.holders.haste(Side::Finns, at) * of_men;
            let snow = land.weather(at, sector.steps).snow;
            let is_hindered = !matches!(land.ground.ground(at), Ground::Road | Ground::Village);
            if is_hindered && (snow - 30.0).abs() > 1.0 {
                prop_assert_eq!(driven > men, snow > 30.0, "{} and {}", driven, men);
            } else {
                prop_assert!((driven / men - 1.0).abs() < 0.03, "{} and {}", driven, men);
            }
        }

        #[test]
        fn tanks_of_both_sides_stop_each_other_as_far_as_they_see(
            seed: u64,
            now in time_of_day(),
            metres in 1.0..1_500.0_f32,
        ) {
            const EACH: usize = 3_000;
            let (finns, soviets) = left(duel(seed, now, EACH, EACH, metres), 4);
            let see = Land::summa().sight(now).of(FURTHEST_SHELL);
            // At the very end of its range a round stops nothing.
            prop_assume!((metres - see).abs() > 50.0);
            prop_assert_eq!(finns < EACH, metres < see);
            prop_assert_eq!(soviets < EACH, metres < see);
        }

        #[test]
        fn the_nearer_and_the_more_they_are_the_more_tanks_they_stop(
            seed: u64,
            metres in 1.0..600.0_f32,
            further in 200.0..400.0_f32,
            tanks in 10_000..30_000_usize,
        ) {
            const TARGETS: usize = 100_000;
            let stopped = |tanks, metres| {
                let by_finns = left(duel(seed, NOON, tanks, TARGETS, metres), 4).1;
                let by_soviets = left(duel(seed, NOON, TARGETS, tanks, metres), 4).0;
                [by_finns, by_soviets].map(|left| TARGETS - left)
            };
            let some = stopped(tanks, metres);
            let away = stopped(tanks, metres + further);
            let more = stopped(3 * tanks, metres);
            for side in 0..2 {
                prop_assert!(away[side] < some[side], "{:?} {:?}", some, away);
                prop_assert!(some[side] < more[side], "{:?} {:?}", some, more);
            }
        }

        #[test]
        fn nobody_loses_more_tanks_than_there_were_and_every_loss_is_told(
            seed: u64,
            finns in 0..30_usize,
            soviets in 0..30_usize,
            metres in 1.0..300.0_f32,
        ) {
            let mut sector = duel(seed, NOON, finns, soviets, metres);
            let tanks = |sector: &Sector| {
                [sector.tank_companies[0].tanks, sector.army.groups[0].tanks]
            };
            let told = |sector: &Sector, who: Who| -> i32 {
                let all = sector.trace.all().filter(|(_, event)| event.who == who);
                all.map(|(_, event)| match event.what {
                    What::Fares { tanks, .. } => tanks,
                    _ => 0,
                })
                .sum()
            };
            let all_told = |sector: &Sector| {
                [Who::Tanks(0), Who::Soviets(0)].map(|who| told(sector, who))
            };
            let (at_first, first_told) = (tanks(&sector), all_told(&sector));
            let mut before = at_first;
            for _ in 0..400 {
                sector.tanks_fight_tanks();
                let now = tanks(&sector);
                prop_assert!(now[0] <= before[0] && now[1] <= before[1]);
                // Once one side has no tanks left, nobody loses any more.
                prop_assert!(!before.contains(&0) || now == before);
                before = now;
            }
            for (side, told) in all_told(&sector).into_iter().enumerate() {
                let lost = at_first[side] - before[side];
                prop_assert_eq!(first_told[side] - told, i32::try_from(lost).unwrap());
            }
        }

        #[test]
        fn tanks_go_only_once_the_order_is_there_and_only_enemy_tanks_stop_them(
            seed: u64,
            east in 2_500..3_500_i32,
            north in 2_600..3_400_i32,
            is_met: bool,
            goes_back: bool,
            is_fought_by_hand: bool,
        ) {
            let mut sector = duel(seed, NOON, 10, 0, 300.0);
            if is_fought_by_hand {
                let platoon = &mut sector.units[0].platoons[0];
                platoon.by_hand = true;
                let soviets = Attackers::new(100, 5);
                let random = &mut SeededRandom::new(seed);
                platoon.is_attacked_by(0, soviets, 0, false, FinnishDrill::default(), random);
            }
            // Soviet infantry is there in any case, and doesn't matter.
            sector.army.groups[0].men = 100;
            sector.army.groups[0].tanks = if is_met { 5 } else { 0 };
            let to = Place { east, north };
            let task = if goes_back { Task::WithdrawTo(to) } else { Task::Attack(to) };
            let from = sector.tank_companies[0].at;
            prop_assume!(from.distance(to.into()) > 300.0 && sector.tanks_can(0, task));
            sector.orders_tanks(0, task);
            let mut arrived = None;
            let mut left = 0;
            for _ in 0..steps_in(3 * 60 * 60) {
                sector.steps += 1;
                sector.tanks_receive();
                sector.move_the_tank_companies(1.0 / steps_in(1) as f32);
                let order = *sector.tank_companies[0].dispatches.orders().last().unwrap();
                if arrived.is_none() {
                    let is_there = order.arrives_at.is_some_and(|at| at <= sector.steps);
                    if is_there {
                        prop_assert!(order.leaves_at > order.written_at);
                        prop_assert!(sector.steps >= order.leaves_at);
                        arrived = Some(sector.steps);
                    } else {
                        prop_assert_eq!(sector.tank_companies[0].at, from);
                    }
                }
                left = sector.tank_companies[0].way.len();
                if arrived.is_some() && left == 0 {
                    break;
                }
            }
            let is_lost = arrived.is_none();
            let at = sector.tank_companies[0].at;
            if is_lost || is_met && !goes_back {
                prop_assert_eq!(at, from);
            } else {
                prop_assert_eq!(left, 0);
                prop_assert!(at.distance(to.into()) < 60.0, "{:?} {:?}", at, to);
            }
        }

        #[test]
        fn tanks_shell_infantry_only_while_they_see_no_enemy_tank(
            seed: u64,
            tanks in 1..20_usize,
            metres in 50.0..400.0_f32,
        ) {
            let shells = |soviets, (tanks_are_real, men_are_real): (bool, bool)| {
                let mut sector = duel(seed, NOON, 200, 0, metres);
                let men = Group::arriving(sector.land, 100, 0, sector.army.groups[0].at);
                sector.army.groups[0].tanks = soviets;
                let mut gone = men.clone();
                gone.doing = Doing::Gone;
                sector.army.groups.extend([men, gone]);
                // Someone has to see them.
                let at = sector.tank_companies[0].at;
                let platoon = &mut sector.units[0].platoons[0];
                (platoon.men, platoon.at) = (40, at);
                let real = [
                    (tanks_are_real, (Side::Finns, sector.number_of_tanks(0))),
                    (men_are_real, (Side::Soviets, 1)),
                    // Nobody fires at those who have left, nor at tanks as if they were infantry.
                    (true, (Side::Soviets, 0)),
                    (true, (Side::Soviets, 2)),
                ];
                sector.real = real.iter().filter(|(is_real, _)| *is_real).map(|(_, who)| *who).collect();
                for _ in 0..20 {
                    sector.tank_companies_shell_infantry();
                }
                100 - sector.army.groups[1].men
            };
            // Where both are real, the tanks fire man by man instead.
            for real in [(false, false), (true, false), (false, true), (true, true)] {
                prop_assert_eq!(shells(0, real) > 0, real != (true, true));
                prop_assert_eq!(shells(tanks, real), 0);
            }
        }

        #[test]
        fn whatever_is_lent_can_be_given_back_once(
            seed: u64,
            companies in prop::collection::vec(0..20_usize, 1..4),
        ) {
            let mut sector = Sector::new(seed);
            let at = sector.land.ground.headquarters;
            prop_assert!(sector.tank_companies().is_empty());
            for (number, tanks) in companies.iter().enumerate() {
                prop_assert_eq!(sector.is_lent_tanks(*tanks, at), number);
                let all = sector.number_of_tanks(number);
                prop_assert_eq!(sector.tanks_by_number(all), Some(number));
                prop_assert_eq!(sector.tanks_by_number(all - number - 1), None);
            }
            for (number, tanks) in companies.iter().enumerate() {
                prop_assert_eq!(sector.gives_tanks_back(number), *tanks);
                prop_assert_eq!(sector.gives_tanks_back(number), 0);
                prop_assert!(!sector.tanks_can(number, Task::Defend(at)));
            }
        }
    }

    proptest! {
        #[test]
        fn the_more_and_the_further_tanks_drive_the_more_of_them_break_down(
            seed: u64, tanks in 0..200_usize, metres in 0.0f32..50_000.0,
        ) {
            const OFTEN: usize = 400;
            let broken = |tanks: usize, metres: f32| {
                let random = &mut SeededRandom::new(seed);
                let each = (0..OFTEN).map(|_| break_down(tanks, metres, random));
                let each: Vec<usize> = each.collect();
                assert!(each.iter().all(|broken| *broken <= tanks));
                each.into_iter().sum::<usize>()
            };
            prop_assert_eq!(broken(tanks, 0.0), 0);
            prop_assert_eq!(broken(0, metres), 0);
            let some = broken(tanks + 100, metres + 5_000.0);
            prop_assert!(some > 0);
            prop_assert!(broken(3 * (tanks + 100), metres + 5_000.0) > some);
            prop_assert!(broken(tanks + 100, 3.0 * (metres + 5_000.0)) > some);
        }

        #[test]
        fn a_soviet_tank_that_breaks_down_waits_to_come_again_and_a_finnish_one_is_lost(
            seed: u64, tanks in 0..200_usize, metres in 0.0f32..400_000.0,
        ) {
            let mut sector = duel(seed, NOON, tanks, tanks, 100.0);
            let behind = sector.army.tanks_behind;
            sector.soviet_tanks_break_down(0, metres);
            sector.finnish_tanks_break_down(0, metres);
            let told = |sector: &Sector, who: Who| -> usize {
                let all = sector.trace.all().filter(|(_, event)| event.who == who);
                all.map(|(_, event)| match event.what {
                    What::TanksBreakDown(broken) => broken,
                    _ => 0,
                })
                .sum()
            };
            let (finns, soviets) = (sector.tank_companies[0].tanks, sector.army.groups[0].tanks);
            prop_assert_eq!(soviets + told(&sector, Who::Soviets(0)), tanks);
            prop_assert_eq!(sector.army.tanks_behind - behind, tanks - soviets);
            prop_assert_eq!(finns + told(&sector, Who::Tanks(0)), tanks);
        }
    }
}
