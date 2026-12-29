//! Where every man near the player is who is in no fight man by man. Whoever takes a group over begins with
//! its men where they are, and whoever is left of a fight goes on from there, so nobody ever jumps.

use serde::{Deserialize, Serialize};

use crate::battle::{ATTACK, Battle, NEAREST_START, pace};
use crate::scene::Standing;
use crate::sector::Sector;
use crate::tank::DRIVE;
use crate::terrain::Point;
use crate::{Formation, Front, Hit, PLATOONS, Role, Side, Site, Spot, UnitBattle};

/// Everyone this close to the player has a place of his own, in metres.
const WITHIN: f32 = 1_300.0;
/// How far a man or a tank gets at most until the sector goes on, in metres.
const MAN_GETS: f32 = pace(4.0) * UnitBattle::PIECE as f32;
const TANK_GETS: f32 = pace(6.0) * UnitBattle::PIECE as f32;
/// Whoever was seen this close to the player stays in sight.
const STAYS_IN_SIGHT: f32 = 350.0;

/// Soviets behind a barrage come up to where they set out from, this far to each side at most. They leave
/// themselves time for this many metres more.
const SIDE: f32 = 25.0;
const SLACK: f32 = 20.0;

/// A group of Soviets or a platoon, by its side and its number there.
type Who = (Side, usize);

/// A man or a tank on the way to the place where the sector has him.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Marcher {
    /// His place in the ranks.
    place: usize,
    was: Point,
    /// Where he is one piece later.
    at: Point,
    since: u64,
}

impl Marcher {
    fn stands(place: usize, at: Point, since: u64) -> Self {
        Self {
            place,
            was: at,
            at,
            since,
        }
    }

    /// Where he is so far into this step.
    fn now(&self, step: u64, part: f32) -> Point {
        let steps = step.saturating_sub(self.since) as f32 + part;
        let part = steps / UnitBattle::PIECE as f32;
        self.was.towards(self.at, part.min(1.0))
    }

    fn goes_to(self, place: Point, furthest: f32, now: u64) -> Self {
        let was = self.now(now, 0.0);
        let away = was.distance(place);
        Self {
            was,
            at: was.towards(place, (furthest / away.max(furthest)).min(1.0)),
            since: now,
            ..self
        }
    }

    /// He goes on as he went.
    fn goes_on(self, now: u64) -> Self {
        let was = self.now(now, 0.0);
        let (east, north) = (self.at.east - self.was.east, self.at.north - self.was.north);
        Self {
            was,
            at: Point {
                east: was.east + east,
                north: was.north + north,
            },
            since: now,
            ..self
        }
    }
}

/// The men and tanks of one group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Rank {
    /// How the sector has it.
    formation: Formation,
    men: Vec<Marcher>,
    tanks: Vec<Marcher>,
    is_seen: bool,
}

/// A group as it is seen at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Others {
    pub formation: Formation,
    /// How fast each of its men goes, in metres a second, and in which direction, as a bearing.
    pub strides: Vec<(f32, f32)>,
}

/// Those of a fight or a group with where they are on the map.
pub(crate) type Places = (Vec<Point>, Vec<Point>);

impl Rank {
    fn who(&self) -> Who {
        (self.formation.side, self.formation.number)
    }

    fn at(&self, step: u64, part: f32) -> Others {
        let standing = |all: &[Marcher]| -> Vec<Standing> {
            let all = all.iter();
            all.map(|it| Standing {
                place: it.place,
                at: it.now(step, part),
            })
            .collect()
        };
        let stride = |man: &Marcher| {
            let seconds = UnitBattle::SECONDS as f32;
            let is_there = step >= man.since + UnitBattle::PIECE;
            let metres = if is_there {
                0.0
            } else {
                man.was.distance(man.at)
            };
            (metres / seconds, Site::bearing(man.was, man.at))
        };
        let (men, tanks) = (standing(&self.men), standing(&self.tanks));
        let all = men.iter().chain(&tanks);
        let count = (men.len() + tanks.len()).max(1) as f32;
        let (east, north) = all.fold((0.0, 0.0), |sum, it| {
            (sum.0 + it.at.east, sum.1 + it.at.north)
        });
        Others {
            strides: self.men.iter().map(stride).collect(),
            formation: Formation {
                men: men.len(),
                tanks: tanks.len(),
                at: Point {
                    east: east / count,
                    north: north / count,
                },
                stand: men,
                tanks_stand: tanks,
                ..self.formation.clone()
            },
        }
    }

