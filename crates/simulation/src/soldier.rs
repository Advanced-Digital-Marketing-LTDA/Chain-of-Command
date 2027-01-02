//! What the player answers for as a soldier under their own Squad Leader: where they are to be, the jobs
//! they are sent on, and what becomes of them at night.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Spot, pace};
use crate::own_men::OwnMan;
use crate::relations::{LOW, MOST};
use crate::tank::DRIVE;
use crate::war::steps_in;
use crate::{Deed, Punishment, Relations, RollCall, SeededRandom, Site, SquadTask, Verdict};

/// Further than this from the others of the squad, a soldier has left them.
pub(crate) const WANDERS_FROM: f32 = 40.0;
/// He has to be gone this long before it counts.
pub(crate) const WANDERS_AFTER: u64 = steps_in(60);
/// A job is done once he is this close to the place, and back once he is this close to his squad.
const THERE_WITHIN: f32 = 5.0;
const BACK_WITHIN: f32 = 15.0;
/// How long the Squad Leader takes to have another job for someone, in a fight and while it is quiet.
const JOB_EVERY: std::ops::RangeInclusive<u64> = steps_in(3 * 60)..=steps_in(8 * 60);
const QUIET_JOB_EVERY: std::ops::RangeInclusive<u64> = steps_in(3600)..=steps_in(3 * 3600);
/// A tank this close is one to send someone after.
const SENDS_AFTER_A_TANK_WITHIN: f32 = 150.0;
/// How far behind the Platoon Leader the rounds are fetched from.
const ROUNDS_BEHIND: f32 = 25.0;
/// The slowest that someone may go on a job, in metres a second, and how long he has on top of that.
const HAS_TO_GO: f32 = 1.5;
const TIME_TO_SET_OUT: u64 = steps_in(2 * 60);

/// What a day adds to a soldier's Standing or takes from it.
const DOES_A_JOB: i32 = 5;
const DODGES_A_JOB: i32 = -10;
const WANDERS: i32 = -5;
const RUNS: i32 = -20;
const HITS_AN_OWN_MAN: i32 = -5;
const MURDERS: i32 = -30;
const STAYED_AND_OBEYED: i32 = 5;

/// A job that a Squad Leader gives one man.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobKind {
    CarryWord,
    FetchRounds,
    HuntTank,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub kind: JobKind,
    /// Where it takes him: there first, and then back to his squad.
    pub to: Spot,
    pub due_at: u64,
    /// Whether he has been there and only has to come back.
    pub is_there: bool,
    /// The charges he had a step ago.
    charges: u32,
}

/// What a soldier has done today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoldierDay {
    pub done: usize,
    pub dodged: usize,
    pub wandered: usize,
    /// Men of his own side he was seen to hit by accident.
    pub accidents: usize,
    pub ran: bool,
    pub murdered: bool,
}

/// The player as a soldier.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoldierPost {
    pub(crate) relations: Relations,
    job: Option<Job>,
    pub(crate) next_job_at: u64,
    away_since: Option<u64>,
    /// Whether this time away has been counted.
    is_missed: bool,
    pub(crate) day: SoldierDay,
    /// What the Squad Leader has called out last about the enemy he has them fire at.
    called: Option<Call>,
    pub(crate) verdict: Option<Verdict>,
}

/// How far away the Squad Leader thinks the enemy is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Call {
    /// What he said, in metres.
    metres: i32,
    /// How far it really was.
    was: f32,
    at: u64,
}

/// A Squad Leader has his men fire at enemies up to this far away, and is heard this far, in metres.
const FIRES_WITHIN: f32 = 400.0;
const HEARD_WITHIN: f32 = 40.0;
/// How far wrong someone is at most who can't judge distances at all, as a share of the distance.
const MISJUDGES: f32 = 0.5;
/// He says it in steps of so many metres.
const IN_STEPS_OF: i32 = 50;
/// He says it again once the enemy is this much closer or further away, but no sooner than this.
const SOMEWHERE_ELSE: f32 = 75.0;
const CALLS_AGAIN_AFTER: u64 = steps_in(15);

/// What happened to a soldier on a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SoldierNews {
    Sent(JobKind),
    Done(JobKind),
    Dodged(JobKind),
    Wandered,
    Ran,
    /// Told to fire at an enemy who is about so many metres away.
    ToldToFire(i32),
}

/// What a Squad Leader who judges distances this well, from 0 to 1, says about an enemy so far away.
fn calls_out(metres: f32, judges: f32, random: &mut SeededRandom) -> i32 {
    let wrong_by = MISJUDGES * (1.0 - judges) * random.between(-1.0, 1.0);
    let steps = (metres * (1.0 + wrong_by) / IN_STEPS_OF as f32).round() as i32;
    steps.max(1) * IN_STEPS_OF
}

/// The chance that a job falls to the player rather than to another man. Those in bad standing get them.
pub(crate) fn is_picked(standing: i32) -> f32 {
    1.0 - 0.9 * standing as f32 / MOST as f32
}

/// When someone has to be back who sets out from here now.
fn has_until(now: u64, from: Spot, to: Spot) -> u64 {
    let there_and_back = 2.0 * from.distance(to);
    now + (there_and_back / pace(HAS_TO_GO)) as u64 + TIME_TO_SET_OUT
}

