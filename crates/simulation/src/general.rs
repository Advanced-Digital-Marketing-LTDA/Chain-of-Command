use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::causes::at;
use crate::day::DAY;
use crate::relations::COMMANDER_REMOVED_BELOW;
use crate::sector::LOOKS_EVERY;
use crate::tactics::FinnishTactics;
use crate::terrain::{Mover, Point};
use crate::trace::{Thing, Who};
use crate::unit::Whereabouts;
use crate::war::steps_in;
use crate::{
    AirMission, Alert, Carrier, Claim, Goal, Ground, Mission, Place, Priority, Sector,
    SectorCommand, SeededRandom, Side, Sighting, StrategicPoint, Task, War,
};

/// Fewer enemies than this are not worth shells.
const WORTH_SHELLS: usize = 40;
/// Whoever doesn't save shells fires them at this many.
const WASTED_ON: usize = 15;
/// Shells never fall this close to where the general thinks that Finns are.
const TOO_CLOSE: f32 = 350.0;
/// Enemies this close to the main line, or behind it, are worth shells.
const NEAR_THE_LINE: f32 = 950.0;
/// So many enemies are worth a flight of bombers, which never bombs this close to where the general thinks that
/// Finns are.
const WORTH_BOMBS: usize = 150;
const TOO_CLOSE_TO_BOMB: f32 = 800.0;
/// Fighters are asked for only while the last bombs are this recent.
const BOMBED_LATELY: u64 = steps_in(60 * 60);
/// A company stays where it was sent for this long, and one with fewer men than this isn't sent to
/// help.
const STAYS_FOR: u64 = steps_in(70 * 60);
const FIT_TO_HELP: usize = 120;
/// Whoever has to take a place sends no fewer and no more companies than this.
const ATTACK_WITH: RangeInclusive<usize> = 3..=9;
/// Help isn't sent twice to the same place within this time.
const HELPS_AGAIN_AFTER: u64 = steps_in(60 * 60);
const SAME_PLACE: f32 = 600.0;
/// A company this close to its post is there.
const AT_ITS_POST: f32 = 300.0;
/// Enemies this close to where supplies come through threaten them.
const THREATENS_WITHIN: f32 = 800.0;
/// Raids go for Soviets who were seen within this time, as many as this in a night, and only from
/// companies this close.
const SEEN_LATELY: u64 = steps_in(4 * 60 * 60);
const RAIDS_A_NIGHT: usize = 3;
const RAIDS_FROM: f32 = 2_500.0;
/// The Branch General when a Platoon Leader is played. They know only what Reports tell them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct General {
    /// When each company was last sent somewhere.
    sent_at: Vec<Option<u64>>,
    /// Where each company belongs.
    posts: Vec<Option<Place>>,
    /// Where help was sent, and when.
    helped: Vec<(Place, u64)>,
    /// Posts that were lost today, and enemies who have been seen.
    lost: Vec<Place>,
    seen: Vec<Sighting>,
    /// Whether this night's counterattacks and raids have been ordered.
    has_struck_back: bool,
    random: SeededRandom,
    /// What they do well today.
    tactics: FinnishTactics,
}

impl General {
    pub fn new(sector: &mut Sector) -> Self {
        let random = sector.chance_for_others();
        let mut general = Self {
            random,
            tactics: FinnishTactics::default(),
            sent_at: vec![None; sector.units().len()],
            posts: vec![None; sector.units().len()],
            helped: Vec::new(),
            lost: Vec::new(),
            seen: Vec::new(),
            has_struck_back: false,
        };
        general.plan_the_day(sector);
        general
    }

    /// Someone who only watches while the player commands.
    pub fn who_waits(sector: &Sector) -> Self {
        let mut random = sector.chance_for_others();
        Self {
            tactics: sector.general_mastery().finnish_tactics(&mut random),
            random,
            sent_at: vec![None; sector.units().len()],
            posts: vec![None; sector.units().len()],
            helped: Vec::new(),
            lost: Vec::new(),
            seen: Vec::new(),
            has_struck_back: false,
        }
    }

    /// Takes over from the player during the day, and leaves every company where it was sent.
    pub fn takes_over(&mut self, sector: &Sector) {
        self.helped.clear();
        self.lost.clear();
        let now = sector.steps();
        for (unit, company) in sector.units().iter().enumerate() {
            self.sent_at[unit] = None;
            let at = middle(&company.believed_at(now));
            let mut posts = sector.land.finns.posts.iter().copied();
            self.posts[unit] =
                at.and_then(|at| posts.find(|post| distance(*post, at) <= SAME_PLACE));
        }
    }

    fn send(&mut self, sector: &mut Sector, unit: usize, task: Task) {
        self.sent_at[unit] = Some(sector.steps());
        sector.command(SectorCommand::Order { unit, task });
    }

    /// Gives each post to the nearest company that has none yet, at the start of a day.
    pub fn plan_the_day(&mut self, sector: &mut Sector) {
        self.tactics = sector.general_mastery().finnish_tactics(&mut self.random);
        self.lost.clear();
        self.seen.clear();
        self.has_struck_back = false;
        sector.trace.acts_on(sector.trace.why(Thing::Day));
        for unit in 0..sector.units().len() {
            sector.command(SectorCommand::Prioritise(unit, Priority::Normal));
        }
        if sector.is_broken()
            && !sector.asks_for_relief()
            && !matches!(sector.goal(), Some(Goal::FillUp(_)))
        {
            sector.command(SectorCommand::AskForRelief);
        }
        self.removes_commanders(sector);
        self.fills_the_posts(sector);
        sector.trace.has_acted();
    }

