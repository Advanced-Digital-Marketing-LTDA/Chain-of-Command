//! What the sector writes into its trace. None of this changes anything in the battle.

use crate::convoys::{LostTruck, Transport};
use crate::day::DAY;
use crate::morale::Morale;
use crate::platoon::Platoon;
use crate::points::TAKEN_WITHIN;
use crate::railways::{Cut, LineCut};
use crate::sector::Sector;
use crate::soviets::Doing;
use crate::terrain::Point;
use crate::trace::{EventId, FightResult, Move, Shape, Thing, Trace, What, Who};
use crate::unit::{PLATOONS, Stance};
use crate::{
    Answer, Carrier, Claim, Good, Group, Mission, Place, Regard, SectorCommand, Side,
    StrategicPoint, Task, UnitBattle,
};

/// Comfort has to change by this many percent to be worth noting.
const A_CHANGE_OF_COMFORT: u32 = 5;
/// Somebody this close to a place is the reason why others go there, in metres.
const NEAR: f32 = 600.0;
/// Tanks fire this far, in metres, and nobody fires farther.
const IN_REACH: f32 = 1_000.0;

type Which = (usize, usize);

/// A company before something reaches it.
pub(crate) struct Before {
    reports: usize,
    patrols: usize,
    regard: Regard,
}

/// What each group was doing, and where.
pub(crate) type Moves = Vec<(Move, Place)>;

pub(crate) fn who((unit, index): Which) -> Who {
    Who::Platoon(unit, index)
}

pub(crate) fn at(place: Place) -> Thing {
    Thing::At(place.east, place.north)
}

fn shape(men: usize, tanks: usize, morale: Morale) -> Shape {
    Shape {
        men,
        tanks,
        morale: morale.left(),
    }
}

fn of_platoon(platoon: &Platoon) -> Shape {
    shape(platoon.men, 0, platoon.morale)
}

fn of_group(group: &Group) -> Shape {
    shape(group.men, group.tanks, group.morale)
}

fn percent(part: f32) -> u32 {
    (part * 100.0).round() as u32
}

impl Group {
    pub(crate) fn moves(&self) -> (Move, Place) {
        let here = self.place();
        match self.doing {
            Doing::Waiting(_) => (Move::Waits, here),
            Doing::Gathering(_) => (Move::Gathers, self.gathers_at.into()),
            Doing::Attacking => (Move::Attacks, self.aim.target),
            Doing::Holding => (Move::Holds, self.aim.target),
            Doing::Retreating => (Move::Retreats, self.gathers_at.into()),
            Doing::Gone => (Move::Leaves, here),
        }
    }
}

impl Sector {
    /// Everything that has happened, and why.
    pub fn trace(&self) -> &Trace {
        &self.trace
    }

    pub(crate) fn forgets_all_but_the_last_day(&mut self) {
        self.trace.forgets_before(self.steps.saturating_sub(DAY));
    }

    pub(crate) fn happens(
        &mut self,
        who: Who,
        what: What,
        because: impl IntoIterator<Item = EventId>,
    ) -> EventId {
        self.trace.happens(self.steps, who, what, because)
    }

    /// The player leads these from now on, because they want to or because they have just fallen.
    pub(crate) fn player_takes_over(&mut self, who: Who) -> EventId {
        let before = [Thing::PlayerFell, Thing::PlayerTookOver].map(|it| self.trace.is_over(it));
        let because = before.concat();
        let id = if because.is_empty() {
            self.trace.acts_as_the_player();
            let id = self.decides(who, What::TakesOver);
            self.trace.has_acted();
            id
        } else {
            self.happens(who, What::TakesOver, because)
        };
        self.trace.is_because(Thing::PlayerTookOver, [id]);
        id
    }

    /// What the day or a punishment has done to the Branch General's Standing.
    pub(crate) fn general_is_judged(&mut self, before: i32, now: i32, because: &[EventId]) {
        if before != now {
            let because = because.iter().copied();
            self.happens(Who::General, What::Stands(before, now), because);
        }
    }

    pub(crate) fn decides(&mut self, who: Who, what: What) -> EventId {
        self.trace.decides(self.steps, who, what, [])
    }

    /// The battle begins, and everyone is there because of that.
    pub(crate) fn begins(&mut self) {
        let id = self.happens(Who::General, What::Begins, []);
        for thing in [Thing::Day, Thing::Depots, Thing::Plan] {
            self.trace.is_because(thing, [id]);
        }
        for unit in 0..self.units.len() {
            let company = Who::Company(unit);
            for thing in [
                Thing::Post(company),
                Thing::Order(company),
                Thing::Goods(company),
                Thing::Comfort(company),
                Thing::Regard(company),
                Thing::Wrote(company),
                Thing::Told(company),
            ] {
                self.trace.is_because(thing, [id]);
            }
            for index in 0..PLATOONS {
                let post = Thing::Post(Who::Platoon(unit, index));
                self.trace.is_because(post, [id]);
            }
            self.company_fares(unit, &[id]);
        }
        for number in 0..self.superiors.len() {
            let regard = Thing::Regard(Who::Superior(number));
            self.trace.is_because(regard, [id]);
        }
        self.soviets_have_a_plan(&[]);
    }

    /// Whatever has changed in this platoon happened because of this.
    pub(crate) fn platoon_fares(&mut self, which: Which, because: &[EventId]) -> Option<EventId> {
        let shape = of_platoon(self.platoon(which));
        if self.trace.is_like(who(which), shape) {
            return None;
        }
        let shells = self.trace.why(Thing::Shelled(who(which)));
        let because = because.iter().copied().chain(shells);
        let fills = self.trace.had_nobody(who(which)) && shape.men > 0;
        let changed = self.trace.fares(self.steps, who(which), shape, because);
        if let Some(id) = changed {
            self.trace.is_over(Thing::Shelled(who(which)));
            // Nobody was left of it, so its new men are also why it is where it is.
            if fills {
                self.trace.is_also_because(Thing::Post(who(which)), id);
            }
            // The radio man has run or surrendered with everyone else.
            if shape.men == 0 && self.platoon(which).radio_man {
                self.trace.is_also_because(Thing::RadioMen(which.0), id);
            }
        }
        changed
    }

    /// The same for a company, except for the platoon that is fought man by man, which sees to itself.
    pub(crate) fn company_fares(&mut self, unit: usize, because: &[EventId]) {
        for index in 0..PLATOONS {
            if !self.platoon((unit, index)).by_hand {
                self.platoon_fares((unit, index), because);
            }
        }
    }

    pub(crate) fn group_fares(&mut self, group: usize, because: &[EventId]) -> Option<EventId> {
        let shape = of_group(&self.army.groups[group]);
        let because = because.iter().copied();
        self.trace
            .fares(self.steps, Who::Soviets(group), shape, because)
    }

    pub(crate) fn groups_fare(&mut self, because: &[EventId]) {
        for group in 0..self.army.groups.len() {
            self.group_fares(group, because);
        }
    }

    /// Time without a fight changes how everyone feels, and hunger and cold take men.
    pub(crate) fn everyone_rests(&mut self, back: &[Vec<usize>]) {
        for unit in 0..self.units.len() {
            let company = Who::Company(unit);
            let because = [Thing::Regard(company), Thing::Comfort(company)];
            let because = self.trace.why_all(because);
            for index in 0..PLATOONS {
                if self.platoon((unit, index)).by_hand {
                    continue;
                }
                let platoon = Who::Platoon(unit, index);
                let had_run = self.trace.has(Thing::Running(platoon));
                let changed = self.platoon_fares((unit, index), &because);
                let mut calm = Vec::from_iter(changed);
                if back[unit].contains(&index) {
                    let ran = self
                        .trace
                        .why_all([Thing::Running(platoon), Thing::Post(platoon)]);
                    let id = self.happens(platoon, What::GoesBack, ran.into_iter().chain(changed));
                    calm = vec![id];
                }
                if had_run && !self.units[unit].platoons[index].flees {
                    calm.extend(self.trace.is_over(Thing::Running(platoon)));
                    calm.extend(because.iter().copied());
                    self.trace.is_because(Thing::Post(platoon), calm);
                }
            }
        }
        for group in 0..self.army.groups.len() {
            let because = self.trace.why(Thing::Comfort(Who::Soviets(group)));
            self.group_fares(group, &because);
        }
    }

    /// Nobody changes without a reason that somebody has written down.
    pub(crate) fn everyone_is_accounted_for(&mut self) {
        for unit in 0..self.units.len() {
            self.company_fares(unit, &[]);
        }
        self.groups_fare(&[]);
    }

    /// Why a company can only be reached by a runner.
    fn links(&self, unit: usize) -> Vec<EventId> {
        let wire = self.units[unit].telephone().map(Thing::Wire);
        let radio = Thing::RadioLost(Who::Company(unit));
        self.trace.why_all(wire.into_iter().chain([radio]))
    }

