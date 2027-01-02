//! What the platoon that is fought man by man writes into the trace. None of this changes anything in the
//! battle.

use crate::battle::{SQUADS, Task};
use crate::dispatches::Order;
use crate::morale::Morale;
use crate::own_men::OwnMan;
use crate::runners::Message;
use crate::soldier::SoldierNews;
use crate::trace::{EventId, Shape, Thing, What, Who};
use crate::{Answer, Battle, Carrier, Claim, Relations, Role, SquadOrder, SquadTask, Verdict, War};

/// Something that a squad was told and what it told, before a step.
pub(crate) struct SquadMail {
    orders: usize,
    reports: usize,
}

/// How a squad is now, with those of its men who run.
fn squad(battle: &Battle, squad: usize) -> Shape {
    let men = battle.fighters.iter();
    let men = men.filter(|man| man.role == Role::Finn(squad) && !man.fallen);
    let morale = Morale::of_all(men.clone().map(|man| man.morale));
    Shape {
        men: men.count(),
        tanks: 0,
        morale: morale.map_or(0.0, Morale::left),
    }
}

impl War {
    pub(crate) fn happens(
        &mut self,
        who: Who,
        what: What,
        because: impl IntoIterator<Item = EventId>,
    ) -> EventId {
        self.trace.happens(self.steps(), who, what, because)
    }

    /// Why the platoon is under fire now.
    fn under_fire(&self) -> Vec<EventId> {
        let platoon = self.trace.platoon();
        self.trace
            .why_all([Thing::Fight(platoon), Thing::UnderFire, Thing::Close])
    }

    /// Whatever has changed in the squads happened because of this, or of whoever attacks them.
    pub(crate) fn squads_fare(&mut self, because: &[EventId]) {
        let (company, platoon) = (self.trace.company(), self.trace.platoon());
        let mut why = because.to_vec();
        if why.is_empty() {
            why = self.under_fire();
        }
        if why.is_empty() {
            let rests = [Thing::Comfort(company), Thing::Regard(platoon)];
            why = self.trace.why_all(rests.into_iter().chain([Thing::Day]));
        }
        let knows_them = self.trace.knows_the_squads();
        if !knows_them {
            // A reserve that comes now isn't the one that came to an earlier battle.
            for number in self.battle.squads()..=SQUADS {
                self.trace.forgets(self.trace.squad(number));
            }
        }
        for number in 0..self.battle.squads() {
            let (who, shape) = (self.trace.squad(number), squad(&self.battle, number));
            if !knows_them {
                self.trace.knows(who, shape);
                self.trace.is_over(Thing::Nerves(who));
                self.trace.is_over(Thing::Running(who));
                continue;
            }
            let because = why.iter().copied();
            if let Some(id) = self.trace.fares(self.steps(), who, shape, because) {
                self.trace.is_also_because(Thing::Blows, id);
            }
            self.squad_runs_or_comes_back(number, &why);
        }
    }

    fn squad_runs_or_comes_back(&mut self, number: usize, why: &[EventId]) {
        let who = self.trace.squad(number);
        let running = Thing::Running(who);
        if self.battle.is_running(number) == self.trace.has(running) {
            return;
        }
        if self.trace.has(running) {
            self.trace.is_over(running);
            return;
        }
        let shaken = [Thing::Nerves(who), Thing::Regard(self.trace.platoon())];
        let mut because = self.trace.why_all(shaken);
        because.extend_from_slice(why);
        let id = self.happens(who, What::Runs, because);
        self.trace.is_because(running, [id]);
        self.trace.is_also_because(Thing::Blows, id);
        if self.battle.led == Some(number) {
            // Its leader answers for it.
            self.trace.is_also_because(Thing::Deeds(who), id);
        }
    }

    /// What a soldier does about what is wanted of them, and what comes of it.
    pub(crate) fn soldier_has_done(&mut self, news: SoldierNews) {
        let Some(squad) = self.battle.served_in() else {
            return;
        };
        let squad = self.trace.squad(squad);
        if let SoldierNews::Sent(job) = news {
            let day = self.trace.why(Thing::Day);
            self.happens(squad, What::SendsOnAJob(job), day);
            return;
        }
        if let SoldierNews::ToldToFire(metres) = news {
            // Those who attack the next platoon can be closer to them than the rest of their group.
            let mut because = self.under_fire();
            because.extend(self.trace.why(Thing::InReach));
            self.happens(squad, What::TellsToFireAt(metres), because);
            return;
        }
        let what = match news {
            SoldierNews::Sent(_) | SoldierNews::ToldToFire(_) => unreachable!("handled above"),
            SoldierNews::Done(job) => What::DoesAJob(job),
            SoldierNews::Dodged(job) => What::DodgesAJob(job),
            SoldierNews::Wandered => What::Wanders,
            SoldierNews::Ran => What::RunsFromTheEnemy,
        };
        // Whatever they do by themselves is their own choice.
        self.trace.acts_as_the_player();
        let id = self.trace.decides(self.steps(), squad, what, []);
        self.trace.has_acted();
        self.trace.is_also_because(Thing::Deeds(squad), id);
    }

    /// Someone has been seen to hit a man of his own side.
    pub(crate) fn own_man_was_hit(
        &mut self,
        by_the_player: bool,
        role: Role,
        what: OwnMan,
    ) -> Option<EventId> {
        let who = match role {
            Role::Finn(squad) => self.trace.squad(squad),
            // What Soviets do to each other is noted with what becomes of them.
            Role::Soviet(_) => return None,
            _ => self.trace.platoon(),
        };
        let happened = match what {
            OwnMan::Accident => What::HitsAnOwnMan,
            OwnMan::Murder => What::MurdersAnOwnMan,
        };
        let id = if by_the_player {
            self.trace.acts_as_the_player();
            let id = self.trace.decides(self.steps(), who, happened, []);
            self.trace.has_acted();
            id
        } else {
            let because = self
                .trace
                .why_all([Thing::Fight(self.trace.platoon()), Thing::Day]);
            self.happens(who, happened, because)
        };
        self.trace.is_also_because(Thing::Blows, id);
        if by_the_player || role == Role::Leader {
            self.trace.is_also_because(Thing::Deeds(who), id);
        }
        Some(id)
    }

