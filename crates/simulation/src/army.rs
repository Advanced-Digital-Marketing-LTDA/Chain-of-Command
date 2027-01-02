use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::MEN_IN_A_WAVE;
use crate::commander::{Aim, Commander, SCOUTS_LOOK_AT, Sender, Target, matters, targets};
use crate::day::{DAY, HOUR};
use crate::high_command::Effort;
use crate::points::{Holders, Side, TAKEN_WITHIN};
use crate::replacements::Replacements;
use crate::skill;
use crate::soviets::{Doing, Group, Plan};
use crate::supply::{Books, Stores};
use crate::tactics::{Mastery, SovietTactics};
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Land, Place, SeededRandom};

/// Groups that move together, in a detachment, go side by side, this far apart.
const IN_A_DETACHMENT: usize = 3;
const SIDE_BY_SIDE: f32 = 180.0;
/// This close to the base, anyone can be told at once.
const NEAR_THE_BASE: f32 = 800.0;
/// Groups of a detachment this close to each other attack together under a good commander.
const ATTACKS_AS_ONE_WITHIN: f32 = 500.0;
/// How far from the middle of its part of the front a detachment can cross it.
const TO_EITHER_SIDE: f32 = 150.0;
/// How far before the front a detachment gathers, in metres.
const GATHERS_BEFORE_IT: RangeInclusive<f32> = 450.0..=750.0;
/// How far before or behind its base a new detachment gets ready, in metres.
const AROUND_THE_BASE: f32 = 300.0;
/// When each wave sets out for the woods in front of the line.
const FIRST_LIGHT: u64 = 7 * HOUR + HOUR / 3;
const WAVES_SET_OUT: [RangeInclusive<u64>; 3] = [
    FIRST_LIGHT..=FIRST_LIGHT + steps_in(10 * 60),
    FIRST_LIGHT + steps_in(70 * 60)..=FIRST_LIGHT + steps_in(110 * 60),
    FIRST_LIGHT + steps_in(150 * 60)..=FIRST_LIGHT + steps_in(190 * 60),
];
/// Chance that a detachment attacks by surprise in the night, from the second day on, and when it
/// sets out.
const ATTACKS_BY_NIGHT: f32 = 0.35;
const SETS_OUT_BY_NIGHT: RangeInclusive<u64> = HOUR..=3 * HOUR;
/// Chance that a detachment goes for the supplies of the Finns, and that one that doesn't goes for the
/// day's main target.
const RAIDS: f32 = 0.1;
const MAIN_TARGET: f32 = 0.7;

/// So many times the men of the first echelon can attack at once under the best leaders.
const BRINGS_UP: f32 = 2.25;

/// Attacks that have cost this part of their men and taken nothing are called off, for so many days. The
/// best leaders keep their men going until this much more has fallen. Every further time that they have
/// taken nothing, they prepare twice as long for the next attack. The best leaders need only this part of the
/// time of the worst.
const CALLED_OFF_AT: f32 = 0.03;
const WELL_LED: f32 = 0.2;
const CALLED_OFF_FOR: f32 = 10.0;
const READY_SOONER: f32 = 0.2;

/// What their attacks have cost since they last held more places than ever before, or rested.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Toll {
    lost_until_then: usize,
    held: usize,
    rests_until: u64,
    /// How often they were called off since they last took something.
    failed: u32,
    /// Whether they have been at the main line.
    got_there: bool,
}

impl Toll {
    /// Whether they rest now. So many have fallen since the first day, so many are left under these
    /// leaders, and they hold so many places.
    fn makes_them_rest(
        &mut self,
        lost: usize,
        (left, leaders): (usize, Mastery),
        held: usize,
        now: u64,
    ) -> bool {
        let since = lost - self.lost_until_then;
        // A place that goes back and forth counts only once.
        if held > self.held {
            (self.lost_until_then, self.held) = (lost, held);
            (self.rests_until, self.failed) = (now, 0);
        } else if now < self.rests_until {
            // Whoever falls while the last ones come back is no new attack.
            self.lost_until_then = lost;
        } else if since as f32 >= left as f32 * leaders.at_best(CALLED_OFF_AT, WELL_LED)
            && since > 0
        {
            (self.lost_until_then, self.held) = (lost, held);
            let days = CALLED_OFF_FOR * leaders.at_best(1.0, READY_SOONER - 1.0);
            self.rests_until = now + ((days.round() as u64) << self.failed) * DAY;
            self.failed += 1;
        }
        now < self.rests_until
    }
}

/// The Soviets in the sector: those on the map, those who wait behind it, and their commander.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Army {
    land: Land,
    pub groups: Vec<Group>,
    pub commander: Commander,
    /// How well the leaders of the groups know their trade.
    pub leaders: Mastery,
    /// What the commander does well today.
    pub tactics: SovietTactics,
    /// What the Army General wants from them.
    pub effort: Effort,
    /// Where they go once nothing is left to take here.
    pub further: Option<Place>,
    /// Whether nobody attacks today.
    waits: bool,
    toll: Toll,
    pub(crate) men_behind: usize,
    pub(crate) tanks_behind: usize,
    /// Everyone and every tank that ever came.
    pub(crate) men_came: usize,
    /// How many had fallen when the day began, and who comes for them.
    lost_before: usize,
    pub(crate) replacements: Replacements,
    /// Of everyone who ever came, those who replaced someone.
    replaced: usize,
    pub(crate) tanks_came: usize,
    /// Men who have surrendered.
    pub prisoners: usize,
    /// What groups have brought with them, used up and left behind.
    books: Books,
}

impl Army {
    pub fn new(land: Land, random: &mut SeededRandom) -> Self {
        let forces = &land.soviets;
        let own = land.setting().points.iter();
        let own = own.filter(|point| point.is_major && point.belongs_to == Side::Soviets);
        let guards = own.flat_map(|point| {
            let guards = 0..forces.groups_at_each_major_point;
            guards.map(|_| Group::guarding(land, MEN_IN_A_WAVE, point.place.into()))
        });
        let groups: Vec<Group> = guards.collect();
        let mut army = Self {
            land,
            men_came: groups.len() * MEN_IN_A_WAVE,
            groups,
            commander: Commander::new(
                land,
                forces
                    .commander
                    .as_ref()
                    .map_or_else(Mastery::default, |it| it.skill),
            ),
            leaders: forces.leaders_skill,
            tactics: SovietTactics::default(),
            effort: Effort::default(),
            further: None,
            waits: false,
            toll: Toll::default(),
            men_behind: 0,
            tanks_behind: 0,
            tanks_came: 0,
            lost_before: 0,
            replacements: Replacements::default(),
            replaced: 0,
            prisoners: 0,
            books: Books::default(),
        };
        for group in &army.groups {
            army.books.came += group.stores.goods;
        }
        army.arrive(forces.men - army.men_came, forces.tanks);
        army.plan_the_day(0, &Holders::at_first(land), random);
        army
    }

