//! How the War on the whole front ends. The Soviets win once they have held the whole city that they came for
//! for a day, and the Finns once no Soviets are left in Finland on the day on which the real War ended, or on
//! any later one.

use serde::{Deserialize, Serialize};

use crate::calendar::Day;
use crate::causes::who;
use crate::day::DAY;
use crate::sector::{Sector, Victory};
use crate::trace::{Thing, What, Who};
use crate::unit::PLATOONS;
use crate::{Front, Isthmus, Point, Seat, Side, Whom};

/// So long the Soviets have to hold all of the city.
const HOLDS_FOR: u64 = DAY;

/// How far the War has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outcome {
    /// Since when the Soviets have held the whole city without a break.
    city_held_since: Option<u64>,
    won: Option<(Side, Victory)>,
}

/// What matters for the end of the War, all over the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Standing {
    soviets_have_the_city: bool,
    finns_are_left: bool,
    soviets_are_in_finland: bool,
}

impl Standing {
    fn of(sectors: &[&mut Sector]) -> Self {
        let points = sectors.iter().flat_map(|it| it.holders());
        let mut city = points.filter(|(point, _)| point.is_in_the_city).peekable();
        Self {
            soviets_have_the_city: city.peek().is_some()
                && city.all(|(_, holder)| holder == Side::Soviets),
            finns_are_left: sectors.iter().any(|it| it.has_anyone_left()),
            soviets_are_in_finland: sectors.iter().any(|it| it.has_soviets_in_finland()),
        }
    }
}

impl Outcome {
    /// Looks at how things stand now. Returns how the War has just ended, if it has.
    fn goes_on(&mut self, now: u64, it: Standing) -> Option<(Side, Victory)> {
        if self.won.is_some() {
            return None;
        }
        let since = it.soviets_have_the_city.then_some(now);
        self.city_held_since = since.map(|now| self.city_held_since.unwrap_or(now));
        let is_held = self
            .city_held_since
            .is_some_and(|since| now >= since + HOLDS_FOR);
        self.won = if !it.finns_are_left {
            Some((Side::Soviets, Victory::WipedOut))
        } else if is_held {
            Some((Side::Soviets, Victory::City))
        } else if Day::at(now) >= Day::THE_WAR_ENDED && !it.soviets_are_in_finland {
            Some((Side::Finns, Victory::Freed))
        } else {
            None
        };
        self.won
    }

    /// The Sectors have met. If that ends the War, it is over in all of them.
    pub fn is_judged(&mut self, now: u64, sectors: &mut [&mut Sector]) {
        if let Some((side, victory)) = self.goes_on(now, Standing::of(sectors)) {
            for sector in sectors {
                sector.war_ends(side, victory);
            }
        }
    }

    pub fn won(&self) -> Option<(Side, Victory)> {
        self.won
    }

    /// When the Soviets win if they keep the city until then.
    pub fn city_falls_at(&self) -> Option<u64> {
        let since = self.city_held_since.filter(|_| self.won.is_none());
        since.map(|since| since + HOLDS_FOR)
    }
}

impl Sector {
    /// Whether the division still has men, wherever they are.
    pub(crate) fn has_anyone_left(&self) -> bool {
        self.units.iter().any(|unit| unit.everyone() > 0)
    }

    fn has_soviets_in_finland(&self) -> bool {
        let mut there = self.army.groups.iter().filter(|it| it.is_there());
        there.any(|it| Isthmus::get().is_in_finland(it.at))
    }

    /// The War is over everywhere, and the day with it.
    fn war_ends(&mut self, side: Side, victory: Victory) {
        self.won = Some((side, victory));
        if self.ending().is_none() {
            self.end_the_day();
        } else {
            let day = self.trace.why(Thing::Day);
            let id = self.happens(Who::General, What::Wins(side, victory), day);
            self.trace.is_because(Thing::Day, [id]);
        }
    }

    /// The whole division lays down its weapons. The War goes on without it.
    pub(crate) fn division_gives_up(&mut self) {
        let men = self.units.iter().map(|it| it.everyone()).sum();
        let id = self.decides(Who::General, What::Surrenders(men));
        for unit in 0..self.units.len() {
            for index in 0..PLATOONS {
                self.stops_fighting((unit, index));
                let platoon = who((unit, index));
                let men = self.platoon((unit, index)).everyone();
                if men > 0 {
                    let gives_up = self.happens(platoon, What::Surrenders(men), [id]);
                    self.trace.is_because(Thing::Post(platoon), [gives_up]);
                }
            }
            self.units[unit].surrenders();
            for index in 0..PLATOONS {
                let because = self.trace.why(Thing::Post(who((unit, index))));
                self.platoon_fares((unit, index), &because);
            }
        }
        for company in &mut self.tank_companies {
            (company.tanks, company.way) = (0, Vec::new());
        }
    }
}

