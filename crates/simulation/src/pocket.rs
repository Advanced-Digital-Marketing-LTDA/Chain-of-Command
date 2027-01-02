//! North of Lake Ladoga every Soviet division hangs on a single road through the woods. Whoever stands on it
//! surrounds all those who have gone on, and no truck gets to them any more. They dig in where they are. Their
//! commander has them fight their way back once he thinks that they can, and those who starve give up in the end.

use crate::convoys::Transport;
use crate::day::{DAY, HOUR};
use crate::points::{Side, TAKEN_WITHIN};
use crate::sector::Sector;
use crate::soviets::Group;
use crate::tactics::Mastery;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit::Unit;
use crate::{Place, StrategicPoint};

/// Groups this close to each other are surrounded together, in metres.
const TOGETHER: f32 = 500.0;
/// When their commander decides whether they break out. Only with so many men for each Finn on the way can they.
const DECIDES_AT: u64 = 7 * HOUR;
const CAN_BREAK_OUT: f32 = 1.5;
/// Nobody may leave what he has taken. The worst leaders wait for so many days until they dare to, and the best
/// this many fewer.
const DARES_AFTER: f32 = 8.0;
const DARES_SOONER: f32 = 7.0;
/// Chance that a group without anything left gives up within an hour, under leaders nobody believes in. Under the
/// best it is this part of it.
const STARVES: f32 = 0.015;
const WELL_LED: f32 = 0.3;
/// Finns who cut a road keep this far from the enemies that they know of, and these are this much further from
/// their base, in metres.
const KEEPS_AWAY: f32 = 1_500.0;
const GONE_ON: f32 = 2_000.0;

/// Whether men who have been surrounded for so long fight their way back, if there are so many of them for each
/// Finn on the way.
fn break_out(surrounded_for: u64, for_each_finn: f32, commander: Mastery) -> bool {
    let dares_after = commander.at_best(DARES_AFTER, -DARES_SOONER);
    for_each_finn >= CAN_BREAK_OUT && surrounded_for as f32 >= dares_after * DAY as f32
}

/// Chance that surrounded men who lack this part of all that they need give up within an hour.
fn gives_up(need: f32, leaders: Mastery) -> f32 {
    STARVES * need * leaders.at_best(1.0, WELL_LED - 1.0)
}

/// The place on their road where the Finns surround the most of them: the one closest to their base among those
/// with enemies further on, but none close by.
fn place_to_cut(places: &[Place], enemies: &[Point], base: Point) -> Option<Place> {
    let away = |place: &Place| base.distance((*place).into());
    let is_open = |place: &&Place| {
        let at = Point::from(**place);
        let surrounds = |enemy: &&Point| base.distance(**enemy) > away(place) + GONE_ON;
        enemies.iter().any(|enemy| surrounds(&enemy))
            && enemies.iter().all(|enemy| enemy.distance(at) > KEEPS_AWAY)
    };
    let open = places.iter().copied().filter(|place| is_open(&place));
    open.min_by(|a, b| away(a).total_cmp(&away(b)))
}

impl Sector {
    /// How many Soviets here are surrounded now.
    pub fn surrounded(&self) -> usize {
        let groups = self.army.groups.iter().filter(|it| it.is_there());
        groups.filter(|it| it.is_surrounded()).map(Group::men).sum()
    }

    /// Whether enemies who were seen here are surrounded now.
    pub fn is_surrounded_at(&self, place: Place) -> bool {
        let mut groups = self.army.groups.iter().filter(|it| it.is_there());
        groups.any(|it| it.is_surrounded() && it.at.is_within(TOGETHER, place.into()))
    }

    /// Where the Finns can cut the road of those who have gone on past it, as far as they know.
    pub(crate) fn place_to_cut_their_road(&self, enemies: &[Point]) -> Option<Place> {
        if !self.land.is_without_a_front() {
            return None;
        }
        let first = enemies.first()?;
        let base = self.land.base_near(*first);
        let theirs = |(point, side): &(&StrategicPoint, Side)| {
            *side == Side::Soviets && Point::from(point.place).distance(base) > TAKEN_WITHIN
        };
        let places = self.known_holders().filter(theirs);
        let places: Vec<Place> = places.map(|(point, _)| point.place).collect();
        place_to_cut(&places, enemies, base)
    }