    pub(crate) fn player_falls(&mut self, who: Who) {
        let id = self.is_hit(who, What::LeaderFalls);
        self.trace.is_because(Thing::PlayerFell, [id]);
    }

    /// The player's day ends with the fight that brought the platoon to this.
    pub(crate) fn answers_for_the_lost_fight(&mut self) {
        let platoon = self.trace.platoon();
        let who = self.battle.players_squad();
        let who = who.map_or(platoon, |squad| self.trace.squad(squad));
        for id in self.trace.why(Thing::Post(platoon)) {
            self.trace.is_also_because(Thing::Deeds(who), id);
        }
    }

    /// What the day has done to the player's Standing, and how they are punished.
    pub(crate) fn player_is_judged(&mut self) {
        let platoon = self.trace.platoon();
        let (who, superior) = match self.battle.players_squad() {
            Some(led) => (self.trace.squad(led), platoon),
            None => (platoon, Who::General),
        };
        if let Some(verdict) = self.player_verdict() {
            let relations = *self.player_relations();
            self.someone_is_judged((who, superior), &relations, verdict);
        }
    }

    /// What the day has done to someone's Standing, and how their superior punishes them.
    pub(crate) fn someone_is_judged(
        &mut self,
        (who, superior): (Who, Who),
        relations: &Relations,
        verdict: Verdict,
    ) {
        let day = [
            Thing::Wrote(who),
            Thing::Deeds(who),
            Thing::Caught,
            Thing::Blows,
            Thing::Day,
        ];
        let mut because = self.trace.why_all(day);
        self.trace.is_over(Thing::Caught);
        self.trace.is_over(Thing::Deeds(who));
        let (before, now) = (relations.standing, relations.after(verdict).standing);
        if before != now {
            let id = self.happens(who, What::Stands(before, now), because.iter().copied());
            // Nobody is punished for rising. Then it is for what they did.
            if now < before {
                because = vec![id];
            }
        }
        if let Some(punishment) = verdict.punishment {
            self.happens(superior, What::Punishes(who, punishment), because);
        }
    }

    /// Something happens to the platoon in this fight.
    pub(crate) fn is_hit(&mut self, who: Who, what: What) -> EventId {
        let mut because = self.under_fire();
        because.extend(self.trace.why(Thing::InReach));
        if matches!(what, What::MenRun(_)) {
            because.extend(self.trace.why(Thing::Nerves(who)));
            // What has just shaken their squads isn't noted for the whole platoon yet.
            for number in 0..self.battle.squads() {
                if self.battle.men_running(number) > 0 {
                    because.extend(self.trace.why(Thing::Nerves(self.trace.squad(number))));
                }
            }
        }
        self.happens(who, what, because)
    }

    /// The Soviet guns begin to shell the platoon.
    pub(crate) fn soviet_guns_fire(&mut self) {
        let because = [
            Thing::Plan,
            Thing::GunsSupplied(Who::SovietCommander),
            Thing::Fight(self.trace.platoon()),
        ];
        let because = self.trace.why_all(because);
        let id = self.happens(Who::SovietCommander, What::SovietGunsFire, because);
        self.trace.is_because(Thing::SovietShells, [id]);
    }

    /// A shell or a bomb has landed among the men. `shells` is why it was fired.
    pub(crate) fn shell_has_landed(&mut self, shells: Thing) {
        for id in self.trace.why(shells) {
            self.trace.is_also_because(Thing::UnderFire, id);
        }
    }

    pub(crate) fn wire_changes(&mut self, is_cut: bool) {
        let platoon = self.trace.platoon();
        if is_cut {
            let id = self.is_hit(platoon, What::WireIsCut);
            self.trace.is_because(Thing::OwnWire, [id]);
        } else {
            let mut because = self.trace.is_over(Thing::OwnWire);
            because.extend(self.trace.why(Thing::Engineers(platoon)));
            let id = self.happens(platoon, What::WireIsMended, because);
            self.trace.is_because(Thing::Repairs(platoon), [id]);
        }
    }

    /// The first of the engineers has left. The other one leaves with him.
    pub(crate) fn engineers_have_left(&mut self) {
        let platoon = self.trace.platoon();
        let mut why = self.trace.is_over(Thing::Engineers(platoon));
        why.extend(self.trace.is_over(Thing::Repairs(platoon)));
        if !why.is_empty() {
            self.happens(platoon, What::EngineersGoBack, why);
        }
    }

    pub(crate) fn radio_changes(&mut self, works: bool) {
        let platoon = self.trace.platoon();
        let lost = Thing::RadioLost(platoon);
        if works {
            let mut because = self.trace.is_over(lost);
            because.extend(self.trace.why(Thing::Radio(platoon)));
            self.happens(platoon, What::RadioWorks, because);
        } else {
            let mut because = self.under_fire();
            let Who::Company(unit) = self.trace.company() else {
                unreachable!("a platoon belongs to a company");
            };
            because.extend(
                self.trace
                    .why_all([Thing::Losses(unit), Thing::RadioMen(unit)]),
            );
            let id = self.happens(platoon, What::RadioIsLost, because);
            self.trace.is_because(lost, [id]);
        }
    }