    /// Its men and tanks in the order of their places.
    fn places(mut self, now: u64) -> Places {
        let all = |of: &mut Vec<Marcher>| {
            of.sort_by_key(|it| it.place);
            of.iter().map(|it| it.now(now, 0.0)).collect()
        };
        (all(&mut self.men), all(&mut self.tanks))
    }

    /// These join it where they are, and take the first free places.
    fn is_joined_by(&mut self, (men, tanks): Places, now: u64) {
        let joins = |all: &mut Vec<Marcher>, new: Vec<Point>, gaps: &[usize]| {
            for at in new {
                let is_free = |place: &usize| {
                    !gaps.contains(place) && all.iter().all(|it| it.place != *place)
                };
                let place = (0..).find(is_free).expect("there is always another place");
                all.push(Marcher::stands(place, at, now));
            }
        };
        joins(&mut self.men, men, &self.formation.gaps);
        joins(&mut self.tanks, tanks, &[]);
    }
}

/// Everyone goes for his place. New ones come from groups that have joined this one, or out of its ranks.
fn go(
    before: &[Marcher],
    places: impl Iterator<Item = Standing>,
    joining: &mut Vec<Point>,
    furthest: f32,
    now: u64,
) -> Vec<Marcher> {
    let first = before.first().map(|it| it.now(now, 0.0));
    let goes = |place: Standing| {
        let known = before.iter().find(|it| it.place == place.place).copied();
        let from = known.unwrap_or_else(|| {
            let away = |it: &Point| it.distance(place.at);
            let all = joining.iter().enumerate();
            let nearest = all.min_by(|a, b| away(a.1).total_cmp(&away(b.1)));
            let nearest = nearest.map(|(index, _)| index);
            let joins = nearest.map(|index| joining.swap_remove(index));
            let from = joins.or(first).unwrap_or(place.at);
            Marcher::stands(place.place, from, now)
        });
        from.goes_to(place.at, furthest, now)
    };
    places.map(goes).collect()
}

/// The Soviets and the men of the platoon who still stand in a battle.
pub(crate) fn left_in(battle: &Battle, site: &Site) -> [Places; 2] {
    let men = battle.fighters().iter();
    let men = men.filter(|man| !man.fallen && man.is_here());
    let men_who = |is_its: fn(Role) -> bool| -> Vec<Point> {
        let its = men.clone().filter(|man| is_its(man.role));
        its.map(|man| site.point(man.spot)).collect()
    };
    let tanks = battle.tanks().iter().filter(|it| it.runs());
    let tanks = tanks.map(|tank| site.point(tank.spot)).collect();
    [
        (men_who(Role::is_soviet), tanks),
        (men_who(Role::is_in_the_platoon), Vec::new()),
    ]
}

/// Soviets who have left a battle, and in which direction they go on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Departed {
    pub men: Vec<(Spot, bool)>,
    pub tanks: Vec<(Spot, bool)>,
}

impl Sector {
    fn formation_by_name(&self, (side, number): Who) -> Formation {
        match side {
            Side::Soviets => self.formation_of_soviets(number),
            Side::Finns => self.formation_of((number / PLATOONS, number % PLATOONS)),
        }
    }

    fn everyone_there(&self) -> Vec<Who> {
        let groups = self.soviets().iter().enumerate();
        let groups = groups.filter(|(_, group)| group.is_there());
        let soviets = groups.map(|(number, _)| (Side::Soviets, number));
        let platoons = self.every_platoon().filter(|it| self.platoon(*it).men > 0);
        let finns = platoons.map(|(unit, index)| (Side::Finns, unit * PLATOONS + index));
        soviets.chain(finns).collect()
    }
}

