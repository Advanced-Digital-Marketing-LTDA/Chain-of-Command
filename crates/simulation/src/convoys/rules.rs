//! The rules of the trucks, sleds and depots, each on its own.

use proptest::prelude::*;
use proptest::sample::{Index, select};

use super::*;
use crate::Priority::*;
use crate::trace::What;

const SIDES: [Side; 2] = [Side::Finns, Side::Soviets];

/// How much there is of something, in quarters.
fn quarters() -> impl Strategy<Value = f32> {
    (0..=4_u8).prop_map(|it| f32::from(it) / 4.0)
}

fn goods() -> impl Strategy<Value = Goods> {
    prop::array::uniform5((0..=8_000_u16).prop_map(|it| f32::from(it) / 4.0)).prop_map(|all| {
        let mut goods = Goods::default();
        for (good, kg) in Good::ALL.into_iter().zip(all) {
            goods[good] = kg;
        }
        goods
    })
}

fn side() -> impl Strategy<Value = Side> {
    select(&SIDES[..])
}

fn transport() -> impl Strategy<Value = Transport> {
    select(&Transport::ALL[..])
}

/// The pilot's sector, or any part of the Isthmus.
fn land() -> impl Strategy<Value = Land> {
    prop_oneof![Just(Land::summa()), select(Land::on_the_first_day())]
}

/// A sector without any Soviets.
fn quiet(land: Land, seed: u64) -> Sector {
    let mut sector = Sector::at(land, seed);
    sector.army.groups.clear();
    sector
}

fn is_about(one: f32, other: f32) -> bool {
    (one - other).abs() <= 1.0 + 1e-4 * one.abs().max(other.abs())
}

fn are_about(one: Goods, other: Goods) -> bool {
    Good::ALL
        .into_iter()
        .all(|good| is_about(one[good], other[good]))
}

fn all_of(goods: impl Iterator<Item = Goods>) -> Goods {
    goods.fold(Goods::default(), Goods::plus)
}

fn in_the_depots(sector: &Sector, side: Side) -> Goods {
    let own = sector.convoys.depots.iter().filter(|it| it.side == side);
    all_of(own.map(|it| it.goods))
}

fn trucks_of(sector: &Sector, side: Side) -> Vec<Truck> {
    let own = sector.convoys.trucks.iter().filter(|it| it.side == side);
    own.cloned().collect()
}

/// This company has this part of what it keeps, and the Staff knows it.
fn has_left(sector: &mut Sector, unit: usize, part: f32) {
    let company = &mut sector.units[unit];
    company.stores.goods = Goods::kept_by(company.standing(), 0).times(part);
    company.everyone_knows_what_it_has();
}

/// These Strategic Points change hands. Returns whether each of them belongs to someone else now.
fn are_taken(sector: &mut Sector, taken: &[bool]) {
    let points = sector
        .land
        .setting()
        .points
        .iter()
        .zip(taken.iter().cycle());
    let taken: Vec<(Point, Side)> = points
        .filter(|(_, is_taken)| **is_taken)
        .map(|(point, _)| (point.place.into(), point.belongs_to))
        .collect();
    sector
        .holders
        .change(|side, at, _| taken.iter().any(|(it, own)| *it == at && *own != side));
}