    /// Every hour each Soviet group finds out whether a way still leads to it, and does what surrounded men do.
    pub(crate) fn soviets_look_behind_them(&mut self) {
        if !self.steps.is_multiple_of(HOUR) || !self.land.is_without_a_front() {
            return;
        }
        let now = self.steps;
        let are_cut_off = self.groups_without_a_way();
        let men = |sector: &Self, which: &[usize]| -> usize {
            which.iter().map(|it| sector.army.groups[*it].men).sum()
        };
        let numbers = || 0..self.army.groups.len();
        let groups = &self.army.groups;
        let new = numbers().filter(|it| are_cut_off[*it] && !groups[*it].is_surrounded());
        // Whoever fights finds out later.
        let new: Vec<usize> = new.filter(|it| !groups[*it].fights).collect();
        let free = numbers().filter(|it| !are_cut_off[*it] && groups[*it].is_surrounded());
        let free: Vec<usize> = free.filter(|it| !groups[*it].fights).collect();
        if !new.is_empty() {
            // They went there, and whoever cuts their road came or stayed.
            let theirs = new.iter().map(|it| Who::Soviets(*it));
            let why = theirs.chain(self.who_cuts_their_road()).map(Thing::Post);
            let why = self.trace.why_all(why);
            let what = What::AreSurrounded(men(self, &new));
            let id = self.happens(Who::SovietCommander, what, why);
            self.trace.is_because(Thing::Pocket, [id]);
            let before = self.soviets_do();
            for it in new {
                self.army.groups[it].holds_out(now);
            }
            self.soviets_change(&before, &[id]);
        }
        if !free.is_empty() {
            let why = self.trace.why(Thing::Pocket);
            let what = What::AreFreeAgain(men(self, &free));
            let id = self.happens(Who::SovietCommander, what, why);
            let before = self.soviets_do();
            for it in free {
                self.army.groups[it].is_free_again(now);
            }
            self.soviets_change(&before, &[id]);
        }
        self.surrounded_men_starve();
        if now % DAY == DECIDES_AT {
            self.surrounded_men_break_out();
        }
    }

    /// The Finnish platoon closest to the base of the Soviets.
    fn who_cuts_their_road(&self) -> Option<Who> {
        let units = self.units.iter().enumerate();
        let all = units.flat_map(|(unit, it)| {
            let platoons = it.platoons().iter().enumerate();
            platoons.map(move |(platoon, it)| (Who::Platoon(unit, platoon), it))
        });
        let there = all.filter(|(_, it)| it.men > 0);
        let away = there.map(|(who, it)| (who, it.at.distance(self.land.base_near(it.at))));
        let nearest = away.min_by(|(_, a), (_, b)| a.total_cmp(b));
        nearest.map(|(who, _)| who)
    }

    /// For each group, whether neither a truck nor a sled can get to it from any of their depots.
    fn groups_without_a_way(&self) -> Vec<bool> {
        let depots = self.convoys.places_held_by(Side::Soviets, &self.holders);
        let mut enemies = self.enemies_known_to(Side::Soviets);
        enemies.extend(self.closed_to(Side::Soviets));
        // Sleds can go wherever trucks can.
        let by = (Side::Soviets, Transport::Sleds);
        let mut known: Vec<(Point, bool)> = Vec::new();
        let groups = self.army.groups.iter();
        let is_cut_off = groups.map(|group| {
            if !group.is_there() || group.is_only_tanks() {
                return false;
            }
            let near = known
                .iter()
                .find(|(at, _)| at.is_within(TOGETHER, group.at));
            if let Some((_, is_cut_off)) = near {
                return *is_cut_off;
            }
            // With nobody between them and a depot, there is no need to look for the way.
            let is_open = depots.iter().any(|depot| {
                let away = group.at.distance(*depot);
                enemies.iter().all(|enemy| enemy.distance(*depot) > away)
                    || self.is_there_a_way_for_a_truck(by, *depot, group.at)
            });
            known.push((group.at, !is_open));
            !is_open
        });
        is_cut_off.collect()
    }