    /// Whether anything reaches this company in this step, and how it was before.
    pub(crate) fn before_it_reaches(&self, unit: usize) -> Option<Before> {
        let company = &self.units[unit];
        let dispatches = company.dispatches();
        let engineers = dispatches.engineers();
        let any = dispatches.orders_move(self.steps)
            || company.in_charge.replacement_at == Some(self.steps)
            || engineers.is_some_and(|sent| sent.arrives_at == self.steps)
            || dispatches.radio_arriving(self.steps).is_some();
        any.then(|| Before {
            reports: dispatches.reports().len(),
            patrols: company.patrols.len(),
            regard: company.regard,
        })
    }

    /// This has reached a company, and it has done what it has done about it.
    pub(crate) fn has_reached(&mut self, unit: usize, before: &Before) {
        let now = self.steps;
        let company = Who::Company(unit);
        if self.units[unit].in_charge.since == now && now > 0 {
            let why = self.trace.why(Thing::Replacement(company));
            let id = self.happens(company, What::ReplacementArrives, why);
            // Nobody answers for what the one before them did.
            self.trace.is_over(Thing::Deeds(company));
            self.trace.is_because(Thing::Standing(company), [id]);
            let now = self.units[unit].regard;
            self.regard_changes(company, before.regard, now, &[id]);
        }
        let engineers = self.units[unit].dispatches().engineers();
        if engineers.is_some_and(|sent| sent.arrives_at == now) {
            let why = self.trace.why(Thing::Engineers(company));
            let id = self.happens(company, What::EngineersArrive, why);
            self.trace.is_because(Thing::Engineers(company), [id]);
        }
        if self.units[unit].dispatches().radio_arriving(now).is_some() {
            let why = self.trace.why(Thing::Radio(company));
            self.happens(company, What::RadioWorks, why);
            self.trace.is_over(Thing::RadioLost(company));
        }
        let arrived = self.orders_have_moved(unit, before);
        for report in before.reports..self.units[unit].dispatches().reports().len() {
            self.has_written(unit, report, &arrived);
        }
        self.company_fares(unit, &arrived);
    }

    fn orders_have_moved(&mut self, unit: usize, before: &Before) -> Vec<EventId> {
        let now = self.steps;
        let company = Who::Company(unit);
        let mut arrived = Vec::new();
        for number in 0..self.units[unit].dispatches().orders().len() {
            let mut order = self.units[unit].dispatches().orders()[number];
            let links = if order.leaves_at == now && order.carrier == Some(Carrier::Runner) {
                self.links(unit)
            } else {
                Vec::new()
            };
            if !links.is_empty() {
                let because = links.into_iter().chain(order.event);
                let id = self.happens(company, What::OrderGoesByRunner(order.task), because);
                order.event = Some(id);
                self.units[unit].dispatches_mut().order_is(number, id);
            }
            if order.leaves_at == now && order.arrives_at.is_none() {
                self.happens(company, What::OrderIsLost(order.task), order.event);
            } else if order.arrives_at == Some(now) {
                let id = self.happens(company, What::OrderArrives(order.task), order.event);
                self.units[unit].dispatches_mut().order_is(number, id);
                arrived.push(id);
                self.company_hears(unit, order.task, id, before);
            }
        }
        arrived
    }

    fn company_hears(&mut self, unit: usize, task: Task, id: EventId, before: &Before) {
        let company = Who::Company(unit);
        let its = &self.units[unit];
        let mut news = its.dispatches().reports()[before.reports..].iter();
        let refuses = if task.is_on_the_side() {
            news.any(|it| {
                matches!(
                    it.written.claim,
                    Claim::Received(Answer::Refuse) | Claim::RefusesAPatrol
                )
            })
        } else {
            let counts = its.dispatches().order(self.steps).event == Some(id);
            if !counts {
                return;
            }
            its.in_charge.refuses
        };
        if !task.is_on_the_side() {
            self.trace.is_because(Thing::Order(company), [id]);
        }
        if refuses {
            let because = self.trace.why(Thing::Regard(company)).into_iter();
            let id = self.happens(company, What::Refuses(task), because.chain([id]));
            self.trace.is_also_because(Thing::Order(company), id);
            self.trace.is_also_because(Thing::Deeds(company), id);
            return;
        }
        match task {
            Task::SendReport => {}
            Task::Patrol(to) => {
                if self.units[unit].patrols.len() > before.patrols {
                    let id = self.happens(company, What::SendsAPatrol(to), [id]);
                    self.trace.is_because(Thing::Patrol(unit), [id]);
                    self.company_fares(unit, &[id]);
                }
            }
            Task::SendPlatoon { platoon, .. } => {
                let post = Thing::Post(Who::Platoon(unit, platoon));
                self.trace.is_because(post, [id]);
            }
            // It goes once its commander is ready.
            Task::WithdrawTo(_) if self.units[unit].stance != Stance::Withdrawing => {}
            _ => self.company_moves(unit, id),
        }
    }

    /// Everyone in a company is where they are because of this.
    pub(crate) fn company_moves(&mut self, unit: usize, id: EventId) {
        self.trace.is_because(Thing::Post(Who::Company(unit)), [id]);
        for index in 0..PLATOONS {
            let platoon = Who::Platoon(unit, index);
            self.trace.is_because(Thing::Post(platoon), [id]);
        }
        self.trace.is_over(Thing::Losses(unit));
    }

    /// A company doesn't get to where it was sent, because of what has thrown its platoons back.
    pub(crate) fn stops_on_the_way(&mut self, unit: usize, mut because: Vec<EventId>) {
        for index in 0..PLATOONS {
            let platoon = Who::Platoon(unit, index);
            because.extend(self.trace.why(Thing::Post(platoon)));
        }
        self.happens(Who::Company(unit), What::StopsOnTheWay, because);
    }

    /// A company has written this Report.
    pub(crate) fn has_written(&mut self, unit: usize, number: usize, because: &[EventId]) {
        let company = Who::Company(unit);
        let report = self.units[unit].dispatches().reports()[number];
        let mut causes = because.to_vec();
        if report.is_lie {
            causes.extend(self.trace.why(Thing::Regard(company)));
        }
        if report.carrier == Carrier::Runner {
            causes.extend(self.links(unit));
        }
        let what = What::Writes {
            claim: report.written.claim,
            losses: report.written.losses,
            is_lie: report.is_lie,
            is_mistaken: report.mistake.is_some(),
        };
        let id = self.happens(company, what, causes);
        self.units[unit].dispatches_mut().report_is(number, id);
        self.trace.is_because(Thing::Wrote(company), [id]);
        if report.is_lie {
            self.trace.is_also_because(Thing::Deeds(company), id);
        }
        if report.is_lost() {
            self.happens(company, What::ReportIsLost(report.written.claim), [id]);
        }
    }

    /// The Reports that Headquarters reads in this step.
    pub(crate) fn reports_have_arrived(&mut self) {
        let now = self.steps;
        for unit in 0..self.units.len() {
            for number in 0..self.units[unit].dispatches().reports().len() {
                let report = self.units[unit].dispatches().reports()[number];
                if report.arrives_at != now || report.is_lost() {
                    continue;
                }
                let company = Who::Company(unit);
                let what = What::ReportArrives(company, report.read.claim);
                let id = self.happens(Who::General, what, report.event);
                self.units[unit].dispatches_mut().report_is(number, id);
                self.trace.is_because(Thing::Told(company), [id]);
                if let Some(seen) = report.read.claim.sighting() {
                    self.trace.is_because(at(seen.at), [id]);
                    self.trace.is_also_because(Thing::Sightings, id);
                }
            }
        }
    }

    /// What the general thinks of this officer after this day.
    pub(crate) fn standing_changes(&mut self, who: Who, before: i32, now: i32, day: &[EventId]) {
        let deeds = self.trace.is_over(Thing::Deeds(who));
        if before != now {
            let because = day.iter().copied().chain(deeds);
            let id = self.happens(who, What::Stands(before, now), because);
            self.trace.is_because(Thing::Standing(who), [id]);
        }
    }

    /// What this officer thinks has changed because of this.
    pub(crate) fn regard_changes(
        &mut self,
        who: Who,
        before: Regard,
        now: Regard,
        because: &[EventId],
    ) {
        let changes = [
            (before.trust != now.trust).then_some(What::Trusts(before.trust, now.trust)),
            (before.fear != now.fear).then_some(What::Fears(before.fear, now.fear)),
        ];
        for what in changes.into_iter().flatten() {
            let id = self.happens(who, what, because.iter().copied());
            self.trace.is_also_because(Thing::Regard(who), id);
        }
    }

    /// What every officer under the general thinks.
    pub(crate) fn regards(&self) -> Vec<(Who, Regard)> {
        let units = self.units.iter().enumerate();
        let companies = units.map(|(number, it)| (Who::Company(number), it.regard));
        let superiors = self.superiors.iter().enumerate();
        let superiors = superiors.map(|(number, it)| (Who::Superior(number), it.regard));
        companies.chain(superiors).collect()
    }