    /// The Finns hold another line by now.
    pub(crate) fn moves_to(&mut self, land: Land) {
        self.land = land;
        self.commander.moves_to(land);
        for group in &mut self.groups {
            group.land = land;
        }
    }

    /// This part of those who wait behind goes somewhere else. Nobody here counts them as lost.
    pub(crate) fn sends_on(&mut self, part: usize) -> (usize, usize) {
        let (men, tanks) = (self.men_behind / part, self.tanks_behind / part);
        self.men_behind -= men;
        self.men_came -= men;
        self.tanks_behind -= tanks;
        self.tanks_came -= tanks;
        (men, tanks)
    }

    pub(crate) fn arrive(&mut self, men: usize, tanks: usize) {
        self.men_behind += men;
        self.men_came += men;
        self.tanks_behind += tanks;
        self.tanks_came += tanks;
    }

    /// Counts what every group has used since the last time.
    pub(crate) fn counts_its_goods(&mut self) {
        for group in &mut self.groups {
            self.books.used += group.stores.counts();
        }
    }

    /// What became of everything that groups have had with them. What the dead had is lost.
    pub(crate) fn books(&self) -> Books {
        let mut books = self.books;
        for group in &self.groups {
            let mut stores = group.stores;
            books.used += stores.counts();
            if group.is_there() {
                books.there += stores.goods;
            } else {
                books.lost += stores.goods;
            }
        }
        books
    }

    /// Soviets who have fallen or surrendered since the first day.
    pub fn losses(&self) -> usize {
        self.men_came - self.standing()
    }

    /// How many are missing whom nobody has replaced and nobody is on the way for.
    pub fn lacks(&self) -> usize {
        (self.losses() + self.replacements.crews_lack())
            .saturating_sub(self.replaced + self.replacements.waiting())
    }

    /// Those above send these for the fallen. They arrive tonight.
    pub(crate) fn are_replaced(&mut self, men: usize) {
        self.replacements.wait(men);
    }

    pub fn tanks_destroyed(&self) -> usize {
        let on_the_map: usize = self.groups.iter().map(Group::tanks).sum();
        self.tanks_came - self.tanks_behind - on_the_map
    }

    pub fn standing(&self) -> usize {
        self.men_behind + self.on_the_map()
    }

    pub(crate) fn on_the_map(&self) -> usize {
        self.groups.iter().map(Group::men).sum()
    }

    /// Whether their commander has too few men left to attack or defend.
    pub fn gives_up(&self) -> bool {
        self.standing() < self.land.soviets.gives_up_below
    }

    /// Groups that don't fight calm down. The Soviets fear and trust their officers about as much as
    /// anyone.
    pub fn rests(&mut self, steps: u64) {
        for group in self.groups.iter_mut().filter(|group| !group.fights) {
            let usual = Group::usual_morale(group.stores.comfort());
            let usual = usual.led_by(self.commander.mastery);
            group.morale.rests(steps, usual, 0);
        }
    }

    /// Whatever gets through at midnight, and what everyone does that day.
    pub fn new_day(&mut self, midnight: u64, holders: &Holders, random: &mut SeededRandom) {
        let supply = holders.supply(Side::Soviets);
        let forces = &self.land.soviets;
        let mut tanks = forces.tanks_a_night * supply;
        if midnight == DAY {
            tanks += forces.more_tanks_the_first_night * supply;
        }
        self.commander.mastery.learns_from_a_day();
        self.leaders.learns_from_a_day();
        for group in &mut self.groups {
            group.morale.learns(skill::A_DAY_TEACHES);
        }
        let losses = self.losses();
        let lost = losses - std::mem::replace(&mut self.lost_before, losses);
        let men = if self.land.can_be_won {
            self.replacements.tonight(lost, supply)
        } else {
            self.replacements.those_sent()
        };
        self.arrive(men, tanks as usize);
        self.replaced += men;
        self.plan_the_day(midnight, holders, random);
    }

    /// Every group writes about the Finns it sees. `sees` says whether someone at the first place can
    /// see anyone at the second.
    pub fn write_reports(
        &mut self,
        now: u64,
        finns: &[(Point, usize)],
        sees: impl Fn(Point, Point) -> bool,
        random: &mut SeededRandom,
    ) {
        if now % DAY == SCOUTS_LOOK_AT {
            self.commander.scouts_report(now, finns, random);
        }
        for group in self.groups.iter_mut().filter(|group| group.is_there()) {
            let away = self.commander.away_from_the_base(group.at);
            group.radio.is_looked_after(group.men, away, now, random);
            let seen = finns.iter().filter(|(at, _)| sees(group.at, *at));
            let seen: Vec<_> = seen.copied().collect();
            let can_see = |place| sees(group.at, place);
            self.commander
                .is_told(now, group.sender(away), &seen, can_see, random);
        }
    }

    /// How many they bring up at once. Good leaders find room for more than the usual number, and the best
    /// for more than twice as many.
    fn first_echelon(&self) -> usize {
        let brings = self.leaders.at_best(0.0, BRINGS_UP).max(1.0);
        (self.land.soviets.first_echelon as f32 * brings) as usize
    }

    /// Whether nobody attacks today.
    pub fn rest(&self) -> bool {
        self.waits
    }

    /// Whether their attacks on the main line have cost too much. They go on until they are there. A battle
    /// for one Sector is called off for good instead.
    fn is_called_off(&mut self, holders: &Holders, now: u64) -> bool {
        let is_held = |(point, side)| side == Side::Finns && self.land.is_covered(point);
        self.toll.got_there |= !holders.each().any(is_held);
        if !self.toll.got_there {
            return false;
        }
        let held = holders.each().filter(|(_, side)| *side == Side::Soviets);
        let (lost, left) = (self.losses(), self.standing());
        !self.land.can_be_won
            && self
                .toll
                .makes_them_rest(lost, (left, self.leaders), held.count(), now)
    }

    pub fn knows_of_finns_at(&self, now: u64) -> impl Iterator<Item = Place> {
        self.commander.knows_of_finns_at(now)
    }