    /// Does what the generals above have just ordered, and answers whatever its own men write.
    pub fn acts_on(&mut self, alerts: &[Alert], sector: &mut Sector) {
        if alerts.contains(&Alert::Directed) {
            sector.trace.acts_on(sector.trace.why(Thing::Directive));
            self.lost.clear();
            self.fills_the_posts(sector);
            sector.trace.has_acted();
        }
        if alerts.contains(&Alert::ReportArrived) {
            self.reads(sector);
            self.hears_from_crews(sector);
        }
        if sector.has_generals_above() && sector.steps().is_multiple_of(LOOKS_EVERY) {
            looks_to_the_sky(sector);
        }
    }

    /// Asks for aircraft and does nothing else, if the player has left that to the Staff of a division that they
    /// command themselves.
    pub fn asks_for_aircraft_alone(&self, alerts: &[Alert], sector: &mut Sector) {
        if !sector.automation.is_air_automatic() || !sector.has_generals_above() {
            return;
        }
        let now = sector.steps();
        if alerts.contains(&Alert::ReportArrived) {
            let mut new = Vec::new();
            for report in sector
                .units()
                .iter()
                .flat_map(|it| it.dispatches().arriving(now))
            {
                if let Claim::Spotted(seen) | Claim::PatrolSaw(seen) = report.read.claim {
                    new.push((Vec::from_iter(report.event), seen));
                }
            }
            let crews = sector.seen_from_the_air().iter();
            let crews = crews.filter(|it| it.seen_at == now);
            new.extend(crews.map(|it| (sector.trace.why(at(it.at)), *it)));
            for (why, seen) in new {
                sector.trace.acts_on(why);
                self.bombs(sector, seen);
            }
            sector.trace.has_acted();
        }
        if now.is_multiple_of(LOOKS_EVERY) {
            looks_to_the_sky(sector);
        }
    }

    /// Acts on whomever aircraft have just seen, as if a company had written about them.
    fn hears_from_crews(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        let seen = sector.seen_from_the_air().iter();
        let new: Vec<Sighting> = seen.filter(|it| it.seen_at == now).copied().collect();
        for seen in new {
            sector.trace.acts_on(sector.trace.why(at(seen.at)));
            self.goes_by(sector, seen);
        }
        sector.trace.has_acted();
    }

    /// Enemies were seen here.
    fn goes_by(&mut self, sector: &mut Sector, seen: Sighting) {
        self.shells(sector, seen);
        self.bombs(sector, seen);
        sends_tanks(sector, seen);
        self.seen.push(seen);
        self.guards_the_supplies(sector, seen);
    }

    /// Asks for bombs on many enemies, until there are none left today.
    fn bombs(&self, sector: &mut Sector, seen: Sighting) {
        let units = sector.units().iter();
        let believed = units.flat_map(|unit| unit.believed_at(sector.steps()).platoons);
        let mut finns = believed.flatten();
        let is_safe = finns.all(|at| distance(at, seen.at) > TOO_CLOSE_TO_BOMB);
        if is_safe && seen.men >= WORTH_BOMBS && can_ask_for(sector, AirMission::CloseSupport) {
            sector.command(ask_for(AirMission::CloseSupport, seen.at));
        }
    }

    /// Sends the closest companies to take this place, more of them the more enemies were seen there.
    fn attacks(&mut self, sector: &mut Sector, place: Place, free: &mut Vec<(usize, Place)>) {
        let now = sector.steps();
        let counts = |seen: &&Sighting| {
            distance(seen.at, place) <= THREATENS_WITHIN && now < seen.seen_at + SEEN_LATELY
        };
        let enemies = self.seen.iter().filter(counts).map(|seen| seen.men).max();
        let needed = enemies.unwrap_or(0).div_ceil(FIT_TO_HELP);
        let away = |(_, at): &(usize, Place)| distance(*at, place);
        free.sort_by(|a, b| away(a).total_cmp(&away(b)));
        let sent = needed.clamp(*ATTACK_WITH.start(), *ATTACK_WITH.end());
        for (unit, _) in free.drain(..sent.min(free.len())) {
            self.posts[unit] = Some(place);
            self.send(sector, unit, Task::Attack(place));
        }
    }

    /// Everyone goes to a camp around this place, behind the front.
    fn fills_up(&mut self, sector: &mut Sector, place: Place) {
        let now = sector.steps();
        let units = sector.units().iter().enumerate();
        let mut free: Vec<(usize, Place)> = units
            .filter(|(_, unit)| !unit.is_manual)
            .filter_map(|(number, unit)| Some((number, middle(&unit.believed_at(now))?)))
            .collect();
        let camps = crate::long_war::camps(sector.land, place.into(), free.len(), now);
        for camp in camps {
            let away = |unit: &usize| distance(free[*unit].1, camp);
            let nearest = (0..free.len()).min_by(|a, b| away(a).total_cmp(&away(b)));
            let (unit, at) = free.swap_remove(nearest.expect("there are as many camps"));
            self.posts[unit] = Some(camp);
            if distance(at, camp) > AT_ITS_POST {
                self.send(sector, unit, Task::WithdrawTo(camp));
            }
        }
    }