impl Front {
    /// Whether the general can surrender now. On the whole front the player goes over to another division
    /// then, which nobody can in the last minute of a day.
    pub fn can_surrender(&self) -> bool {
        let is_underway = !self.sector.is_day_over() && self.sector.winner().is_none();
        let is_alone = self.other_generals().next().is_none();
        !self.is_led() && is_underway && (is_alone || self.nearest_general().is_some())
    }

    /// The divisions of the front that still have men, except the player's, and how far away they are.
    fn other_generals(&self) -> impl Iterator<Item = (usize, f32)> {
        let here = Point::from(self.sector.land.ground.headquarters);
        let others = self.other_sectors().into_iter();
        others.flat_map(move |others| {
            (0..others.sectors()).filter_map(move |division| {
                let is_there = Some(division) != others.own() && others.left()[division].anyone;
                let there = Point::from(others.lands()[division].ground.headquarters);
                is_there.then(|| (division, there.distance(here)))
            })
        })
    }

    fn nearest_general(&self) -> Option<usize> {
        let there = self.other_generals();
        let open = there.filter(|(it, _)| self.can_take_in(*it, Seat::BranchGeneral));
        let nearest = open.min_by(|(_, a), (_, b)| a.total_cmp(b));
        nearest.map(|(division, _)| division)
    }

    /// A player whose division has nobody left is the general of the nearest other one, whom nobody knows
    /// yet. Returns whether they are. A general above the divisions stays one while any of theirs has men.
    pub(crate) fn leaves_a_lost_division(&mut self) -> bool {
        if self.is_led() || self.sector.has_anyone_left() {
            return false;
        }
        if matches!(
            self.seat(),
            Seat::CorpsGeneral | Seat::ArmyGeneral | Seat::SupremeCommander
        ) && self.follows_another_division()
        {
            return false;
        }
        let Some(division) = self.nearest_general() else {
            return false;
        };
        let was_automatic = self.general_is_the_ai();
        self.take_in(division, Seat::BranchGeneral);
        let relations = &mut self.sector.relations;
        *relations = relations.starting_over(relations.trust);
        if was_automatic {
            self.automates(Whom::One(self.sector.chain()), true);
        }
        true
    }

    /// The player is someone with the same Post in the nearest other division. Returns whether they are.
    pub(crate) fn starts_over_elsewhere(&mut self) -> bool {
        let seat = self.seat();
        let Some(division) = self.nearest_general() else {
            return false;
        };
        self.take_in(division, Seat::BranchGeneral);
        if let Some(seat) = self.someone_like(seat) {
            self.take(seat);
        }
        true
    }