impl Front {
    /// Everyone near the player who is in no fight man by man, so far into this step.
    pub fn others(&self, part: f32) -> Vec<Others> {
        let step = self.sector.steps();
        let seen = self.ranks.iter().filter(|rank| rank.is_seen);
        let seen = seen.filter(|rank| !(rank.men.is_empty() && rank.tanks.is_empty()));
        seen.map(|rank| rank.at(step, part)).collect()
    }

    /// Whoever is in a fight man by man, or real in a band.
    fn real_ones(&self) -> Vec<Who> {
        let (unit, index) = self.platoon;
        let mut real = vec![(Side::Finns, unit * PLATOONS + index)];
        if !self.awaits_a_wave() {
            real.extend(self.met.map(|group| (Side::Soviets, group)));
        }
        for it in &self.neighbours {
            real.extend(it.who());
        }
        real.extend(self.bands.iter().map(crate::Band::name));
        real
    }

    /// Whether the Soviets who attack the platoon haven't set out yet.
    pub(crate) fn awaits_a_wave(&self) -> bool {
        self.met.is_some() && self.war.battle().next_wave_at() != u64::MAX
    }

    /// How the sector has this group now, or the place from which it sets out behind its barrage.
    pub(crate) fn formation(&self, who: Who) -> Formation {
        let formation = self.sector.formation_by_name(who);
        let is_next = who.0 == Side::Soviets && self.met == Some(who.1) && self.awaits_a_wave();
        if !is_next {
            return formation;
        }
        let battle = self.war.battle();
        let here = self.site.spot(formation.at);
        let start = NEAREST_START + battle.wave_starts_ahead();
        if battle.waits_at().is_some() || here.z >= start {
            return formation;
        }
        let there = Spot::new(here.x.clamp(-SIDE, SIDE), start);
        let left = battle.next_wave_at().saturating_sub(self.war.steps());
        if left as f32 * ATTACK > here.distance(there) + SLACK {
            return formation;
        }
        Formation {
            at: self.site.point(there),
            faces: self.site.facing() + std::f32::consts::PI,
            ..formation
        }
    }

    /// The sector has gone on, and everyone goes after it.
    pub(crate) fn ranks_go_on(&mut self) {
        let now = self.sector.steps();
        let here = self.player_at();
        let real = self.real_ones();
        let there = self.sector.everyone_there();
        let before = std::mem::take(&mut self.ranks);
        let (before, mut gone): (Vec<_>, Vec<_>) = before
            .into_iter()
            .partition(|rank| there.contains(&rank.who()));
        for rank in &mut gone {
            let who = rank.who();
            let sector = &mut self.sector;
            rank.men
                .retain(|man| !sector.fell_there(who, man.place, man.now(now, 0.0)));
        }
        let from = |side: Side| -> Places {
            let gone = gone.iter().filter(|rank| rank.formation.side == side);
            let all: Vec<Places> = gone.map(|rank| rank.clone().places(now)).collect();
            let (men, tanks): (Vec<_>, Vec<_>) = all.into_iter().unzip();
            (men.concat(), tanks.concat())
        };
        let (mut finns, mut soviets) = (from(Side::Finns), from(Side::Soviets));
        for rank in before.iter().filter(|rank| !real.contains(&rank.who())) {
            let who = rank.who();
            let left: Vec<usize> = self.formation(who).ranks().map(|it| it.place).collect();
            for man in rank.men.iter().filter(|man| !left.contains(&man.place)) {
                let there = man.now(now, 0.0);
                if !self.sector.fell_there(who, man.place, there) {
                    // He goes over to another group.
                    match who.0 {
                        Side::Finns => finns.0.push(there),
                        Side::Soviets => soviets.0.push(there),
                    }
                }
            }
        }
        for who in there {
            let formation = self.formation(who);
            let known = before.iter().find(|rank| rank.who() == who);
            let is_real = real.contains(&who);
            if is_real && known.is_none() || formation.at.distance(here) > WITHIN {
                continue;
            }
            let of = |of: fn(&Rank) -> &Vec<Marcher>| known.map_or(&[][..], |rank| of(rank));
            let (men, tanks) = (of(|it| &it.men), of(|it| &it.tanks));
            let joining = if who.0 == Side::Finns {
                &mut finns
            } else {
                &mut soviets
            };
            let (men, tanks) = if is_real {
                let on = |all: &[Marcher]| all.iter().map(|it| it.goes_on(now)).collect();
                (on(men), on(tanks))
            } else {
                (
                    go(men, formation.ranks(), &mut joining.0, MAN_GETS, now),
                    go(
                        tanks,
                        formation.tank_ranks(),
                        &mut joining.1,
                        TANK_GETS,
                        now,
                    ),
                )
            };
            let is_close = |it: &Marcher| it.was.distance(here) <= STAYS_IN_SIGHT;
            let stays = known.is_some_and(|rank| rank.is_seen) && men.iter().any(is_close);
            let is_seen =
                who.0 == Side::Finns || is_real || stays || self.sector.any_finn_sees(formation.at);
            self.ranks.push(Rank {
                formation,
                men,
                tanks,
                is_seen,
            });
        }
        for (side, (men, _)) in [(Side::Finns, finns), (Side::Soviets, soviets)] {
            for there in men {
                self.sector.fell_on_his_way(side, there);
            }
        }
    }