    /// What was lost has to be taken back. The posts are those of the line that the division has to hold.
    fn fills_the_posts(&mut self, sector: &mut Sector) {
        let (goal, now) = (sector.goal(), sector.steps());
        let land = match goal {
            Some(Goal::Hold(line)) => sector.land.at_line(line),
            Some(Goal::Relieve(land)) => land,
            Some(Goal::FillUp(place)) => {
                self.fills_up(sector, place);
                return;
            }
            Some(Goal::Attack(_)) | None => sector.land,
        };
        let finns = &land.setting().finns;
        let (goes_back, goes_ahead) = (
            land.line() > sector.land.line(),
            land.line() < sector.land.line(),
        );
        let units = sector.units().iter().enumerate();
        // The enemy finds no houses to warm themselves in.
        let leaves = if goes_back {
            sector.villages_before(land)
        } else {
            Vec::new()
        };
        let mut free: Vec<(usize, Place)> = units
            .filter(|(_, unit)| !unit.is_manual && (goes_back || !unit.is_covering()))
            .filter_map(|(number, unit)| Some((number, middle(&unit.believed_at(now))?)))
            .collect();
        for village in leaves {
            sector.command(SectorCommand::Burn(village));
        }
        let cut_off_by = sector.places_that_cut_off();
        let lost_supplies: Vec<Place> = sector
            .known_holders()
            .filter(|(point, holder)| {
                let is_ours = point.belongs_to == Side::Finns
                    && (land.supplies_come_through(point) || cut_off_by.contains(&point.place));
                let goes = self.tactics.guards_supplies;
                goes && is_ours && *holder == Side::Soviets && !finns.posts.contains(&point.place)
            })
            .map(|(point, _)| point.place)
            .collect();
        if let Some(Goal::Attack(place)) = goal {
            self.attacks(sector, place, &mut free);
        }
        // Men and shells come through these, so they matter more than the ends of the line.
        let (first, last) = finns.posts.split_at(finns.posts_never_left);
        // Whoever only thinks of the front leaves the companies behind it where they are.
        let first = if self.tactics.defends_in_depth {
            first
        } else {
            &first[finns.posts_behind_the_line..]
        };
        let posts = first.iter().chain(&lost_supplies).chain(last);
        // Nobody stays behind when the division goes to another line.
        let moves = goes_back || goes_ahead;
        let others = finns.behind.iter().cycle();
        let others = others.take(if moves { free.len() } else { 0 });
        // The player's companies hold what they stand at.
        let manual = sector.units().iter().filter(|unit| unit.is_manual);
        let held: Vec<Place> = manual
            .filter_map(|unit| middle(&unit.believed_at(now)))
            .collect();
        let is_free = |post: &&Place| held.iter().all(|at| distance(*at, **post) > AT_ITS_POST);
        let posts = posts.chain(others).filter(is_free);
        let posts: Vec<Place> = posts.copied().take(free.len()).collect();
        // Nobody leaves a post that someone else would have to go to.
        let stays = |post: &Place| {
            let there = |(_, at): &(usize, Place)| distance(*at, *post) <= AT_ITS_POST;
            free.iter()
                .position(there)
                .map(|index| free.swap_remove(index))
        };
        let there: Vec<_> = posts.iter().map(stays).collect();
        for (post, there) in posts.into_iter().zip(there) {
            let away = |(_, at): &(usize, Place)| distance(*at, post);
            let company = there.unwrap_or_else(|| {
                let nearest =
                    (0..free.len()).min_by(|a, b| away(&free[*a]).total_cmp(&away(&free[*b])));
                free.swap_remove(nearest.expect("there are as many posts as companies"))
            });
            self.posts[company.0] = Some(post);
            let is_lost = sector
                .known_holders()
                .any(|(point, holder)| point.place == post && holder == Side::Soviets);
            if goes_back && away(&company) > AT_ITS_POST {
                self.send(sector, company.0, Task::WithdrawTo(post));
            } else if is_lost || goes_ahead && away(&company) > AT_ITS_POST {
                self.send(sector, company.0, Task::Attack(post));
            } else if away(&company) > AT_ITS_POST {
                self.send(sector, company.0, Task::Defend(post));
            }
        }
    }

    /// Whoever has lost the general's confidence is replaced.
    fn removes_commanders(&self, sector: &mut Sector) {
        for unit in 0..sector.units().len() {
            if sector.units()[unit].regard().standing < COMMANDER_REMOVED_BELOW {
                let company = Who::Company(unit);
                sector
                    .trace
                    .acts_on(sector.trace.why(Thing::Standing(company)));
                sector.command(SectorCommand::RemoveCommander(unit));
            }
        }
        for number in sector.superiors_in_disgrace() {
            let why = sector.trace.why(Thing::Standing(Who::Superior(number)));
            sector.trace.acts_on(why);
            sector.command(SectorCommand::RemoveSuperior(number));
        }
        sector.trace.acts_on(sector.trace.why(Thing::Day));
    }

    /// Acts on the Reports that arrive now.
    pub fn reads(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        for unit in 0..sector.units().len() {
            let covers = sector.units()[unit].is_covering();
            for report in sector.units()[unit].dispatches().arriving(now) {
                sector.trace.acts_on(report.event);
                match report.read.claim {
                    Claim::Spotted(seen) | Claim::PatrolSaw(seen) => {
                        self.goes_by(sector, seen);
                    }
                    Claim::NeedRadio(help) => sector.command(SectorCommand::SendRadio(unit, help)),
                    Claim::NeedSupplies => {
                        sector.command(SectorCommand::Prioritise(unit, Priority::High));
                    }
                    // Engineers go to every cut wire by themselves.
                    Claim::NeedEngineers => {}
                    Claim::NeedHelp
                    | Claim::BrokenThrough
                    | Claim::Withdrawing
                    | Claim::MenRan
                    | Claim::Surrendered => {
                        // Whoever covers the main line goes back by itself, and nobody holds its line.
                        if covers {
                            continue;
                        }
                        let post = self.posts[unit].filter(|post| !self.lost.contains(post));
                        if report.read.claim != Claim::NeedHelp {
                            if let Some(post) = post {
                                sector.trace.is_because(at(post), report.event);
                            }
                            self.lost.extend(post);
                        }
                        self.helps(sector, unit, report.read.claim);
                    }
                    _ => {}
                }
            }
        }
        self.acts_at_night(sector);
        sector.trace.has_acted();
    }

    /// Once it is dark after a day of battle, what was lost is taken back and the enemy gets no rest.
    fn acts_at_night(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        let is_a_storm = sector.land.weather_here(now).is_a_storm();
        if self.has_struck_back || is_a_storm || !is_evening(sector.land, now) {
            return;
        }
        self.has_struck_back = true;
        if self.tactics.strikes_back_at_night {
            self.strikes_back(sector);
        }
        if self.tactics.raids_at_night {
            self.raids(sector);
            self.cuts_their_road(sector);
        }
    }