impl SoldierPost {
    pub(crate) fn new(relations: Relations, now: u64, random: &mut SeededRandom) -> Self {
        Self {
            relations,
            job: None,
            next_job_at: now + random.pick(JOB_EVERY),
            away_since: None,
            is_missed: false,
            day: SoldierDay::default(),
            called: None,
            verdict: None,
        }
    }

    /// The player is him again, on the same day. Nobody has missed him meanwhile, and a hunt goes on after
    /// whichever tank is nearest by now, with the time that it takes to get there.
    pub(crate) fn goes_on(mut self, battle: &mut Battle, now: u64) -> Self {
        (self.away_since, self.is_missed, self.verdict) = (None, false, None);
        if let Some(job) = &mut self.job {
            let player = battle.player();
            job.charges = player.charges;
            if job.kind == JobKind::HuntTank {
                job.to = battle.tank_near(player.spot).unwrap_or(job.to);
                job.due_at = job.due_at.max(has_until(now, player.spot, job.to));
            }
        }
        battle.player_is_on_a_job(self.job.is_some());
        self
    }

    pub fn job(&self) -> Option<&Job> {
        self.job.as_ref()
    }

    pub fn day(&self) -> SoldierDay {
        self.day
    }

    /// How far away the enemy is, as the Squad Leader has called it out, while he sees one.
    pub fn told_to_fire_at(&self) -> Option<i32> {
        self.called.map(|call| call.metres)
    }

    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        if let Some(job) = &mut self.job {
            job.to = from.moved(job.to, to);
        }
    }

    /// What the Squad Leader thinks of them now, with what they have done today.
    pub fn standing(&self) -> i32 {
        let SoldierDay {
            done,
            dodged,
            wandered,
            accidents,
            ran,
            murdered,
        } = self.day;
        let times = |many: usize, each: i32| many.min(MOST as usize) as i32 * each;
        let did = times(done, DOES_A_JOB)
            + times(dodged, DODGES_A_JOB)
            + times(wandered, WANDERS)
            + times(accidents, HITS_AN_OWN_MAN)
            + if ran { RUNS } else { 0 }
            + if murdered { MURDERS } else { 0 };
        (self.relations.standing + did).clamp(0, MOST)
    }

    pub(crate) fn step(
        &mut self,
        battle: &mut Battle,
        now: u64,
        random: &mut SeededRandom,
    ) -> Vec<SoldierNews> {
        let mut news = Vec::new();
        if battle.player().fallen {
            self.ends_the_job(battle);
            return news;
        }
        if battle.player().halted_at.is_some() && !self.day.ran {
            self.day.ran = true;
            self.ends_the_job(battle);
            news.push(SoldierNews::Ran);
        }
        self.goes_on_the_job(battle, now, &mut news);
        self.is_missed_by_the_squad(battle, now, &mut news);
        self.is_told_to_fire(battle, now, random, &mut news);
        let is_a_fight = battle.attack_underway();
        if is_a_fight {
            self.next_job_at = self.next_job_at.min(now + JOB_EVERY.end());
        }
        if now >= self.next_job_at {
            let every = if is_a_fight {
                JOB_EVERY
            } else {
                QUIET_JOB_EVERY
            };
            self.next_job_at = now + random.pick(every);
            self.may_be_sent(battle, now, random, &mut news);
        }
        news
    }

    /// The others have seen him hit a man of his own side.
    pub(crate) fn has_hit_an_own_man(&mut self, what: OwnMan) {
        match what {
            OwnMan::Accident => self.day.accidents += 1,
            OwnMan::Murder => self.day.murdered = true,
        }
    }

    fn goes_on_the_job(&mut self, battle: &mut Battle, now: u64, news: &mut Vec<SoldierNews>) {
        let Some(mut job) = self.job else {
            return;
        };
        let player = battle.player();
        let (at, charges) = (player.spot, player.charges);
        let is_done = match job.kind {
            JobKind::HuntTank => {
                let has_thrown = charges < job.charges;
                job.charges = charges;
                match battle.tank_from(job.to) {
                    Some(tank) => job.to = tank,
                    // Someone else has stopped it, so there is nothing left to do.
                    None if !has_thrown => {
                        self.ends_the_job(battle);
                        return;
                    }
                    None => {}
                }
                has_thrown
            }
            JobKind::CarryWord | JobKind::FetchRounds => {
                if !job.is_there {
                    job.to = job.kind.place(battle).unwrap_or(job.to);
                    job.is_there = at.distance(job.to) <= THERE_WITHIN;
                }
                let squad = battle.others_of_the_players_squad();
                if job.is_there {
                    job.to = squad.unwrap_or(at);
                }
                job.is_there && at.distance(job.to) <= BACK_WITHIN
            }
        };
        if is_done {
            if job.kind == JobKind::FetchRounds {
                battle.squad_fills_its_pockets();
            }
            self.day.done += 1;
            self.ends_the_job(battle);
            news.push(SoldierNews::Done(job.kind));
        } else if now >= job.due_at {
            self.day.dodged += 1;
            self.ends_the_job(battle);
            news.push(SoldierNews::Dodged(job.kind));
        } else {
            self.job = Some(job);
        }
    }

    /// The Squad Leader has his men fire at an enemy, and calls out how far away he thinks they are. He does
    /// it again once they are somewhere else.
    fn is_told_to_fire(
        &mut self,
        battle: &Battle,
        now: u64,
        random: &mut SeededRandom,
        news: &mut Vec<SoldierNews>,
    ) {
        let Some((metres, judges)) = battle.squad_leader_fires_at() else {
            self.called = None;
            return;
        };
        let is_news = |call: Call| {
            now >= call.at + CALLS_AGAIN_AFTER && (metres - call.was).abs() >= SOMEWHERE_ELSE
        };
        if !self.called.is_none_or(is_news) {
            return;
        }
        let said = calls_out(metres, judges, random);
        self.called = Some(Call {
            metres: said,
            was: metres,
            at: now,
        });
        news.push(SoldierNews::ToldToFire(said));
    }

    fn is_missed_by_the_squad(&mut self, battle: &Battle, now: u64, news: &mut Vec<SoldierNews>) {
        let player = battle.player();
        let squad = battle.others_of_the_players_squad();
        let is_away = self.job.is_none()
            && player.halted_at.is_none()
            && squad.is_some_and(|it| it.distance(player.spot) > WANDERS_FROM);
        if !is_away {
            (self.away_since, self.is_missed) = (None, false);
            return;
        }
        let since = *self.away_since.get_or_insert(now);
        if now >= since + WANDERS_AFTER && !self.is_missed {
            self.is_missed = true;
            self.day.wandered += 1;
            news.push(SoldierNews::Wandered);
        }
    }

    /// The Squad Leader may have a job for them. A man in good standing is only sent while it is quiet.
    fn may_be_sent(
        &mut self,
        battle: &mut Battle,
        now: u64,
        random: &mut SeededRandom,
        news: &mut Vec<SoldierNews>,
    ) {
        let standing = self.standing();
        let has_a_leader = battle
            .players_squad()
            .and_then(|squad| battle.squad_leader(squad))
            .is_some();
        let is_told_to_stop = battle.player().halted_at.is_some();
        if self.job.is_some()
            || is_told_to_stop
            || !has_a_leader
            || !random.chance(is_picked(standing))
        {
            return;
        }
        let player = battle.player();
        let (at, charges) = (player.spot, player.charges);
        let tank = battle
            .tank_near(at)
            .filter(|tank| tank.distance(at) <= SENDS_AFTER_A_TANK_WITHIN && charges > 0);
        let kind = if tank.is_some() {
            JobKind::HuntTank
        } else if battle.attack_underway() && standing >= LOW {
            return;
        } else if random.chance(0.5) {
            JobKind::CarryWord
        } else {
            JobKind::FetchRounds
        };
        let Some(to) = tank.or_else(|| kind.place(battle)) else {
            return;
        };
        self.job = Some(Job {
            kind,
            to,
            due_at: has_until(now, at, to),
            is_there: false,
            charges,
        });
        battle.player_is_on_a_job(true);
        news.push(SoldierNews::Sent(kind));
    }

    fn ends_the_job(&mut self, battle: &mut Battle) {
        self.job = None;
        battle.player_is_on_a_job(false);
    }

    /// The day is over. Only a day with a fault is punished, and only in bad standing. Whoever ran or
    /// murdered someone may then be executed for it.
    pub(crate) fn is_judged(&mut self, random: &mut SeededRandom) -> Verdict {
        let clean = self.roll_call().deed == Deed::Obeyed;
        let bonus = if clean { STAYED_AND_OBEYED } else { 0 };
        let after = (self.standing() + bonus).clamp(0, MOST);
        let punishment = if clean || after >= LOW {
            None
        } else if (self.day.ran || self.day.murdered)
            && random.chance((LOW - after) as f32 / LOW as f32)
        {
            Some(Punishment::Execution)
        } else {
            Some(Punishment::Warning)
        };
        let verdict = Verdict {
            standing: after - self.relations.standing,
            trust: 0,
            punishment,
        };
        self.verdict = Some(verdict);
        verdict
    }

    pub(crate) fn roll_call(&self) -> RollCall {
        let deed = if self.day.murdered {
            Deed::Murdered
        } else if self.day.ran {
            Deed::Ran
        } else if self.day.wandered > 0 || self.day.dodged > 0 {
            Deed::Wandered
        } else {
            Deed::Obeyed
        };
        RollCall {
            deed,
            reason_served: deed == Deed::Obeyed,
            lies: 0,
            ignored_demands: 0,
        }
    }
}

