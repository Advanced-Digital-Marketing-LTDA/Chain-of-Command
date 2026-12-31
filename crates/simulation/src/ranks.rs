//! Where every man near the player is who is in no fight man by man. Whoever takes a group over begins with
//! its men where they are, and whoever is left of a fight goes on from there, so nobody ever jumps.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::battle::{ATTACK, Battle, NEAREST_START, pace};
use crate::footwork::{FASTEST, LOOKS_WITHIN, March, RUSHES_WITHIN, Stance, Stride};
use crate::people::{Class, Event, Owner, Person, Sample, Seen};
use crate::scene::{Standing, Wreck};
use crate::sector::Sector;
use crate::tank::DRIVE;
use crate::terrain::Point;
use crate::trace::{self, What};
use crate::{Formation, Front, Hit, Model, PLATOONS, Role, Side, Site, Spot, UnitBattle};

/// Everyone this close to the player has a place of his own, in metres.
const WITHIN: f32 = 1_300.0;
/// How far a man or a tank gets at most until the sector goes on, in metres.
const MAN_GETS: f32 = pace(FASTEST) * UnitBattle::PIECE as f32;
const TANK_GETS: f32 = DRIVE * UnitBattle::PIECE as f32;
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
    person: Person,
    /// His place in the ranks.
    place: usize,
    was: Point,
    /// Where he is one piece later.
    at: Point,
    since: u64,
    /// When he sets off and is there, as parts of a piece.
    sets_off: f32,
    arrives: f32,
    /// How he kept himself until he sets off, and how he does once he is there.
    before: Stance,
    then: Stance,
}

impl Marcher {
    fn stands(place: usize, at: Point, since: u64) -> Self {
        Self {
            person: Person::default(),
            place,
            was: at,
            at,
            since,
            sets_off: 0.0,
            arrives: 1.0,
            before: Stance::Up,
            then: Stance::Up,
        }
    }

    /// Where he is so far into this step.
    fn now(&self, step: u64, part: f32) -> Point {
        self.was.towards(self.at, self.part_done(step, part))
    }

    /// How much of his way is behind him.
    fn part_done(&self, step: u64, part: f32) -> f32 {
        let steps = step.saturating_sub(self.since) as f32 + part;
        let part = steps / UnitBattle::PIECE as f32;
        ((part - self.sets_off) / (self.arrives - self.sets_off)).clamp(0.0, 1.0)
    }

    /// Metres a second.
    fn speed(&self, step: u64, part: f32) -> f32 {
        let done = self.part_done(step, part);
        let is_there = done >= 1.0;
        let waits = done <= 0.0 && self.sets_off > 0.0;
        if is_there || waits {
            return 0.0;
        }
        let seconds = UnitBattle::SECONDS as f32 * (self.arrives - self.sets_off);
        self.was.distance(self.at) / seconds
    }

    fn stance(&self, step: u64, part: f32) -> Stance {
        let done = self.part_done(step, part);
        if done >= 1.0 || self.was == self.at {
            self.then
        } else if done <= 0.0 && self.sets_off > 0.0 {
            self.before
        } else {
            Stance::Up
        }
    }

    /// He does as he has decided for this piece.
    fn takes(self, stride: Stride, furthest: f32, now: u64) -> Self {
        let before = self.stance(now, 0.0);
        Self {
            sets_off: stride.sets_off,
            arrives: stride.arrives,
            before,
            then: stride.then,
            ..self.goes_to(stride.to, stride.reaches(furthest), now)
        }
    }

    fn goes_to(self, place: Point, furthest: f32, now: u64) -> Self {
        let was = self.now(now, 0.0);
        let away = was.distance(place);
        Self {
            was,
            at: was.towards(place, (furthest / away.max(furthest)).min(1.0)),
            since: now,
            sets_off: 0.0,
            arrives: 1.0,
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
            sets_off: 0.0,
            arrives: 1.0,
            then: Stance::Up,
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
    /// Where its middle was one piece ago.
    was_at: Point,
}

/// A group as it is seen at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Others {
    pub formation: Formation,
    /// How fast each of its men goes, in metres a second, and in which direction, as a bearing.
    pub strides: Vec<(f32, f32)>,
}

/// Who is where on the map.
pub(crate) type Placed = (Person, Point);
/// The men and the tanks of a fight or a group.
pub(crate) type Places = (Vec<Placed>, Vec<Placed>);

/// Whose men and tanks, by their place in the ranks, are too far off to be told apart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Held {
    who: Who,
    men: Vec<(usize, Person)>,
    tanks: Vec<(usize, Person)>,
}