    /// Hungry men without rounds give up, the sooner the less their leaders can do.
    fn surrounded_men_starve(&mut self) {
        let leaders = self.army.leaders;
        for index in 0..self.army.groups.len() {
            let group = &self.army.groups[index];
            if !group.is_there() || !group.is_surrounded() || group.fights {
                continue;
            }
            let chance = gives_up(group.is_in_need(), leaders);
            if self.random.chance(chance) {
                let why = self.trace.why(Thing::Pocket);
                let men = self.army.groups[index].surrenders();
                self.army.prisoners += men;
                self.soviets_give_up(index, men, &why);
            }
        }
    }

    fn surrounded_men_break_out(&mut self) {
        let now = self.steps;
        let groups = self.army.groups.iter().enumerate();
        let surrounded = groups.filter(|(_, it)| it.is_there() && it.is_surrounded());
        let surrounded = surrounded.filter(|(_, it)| !it.fights);
        let surrounded: Vec<(usize, u64)> = surrounded
            .filter_map(|(index, it)| Some((index, now - it.surrounded_since?)))
            .collect();
        let Some(longest) = surrounded.iter().map(|(_, since)| *since).max() else {
            return;
        };
        let men: usize = surrounded
            .iter()
            .map(|(index, _)| self.army.groups[*index].men)
            .sum();
        let finns = self.units.iter().flat_map(Unit::platoons);
        let finns = finns.filter(|it| self.any_soviet_sees(it.at));
        let finns: usize = finns.map(|it| it.men).sum();
        let for_each_finn = men as f32 / finns.max(1) as f32;
        if !break_out(longest, for_each_finn, self.army.commander.mastery) {
            return;
        }
        let why = self.trace.why(Thing::Pocket);
        let id = self.happens(Who::SovietCommander, What::BreakOut(men), why);
        let before = self.soviets_do();
        for (index, _) in surrounded {
            self.army.groups[index].breaks_out(now);
        }
        self.soviets_change(&before, &[id]);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::soviets::Doing;
    use crate::terrain::Mover;
    use crate::terrain::tests::close_to;
    use crate::trace::Happening;
    use crate::water::Frozen;
    use crate::{Ground, Land};

    fn skills() -> impl Strategy<Value = Mastery> {
        (0..=100_u8).prop_map(|it| (f32::from(it) / 100.0).into())
    }

    fn part() -> impl Strategy<Value = f32> {
        (0..=100_u8).prop_map(|it| f32::from(it) / 100.0)
    }

    fn places() -> impl Strategy<Value = Vec<Place>> {
        let place = (0..20_i32, 0..20_i32).prop_map(|(east, north)| Place {
            east: east * 1_000,
            north: north * 1_000,
        });
        prop::collection::vec(place, 0..8)
    }

    /// One of the divisions without a continuous front.
    fn in_the_north() -> impl Strategy<Value = Land> {
        let all = Land::on_the_first_day().iter().copied();
        let all: Vec<Land> = all.filter(|it| it.is_without_a_front()).collect();
        prop::sample::select(all)
    }

    /// A place close to the way from the base of the Soviets here to the first part of the line that they can
    /// walk to. Lakes cover some others.
    fn on_their_way(land: Land, along: f32, aside: (f32, f32)) -> Point {
        let way = land.front.parts.iter().find_map(|part| {
            let line = Point::from(*part);
            land.ground
                .route(land.base_near(line), line, Mover::Foot, Frozen::OPEN)
        });
        let way = way.expect("they can come here");
        close_to(way[((way.len() - 1) as f32 * along) as usize], aside)
    }

    /// Nobody is here but one Soviet group of so many men and tanks, another one that looks around, and a Finnish
    /// platoon next to that.
    fn a_sector(land: Land, [group, platoon]: [Point; 2], tanks: usize) -> Sector {
        let mut sector = Sector::at(land, 1);
        let scouts = Point {
            north: platoon.north + 100.0,
            ..platoon
        };
        sector.army.groups = vec![
            Group::arriving(land, 50, tanks, group),
            Group::arriving(land, 50, 0, land.ground.shore(scouts, Frozen::OPEN)),
        ];
        let platoons = sector.units.iter_mut().flat_map(|unit| &mut unit.platoons);
        platoons.for_each(|it| it.men = 0);
        let its = &mut sector.units[0].platoons[0];
        (its.men, its.at) = (30, platoon);
        sector.steps = 0;
        sector
    }

    fn aside() -> impl Strategy<Value = (f32, f32)> {
        (-400..400_i16, -400..400_i16).prop_map(|(a, b)| (f32::from(a), f32::from(b)))
    }

    proptest! {
        #[test]
        fn stronger_bolder_or_longer_surrounded_men_never_stay_where_others_break_out(
            days in 0..30_u64, later in 0..30_u64, strong in part(), stronger in part(),
            (one, other) in (skills(), skills()),
        ) {
            let (worse, better) = if one.percent() < other.percent() { (one, other) } else { (other, one) };
            let (few, many) = (4.0 * strong, 4.0 * (strong + stronger));
            let goes = break_out(days * DAY, few, worse);
            prop_assert!(!goes || break_out((days + later) * DAY, many, better));
            prop_assert!(few >= CAN_BREAK_OUT || !goes);
            // Nobody waits forever.
            prop_assert!(break_out(30 * DAY, CAN_BREAK_OUT + few, worse));
        }

        #[test]
        fn men_give_up_the_sooner_the_more_they_lack_and_the_worse_they_are_led(
            (need, more) in (part(), part()), (one, other) in (skills(), skills()),
        ) {
            let (worse, better) = if one.percent() < other.percent() { (one, other) } else { (other, one) };
            let most = (need + more).min(1.0);
            prop_assert!(gives_up(need, better) <= gives_up(most, worse));
            prop_assert!((0.0..=1.0).contains(&gives_up(most, worse)));
            prop_assert_eq!(gives_up(need, worse) > 0.0, need > 0.0);
            prop_assert!(need == 0.0 || one.percent() == other.percent() || gives_up(need, better) < gives_up(need, worse));
        }

        #[test]
        fn finns_cut_the_road_behind_the_enemy_where_he_is_not(
            places in places(), enemies in places(), base in places().prop_filter_map("none", |it| it.first().copied()),
        ) {
            let base = Point::from(base);
            let enemies: Vec<Point> = enemies.into_iter().map(Point::from).collect();
            let away = |at: Place| base.distance(at.into());
            let can_be = |at: Place| {
                let past = |it: &Point| base.distance(*it) > away(at) + GONE_ON;
                enemies.iter().any(past) && enemies.iter().all(|it| it.distance(at.into()) > KEEPS_AWAY)
            };
            let chosen = place_to_cut(&places, &enemies, base);
            prop_assert_eq!(chosen.is_some(), places.iter().any(|it| can_be(*it)));
            if let Some(chosen) = chosen {
                prop_assert!(places.contains(&chosen) && can_be(chosen));
                prop_assert!(places.iter().all(|it| !can_be(*it) || away(*it) >= away(chosen)));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 48, ..Default::default() })]

        /// Whoever no truck gets to any more digs in, and goes nowhere until one can.
        #[test]
        fn a_group_is_surrounded_as_long_as_finns_are_on_its_only_road(
            land in in_the_north(), along in (part(), part()), (a, b) in (aside(), aside()), fights: bool,
        ) {
            let [group, platoon] = [(along.0, a), (along.1, b)].map(|(along, aside)| on_their_way(land, along, aside));
            let mut sector = a_sector(land, [group, platoon], 0);
            sector.army.groups[0].fights = fights;
            let depots = sector.convoys.places_held_by(Side::Soviets, &sector.holders);
            let mut ways = depots.iter();
            let has_a_way = ways.any(|it| {
                let gets_there = |by| sector.is_there_a_way_for_a_truck((Side::Soviets, by), *it, group);
                Transport::ALL.into_iter().any(gets_there)
            });
            let came = sector.happens(Who::Soviets(0), What::Arrives, []);
            sector.trace.is_because(Thing::Post(Who::Soviets(0)), [came]);
            sector.soviets_look_behind_them();
            let its = &sector.army.groups[0];
            prop_assert_eq!(its.is_surrounded(), !has_a_way && !fights);
            if its.is_surrounded() {
                // It is because they came there, among other things.
                let is_known = |it: &Happening| matches!(it.what, What::AreSurrounded(_)) && it.causes.contains(&came);
                let is_told = sector.trace.all().any(|(_, it)| is_known(it));
                prop_assert!(is_told);
                prop_assert!(its.doing == Doing::Holding && its.goes_to().is_none());
                prop_assert!(!its.is_free() && !its.sets_out(DAY));
                prop_assert!(sector.surrounded() >= its.men);
                sector.units[0].platoons[0].men = 0;
                sector.steps += HOUR;
                sector.soviets_look_behind_them();
                prop_assert!(!sector.army.groups[0].is_surrounded());
                prop_assert!(sector.army.groups[0].is_free());
                prop_assert_eq!(sector.surrounded(), 0);
            }
        }

        /// Soviet trucks there keep to the roads and the open wherever Finns are about.
        #[test]
        fn no_truck_drives_around_finns_through_the_woods(
            land in in_the_north(), along in (part(), part()), (a, b) in (aside(), aside()),
            by in prop::sample::select(Transport::ALL.to_vec()),
        ) {
            let [group, platoon] = [(along.0, a), (along.1, b)].map(|(along, aside)| on_their_way(land, along, aside));
            let sector = a_sector(land, [group, platoon], 0);
            let depot = sector.convoys.places_held_by(Side::Soviets, &sector.holders)[0];
            for at in sector.way_for_a_truck((Side::Soviets, by), depot, group).unwrap_or_default() {
                let is_at_an_end = at.is_within(1_500.0, group) || at.is_within(1_500.0, depot);
                if matches!(land.ground.ground(at), Ground::Woods | Ground::Swamp) && !is_at_an_end {
                    prop_assert!(!at.is_within(1_900.0, platoon));
                }
            }
        }

        #[test]
        fn whoever_breaks_out_goes_back_to_his_base_with_the_tanks_that_still_drive(
            land in in_the_north(), along in part(), tanks in 0..4_usize, has_fuel: bool,
        ) {
            let at = on_their_way(land, along, (0.0, 0.0));
            let mut group = Group::arriving(land, 50, tanks, at);
            if !has_fuel {
                group.stores.goods = crate::supply::Goods::default();
            }
            group.holds_out(0);
            prop_assert_eq!(group.tanks, tanks);
            group.breaks_out(DAY);
            prop_assert_eq!(group.tanks, if has_fuel { tanks } else { 0 });
            prop_assert_eq!(group.men, 50);
            let base = land.base_near(at);
            prop_assert!(group.aim.target == base.into() && group.attacks());
        }

        /// They die of hunger or give up, but nobody vanishes.
        #[test]
        fn only_starving_men_who_are_surrounded_give_up(
            land in in_the_north(), hours in 1..200_u64, is_surrounded: bool, has_food: bool, seed: u64,
        ) {
            let at = on_their_way(land, 0.5, (0.0, 0.0));
            let mut sector = a_sector(land, [at, at], 0);
            sector.random = crate::SeededRandom::new(seed);
            sector.army.groups.truncate(1);
            let group = &mut sector.army.groups[0];
            if is_surrounded {
                group.holds_out(0);
            }
            if !has_food {
                group.stores = group.stores.none_left();
                group.stores.last(3.0 * 24.0 * 60.0, 50, 0, 1.0);
            }
            for _ in 0..hours {
                sector.surrounded_men_starve();
            }
            prop_assert_eq!(sector.army.groups[0].men + sector.army.prisoners, 50);
            prop_assert!(sector.army.prisoners == 0 || is_surrounded && !has_food);
        }
    }

    #[test]
    fn on_the_isthmus_nobody_is_surrounded() {
        for land in Land::on_the_first_day()
            .iter()
            .filter(|it| !it.is_without_a_front())
        {
            let parts = &land.front.parts;
            let line = Point::from(parts[parts.len() / 2]);
            let at = land.ground.shore(line, Frozen::OPEN);
            let mut sector = a_sector(*land, [at, at], 0);
            sector.soviets_look_behind_them();
            assert_eq!(sector.surrounded(), 0);
        }
    }
}