    /// Whether the player is a general on the whole front who leaves their division to the AI. The War goes on
    /// by itself then.
    pub fn goes_by_itself(&self) -> bool {
        self.seat() == Seat::BranchGeneral
            && self.other_sectors().is_some()
            && self.general_is_the_ai()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::terrain::Mover;
    use crate::water::tests::any_frozen;
    use crate::whole_front::MEETS_EVERY;
    use crate::{Alert, Land, Post, REGIONS, SectorCommand, Unit};

    const HOUR: u64 = DAY / 24;
    /// Of the Isthmus, few enough to be fast. The first one has the city.
    const DIVISIONS: usize = 3;

    fn standing() -> impl Strategy<Value = Standing> {
        // Mostly the War goes on.
        let mostly = prop::bool::weighted;
        (mostly(0.95), mostly(0.98), mostly(0.7)).prop_map(|(city, finns, soviets)| Standing {
            soviets_have_the_city: city,
            finns_are_left: finns,
            soviets_are_in_finland: soviets,
        })
    }

    fn front(seed: u64, own: usize) -> Front {
        Front::of_many(
            seed,
            Post::BranchGeneral,
            &Land::on_the_first_day()[..DIVISIONS],
            own,
        )
    }

    /// Every division on the same ground as Helsinki. There is no way there from the others' maps.
    fn by_helsinki() -> Vec<Land> {
        let all = || Land::on_the_first_day().iter().copied();
        let has_it = |it: &Land| it.points.iter().any(|point| point.is_in_the_city);
        let its = all()
            .find(has_it)
            .expect("someone is to hold it")
            .ground
            .region;
        all().filter(|it| it.ground.region == its).collect()
    }

    fn men(sector: &Sector) -> usize {
        sector.units().iter().map(Unit::everyone).sum()
    }

    /// Whether two straight ways cross.
    fn cross((a, b): (Point, Point), (c, d): (Point, Point)) -> bool {
        let side = |a: Point, b: Point, it: Point| {
            (b.east - a.east) * (it.north - a.north) > (b.north - a.north) * (it.east - a.east)
        };
        side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
    }

    /// Where a region has a border on both sides, which doesn't go on beyond its first and its last place.
    fn somewhere_in(number: usize) -> impl Strategy<Value = Point> {
        let region = REGIONS[number];
        let border = Isthmus::get().border(number);
        let (first, last) = (border[0], border[border.len() - 1]);
        let low = Point::from(region.corner);
        let (high, far) = (
            low.north + region.deep as f32,
            low.east + region.wide as f32,
        );
        let wide = if last.north < high { last.east } else { far };
        (
            low.east + 1.0..wide - 1.0,
            first.north.max(low.north) + 1.0..high - 1.0,
        )
            .prop_map(|(east, north)| Point { east, north })
    }

    fn somewhere() -> impl Strategy<Value = Point> {
        (0..REGIONS.len()).prop_flat_map(somewhere_in)
    }

    fn two_in_one_region() -> impl Strategy<Value = (usize, Point, Point)> {
        (0..REGIONS.len()).prop_flat_map(|it| (Just(it), somewhere_in(it), somewhere_in(it)))
    }

    proptest! {
        /// The War is over as soon as one of the three rules says so, never before, and for good.
        #[test]
        fn the_war_ends_when_the_rules_say_so(
            began in 0..130_u64, told in prop::collection::vec(standing(), 1..80),
        ) {
            let mut outcome = Outcome::default();
            let at = |hour: usize| began * DAY + hour as u64 * HOUR;
            let hours_in_a_day = (HOLDS_FOR / HOUR) as usize;
            let mut ended = None;
            for (hour, it) in told.iter().enumerate() {
                let was_held = hour >= hours_in_a_day
                    && told[hour - hours_in_a_day..=hour].iter().all(|it| it.soviets_have_the_city);
                let is_late = at(hour) >= Day::THE_WAR_ENDED.0 * DAY;
                let has_to_end = !it.finns_are_left
                    || was_held
                    || is_late && !it.soviets_are_in_finland;
                let ends = outcome.goes_on(at(hour), *it);
                prop_assert_eq!(ends.is_some(), ended.is_none() && has_to_end);
                if let Some((side, victory)) = ends {
                    let soviets_win = !it.finns_are_left || was_held;
                    prop_assert_eq!(side == Side::Soviets, soviets_win);
                    prop_assert_eq!(victory == Victory::City, was_held && it.finns_are_left);
                    ended = ends;
                }
                prop_assert_eq!(outcome.won(), ended);
                let falls_at = outcome.city_falls_at();
                prop_assert_eq!(falls_at.is_some(), it.soviets_have_the_city && ended.is_none());
                prop_assert!(falls_at.is_none_or(|it| it > at(hour) && it <= at(hour) + HOLDS_FOR));
            }
        }

        /// Whoever goes straight on is in the other country after each time they cross the border.
        #[test]
        fn the_border_divides_finland_from_the_soviet_union((region, from, to) in two_in_one_region()) {
            let border = Isthmus::get().border(region);
            let crossed = border.windows(2).filter(|it| cross((from, to), (it[0], it[1]))).count();
            let [from, to] = [from, to].map(|it| Isthmus::get().is_in_finland(it));
            prop_assert_eq!(from == to, crossed % 2 == 0);
        }

        #[test]
        fn what_belongs_to_a_side_is_in_its_country(land in prop::sample::select(Land::on_the_first_day())) {
            for point in &land.setting().points {
                let is_there = Isthmus::get().is_in_finland(point.place.into());
                prop_assert_eq!(is_there, point.belongs_to == Side::Finns);
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// Finland isn't free while any Soviets are in it, be it only a tank.
        #[test]
        fn soviets_are_in_finland_until_the_last_man_and_tank_has_left(
            groups in prop::collection::vec((0..3_usize, 0..3_usize, somewhere()), 1..6),
        ) {
            let mut front = front(1, 0);
            let army = &mut front.sector.army.groups;
            army.truncate(groups.len());
            prop_assert_eq!(army.len(), groups.len());
            for (group, (men, tanks, at)) in army.iter_mut().zip(&groups) {
                (group.men, group.tanks, group.at) = (*men, *tanks, *at);
            }
            let stays = |(men, tanks, at): &(usize, usize, Point)| {
                men + tanks > 0 && Isthmus::get().is_in_finland(*at)
            };
            prop_assert_eq!(front.sector().has_soviets_in_finland(), groups.iter().any(stays));
        }

        /// A place that nobody can walk to could never change hands. Soviets come from their own side, because
        /// only the Finns have bridges over open water.
        #[test]
        fn soviets_and_finns_can_get_to_every_place_in_the_city(
            land in prop::sample::select(by_helsinki()), from in any::<prop::sample::Index>(),
            base in any::<prop::sample::Index>(), ice in any_frozen(),
        ) {
            let (lands, ground) = (by_helsinki(), &land.ground);
            let all_points = || lands.iter().flat_map(|land| &land.setting().points);
            let theirs: Vec<_> = all_points().filter(|it| it.belongs_to == Side::Soviets).collect();
            let soviets = Point::from(base.get(&theirs).place);
            let finns = Point::from(from.get(&land.setting().points).place);
            for point in all_points().filter(|point| point.is_in_the_city) {
                let to = Point::from(point.place);
                for (from, mover) in [(soviets, Mover::Foot), (finns, Mover::Skis)] {
                    let way = ground.way_for_men(from, to, mover, ice);
                    let end = way.last().copied().unwrap_or(from);
                    prop_assert!(end.distance(to) <= crate::points::TAKEN_WITHIN, "{} from {from:?}", point.name);
                }
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, ..Default::default() })]

        /// Everyone in the division is a prisoner, nobody else is, and the War goes on.
        #[test]
        fn only_the_division_of_a_general_who_surrenders_is_lost(
            seed: u64, own in 0..DIVISIONS, minutes in 0..20_u64,
        ) {
            let mut front = front(seed, own);
            (0..minutes * MEETS_EVERY).for_each(|_| { front.step(); });
            prop_assert!(front.can_surrender());
            let (soviets, finns) = (front.sector().army.standing(), men(front.sector()));
            let mut sector = front.sector().clone();
            sector.command(SectorCommand::Surrender);
            prop_assert_eq!(men(&sector), 0);
            prop_assert_eq!(sector.prisoners(), front.sector().prisoners() + finns);
            prop_assert_eq!(sector.army.standing(), soviets);
            prop_assert_eq!(sector.winner(), None);
            let headquarters = |front: &Front, it: usize| {
                Point::from(front.other_sectors().unwrap().lands()[it].ground.headquarters)
            };
            let away = |to: usize| headquarters(&front, own).distance(headquarters(&front, to));
            let others = (0..DIVISIONS).filter(|it| *it != own);
            let nearest = others.min_by(|a, b| away(*a).total_cmp(&away(*b)));
            front.command_sector(SectorCommand::Surrender);
            prop_assert_eq!(front.division(), nearest);
            prop_assert!(front.sector().has_anyone_left() && !front.is_led());
            prop_assert_eq!(front.sector().relations().standing, 0);
            (0..2 * MEETS_EVERY).for_each(|_| { front.step(); });
            prop_assert_eq!(front.sector().winner(), None);
            prop_assert!(!front.can_take_in(own, Seat::BranchGeneral));
        }

        /// Only a general without men goes over to another division. A platoon leader never does, nor does a
        /// general who still has someone.
        #[test]
        fn nobody_else_leaves_their_division(seed: u64, own in 0..DIVISIONS, leads_a_platoon: bool, is_lost: bool) {
            let mut front = front(seed, own);
            if leads_a_platoon {
                front.take(Seat::Platoon(0, 0));
            }
            if is_lost {
                front.sector.command(SectorCommand::Surrender);
            }
            let (seat, leaves) = (front.seat(), is_lost && !leads_a_platoon);
            prop_assert_eq!(front.is_led(), leads_a_platoon);
            prop_assert_eq!(front.leaves_a_lost_division(), leaves);
            prop_assert_eq!(front.division() != Some(own), leaves);
            prop_assert_eq!(front.seat(), seat);
        }

        /// The War is over everywhere once nobody is left to surrender.
        #[test]
        fn the_soviets_win_once_every_division_has_surrendered(seed: u64, own in 0..DIVISIONS) {
            let mut front = front(seed, own);
            for _ in 0..DIVISIONS {
                prop_assert_eq!(front.sector().winner(), None);
                prop_assert!(front.can_surrender());
                front.command_sector(SectorCommand::Surrender);
            }
            let mut told = Vec::new();
            (0..=MEETS_EVERY).for_each(|_| told.extend(front.step()));
            prop_assert_eq!(told.iter().filter(|it| **it == Alert::BattleOver).count(), 1);
            let won = Some((Side::Soviets, Victory::WipedOut));
            let others = front.other_sectors().unwrap();
            prop_assert_eq!(others.won(), won);
            prop_assert!(front.sector().won == won && front.sector().is_day_over());
            for number in (0..DIVISIONS).filter(|it| Some(*it) != front.division()) {
                prop_assert_eq!(others.look_at(number, |it| it.won), Some(won));
            }
        }
    }
}