impl Held {
    fn of(rank: &Rank) -> Self {
        let places = |all: &[Marcher]| all.iter().map(|it| (it.place, it.person)).collect();
        Self {
            who: rank.who(),
            men: places(&rank.men),
            tanks: places(&rank.tanks),
        }
    }

    fn everyone(&self) -> impl Iterator<Item = Person> {
        self.men.iter().chain(&self.tanks).map(|one| one.1)
    }
}

/// Where each tank in the ranks looks, and what it is.
fn looks(ranks: &[Rank]) -> BTreeMap<Person, (f32, Model)> {
    let all = ranks.iter().flat_map(|rank| {
        let its = &rank.formation;
        let tanks = rank.tanks.iter().enumerate();
        tanks.map(|(index, tank)| (tank.person, (its.faces, its.model_of(index))))
    });
    all.collect()
}

/// Those who go over to other groups, by their side.
#[derive(Default)]
struct Joining {
    finns: Places,
    soviets: Places,
}

impl Joining {
    fn of(&mut self, side: Side) -> &mut Places {
        match side {
            Side::Finns => &mut self.finns,
            Side::Soviets => &mut self.soviets,
        }
    }
}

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
                stance: it.stance(step, part),
            })
            .collect()
        };
        let stride = |man: &Marcher| (man.speed(step, part), Site::bearing(man.was, man.at));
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

    /// Whoever is real elsewhere has left these behind, and they go on as they went.
    fn goes_on(self, formation: Formation, now: u64) -> Self {
        let on = |all: Vec<Marcher>| all.into_iter().map(|it| it.goes_on(now)).collect();
        Self {
            men: on(self.men),
            tanks: on(self.tanks),
            formation,
            ..self
        }
    }

    /// Everyone goes for his place in the group as the sector has it now.
    fn goes_after(self, joining: &mut Places, march: &March) -> Self {
        let (formation, now) = (march.formation.clone(), march.now);
        let (men, tanks) = (formation.ranks(), formation.tank_ranks());
        let on_foot = |here: (Point, Stance), place: Standing| march.stride(here, place);
        let drives = |_: (Point, Stance), place: Standing| Stride::straight_to(place.at);
        Self {
            men: go(&self.men, men, &mut joining.0, (MAN_GETS, on_foot), now),
            tanks: go(&self.tanks, tanks, &mut joining.1, (TANK_GETS, drives), now),
            formation,
            ..self
        }
    }

    /// Its men and tanks in the order of their places.
    fn places(mut self, now: u64) -> Places {
        let all = |of: &mut Vec<Marcher>| {
            of.sort_by_key(|it| it.place);
            of.iter().map(|it| (it.person, it.now(now, 0.0))).collect()
        };
        (all(&mut self.men), all(&mut self.tanks))
    }

    /// These join it where they are, and take the first free places.
    fn is_joined_by(&mut self, (men, tanks): Places, now: u64) {
        let joins = |all: &mut Vec<Marcher>, new: Vec<Placed>, gaps: &[usize]| {
            for (person, at) in new {
                let is_free = |place: &usize| {
                    !gaps.contains(place) && all.iter().all(|it| it.place != *place)
                };
                let place = (0..).find(is_free).expect("there is always another place");
                all.push(Marcher {
                    person,
                    ..Marcher::stands(place, at, now)
                });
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
    joining: &mut Vec<Placed>,
    (furthest, stride): (f32, impl Fn((Point, Stance), Standing) -> Stride),
    now: u64,
) -> Vec<Marcher> {
    let first = before.first().map(|it| it.now(now, 0.0));
    let goes = |place: Standing| {
        let known = before.iter().find(|it| it.place == place.place).copied();
        let from = known.unwrap_or_else(|| {
            let away = |it: &Placed| it.1.distance(place.at);
            let all = joining.iter().enumerate();
            let nearest = all.min_by(|a, b| away(a.1).total_cmp(&away(b.1)));
            let nearest = nearest.map(|(index, _)| index);
            let joins = nearest.map(|index| joining.swap_remove(index));
            let (person, from) =
                joins.unwrap_or_else(|| (Person::default(), first.unwrap_or(place.at)));
            Marcher {
                person,
                ..Marcher::stands(place.place, from, now)
            }
        });
        let here = (from.now(now, 0.0), from.stance(now, 0.0));
        from.takes(stride(here, place), furthest, now)
    };
    places.map(goes).collect()
}

/// The Soviets and the men of the platoon who still stand in a battle.
pub(crate) fn left_in(battle: &Battle, site: &Site) -> [Places; 2] {
    let men_who = |is_its: fn(Role) -> bool| -> Vec<Placed> {
        let its = battle.men_left().filter(|man| is_its(man.role));
        its.map(|man| (man.person, site.point(man.spot))).collect()
    };
    let tanks = battle
        .tanks_left()
        .map(|tank| (tank.person, site.point(tank.spot)))
        .collect();
    [
        (men_who(Role::is_soviet), tanks),
        (men_who(Role::is_in_the_platoon), Vec::new()),
    ]
}

/// Soviets who have left a battle, and in which direction they go on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Departed {
    pub men: Vec<(Person, Spot, bool)>,
    pub tanks: Vec<(Person, Spot, bool)>,
}

impl Sector {
    fn formation_by_name(&self, (side, number): Who) -> Formation {
        match side {
            Side::Soviets => self.formation_of_soviets(number),
            Side::Finns => match self.tanks_by_number(number) {
                Some(company) => self.formation_of_tanks(company),
                None => self.formation_of((number / PLATOONS, number % PLATOONS)),
            },
        }
    }

    fn everyone_there(&self) -> Vec<Who> {
        let groups = self.soviets().iter().enumerate();
        let groups = groups.filter(|(_, group)| group.is_there());
        let soviets = groups.map(|(number, _)| (Side::Soviets, number));
        let platoons = self.every_platoon().filter(|it| self.platoon(*it).men > 0);
        let finns = platoons.map(|(unit, index)| (Side::Finns, unit * PLATOONS + index));
        let tanks = self.tanks_left();
        let tanks = tanks.map(|company| (Side::Finns, self.number_of_tanks(company)));
        soviets.chain(finns).chain(tanks).collect()
    }
}

impl Front {
    /// Everyone in the ranks now, and everyone who is too far off to be told apart.
    pub(crate) fn everyone_in_the_ranks(&self) -> impl Iterator<Item = Sample> {
        let step = self.sector.steps();
        let ranks = self.ranks.iter().chain(&self.runaways);
        let ranks = ranks.flat_map(move |rank| {
            let (side, number) = rank.who();
            let seen = if rank.is_seen {
                Seen::Drawn
            } else {
                Seen::Unseen
            };
            let sample = move |class| {
                move |it: &Marcher| Sample {
                    person: it.person,
                    at: it.now(step, 0.0),
                    class,
                    fallen: false,
                    owner: Owner::Ranks(side, number),
                    seen,
                }
            };
            let men = rank.men.iter().map(sample(Class::Man));
            men.chain(rank.tanks.iter().map(sample(Class::Tank)))
        });
        let held = self.held.iter().flat_map(move |held| {
            let (side, number) = held.who;
            let at = self.sector.formation_by_name(held.who).at;
            let sample = move |class| {
                move |it: &(usize, Person)| Sample {
                    person: it.1,
                    at,
                    class,
                    fallen: false,
                    owner: Owner::Ranks(side, number),
                    seen: Seen::FarOff,
                }
            };
            let men = held.men.iter().map(sample(Class::Man));
            men.chain(held.tanks.iter().map(sample(Class::Tank)))
        });
        ranks.chain(held)
    }

    /// Those in the ranks who have no name yet are given one.
    pub(crate) fn names_the_ranks(&mut self, mut name: impl FnMut(&mut Person)) {
        for rank in &mut self.ranks {
            for it in rank.men.iter_mut().chain(&mut rank.tanks) {
                name(&mut it.person);
            }
        }
    }

    /// Everyone near the player who is in no fight man by man, so far into this step.
    pub fn others(&self, part: f32) -> Vec<Others> {
        let step = self.sector.steps();
        let all = self.ranks.iter().chain(&self.runaways);
        let seen = all.filter(|rank| rank.is_seen);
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
        let mut joining = self.who_goes_over(&before, &there, &real);
        let holes = self.holes();
        // Groups that are no more have nobody left to hold.
        let held = std::mem::take(&mut self.held).into_iter();
        let (held, gone): (Vec<_>, Vec<_>) = held.partition(|it| there.contains(&it.who));
        self.held = held;
        self.have_left(gone.iter().flat_map(Held::everyone));
        for who in there {
            let formation = self.formation(who);
            let known = before.iter().find(|rank| rank.who() == who);
            let is_real = real.contains(&who);
            if is_real && known.is_none() || formation.at.distance(here) > WITHIN {
                match known {
                    Some(rank) if !is_real => self.holds(Held::of(rank), &formation),
                    Some(_) => {}
                    // Those who are fought man by man from now on are others.
                    None => {
                        if let Some(held) = self.held_no_longer(who) {
                            if is_real {
                                self.have_left(held.everyone());
                            } else {
                                self.holds(held, &formation);
                            }
                        }
                    }
                }
                continue;
            }
            let rank = known.cloned().unwrap_or(Rank {
                formation: formation.clone(),
                men: Vec::new(),
                tanks: Vec::new(),
                is_seen: false,
                was_at: formation.at,
            });
            let new = if is_real {
                rank.goes_on(formation, now)
            } else {
                let march = March {
                    ground: &self.sector.land.ground,
                    from: rank.formation.at,
                    now,
                    in_danger: self.is_in_danger(&formation),
                    is_close: formation.at.distance(here) <= LOOKS_WITHIN,
                    holes: &holes,
                    formation: &formation,
                };
                let mut rank = Rank {
                    was_at: march.from,
                    ..rank.goes_after(joining.of(who.0), &march)
                };
                if known.is_none() {
                    self.holds_no_more(&mut rank);
                }
                rank
            };
            let is_seen = is_real || self.is_in_sight(&new);
            self.ranks.push(Rank { is_seen, ..new });
        }
        self.nobody_takes(joining, &before);
        self.runaways_run_on();
    }

    /// Those who are left over have fallen on their way or run, and their tanks stay where they are.
    fn nobody_takes(&mut self, mut joining: Joining, before: &[Rank]) {
        let looks = looks(before);
        for side in [Side::Finns, Side::Soviets] {
            for (person, there) in std::mem::take(&mut joining.of(side).0) {
                if !self.sector.fell_on_his_way(side, person, there) {
                    self.runs_off(before, person, there);
                }
            }
            // No group has a use for these tanks any more.
            for (person, at) in std::mem::take(&mut joining.of(side).1) {
                let (faces, model) = looks[&person];
                let wreck = Wreck {
                    person,
                    at,
                    faces,
                    model,
                };
                self.sector.dead_mut().is_wrecked(wreck);
            }
        }
    }

    /// Nobody of his side has fallen and no group has a use for him: he has run.
    fn runs_off(&mut self, before: &[Rank], person: Person, there: Point) {
        let is_him = |man: &&Marcher| man.person == person;
        let (former, man) = before
            .iter()
            .find_map(|rank| Some((rank, rank.men.iter().find(is_him)?)))
            .expect("he was in the ranks");
        let its = |rank: &Rank| rank.who() == former.who();
        let index = self.runaways.iter().position(its).unwrap_or_else(|| {
            let (side, number) = former.who();
            // Whatever their group does, such as lie in a trench or shoot, they don't do any more.
            let they_run = Formation::of(side, number, 0, former.formation.at);
            self.runaways.push(Rank {
                formation: Formation {
                    have_run: true,
                    faces: match side {
                        Side::Finns => 0.0,
                        Side::Soviets => std::f32::consts::PI,
                    },
                    ..they_run
                },
                men: Vec::new(),
                tanks: Vec::new(),
                ..*former
            });
            self.runaways.len() - 1
        });
        let men = &mut self.runaways[index].men;
        // Someone who ran before him may have had the same place.
        let is_free = |place: &usize| men.iter().all(|it| it.place != *place);
        let place = (man.place..).find(is_free);
        men.push(Marcher {
            person,
            ..Marcher::stands(
                place.expect("there is always another place"),
                there,
                self.sector.steps(),
            )
        });
    }

    /// Those who have run go on to the rear, until they are too far off to be told apart or have left the
    /// map.
    fn runaways_run_on(&mut self) {
        let now = self.sector.steps();
        let here = self.player_at();
        let ground = &self.sector.land.ground;
        let mut gone = Vec::new();
        let mut runaways = std::mem::take(&mut self.runaways);
        for rank in &mut runaways {
            let rear = match rank.formation.side {
                Side::Finns => MAN_GETS,
                Side::Soviets => -MAN_GETS,
            };
            rank.men.retain_mut(|man| {
                let at = man.now(now, 0.0);
                let on = ground.within(Point {
                    north: at.north + rear,
                    ..at
                });
                let is_gone = on == at || at.distance(here) > WITHIN;
                if is_gone {
                    gone.push(man.person);
                } else {
                    *man = man.takes(Stride::straight_to(on), MAN_GETS, now);
                }
                !is_gone
            });
        }
        runaways.retain(|rank| !rank.men.is_empty());
        for rank in &mut runaways {
            // Their old group may be somewhere else.
            rank.formation.at = rank.at(now, 0.0).formation.at;
            rank.is_seen = self.is_in_sight(rank);
        }
        self.runaways = runaways;
        self.have_left(gone);
    }

    /// These are too far off now to be told apart. Whoever has no place any more has gone.
    fn holds(&mut self, mut held: Held, formation: &Formation) {
        let men: Vec<usize> = formation.ranks().map(|it| it.place).collect();
        let tanks: Vec<usize> = formation.tank_ranks().map(|it| it.place).collect();
        let mut gone = Vec::new();
        for (all, places) in [(&mut held.men, men), (&mut held.tanks, tanks)] {
            let (stays, goes): (Vec<_>, Vec<_>) =
                all.iter().partition(|one| places.contains(&one.0));
            *all = stays;
            gone.extend(goes.iter().map(|one| one.1));
        }
        self.have_left(gone);
        self.held.retain(|it| it.who != held.who);
        self.held.push(held);
    }

    fn held_no_longer(&mut self, who: Who) -> Option<Held> {
        let index = self.held.iter().position(|it| it.who == who)?;
        Some(self.held.swap_remove(index))
    }

    /// These are gone for good.
    fn have_left(&mut self, people: impl IntoIterator<Item = Person>) {
        if let Some(log) = &mut self.log {
            log.extend(people.into_iter().map(Event::Left));
        }
    }

    /// Whoever was held is who they were.
    fn holds_no_more(&mut self, rank: &mut Rank) {
        let Some(held) = self.held_no_longer(rank.who()) else {
            return;
        };
        let are = |all: &mut [Marcher], held: &[(usize, Person)]| {
            for it in all.iter_mut().filter(|it| it.person == Person::default()) {
                let known = held.iter().find(|one| one.0 == it.place);
                it.person = known.map(|one| one.1).unwrap_or_default();
            }
        };
        are(&mut rank.men, &held.men);
        are(&mut rank.tanks, &held.tanks);
        // Someone from another group may have their place by now.
        let back = rank.men.iter().chain(&rank.tanks);
        let back: Vec<Person> = back.map(|it| it.person).collect();
        self.have_left(held.everyone().filter(|person| !back.contains(person)));
    }

    /// Where shells have left holes around the platoon, on the map.
    pub(crate) fn holes(&self) -> Vec<Point> {
        let craters = self.war.craters().iter();
        craters
            .map(|it| self.site.point(Spot::new(it.x, it.z)))
            .collect()
    }

    /// Whoever fights around here can use them.
    pub(crate) fn everyone_knows_the_holes(&mut self) {
        let holes = self.holes();
        for it in &mut self.neighbours {
            it.battle_mut().holes.clone_from(&holes);
        }
        self.war.battle.holes = holes;
    }

    /// Whether anyone of the other side is close to these.
    pub(crate) fn is_in_danger(&self, formation: &Formation) -> bool {
        let at = formation.at;
        match formation.side {
            Side::Finns => self.sector.soviets_within(RUSHES_WITHIN, at),
            Side::Soviets => {
                let is_near = |it: &Point| it.distance(at) <= RUSHES_WITHIN;
                let mut platoons = self
                    .sector
                    .every_platoon()
                    .map(|it| self.sector.platoon(it));
                is_near(&self.player_at())
                    || platoons.any(|platoon| platoon.men > 0 && is_near(&platoon.at))
            }
        }
    }

    /// Finns always are, and so is whoever was in sight and is still close.
    fn is_in_sight(&self, rank: &Rank) -> bool {
        let here = self.player_at();
        let is_close = |it: &Marcher| it.was.distance(here) <= STAYS_IN_SIGHT;
        let stays = rank.is_seen && rank.men.iter().any(is_close);
        let formation = &rank.formation;
        formation.side == Side::Finns || stays || self.sector.any_finn_sees(formation.at)
    }

    /// Those whose group has gone or has fewer men or tanks now go over to others, except for the fallen.
    fn who_goes_over(&mut self, before: &[Rank], there: &[Who], real: &[Who]) -> Joining {
        let now = self.sector.steps();
        let mut joining = Joining::default();
        let is_left = |who: &Who| there.contains(who) && real.contains(who);
        for rank in before.iter().filter(|rank| !is_left(&rank.who())) {
            let who = rank.who();
            let (mut left, mut tanks_left) = (Vec::new(), Vec::new());
            if there.contains(&who) {
                let formation = self.formation(who);
                left.extend(formation.ranks().map(|it| it.place));
                tanks_left.extend(formation.tank_ranks().map(|it| it.place));
            }
            let tanks = rank.tanks.iter();
            let tanks = tanks.filter(|tank| !tanks_left.contains(&tank.place));
            let tanks = tanks.map(|it| (it.person, it.now(now, 0.0)));
            joining.of(who.0).1.extend(tanks);
            for man in rank.men.iter().filter(|man| !left.contains(&man.place)) {
                let at = man.now(now, 0.0);
                if !self.sector.fell_there(who, man.place, man.person, at) {
                    joining.of(who.0).0.push((man.person, at));
                }
            }
        }
        joining
    }

    /// Someone fights these man by man from now on. Returns where they are, if they are near the player.
    pub(crate) fn takes_from_the_ranks(&mut self, who: Who) -> Option<Places> {
        let index = self.ranks.iter().position(|rank| rank.who() == who)?;
        let rank = self.ranks.swap_remove(index);
        Some(rank.places(self.sector.steps()))
    }

    /// Where the middle of these was when the sector went on last.
    pub(crate) fn was_at(&self, who: Who) -> Option<Point> {
        let mut ranks = self.ranks.iter();
        ranks.find(|rank| rank.who() == who).map(|it| it.was_at)
    }

    /// Nobody fights these man by man any more, and they go on from where they are.
    pub(crate) fn go_back_to_the_ranks(&mut self, who: Who, places: Places) {
        let now = self.sector.steps();
        let mut rank = match self.ranks.iter().position(|rank| rank.who() == who) {
            Some(index) => self.ranks.swap_remove(index),
            None => {
                let formation = self.sector.formation_by_name(who);
                Rank {
                    was_at: formation.at,
                    formation,
                    men: Vec::new(),
                    tanks: Vec::new(),
                    is_seen: true,
                }
            }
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
        let placed = |it: &(Person, Spot, bool)| (it.0, site.point(it.1));
        let men = departed.men.iter().map(placed);
        let tanks = departed.tanks.iter().map(placed);
        self.go_back_to_the_ranks(who, (men.collect(), tanks.collect()));
        let rank = self.ranks.last_mut().expect("they have just joined it");
        let walk_on = |all: &mut [Marcher], departed: &[(Person, Spot, bool)], pace: f32| {
            let new = all.len() - departed.len();
            for (it, (_, spot, goes_home)) in all[new..].iter_mut().zip(departed) {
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
        let shooter = trace::Who::Platoon(self.platoon.0, self.platoon.1);
        self.sector.trace.acts_as_the_player();
        let what = match hit.side {
            Side::Finns => What::HitsAnOwnMan,
            Side::Soviets => What::ShootsAt(hit.number),
        };
        let shot = self.sector.decides(shooter, what);
        self.sector.trace.has_acted();
        let who = (hit.side, hit.number);
        let mut person = Person::default();
        let all = if hit.had_run {
            &mut self.runaways
        } else {
            &mut self.ranks
        };
        if let Some(rank) = all.iter_mut().find(|rank| rank.who() == who)
            && let Some(index) = rank.men.iter().position(|man| man.place == hit.place)
        {
            person = rank.men.remove(index).person;
        }
        if hit.had_run {
            // His group has lost him already.
            self.runaways.retain(|rank| !rank.men.is_empty());
            let is_soviet = hit.side == Side::Soviets;
            self.sector
                .lie_where_they_fell(std::iter::once((is_soviet, person, hit.at)));
            return;
        }
        if hit.side == Side::Finns {
            let platoon = (hit.number / PLATOONS, hit.number % PLATOONS);
            self.sector.finn_falls(platoon, (person, hit.at), &[shot]);
            return;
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
                .lie_where_they_fell(std::iter::once((true, person, hit.at)));
        } else {
            self.sector.is_shot(hit, person, &[shot]);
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
            let spots = |all: Vec<Placed>| {
                let spot = |(person, at)| (person, self.site.spot(at));
                all.into_iter().map(spot).collect()
            };
            self.war.battle.comes_from = spots(men);
            self.war.battle.tanks_come_from = spots(tanks);
        }
    }
}

#[cfg(test)]
mod tests;