    fn strikes_back(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        // Whatever cuts its own men off comes first.
        let mut places = sector.places_that_cut_off();
        for place in std::mem::take(&mut self.lost) {
            if !places.contains(&place) {
                places.push(place);
            }
        }
        for place in places {
            let mut units = sector.units().iter();
            let is_there = |at| distance(at, place) <= AT_ITS_POST;
            if units.any(|unit| middle(&unit.believed_at(now)).is_some_and(is_there)) {
                continue;
            }
            if let Some(unit) = self.nearest_to(sector, place, now) {
                sector.trace.acts_on(sector.why_it_is_taken_back(place));
                self.posts[unit] = Some(place);
                self.send(sector, unit, Task::Attack(place));
            }
        }
    }

    /// Sends men on skis to those who were seen last, from the nearest company that has none out yet.
    /// Only ten of its men go. The company stays at its post and can still be sent to help.
    fn raids(&self, sector: &mut Sector) {
        let now = sector.steps();
        let mut sent = vec![false; sector.units().len()];
        let mut raided: Vec<Place> = Vec::new();
        let lately = |seen: &&Sighting| seen.men > 0 && now < seen.seen_at + SEEN_LATELY;
        for seen in self.seen.iter().rev().filter(lately) {
            if raided.len() == RAIDS_A_NIGHT {
                return;
            }
            if raided.iter().any(|at| distance(*at, seen.at) < SAME_PLACE) {
                continue;
            }
            let away = |unit: &usize| {
                if sector.units()[*unit].is_covering() || sector.units()[*unit].is_manual {
                    return None;
                }
                let (men, _) = sector.units()[*unit].told_strength(now);
                let at = middle(&sector.units()[*unit].believed_at(now))?;
                (men >= FIT_TO_HELP).then_some(distance(at, seen.at))
            };
            let free = (0..sent.len()).filter(|unit| !sent[*unit]);
            let near = free.filter_map(|unit| Some((unit, away(&unit)?)));
            let near = near.filter(|(_, away)| *away <= RAIDS_FROM);
            if let Some((unit, _)) = near.min_by(|(_, a), (_, b)| a.total_cmp(b)) {
                sent[unit] = true;
                raided.push(seen.at);
                let task = Task::Patrol(seen.at);
                sector.trace.acts_on(sector.trace.why(at(seen.at)));
                sector.command(SectorCommand::Order { unit, task });
            }
        }
        self.goes_for_their_supplies(sector, &sent);
    }

    /// One more Patrol goes to the closest road or railway behind the enemy, and cuts it if nobody is there.
    fn goes_for_their_supplies(&self, sector: &mut Sector, sent: &[bool]) {
        let now = sector.steps();
        let middle_of = |unit: usize| {
            let company = &sector.units()[unit];
            let can = !sent[unit] && !company.is_covering() && !company.is_manual;
            (can && company.told_strength(now).0 >= FIT_TO_HELP)
                .then(|| middle(&company.believed_at(now)))?
        };
        let from = (0..sent.len()).filter_map(|unit| Some((unit, middle_of(unit)?)));
        let ways = from.filter_map(|(unit, from)| {
            Some((unit, from, sector.supply_way_near(from.into(), RAIDS_FROM)?))
        });
        let closest = ways
            .min_by(|(_, a, to), (_, b, other)| distance(*a, *to).total_cmp(&distance(*b, *other)));
        if let Some((unit, _, place)) = closest {
            let task = Task::Patrol(place);
            sector.trace.acts_on(sector.trace.why(Thing::Day));
            sector.command(SectorCommand::Order { unit, task });
        }
    }

    /// North of Lake Ladoga the enemy hangs on a single road. Companies that nobody needs elsewhere go around him
    /// through the woods, and take the closest place on it that he isn't at.
    fn cuts_their_road(&mut self, sector: &mut Sector) {
        let now = sector.steps();
        let lately = |seen: &&Sighting| seen.men > 0 && now < seen.seen_at + SEEN_LATELY;
        let seen = self.seen.iter().filter(lately);
        let seen: Vec<Point> = seen.map(|it| it.at.into()).collect();
        let Some(place) = sector.place_to_cut_their_road(&seen) else {
            return;
        };
        let units = (0..sector.units().len()).filter(|unit| self.can_help(sector, *unit));
        let from = units.filter_map(|unit| {
            let at = middle(&sector.units()[unit].believed_at(now))?;
            Some((unit, distance(at, place)))
        });
        let mut free: Vec<(usize, f32)> = from.collect();
        free.sort_by(|(_, a), (_, b)| a.total_cmp(b));
        // The others may be needed at the front.
        free.truncate(free.len().div_ceil(2));
        sector.trace.acts_on(sector.trace.why(Thing::Day));
        for (unit, _) in free {
            self.posts[unit] = Some(place);
            self.send(sector, unit, Task::Attack(place));
        }
    }

    fn shells(&self, sector: &mut Sector, seen: Sighting) {
        let units = sector.units().iter();
        let believed = units.flat_map(|unit| unit.believed_at(sector.steps()).platoons);
        let mut finns = believed.flatten();
        let is_safe = finns.all(|at| distance(at, seen.at) > TOO_CLOSE);
        let mut missions = sector.guns().missions().iter();
        let is_new = missions.all(|it| distance(it.at, seen.at) > Mission::REACH as f32);
        // Shells do little to men in a trench.
        let is_exposed = !sector.land.ground.is_entrenched(seen.at.into());
        let is_worth_it = if self.tactics.saves_shells {
            seen.men >= WORTH_SHELLS && is_exposed
        } else {
            seen.men >= WASTED_ON
        };
        let parts = sector.land.front.parts.iter();
        let to_the_line = parts.map(|part| distance(*part, seen.at));
        let to_the_line = to_the_line.fold(f32::INFINITY, f32::min);
        let is_near = to_the_line < NEAR_THE_LINE || sector.land.is_behind_the_line(seen.at.into());
        if is_worth_it && is_near && is_safe && is_new {
            if seen.men >= WORTH_SHELLS && sector.a_fort_can_fire_at(seen.at) {
                sector.command(SectorCommand::AskAFort(seen.at));
                return;
            }
            if sector.guns_reach(seen.at) {
                sector.command(SectorCommand::Shell(seen.at));
            }
        }
    }