    /// Crews write how many Finns they saw where they flew.
    pub fn is_told_by_aircraft(
        &mut self,
        now: u64,
        seen: &[(Point, usize)],
        can_see: impl Fn(Point) -> bool,
        random: &mut SeededRandom,
    ) {
        self.commander
            .is_told(now, Sender::Radio, seen, can_see, random);
    }

    /// The commander reads what has come in, and tells whoever waits what to do now.
    pub fn is_led(&mut self, now: u64, holders: &Holders, random: &mut SeededRandom) {
        self.commander.follows_the_front(holders);
        self.commander.reads(now);
        if let Some((place, finns)) = self.commander.threatened(now) {
            self.defend(place, finns, now, random);
        }
        for group in &mut self.groups {
            group.hears(now);
        }
        self.waits |= self.is_called_off(holders, now);
        if self.waits {
            return;
        }
        let targets = targets(holders, self.further);
        let mut ready: Vec<usize> = (0..self.groups.len())
            .filter(|index| self.groups[*index].sets_out(now))
            .collect();
        while let Some(&first) = ready.first() {
            let its_detachment = self.groups[first].detachment;
            let together = |index: &mut usize| self.groups[*index].detachment == its_detachment;
            let mut detachment: Vec<usize> = ready.extract_if(.., together).collect();
            if self.tactics.renews_with_full_groups {
                for &index in &detachment {
                    self.makes_up(index);
                }
                detachment.retain(|index| self.groups[*index].is_there());
                ready.retain(|index| self.groups[*index].is_there());
                if detachment.is_empty() {
                    continue;
                }
            }
            let from = self.groups[first].at;
            let aim = self.groups[first].aim;
            // Whoever is on the map without a radio goes on with the plan they have.
            let away = self.commander.away_from_the_base(from);
            let can_be_told =
                away <= NEAR_THE_BASE || self.groups[first].sender(away) == Sender::Radio;
            let new = can_be_told
                .then(|| {
                    self.commander
                        .thinks_again(aim, &targets, from, now, random)
                })
                .flatten();
            let route = new.map(|aim| Route::draw(self.land, aim, random));
            for index in detachment {
                let group = &mut self.groups[index];
                if let Some(route) = &route {
                    group.follows(route.plan(group.beside, now));
                }
                group.has_a_barrage |= self.tactics.prepares_every_attack;
                // Without fuel, the tanks stay behind.
                if !group.stores.has_fuel() {
                    self.tanks_behind += std::mem::take(&mut group.tanks);
                }
                group.goes_to_gather(now, random);
            }
        }
    }

    /// Fills this group up to full strength with men from other weak groups that wait close by.
    fn makes_up(&mut self, group: usize) {
        for other in 0..self.groups.len() {
            let Group { men, at, .. } = self.groups[group];
            let needs = MEN_IN_A_WAVE.saturating_sub(men);
            let gives = &mut self.groups[other];
            let is_weak = gives.is_waiting() && (1..MEN_IN_A_WAVE).contains(&gives.men);
            if needs == 0
                || men == 0
                || other == group
                || !is_weak
                || gives.at.distance(at) > ATTACKS_AS_ONE_WITHIN
            {
                continue;
            }
            let men = needs.min(gives.men);
            gives.men -= men;
            if gives.men == 0 {
                gives.doing = Doing::Gone;
                let tanks = std::mem::take(&mut gives.tanks);
                let mut stores = gives.stores.gives_all();
                self.groups[group].is_joined_by(men, tanks, &mut stores);
            } else {
                self.groups[group].is_joined_by(men, 0, &mut Stores::full(0, 0));
            }
        }
    }

    /// The rest of its detachment attacks as one with this group, if it is close enough.
    pub fn joins_up(&mut self, group: usize) {
        let (at, detachment) = (self.groups[group].at, self.groups[group].detachment);
        for other in 0..self.groups.len() {
            let joins = &mut self.groups[other];
            if other == group
                || joins.detachment != detachment
                || joins.doing != Doing::Attacking
                || joins.fights
                || joins.men == 0
                || joins.at.distance(at) > ATTACKS_AS_ONE_WITHIN
            {
                continue;
            }
            joins.doing = Doing::Gone;
            let (men, tanks) = (
                std::mem::take(&mut joins.men),
                std::mem::take(&mut joins.tanks),
            );
            let mut stores = joins.stores.gives_all();
            self.groups[group].is_joined_by(men, tanks, &mut stores);
        }
    }

    /// Sends the nearest groups that can go, until enough are there to drive this many Finns off.
    fn defend(&mut self, place: Place, finns: usize, now: u64, random: &mut SeededRandom) {
        let there: Point = place.into();
        let is_sent = |group: &&Group| {
            let goes = group.told.map_or(group.aim.target, |(_, to)| to) == place;
            group.is_there() && !group.is_retreating() && goes
        };
        let mut sent: usize = self
            .groups
            .iter()
            .filter(is_sent)
            .map(|group| group.men)
            .sum();
        while sent < 2 * finns {
            let free = self
                .groups
                .iter_mut()
                .filter(|group| group.is_free() && !group.is_retreating() && group.told.is_none());
            let away = |group: &Group| group.at.distance(there);
            let Some(nearest) = free.min_by(|a, b| away(a).total_cmp(&away(b))) else {
                return;
            };
            sent += nearest.men.max(1);
            let away = self.commander.away_from_the_base(nearest.at);
            let takes = nearest.sender(away).takes(random) as f32;
            let slows = self.commander.mastery.slows_the_staff();
            nearest.told = Some((now + (takes * slows) as u64, place));
        }
    }

    /// Whoever isn't at a place that they hold is told to go to the nearest one.
    fn goes_back(
        &mut self,
        free: &[usize],
        holders: &Holders,
        midnight: u64,
        random: &mut SeededRandom,
    ) {
        let held = holders.each().filter(|(_, side)| *side == Side::Soviets);
        let held: Vec<Place> = held.map(|(point, _)| point.place).collect();
        for &index in free {
            let group = &mut self.groups[index];
            let away = |place: &&Place| Point::from(**place).distance(group.at);
            let nearest = held.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
            let Some(place) = nearest.filter(|place| away(place) > TAKEN_WITHIN) else {
                continue;
            };
            let sender = group.sender(self.commander.away_from_the_base(group.at));
            let takes = sender.takes(random) as f32 * self.commander.mastery.slows_the_staff();
            group.told = Some((midnight + takes as u64, *place));
        }
    }