proptest! {
    /// A truck takes the same part of everything, as much as it can carry, and leaves nothing behind that
    /// still fits.
    #[test]
    fn a_truck_takes_as_much_as_it_can_carry(goods in goods(), men in 0..200_usize) {
        let (takes, ride) = fits(goods, men);
        let all = goods.weight() + men as f32 * A_MAN_WEIGHS;
        let load = takes.weight() + ride as f32 * A_MAN_WEIGHS;
        prop_assert!(load <= CARRIES + 0.1);
        if all <= CARRIES {
            prop_assert_eq!((takes, ride), (goods, men));
        } else {
            prop_assert!(load > CARRIES - A_MAN_WEIGHS - 0.1);
            prop_assert!(are_about(takes.times(all / CARRIES), goods));
        }
    }

    /// Someone is as short as they are of what they lack most, if the depot has any of it.
    #[test]
    fn a_shortage_is_that_of_what_is_lacked_most(
        wants in prop::array::uniform5(quarters()), kept in goods(), has in prop::array::uniform5(any::<bool>()),
        men in 0..=PLATOONS * PLATOON, waiting in 0..3_usize,
    ) {
        let mut need = Need {
            to: To::Guns, at: Point { east: 0.0, north: 0.0 }, wants: Goods::default(), kept, men,
            priority: Normal,
        };
        let mut depot = Depot {
            at: need.at, side: Side::Finns, goods: Goods::default(), men: waiting, lent: None,
        };
        let mut lacks = vec![0.0];
        if waiting > 0 {
            lacks.push(men as f32 / (PLATOONS * PLATOON) as f32);
        }
        for (index, good) in Good::ALL.into_iter().enumerate() {
            need.wants[good] = wants[index] * kept[good];
            depot.goods[good] = f32::from(u8::from(has[index]));
            if has[index] && kept[good] > 0.0 {
                lacks.push(wants[index]);
            }
        }
        let short = need.shortage(&depot);
        prop_assert!((0.0..=1.0).contains(&short));
        prop_assert!(lacks.iter().all(|it| *it <= short + 1e-3), "{} {:?}", short, lacks);
        prop_assert!(lacks.iter().any(|it| (it - short).abs() < 1e-3), "{} {:?}", short, lacks);
    }

    /// At first each depot of a side has the same share of what its men, tanks and trucks need for a day,
    /// except shells, and its trucks wait at them all.
    #[test]
    fn the_depots_start_with_enough_for_a_day(land in land(), side in side()) {
        let sector = Sector::at(land, 1);
        let (men, tanks, [trucks, sleds], shells) = match side {
            Side::Finns => {
                let (it, men) = (&land.finns, land.finns.companies.len() * PLATOONS * PLATOON);
                (men, 0, [it.trucks, it.sleds], it.shells_a_day as f32)
            }
            Side::Soviets => {
                let it = &land.soviets;
                (it.men_to_feed, it.tanks_to_fuel, [it.trucks, it.sleds], it.shells_a_day)
            }
        };
        let day = a_day_for(land, side);
        prop_assert!(is_about(day[Good::Shells], shells * A_SHELL_WEIGHS));
        let mut needs = Goods::for_a_day(men, tanks, FIRE_RATIONS_A_DAY);
        needs[Good::Fuel] += trucks as f32 * FUEL_FOR_A_TRUCK;
        // Oats for as far as the horses can go.
        needs[Good::Food] += sleds as f32 * HORSES_GO / 1_000.0 * EATS_A_KM;
        prop_assert!(are_about(day.beyond(Goods::of(Good::Shells, f32::MAX)), needs));

        let depots: Vec<&Depot> = sector.convoys.depots.iter().filter(|it| it.side == side).collect();
        let own = land.setting().points.iter().filter(|it| it.belongs_to == side);
        let own = own.filter(|it| it.is_a_depot() && !land.is_far_behind(it));
        let places: Vec<Point> = own.map(|it| it.place.into()).collect();
        prop_assert_eq!(depots.iter().map(|it| it.at).collect::<Vec<_>>(), places);
        prop_assert!(are_about(in_the_depots(&sector, side), needs));
        prop_assert!(depots.iter().all(|it| it.goods == depots[0].goods && it.men == 0));
        let all = trucks_of(&sector, side);
        prop_assert_eq!(all.len(), trucks + sleds);
        for (by, number) in [(Transport::Truck, trucks), (Transport::Sleds, sleds)] {
            for depot in &depots {
                let there = all.iter().filter(|it| it.by == by && it.at == depot.at);
                let there = there.filter(|it| sector.convoys.depots[it.depot] == **depot);
                prop_assert!(there.clone().all(|it| it.doing == Doing::Waiting));
                let share = number / depots.len()..=number.div_ceil(depots.len());
                prop_assert!(share.contains(&there.count()));
            }
        }
    }

    /// Every midnight each depot that a side still has gets the same share of what comes for it. The less
    /// of its own a side holds, the less comes. New trucks come to the chosen station, if it is held.
    #[test]
    fn what_comes_at_midnight_is_shared_by_the_depots_that_are_left(
        land in land(), side in side(), taken in prop::collection::vec(any::<bool>(), 1..12),
        men in 0..100_usize, lost in 0..4_usize, station in prop::option::of(any::<Index>()),
    ) {
        let mut sector = quiet(land, 1);
        are_taken(&mut sector, &taken);
        let station = station.map(|it| it.get(&sector.convoys.depots).at);
        sector.convoys.stations[number(side)] = station;
        let enough = trucks_of(&sector, side).len();
        for _ in 0..lost {
            if let Some(one) = sector.convoys.trucks.iter().position(|it| it.side == side) {
                sector.convoys.trucks.remove(one);
            }
        }
        let before = sector.convoys.clone();
        let holders = sector.holders.clone();
        let came = sector.convoys.arrive(side, &holders, men);
        let held = before.held_by(side, &holders);
        for (index, depot) in before.depots.iter().enumerate() {
            let is_held = depot.side == side && holders.holder_at(depot.at) == side;
            prop_assert_eq!(held.contains(&index), is_held);
        }
        if held.is_empty() {
            prop_assert_eq!(came, (0, 0));
            prop_assert_eq!(sector.convoys, before);
            return Ok(());
        }
        let whole = a_day_for(land, side).times(holders.supply(side));
        prop_assert_eq!(came, (men, (whole[Good::Shells] / A_SHELL_WEIGHS).round() as usize));
        let mut joined = 0;
        for (index, (was, is)) in before.depots.iter().zip(&sector.convoys.depots).enumerate() {
            let got = is.goods.beyond(was.goods);
            if held.contains(&index) {
                prop_assert!(are_about(got, whole.times(1.0 / held.len() as f32)));
                prop_assert!((is.men - was.men).abs_diff(men / held.len()) <= 1);
                joined += is.men - was.men;
            } else {
                prop_assert_eq!(is, was);
            }
        }
        prop_assert_eq!(joined, men);
        // Some new trucks come for those that were lost, and never more than that.
        let trucks = trucks_of(&sector, side);
        let left = before.trucks.iter().filter(|it| it.side == side).count();
        prop_assert!(trucks.len() <= enough && (trucks.len() > left || left == enough));
        let new = &sector.convoys.trucks[before.trucks.len()..];
        prop_assert_eq!(new.len(), trucks.len() - left);
        let chosen = held.iter().copied().find(|it| Some(before.depots[*it].at) == station);
        for truck in new {
            prop_assert!(held.contains(&truck.depot) && truck.at == before.depots[truck.depot].at);
            prop_assert!(chosen.is_none_or(|it| it == truck.depot));
            prop_assert_eq!((truck.side, truck.doing), (side, Doing::Waiting));
        }
    }

    /// A side can get its supplies at the station of another division as long as that one is held. Those who
    /// arrive there bring everything that they have.
    #[test]
    fn a_side_uses_the_station_that_its_supplies_come_to(
        land in land(), side in side(), east in 0..8_000_i16, own in prop::option::of(any::<Index>()),
        is_held: bool,
    ) {
        let mut sector = quiet(land, 1);
        let depots: Vec<Depot> = sector.convoys.depots.iter().copied().filter(|it| it.side == side).collect();
        let own = own.filter(|_| !depots.is_empty());
        let elsewhere = Point { east: f32::from(east) + 0.5, north: -900.0 };
        let at = own.map_or(elsewhere, |it| it.get(&depots).at);
        let all = sector.convoys.depots.len();
        prop_assert_eq!(sector.convoys.station(side), None);
        for _ in 0..2 {
            sector.convoys.comes_to(side, Some(at));
            prop_assert_eq!(sector.convoys.station(side), Some(at));
            prop_assert_eq!(sector.convoys.depots.len(), all + usize::from(own.is_none()));
            prop_assert_eq!(sector.convoys.uses_other_stations(), own.is_none());
        }
        let before = sector.convoys.clone();
        sector.convoys.other_stations_are_held(|whose, place| is_held && whose == side && place == at);
        let holders = sector.holders.clone();
        let held = sector.convoys.held_by(side, &holders).into_iter();
        let held: Vec<Point> = held.map(|it| sector.convoys.depots[it].at).collect();
        prop_assert_eq!(held.contains(&at), is_held || own.is_some());
        prop_assert!(depots.iter().all(|it| held.contains(&it.at)));
        // The other side has nothing to do with it.
        let other = SIDES[1 - number(side)];
        prop_assert_eq!(sector.convoys.station(other), None);
        prop_assert!(!sector.convoys.held_by(other, &holders).iter().any(|it| sector.convoys.depots[*it].at == at));

        sector.convoys = before;
        let (theirs, had) = (trucks_of(&sector, Side::Soviets), in_the_depots(&sector, Side::Finns));
        let has = in_the_depots(&sector, Side::Soviets);
        sector.convoys.arrive_at(elsewhere);
        prop_assert_eq!(sector.convoys.station(Side::Finns), Some(elsewhere));
        for depot in sector.convoys.depots.iter().filter(|it| it.side == Side::Finns) {
            let brought = if depot.at == elsewhere { had } else { Goods::default() };
            prop_assert!(are_about(depot.goods, brought));
        }
        for truck in trucks_of(&sector, Side::Finns) {
            prop_assert_eq!((truck.at, truck.doing), (elsewhere, Doing::Waiting));
            prop_assert_eq!(sector.convoys.depots[truck.depot].at, elsewhere);
        }
        prop_assert_eq!((trucks_of(&sector, Side::Soviets), in_the_depots(&sector, Side::Soviets)), (theirs, has));
        sector.convoys.comes_to(side, None);
        prop_assert_eq!(sector.convoys.station(side), None);
    }

    /// Whoever takes a depot destroys everything there, with the trucks that wait or are loaded there. The new
    /// men get away. Everything else is left alone.
    #[test]
    fn whoever_takes_a_depot_destroys_what_is_there(
        land in land(), taken in prop::collection::vec(any::<bool>(), 1..12), men in 0..50_usize,
        trucks in prop::collection::vec((any::<Index>(), 0..5_u8, 0..=8_u8, any::<bool>(), transport()), 0..12),
        is_empty: bool,
    ) {
        let mut sector = quiet(land, 1);
        are_taken(&mut sector, &taken);
        for depot in &mut sector.convoys.depots {
            depot.men = if depot.side == Side::Finns && !is_empty { men } else { 0 };
            if is_empty { depot.goods = Goods::default(); }
        }
        sector.convoys.trucks.clear();
        for (which, doing, away, is_theirs, by) in trucks {
            let depot = which.index(sector.convoys.depots.len());
            let it = sector.convoys.depots[depot];
            let side = if is_theirs { SIDES[1 - number(it.side)] } else { it.side };
            // Quarters of the distance up to which it is there.
            let at = Point { east: it.at.east + f32::from(away) / 4.0 * TAKEN_WITHIN, ..it.at };
            let doing = [
                Doing::Waiting, Doing::Loading(9), Doing::Driving, Doing::Unloading(9), Doing::Returning,
            ][usize::from(doing)];
            sector.convoys.trucks.push(Truck { doing, ..Truck::waiting(by, depot, side, at) });
        }
        let before = sector.convoys.clone();
        let lost: Vec<Depot> = before.depots.iter().copied()
            .filter(|it| sector.holders.holder_at(it.at) != it.side).collect();
        let is_lost = |truck: &Truck| {
            let is_loaded_there = matches!(truck.doing, Doing::Waiting | Doing::Loading(_));
            is_loaded_there && lost.iter()
                .any(|it| it.side == truck.side && it.at.distance(truck.at) <= TAKEN_WITHIN)
        };
        let events = sector.trace.len();
        sector.depots_fall();
        for (was, is) in before.depots.iter().zip(&sector.convoys.depots) {
            let left = if lost.contains(was) { (Goods::default(), 0) } else { (was.goods, was.men) };
            prop_assert_eq!((is.goods, is.men), left);
        }
        let left: Vec<Truck> = before.trucks.iter().filter(|it| !is_lost(it)).cloned().collect();
        prop_assert_eq!(&sector.convoys.trucks, &left);
        let got_away: usize = lost.iter().map(|it| it.men).sum();
        prop_assert_eq!(sector.replacements.waiting(), got_away);
        // Everyone who could ask why their depot is empty finds a reason.
        let noted = |side: Side, at: Point| {
            let mut all = sector.trace.all();
            all.any(|(_, it)| it.what == What::DepotIsLost(side, at.into()))
        };
        for depot in &before.depots {
            let near = before.trucks.iter().any(|it| {
                it.side == depot.side && is_lost(it) && it.at.distance(depot.at) <= TAKEN_WITHIN
            });
            let had_any = depot.goods.weight() > 0.0 || depot.men > 0;
            let is_noted = noted(depot.side, depot.at);
            if !lost.contains(depot) || !had_any && !near {
                prop_assert!(!is_noted);
            } else if had_any {
                prop_assert!(is_noted);
            }
        }
        // It is destroyed only once.
        let after = sector.trace.len();
        prop_assert_eq!(after == events, lost.iter().all(|it| it.goods.weight() == 0.0 && it.men == 0)
            && left.len() == before.trucks.len());
        sector.depots_fall();
        prop_assert_eq!(sector.trace.len(), after);
    }

    /// The Soviet guns fire a barrage if they have the shells for it, and use up just those.
    #[test]
    fn soviet_guns_fire_what_they_have(shells in 0..2_000_u16, more in prop_oneof![Just(0_i16), -900..900_i16]) {
        let mut sector = quiet(Land::summa(), 1);
        let has = f32::from(shells) * A_SHELL_WEIGHS + f32::from(more).max(-f32::from(shells) * A_SHELL_WEIGHS);
        sector.convoys.soviet_shells = has;
        let fires = sector.convoys.fires_a_barrage(u64::from(shells));
        prop_assert_eq!(fires, more >= 0 || shells == 0);
        let used = if fires { f32::from(shells) * A_SHELL_WEIGHS } else { 0.0 };
        prop_assert_eq!(sector.convoys.soviet_shells, has - used);
    }

    /// In every line that a division can hold, the Soviet guns get shells where they stand, and none while the
    /// Finns hold that place.
    #[test]
    fn soviet_guns_get_shells_unless_the_finns_hold_their_place(
        land in select(Land::whole_war()), line: Index, seed: u64, taken in prop::collection::vec(any::<bool>(), 1..12),
    ) {
        let mut sector = Sector::at(land, seed);
        let lines = land.lines();
        sector.moves_to(*line.get(&lines));
        are_taken(&mut sector, &taken);
        sector.convoys.soviet_shells = 0.0;
        let guns = Point::from(sector.land.soviets.guns);
        let finnish = sector.holders.each().any(|(it, side)| Point::from(it.place) == guns && side == Side::Finns);
        let needs = sector.needs_of(Side::Soviets);
        let mut shells = needs.iter().filter(|it| it.to == To::Guns);
        prop_assert_eq!(shells.next().map(|it| it.at), (!finnish).then_some(guns));
    }

    /// The Staff sends full trucks, from the depots that it holds, to those who lack what is there, and
    /// nobody gets more than they lack. No truck waits for longer than it has to.
    #[test]
    fn trucks_bring_what_is_lacked_and_no_more(
        land in land(), seed: u64, has in prop::collection::vec(quarters(), 1..12),
        stock in prop::collection::vec(quarters(), 1..4), taken in prop::collection::vec(any::<bool>(), 1..12),
        men in 0..40_usize, side in side(), rounds in 0..4_usize,
    ) {
        let mut sector = Sector::at(land, seed);
        // Those who stay out of it have none.
        prop_assume!(!trucks_of(&sector, side).is_empty());
        sector.army.groups.truncate(6);
        are_taken(&mut sector, &taken);
        for (unit, part) in (0..sector.units.len()).zip(has.iter().cycle()) {
            has_left(&mut sector, unit, *part);
        }
        for (group, part) in sector.army.groups.iter_mut().zip(has.iter().cycle()) {
            group.stores.goods = group.stores.goods.times(*part);
        }
        for (depot, part) in sector.convoys.depots.iter_mut().zip(stock.iter().cycle()) {
            depot.goods = depot.goods.times(*part);
            depot.men = men;
        }
        let wants = sector.needs_of(side);
        for _ in 0..=rounds {
            let before = sector.convoys.clone();
            sector.sends_trucks(side);
            let after = &sector.convoys;
            for (index, (was, is)) in before.depots.iter().zip(&after.depots).enumerate() {
                let from_here = before.trucks.iter().zip(&after.trucks);
                let left: Vec<&Truck> = from_here
                    .filter(|(was, is)| was.doing != is.doing && is.depot == index && is.is_underway())
                    .map(|(_, is)| is)
                    .collect();
                prop_assert!(left.is_empty() || was.is_held(&sector.holders));
                let mut gone = Goods::default();
                for truck in &left {
                    prop_assert_eq!(truck.side, side);
                    prop_assert_eq!(truck.doing, Doing::Loading(sector.steps + LOADS_FOR));
                    prop_assert!(weight(truck.goods, truck.men) <= CARRIES + 0.1);
                    prop_assert!(weight(truck.goods, truck.men) >= 1.0);
                    prop_assert!(!truck.way.is_empty() && truck.way[0].distance(truck.there) <= UNLOADS_WITHIN);
                    gone += truck.goods;
                    // It uses fuel or oats for the way there and back.
                    let way = truck.way.iter().rev().fold((0.0, was.at), |(all, at), to| (all + at.distance(*to), *to));
                    gone += truck.by.uses(way.0);
                    prop_assert!(truck.by == Transport::Truck || way.0 <= HORSES_GO);
                    // Nobody is faster than on a road, and some of them stand right beside the depot.
                    let pace = Ground::Road.pace(truck.by.mover(side)).unwrap();
                    let takes = truck.arrives_at - sector.steps - LOADS_FOR;
                    prop_assert!((takes + steps_in(1)) as f32 * 1.001 >= way.0 / pace * steps_in(1) as f32);
                    // It is missed only after it could have been there and back.
                    prop_assert!(truck.due_back - sector.steps > 2 * (truck.arrives_at - sector.steps));
                    let happened = sector.trace.get(truck.event.unwrap());
                    let loaded = What::TruckIsLoaded { side, by: truck.by, to: truck.is_for(), men: truck.men };
                    prop_assert!(happened.what == loaded, "{:?}", happened);
                }
                prop_assert!(are_about(was.goods.beyond(is.goods), gone));
                prop_assert!(Good::ALL.into_iter().all(|good| is.goods[good] >= -0.1));
                prop_assert_eq!(was.men - is.men, left.iter().map(|it| it.men).sum::<usize>());
                for by in Transport::ALL {
                    let loading = after.trucks.iter().filter(|it| (it.depot, it.by) == (index, by));
                    let loading = loading.filter(|it| matches!(it.doing, Doing::Loading(_)));
                    prop_assert!(loading.count() <= LOADED_AT_A_TIME);
                }
            }
            // Those loaded so far drive off, and there is room for more.
            for truck in &mut sector.convoys.trucks {
                if truck.is_underway() { truck.doing = Doing::Driving; }
            }
        }
        for want in &wants {
            let (goods, men) = sector.convoys.trucks.iter()
                .filter(|it| it.side == side && it.is_underway() && it.to == want.to)
                .fold((Goods::default(), 0), |(goods, men), it| (goods.plus(it.goods), men + it.men));
            prop_assert!(goods.beyond(want.wants).weight() < 1.0 && men <= want.men);
        }
    }
}