    /// Sends a company to where supplies come through, if enemies are close to it.
    fn guards_the_supplies(&mut self, sector: &mut Sector, seen: Sighting) {
        if !self.tactics.guards_supplies {
            return;
        }
        let ours = sector.land.setting().points.iter();
        let ours = ours.filter(|it| it.belongs_to == Side::Finns);
        let ours = ours.filter(|it| sector.land.supplies_come_through(it));
        let away = |point: &&StrategicPoint| distance(point.place, seen.at);
        let nearest = ours.min_by(|a, b| away(a).total_cmp(&away(b)));
        if let Some(point) = nearest.filter(|it| away(it) <= THREATENS_WITHIN) {
            self.sends_help(sector, point.place, None);
        }
    }

    /// Sends a company behind this one, or to the village or junction it leaves open.
    fn helps(&mut self, sector: &mut Sector, unit: usize, claim: Claim) {
        let now = sector.steps();
        let Some(at) = middle(&sector.units()[unit].believed_at(now)) else {
            return;
        };
        let to = if claim == Claim::NeedHelp {
            at
        } else {
            let towns = sector.land.ground.towns.iter().copied();
            let nearest = towns.min_by(|a, b| distance(at, *a).total_cmp(&distance(at, *b)));
            nearest.expect("every Sector has a town")
        };
        self.sends_help(sector, to, Some(unit));
    }

    /// Sends whoever can be there first, unless that is the company that asked for it.
    fn sends_help(&mut self, sector: &mut Sector, to: Place, asked: Option<usize>) {
        let now = sector.steps();
        self.helped
            .retain(|(_, sent_at)| now < sent_at + HELPS_AGAIN_AFTER);
        let mut helped = self.helped.iter();
        if helped.any(|(place, _)| distance(*place, to) < SAME_PLACE) {
            return;
        }
        let Some(helper) = self.nearest_to(sector, to, now) else {
            return;
        };
        if Some(helper) != asked {
            self.helped.push((to, now));
            self.send(sector, helper, Task::Defend(to));
        }
    }

    /// A company behind the line that is strong enough and hasn't just been sent somewhere, as far as
    /// Reports say. A good general takes the one that can be there first. One
    /// that only a runner can reach sets out later.
    fn nearest_to(&self, sector: &Sector, place: Place, now: u64) -> Option<usize> {
        let can_go = |unit: &usize| {
            let rested = self.sent_at[*unit].is_none_or(|at| now > at + STAYS_FOR);
            rested && self.can_help(sector, *unit)
        };
        let from = |unit: usize| middle(&sector.units()[unit].believed_at(now));
        let skis = Ground::Woods
            .pace(Mover::Skis)
            .expect("skiers can go anywhere");
        let hears_late = |unit: usize| match sector.carrier(unit) {
            Carrier::Runner => sector.units()[unit].runner_takes(),
            Carrier::Telephone | Carrier::Radio => 0,
        };
        (0..sector.units().len())
            .filter(can_go)
            .filter_map(|unit| {
                let walks = distance(from(unit)?, place) / skis;
                if !self.tactics.sends_the_nearest {
                    return Some((unit, 0.0));
                }
                Some((
                    unit,
                    walks + hears_late(unit) as f32 / War::STEPS_PER_SECOND as f32,
                ))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(unit, _)| unit)
    }

    fn can_help(&self, sector: &Sector, unit: usize) -> bool {
        let now = sector.steps();
        let is_needed = self.posts[unit].is_some_and(|post| {
            let finns = &sector.land.finns;
            finns.posts[..finns.posts_never_left].contains(&post)
        });
        let unit = &sector.units()[unit];
        let (men, _) = unit.told_strength(now);
        !is_needed && !unit.is_covering() && !unit.is_manual && men >= FIT_TO_HELP
    }
}

/// The nearest lent tanks that can get there go after enemy tanks, unless they are already on their way to
/// them.
fn sends_tanks(sector: &mut Sector, seen: Sighting) {
    if seen.tanks == 0 {
        return;
    }
    let task = Task::Attack(seen.at);
    let away = |company: &usize| distance(sector.tank_companies()[*company].place(), seen.at);
    let is_sent_there = |company: &usize| {
        let last = sector.tank_companies()[*company]
            .dispatches()
            .orders()
            .last();
        let to = last.and_then(|order| match order.task {
            // Its runner may not have got through.
            Task::Attack(to) if sector.steps() < order.written_at + HELPS_AGAIN_AFTER => Some(to),
            _ => None,
        });
        to.is_some_and(|to| distance(to, seen.at) < SAME_PLACE)
    };
    let all = 0..sector.tank_companies().len();
    let can_go = all.filter(|company| sector.tanks_can(*company, task));
    let nearest = can_go.min_by(|a, b| away(a).total_cmp(&away(b)));
    if let Some(company) = nearest.filter(|it| !is_sent_there(it)) {
        sector.command(SectorCommand::OrderTanks { company, task });
    }
}

/// Whether a day of battle is over and it is dark.
fn is_evening(land: crate::Land, now: u64) -> bool {
    land.is_dark(now) && now % DAY > DAY / 2
}

fn middle(known: &Whereabouts) -> Option<Place> {
    known.middle()
}

fn distance(a: Place, b: Place) -> f32 {
    Point::from(a).distance(b.into())
}

/// Whether it makes sense to ask for more aircraft of this kind today.
fn can_ask_for(sector: &Sector, mission: AirMission) -> bool {
    sector.has_generals_above()
        && mission.aircraft().is_there()
        && crate::air::is_flown_in(sector.land, sector.land.front.parts[0], sector.steps())
        && !sector.has_asked_for_aircraft(mission)
        && !sector.has_just_been_refused(mission)
}

/// An AI never sends anyone into bad weather.
fn ask_for(mission: AirMission, at: Place) -> SectorCommand {
    SectorCommand::AskForAircraft(crate::AirPlan::usual(mission, at))
}

/// Every morning someone looks at the ground in front of the line, and fighters come once bombs have fallen.
fn looks_to_the_sky(sector: &mut Sector) {
    let now = sector.steps();
    if can_ask_for(sector, AirMission::Reconnaissance) {
        let parts = &sector.land.front.parts;
        let middle = parts[parts.len() / 2];
        sector.trace.acts_on(sector.trace.why(Thing::Day));
        let command = ask_for(AirMission::Reconnaissance, middle);
        sector.command(command);
        sector.trace.has_acted();
    }
    let wanted = sector.wants_from_the_air(Side::Finns);
    if let Some((place, _)) = wanted.filter(|_| can_ask_for(sector, AirMission::SupplyDrop)) {
        sector.trace.acts_on(sector.trace.why(Thing::Day));
        sector.command(ask_for(AirMission::SupplyDrop, place));
        sector.trace.has_acted();
    }
    let bombed = sector.sky.bombed.filter(|(_, at)| now < at + BOMBED_LATELY);
    let Some((place, _)) = bombed else { return };
    if can_ask_for(sector, AirMission::Patrol) {
        sector
            .trace
            .acts_on(sector.trace.why(Thing::Bombed(Side::Finns)));
        sector.command(ask_for(AirMission::Patrol, place));
        sector.trace.has_acted();
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::trace::What;
    use crate::{Land, Reason};

    const GOOD: FinnishTactics = FinnishTactics {
        defends_in_depth: true,
        saves_shells: true,
        guards_supplies: true,
        sends_the_nearest: true,
        strikes_back_at_night: true,
        raids_at_night: true,
    };

    fn good_general(sector: &mut Sector) -> General {
        General {
            tactics: GOOD,
            ..General::new(sector)
        }
    }

    fn missions_after(seen: &[(i32, i32, usize)]) -> usize {
        missions_with(GOOD, seen)
    }

    fn missions_with(tactics: FinnishTactics, seen: &[(i32, i32, usize)]) -> usize {
        let sector = &mut Sector::new(1);
        let mut general = good_general(sector);
        general.tactics = tactics;
        for (east, north, men) in seen.iter().copied() {
            let at = Place { east, north };
            general.shells(
                sector,
                Sighting {
                    at,
                    men,
                    tanks: 0,
                    seen_at: 0,
                },
            );
        }
        sector.guns().missions().len()
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 32, ..Default::default() })]