    /// New men set out from the base. Everyone else goes on from where they are.
    fn plan_the_day(&mut self, midnight: u64, holders: &Holders, random: &mut SeededRandom) {
        self.go_home();
        self.commander.follows_the_front(holders);
        self.commander.reads(midnight);
        self.tactics = self.commander.mastery.soviet_tactics(random);
        let targets = targets(holders, self.further);
        let advances = targets.iter().any(|target| target.is_covered);
        if !targets.iter().any(Target::is_an_aim) {
            return;
        }
        let mut free: Vec<usize> = (0..self.groups.len())
            .filter(|index| self.groups[*index].is_free())
            .collect();
        free.extend(self.not_needed_where_they_are(&targets));
        let on_the_map: usize = free.iter().map(|index| self.groups[*index].men).sum();
        let room = self.first_echelon().saturating_sub(self.on_the_map());
        let new = room.min(self.men_behind);
        let men = new + on_the_map;
        let is_called_off = self.is_called_off(holders, midnight);
        self.waits = match self.effort {
            _ if is_called_off => true,
            Effort::Main => false,
            Effort::Attack => self.commander.waits(men, &targets, midnight),
            Effort::Hold | Effort::GoBack => true,
        };
        self.waits |= self
            .land
            .forecast(midnight, 24)
            .spoils_the_day(self.land, midnight);
        if self.effort == Effort::GoBack {
            self.goes_back(&free, holders, midnight, random);
        }
        if self.waits {
            for index in free {
                self.groups[index].waits_until(midnight, false);
            }
            return;
        }
        let old = free.len();
        free.extend(self.form_groups(new));
        if advances {
            self.advances(&free, old, &targets, midnight, random);
            return;
        }
        let detachments = free.len().div_ceil(IN_A_DETACHMENT);
        let (majors, supplies): (Vec<Target>, Vec<Target>) =
            targets.iter().cloned().partition(|target| target.is_major);
        let main = self.commander.picks(&majors, midnight, random);
        let others: Vec<&Target> = majors.iter().filter(|target| *target != main).collect();
        let night = midnight > 0 && random.chance(ATTACKS_BY_NIGHT);
        let feints = self.tactics.feints && !others.is_empty() && detachments > 2;
        for (number, groups) in free.chunks(IN_A_DETACHMENT).enumerate() {
            let raids = !supplies.is_empty() && random.chance(RAIDS);
            let feint = feints && number + 1 == detachments;
            let target = match others.first() {
                Some(other) if feint => other,
                _ if raids => self.commander.picks(&supplies, midnight, random),
                Some(other) if !self.tactics.masses && !random.chance(MAIN_TARGET) => other,
                _ => main,
            };
            let by_night = night && number == 0;
            let sets_out = if by_night {
                random.pick(SETS_OUT_BY_NIGHT)
            } else {
                let wave = if feint || self.tactics.masses {
                    0
                } else {
                    number * WAVES_SET_OUT.len() / detachments
                };
                // The others wait until the Finns have gone where the feint is.
                let wave = if feints && !feint { wave.max(1) } else { wave };
                random.pick(WAVES_SET_OUT[wave].clone())
            };
            let is_new = |beside| number * IN_A_DETACHMENT + beside >= old;
            let from = (!is_new(0)).then(|| self.groups[groups[0]].at);
            let aim = self.commander.aims(target, from, midnight, random);
            let route = Route::draw(self.land, aim, random);
            for (beside, index) in groups.iter().enumerate() {
                self.sends(*index, is_new(beside), (&route, beside), midnight);
                let group = &mut self.groups[*index];
                group.has_a_barrage = true;
                (group.detachment, group.beside) = (number, beside);
                group.waits_until(midnight + sets_out, by_night);
            }
        }
    }

    /// While there is still something to take before the main line, every detachment goes for whatever is
    /// closest to it, and all of them set out in the morning. The first `old` groups are on the map.
    fn advances(
        &mut self,
        free: &[usize],
        old: usize,
        targets: &[Target],
        midnight: u64,
        random: &mut SeededRandom,
    ) {
        let mut sent = Vec::new();
        for (number, groups) in free.chunks(IN_A_DETACHMENT).enumerate() {
            let is_new = |beside| number * IN_A_DETACHMENT + beside >= old;
            let from = if is_new(0) {
                self.land.soviets.bases[number % self.land.soviets.bases.len()].into()
            } else {
                self.groups[groups[0]].at
            };
            let commander = &self.commander;
            let target = commander.advances_on(targets, &sent, from, midnight, random);
            sent.push(target.place);
            let aim = commander.aims(target, Some(from), midnight, random);
            let route = Route::draw(self.land, aim, random);
            let sets_out = random.pick(WAVES_SET_OUT[0].clone());
            for (beside, index) in groups.iter().enumerate() {
                self.sends(*index, is_new(beside), (&route, beside), midnight);
                let group = &mut self.groups[*index];
                group.has_a_barrage = !target.is_covered;
                if target.is_covered {
                    // They can meet Finns anywhere on the way, so they march ready to fight.
                    group.gathers_at = group.at;
                }
                (group.detachment, group.beside) = (number, beside);
                group.waits_until(midnight + sets_out, false);
            }
        }
    }

    /// Has a group go with its detachment. A new one appears at the base.
    fn sends(&mut self, group: usize, is_new: bool, (route, beside): (&Route, usize), now: u64) {
        let group = &mut self.groups[group];
        let plan = route.plan(beside, now);
        if is_new {
            group.at = route.start(beside, now);
            if group.tanks > 0 && !group.can_drive(&plan, now) {
                self.tanks_behind += std::mem::take(&mut group.tanks);
            }
        }
        group.follows(plan);
    }

    /// Whoever went back joins those who wait behind.
    fn go_home(&mut self) {
        for group in self.groups.iter_mut().filter(|group| group.is_gone()) {
            self.men_behind += std::mem::take(&mut group.men);
            self.tanks_behind += std::mem::take(&mut group.tanks);
        }
    }