    /// Someone fights these man by man from now on. Returns where they are, if they are near the player.
    pub(crate) fn takes_from_the_ranks(&mut self, who: Who) -> Option<Places> {
        let index = self.ranks.iter().position(|rank| rank.who() == who)?;
        let rank = self.ranks.swap_remove(index);
        Some(rank.places(self.sector.steps()))
    }

    /// Nobody fights these man by man any more, and they go on from where they are.
    pub(crate) fn go_back_to_the_ranks(&mut self, who: Who, places: Places) {
        let now = self.sector.steps();
        let mut rank = match self.ranks.iter().position(|rank| rank.who() == who) {
            Some(index) => self.ranks.swap_remove(index),
            None => Rank {
                formation: self.sector.formation_by_name(who),
                men: Vec::new(),
                tanks: Vec::new(),
                is_seen: true,
            },
        };
        rank.is_joined_by(places, now);
        self.ranks.push(rank);
    }

    /// Both sides of a fight that nobody fights man by man any more.
    pub(crate) fn leave_the_fight(
        &mut self,
        group: Option<usize>,
        platoon: usize,
        left: [Places; 2],
    ) {
        let [soviets, finns] = left;
        if let Some(group) = group {
            self.go_back_to_the_ranks((Side::Soviets, group), soviets);
        }
        self.go_back_to_the_ranks((Side::Finns, platoon), finns);
    }

    /// Soviets who have gone home or got past the line walk on.
    pub(crate) fn departed_walk_on(&mut self, group: usize, departed: Departed, site: Site) {
        if departed == Departed::default() {
            return;
        }
        let who = (Side::Soviets, group);
        let men = departed.men.iter().map(|(spot, _)| site.point(*spot));
        let tanks = departed.tanks.iter().map(|(spot, _)| site.point(*spot));
        self.go_back_to_the_ranks(who, (men.collect(), tanks.collect()));
        let rank = self.ranks.last_mut().expect("they have just joined it");
        let walk_on = |all: &mut [Marcher], departed: &[(Spot, bool)], pace: f32| {
            let new = all.len() - departed.len();
            for (it, (spot, goes_home)) in all[new..].iter_mut().zip(departed) {
                let metres = pace * UnitBattle::PIECE as f32;
                let on = if *goes_home { -metres } else { metres };
                it.at = site.point(Spot::new(spot.x, spot.z + on));
            }
        };
        walk_on(&mut rank.men, &departed.men, ATTACK);
        walk_on(&mut rank.tanks, &departed.tanks, DRIVE);
    }

    /// The player has hit someone who is drawn in the ranks.
    pub(crate) fn others_lose(&mut self, hit: Hit) {
        let who = (Side::Soviets, hit.number);
        if let Some(rank) = self.ranks.iter_mut().find(|rank| rank.who() == who) {
            rank.men.retain(|man| man.place != hit.place);
        }
        let of_a_neighbour = |it: &&mut crate::Neighbour| it.who().contains(&who);
        let battle = if self.met == Some(hit.number) && !self.awaits_a_wave() {
            Some(&mut self.war.battle)
        } else {
            let its = self.neighbours.iter_mut().find(of_a_neighbour);
            its.map(crate::Neighbour::battle_mut)
        };
        if let Some(battle) = battle {
            battle.loses_one_who_left();
            self.sector
                .lie_where_they_fell(std::iter::once((true, hit.at)));
        } else {
            self.sector.is_shot(hit);
        }
    }