    /// Whether the radio of the platoon that the player has just taken over still works.
    pub(crate) fn knows_its_radio(&mut self) {
        let is_known = self.trace.has(Thing::RadioLost(self.trace.platoon()));
        if !self.radio_works() && !is_known {
            self.radio_changes(false);
        }
    }

    /// Why only a runner can take a message.
    fn links_are_down(&self) -> Vec<EventId> {
        let radio = Thing::RadioLost(self.trace.platoon());
        self.trace.why_all([Thing::OwnWire, radio])
    }

    /// Someone has decided that the platoon gets this Order.
    pub(crate) fn order_is_given(&mut self, from: Who, because: Vec<EventId>) {
        let platoon = self.trace.platoon();
        let task = self
            .dispatches()
            .orders()
            .last()
            .expect("it was given")
            .task;
        let id = self.happens(from, What::Orders(platoon, task), because);
        self.dispatches_mut().newest_order_is(id);
    }

    /// The Orders that leave Headquarters in this step, or don't get through. Returns those that have
    /// arrived, as the trace knows them.
    pub(crate) fn orders_have_moved(&mut self) -> Vec<EventId> {
        let now = self.steps();
        let platoon = self.trace.platoon();
        let mut arrived = Vec::new();
        for number in 0..self.dispatches().orders().len() {
            let order: Order = self.dispatches().orders()[number];
            let mut because = Vec::from_iter(order.event);
            if order.leaves_at == now && order.carrier == Some(Carrier::Runner) {
                because.extend(self.links_are_down());
                let id = self.happens(platoon, What::OrderGoesByRunner(order.task), because);
                self.dispatches_mut().order_is(number, id);
                because = vec![id];
            }
            if order.leaves_at == now && order.arrives_at.is_none() {
                self.happens(platoon, What::OrderIsLost(order.task), because);
            } else if order.arrives_at == Some(now) {
                let id = self.happens(platoon, What::OrderArrives(order.task), because);
                self.dispatches_mut().order_is(number, id);
                if self.dispatches().order(now).event == Some(id) {
                    self.trace.is_because(Thing::Order(platoon), [id]);
                }
                arrived.push(id);
            }
        }
        arrived
    }

    /// The newest Report is on its way.
    pub(crate) fn has_written(&mut self) {
        let platoon = self.trace.platoon();
        let number = self.dispatches().reports().len() - 1;
        let report = self.dispatches().reports()[number];
        let mut also = Vec::new();
        if report.is_lie {
            also.extend(self.trace.why(Thing::Regard(platoon)));
        }
        if report.carrier == Carrier::Runner {
            also.extend(self.links_are_down());
        }
        let what = What::Writes {
            claim: report.written.claim,
            losses: report.written.losses,
            is_lie: report.is_lie,
            is_mistaken: report.mistake.is_some(),
        };
        let now = self.steps();
        let id = self.trace.decides(now, platoon, what, also);
        self.dispatches_mut().report_is(number, id);
        self.trace.is_because(Thing::Wrote(platoon), [id]);
        let is_against_it = matches!(
            report.written.claim,
            Claim::Received(Answer::Refuse | Answer::Improvise)
        );
        if report.is_lie || is_against_it {
            self.trace.is_also_because(Thing::Deeds(platoon), id);
        }
        self.report_may_be_lost(number);
    }

    pub(crate) fn report_may_be_lost(&mut self, number: usize) {
        let report = self.dispatches().reports()[number];
        if report.is_lost() {
            let what = What::ReportIsLost(report.written.claim);
            let because = self.under_fire().into_iter().chain(report.event);
            self.happens(self.trace.platoon(), what, because);
        }
    }

    /// Headquarters reads what arrives now, and acts on it.
    pub(crate) fn report_has_arrived(&mut self, number: usize) {
        let platoon = self.trace.platoon();
        let report = self.dispatches().reports()[number];
        let what = What::ReportArrives(platoon, report.read.claim);
        let id = self.happens(Who::General, what, report.event);
        self.dispatches_mut().report_is(number, id);
        self.trace.is_because(Thing::Told(platoon), [id]);
        self.trace.acts_on([id]);
    }

    /// Headquarters sends help, or doesn't have to because some is on its way.
    pub(crate) fn help_is_sent(&mut self, thing: fn(Who) -> Thing, what: What) {
        let platoon = self.trace.platoon();
        let id = self.trace.decides(self.steps(), Who::General, what, []);
        self.trace.is_because(thing(platoon), [id]);
    }

    /// Help has arrived.
    pub(crate) fn help_is_there(&mut self, thing: fn(Who) -> Thing, what: What) -> EventId {
        let platoon = self.trace.platoon();
        let because = self.trace.why(thing(platoon));
        let id = self.happens(platoon, what, because);
        self.trace.is_because(thing(platoon), [id]);
        id
    }

    /// The player's men think differently of them because of this.
    pub(crate) fn trust_changes(&mut self, before: &Relations, because: &[EventId]) {
        let platoon = self.trace.platoon();
        let now = *self.relations();
        let changes = [
            (before.trust != now.trust).then_some(What::Trusts(before.trust, now.trust)),
            (before.fear != now.fear).then_some(What::Fears(before.fear, now.fear)),
        ];
        for what in changes.into_iter().flatten() {
            let id = self.happens(platoon, what, because.iter().copied());
            self.trace.is_also_because(Thing::Regard(platoon), id);
        }
    }

    /// The player's squad has this many Orders and Reports.
    pub(crate) fn squad_mail(&self) -> SquadMail {
        let post = self.squad_post();
        SquadMail {
            orders: post.map_or(0, |post| post.orders().len()),
            reports: post.map_or(0, |post| post.reports().len()),
        }
    }