    /// A detachment stays in a place that was taken, and the others there go on.
    fn not_needed_where_they_are(&self, targets: &[Target]) -> Vec<usize> {
        let taken = self.land.setting().points.iter().filter(|point| {
            matters(self.land, point) && targets.iter().all(|target| target.place != point.place)
        });
        let others = taken.flat_map(|point| {
            let there =
                (0..self.groups.len()).filter(|index| self.groups[*index].holds(point.place));
            let there = there.filter(|index| !self.groups[*index].is_surrounded());
            there.skip(IN_A_DETACHMENT)
        });
        // Where the front has gone on from, or in the Sector of another division, nobody stays.
        let matters_here = |place: Place| {
            let mut points = self.land.setting().points.iter();
            points.any(|point| point.place == place && matters(self.land, point))
        };
        let is_left_behind = |place: Place| {
            self.land.ground.region.is_some()
                && !matters_here(place)
                && targets.iter().all(|target| target.place != place)
        };
        let left = (0..self.groups.len()).filter(|index| {
            let place = self.groups[*index].aim.target;
            let group = &self.groups[*index];
            group.holds(place) && !group.is_surrounded() && is_left_behind(place)
        });
        others.chain(left).collect()
    }

    /// Turns those who wait behind into groups, which take the places of groups that are gone.
    fn form_groups(&mut self, men: usize) -> Vec<usize> {
        let new = men / MEN_IN_A_WAVE;
        self.men_behind -= new * MEN_IN_A_WAVE;
        let mut formed = Vec::new();
        for left in (1..=new).rev() {
            let tanks = self.tanks_behind.div_ceil(left);
            self.tanks_behind -= tanks;
            let base = Point {
                east: 0.0,
                north: 0.0,
            };
            let group = Group::arriving(self.land, MEN_IN_A_WAVE, tanks, base);
            self.books.came += group.stores.goods;
            let empty = self.groups.iter().position(Group::is_gone);
            if let Some(index) = empty {
                self.books.used += self.groups[index].stores.counts();
                self.books.lost += self.groups[index].stores.goods;
                self.groups[index] = group;
                formed.push(index);
            } else {
                formed.push(self.groups.len());
                self.groups.push(group);
            }
        }
        formed
    }
}

/// How a detachment gets to its target. Its groups go side by side.
struct Route {
    land: Land,
    aim: Aim,
    /// How far to the right of its aim the middle of the detachment crosses the front, and how far before
    /// it they gather.
    aside: f32,
    gathers: f32,
    /// How far behind its base it starts.
    starts: f32,
}

impl Route {
    fn draw(land: Land, aim: Aim, random: &mut SeededRandom) -> Self {
        Self {
            land,
            aim,
            aside: random.between(-TO_EITHER_SIDE, TO_EITHER_SIDE),
            starts: random.between(-AROUND_THE_BASE, AROUND_THE_BASE),
            gathers: random.between(*GATHERS_BEFORE_IT.start(), *GATHERS_BEFORE_IT.end()),
        }
    }

    /// The place of a group so many metres before this point.
    fn point(&self, from: Point, beside: usize, before: f32, now: u64) -> Point {
        let aside = (beside as f32 - 1.0) * SIDE_BY_SIDE;
        let there = self.land.beside(from, (aside, -before));
        self.land.ground.shore(there, self.land.ice(now))
    }

    fn crossing(&self) -> Point {
        self.land.beside(self.aim.crosses_at, (self.aside, 0.0))
    }

    /// Where a new group comes from.
    fn start(&self, beside: usize, now: u64) -> Point {
        let base = self.land.base_near(self.crossing());
        self.point(base, beside, self.starts, now)
    }