    /// Some of those who will attack may have fallen already.
    pub(crate) fn counts_who_waits(&mut self) {
        if let Some(group) = self.met.filter(|_| self.awaits_a_wave()) {
            let its = &self.sector.soviets()[group];
            let left = (its.men, its.tanks);
            self.war.battle.expects(left);
            self.sector.expects_by_hand(self.platoon, left);
        }
    }

    /// The Soviets who attack the platoon set out from where they are.
    pub(crate) fn wave_sets_out(&mut self) {
        let sets_out = self.war.battle().next_wave_at() == self.war.steps() + 1;
        let Some(group) = self.met.filter(|_| sets_out) else {
            return;
        };
        self.band_goes_back(group);
        self.counts_who_waits();
        if let Some((men, tanks)) = self.takes_from_the_ranks((Side::Soviets, group)) {
            let spots = |all: Vec<Point>| all.into_iter().map(|at| self.site.spot(at)).collect();
            self.war.battle.comes_from = spots(men);
            self.war.battle.tanks_come_from = spots(tanks);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::NOON;
    use crate::soviets::Doing;
    use crate::war::steps_in;
    use crate::{Answer, Command, Seat};

    const PIECE: u64 = UnitBattle::PIECE;

    /// The leader of a squad with only one group of so many Soviets, who wait this far south of the platoon.
    fn with_soviets(metres: f32, men: usize) -> Front {
        let mut front = Front::of_a_squad_leader(1);
        front.sector.steps = NOON;
        front.war.goes_on_at(NOON);
        for group in &mut front.sector.army.groups {
            (group.men, group.tanks) = (0, 0);
        }
        let at = front.site.line();
        let group = &mut front.sector.army.groups[0];
        (group.men, group.doing, group.guards) = (men, Doing::Waiting(u64::MAX), false);
        group.at = Point {
            north: at.north - metres,
            ..at
        };
        front.ranks_go_on();
        front
    }

    fn places(front: &Front, part: f32) -> Vec<Point> {
        let all = front.others(part);
        let soviets = all.iter().filter(|it| it.formation.side == Side::Soviets);
        soviets.flat_map(|it| it.formation.men_in_it()).collect()
    }

    fn sum_of_ways(before: &[Point], after: &[Point]) -> f32 {
        let ways = before.iter().zip(after).map(|(a, b)| a.distance(*b));
        ways.fold(0.0, f32::max)
    }

    #[test]
    fn a_group_that_is_moved_far_goes_there_at_a_run() {
        let mut front = with_soviets(350.0, 30);
        front.sector.army.groups[0].at.east += 50.0;
        let before = places(&front, 0.0);
        assert_eq!(before.len(), 30);
        front.ranks_go_on();
        assert!(sum_of_ways(&before, &places(&front, 0.0)) < 0.1);
        // Halfway through a piece they have gone half of what they can run.
        front.sector.steps += PIECE / 2;
        let half = places(&front, 0.0);
        assert!((sum_of_ways(&before, &half) - 10.0).abs() < 0.1);
        assert!((sum_of_ways(&half, &places(&front, 1.0)) - 0.2).abs() < 0.01);
        let stride = &front.others(0.0)[0].strides[0];
        assert!((stride.0 - 4.0).abs() < 0.01, "{stride:?}");
        assert!((stride.1 - std::f32::consts::FRAC_PI_2).abs() < 0.01);
        for _ in 0..4 {
            front.sector.steps += PIECE;
            front.ranks_go_on();
        }
        let there: Vec<Point> = front.sector.formation_of_soviets(0).men_in_it().collect();
        front.sector.steps += PIECE;
        assert!(sum_of_ways(&there, &places(&front, 0.0)) < 0.1);
        assert!(front.others(0.0)[0].strides[0].0 < 0.01);
    }

    #[test]
    fn whoever_joins_another_group_walks_over_to_it() {
        let mut front = with_soviets(350.0, 20);
        let at = front.sector.army.groups[0].at;
        let other = &mut front.sector.army.groups[1];
        (other.men, other.doing) = (10, Doing::Waiting(u64::MAX));
        other.at = Point {
            east: at.east + 90.0,
            ..at
        };
        front.ranks_go_on();
        let before = places(&front, 0.0);
        assert_eq!(before.len(), 30);
        front.sector.army.groups[0].men = 30;
        front.sector.army.groups[1].men = 0;
        front.ranks_go_on();
        let after = places(&front, 0.0);
        assert_eq!(
            (front.others(0.0).len(), after.len()),
            (front.ranks.len(), 30)
        );
        for man in after {
            assert!(before.iter().any(|it| it.distance(man) < 0.1));
        }
    }

    #[test]
    fn whoever_falls_while_he_joins_another_group_lies_where_he_was() {
        for (joins, falls) in [(10, 2), (4, 0)] {
            let mut front = with_soviets(350.0, 20);
            let at = front.sector.army.groups[0].at;
            let other = &mut front.sector.army.groups[1];
            (other.men, other.doing) = (10, Doing::Waiting(u64::MAX));
            other.at = Point {
                east: at.east + 90.0,
                ..at
            };
            front.ranks_go_on();
            let before = places(&front, 0.0);
            front.sector.army.groups[1].men = 10 - joins;
            front.sector.army.groups[0].men = 20 + joins - falls;
            front.sector.soviets_fall(0, falls);
            front.ranks_go_on();
            let mut after = places(&front, 0.0);
            after.extend(front.others_dead().iter().map(|it| it.at));
            assert_eq!((before.len(), after.len()), (30, 30));
            for man in before {
                assert!(after.iter().any(|it| it.distance(man) < 0.1));
            }
        }
    }

    #[test]
    fn a_man_who_falls_on_his_way_lies_where_he_was() {
        let mut front = with_soviets(350.0, 30);
        front.sector.army.groups[0].at.east += 50.0;
        front.ranks_go_on();
        front.sector.steps += PIECE;
        let last = places(&front, 0.0)[29];
        front.sector.army.groups[0].men = 29;
        front.sector.soviets_fall(0, 1);
        assert!(front.others_dead()[0].at.distance(last) > 20.0);
        front.ranks_go_on();
        assert_eq!(places(&front, 0.0).len(), 29);
        assert!(front.others_dead()[0].at.distance(last) < 0.1);
    }

    #[test]
    fn a_whole_group_that_falls_lies_where_it_was_and_nobody_joins_another() {
        let mut front = with_soviets(350.0, 30);
        front.sector.army.groups[0].at.east += 50.0;
        front.ranks_go_on();
        front.sector.steps += PIECE;
        let last = places(&front, 0.0);
        front.sector.army.groups[0].men = 0;
        front.sector.soviets_fall(0, 30);
        front.ranks_go_on();
        assert!(places(&front, 0.0).is_empty());
        let dead: Vec<Point> = front.others_dead().iter().map(|it| it.at).collect();
        assert_eq!(dead.len(), 30);
        assert!(sum_of_ways(&last, &dead) < 0.1);
    }

    #[test]
    fn whoever_falls_as_a_fight_begins_lies_where_he_was() {
        let mut front = with_soviets(100.0, 50);
        let soviets = front.sector.soviets()[0].as_attackers();
        let battle = &mut front.war.battle;
        battle.will_be_attacked(NOON, soviets);
        battle.step(NOON, &mut front.random);
        let its = battle.fighters.iter_mut();
        let first = its.into_iter().find(|man| man.role.is_soviet());
        first.expect("they attack").fallen = true;
        let was: Vec<Spot> = (0..50).map(|man| Spot::new(man as f32, -90.0)).collect();
        battle.begins_from(Side::Soviets, (&was, &[]));
        let men = battle.fighters.iter().filter(|man| man.role.is_soviet());
        assert!(men.map(|man| man.spot).eq(was));
    }

    #[test]
    fn a_platoon_that_the_player_takes_over_begins_where_it_is_and_is_there_once() {
        let mut front = with_soviets(350.0, 30);
        let is_near = |it: &&Rank| it.formation.side == Side::Finns && it.men.len() > 20;
        let near = front.ranks.iter().find(is_near).expect("others are near");
        let (_, number) = near.who();
        let mut men = near.clone().places(front.sector.steps()).0;
        for man in &mut men {
            man.north -= 30.0;
        }
        front.takes_from_the_ranks((Side::Finns, number));
        front.go_back_to_the_ranks((Side::Finns, number), (men.clone(), Vec::new()));
        front.take(Seat::Platoon(number / PLATOONS, number % PLATOONS));
        let leader = front.site.point(front.war.battle().leader().spot);
        assert!(leader.distance(men[0]) < 0.1);
        let is_drawn = |front: &Front, number: usize| {
            let all = front.others(0.0);
            let mut finns = all.iter().filter(|it| it.formation.side == Side::Finns);
            finns.any(|it| it.formation.number == number)
        };
        assert!(!is_drawn(&front, number));
        // Leading the whole sector for a while changes nothing about that.
        let platoon = front.seat();
        front.take(Seat::BranchGeneral);
        assert!(front.others(0.0).is_empty());
        front.take(platoon);
        assert!(!is_drawn(&front, number) && !front.others(0.0).is_empty());
    }

    #[test]
    fn whoever_the_player_hits_is_gone_from_the_ranks() {
        let mut front = with_soviets(350.0, 30);
        let group = &front.others(0.0)[0].formation;
        let hit = group.hit(4);
        front.others_lose(hit);
        assert_eq!(
            (places(&front, 0.0).len(), front.sector.soviets()[0].men),
            (29, 29)
        );
        assert!(
            places(&front, 0.0)
                .iter()
                .all(|it| it.distance(hit.at) > 1.0)
        );
        front.ranks_go_on();
        assert_eq!(places(&front, 0.0).len(), 29);
    }

    #[test]
    fn soviets_behind_a_barrage_come_closer_in_time_and_nobody_jumps() {
        let mut front = with_soviets(200.0, 50);
        front.looks_for_bands();
        front.met = Some(0);
        let soviets = front.sector.soviets()[0].as_attackers();
        front.war.is_attacked_by(soviets, true);
        let away = |front: &Front| {
            let at = front.formation((Side::Soviets, 0)).at;
            front.site.line().distance(at)
        };
        assert!((away(&front) - 200.0).abs() < 0.1 && front.awaits_a_wave());
        front
            .war
            .goes_on_at(front.war.battle().next_wave_at() - steps_in(30));
        let close = away(&front);
        assert!((70.0..120.0).contains(&close), "{close}");
        // Two of them fall before they set out.
        front.bands[0].battle_mut().fighters[1].fallen = true;
        front.bands[0].battle_mut().fighters[2].fallen = true;
        let band = &front.bands[0];
        let men = band.battle().fighters()[3..].iter();
        let before: Vec<Point> = men.map(|man| band.site().point(man.spot)).collect();
        front.bands_lose_their_fallen();
        front.war.goes_on_at(front.war.battle().next_wave_at() - 1);
        front.wave_sets_out();
        assert!(front.bands.is_empty());
        front.war.step();
        assert!(!front.awaits_a_wave());
        let men = front.war.battle().fighters().iter();
        let men = men.filter(|man| man.role.is_soviet());
        let after: Vec<Point> = men.map(|man| front.site.point(man.spot)).collect();
        assert_eq!(after.len(), 48);
        assert!(sum_of_ways(&before, &after) < 1.0);
    }

    #[test]
    fn soviets_who_have_left_a_fight_walk_on_and_can_still_be_hit() {
        let mut front = with_soviets(100.0, 50);
        front.met = Some(0);
        let soviets = front.sector.soviets()[0].as_attackers();
        front.war.is_attacked_by(soviets, false);
        front.wave_sets_out();
        front.war.step();
        assert!(places(&front, 0.0).is_empty());
        let gone = [
            (Spot::new(3.0, -90.0), true),
            (Spot::new(-3.0, 50.0), false),
        ];
        let departed = Departed {
            men: gone.to_vec(),
            tanks: gone.to_vec(),
        };
        front.departed_walk_on(0, departed, front.site);
        for _ in 0..2 {
            front.sector.steps += PIECE;
            front.ranks_go_on();
        }
        let now: Vec<Spot> = places(&front, 0.0)
            .iter()
            .map(|at| front.site.spot(*at))
            .collect();
        let went = now.iter().map(|spot| spot.z).collect::<Vec<_>>();
        assert!(
            (went[0] + 104.0).abs() < 0.1 && (went[1] - 64.0).abs() < 0.1,
            "{went:?}"
        );
        let others = front.others(0.0);
        let its = others.iter().find(|it| it.formation.side == Side::Soviets);
        let tanks = its.expect("they are there").formation.tanks_in_it();
        let tanks: Vec<f32> = tanks.map(|at| front.site.spot(at).z).collect();
        let drove = 2.0 * DRIVE * PIECE as f32;
        assert!(
            (tanks[0] + 90.0 + drove).abs() < 0.1 && (tanks[1] - 50.0 - drove).abs() < 0.1,
            "{tanks:?}"
        );
        let left = front.war.battle().wave_left().0;
        let hit = front
            .others(0.0)
            .into_iter()
            .find(|it| it.formation.side == Side::Soviets);
        let hit = hit.expect("they are there").formation.hit(0);
        front.others_lose(hit);
        assert_eq!(front.war.battle().wave_left().0, left - 1);
        assert_eq!(
            (places(&front, 0.0).len(), front.others_dead().len()),
            (1, 1)
        );
        // The sector counts them once the fight is over.
        assert_eq!(front.sector.soviets()[0].men, 50);
    }

    /// Everyone near the player who still stands, wherever the game keeps him, and everyone who fell.
    fn soviets_near(front: &Front) -> (Vec<Point>, Vec<Point>) {
        let mut alive = places(front, 0.0);
        let mut fallen: Vec<Point> = front.others_dead().iter().map(|it| it.at).collect();
        let bands = front.bands().iter().map(|it| (it.battle(), it.site()));
        let fights = front.neighbours().iter().map(|it| (it.battle(), it.site()));
        let own = (front.war().battle(), front.site());
        for (battle, site) in fights.chain(bands).chain([own]) {
            alive.extend(left_in(battle, site)[0].0.clone());
            let men = battle.fighters().iter().filter(|man| man.fallen);
            fallen.extend(men.map(|man| site.point(man.spot)));
        }
        (alive, fallen)
    }

    #[test]
    fn no_soviet_near_the_player_ever_vanishes_or_jumps() {
        const FURTHEST: f32 = 5.0;
        let follows = |seed: u64| {
            let mut front = Front::of_a_general(seed);
            while front.sector.steps() < steps_in((8 * 60 + 15) * 60) {
                front.step();
            }
            front.take(Seat::Squad(4, 0, 1));
            front.command(Command::Answer(Answer::Obey));
            let (mut before, _) = soviets_near(&front);
            let mut fought = 0;
            for _ in 0..18 * 60 {
                for _ in 0..steps_in(1) {
                    front.step();
                }
                if front.war().ending().is_some() {
                    break;
                }
                let here = front.player_at();
                let (alive, fallen) = soviets_near(&front);
                for man in before.iter().filter(|it| it.distance(here) < 300.0) {
                    let mut all = alive.iter().chain(&fallen);
                    assert!(
                        all.any(|it| it.distance(*man) < FURTHEST),
                        "{seed} {}: {man:?} vanished {:.0} m away",
                        front.sector.steps(),
                        man.distance(here)
                    );
                }
                fought += usize::from(front.war().battle().is_attacked());
                before = alive;
            }
            fought
        };
        let fought = std::thread::scope(|scope| {
            let all = [467_873_116, 21].map(|seed| scope.spawn(move || follows(seed)));
            all.map(|it| it.join().expect("nobody vanished"))
        });
        assert!(fought.iter().all(|seconds| *seconds > 60), "{fought:?}");
    }
}