    pub(crate) fn regards_change(&mut self, before: &[(Who, Regard)], because: &[EventId]) {
        let now = self.regards();
        for ((who, before), (_, now)) in before.iter().zip(now) {
            self.regard_changes(*who, *before, now, because);
        }
    }

    /// What Fear has to do with it if someone stays or runs.
    pub(crate) fn fear_of(&self, unit: usize) -> Vec<EventId> {
        if self.units[unit].regard.fear > 0 {
            self.trace.why(Thing::Regard(Who::Company(unit)))
        } else {
            Vec::new()
        }
    }

    /// Why a fight goes the way it does for this platoon and the group it fights.
    pub(crate) fn fight_of(&self, which: Which, group: usize) -> Vec<EventId> {
        let mut why = self.trace.why(Thing::Fight(who(which)));
        let ammunition = Good::Ammunition as usize;
        for side in [Who::Company(which.0), Who::Soviets(group)] {
            why.extend(self.trace.why(Thing::Lacks(side, ammunition)));
        }
        why
    }

    /// This fight uses the rounds of both sides.
    pub(crate) fn rounds_are_fired(&mut self, which: Which, group: usize, ours: f32, theirs: f32) {
        self.units[which.0].stores.fires(ours);
        self.army.groups[group].stores.fires(theirs);
        let why = self.trace.why(Thing::Fight(who(which)));
        let sides = [(Who::Company(which.0), ours), (Who::Soviets(group), theirs)];
        for (side, rounds) in sides {
            if rounds > 0.0
                && let Some(began) = why.first()
            {
                self.trace.is_also_because(Thing::Rounds(side), *began);
            }
        }
    }

    /// A fight between these two begins because of where both are.
    pub(crate) fn fight_begins(&mut self, which: Which, group: usize, what: What) -> EventId {
        let posts = [Thing::Post(who(which)), Thing::Post(Who::Soviets(group))];
        let because = self.trace.why_all(posts);
        let id = self.happens(who(which), what, because);
        self.trace.is_because(Thing::Fight(who(which)), [id]);
        id
    }

    pub(crate) fn soviets_do(&self) -> Moves {
        self.army.groups.iter().map(Group::moves).collect()
    }

    pub(crate) fn soviets_change(&mut self, before: &[(Move, Place)], because: &[EventId]) {
        for (group, before) in before.iter().enumerate() {
            self.group_changes(group, *before, because);
        }
    }

    /// Whoever attacks as part of this group from now on.
    pub(crate) fn soviets_join(&mut self, group: usize, before: &[usize]) {
        for (other, men) in before.iter().enumerate() {
            if other != group && self.army.groups[other].men < *men {
                self.joins(other, group);
            }
        }
    }

    /// The tanks of this group go on alone, as the newest one.
    pub(crate) fn tanks_go_on(&mut self, from: usize, because: &[EventId]) {
        let new = self.army.groups.len() - 1;
        let why = self.trace.why(Thing::Post(Who::Soviets(from))).into_iter();
        let why = why.chain(because.iter().copied());
        let what = What::TanksGoOnFrom(from);
        let id = self.happens(Who::Soviets(new), what, why);
        self.group_is_there_because(new, id);
        self.group_fares(new, &[id]);
        self.group_fares(from, &[id]);
    }

    /// Their commander has a plan for the day. Some go home, others come, and everyone else goes on.
    pub(crate) fn soviets_have_a_plan(&mut self, before: &[(Move, Place, Option<usize>)]) {
        let mut because = self.trace.why_all([Thing::Day, Thing::Plan]);
        because.extend(self.trace.is_over(Thing::SovietDirective));
        let plan = self.happens(Who::SovietCommander, What::Plans, because);
        self.trace.is_because(Thing::Plan, [plan]);
        for group in 0..self.army.groups.len() {
            let was = before.get(group);
            let went_back = was.map(|(.., went_back)| *went_back);
            if went_back == Some(None) {
                self.group_fares(group, &[plan]);
                continue;
            }
            // Whoever had this number before has gone home.
            let soviets = Who::Soviets(group);
            if went_back.flatten().is_some_and(|left| left > 0) {
                let mut because = self.trace.why(Thing::Post(soviets));
                because.push(plan);
                self.happens(soviets, What::WaitsBehind, because);
            }
            self.trace.forgets(soviets);
            if self.army.groups[group].is_there() {
                let id = self.happens(soviets, What::Arrives, [plan]);
                self.group_is_there_because(group, id);
                self.group_fares(group, &[id]);
            } else {
                let its = of_group(&self.army.groups[group]);
                self.trace.knows(soviets, its);
            }
        }
        let old: Moves = before.iter().map(|(moves, to, _)| (*moves, *to)).collect();
        self.soviets_change(&old, &[plan]);
        for (group, (was, _)) in old.into_iter().enumerate() {
            // Those who go on waiting set out by the new plan.
            let its = &self.army.groups[group];
            if its.is_there() && was == Move::Waits && its.moves().0 == was {
                self.trace
                    .is_also_because(Thing::Post(Who::Soviets(group)), plan);
            }
        }
    }

    /// The newest group has come from somewhere else.
    pub(crate) fn someone_new_is_there(&mut self, what: What) {
        let new = self.army.groups.len() - 1;
        let because = self.trace.why(Thing::Plan);
        let id = self.happens(Who::Soviets(new), what, because);
        self.group_is_there_because(new, id);
        self.group_fares(new, &[id]);
        let soviets = Who::Soviets(new);
        let (moves, to) = self.army.groups[new].moves();
        let id = self.happens(soviets, What::Moves(moves, to), [id]);
        self.trace.is_because(Thing::Post(soviets), [id]);
    }

    fn group_is_there_because(&mut self, group: usize, id: EventId) {
        for thing in [Thing::Post, Thing::Goods, Thing::Comfort] {
            self.trace.is_because(thing(Who::Soviets(group)), [id]);
        }
    }

    pub(crate) fn soviets_told(&self) -> Vec<Option<(u64, Place)>> {
        self.army.groups.iter().map(|group| group.told).collect()
    }

    pub(crate) fn soviets_count(&self) -> Vec<usize> {
        self.army.groups.iter().map(|group| group.men).collect()
    }

    /// Weak groups have filled up others before they set out, or have left their tanks behind.
    pub(crate) fn soviets_make_up(&mut self, before: &[usize]) {
        for group in 0..before.len() {
            if self.army.groups[group].men <= before[group] {
                continue;
            }
            let at = self.army.groups[group].at;
            for (other, men) in before.iter().enumerate() {
                let its = &self.army.groups[other];
                if its.men < *men && its.at.distance(at) <= NEAR {
                    self.joins(other, group);
                }
            }
        }
        for group in 0..before.len() {
            let because = self.trace.why(Thing::Post(Who::Soviets(group)));
            self.group_fares(group, &because);
        }
    }

    fn joins(&mut self, other: usize, group: usize) {
        let posts = [group, other].map(|it| Thing::Post(Who::Soviets(it)));
        let because = self.trace.why_all(posts);
        let id = self.happens(Who::Soviets(other), What::Joins(group), because);
        if !self.army.groups[other].is_there() {
            self.trace
                .is_because(Thing::Post(Who::Soviets(other)), [id]);
        }
        self.group_fares(other, &[id]);
        self.group_fares(group, &[id]);
    }

    /// A group does something else now, because of this and of what it was told before.
    pub(crate) fn group_changes(
        &mut self,
        group: usize,
        before: (Move, Place),
        because: &[EventId],
    ) {
        let (moves, to) = self.army.groups[group].moves();
        let order = Thing::Order(Who::Soviets(group));
        let has_heard = self.army.groups[group].told.is_none() && self.trace.has(order);
        if moves == before.0 && !has_heard {
            return;
        }
        let post = Thing::Post(Who::Soviets(group));
        let mut why = self.trace.why(post);
        if has_heard {
            why.extend(self.trace.is_over(order));
        }
        let why = why.into_iter();
        let why = why.chain(because.iter().copied());
        let id = self.happens(Who::Soviets(group), What::Moves(moves, to), why);
        self.trace.is_because(post, [id]);
    }

    pub(crate) fn soviets_give_up(&mut self, group: usize, men: usize, because: &[EventId]) {
        if men == 0 {
            // Its tanks were all that was left of it.
            self.group_fares(group, because);
            return;
        }
        let because = because.iter().copied();
        let id = self.happens(Who::Soviets(group), What::Surrenders(men), because);
        self.group_fares(group, &[id]);
    }

    /// Some of a platoon run by themselves.
    pub(crate) fn men_run(&mut self, which: Which, men: usize) {
        let platoon = who(which);
        let mut because = self.fear_of(which.0);
        let shaken = [Thing::Nerves(platoon), Thing::Fight(platoon)];
        because.extend(self.trace.why_all(shaken));
        let id = self.happens(platoon, What::MenRun(men), because);
        self.platoon_fares(which, &[id]);
    }