proptest! {
    // Each case looks for many long ways.
    #![proptest_config(ProptestConfig { cases: 16, ..Default::default() })]

    /// All trucks that leave a depot together get home as if each had looked for the way alone.
    #[test]
    fn trucks_that_leave_together_all_find_the_way_home(
        land in select(Land::on_the_first_day()), side in side(), to: Index, has_wrecks: bool,
    ) {
        let mut sector = quiet(land, 1);
        let held = sector.convoys.held_by(side, &sector.holders);
        prop_assume!(!held.is_empty());
        let points: Vec<Point> = land.points.iter().map(|it| it.place.into()).collect();
        let station = *to.get(&points);
        sector.convoys.comes_to(side, Some(station));
        for depot in &mut sector.convoys.depots {
            (depot.goods, depot.men) = (Goods::default(), 0);
        }
        if has_wrecks {
            let middle = held.iter().map(|it| sector.convoys.depots[*it].at).find(|it| *it != station);
            sector.convoys.cut_by_raiders.extend(middle);
        }
        let alone: Vec<Truck> = trucks_of(&sector, side).into_iter().map(|mut truck| {
            if truck.at != station { sector.goes_home(&mut truck); }
            truck
        }).collect();
        sector.sends_trucks(side);
        prop_assert_eq!(trucks_of(&sector, side), alone);
    }
}