    /// The Platoon Leader has told the squads to do something else than this. It is noted once for all of them.
    pub(crate) fn squads_are_told(&mut self, before: &[Task]) {
        let now = self.battle.tasks.iter().zip(before);
        let places = now.filter(|(now, before)| now != before);
        let Some(there) = places.filter_map(|(now, _)| now.place()).next() else {
            return;
        };
        let platoon = self.trace.platoon();
        let because = self.trace.why_all([
            Thing::Order(platoon),
            Thing::Post(platoon),
            Thing::Fight(platoon),
        ]);
        self.happens(platoon, What::TellsSquad(SquadTask::Hold(there)), because);
    }

    /// Whatever has been said between the player's squad and its Platoon Leader since then.
    pub(crate) fn squad_has_mail(&mut self, before: &SquadMail) {
        let (Some(post), Some(led)) = (self.squad_post(), self.battle.led) else {
            return;
        };
        let now = self.steps();
        let (platoon, squad) = (self.trace.platoon(), self.trace.squad(led));
        let (orders, reports) = (post.orders().to_vec(), post.reports().to_vec());
        for (number, order) in orders.iter().enumerate() {
            if number >= before.orders {
                let because = self.trace.why_all([
                    Thing::Order(platoon),
                    Thing::Post(platoon),
                    Thing::Fight(platoon),
                ]);
                let id = self.happens(platoon, What::TellsSquad(order.task), because);
                self.squad_post_mut().order_is(number, id);
            } else if order.arrives_at == Some(now) && number > 0 {
                let id = self.happens(squad, What::SquadOrderArrives(order.task), order.event);
                // One that a newer Order has overtaken changes nothing any more.
                let has_come = |it: &SquadOrder| it.arrives_at.is_some_and(|at| at <= now);
                if !orders[number + 1..].iter().any(has_come) {
                    self.trace.is_because(Thing::Order(squad), [id]);
                }
            }
        }
        for (number, report) in reports.iter().enumerate() {
            if number >= before.reports {
                let what = What::Writes {
                    claim: report.news.claim,
                    losses: report.news.losses,
                    is_lie: report.is_lie,
                    is_mistaken: false,
                };
                let id = self.trace.decides(now, squad, what, []);
                self.squad_post_mut().report_is(number, id);
                if report.is_lie {
                    self.trace.is_also_because(Thing::Deeds(squad), id);
                }
            } else if report.arrives_at == Some(now) {
                let what = What::ReportArrives(squad, report.news.claim);
                let id = self.happens(platoon, what, report.event);
                self.trace.is_because(Thing::Told(squad), [id]);
            }
        }
    }

    /// A Runner between the player's squad and its Platoon Leader has fallen or run away.
    pub(crate) fn squad_message_is_lost(&mut self, message: Message) {
        let (Some(post), Some(led)) = (self.squad_post(), self.battle.led) else {
            return;
        };
        let squad = self.trace.squad(led);
        let (who, what, event) = match message {
            Message::ToTheSquad(order) => {
                let order = &post.orders()[order];
                let what = What::SquadOrderIsLost(order.task);
                (self.trace.platoon(), what, order.event)
            }
            Message::ToThePlatoon(report) => {
                let report = &post.reports()[report];
                (squad, What::ReportIsLost(report.news.claim), report.event)
            }
            Message::FromHeadquarters(_) => return,
        };
        let because = self.under_fire().into_iter().chain(event);
        self.happens(who, what, because);
    }

    /// The player's squad gets more men from the others.
    pub(crate) fn squad_is_helped(&mut self) {
        if let Some(led) = self.battle.led {
            let squad = self.trace.squad(led);
            let because = self.trace.why(Thing::Told(squad));
            let platoon = self.trace.platoon();
            let id = self.happens(platoon, What::SendsTheReserve(squad), because);
            self.squads_fare(&[id]);
        }
    }

    /// The first claim that isn't true, or a refusal: whoever leads the platoon acts for this reason.
    pub(crate) fn leader_acts_on(&mut self, things: &[Thing]) {
        let because = self.trace.why_all(things.iter().copied());
        self.trace.acts_on(because);
    }