    /// What this fight came to, for both sides.
    pub(crate) fn fight_ends(
        &mut self,
        which: Which,
        group: usize,
        result: FightResult,
    ) -> EventId {
        let platoon = who(which);
        let mut because = self.fight_of(which, group);
        let nerves = [platoon, Who::Soviets(group)].map(Thing::Nerves);
        because.extend(self.trace.why_all(nerves));
        let id = self.happens(platoon, What::FightEnds(result), because);
        if result == FightResult::StrikesBack {
            self.trace.is_because(Thing::Fight(platoon), [id]);
        } else {
            self.trace.is_over(Thing::Fight(platoon));
        }
        if result == FightResult::Won {
            // It is why their commander tries somewhere else.
            self.trace.is_also_because(Thing::Plan, id);
        }
        id
    }

    /// The fight goes no further here, without an end to it.
    pub(crate) fn fight_is_over(&mut self, which: Which, group: usize) {
        let because = self.fight_of(which, group);
        self.group_fares(group, &because);
        self.trace.is_over(Thing::Fight(who(which)));
    }

    /// Everything that has changed the platoon that is fought man by man since this was last asked.
    pub(crate) fn what_happened_to(&mut self, which: Which) -> Vec<EventId> {
        let blows = self.trace.is_over(Thing::Blows);
        if !blows.is_empty() {
            return blows;
        }
        let platoon = who(which);
        self.trace.why_all([
            Thing::Fight(platoon),
            Thing::Regard(platoon),
            Thing::Comfort(Who::Company(which.0)),
        ])
    }

    /// The guns fire because someone has called for it, for as long as they do.
    pub(crate) fn guns_fire(&mut self, mission: Mission) -> EventId {
        let shells = Thing::Shells(mission.begins_at);
        let why = self.trace.why(shells);
        let is_firing = |id: &EventId| {
            let event = self.trace.known(*id);
            event.is_some_and(|event| matches!(event.what, What::GunsFire(_)))
        };
        let called: Vec<EventId> = why.into_iter().filter(|id| !is_firing(id)).collect();
        let what = What::GunsFire(mission.at);
        let mut because = self.trace.why(Thing::GunsSupplied(Who::General));
        because.extend(called.iter().copied());
        let id = self.happens(Who::General, what, because);
        self.trace
            .is_because(shells, called.into_iter().chain([id]));
        self.trace.is_because(Thing::GunsFired, [id]);
        id
    }

    /// A Patrol has surprised this camp, or was caught there itself.
    pub(crate) fn patrol_meets_them(
        &mut self,
        unit: usize,
        from: Point,
        raided: Option<usize>,
        lost: usize,
    ) {
        let company = Who::Company(unit);
        let mut because = self.trace.why(Thing::Patrol(unit));
        because.extend(self.soviets_there(from));
        if let Some(group) = raided {
            let id = self.happens(company, What::PatrolRaids(group), because.clone());
            self.trace.is_also_because(Thing::Patrol(unit), id);
            self.group_fares(group, &[id]);
            because.push(id);
        }
        if lost > 0 {
            let id = self.happens(company, What::PatrolIsCaught(lost), because);
            self.trace.is_also_because(Thing::Patrol(unit), id);
            self.trace.is_also_because(Thing::Losses(unit), id);
        }
    }

    /// The nearest men of this side have taken a point, or those of the division next door.
    pub(crate) fn point_is_taken(&mut self, point: &StrategicPoint, holder: Side) -> EventId {
        let place = point.place.into();
        let is_near = |at: Point| at.distance(place) <= TAKEN_WITHIN;
        let taker = match holder {
            Side::Finns => self
                .nearest_platoon(place)
                .filter(|it| is_near(self.platoon(*it).at))
                .map(who),
            Side::Soviets => self
                .nearest_group(place)
                .filter(|it| is_near(self.army.groups[*it].at))
                .map(Who::Soviets),
        };
        // Whoever takes it back does so because the others had taken it.
        let number = Thing::Point(self.land.number_of(point));
        let id = if let Some(taker) = taker {
            let because = self.trace.why_all([Thing::Post(taker), number]);
            self.happens(taker, What::TakesPoint(holder, point.place), because)
        } else {
            let because = self.trace.why_all([Thing::Day, number]);
            let whose = match holder {
                Side::Finns => Who::General,
                Side::Soviets => Who::SovietCommander,
            };
            let what = What::NeighboursTakePoint(holder, point.place);
            self.happens(whose, what, because)
        };
        self.trace.is_because(number, [id]);
        id
    }

    /// Why a company writes that it runs short. One that trusts nobody writes so too early.
    pub(crate) fn what_is_lacking(&self, unit: usize) -> Vec<EventId> {
        let company = Who::Company(unit);
        let lacks = (0..Good::ALL.len()).map(|good| Thing::Lacks(company, good));
        let because = self.trace.why_all(lacks);
        if !because.is_empty() {
            return because;
        }
        self.trace
            .why_all([Thing::Regard(company), Thing::Goods(company)])
    }

    /// Hunger and cold have made men sick.
    pub(crate) fn everyone_suffers(&mut self) {
        for unit in 0..self.units.len() {
            let because = self.trace.why(Thing::Comfort(Who::Company(unit)));
            self.company_fares(unit, &because);
        }
        for group in 0..self.army.groups.len() {
            let because = self.trace.why(Thing::Comfort(Who::Soviets(group)));
            self.group_fares(group, &because);
        }
    }

    /// What every group did, and how many of it have gone back, if it has.
    pub(crate) fn soviets_before_a_plan(&self) -> Vec<(Move, Place, Option<usize>)> {
        let groups = self.army.groups.iter();
        groups
            .map(|group| {
                let (moves, to) = group.moves();
                (
                    moves,
                    to,
                    group.is_gone().then_some(group.men + group.tanks),
                )
            })
            .collect()
    }

    /// Where the commander of the Soviets has sent someone to defend a place.
    pub(crate) fn soviets_are_told(&mut self, before: &[Option<(u64, Place)>]) {
        for (group, before) in before.iter().enumerate() {
            let told = self.army.groups[group].told;
            let Some((_, place)) = told.filter(|told| Some(*told) != *before) else {
                continue;
            };
            let near = self.finns_near(place.into(), NEAR);
            let near = near.into_iter().map(|which| Thing::Post(who(which)));
            let because = self.trace.why_all(near.chain([Thing::Plan]));
            let id = self.happens(Who::SovietCommander, What::Sends(group, place), because);
            self.trace
                .is_because(Thing::Order(Who::Soviets(group)), [id]);
        }
    }

    pub(crate) fn finns_near(&self, place: Point, metres: f32) -> Vec<Which> {
        let near = self.every_platoon().filter(|which| {
            let platoon = self.platoon(*which);
            platoon.men > 0 && platoon.at.distance(place) <= metres
        });
        near.collect()
    }