        #[test]
        fn shells_fall_only_on_a_crowd_near_the_line_and_away_from_finns(
            east in 1_300i32..6_200, before in 0i32..2_300, men in 0usize..80, more in 0usize..80,
        ) {
            let at = |men| [(east, 2_350 - before, men)];
            let falls = missions_after(&at(men)) > 0;
            // They are worth no less if more of them stand there.
            proptest::prop_assert!(!falls || missions_after(&at(men + more)) > 0);
            let place = Point::from(Place { east, north: 2_350 - before });
            if falls {
                let sector = Sector::new(1);
                let mut finns = sector.units().iter().flat_map(|unit| unit.platoons());
                proptest::prop_assert!(finns.all(|it| it.at.distance(place) >= TOO_CLOSE - 1.0));
                let far = missions_after(&[(east, 2_350 - NEAR_THE_LINE as i32 - 300, men)]);
                proptest::prop_assert_eq!(far, 0);
            }
            // Whoever is right in front of it counts, if there are enough of them.
            let crowd = missions_after(&[(east, 1_700, 80)]);
            proptest::prop_assert_eq!(crowd, 1);
            proptest::prop_assert_eq!(missions_after(&[(east, 1_700, 0)]), 0);
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 32, ..Default::default() })]

        /// Every company goes to the line that the division was told to hold, and nobody stays behind.
        #[test]
        fn the_whole_division_goes_where_it_is_told_to(
            division in 0usize..6, held in 0usize..4, other in 0usize..4, seed in 0u64..9,
        ) {
            let lines = Land::on_the_first_day()[division].lines();
            let (held, other) = (lines[held % lines.len()], lines[other % lines.len()]);
            let sector = &mut Sector::at(held, seed);
            let mut general = good_general(sector);
            sector.is_directed(0, (Goal::Hold(other.line()), Reason::StandFast), 0);
            sector.directives_arrive();
            general.acts_on(&[Alert::Directed], sector);
            let finns = &other.setting().finns;
            let posts: Vec<Place> = general.posts.iter().flatten().copied().collect();
            if held != other {
                // None of its posts stays empty, and none of its companies stays behind.
                proptest::prop_assert!(finns.posts.iter().all(|post| posts.contains(post)));
                let its_own = |unit: &&crate::Unit| !unit.is_covering();
                let companies = sector.units().iter().filter(its_own).count();
                proptest::prop_assert!(posts.len() >= companies);
            }
            let is_its = |post: &Place| finns.posts.contains(post) || finns.behind.contains(post);
            proptest::prop_assert!(posts.iter().all(is_its));
        }

        /// A place that cuts companies off is attacked because of every one of them, and not because of those who
        /// are cut off elsewhere.
        #[test]
        fn a_place_is_taken_back_because_of_those_it_cuts_off(
            places in proptest::collection::vec(proptest::prelude::any::<proptest::sample::Index>(), 1..6), seed: u64,
        ) {
            let sector = &mut Sector::new(seed);
            let mut general = good_general(sector);
            general.sent_at.fill(None);
            general.posts.fill(None);
            general.lost.clear();
            let points: Vec<Place> = sector.land.points.iter().map(|it| it.place).collect();
            let by: Vec<Place> = places.iter().map(|it| *it.get(&points)).collect();
            for (unit, place) in by.iter().enumerate() {
                sector.cuts_off(unit, *place);
            }
            general.strikes_back(sector);
            for (_, event) in sector.trace.all() {
                let What::Orders(_, Task::Attack(place)) = event.what else { continue };
                let mut because: Vec<Who> = event.causes.iter().map(|id| sector.trace.get(*id))
                    .filter(|it| it.what == What::NoWayThrough).map(|it| it.who).collect();
                because.sort_by_key(|it| format!("{it:?}"));
                let cut_off = by.iter().enumerate().filter(|(_, it)| **it == place);
                let cut_off: Vec<Who> = cut_off.map(|(unit, _)| Who::Company(unit)).collect();
                proptest::prop_assert!(!cut_off.is_empty());
                proptest::prop_assert_eq!(because, cut_off);
            }
            let is_attacked = |place: &Place| general.posts.contains(&Some(*place));
            let units = sector.units().iter();
            let held: Vec<Place> = units.filter_map(|it| middle(&it.believed_at(0))).collect();
            let free = |place: &&Place| held.iter().all(|it| distance(*it, **place) > AT_ITS_POST);
            proptest::prop_assert!(by.iter().find(free).is_none_or(is_attacked));
        }

        /// The more enemies were seen there, the more companies attack a place, and never too few or too many.
        #[test]
        fn more_enemies_never_draw_fewer_companies(
            division in 0usize..6, seed in 0u64..9, men in 0usize..900, more in 0usize..900,
        ) {
            let attackers = |men: usize| {
                let sector = &mut Sector::at(Land::on_the_first_day()[division], seed);
                let mut general = good_general(sector);
                let place = sector.land.points[0].place;
                general.seen = vec![Sighting { at: place, men, tanks: 0, seen_at: 0 }];
                sector.is_directed(0, (Goal::Attack(place), Reason::CanBeTakenBack), 0);
                sector.directives_arrive();
                general.acts_on(&[Alert::Directed], sector);
                let attacks = |unit: &&crate::Unit| {
                    let mut orders = unit.dispatches().orders().iter();
                    orders.any(|order| order.asked == Task::Attack(place))
                };
                sector.units().iter().filter(attacks).count()
            };
            let (few, many) = (attackers(men), attackers(men + more));
            proptest::prop_assert!(few <= many);
            proptest::prop_assert!(ATTACK_WITH.contains(&few) && ATTACK_WITH.contains(&many));
        }
    }

    #[test]
    fn a_poor_general_wastes_shells_on_a_few_men() {
        let poor = FinnishTactics {
            saves_shells: false,
            ..GOOD
        };
        assert_eq!(missions_with(poor, &[(3_300, 1_700, 15)]), 1);
        assert_eq!(missions_with(poor, &[(3_300, 1_700, 14)]), 0);
    }

    #[test]
    fn a_poor_general_leaves_the_supplies_and_the_places_behind_the_line_alone() {
        let plans = |tactics: FinnishTactics, lost: Option<Place>| {
            let sector = &mut Sector::new(1);
            let mut general = good_general(sector);
            general.tactics = tactics;
            general.sent_at.fill(None);
            general.posts.fill(None);
            if let Some(place) = lost {
                let at = Point::from(place);
                sector.tell_who_holds(at, Side::Soviets);
            }
            general.fills_the_posts(sector);
            general.posts
        };
        let supplies = Land::summa().setting().points.iter();
        let mut supplies = supplies.filter(|it| it.belongs_to == Side::Finns);
        let place = supplies.rfind(|it| it.brings_supplies()).unwrap().place;
        assert!(plans(GOOD, Some(place)).contains(&Some(place)));
        let ignores = FinnishTactics {
            guards_supplies: false,
            ..GOOD
        };
        assert!(!plans(ignores, Some(place)).contains(&Some(place)));
        let shallow = FinnishTactics {
            defends_in_depth: false,
            ..GOOD
        };
        assert!(plans(GOOD, None).contains(&Some(Land::summa().ground.towns[0])));
        assert!(!plans(shallow, None).contains(&Some(Land::summa().ground.towns[0])));
    }

    #[test]
    fn soviets_in_a_trench_are_not_worth_shells() {
        let trench = Land::summa()
            .setting()
            .ground
            .trenches
            .iter()
            .flat_map(|trench| trench.iter());
        let far = |place: &&Place| {
            let sector = Sector::new(1);
            let mut platoons = sector.units().iter().flat_map(|unit| unit.platoons());
            platoons.all(|it| distance(it.place(), **place) > 2.0 * TOO_CLOSE)
        };
        let empty = trench.into_iter().find(far).expect("some of it is empty");
        assert_eq!(missions_after(&[(empty.east, empty.north, 200)]), 0);
        assert_eq!(missions_after(&[(empty.east, empty.north - 100, 200)]), 1);
    }

    #[test]
    fn help_goes_to_supplies_that_enemies_come_close_to() {
        let supplies = Land::summa().setting().points.iter();
        let mut supplies = supplies.filter(|it| it.belongs_to == Side::Finns);
        let place = supplies.rfind(|it| it.brings_supplies()).unwrap().place;
        let helped = |off: i32| {
            let sector = &mut Sector::new(1);
            let mut general = good_general(sector);
            let at = Place {
                north: place.north - off,
                ..place
            };
            let seen = Sighting {
                at,
                men: 50,
                tanks: 0,
                seen_at: 0,
            };
            // Whoever was just sent to a post stays there for a while.
            general.sent_at.fill(None);
            general.guards_the_supplies(sector, seen);
            general.helped
        };
        assert_eq!(helped(800), [(place, 0)]);
        assert_eq!(helped(801), []);
    }

    #[test]
    fn the_same_place_is_not_shelled_twice() {
        assert_eq!(missions_after(&[(3_300, 1_700, 40), (3_400, 1_700, 40)]), 1);
        assert_eq!(missions_after(&[(3_300, 1_700, 40), (3_401, 1_700, 40)]), 2);
    }

    #[test]
    fn a_company_that_broke_gets_help_at_the_closer_of_summa_and_lahde() {
        let [summa, lahde] = [Land::summa().ground.towns[0], Land::summa().ground.towns[1]];
        let mut sent_to = Vec::new();
        for unit in 0..Sector::new(1).units().len() {
            let sector = &mut Sector::new(1);
            let mut general = good_general(sector);
            let at = middle(&sector.units()[unit].believed_at(0)).expect("it is there");
            general.helps(sector, unit, Claim::BrokenThrough);
            general.helps(sector, unit, Claim::BrokenThrough);
            let is_near_summa = distance(at, summa) < distance(at, lahde);
            let closer = if is_near_summa { summa } else { lahde };
            assert!(general.helped.len() <= 1);
            assert!(general.helped.iter().all(|(to, _)| *to == closer));
            sent_to.extend(general.helped);
        }
        assert!([summa, lahde].iter().all(|it| sent_to.contains(&(*it, 0))));
    }

    #[test]
    fn a_lost_post_is_attacked_by_whoever_is_free_unless_someone_is_there() {
        let gone_to = |lost: Place| {
            let sector = &mut Sector::new(1);
            let mut general = good_general(sector);
            general.sent_at.fill(None);
            general.posts.fill(None);
            general.lost = vec![lost];
            general.strikes_back(sector);
            assert!(general.lost.is_empty());
            let sent = general.posts.iter().filter(|post| **post == Some(lost));
            sent.count()
        };
        let nobody_there = Place {
            east: 4_000,
            north: 3_000,
        };
        assert_eq!(gone_to(nobody_there), 1);
        // A company starts here.
        assert_eq!(gone_to(Land::summa().finns.posts[5]), 0);
    }

    #[test]
    fn it_is_evening_once_the_day_of_battle_is_over() {
        let hours = (0..24).filter(|hour| is_evening(crate::Land::summa(), hour * DAY / 24));
        assert!(hours.eq(16..24));
    }

    #[test]
    fn raids_go_to_different_camps_seen_lately_from_different_companies() {
        let raids = |seen: &[(i32, usize, u64)]| {
            let sector = &mut Sector::new(1);
            let mut general = good_general(sector);
            let camps = seen.iter().map(|(east, men, seen_at)| Sighting {
                at: Place {
                    east: *east,
                    north: 1_700,
                },
                men: *men,
                tanks: 1,
                seen_at: *seen_at,
            });
            general.seen = camps.collect();
            general.raids(sector);
            let orders = sector.units().iter().map(|unit| {
                let orders = unit.dispatches().orders().iter();
                let patrols = orders.filter(|order| matches!(order.task, Task::Patrol(_)));
                patrols.count()
            });
            let orders: Vec<_> = orders.collect();
            assert!(orders.iter().all(|sent| *sent <= 1));
            orders.iter().sum::<usize>()
        };
        assert_eq!(raids(&[(3_000, 50, 0)]), 1);
        assert_eq!(raids(&[(3_000, 0, 0)]), 0);
        assert_eq!(raids(&[(3_000, 50, 0), (3_599, 50, 0)]), 1);
        assert_eq!(raids(&[(3_000, 50, 0), (3_600, 50, 0)]), 2);
        let four = [
            (1_000, 50, 0),
            (3_000, 50, 0),
            (4_500, 50, 0),
            (6_000, 50, 0),
        ];
        assert_eq!(raids(&four), 3);
    }

    #[test]
    fn a_company_at_one_of_the_posts_stays_there() {
        let sector = &mut Sector::new(1);
        let mut general = good_general(sector);
        general.posts.fill(None);
        general.fills_the_posts(sector);
        for (unit, company) in sector.units().iter().enumerate() {
            let at = middle(&company.believed_at(0)).expect("it is there");
            if let Some(post) = Land::summa()
                .finns
                .posts
                .iter()
                .find(|post| distance(**post, at) <= AT_ITS_POST)
            {
                assert_eq!(general.posts[unit], Some(*post), "{unit}");
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        /// With nobody else to raid, one Patrol goes for the supplies of the enemy, if a company is close
        /// enough to their roads or railways. Without other Sectors, nobody does.
        #[test]
        fn a_company_goes_for_the_closest_supplies_of_the_enemy(
            seed: u64, land in any::<prop::sample::Index>(), is_alone: bool,
        ) {
            let lands = Land::on_the_first_day();
            let mut sector = Sector::at(lands[land.index(lands.len())], seed);
            if is_alone {
                sector.roll.above.clear();
            }
            prop_assert_eq!(sector.has_generals_above(), !is_alone);
            let mut general = good_general(&mut sector);
            general.seen.clear();
            let companies = sector.units().iter().filter(|it| !it.is_covering());
            let companies = companies.filter_map(|it| middle(&it.believed_at(0)));
            let ways = companies.filter_map(|at| {
                let way = sector.supply_way_near(at.into(), RAIDS_FROM)?;
                Some(distance(at, way))
            });
            let nearest = ways.min_by(f32::total_cmp);
            general.raids(&mut sector);
            let mut raids = Vec::new();
            for unit in sector.units() {
                for order in unit.dispatches().orders() {
                    if let (Task::Patrol(to), Some(at)) = (order.task, middle(&unit.believed_at(0))) {
                        prop_assert!(!sector.land().is_behind_the_line(to.into()));
                        raids.push(distance(at, to));
                    }
                }
            }
            prop_assert!(!is_alone || raids.is_empty());
            prop_assert_eq!(raids, Vec::from_iter(nearest));
        }
    }
}