impl JobKind {
    /// Where it takes a man now.
    fn place(self, battle: &Battle) -> Option<Spot> {
        let leader = battle.leader();
        match self {
            Self::CarryWord => (!leader.fallen).then_some(leader.spot),
            Self::FetchRounds => Some(Spot::new(leader.spot.x, leader.spot.z + ROUNDS_BEHIND)),
            Self::HuntTank => battle.tank_near(leader.spot),
        }
    }
}

/// What the Squad Leader wants of the player now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duty {
    pub job: Option<Job>,
    /// What the Squad Leader thinks of them now, with what they have done today.
    pub standing: i32,
    /// What the squad has been told.
    pub task: SquadTask,
    pub keeps_down: bool,
    pub holds_fire: bool,
    /// How far away the enemy is at whom they should fire, as the Squad Leader judges it, in metres.
    pub fires_at: Option<i32>,
}

impl Battle {
    /// Where the others of this man's squad are who stay with it.
    pub(crate) fn others_of(&self, squad: usize, index: usize) -> Option<Spot> {
        let others = self.men_of(squad).filter(|other| *other != index);
        let others = others.map(|other| &self.fighters[other]);
        let others = others.filter(|it| !it.fallen && !it.flees && !it.by_hand);
        let (x, z, men) = others.fold((0.0, 0.0, 0), |(x, z, men), it| {
            (x + it.spot.x, z + it.spot.z, men + 1)
        });
        (men > 0).then(|| Spot::new(x / men as f32, z / men as f32))
    }