    pub(crate) fn asks_for(&mut self, claim: Claim) {
        let platoon = self.trace.platoon();
        match claim {
            Claim::NeedEngineers => self.leader_acts_on(&[Thing::OwnWire]),
            Claim::NeedRadio(_) => self.leader_acts_on(&[Thing::RadioLost(platoon)]),
            _ => self.leader_acts_on(&[Thing::Fight(platoon), Thing::Blows]),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::MEN_IN_THE_RESERVE;
    use crate::random::SeededRandom;
    use crate::{Command, News, Post, Punishment, RadioHelp, Task, Verdict};

    const US: Who = Who::Platoon(0, 0);

    fn war() -> War {
        War::new(1, Post::PlatoonLeader)
    }

    fn last(war: &War) -> (EventId, crate::Happening) {
        let (id, event) = war.trace.all().last().expect("something has happened");
        (id, event.clone())
    }

    fn events(war: &War, wanted: impl Fn(What) -> bool) -> Vec<EventId> {
        let all = war.trace.all().filter(|(_, it)| wanted(it.what));
        all.map(|(id, _)| id).collect()
    }

    /// A cause that can be told from every other.
    fn cause(war: &mut War, thing: Thing) -> EventId {
        let id = war.happens(Who::SovietCommander, What::Plans, []);
        war.trace.is_because(thing, [id]);
        id
    }

    #[test]
    fn a_squad_that_loses_men_does_so_because_of_the_fight() {
        let mut war = war();
        war.squads_fare(&[]);
        let known = war.trace.len();
        war.squads_fare(&[]);
        assert_eq!((known, war.trace.len()), (0, 0), "nothing has changed");
        let fight = cause(&mut war, Thing::Fight(US));
        let shell = cause(&mut war, Thing::SovietShells);
        war.shell_has_landed(Thing::SovietShells);
        let men = war.battle.strength(1);
        let his = Role::Finn(1);
        let mut fighters = war.battle.fighters.iter_mut();
        fighters.find(|man| man.role == his).unwrap().fallen = true;
        war.squads_fare(&[]);
        let (id, event) = last(&war);
        assert_eq!(event.who, Who::Squad(0, 0, 1));
        assert!(matches!(event.what, What::Fares { from, men: -1, .. } if from.men == men));
        assert_eq!(event.causes, [fight, shell]);
        assert_eq!(war.trace.why(Thing::Blows), [id]);
    }

    proptest! {
        #[test]
        fn a_reserve_is_new_whoever_was_the_reserve_in_an_earlier_battle(
            men in 0..=MEN_IN_THE_RESERVE,
            morale in 0.0..100.0_f32,
            seed: u64,
        ) {
            let mut war = war();
            let reserve = war.trace.squad(SQUADS);
            war.trace.knows(reserve, Shape { men, tanks: 0, morale });
            war.trace.squads_are_new();
            war.squads_fare(&[]);
            let id = cause(&mut war, Thing::Reserve(US));
            let came = war.battle.reserve_arrives(&mut SeededRandom::new(seed));
            war.squads_fare(&[id]);
            let (_, event) = last(&war);
            prop_assert_eq!((event.who, &event.causes), (reserve, &vec![id]));
            let is_new = matches!(event.what, What::Fares { from, men, .. }
                if from == Shape::default() && men == came as i32);
            prop_assert!(is_new, "{:?}", event.what);
        }
    }

    #[test]
    fn a_shell_that_kills_the_leader_is_why_they_fell() {
        let mut war = war();
        let shells = cause(&mut war, Thing::SovietShells);
        war.step();
        while !war.battle.leader().fallen {
            let spot = war.battle.leader().spot;
            war.fight(Some(spot), &mut Vec::new());
        }
        let fell = events(&war, |it| it == What::LeaderFalls);
        assert_eq!(fell.len(), 1);
        assert_eq!(war.trace.get(fell[0]).causes, [shells]);
        assert!(!war.trace.has(Thing::UnderFire), "the shell is history now");
    }

    #[test]
    fn shells_and_bombs_are_told_apart() {
        let all = [Thing::GunsFired, Thing::SovietShells, Thing::BombsNear];
        for landed in all {
            let mut war = war();
            let why = all.map(|thing| cause(&mut war, thing));
            war.shell_has_landed(landed);
            let which = all.iter().position(|thing| *thing == landed).unwrap();
            assert_eq!(war.trace.why(Thing::UnderFire), [why[which]]);
        }
    }

    #[test]
    fn a_squad_runs_once_and_is_calm_again_before_it_runs_again() {
        let mut war = war();
        war.squads_fare(&[]);
        let squad = Who::Squad(0, 0, 0);
        let nerves = cause(&mut war, Thing::Nerves(squad));
        let flee = |war: &mut War, flees| {
            for man in &mut war.battle.fighters {
                if man.role == Role::Finn(0) {
                    man.flees = flees;
                }
            }
            war.squads_fare(&[]);
            events(war, |it| it == What::Runs).len()
        };
        assert_eq!(flee(&mut war, false), 0);
        assert_eq!(flee(&mut war, true), 1);
        let ran = events(&war, |it| it == What::Runs)[0];
        assert!(war.trace.get(ran).causes.contains(&nerves));
        assert_eq!(war.trace.get(ran).who, squad);
        assert_eq!(flee(&mut war, true), 1);
        assert_eq!(flee(&mut war, false), 1);
        assert_eq!(flee(&mut war, true), 2);
    }

    proptest! {
        /// Whoever attacks the platoon or is in reach of it is why a Squad Leader has his men fire.
        #[test]
        fn a_squad_is_told_to_fire_because_of_whoever_is_in_reach(
            seed in 0..64_u64, there in proptest::collection::vec(any::<bool>(), 4), metres in 0..400,
        ) {
            let mut war = crate::Front::at_a_post(seed, Post::Soldier).war;
            let reasons = [Thing::Fight(US), Thing::UnderFire, Thing::Close, Thing::InReach].into_iter().zip(there);
            let expected: Vec<EventId> = reasons
                .filter(|(_, is_there)| *is_there)
                .map(|(thing, _)| cause(&mut war, thing))
                .collect();
            war.soldier_has_done(SoldierNews::ToldToFire(metres));
            let told = war.trace.all().find(|(_, it)| it.what == What::TellsToFireAt(metres));
            prop_assert_eq!(&told.expect("it is noted").1.causes, &expected);
        }

        /// A platoon that goes back once the player has fallen does so because of that only if they led it.
        #[test]
        fn a_platoon_goes_back_because_the_player_fell_only_if_they_led_it(
            seed: u64, leads in any::<bool>(), has_fallen: bool, is_ordered: bool, is_shaken: bool,
        ) {
            let post = if leads { Post::PlatoonLeader } else { Post::SquadLeader };
            let mut war = War::new(seed, post);
            let mut expected = Vec::new();
            if is_shaken {
                expected.push(cause(&mut war, Thing::Nerves(US)));
            }
            if has_fallen {
                war.player_falls(if leads { US } else { Who::Squad(0, 0, 0) });
                let fell = events(&war, |it| it == What::LeaderFalls);
                expected.extend(fell.into_iter().filter(|_| leads));
            }
            war.goes_back(is_ordered);
            let (_, went) = last(&war);
            prop_assert_eq!(went.what, What::Withdraws { is_ordered });
            prop_assert_eq!(went.causes, expected);
        }

        /// Only what shook the platoon and the squads whose men run is why they do.
        #[test]
        fn men_run_because_of_what_shook_their_squads(
            running in proptest::collection::vec(any::<bool>(), 4), shaken in proptest::collection::vec(any::<bool>(), 4),
            is_platoon_shaken: bool,
        ) {
            let mut war = war();
            war.squads_fare(&[]);
            let mut expected = Vec::new();
            if is_platoon_shaken {
                expected.push(cause(&mut war, Thing::Nerves(US)));
            }
            for (squad, (runs, is_shaken)) in running.iter().zip(&shaken).enumerate() {
                if *is_shaken {
                    let id = cause(&mut war, Thing::Nerves(Who::Squad(0, 0, squad)));
                    expected.extend(runs.then_some(id));
                }
                let his = Role::Finn(squad);
                war.battle.fighters.iter_mut().find(|man| man.role == his).unwrap().flees = *runs;
            }
            let ran = war.is_hit(US, What::MenRun(1));
            let mut causes = war.trace.get(ran).causes.clone();
            causes.sort();
            prop_assert_eq!(causes, expected);
        }

        #[test]
        fn whoever_leads_a_platoon_or_squad_that_is_wiped_out_answers_for_the_lost_fight(
            squad in proptest::option::of(0..4_usize), seed: u64,
        ) {
            let mut war = War::new(seed, Post::PlatoonLeader);
            if let Some(squad) = squad {
                war.is_followed_by_a_squad(squad, *war.relations(), None);
            }
            let who = war.battle.led.map_or(US, |led| Who::Squad(0, 0, led));
            let lost = cause(&mut war, Thing::Post(US));
            war.is_wiped_out();
            let is_theirs = |it: What| matches!(it, What::Stands(..));
            for id in events(&war, is_theirs) {
                let stands = war.trace.get(id);
                prop_assert_eq!(stands.who, who);
                prop_assert!(stands.causes.contains(&lost));
            }
            let has_changed = war.player_verdict().is_some_and(|it| it.standing != 0);
            prop_assert_eq!(!events(&war, is_theirs).is_empty(), has_changed);
        }

        #[test]
        fn squads_that_take_up_another_line_are_told_to_and_those_who_are_there_arent(
            moved in proptest::collection::vec(any::<bool>(), 4),
            (x, z) in (-20.0..20.0_f32, 1.0..20.0_f32),
        ) {
            let mut war = war();
            war.takes_up_the_line(&[]);
            let why = cause(&mut war, Thing::Order(US));
            for (task, moved) in war.battle.tasks.iter_mut().zip(&moved) {
                if let (true, Some(there)) = (moved, task.place()) {
                    *task = crate::battle::Task::Hold(crate::Spot::new(there.x + x, there.z + z));
                }
            }
            let told = |war: &War| events(war, |it| matches!(it, What::TellsSquad(_)));
            let before = told(&war).len();
            war.takes_up_the_line(&[]);
            let (id, event) = last(&war);
            let is_told = moved.contains(&true);
            prop_assert_eq!(told(&war).len() - before, usize::from(is_told));
            prop_assert!(!is_told || (told(&war).contains(&id) && event.causes == [why]));
        }

        /// New men are why squads get as many men as have come, and for nothing that was so before.
        #[test]
        fn squads_change_by_new_men_only_as_much_as_there_are_new_men(
            seed in 0..64_u64, fallen in proptest::collection::vec(0..4_usize, 4), men in 1..10_usize,
        ) {
            let mut front = crate::Front::new(seed);
            let war = &mut front.war;
            war.squads_fare(&[]);
            for (squad, fallen) in fallen.into_iter().enumerate() {
                let its = war.battle.fighters.iter_mut();
                let its = its.filter(|man| man.role == Role::Finn(squad) && !man.fallen);
                its.take(fallen).for_each(|man| man.fallen = true);
            }
            war.new_men_arrive(men);
            let came = events(war, |it| matches!(it, What::IsSupplied { .. }));
            let gets = war.trace.all().filter(|(_, it)| it.causes.contains(&came[0]));
            let gets = gets.map(|(_, it)| match it.what {
                What::Fares { men, .. } => men,
                _ => 0,
            });
            let gets: Vec<_> = gets.collect();
            prop_assert!(gets.iter().all(|men| *men > 0), "{:?}", gets);
            prop_assert_eq!(gets.iter().sum::<i32>(), men as i32);
        }

        /// Whoever leads a squad answers for it if it runs, and for no other.
        #[test]
        fn squad_leaders_answer_for_their_own_squad(
            led in proptest::option::of(0..4_usize),
            runs in proptest::collection::btree_set(0..4_usize, 0..4),
        ) {
            let mut war = war();
            war.battle.led = led;
            war.squads_fare(&[]);
            for man in &mut war.battle.fighters {
                man.flees |= matches!(man.role, Role::Finn(squad) if runs.contains(&squad));
            }
            war.squads_fare(&[]);
            prop_assert_eq!(events(&war, |it| it == What::Runs).len(), runs.len());
            for squad in 0..4 {
                let deeds = war.trace.why(Thing::Deeds(Who::Squad(0, 0, squad)));
                let answers = led == Some(squad) && runs.contains(&squad);
                prop_assert_eq!(deeds.len(), usize::from(answers));
                prop_assert!(deeds.iter().all(|id| war.trace.get(*id).what == What::Runs));
            }
        }

        /// However often the player takes the platoon over, a lost radio is noted once and a working
        /// one never.
        #[test]
        fn a_new_leader_knows_whether_the_radio_works(is_lost: bool, times in 1..5) {
            let mut war = war();
            let losses = cause(&mut war, Thing::Losses(0));
            for man in &mut war.battle.fighters {
                man.fallen |= is_lost && man.radio_man;
            }
            for _ in 0..times {
                war.knows_its_radio();
            }
            let lost = events(&war, |it| it == What::RadioIsLost);
            prop_assert_eq!(lost.len(), usize::from(is_lost));
            prop_assert!(lost.iter().all(|id| war.trace.get(*id).causes == [losses]));
        }
    }

    proptest! {
        /// His squad answers for all that a soldier does, and only the job itself is somebody else's idea.
        #[test]
        fn whatever_a_soldier_does_is_noted_once_for_his_squad(
            seed in 0..64_u64,
            which in 0..5_usize,
            job in prop_oneof![
                Just(crate::JobKind::CarryWord),
                Just(crate::JobKind::FetchRounds),
                Just(crate::JobKind::HuntTank),
            ],
        ) {
            let mut war = crate::Front::at_a_post(seed, Post::Soldier).war;
            let squad = war.trace.squad(war.battle.served_in().unwrap());
            let (news, what) = [
                (SoldierNews::Sent(job), What::SendsOnAJob(job)),
                (SoldierNews::Done(job), What::DoesAJob(job)),
                (SoldierNews::Dodged(job), What::DodgesAJob(job)),
                (SoldierNews::Wandered, What::Wanders),
                (SoldierNews::Ran, What::RunsFromTheEnemy),
            ][which];
            let before = war.trace.len();
            war.soldier_has_done(news);
            prop_assert_eq!(war.trace.len(), before + 1);
            let (id, event) = last(&war);
            prop_assert_eq!((event.who, event.what), (squad, what));
            let is_his_own = which > 0;
            prop_assert_eq!(event.by_the_player, is_his_own);
            let answers = war.trace.why(Thing::Deeds(squad)).contains(&id);
            prop_assert_eq!(answers, is_his_own);
        }
    }

    #[test]
    fn a_wire_and_a_radio_are_lost_and_found_for_a_reason() {
        let mut war = war();
        let fight = cause(&mut war, Thing::Fight(US));
        war.wire_changes(true);
        let (cut, event) = last(&war);
        assert_eq!((event.what, event.causes), (What::WireIsCut, vec![fight]));
        war.radio_changes(false);
        let (lost, event) = last(&war);
        assert_eq!((event.what, event.causes), (What::RadioIsLost, vec![fight]));
        assert_eq!(war.links_are_down(), [cut, lost]);

        war.help_is_sent(Thing::Engineers, What::SendsEngineers(US));
        let sent = last(&war).0;
        let here = war.help_is_there(Thing::Engineers, What::EngineersArrive);
        assert_eq!(war.trace.get(here).causes, [sent]);
        war.wire_changes(false);
        let (mended, event) = last(&war);
        assert_eq!(event.causes, [cut, here]);
        war.engineers_have_left();
        let (back, event) = last(&war);
        assert_eq!(event.what, What::EngineersGoBack);
        assert_eq!(event.causes, [here, mended]);
        war.engineers_have_left();
        assert_eq!(last(&war).0, back, "both leave together");
        war.radio_changes(true);
        assert_eq!(last(&war).1.causes, [lost]);
        assert!(war.links_are_down().is_empty());
    }

    #[test]
    fn a_report_belongs_to_whoever_wrote_it() {
        let mut war = war();
        let trust = cause(&mut war, Thing::Regard(US));
        let news = News {
            claim: Claim::NeedHelp,
            losses: 30,
        };
        war.command(Command::Report { news, runners: 1 });
        let report = *war.dispatches().reports().last().unwrap();
        let written = war.trace.get(report.event.unwrap()).clone();
        assert!(written.by_the_player && report.is_lie);
        assert_eq!(written.causes, [trust], "nobody lies without a reason");
        assert!(matches!(
            written.what,
            What::Writes {
                claim: Claim::NeedHelp,
                losses: 30,
                is_lie: true,
                ..
            }
        ));
        assert_eq!(
            war.trace.why(Thing::Wrote(US)),
            Vec::from_iter(report.event)
        );

        let number = war.dispatches().reports().len() - 1;
        war.report_has_arrived(number);
        let (read, event) = last(&war);
        assert_eq!(event.who, Who::General);
        assert_eq!(event.causes, Vec::from_iter(report.event));
        war.help_is_sent(Thing::Reserve, What::SendsTheReserve(US));
        assert_eq!(last(&war).1.causes, [read]);
        assert!(!last(&war).1.by_the_player);
    }

    #[test]
    fn an_order_is_followed_from_the_company_until_it_arrives() {
        let mut war = war();
        let moved = cause(&mut war, Thing::Post(US));
        war.is_sent(Task::Hold, 1.0);
        let (given, event) = last(&war);
        assert_eq!(event.what, What::Orders(US, Task::Hold));
        assert_eq!((event.who, event.causes), (Who::Company(0), vec![moved]));
        let order = *war.dispatches().orders().last().unwrap();
        assert_eq!(order.event, Some(given));
        while events(&war, |it| it == What::OrderArrives(Task::Hold)).is_empty() {
            assert!(war.ending().is_none(), "it gets there");
            war.step();
        }
        let arrived = events(&war, |it| it == What::OrderArrives(Task::Hold))[0];
        assert_eq!(war.trace.get(arrived).causes, [given]);
        assert_eq!(war.trace.why(Thing::Order(US)), [arrived]);
    }

    #[test]
    fn trust_and_standing_change_because_of_the_day() {
        let mut war = war();
        let day = cause(&mut war, Thing::Day);
        let before = *war.relations();
        war.trust_changes(&before, &[day]);
        assert_eq!(last(&war).0, day, "nothing has changed");
        war.trust_changes(
            &Relations {
                trust: before.trust + 5,
                fear: before.fear + 7,
                ..before
            },
            &[day],
        );
        let told: Vec<What> = war.trace.all().skip(1).map(|(_, it)| it.what).collect();
        let changed = [
            What::Trusts(before.trust + 5, before.trust),
            What::Fears(before.fear + 7, before.fear),
        ];
        assert_eq!(told, changed);
        assert_eq!(war.trace.why(Thing::Regard(US)).len(), 2);

        war.verdict = Some(Verdict {
            standing: -10,
            trust: 0,
            punishment: Some(Punishment::Warning),
        });
        war.player_is_judged();
        let (_, punished) = last(&war);
        assert_eq!(punished.who, Who::General);
        assert_eq!(punished.what, What::Punishes(US, Punishment::Warning));
        let stands = war.trace.get(punished.causes[0]);
        let was = before.standing;
        assert_eq!((stands.who, stands.what), (US, What::Stands(was, was - 10)));
        assert_eq!(stands.causes, [day]);

        let known = war.trace.len();
        war.verdict = Some(Verdict::NOTHING);
        war.player_is_judged();
        assert_eq!(war.trace.len(), known);
    }

    #[test]
    fn whoever_asks_for_help_acts_on_what_is_missing() {
        let help = RadioHelp::Radio;
        for (claim, thing) in [
            (Claim::NeedEngineers, Thing::OwnWire),
            (Claim::NeedRadio(help), Thing::RadioLost(US)),
            (Claim::Holding, Thing::Fight(US)),
        ] {
            let mut war = war();
            let mut why = Vec::new();
            for each in [Thing::OwnWire, Thing::RadioLost(US), Thing::Fight(US)] {
                let id = cause(&mut war, each);
                if each == thing {
                    why.push(id);
                }
            }
            war.asks_for(claim);
            let id = war.trace.decides(0, US, What::Disobeys, []);
            assert_eq!(war.trace.get(id).causes, why);
        }
    }

    #[test]
    fn a_squad_that_trusts_its_leader_carries_out_a_command_at_once() {
        let mut relations = *war().relations();
        relations.trust = 100;
        let mut war = War::on(1, Post::PlatoonLeader, relations);
        let command = Command::CallSquad(0);
        war.command(command);
        assert!(!war.hesitates(0));
        let (_, event) = last(&war);
        assert_eq!(
            (event.who, event.what),
            (war.trace.squad(0), What::CarriesOut(command))
        );
        let told = war.trace.get(event.causes[0]);
        assert_eq!(told.what, What::Commands(command));
        assert!(told.by_the_player);
    }

    #[test]
    fn nobody_carries_out_what_nobody_can_do() {
        for (trust, notes) in [(100, 0), (10, 1)] {
            let mut relations = *war().relations();
            relations.trust = trust;
            let mut war = War::on(1, Post::PlatoonLeader, relations);
            assert!(war.battle().tanks().is_empty());
            war.command(Command::HuntTank(0));
            while war.hesitates(0) {
                war.step();
            }
            let told = events(&war, |what| matches!(what, What::Commands(_)));
            assert_eq!(told.len(), notes);
            let carried = events(&war, |what| matches!(what, What::CarriesOut(_)));
            assert!(carried.is_empty());
        }
    }

    #[test]
    fn what_the_squad_does_about_its_order_is_a_decision_of_the_player() {
        let mut front = crate::Front::of_a_squad_leader(2);
        for answer in [Answer::Obey, Answer::Improvise, Answer::Refuse] {
            front.command(Command::Answer(answer));
            let (_, event) = front.sector().trace().all().last().unwrap();
            assert_eq!(event.what, What::Answers(answer));
            assert!(event.by_the_player && matches!(event.who, Who::Squad(..)));
        }
    }

    #[test]
    fn a_squad_that_hesitates_answers_the_command_it_was_given() {
        let commands = [Command::CallSquad(0), Command::KeepDown(0, true)];
        let (mut follows, mut refuses) = (0, 0);
        for seed in 0..40 {
            let mut relations = *war().relations();
            relations.trust = 10;
            let mut war = War::on(seed, Post::PlatoonLeader, relations);
            let told = commands.map(|command| {
                war.command(command);
                last(&war).0
            });
            while war.hesitates(0) {
                war.step();
            }
            let answers = |command: usize| {
                let effects = war.trace.effects(told[command]);
                let squad = effects.filter(|id| war.trace.get(*id).who == war.trace.squad(0));
                squad.map(|id| war.trace.get(id).what).collect::<Vec<_>>()
            };
            for (number, command) in commands.into_iter().enumerate() {
                match answers(number)[..] {
                    [What::Disobeys] => refuses += 1,
                    [what] => {
                        assert_eq!(what, What::CarriesOut(command));
                        follows += 1;
                    }
                    ref others => panic!("{others:?}"),
                }
            }
        }
        assert!(follows > 3 && refuses > 3, "{follows} {refuses}");
    }

    #[test]
    fn a_player_who_falls_is_why_the_next_one_takes_over() {
        let mut front = crate::Front::new(1);
        let (unit, index) = front.platoon();
        front.war.battle.fighters[0].fallen = true;
        front.war.trace = std::mem::take(&mut front.sector.trace);
        front.war.player_falls(Who::Platoon(unit, index));
        let fell = last(&front.war).0;
        front.sector.trace = std::mem::take(&mut front.war.trace);
        assert!(front.replaces_the_fallen());
        let trace = front.sector().trace();
        let taken = trace
            .effects(fell)
            .find(|id| trace.get(*id).what == What::TakesOver);
        assert!(!trace.get(taken.unwrap()).by_the_player);

        front.switch();
        let trace = front.sector().trace();
        let (_, event) = trace.all().last().unwrap();
        assert_eq!((event.who, event.what), (Who::General, What::TakesOver));
        assert!(event.by_the_player && event.causes.is_empty());
        assert!(front.war.trace.is_empty(), "the sector keeps the trace");
    }
}