    fn plan(&self, beside: usize, now: u64) -> Plan {
        Plan {
            aim: self.aim,
            gathers_at: self.point(self.crossing(), beside, self.gathers, now),
            crosses_at: self.point(self.crossing(), beside, 0.0, now),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;

    proptest! {
        #[test]
        fn attacks_that_cost_too_much_are_called_off_until_they_have_rested(
            before in 0..5_000_usize, falls in 0..5_000_usize, more in 0..5_000_usize,
            left in 1..20_000_usize, held in 0..10_usize, taken in 1..5_usize, day in 0..100_u64,
            skill in 0..=100_u8, better in 0..=100_u8, failed in 0..4_u32,
        ) {
            let led = |skill: u8| (left, Mastery::from(f32::from(skill.min(100)) / 100.0));
            let (worse, better) = (led(skill.min(better)), led(skill.max(better)));
            let midnight = day * DAY;
            let toll = Toll { lost_until_then: before, held, rests_until: 0, failed, got_there: true };
            let under = |leaders, falls, held| {
                let mut toll = toll;
                toll.makes_them_rest(before + falls, leaders, held, midnight)
            };
            let rests = |falls, held| under(worse, falls, held);
            prop_assert!(rests(falls, held) || !under(better, falls, held));
            prop_assert!(!rests(falls, held) || rests(falls + more, held));
            prop_assert!(!rests(0, held) && rests(left, held));
            prop_assert!(!rests(falls, held + taken));
            // The better they are led, the sooner they are ready again.
            let ready = |leaders| {
                let mut toll = toll;
                toll.makes_them_rest(before + left, leaders, held, midnight);
                toll.rests_until
            };
            prop_assert!(ready(better) <= ready(worse) && ready(led(100)) < ready(led(0)));
            // Taking back what the Finns have just taken back is no progress.
            if held > 0 {
                let mut toll = toll;
                let first = toll.makes_them_rest(before, worse, held - 1, midnight);
                let then = toll.makes_them_rest(before + falls, worse, held, midnight);
                prop_assert_eq!((first, then), (false, rests(falls, held)));
            }
            // Without new losses, they attack again after a while.
            let days_of_rest = |toll: &mut Toll, lost: usize, held: usize, from: u64| {
                let mut days = from..from + 1_000;
                days.position(|day| !toll.makes_them_rest(lost, worse, held, day * DAY))
            };
            let mut toll = toll;
            let rested = days_of_rest(&mut toll, before + falls, held, day);
            prop_assert!(rested.is_some_and(|it| (it > 0) == rests(falls, held)));
            // They prepare longer for every attack after one that has failed, until one succeeds.
            let mut beaten = |held, from| {
                let lost = toll.lost_until_then + left;
                days_of_rest(&mut toll, lost, held, from)
            };
            let first = beaten(held, 2_000);
            let second = beaten(held, 4_000);
            prop_assert!(first < second && second.is_some());
            // Those who fall while they rest don't make the rest longer.
            let mut resting = Toll { lost_until_then: 0, held, failed, ..Default::default() };
            prop_assert!(resting.makes_them_rest(left, worse, held, 0));
            let mut undisturbed = resting;
            let falls_on = |toll: &mut Toll, lost| days_of_rest(toll, lost, held, 1);
            prop_assert_eq!(falls_on(&mut resting, 2 * left), falls_on(&mut undisturbed, left));
            prop_assert_eq!(beaten(held + taken, 6_000), Some(0));
            prop_assert!(beaten(held + taken, 8_000) < second);
        }
    }

    #[test]
    fn they_give_up_when_too_few_are_left_to_do_anything() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        for group in &mut army.groups {
            group.men = 0;
        }
        army.men_behind = Land::summa().soviets.gives_up_below;
        assert!(!army.gives_up());
        army.men_behind -= 1;
        assert!(army.gives_up());
    }

    #[test]
    fn enough_men_go_back_to_hold_a_threatened_place() {
        let random = &mut SeededRandom::new(2);
        let mut army = Army::new(Land::summa(), random);
        let guns = Land::summa().setting().points.iter();
        let guns = guns.filter(|point| point.is_major && point.belongs_to == Side::Soviets);
        let place = guns.map(|point| point.place).next().unwrap();
        let sent = |army: &Army| -> usize {
            let there = army.groups.iter().filter(|group| !group.guards);
            let there = there.filter(|group| group.told.is_some_and(|(_, to)| to == place));
            there.map(|group| group.men).sum()
        };
        assert_eq!(sent(&army), 0);
        let guards: usize = Land::summa().soviets.groups_at_each_major_point * MEN_IN_A_WAVE;
        army.defend(place, guards, 0, random);
        assert!((guards..guards + MEN_IN_A_WAVE).contains(&sent(&army)));
        // Those who are on the way count.
        let before = army.clone();
        army.defend(place, guards, 0, random);
        assert_eq!(army, before);
        // Those who were beaten back don't.
        let there = army.groups.iter_mut();
        there
            .filter(|group| group.told.is_some())
            .for_each(|group| group.retreats(0));
        army.defend(place, guards, 0, random);
        assert!(sent(&army) >= 2 * guards);
    }

    /// The men and tanks that arrive on this night, after a day that cost 500 men.
    fn arrivals(midnight: u64, holders: &Holders) -> (usize, usize) {
        let random = &mut SeededRandom::new(1);
        let mut army = Army::new(Land::summa(), random);
        (army.men_came, army.men_behind) = (army.men_came - army.men_behind, 0);
        let mut losses = 500 - army.losses();
        for group in &mut army.groups {
            let men = losses.min(group.men);
            group.men -= men;
            losses -= men;
        }
        let (men, tanks) = (army.men_came, army.tanks_came);
        army.new_day(midnight, holders, random);
        assert_eq!((army.losses(), army.tanks_destroyed()), (500, 0));
        (army.men_came - men, army.tanks_came - tanks)
    }

    fn all_held_by(side: Side) -> Holders {
        let mut holders = Holders::at_first(Land::summa());
        holders.change(|near, _, _| near == side);
        holders
    }

    #[test]
    fn what_the_soviets_hold_decides_how_many_arrive() {
        let at_first = Holders::at_first(Land::summa());
        assert_eq!(arrivals(DAY, &at_first), (125, 17));
        assert_eq!(arrivals(2 * DAY, &at_first), (125, 6));
        // The points of the Finns bring the Soviets nothing.
        assert_eq!(arrivals(DAY, &all_held_by(Side::Soviets)), (125, 17));
        let mut without_the_road = Holders::at_first(Land::summa());
        let road = Land::summa().setting().points.iter();
        let road = road.filter(|point| point.name == "Soviet supply road");
        let road: Point = road.map(|point| point.place).next().unwrap().into();
        without_the_road.change(|side, at, _| side == Side::Finns && at == road);
        assert_eq!(arrivals(DAY, &without_the_road), (83, 11));
        assert_eq!(arrivals(DAY, &all_held_by(Side::Finns)), (0, 0));
    }

    #[test]
    fn a_detachment_stays_where_it_won_and_the_others_go_on() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        army.groups.clear();
        let mut holders = Holders::at_first(Land::summa());
        let summa: Point = Land::summa().ground.towns[0].into();
        holders.change(|side, at, _| side == Side::Soviets && at == summa);
        let hill = Land::summa()
            .setting()
            .points
            .iter()
            .find(|point| !point.is_major);
        let hill: Point = hill.expect("some points are minor").place.into();
        for place in [summa, Land::summa().ground.towns[1].into(), hill] {
            for _ in 0..5 {
                let mut group = Group::guarding(Land::summa(), MEN_IN_A_WAVE, place);
                group.guards = false;
                army.groups.push(group);
            }
        }
        assert_eq!(
            army.not_needed_where_they_are(&targets(&holders, None)),
            [3, 4]
        );
    }

    proptest! {
        /// On the Isthmus the front moves, and nobody stays at a place that no longer matters.
        #[test]
        fn only_those_at_a_place_that_no_longer_matters_all_go_on(
            land in prop::sample::select(Land::on_the_first_day()), aside in 1_000..5_000_i32,
            which in any::<prop::sample::Index>(), groups in 1..12_usize, is_sent_there: bool,
        ) {
            let points = &land.setting().points;
            let all: Vec<Place> = points.iter().filter(|it| matters(land, it)).map(|it| it.place).collect();
            prop_assume!(!all.is_empty());
            let matters_here = *which.get(&all);
            let elsewhere = Place { east: matters_here.east + aside, ..matters_here };
            prop_assume!(points.iter().all(|point| point.place != elsewhere));
            let mut army = Army::new(land, &mut SeededRandom::new(1));
            let mut stay = |place: Place, further: Option<Place>| {
                army.groups = (0..groups).map(|_| {
                    let mut group = Group::guarding(land, MEN_IN_A_WAVE, place.into());
                    group.guards = false;
                    group
                }).collect();
                let mut holders = Holders::at_first(land);
                holders.change(|side, at, _| side == Side::Soviets && at == Point::from(matters_here));
                groups - army.not_needed_where_they_are(&targets(&holders, further)).len()
            };
            prop_assert_eq!(stay(matters_here, None), groups.min(IN_A_DETACHMENT));
            let sent = is_sent_there.then_some(elsewhere);
            let left = stay(elsewhere, sent);
            prop_assert!(is_sent_there || left == 0);
        }
    }