    pub(crate) fn others_of_the_players_squad(&self) -> Option<Spot> {
        self.others_of(self.players_squad()?, self.player_index())
    }

    /// How far away the enemy is at whom the player's Squad Leader has them fire, if he sees one and is close
    /// enough to be heard, and how well he judges it.
    fn squad_leader_fires_at(&self) -> Option<(f32, f32)> {
        let squad = self.players_squad()?;
        let leader = self.fighters[self.squad_leader(squad)?];
        let is_heard = leader.spot.distance(self.player().spot) <= HEARD_WITHIN;
        if self.holds_fire[squad] || self.down[squad] || !is_heard {
            return None;
        }
        let own = self.nearest_enemy(leader.role, self.eyes_of(&leader));
        let own = own.map(|enemy| self.fighters[enemy].spot.distance(leader.spot));
        let stranger = self.nearest_stranger(false, self.eyes_of(&leader), |_| true);
        let nearest = own.into_iter().chain(stranger.map(|(_, away)| away));
        let nearest = nearest.min_by(f32::total_cmp)?;
        (nearest <= FIRES_WITHIN).then(|| (nearest, leader.judges_distances()))
    }

    /// The tank that still runs nearest to this place.
    pub(crate) fn tank_near(&self, spot: Spot) -> Option<Spot> {
        let tanks = self.tanks_left().map(|tank| tank.spot);
        tanks.min_by(|a, b| a.distance(spot).total_cmp(&b.distance(spot)))
    }

    /// Where the tank is now that was here a step ago, if it still runs.
    fn tank_from(&self, spot: Spot) -> Option<Spot> {
        self.tank_near(spot)
            .filter(|now| now.distance(spot) <= 2.0 * DRIVE)
    }