    pub(crate) fn nearest_platoon(&self, place: Point) -> Option<Which> {
        let away = |which: &Which| self.platoon(*which).at.distance(place);
        let standing = self
            .every_platoon()
            .filter(|which| self.platoon(*which).men > 0);
        standing.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    pub(crate) fn nearest_group(&self, place: Point) -> Option<usize> {
        let away = |group: &usize| self.army.groups[*group].at.distance(place);
        let there = (0..self.army.groups.len()).filter(|it| self.army.groups[*it].is_there());
        there.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Why the nearest Soviets are where they are. Nobody here knows why those before another division are.
    pub(crate) fn soviets_there(&self, place: Point) -> Vec<EventId> {
        let nearest = self.nearest_group(place);
        let post = nearest.map_or(Thing::Day, |group| Thing::Post(Who::Soviets(group)));
        self.trace.why(post)
    }

    pub(crate) fn finns_there(&self, place: Point) -> Vec<EventId> {
        let nearest = self.nearest_platoon(place);
        self.trace
            .why_all(nearest.map(|which| Thing::Post(who(which))))
    }

    /// Why this group and the Finns nearest to this place have met.
    pub(crate) fn finns_who_meet(&self, group: usize, place: Point) -> Vec<EventId> {
        let mut because = self.finns_there(place);
        because.extend(self.trace.why(Thing::Post(Who::Soviets(group))));
        because
    }

    /// Every minute: who has begun to lack something or to suffer from it, or doesn't any more.
    pub(crate) fn everyone_counts_their_goods(&mut self) {
        for unit in 0..self.units.len() {
            let company = &self.units[unit];
            let men = company.standing();
            let short: Vec<Good> = company.stores.goods.runs_short(men).collect();
            let comfort = percent(company.stores.comfort());
            if men > 0 {
                self.counts_goods(Who::Company(unit), &short, comfort);
                self.radio_is_looked_after(unit);
            }
        }
        for group in 0..self.army.groups.len() {
            let its = &self.army.groups[group];
            let short: Vec<Good> = its.stores.goods.runs_short(its.men).collect();
            let comfort = percent(its.stores.comfort());
            if its.is_there() {
                self.counts_goods(Who::Soviets(group), &short, comfort);
            }
        }
    }

    fn counts_goods(&mut self, who: Who, short: &[Good], comfort: u32) {
        for (number, good) in Good::ALL.into_iter().enumerate() {
            let lacks = Thing::Lacks(who, number);
            if short.contains(&good) == self.trace.has(lacks) {
                continue;
            }
            let mut because = self.trace.why(Thing::Goods(who));
            if self.trace.has(lacks) {
                because.extend(self.trace.is_over(lacks));
                self.happens(who, What::HasEnough(good), because);
            } else {
                if good == Good::Ammunition {
                    because.extend(self.trace.why(Thing::Rounds(who)));
                }
                if let Who::Company(unit) = who {
                    because.extend(self.trace.why(Thing::CutOff(unit)));
                }
                if let Some(staff) = Self::staff_above(who) {
                    because.extend(self.trace.why(Thing::Railway(staff)));
                }
                let id = self.happens(who, What::RunsShort(good), because);
                self.trace.is_because(lacks, [id]);
            }
        }
        let before = self.trace.comfort(who);
        let is_back = comfort == 100 && before != 100;
        if before.abs_diff(comfort) >= A_CHANGE_OF_COMFORT || is_back {
            let lacks = [Good::Food, Good::Winter].map(|it| Thing::Lacks(who, it as usize));
            let because = lacks.into_iter().chain([Thing::Goods(who)]);
            let because = self.trace.why_all(because);
            let id = self.happens(who, What::Comfort(before, comfort), because);
            self.trace.is_because(Thing::Comfort(who), [id]);
            self.trace.is_comfortable(who, comfort);
        }
    }

    /// A platoon of this company has lost its radio man among those who fell last. Its radio may only be
    /// missed later, once that platoon leads the company.
    pub(crate) fn a_radio_man_falls(&mut self, unit: usize) {
        for id in self.trace.why(Thing::Losses(unit)) {
            self.trace.is_also_because(Thing::RadioMen(unit), id);
        }
        self.radio_is_looked_after(unit);
    }

    /// A radio or its man is lost with the men of a platoon, or works again without any help.
    pub(crate) fn radio_is_looked_after(&mut self, unit: usize) {
        let company = Who::Company(unit);
        let lost = Thing::RadioLost(company);
        let works = self.units[unit].radio_works(self.steps);
        if works != self.trace.has(lost) {
            return;
        }
        if works {
            let why = self.trace.is_over(lost);
            self.happens(company, What::RadioWorks, why);
        } else {
            let because = self.trace.why(Thing::RadioMen(unit));
            let id = self.happens(company, What::RadioIsLost, because);
            self.trace.is_because(lost, [id]);
        }
    }

    /// The staff knows of no way for a truck to this company, or knows one again.
    pub(crate) fn is_cut_off_from_supply(&mut self, unit: usize, is_cut_off: bool) {
        let cut_off = Thing::CutOff(unit);
        if is_cut_off == self.trace.has(cut_off) {
            return;
        }
        if is_cut_off {
            let points = (0..self.land.points.len()).map(Thing::Point);
            let told = [Thing::Sightings, Thing::Told(Who::Company(unit))];
            let because = self.trace.why_all(points.chain(told));
            let id = self.happens(Who::Company(unit), What::NoWayThrough, because);
            self.trace.is_because(cut_off, [id]);
        } else {
            self.trace.is_over(cut_off);
        }
    }

    /// What can have decided the battle or the day.
    pub(crate) fn what_counts(&self) -> Vec<EventId> {
        let points = (0..self.land.points.len()).map(Thing::Point);
        let losses = (0..self.units.len()).map(Thing::Losses);
        self.trace.why_all(points.chain(losses).chain([Thing::Day]))
    }

    /// What this command does, unless it can't do anything now.
    pub(crate) fn has_an_effect(&self, command: SectorCommand) -> bool {
        match command {
            SectorCommand::SendEngineers(unit) => {
                self.units[unit].dispatches().engineers().is_none() && self.engineers().0 > 0
            }
            SectorCommand::SendRadio(unit, _) => {
                let radio = self.units[unit].dispatches().radio();
                radio.is_none_or(|(sent, _)| sent.arrives_at <= self.steps)
            }
            SectorCommand::Prioritise(unit, priority) => self.priority(unit) != priority,
            SectorCommand::AskForAircraft(plan) => {
                self.has_generals_above()
                    && crate::AirMission::FOR_DIVISIONS.contains(&plan.mission)
                    && !self.has_asked_for_aircraft(plan.mission)
            }
            SectorCommand::OrderTanks { company, task } => self.tanks_can(company, task),
            _ => true,
        }
    }
}

/// What happens around supplies and heavy weapons.
impl Sector {
    /// These trucks and sleds are lost, and whoever they were for goes without.
    pub(crate) fn trucks_are_lost(&mut self, lost: Vec<LostTruck>, because: &[EventId]) {
        for ((side, by), to, event) in lost {
            let staff = Self::staff_of(side);
            let because = because.iter().copied().chain(event);
            let id = self.happens(staff, What::TruckIsLost(side, by), because);
            if let Some(to) = to {
                self.trace.is_also_because(Thing::Goods(to), id);
            }
        }
    }

    pub(crate) fn staff_of(side: Side) -> Who {
        match side {
            Side::Finns => Who::General,
            Side::Soviets => Who::SovietCommander,
        }
    }

    /// Whose Staff sends them what they need.
    fn staff_above(who: Who) -> Option<Who> {
        match who {
            Who::Company(_) => Some(Who::General),
            Who::Soviets(_) => Some(Who::SovietCommander),
            _ => None,
        }
    }

    /// Nothing gets through to them any more.
    pub(crate) fn line_is_cut(&mut self, side: Side, cut: LineCut) {
        let at = Point::from(cut.at);
        let because = match (cut.by, side) {
            (Cut::Shells, _) => self.trace.why(Thing::Plan),
            // Nobody here knows of bombs that fell where another division is.
            (Cut::Bombs, _) => match self.trace.why(Thing::Bombed(side)) {
                bombs if bombs.is_empty() => self.trace.why(Thing::Day),
                bombs => bombs,
            },
            (_, Side::Finns) => self.soviets_there(at),
            (_, Side::Soviets) => self.finns_there(at),
        };
        let staff = Self::staff_of(side);
        let id = self.happens(staff, What::LineIsCut(side, cut.at, cut.by), because);
        self.trace.is_because(Thing::Railway(staff), [id]);
    }

    pub(crate) fn line_is_open(&mut self, side: Side) {
        let staff = Self::staff_of(side);
        let because = self.trace.is_over(Thing::Railway(staff));
        self.happens(staff, What::LineIsOpen(side), because);
    }

    /// A train has come, and nothing keeps the next one.
    pub(crate) fn railway_works(&mut self) {
        self.trace.is_over(Thing::Railway(Who::General));
    }

    pub(crate) fn a_train_is_missed(&mut self, side: Side, at: Point) {
        let staff = Self::staff_of(side);
        let railway = Thing::Railway(staff);
        // While the railway works here, it was lost far away, on a day like this one.
        let thing = if self.trace.has(railway) {
            railway
        } else {
            Thing::Day
        };
        let because = self.trace.why(thing);
        let id = self.happens(staff, What::TrainIsLost(side, at.into()), because);
        self.trace.is_also_because(Thing::Railway(staff), id);
    }

    pub(crate) fn supplies_come_elsewhere_now(&mut self, side: Side, station: Point) {
        let staff = Self::staff_of(side);
        let mut because = self.trace.why(Thing::Railway(staff));
        if because.is_empty() {
            // Someone holds other places now, or is further from the old station.
            let points = (0..self.land.points.len()).map(Thing::Point);
            because = self.trace.why_all(points.chain([Thing::Day]));
        }
        self.happens(staff, What::SuppliesComeTo(side, station.into()), because);
    }

    pub(crate) fn depot_is_lost(&mut self, side: Side, place: Point, trucks: Vec<LostTruck>) {
        let points = self.land.setting().points.iter();
        let mut points = points.filter(|point| Point::from(point.place) == place);
        // The station of another division was lost on a day like this one, and nobody here knows more.
        let thing = points
            .next()
            .map_or(Thing::Day, |point| Thing::Point(self.land.number_of(point)));
        let because = self.trace.why(thing);
        let what = What::DepotIsLost(side, place.into());
        let id = self.happens(Self::staff_of(side), what, because);
        self.trucks_are_lost(trucks, &[id]);
        if side == Side::Finns {
            self.trace.is_also_because(Thing::Depots, id);
        }
    }

    /// The Staff sends a truck or sleds, because of what it knows and what it has.
    pub(crate) fn truck_is_loaded(
        &mut self,
        (side, by): (Side, Transport),
        to: Option<Who>,
        men: usize,
    ) -> EventId {
        let mut why = match to {
            Some(Who::Company(unit)) => vec![
                Thing::Told(Who::Company(unit)),
                Thing::Priority(unit),
                Thing::Depots,
            ],
            Some(soviets) => vec![Thing::Post(soviets)],
            None if side == Side::Finns => vec![Thing::GunsFired, Thing::Depots],
            None => vec![Thing::Plan],
        };
        if let Some(to) = to.filter(|_| side == Side::Soviets) {
            why.extend((0..Good::ALL.len()).map(|good| Thing::Lacks(to, good)));
        }
        let because = self.trace.why_all(why);
        let what = What::TruckIsLoaded { side, by, to, men };
        self.happens(Self::staff_of(side), what, because)
    }

    pub(crate) fn truck_is_unloaded(
        &mut self,
        side: Side,
        to: Option<Who>,
        men: usize,
        because: Option<EventId>,
    ) {
        let Some(to) = to else {
            let staff = Self::staff_of(side);
            let id = self.happens(staff, What::GunsAreSupplied(side), because);
            self.trace.is_because(Thing::GunsSupplied(staff), [id]);
            return;
        };
        let id = self.happens(to, What::IsSupplied { men }, because);
        self.trace.is_because(Thing::Goods(to), [id]);
        self.trace.is_over(Thing::Rounds(to));
        if let Who::Company(unit) = to {
            for index in 0..PLATOONS {
                if self.platoon((unit, index)).by_hand {
                    let joins = Thing::NewMen(Who::Platoon(unit, index));
                    self.trace.is_also_because(joins, id);
                } else {
                    self.platoon_fares((unit, index), &[id]);
                }
            }
        }
    }

    /// Tanks shell a platoon that gives itself away by its fire.
    pub(crate) fn tanks_shell(&mut self, group: usize, target: Which) -> EventId {
        let because = self.shells_from(group, target);
        let what = What::TanksShell(who(target));
        let id = self.happens(Who::Soviets(group), what, because);
        self.trace.is_because(Thing::TanksShell(group), [id]);
        id
    }

    fn shells_from(&self, group: usize, target: Which) -> Vec<EventId> {
        let post = Thing::Post(Who::Soviets(group));
        self.trace.why_all([post, Thing::Fight(who(target))])
    }

    pub(crate) fn shells_of_tanks(&self, target: Which, group: usize) -> Vec<EventId> {
        let shells = self.trace.why(Thing::TanksShell(group));
        if shells.is_empty() {
            self.shells_from(group, target)
        } else {
            shells
        }
    }

    pub(crate) fn tank_gun_shoots(&mut self, crew: Which, group: usize) -> EventId {
        let posts = [Thing::Post(who(crew)), Thing::Post(Who::Soviets(group))];
        let because = self.trace.why_all(posts);
        self.happens(who(crew), What::TankGunFires, because)
    }

    /// Finnish tanks shell Soviets on foot.
    pub(crate) fn shells_soviets(&mut self, by: Who, group: usize) -> EventId {
        let soviets = Who::Soviets(group);
        let because = self.trace.why_all([by, soviets].map(Thing::Post));
        self.happens(by, What::TanksShell(soviets), because)
    }

    /// Shells of others land on a group that fights a platoon.
    pub(crate) fn is_shelled_in_its_fight(&mut self, group: usize, shells: EventId) {
        let platoons = self.every_platoon().filter(|which| {
            let fight = self.platoon(*which).fight.as_ref();
            fight.is_some_and(|fight| fight.group == group)
        });
        for which in platoons.collect::<Vec<_>>() {
            self.trace.is_also_because(Thing::Fight(who(which)), shells);
        }
    }

    /// Which Soviets are close enough to the platoon that is fought man by man to shoot at it.
    pub(crate) fn soviets_are_close_to(&mut self, which: Which) {
        if !self.steps.is_multiple_of(UnitBattle::PIECE) {
            return;
        }
        let here = self.platoon(which).at;
        let within = |metres: f32| {
            let near = (0..self.army.groups.len()).filter(|group| {
                let group = &self.army.groups[*group];
                group.is_there() && group.at.distance(here) <= metres
            });
            self.trace
                .why_all(near.map(|group| Thing::Post(Who::Soviets(group))))
        };
        let (close, in_reach) = (within(NEAR), within(IN_REACH));
        self.trace.is_because(Thing::Close, close);
        if !in_reach.is_empty() {
            self.trace.is_because(Thing::InReach, in_reach);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;
    use crate::Land;
    use crate::{Priority, SectorCommand};

    const COMPANY: Who = Who::Company(1);

    fn sector() -> Sector {
        Sector::new(1)
    }

    fn cause(sector: &mut Sector, thing: Thing) -> EventId {
        let id = sector.happens(Who::SovietCommander, What::Plans, []);
        sector.trace.is_because(thing, [id]);
        id
    }

    fn since(sector: &Sector, before: usize) -> Vec<(Who, What)> {
        let new = sector.trace.all().skip(before);
        new.map(|(_, it)| (it.who, it.what)).collect()
    }

    fn causes_of_last(sector: &Sector) -> Vec<EventId> {
        sector.trace.all().last().unwrap().1.causes.clone()
    }

    proptest! {
        #[test]
        fn a_plan_leaves_behind_the_front_whoever_is_left_of_a_group_that_has_gone_back(
            gone in vec(proptest::option::of((prop_oneof![Just(0), 1..500_usize], 0..3_usize)), 1..8),
        ) {
            let mut sector = sector();
            let known = sector.trace.len();
            for (group, gone) in sector.army.groups.iter_mut().zip(&gone) {
                if let Some((men, tanks)) = *gone {
                    (group.men, group.tanks, group.doing) = (men, tanks, Doing::Gone);
                }
            }
            let before = sector.soviets_before_a_plan();
            let groups = before.len();
            sector.soviets_have_a_plan(&before);
            let told = since(&sector, known);
            for (group, gone) in gone.iter().enumerate().take(groups) {
                let waits = told.contains(&(Who::Soviets(group), What::WaitsBehind));
                prop_assert_eq!(waits, gone.is_some_and(|left| left != (0, 0)));
            }
        }

        #[test]
        fn running_short_of_rounds_names_the_fights_since_the_last_truck(
            unit in 0..9_usize,
            index in 0..PLATOONS,
            group in 0..8_usize,
            ours in 0..200_u32,
            theirs in 0..200_u32,
            supplied: bool,
        ) {
            let mut sector = sector();
            let began = cause(&mut sector, Thing::Fight(who((unit, index))));
            sector.rounds_are_fired((unit, index), group, ours as f32, theirs as f32);
            let sides = [
                (Side::Finns, Who::Company(unit), ours),
                (Side::Soviets, Who::Soviets(group), theirs),
            ];
            for (side, who, rounds) in sides {
                if supplied {
                    sector.truck_is_unloaded(side, Some(who), 0, None);
                }
                sector.counts_goods(who, &[Good::Ammunition], 100);
                let named = causes_of_last(&sector).contains(&began);
                prop_assert_eq!(named, rounds > 0 && !supplied);
            }
        }

        #[test]
        fn new_men_are_why_a_platoon_is_there_only_if_nobody_was_left(
            unit in 0..9_usize,
            index in 0..PLATOONS,
            left in prop_oneof![Just(0), 1..30_usize],
            joined in 1..30_usize,
        ) {
            let mut sector = sector();
            let which = (unit, index);
            sector.units[unit].platoons[index].men = left;
            sector.platoon_fares(which, &[]);
            let stood = cause(&mut sector, Thing::Post(who(which)));
            sector.units[unit].platoons[index].men = left + joined;
            let fared = sector.platoon_fares(which, &[]).expect("there are more men");
            let why = sector.trace.why(Thing::Post(who(which)));
            prop_assert!(why.contains(&stood));
            prop_assert_eq!(why.contains(&fared), left == 0);
        }

        #[test]
        fn men_lost_before_the_player_takes_a_platoon_over_were_lost_in_its_fight(
            unit in 0..9_usize,
            index in 0..PLATOONS,
            men in 2..30_usize,
            lost in 0..30_usize,
        ) {
            let mut sector = sector();
            let which = (unit, index);
            sector.units[unit].platoons[index].men = men;
            sector.platoon_fares(which, &[]);
            let fight = cause(&mut sector, Thing::Fight(who(which)));
            let known = sector.trace.len();
            sector.units[unit].platoons[index].men = men - lost.min(men - 1);
            let at = sector.platoon(which).at;
            sector.take_by_hand(which, at);
            let new = sector.trace.all().skip(known);
            let fared: Vec<_> = new.filter(|(_, it)| matches!(it.what, What::Fares { .. })).collect();
            prop_assert_eq!(fared.len(), usize::from(lost > 0));
            prop_assert!(fared.iter().all(|(_, it)| it.causes == [fight]));
        }

        #[test]
        fn a_platoon_that_runs_from_its_line_blames_only_soviets_who_could_hit_it(
            metres in 0..(2 * IN_REACH as u32),
        ) {
            let mut sector = sector();
            sector.steps = UnitBattle::PIECE;
            let group = sector.army.groups.iter().position(Group::is_there);
            let group = group.expect("some have come");
            let post = cause(&mut sector, Thing::Post(Who::Soviets(group)));
            let here = sector.platoon((1, 2)).at;
            for soviets in &mut sector.army.groups {
                soviets.at.north = here.north - 3.0 * IN_REACH;
            }
            sector.army.groups[group].at = Point {
                north: here.north - metres as f32,
                ..here
            };
            sector.soviets_are_close_to((1, 2));
            sector.loses_by_hand((1, 2));
            let mut told = sector.trace.all();
            let runs = told.find(|it| it.1.what == What::Runs).expect("it runs").1;
            prop_assert_eq!(runs.causes.contains(&post), metres <= IN_REACH as u32);
        }

        #[test]
        fn a_group_that_joining_leaves_empty_is_gone_because_of_it(
            gives in prop_oneof![Just(0), 1..60_usize],
            takes in 1..60_usize,
        ) {
            let mut sector = sector();
            for (group, men) in [gives, takes].into_iter().enumerate() {
                let its = &mut sector.army.groups[group];
                (its.men, its.tanks, its.doing) = (men, 0, Doing::Holding);
            }
            let stood = cause(&mut sector, Thing::Post(Who::Soviets(0)));
            let before = sector.trace.len();
            sector.joins(0, 1);
            let mut new = sector.trace.all().skip(before);
            let joins = new.find(|it| it.1.what == What::Joins(1)).expect("it joins").0;
            let why = sector.trace.why(Thing::Post(Who::Soviets(0)));
            prop_assert_eq!(why, [if gives == 0 { joins } else { stood }]);
        }
    }

    #[test]
    fn a_change_of_goods_is_noted_once_and_when_it_is_over() {
        let mut sector = sector();
        let truck = cause(&mut sector, Thing::Goods(COMPANY));
        let before = sector.trace.len();
        sector.counts_goods(COMPANY, &[], 100);
        assert_eq!(since(&sector, before), []);
        sector.counts_goods(COMPANY, &[Good::Food], 100);
        sector.counts_goods(COMPANY, &[Good::Food], 100);
        assert_eq!(
            since(&sector, before),
            [(COMPANY, What::RunsShort(Good::Food))]
        );
        assert_eq!(causes_of_last(&sector), [truck]);
        let lack = sector.trace.all().last().unwrap().0;
        assert_eq!(sector.what_is_lacking(1), [lack]);
        sector.counts_goods(COMPANY, &[], 100);
        let told = since(&sector, before);
        assert_eq!(told.last(), Some(&(COMPANY, What::HasEnough(Good::Food))));
        assert_eq!(told.len(), 2);
        assert!(sector.what_is_lacking(1).contains(&truck));

        let before = sector.trace.len();
        sector.counts_goods(COMPANY, &[], 98);
        assert_eq!(since(&sector, before), [], "that is hardly a change");
        sector.counts_goods(COMPANY, &[], 80);
        assert_eq!(since(&sector, before), [(COMPANY, What::Comfort(100, 80))]);
    }

    #[test]
    fn a_change_of_trust_or_fear_has_the_reason_it_is_given() {
        let mut sector = sector();
        let why = cause(&mut sector, Thing::Plan);
        let before = sector.regards();
        sector.units[1].regard.trust -= 4;
        sector.units[2].regard.fear += 6;
        let known = sector.trace.len();
        sector.regards_change(&before, &[why]);
        let (trust, fear) = (before[1].1.trust, before[2].1.fear);
        assert_eq!(
            since(&sector, known),
            [
                (COMPANY, What::Trusts(trust, trust - 4)),
                (Who::Company(2), What::Fears(fear, fear + 6)),
            ]
        );
        assert_eq!(causes_of_last(&sector), [why]);
        assert!(!sector.fear_of(2).is_empty());
        sector.units[2].regard.fear = 0;
        assert!(sector.fear_of(2).is_empty(), "nobody is afraid");
    }

    #[test]
    fn a_lost_truck_is_missed_by_whoever_it_was_for() {
        let mut sector = sector();
        let told = cause(&mut sector, Thing::Told(COMPANY));
        let by = Transport::Sleds;
        let loaded = sector.truck_is_loaded((Side::Finns, by), Some(COMPANY), 10);
        let event = sector.trace.get(loaded);
        assert_eq!(event.who, Who::General);
        assert!(event.causes.contains(&told));
        let soviets = cause(&mut sector, Thing::Plan);
        sector.trucks_are_lost(
            vec![((Side::Finns, by), Some(COMPANY), Some(loaded))],
            &[soviets],
        );
        assert_eq!(causes_of_last(&sector), [loaded, soviets]);
        let lost = sector.trace.all().last().unwrap().0;
        assert!(sector.trace.why(Thing::Goods(COMPANY)).contains(&lost));

        sector.truck_is_unloaded(Side::Finns, Some(COMPANY), 0, Some(loaded));
        let supplied = sector.trace.why(Thing::Goods(COMPANY));
        assert_eq!(
            sector.trace.get(supplied[0]).what,
            What::IsSupplied { men: 0 }
        );
        assert_eq!(supplied.len(), 1);
        sector.truck_is_unloaded(Side::Soviets, None, 0, Some(loaded));
        let guns = sector.trace.all().last().unwrap();
        assert_eq!(guns.1.who, Who::SovietCommander);
        assert_eq!(guns.1.what, What::GunsAreSupplied(Side::Soviets));
        let why = sector.trace.why(Thing::GunsSupplied(Who::SovietCommander));
        assert_eq!(why, [guns.0]);
    }

    proptest! {
        /// Another platoon may only lead the company later, and find that it has no radio man.
        #[test]
        fn a_lost_radio_is_put_down_to_the_men_who_fell_with_it(
            unit in 0..9_usize, falls: bool, moves: bool,
        ) {
            let mut sector = sector();
            let fell = cause(&mut sector, Thing::Losses(unit));
            if falls {
                sector.a_radio_man_falls(unit);
            }
            if moves {
                sector.company_moves(unit, fell);
            }
            sector.units[unit].loses_radio(crate::RadioHelp::Both);
            sector.radio_is_looked_after(unit);
            let (_, event) = sector.trace.all().last().unwrap();
            prop_assert_eq!((event.who, event.what), (Who::Company(unit), What::RadioIsLost));
            prop_assert_eq!(event.causes.contains(&fell), falls);
        }
    }

    proptest! {
        /// The company misses its radio man, whatever has become of the platoon that he was in.
        #[test]
        fn a_radio_lost_with_a_whole_platoon_is_put_down_to_that(
            unit in 0..9_usize, index in 0..PLATOONS, has_him: bool, left in 0..2_usize,
        ) {
            let mut sector = sector();
            for (number, platoon) in sector.units[unit].platoons.iter_mut().enumerate() {
                platoon.radio_man = has_him && number == index;
            }
            let runs = sector.happens(who((unit, index)), What::Runs, []);
            sector.units[unit].platoons[index].men = left;
            let gone = sector.platoon_fares((unit, index), &[runs]).unwrap();
            let is_why = sector.trace.why(Thing::RadioMen(unit)).contains(&gone);
            prop_assert_eq!(is_why, has_him && left == 0);
        }
    }

    #[test]
    fn a_company_that_no_truck_can_reach_is_noted_until_one_can() {
        let mut sector = sector();
        let before = sector.trace.len();
        for is_cut_off in [false, true, true, false, false, true] {
            sector.is_cut_off_from_supply(1, is_cut_off);
        }
        let told = since(&sector, before);
        assert_eq!(
            told,
            [(COMPANY, What::NoWayThrough), (COMPANY, What::NoWayThrough)]
        );
    }

    #[test]
    fn a_command_that_changes_nothing_is_not_an_event() {
        let mut sector = sector();
        let orders = |sector: &Sector| sector.trace.len();
        let high = SectorCommand::Prioritise(1, Priority::High);
        let before = orders(&sector);
        sector.command(high);
        assert_eq!(orders(&sector), before + 1);
        sector.command(high);
        assert_eq!(orders(&sector), before + 1);
        sector.command(SectorCommand::SendEngineers(1));
        assert_eq!(orders(&sector), before + 2);
        sector.command(SectorCommand::SendEngineers(1));
        assert_eq!(orders(&sector), before + 2, "they are on their way already");
    }

    #[test]
    fn the_nearest_ones_are_the_reason() {
        let mut sector = sector();
        let place = sector.platoon((1, 2)).at;
        assert_eq!(sector.nearest_platoon(place), Some((1, 2)));
        assert!(sector.finns_near(place, 1.0).contains(&(1, 2)));
        assert!(sector.finns_near(place, 1.0).len() < sector.finns_near(place, 2_000.0).len());
        let group = (0..sector.army.groups.len()).find(|it| sector.army.groups[*it].is_there());
        let group = group.expect("some have come");
        sector.army.groups[group].at = place;
        assert_eq!(sector.nearest_group(place), Some(group));
        let post = cause(&mut sector, Thing::Post(Who::Soviets(group)));
        assert_eq!(sector.soviets_there(place), [post]);
        sector.units[1].platoons[2].men = 0;
        assert_ne!(sector.nearest_platoon(place), Some((1, 2)));
        let next = sector.nearest_platoon(place).unwrap();
        let post = cause(&mut sector, Thing::Post(who(next)));
        assert_eq!(sector.finns_there(place), [post]);
    }

    #[test]
    fn soviets_who_come_close_are_why_the_platoon_is_under_fire() {
        let mut sector = sector();
        sector.steps = UnitBattle::PIECE;
        let group = (0..sector.army.groups.len()).find(|it| sector.army.groups[*it].is_there());
        let group = group.expect("some have come");
        let post = cause(&mut sector, Thing::Post(Who::Soviets(group)));
        let here = sector.platoon((1, 2)).at;
        for (metres, is_close) in [(NEAR - 1.0, true), (NEAR + 1.0, false)] {
            sector.army.groups[group].at = Point {
                north: here.north - metres,
                ..here
            };
            sector.soviets_are_close_to((1, 2));
            let close = sector.trace.why(Thing::Close);
            assert_eq!(close.contains(&post), is_close);
            assert!(sector.trace.why(Thing::InReach).contains(&post));
        }
        for soviets in &mut sector.army.groups {
            soviets.at.north = here.north - IN_REACH - 1.0;
        }
        sector.soviets_are_close_to((1, 2));
        let was = sector.trace.why(Thing::InReach);
        assert!(
            was.contains(&post),
            "they were the last ones who could hit it"
        );
    }

    proptest! {
        /// Whatever their Standing was and is, a change comes of the day and of what they did since the
        /// last time they were judged.
        #[test]
        fn a_commander_answers_once_for_what_they_did(
            days in vec((0..=100_i32, 0..4_usize), 1..8),
        ) {
            let mut sector = sector();
            for (was, deeds) in days {
                let day = cause(&mut sector, Thing::Day);
                let mut because = vec![day];
                for _ in 0..deeds {
                    let deed = sector.happens(COMPANY, What::Refuses(Task::Hold), [day]);
                    sector.trace.is_also_because(Thing::Deeds(COMPANY), deed);
                    because.push(deed);
                }
                let is = sector.units[1].regard.standing;
                let known = sector.trace.len();
                let now = sector.units[1].regard.standing;
                sector.standing_changes(Who::Company(1), was, now, &[day]);
                if was == is {
                    prop_assert_eq!(sector.trace.len(), known);
                } else {
                    prop_assert_eq!(since(&sector, known), [(COMPANY, What::Stands(was, is))]);
                    prop_assert_eq!(causes_of_last(&sector), because);
                    let (last, _) = sector.trace.all().last().unwrap();
                    prop_assert_eq!(sector.trace.why(Thing::Standing(COMPANY)), [last]);
                }
            }
        }
    }

    proptest! {
        /// A company arrives if everybody does. If anyone was thrown back, that is why it goes no further.
        #[test]
        fn a_company_arrives_unless_someone_is_thrown_back(beaten in vec(any::<bool>(), PLATOONS)) {
            let mut sector = sector();
            sector.army.groups.clear();
            let order = cause(&mut sector, Thing::Post(COMPANY));
            let mut because = vec![order];
            for (index, is_beaten) in beaten.iter().enumerate() {
                because.push(cause(&mut sector, Thing::Post(Who::Platoon(1, index))));
                let post = sector.units[1].posts[index];
                let platoon = &mut sector.units[1].platoons[index];
                platoon.way.clear();
                (platoon.at, platoon.is_beaten) = (post, *is_beaten);
            }
            sector.units[1].is_expected = true;
            let known = sector.trace.len();
            sector.move_the_finns(1.0);
            let ends = |it: &(Who, What)| matches!(it.1, What::Arrives | What::StopsOnTheWay);
            let told: Vec<_> = since(&sector, known).into_iter().filter(ends).collect();
            if beaten.contains(&true) {
                prop_assert_eq!(told, [(COMPANY, What::StopsOnTheWay)]);
                let all = sector.trace.all();
                let stops = all.map(|it| it.1).find(|it| it.what == What::StopsOnTheWay);
                prop_assert_eq!(&stops.unwrap().causes, &because);
            } else {
                prop_assert_eq!(told, [(COMPANY, What::Arrives)]);
            }
        }
    }

    proptest! {
        /// Whichever platoon and group meet, it is because both are where they are.
        #[test]
        fn whoever_meets_is_there_for_a_reason(
            unit in 0..9_usize,
            index in 0..PLATOONS,
            group in 0..8_usize,
        ) {
            let mut sector = sector();
            let place = sector.platoon((unit, index)).at;
            let platoon = cause(&mut sector, Thing::Post(who((unit, index))));
            let soviets = cause(&mut sector, Thing::Post(Who::Soviets(group)));
            prop_assert_eq!(sector.finns_who_meet(group, place), [platoon, soviets]);
        }

        /// Only those who are left go back when shells fall on them.
        #[test]
        fn a_destroyed_group_never_retreats(
            men in vec(prop_oneof![Just(0), 1..60_usize], 1..8),
        ) {
            let mut sector = sector();
            let at = sector.army.groups[0].at;
            let empty = men.iter().copied().chain(std::iter::repeat(0));
            for (group, men) in sector.army.groups.iter_mut().zip(empty) {
                (group.men, group.tanks, group.at) = (men, 0, at);
                group.doing = Doing::Holding;
            }
            let mission = Mission { at: at.into(), begins_at: sector.steps, fort: None };
            sector.guns.missions = vec![mission];
            let known = sector.trace.len();
            for _ in 0..Mission::LASTS / UnitBattle::PIECE {
                sector.fire_the_guns();
                sector.steps += UnitBattle::PIECE;
            }
            let told = since(&sector, known);
            prop_assert!(told.iter().any(|it| matches!(it.1, What::GunsFire(_))));
            for (who, what) in told {
                if let (Who::Soviets(group), What::Moves(..) | What::Surrenders(_)) = (who, what) {
                    prop_assert!(men.get(group).is_some_and(|men| *men > 0), "{group}");
                }
            }
        }
    }

    #[test]
    fn soviets_who_hear_an_order_go_because_of_it() {
        let mut sector = sector();
        let group = (0..sector.army.groups.len()).find(|it| sector.army.groups[*it].is_there());
        let group = group.expect("some have come");
        let us = Who::Soviets(group);
        let place = Land::summa().setting().points[0].place;
        let told = sector.soviets_told();
        sector.army.groups[group].told = Some((10, place));
        sector.soviets_are_told(&told);
        let (sent, event) = sector.trace.all().last().unwrap();
        assert_eq!(event.what, What::Sends(group, place));

        let before = sector.soviets_do();
        sector.army.groups[group].hears(9);
        sector.soviets_change(&before, &[]);
        assert_eq!(sector.trace.effects(sent).count(), 0, "it is on its way");
        sector.army.groups[group].hears(10);
        sector.soviets_change(&before, &[]);
        let (moved, event) = sector.trace.all().last().unwrap();
        assert!(matches!(event.what, What::Moves(_, to) if to == place));
        assert_eq!(event.who, us);
        assert!(event.causes.contains(&sent));
        assert_eq!(sector.trace.why(Thing::Post(us)), [moved]);
        let before = sector.soviets_do();
        sector.soviets_change(&before, &[]);
        assert_eq!(sector.trace.all().last().unwrap().0, moved, "only once");
    }

    #[test]
    fn soviets_who_go_on_waiting_set_out_by_the_new_plan() {
        let mut sector = sector();
        let waits = |sector: &Sector, group: usize| {
            let its = &sector.army.groups[group];
            its.is_there() && its.moves().0 == Move::Waits
        };
        let mut groups = 0..sector.army.groups.len();
        let group = groups.find(|it| waits(&sector, *it)).expect("some wait");
        let post = Thing::Post(Who::Soviets(group));
        let first = sector.trace.why(post);
        let before = sector.soviets_before_a_plan();
        sector.soviets_have_a_plan(&before);
        let plan = sector.trace.why(Thing::Plan)[0];
        assert_eq!(sector.trace.why(post), [first[0], plan]);
        let moving = (0..sector.army.groups.len()).filter(|it| !waits(&sector, *it));
        for group in moving {
            let post = Thing::Post(Who::Soviets(group));
            assert!(!sector.trace.why(post).contains(&plan));
        }
    }

    #[test]
    fn a_group_without_men_gives_up_without_a_word() {
        let mut sector = sector();
        let known = sector.trace.len();
        sector.soviets_give_up(0, 0, &[]);
        assert_eq!(sector.trace.len(), known);
        sector.soviets_give_up(0, 12, &[]);
        assert_eq!(
            since(&sector, known),
            [(Who::Soviets(0), What::Surrenders(12))]
        );
    }
}