    #[test]
    fn those_who_wait_behind_share_their_tanks_evenly() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        army.groups.clear();
        (army.men_behind, army.tanks_behind) = (3 * MEN_IN_A_WAVE + 7, 8);
        let men = army.men_behind;
        assert_eq!(army.form_groups(men), [0, 1, 2]);
        let formed = army.groups.iter().map(|group| (group.men, group.tanks));
        assert!(formed.eq([3, 3, 2].map(|tanks| (MEN_IN_A_WAVE, tanks))));
        assert_eq!((army.men_behind, army.tanks_behind), (7, 0));
    }

    #[test]
    fn losses_are_those_who_came_and_are_gone() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        let attacker = army.groups.iter().position(|group| group.tanks > 0);
        let group = &mut army.groups[attacker.expect("some bring tanks")];
        let tanks = group.tanks;
        group.has_left(MEN_IN_A_WAVE - 10, tanks - 1);
        assert_eq!((army.losses(), army.tanks_destroyed()), (10, 1));
    }

    /// The attackers, by detachment.
    fn detachments(army: &Army) -> Vec<Vec<&Group>> {
        let attackers: Vec<&Group> = army.groups.iter().filter(|group| !group.guards).collect();
        attackers
            .chunks(IN_A_DETACHMENT)
            .map(<[_]>::to_vec)
            .collect()
    }

    /// Groups set out side by side from the ground around one of the bases.
    fn is_at_a_base(group: &Group) -> bool {
        let mut bases = group.land.soviets.bases.iter();
        let away = SIDE_BY_SIDE.hypot(AROUND_THE_BASE) + 1.0;
        bases.any(|base| group.at.distance((*base).into()) <= away)
    }

    /// In minutes after midnight.
    fn sets_out(group: &Group, midnight: u64) -> u64 {
        let Doing::Waiting(until) = group.doing else {
            panic!("it has not set out yet");
        };
        (until - midnight) * 60 / HOUR
    }

    #[test]
    fn three_waves_of_detachments_set_out_side_by_side() {
        for seed in 0..50 {
            let army = Army::new(Land::summa(), &mut SeededRandom::new(seed));
            let detachments = detachments(&army);
            let last = detachments.len() - 1;
            assert!(last >= 6, "{last}");
            for (number, groups) in detachments.iter().enumerate() {
                let SovietTactics { feints, masses, .. } = army.tactics;
                let wave = if masses || (feints && number == last) {
                    0
                } else {
                    number * 3 / detachments.len()
                };
                let waits = usize::from(feints && number < last);
                let window = match wave.max(waits) {
                    0 => 440..=450,
                    1 => 510..=550,
                    _ => 590..=630,
                };
                let middle = groups[1];
                assert!(window.contains(&sets_out(middle, 0)));
                assert!((1_100.0..=6_500.0).contains(&middle.gathers_at.east));
                for (group, beside) in groups.iter().zip([-180.0, 0.0, 180.0]) {
                    assert_eq!(group.doing, middle.doing);
                    assert_eq!(group.gathers_at.east, middle.gathers_at.east + beside);
                    assert_eq!(group.gathers_at.north, middle.gathers_at.north);
                    assert!(is_at_a_base(group));
                    assert!(!group.by_night);
                }
            }
        }
    }

    proptest! {
        #[test]
        fn detachments_start_before_and_behind_their_base(
            seed in any::<u64>(), part in any::<prop::sample::Index>(), beside in 0..IN_A_DETACHMENT,
        ) {
            let land = Land::summa();
            let aim = Aim {
                crosses_at: (*part.get(&land.front.parts)).into(),
                ..Aim::directly(land.ground.towns[0])
            };
            let mut random = SeededRandom::new(seed);
            let behind = (0..64).map(|_| {
                let route = Route::draw(land, aim, &mut random);
                let base = land.base_near(route.crossing());
                let (_, ahead) = land.seen_from(base, route.start(beside, 0));
                -ahead
            });
            let behind: Vec<f32> = behind.collect();
            let close = |it: &f32| it.abs() <= AROUND_THE_BASE + 1.0;
            prop_assert!(behind.iter().all(close), "{:?}", behind);
            // They are spread over all of it.
            let third = AROUND_THE_BASE / 3.0;
            prop_assert!(behind.iter().any(|it| *it > third) && behind.iter().any(|it| *it < -third));
            prop_assert!(behind.iter().any(|it| it.abs() < third));
        }
    }

    #[test]
    fn a_feint_goes_somewhere_else_with_shells() {
        let mut feints = 0;
        for seed in 0..50 {
            let army = Army::new(Land::summa(), &mut SeededRandom::new(seed));
            if !army.tactics.feints || !army.tactics.masses {
                continue;
            }
            let detachments = detachments(&army);
            let (feint, main) = detachments.split_last().unwrap();
            let target = feint[0].aim.target;
            assert!(feint.iter().all(|group| group.has_a_barrage));
            let same = main.iter().filter(|it| it[0].aim.target == target);
            assert_eq!(same.count(), 0);
            feints += 1;
        }
        assert!(feints > 2, "{feints}");
    }

    #[test]
    fn weak_groups_close_by_are_made_up_to_one_full_group() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        army.groups.clear();
        let here = Point {
            east: 3_000.0,
            north: 1_700.0,
        };
        let far = Point {
            north: here.north - 501.0,
            ..here
        };
        for (men, at) in [(30, here), (15, here), (30, here), (30, far), (50, here)] {
            army.groups.push(Group::arriving(Land::summa(), men, 1, at));
        }
        army.makes_up(0);
        let left = army.groups.iter().map(|group| (group.men, group.tanks));
        assert!(left.eq([(50, 2), (0, 0), (25, 1), (30, 1), (50, 1)]));
        assert!(army.groups[1].is_gone());
        // Those who fight or guard a place aren't taken from.
        army.groups[0].men = 30;
        army.groups[2].fights = true;
        army.makes_up(0);
        assert_eq!(army.groups[0].men, 30);
    }

    #[test]
    fn a_later_day_moves_old_groups_on_and_may_begin_with_an_attack_by_night() {
        let random = &mut SeededRandom::new(1);
        let mut nights = 0;
        for _ in 0..400 {
            let mut army = Army::new(Land::summa(), random);
            for group in &mut army.groups[..12] {
                group.men = 1;
            }
            let old = army.groups.clone();
            army.new_day(DAY, &Holders::at_first(Land::summa()), random);
            assert!(
                old.iter()
                    .zip(&army.groups)
                    .all(|(was, is)| was.at == is.at)
            );
            assert!(army.groups.len() > old.len());
            for group in &army.groups[old.len()..] {
                assert!(is_at_a_base(group));
            }
            let detachments = detachments(&army);
            assert!(
                detachments[1..]
                    .iter()
                    .flatten()
                    .all(|group| !group.by_night)
            );
            if detachments[0][0].by_night {
                nights += 1;
                assert!((60..=180).contains(&sets_out(detachments[0][0], DAY)));
            }
        }
        assert!((110..=170).contains(&nights), "{nights} of 400");
    }

    #[test]
    fn whoever_went_back_waits_behind_again() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        let (men, tanks) = (army.men_behind, army.tanks_behind);
        let group = &mut army.groups[0];
        (group.men, group.tanks, group.doing) = (10, 2, Doing::Gone);
        army.go_home();
        assert_eq!((army.men_behind, army.tanks_behind), (men + 10, tanks + 2));
        assert!(!army.groups[0].is_there());
    }

    #[test]
    fn only_groups_that_do_not_fight_calm_down() {
        let mut army = Army::new(Land::summa(), &mut SeededRandom::new(1));
        army.groups[0].fights = true;
        for group in &mut army.groups {
            group.morale.falls(40.0);
        }
        let before = army.groups[0].morale.left();
        army.rests(HOUR);
        assert_eq!(army.groups[0].morale.left(), before);
        assert!((army.groups[1].morale.left() - before - 10.0).abs() < 0.01);
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 24, ..Default::default() })]

        /// The Army General can stop every attack. Whoever goes back goes to a place that they hold.
        #[test]
        fn soviets_who_are_told_to_hold_do_not_attack(
            division in 0usize..6, seed: u64, goes_back: bool,
        ) {
            let land = Land::on_the_first_day()[division];
            let mut random = SeededRandom::new(seed);
            let mut army = Army::new(land, &mut random);
            army.effort = if goes_back { Effort::GoBack } else { Effort::Hold };
            let holders = Holders::at_first(land);
            army.new_day(DAY, &holders, &mut random);
            proptest::prop_assert!(army.waits);
            let held = holders.each().filter(|(_, side)| *side == Side::Soviets);
            let held: Vec<Place> = held.map(|(point, _)| point.place).collect();
            for told in army.groups.iter().filter_map(|group| group.told) {
                proptest::prop_assert!(goes_back && held.contains(&told.1));
            }
        }

        /// Better leaders bring up more men at once, as long as there are any, and nobody less than usual.
        #[test]
        fn better_leaders_attack_with_more_men_at_once(
            division in proptest::sample::select(vec![0usize, 1, 3, 4, 5]), seed: u64,
            skill in 0.0f32..=1.0, better in 0.0f32..=1.0, behind in 0usize..60_000,
        ) {
            let land = Land::on_the_first_day()[division];
            let brings_up = |skill: f32, behind: usize| {
                let mut random = SeededRandom::new(seed);
                let mut army = Army::new(land, &mut random);
                (army.leaders, army.effort) = (skill.into(), Effort::Main);
                army.groups.clear();
                army.men_behind = behind;
                army.men_came = army.men_came.max(behind);
                army.plan_the_day(DAY, &Holders::at_first(land), &mut random);
                (army.on_the_map(), army.men_behind)
            };
            let (fewer, more) = (skill.min(better), skill.max(better));
            let (there, left) = brings_up(fewer, behind);
            proptest::prop_assert_eq!(there + left, behind);
            proptest::prop_assert!(brings_up(more, behind).0 >= there);
            let usual = brings_up(0.0, 60_000).0;
            proptest::prop_assert!(usual > land.soviets.first_echelon / 2);
            proptest::prop_assert!(brings_up(1.0, 60_000).0 > usual);
        }

        /// However much it costs, nobody calls it off as long as the Finns hold anything before their main line.
        #[test]
        fn soviets_go_on_until_they_are_at_the_main_line(
            division in 0usize..6, seed: u64, taken in proptest::collection::vec(proptest::bool::weighted(0.9), 30),
        ) {
            let land = Land::on_the_first_day()[division];
            let mut army = Army::new(land, &mut SeededRandom::new(seed));
            let mut holders = Holders::at_first(land);
            let places = holders.each().map(|(point, _)| Point::from(point.place));
            let fall: Vec<Point> = places.zip(taken).filter_map(|(at, it)| it.then_some(at)).collect();
            holders.change(|side, at, _| side == Side::Soviets && fall.contains(&at));
            army.is_called_off(&holders, DAY);
            army.men_came += army.standing() + 1;
            let mut held = holders.each().filter(|(_, side)| *side == Side::Finns);
            let is_before_the_line = held.any(|(point, _)| land.is_covered(point));
            proptest::prop_assert_eq!(army.is_called_off(&holders, DAY), !is_before_the_line);
            // What the Finns take back later changes nothing.
            let taken_back = Holders::at_first(land);
            proptest::prop_assert_eq!(army.is_called_off(&taken_back, DAY), !is_before_the_line);
        }

        #[test]
        fn a_better_staff_tells_them_sooner_to_go_back(
            division in 0usize..6, seed: u64, skill in 0.1f32..0.9,
        ) {
            let land = Land::on_the_first_day()[division];
            let told_by = |mastery| {
                let mut army = Army::new(land, &mut SeededRandom::new(seed));
                army.commander.mastery = mastery;
                let free: Vec<usize> = (0..army.groups.len()).collect();
                let holders = Holders::at_first(land);
                army.goes_back(&free, &holders, DAY, &mut SeededRandom::new(seed));
                let told = army.groups.iter().filter_map(|group| group.told);
                told.map(|(at, _)| at).collect::<Vec<u64>>()
            };
            let (good, poor) = (told_by(Mastery::of(skill + 0.1)), told_by(Mastery::of(skill)));
            proptest::prop_assert_eq!(good.len(), poor.len());
            for (good, poor) in good.into_iter().zip(poor) {
                proptest::prop_assert!(DAY < good && good < poor);
            }
        }

        /// Men who go to another division are missing here and nowhere else.
        #[test]
        fn men_who_are_sent_on_arrive_there(division in 0usize..6, seed: u64, part in 1usize..9) {
            let mut random = SeededRandom::new(seed);
            let mut army = Army::new(Land::on_the_first_day()[division], &mut random);
            let before = army.clone();
            let (men, tanks) = army.sends_on(part);
            proptest::prop_assert_eq!(army.standing() + men, before.standing());
            proptest::prop_assert_eq!(army.on_the_map(), before.on_the_map());
            proptest::prop_assert_eq!(army.losses(), before.losses());
            army.arrive(men, tanks);
            proptest::prop_assert!(army == before);
        }
    }
}