    pub(crate) fn player_is_on_a_job(&mut self, is_on_one: bool) {
        let player = self.player_index();
        self.fighters[player].on_a_job = is_on_one;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::{PLATOON, Role};
    use crate::morale::Morale;
    use crate::nerves::Nerves;
    use crate::tank::{Tank, TankState};

    const SQUAD: usize = 1;
    const HERE: Spot = Spot { x: 0.0, z: 100.0 };

    /// A platoon whose men all stand at one place, with the player a soldier of one squad.
    fn platoon() -> impl Strategy<Value = Battle> {
        (any::<u64>(), any::<prop::sample::Index>()).prop_map(|(seed, which)| {
            let usual = Morale::usual(100, 1.0);
            let nerves = Nerves::new(usual, 0);
            let random = &mut SeededRandom::new(seed);
            let mut battle = Battle::in_the_sector(PLATOON, usual, nerves, random);
            for man in &mut battle.fighters {
                (man.spot, man.was) = (HERE, HERE);
            }
            let men = 0..battle.men_of(SQUAD).count();
            let free: Vec<usize> = men
                .filter(|it| battle.can_be_a_soldier(SQUAD, *it))
                .collect();
            battle.is_a_soldier(SQUAD, free[which.index(free.len())], None);
            battle
        })
    }

    fn of_standing(standing: i32, seed: u64) -> SoldierPost {
        let relations = Relations {
            standing,
            ..Relations::new(seed)
        };
        SoldierPost::new(relations, 0, &mut SeededRandom::new(seed))
    }

    fn player(battle: &mut Battle) -> &mut crate::Fighter {
        let index = battle.player_index();
        &mut battle.fighters[index]
    }

    fn moves_to(battle: &mut Battle, spot: Spot) {
        player(battle).spot = spot;
    }

    fn away(metres: f32) -> Spot {
        Spot::new(HERE.x + metres, HERE.z)
    }

    /// The Squad Leader looks for someone to send now.
    fn looks_for_a_man(post: &mut SoldierPost, battle: &mut Battle, seed: u64) -> Vec<SoldierNews> {
        let mut news = Vec::new();
        post.may_be_sent(battle, 0, &mut SeededRandom::new(seed), &mut news);
        news
    }

    fn step(post: &mut SoldierPost, battle: &mut Battle, now: u64) -> Vec<SoldierNews> {
        post.next_job_at = u64::MAX;
        post.step(battle, now, &mut SeededRandom::new(now))
    }

    fn sent_on(battle: &mut Battle, seed: u64) -> SoldierPost {
        let mut post = of_standing(0, seed);
        assert_eq!(looks_for_a_man(&mut post, battle, seed).len(), 1);
        post
    }

    proptest! {
        #[test]
        fn the_worse_his_standing_the_more_jobs_fall_to_him(
            battle in platoon(),
            (lower, higher) in (0..=MOST, 0..=MOST).prop_map(|(a, b)| (a.min(b), a.max(b))),
            seed in any::<u64>(),
        ) {
            let is_sent = |standing| {
                let mut battle = battle.clone();
                !looks_for_a_man(&mut of_standing(standing, 0), &mut battle, seed).is_empty()
            };
            prop_assert!(!is_sent(higher) || is_sent(lower));
            prop_assert!(is_sent(0));
        }

        #[test]
        fn jobs_come_less_often_in_a_quiet_hour_and_soon_again_once_the_enemy_comes(
            mut battle in platoon(),
            standing in 0..=MOST,
            seed in any::<u64>(),
        ) {
            let looks_again_after = |battle: &mut Battle| {
                let mut post = of_standing(standing, 0);
                let now = post.next_job_at;
                post.step(battle, now, &mut SeededRandom::new(seed));
                (post.next_job_at - now, post, now)
            };
            let (quiet, mut post, now) = looks_again_after(&mut battle.clone());
            battle.wave_fighting = true;
            let (fighting, ..) = looks_again_after(&mut battle);
            prop_assert!(quiet > fighting);
            post.step(&mut battle, now + 1, &mut SeededRandom::new(seed));
            prop_assert!(post.next_job_at - now < quiet);
        }

        #[test]
        fn in_a_fight_only_a_man_in_bad_standing_is_sent_and_after_a_tank_if_one_is_near(
            mut battle in platoon(),
            standing in 0..=MOST,
            has_a_tank in any::<bool>(),
            seed in any::<u64>(),
        ) {
            battle.wave_fighting = true;
            if has_a_tank {
                let mut tank = Tank::new(0.0, 0);
                tank.spot = Spot::new(0.0, HERE.z - 50.0);
                battle.tanks.push(tank);
            }
            let mut post = of_standing(standing, 0);
            let news = looks_for_a_man(&mut post, &mut battle, seed);
            if has_a_tank {
                prop_assert!(news.iter().all(|it| *it == SoldierNews::Sent(JobKind::HuntTank)));
            } else {
                prop_assert!(standing < LOW || news.is_empty());
            }
            prop_assert_eq!(player(&mut battle).on_a_job, !news.is_empty());
        }

        #[test]
        fn a_job_counts_once_he_has_been_there_and_back_and_against_him_once_it_is_late(
            mut battle in platoon(),
            seed in any::<u64>(),
            goes in any::<bool>(),
            standing in 0..=MOST,
        ) {
            let leader = Spot::new(HERE.x + 30.0, HERE.z);
            battle.fighters[0].spot = leader;
            let mut post = sent_on(&mut battle, seed);
            post.relations.standing = standing;
            let job = *post.job().unwrap();
            let before = post.standing();
            prop_assert!(step(&mut post, &mut battle, 1).is_empty());
            if goes {
                moves_to(&mut battle, job.to);
                prop_assert!(step(&mut post, &mut battle, 2).is_empty());
                // The way back is what is left of it.
                prop_assert!(post.job().unwrap().to.distance(HERE) < 0.1);
                moves_to(&mut battle, HERE);
                prop_assert_eq!(step(&mut post, &mut battle, 3), [SoldierNews::Done(job.kind)]);
                prop_assert!(post.standing() > before || before == MOST);
            } else {
                prop_assert_eq!(step(&mut post, &mut battle, job.due_at), [SoldierNews::Dodged(job.kind)]);
                prop_assert!(post.standing() < before || before == 0);
            }
            prop_assert_eq!((post.day().done, post.day().dodged), (usize::from(goes), usize::from(!goes)));
            prop_assert!(post.job().is_none() && !player(&mut battle).on_a_job);
        }

        #[test]
        fn a_hunt_counts_only_if_he_threw_a_charge_himself(
            mut battle in platoon(),
            standing in 0..=MOST,
            throws in any::<bool>(),
            picks_up in 0..4_u32,
            is_wrecked in any::<bool>(),
            seed in any::<u64>(),
        ) {
            let mut tank = Tank::new(0.0, 0);
            tank.spot = Spot::new(0.0, HERE.z - 50.0);
            battle.tanks.push(tank);
            let mut post = sent_on(&mut battle, seed);
            post.relations.standing = standing;
            // What he picks up on the way doesn't hide that he has thrown one.
            player(&mut battle).charges += picks_up;
            prop_assert!(step(&mut post, &mut battle, 1).is_empty());
            if throws {
                player(&mut battle).charges -= 1;
            }
            if is_wrecked {
                battle.tanks.clear();
            }
            let news = step(&mut post, &mut battle, 2);
            let done = if throws { vec![SoldierNews::Done(JobKind::HuntTank)] } else { vec![] };
            prop_assert_eq!(news, done);
            prop_assert_eq!(post.day().done, usize::from(throws));
            prop_assert_eq!(post.day().dodged, 0);
            prop_assert_eq!(post.job().is_some(), !throws && !is_wrecked);
            prop_assert_eq!(player(&mut battle).on_a_job, post.job().is_some());
        }

        #[test]
        fn a_hunt_stays_with_its_tank_and_ends_with_it(
            mut battle in platoon(),
            seed in any::<u64>(),
            other in (-60.0..60.0_f32, 5.0..40.0_f32).prop_map(|(x, z)| Spot::new(x, HERE.z - 50.0 - z)),
            drives in 1..200_u64,
            is_wrecked in any::<bool>(),
        ) {
            let mut tank = Tank::new(0.0, 0);
            tank.spot = Spot::new(0.0, HERE.z - 50.0);
            battle.tanks.push(tank);
            let mut post = sent_on(&mut battle, seed);
            // Another one that comes closer to him than the one he was sent after.
            tank.spot = other;
            battle.tanks.push(tank);
            for now in 1..=drives {
                battle.tanks[0].spot.x += DRIVE;
                battle.tanks[1].spot.z += DRIVE;
                prop_assume!(battle.tanks[0].spot.distance(battle.tanks[1].spot) > 3.0);
                prop_assert!(step(&mut post, &mut battle, now).is_empty());
                prop_assert_eq!(post.job().unwrap().to, battle.tanks[0].spot);
            }
            if is_wrecked {
                battle.tanks[0].state = TankState::Destroyed;
            }
            prop_assert!(step(&mut post, &mut battle, drives + 1).is_empty());
            prop_assert_eq!(post.job().is_some(), !is_wrecked);
        }

        #[test]
        fn a_job_counts_even_if_nobody_is_left_to_come_back_to(
            mut battle in platoon(),
            seed in any::<u64>(),
        ) {
            let mut post = sent_on(&mut battle, seed);
            let job = *post.job().unwrap();
            let me = battle.player_index();
            let others: Vec<usize> = battle.men_of(SQUAD).filter(|it| *it != me).collect();
            for other in others {
                battle.fighters[other].fallen = true;
            }
            moves_to(&mut battle, away(60.0));
            prop_assert!(step(&mut post, &mut battle, 1).is_empty());
            moves_to(&mut battle, job.to);
            prop_assert_eq!(step(&mut post, &mut battle, 2), [SoldierNews::Done(job.kind)]);
        }

        #[test]
        fn rounds_that_he_fetches_fill_his_squads_pockets(
            mut battle in platoon(),
            seed in any::<u64>(),
        ) {
            let mut post = sent_on(&mut battle, seed);
            let job = *post.job().unwrap();
            prop_assume!(job.kind == JobKind::FetchRounds);
            for man in &mut battle.fighters {
                man.kit.is_down_to(0.0);
            }
            moves_to(&mut battle, job.to);
            step(&mut post, &mut battle, 1);
            moves_to(&mut battle, HERE);
            step(&mut post, &mut battle, 2);
            for man in &battle.fighters {
                let is_his_squad = man.role == Role::Finn(SQUAD);
                prop_assert_eq!(man.kit.lacks() == 0, is_his_squad);
            }
        }

        #[test]
        fn going_far_from_the_squad_for_long_counts_once(
            mut battle in platoon(),
            metres in 0.0..90.0_f32,
            gone in 0..3 * WANDERS_AFTER,
        ) {
            prop_assume!((metres - WANDERS_FROM).abs() > 0.1);
            let mut post = of_standing(50, 0);
            moves_to(&mut battle, away(metres));
            let mut news = step(&mut post, &mut battle, 0);
            news.extend(step(&mut post, &mut battle, gone));
            news.extend(step(&mut post, &mut battle, gone + 3 * WANDERS_AFTER));
            let is_away = metres > WANDERS_FROM;
            let told = if is_away { vec![SoldierNews::Wandered] } else { vec![] };
            prop_assert_eq!(news, told);
            prop_assert_eq!(post.standing() < 50, is_away);
        }

        #[test]
        fn coming_back_in_time_is_not_wandering(
            mut battle in platoon(),
            metres in 41.0..90.0_f32,
            gone in 1..WANDERS_AFTER,
        ) {
            let mut post = of_standing(50, 0);
            for (now, spot) in [(0, away(metres)), (gone, HERE), (WANDERS_AFTER, away(metres))] {
                moves_to(&mut battle, spot);
                prop_assert!(step(&mut post, &mut battle, now).is_empty());
            }
        }

        #[test]
        fn running_from_the_enemy_costs_the_most_and_ends_the_job(
            mut battle in platoon(),
            standing in 0..=MOST,
            seed in any::<u64>(),
        ) {
            let mut post = sent_on(&mut battle, seed);
            post.relations.standing = standing;
            player(&mut battle).halted_at = Some(0);
            prop_assert_eq!(step(&mut post, &mut battle, 1), [SoldierNews::Ran]);
            // Nobody sends him on a job while he is told to stop.
            for now in 2..30 {
                post.next_job_at = now;
                let news = post.step(&mut battle, now, &mut SeededRandom::new(seed ^ now));
                prop_assert!(news.is_empty());
            }
            prop_assert!(post.job().is_none() && !player(&mut battle).on_a_job);
            prop_assert_eq!(post.standing(), (standing + RUNS).max(0));
        }

        #[test]
        fn the_night_ends_differently_for_whoever_obeyed_wandered_or_ran(
            (lower, higher) in (0..=MOST, 0..=MOST).prop_map(|(a, b)| (a.min(b), a.max(b))),
            seed in any::<u64>(),
        ) {
            let judged = |standing, wandered, ran| {
                let mut post = of_standing(standing, 0);
                (post.day.wandered, post.day.ran) = (wandered, ran);
                let verdict = post.is_judged(&mut SeededRandom::new(seed));
                (verdict, post.roll_call().deed, standing + verdict.standing)
            };
            let (obeyed, wandered, ran) = (
                judged(higher, 0, false),
                judged(higher, 1, false),
                judged(higher, 0, true),
            );
            prop_assert_eq!((obeyed.1, wandered.1, ran.1), (Deed::Obeyed, Deed::Wandered, Deed::Ran));
            prop_assert!(obeyed.2 >= wandered.2 && wandered.2 >= ran.2);
            prop_assert!(obeyed.0.standing > 0 || higher == MOST);
            let executed = |verdict: Verdict| verdict.punishment == Some(Punishment::Execution);
            // A day without fault is never punished, and one with fault only in bad standing.
            prop_assert!(obeyed.0.punishment.is_none());
            prop_assert_eq!(wandered.0.punishment.is_some(), wandered.2 < LOW);
            // Only a runaway in bad standing can be executed, and the worse it is the likelier.
            prop_assert!(!executed(obeyed.0) && !executed(wandered.0));
            prop_assert!(!executed(ran.0) || ran.2 < LOW);
            prop_assert!(!executed(ran.0) || executed(judged(lower, 0, true).0));
            prop_assert!(executed(judged(0, 0, true).0));
        }

        #[test]
        fn the_better_a_squad_leader_judges_the_closer_he_comes(
            metres in 100.0..FIRES_WITHIN,
            (worse, better) in (0.0..=1.0_f32, 0.0..=1.0_f32).prop_map(|(a, b)| (a.min(b), a.max(b))),
            seed in any::<u64>(),
        ) {
            let rounding = IN_STEPS_OF as f32 / 2.0 + 0.1;
            let wrong_by = |judges| {
                let said = calls_out(metres, judges, &mut SeededRandom::new(seed));
                prop_assert!(said > 0 && said % IN_STEPS_OF == 0);
                Ok((said as f32 - metres).abs())
            };
            prop_assert!(wrong_by(1.0)? <= rounding);
            prop_assert!(wrong_by(better)? <= wrong_by(worse)? + 2.0 * rounding);
            prop_assert!(wrong_by(worse)? <= metres * MISJUDGES * (1.0 - worse) + rounding);
            // Someone who can't judge at all is sometimes far off.
            let said = (0..200).map(|seed| calls_out(metres, 0.0, &mut SeededRandom::new(seed)));
            prop_assert!(said.into_iter().any(|it| (it as f32 - metres).abs() > metres * 0.2 - rounding));
        }

        #[test]
        fn he_calls_out_only_while_they_fire_at_someone_and_he_is_heard(
            battle in platoon(),
            metres in 50.0..600.0_f32,
            leader_stands in 0.0..80.0_f32,
            (holds_fire, keeps_down, comes_closer) in any::<(bool, bool, bool)>(),
        ) {
            prop_assume!((metres - FIRES_WITHIN).abs() > 1.0 && (leader_stands - HEARD_WITHIN).abs() > 1.0);
            let calls = |battle: &Battle, post: &mut SoldierPost, now| {
                let news = post.step(&mut battle.clone(), now, &mut SeededRandom::new(now));
                news.iter().filter(|it| matches!(it, SoldierNews::ToldToFire(_))).count()
            };
            let mut post = of_standing(MOST, 0);
            post.next_job_at = u64::MAX;
            let mut battle = battle;
            let leader = battle.squad_leader(SQUAD).expect("he has just come");
            battle.fighters[leader].spot = away(leader_stands);
            // Nobody is there yet.
            prop_assert_eq!(calls(&battle, &mut post, 0), 0);
            let there = |metres| Spot::new(away(leader_stands).x, HERE.z - metres);
            battle.fighters.push(crate::Fighter::new(Role::Soviet(0), there(metres), 0));
            (battle.holds_fire[SQUAD], battle.down[SQUAD]) = (holds_fire, keeps_down);
            let fires = metres < FIRES_WITHIN && leader_stands < HEARD_WITHIN && !holds_fire && !keeps_down;
            prop_assert_eq!(calls(&battle, &mut post, 1), usize::from(fires));
            prop_assert_eq!(post.told_to_fire_at().is_some(), fires);
            // He says it again only once it isn't true any more, and not at once.
            let enemy = battle.fighters.len() - 1;
            let moved = if comes_closer { SOMEWHERE_ELSE + 1.0 } else { SOMEWHERE_ELSE / 2.0 };
            battle.fighters[enemy].spot = there((metres - moved).abs());
            prop_assume!(metres > 2.0 * SOMEWHERE_ELSE);
            if fires {
                prop_assert_eq!(calls(&battle, &mut post, 2), 0);
                let later = 1 + CALLS_AGAIN_AFTER;
                prop_assert_eq!(calls(&battle, &mut post, later), usize::from(comes_closer));
            }
        }

        #[test]
        fn nobody_is_sent_who_has_a_job_already_or_whose_squad_has_no_leader(
            mut battle in platoon(),
            has_a_job in any::<bool>(),
            seed in any::<u64>(),
        ) {
            let mut post = of_standing(0, seed);
            if has_a_job {
                post = sent_on(&mut battle, seed);
            } else {
                let me = battle.player_index();
                let others: Vec<usize> = battle.men_of(SQUAD).filter(|it| *it != me).collect();
                for other in others {
                    battle.fighters[other].fallen = true;
                }
            }
            let before = post.job().copied();
            prop_assert_eq!(before.is_some(), has_a_job);
            prop_assert!(looks_for_a_man(&mut post, &mut battle, seed ^ 1).is_empty());
            prop_assert_eq!(post.job().copied(), before);
        }

        #[test]
        fn a_squad_leader_who_takes_the_squad_again_is_the_same_man_and_a_soldier_isnt_its_leader(
            mut battle in platoon(),
            away in 1..4_usize,
            leads in any::<bool>(),
        ) {
            let men: Vec<usize> = battle.men_of(SQUAD).collect();
            if leads {
                // Those before him ran, and are back when he takes the squad again.
                for man in &men[..away] {
                    battle.fighters[*man].flees = true;
                }
                battle.is_led_in_person(SQUAD, None);
                for man in &men[..away] {
                    battle.fighters[*man].flees = false;
                }
            }
            let before = battle.player_index();
            battle.is_led_in_person(SQUAD, None);
            let same_man = battle.player_index() == before;
            prop_assert_eq!(same_man, leads);
        }

        #[test]
        fn a_soldier_who_was_left_alone_for_long_is_looked_at_soon_once_there_is_a_fight(
            mut battle in platoon(),
            seed in any::<u64>(),
            now in 1..100_000_u64,
            later in 0..200_000_u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            battle.will_be_attacked(now, crate::platoon::Attackers::new(20, 0));
            battle.step(now, random);
            prop_assert!(battle.attack_underway());
            let mut post = of_standing(MOST, seed);
            post.next_job_at = now + 1 + later;
            post.step(&mut battle, now, random);
            prop_assert_eq!(post.next_job_at, now + (1 + later).min(*JOB_EVERY.end()));
        }

        #[test]
        fn rounds_are_always_fetched_from_behind_the_platoon_leader(
            mut battle in platoon(),
            (x, z) in (-60.0..60.0_f32, -60.0..60.0_f32),
        ) {
            battle.fighters[0].spot = Spot::new(x, z);
            let there = JobKind::FetchRounds.place(&battle).unwrap();
            prop_assert_eq!(there.x, x);
            prop_assert!((there.z - z - ROUNDS_BEHIND).abs() < 0.001);
        }

        #[test]
        fn whoever_goes_on_with_a_hunt_has_the_time_to_get_there_and_back(
            mut battle in platoon(),
            seed in any::<u64>(),
            now in 1..100_000_u64,
            (near, far) in (20.0..80.0_f32, 100.0..800.0_f32),
        ) {
            let mut tank = Tank::new(0.0, 0);
            tank.spot = Spot::new(0.0, HERE.z - near);
            battle.tanks.push(tank);
            let before = sent_on(&mut battle, seed);
            prop_assert_eq!(before.job().unwrap().kind, JobKind::HuntTank);
            battle.tanks[0].spot.z = HERE.z - far;
            let after = *before.goes_on(&mut battle, now).job().unwrap();
            prop_assert_eq!(after.to, battle.tanks[0].spot);
            prop_assert!(after.due_at >= before.job().unwrap().due_at);
            let steps = (after.due_at - now) as f32;
            prop_assert!(steps * pace(HAS_TO_GO) >= 2.0 * far);
        }

        #[test]
        fn a_roll_call_finds_no_reason_only_for_a_day_with_a_fault(
            seed in any::<u64>(),
            done in 0..4_usize,
            (dodged, wandered, accidents) in (0..3_usize, 0..3_usize, 0..3_usize),
            (ran, murdered) in any::<(bool, bool)>(),
        ) {
            let mut post = of_standing(50, seed);
            post.day = SoldierDay { done, dodged, wandered, accidents, ran, murdered };
            let RollCall { deed, reason_served, .. } = post.roll_call();
            // An accident costs him Trust, but he hasn't disobeyed.
            let is_clean = dodged + wandered == 0 && !ran && !murdered;
            prop_assert_eq!(reason_served, is_clean);
            prop_assert_eq!(deed == Deed::Obeyed, is_clean);
            prop_assert_eq!(deed == Deed::Murdered, murdered);
            prop_assert_eq!(deed == Deed::Ran, ran && !murdered);
        }

        /// One to three hours in quiet times, and three to eight minutes in a fight.
        #[test]
        fn someone_is_looked_for_at_different_times_but_never_too_soon_or_too_late(
            mut battle in platoon(),
            seed in 0..u64::MAX - 200,
            now in 1..100_000_u64,
            is_a_fight in any::<bool>(),
        ) {
            let random = &mut SeededRandom::new(seed);
            if is_a_fight {
                battle.will_be_attacked(now, crate::platoon::Attackers::new(20, 0));
                battle.step(now, random);
            }
            let mut waits = Vec::new();
            for more in 0..200 {
                let mut post = of_standing(MOST, seed + more);
                post.next_job_at = now;
                post.step(&mut battle, now, random);
                waits.push(post.next_job_at - now);
            }
            let (shortest, longest) = (waits.iter().min().unwrap(), waits.iter().max().unwrap());
            let (from, to) = if is_a_fight { (3 * 60, 8 * 60) } else { (3_600, 3 * 3_600) };
            prop_assert!(*shortest >= steps_in(from) && *longest <= steps_in(to));
            let half = steps_in(to - from) / 2;
            prop_assert!(longest - shortest > half, "{} {}", shortest, longest);
        }
    }
}
