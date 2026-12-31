use serde::{Deserialize, Serialize};

use crate::SeededRandom;
use crate::battle::A_SQUAD;
use crate::day::HOUR;
use crate::skill::{an_attack_teaches, grown, learned};
use crate::tactics::Mastery;

const MOST: f32 = 100.0;
/// It never falls below this for people who defend their own country, so they always come round. Others
/// can lose all of it.
const LEAST_AT_HOME: f32 = 20.0;
const LEAST_ABROAD: f32 = 0.0;
/// Below this, men begin to run. The most Fear lowers it by this much.
const AFRAID_BELOW: f32 = 40.0;
const FEAR_HOLDS_THEM: f32 = 15.0;
/// Men who ran come back from here on.
const CALM_FROM: f32 = 45.0;
/// What it costs to lose everyone at once.
const ALL_LOST: f32 = 100.0;
const EVERY_PIECE_UNDER_SHELLS: f32 = 0.3;
const OVERRUN: f32 = 25.0;
const OTHERS_RUN: f32 = 12.0;
const WON: f32 = 10.0;
/// Nobody sleeps after a raid.
const RAIDED: f32 = 15.0;
const TOOK_A_POINT: f32 = 8.0;
const TOOK_A_MAJOR_POINT: f32 = 20.0;
/// What an hour without a fight gives back. The most Fear halves it.
const RESTS: f32 = 10.0;
/// What five seconds under shells teach.
const SHELLS_TEACH: f32 = 0.001;
/// What a shell that lands close to a man teaches him.
const A_SHELL_TEACHES: f32 = 0.005;

/// In the platoon that the player leads, only those close by see it: a man who falls or runs, a shell
/// that lands, and a tank.
pub(crate) const SEES_WITHIN: f32 = 10.0;
const A_MAN_FALLS: f32 = 12.0;
const A_MAN_IS_GONE: f32 = 6.0;
pub(crate) const FEELS_SHELLS_WITHIN: f32 = 20.0;
const A_SHELL: f32 = 2.0;
pub(crate) const FEARS_TANKS_WITHIN: f32 = 20.0;
/// The part of it that tanks take from men who have only charges against them: this much on average,
/// less from men with nerve and more from others.
const TANKS_FRIGHTEN: f32 = 0.15;
const TANKS_FRIGHTEN_THE_CALM: f32 = 0.1;
const TANKS_FRIGHTEN_THE_NERVOUS: f32 = 0.2;
/// What every second next to their leader gives back, and what it does to men who have run.
const STEADIES: f32 = 0.2;
const RALLIES: f32 = 4.0;
/// A man who isn't calm yet but doesn't think of running is shaken below this.
const STEADY_FROM: f32 = 55.0;

/// The most that the chance of each can be, for every five seconds of a fight.
const A_MAN_RUNS: f32 = 0.12;
/// The same for every second and each man in the platoon that the player leads.
const ONE_OF_THEM_RUNS: f32 = 0.02;
/// How far men in a platoon differ from each other.
const DIFFER: f32 = 10.0;
const A_SQUAD_RUNS: f32 = 0.03;
const A_PLATOON_RUNS: f32 = 0.02;

/// How willing a man or a group is to keep fighting. When it breaks, they run, whatever their Orders
/// are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Morale {
    /// From 0 to 100.
    left: f32,
    /// From 0 to 1.
    experience: f32,
    /// The Skill that keeps it from falling, where 1 is average.
    nerve: f32,
    /// Tanks have frightened them already, and do so again only once they have rested.
    met_tanks: bool,
    /// They fight in a country that isn't theirs.
    abroad: bool,
}

/// How a squad looks to its leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Steady,
    Shaken,
    Breaking,
}

/// Who runs at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Runs {
    Men(usize),
    Everyone,
}

impl Morale {
    /// Men who trust whoever leads them have more of it, and so do men who get what they need.
    pub fn usual(trust: i32, supply: f32) -> Self {
        let trusting = 50.0 + 0.4 * trust as f32;
        Self {
            left: trusting * (0.7 + 0.3 * supply),
            experience: 0.0,
            nerve: 1.0,
            met_tanks: false,
            abroad: false,
        }
    }

    /// The same, for people who fight in a country that isn't theirs.
    pub fn abroad(self) -> Self {
        Self {
            abroad: true,
            ..self
        }
    }

    fn least(self) -> f32 {
        if self.abroad {
            LEAST_ABROAD
        } else {
            LEAST_AT_HOME
        }
    }

    /// The same, under this commander.
    pub fn led_by(self, commander: Mastery) -> Self {
        let left = (self.left + commander.inspires()).clamp(self.least(), MOST);
        Self { left, ..self }
    }

    /// The same, for people with this much nerve.
    pub fn with_nerve(self, nerve: f32) -> Self {
        Self { nerve, ..self }
    }

    /// The same, for people who have been through this much, from 0 to 1.
    pub fn with_experience(self, experience: f32) -> Self {
        Self { experience, ..self }
    }

    pub fn experience(self) -> f32 {
        self.experience
    }

    pub fn left(self) -> f32 {
        self.left
    }

    pub fn falls(&mut self, by: f32) {
        let holds = self.nerve * grown(self.experience);
        self.left = (self.left - by / holds).max(self.least());
    }

    pub fn rises(&mut self, by: f32) {
        self.left = (self.left + by).min(MOST);
    }

    /// Men around them fall.
    pub fn loses(&mut self, fallen: usize, before: usize) {
        if fallen > 0 {
            self.falls(ALL_LOST * fallen as f32 / before as f32);
        }
    }

    pub fn is_shelled(&mut self) {
        self.falls(EVERY_PIECE_UNDER_SHELLS);
        self.learns(SHELLS_TEACH);
    }

    /// Tanks are there, and they have nothing but charges to stop them.
    pub fn meets_tanks(&mut self) {
        if !self.met_tanks {
            let part = TANKS_FRIGHTEN / (self.nerve * grown(self.experience));
            let part = part.clamp(TANKS_FRIGHTEN_THE_CALM, TANKS_FRIGHTEN_THE_NERVOUS);
            self.left = (self.left * (1.0 - part)).max(self.least());
            self.met_tanks = true;
        }
    }

    /// The attack cost this part of them, from 0 to 1.
    pub fn is_overrun(&mut self, losses: f32) {
        self.falls(OVERRUN);
        self.learns(an_attack_teaches(losses));
    }

    pub fn is_raided(&mut self) {
        self.falls(RAIDED);
    }

    pub fn sees_others_run(&mut self) {
        self.falls(OTHERS_RUN);
    }

    /// The attack cost this part of them, from 0 to 1.
    pub fn wins(&mut self, losses: f32) {
        self.rises(WON);
        self.learns(an_attack_teaches(losses));
    }

    pub fn takes_a_point(&mut self, is_major: bool) {
        self.rises(if is_major {
            TOOK_A_MAJOR_POINT
        } else {
            TOOK_A_POINT
        });
    }

    /// They have been through something that teaches a new man this much.
    pub fn learns(&mut self, teaches: f32) {
        self.experience = learned(self.experience, teaches);
    }

    /// A man without experience joins this many others.
    pub fn is_joined(&mut self, others: usize) {
        self.experience *= others as f32 / (others + 1) as f32;
    }

    /// Time without a fight brings back what is usual.
    pub fn rests(&mut self, steps: u64, usual: Self, fear: i32) {
        if self.left < usual.left {
            let hours = steps as f32 / HOUR as f32;
            let calms = RESTS * (1.0 - 0.5 * share(fear));
            self.left = (self.left + calms * hours).min(usual.left);
        } else {
            // Neither joy nor need lasts forever.
            let hours = steps as f32 / HOUR as f32;
            self.left = (self.left - hours).max(usual.left);
        }
        self.met_tanks &= self.left < usual.left;
    }

    pub fn is_calm(self) -> bool {
        self.left >= CALM_FROM
    }

    #[cfg(test)]
    pub(crate) fn broken(mut self) -> Self {
        self.left = 0.0;
        self
    }

    #[cfg(test)]
    pub(crate) fn whole(mut self) -> Self {
        self.left = 100.0;
        self
    }

    /// How much of it they have left, from 0 to 1.
    pub fn part(self) -> f32 {
        self.left / 100.0
    }

    /// How close they are to running, from 0 to 1.
    pub fn fright(self, fear: i32) -> f32 {
        let below = AFRAID_BELOW - FEAR_HOLDS_THEM * share(fear);
        ((below - self.left) / below).clamp(0.0, 1.0)
    }

    /// Who of a platoon runs in these five seconds of a fight, if anyone does. Those whom Fear held
    /// for longer run together.
    pub fn breaks(self, fear: i32, random: &mut SeededRandom) -> Option<Runs> {
        let fright = self.fright(fear);
        let together = 1.0 + 2.0 * share(fear);
        if fright == 0.0 {
            None
        } else if random.chance(A_PLATOON_RUNS * fright * together) {
            Some(Runs::Everyone)
        } else if random.chance(A_SQUAD_RUNS * fright * together) {
            Some(Runs::Men(A_SQUAD))
        } else {
            random.chance(A_MAN_RUNS * fright).then_some(Runs::Men(1))
        }
    }

    pub fn sees(&mut self, fallen: usize, gone: usize, shells: usize) {
        let by =
            A_MAN_FALLS * fallen as f32 + A_MAN_IS_GONE * gone as f32 + A_SHELL * shells as f32;
        self.falls(by);
        self.learns(A_SHELL_TEACHES * shells as f32);
    }

    /// A second next to a leader who stands, and leads this well.
    pub fn is_steadied(&mut self, usual: Self, leading: f32) {
        let more = self.left + STEADIES * leading;
        self.left = self.left.max(more.min(usual.left));
    }

    /// A second next to a leader who has come after him, and leads this well.
    pub fn is_rallied(&mut self, leading: f32) {
        self.rises(RALLIES * leading);
    }

    /// What a squad with this much of it looks like to its leader.
    pub fn mood(self, fear: i32) -> Mood {
        if self.fright(fear) > 0.0 {
            Mood::Breaking
        } else if self.left < STEADY_FROM {
            Mood::Shaken
        } else {
            Mood::Steady
        }
    }

    /// What several men have on average.
    pub fn of_all(men: impl Iterator<Item = Self>) -> Option<Self> {
        let men: Vec<Self> = men.collect();
        let mean = |of: fn(&Self) -> f32| men.iter().map(of).sum::<f32>() / men.len() as f32;
        (!men.is_empty()).then(|| Self {
            left: mean(|man| man.left),
            experience: mean(|man| man.experience),
            nerve: mean(|man| man.nerve),
            met_tanks: 2 * men.iter().filter(|man| man.met_tanks).count() > men.len(),
            abroad: men[0].abroad,
        })
    }

    /// One man out of many who have this much on average.
    pub fn of_one(self, random: &mut SeededRandom) -> Self {
        Self {
            left: (self.left + random.between(-DIFFER, DIFFER)).clamp(self.least(), MOST),
            ..self
        }
    }

    /// How well someone aims with these nerves, from a half to 1.
    pub fn steadiness(self) -> f32 {
        0.5 + 0.5 * (self.left / STEADY_FROM).min(1.0)
    }

    /// Whether a man runs in this second.
    pub fn a_man_runs(self, fear: i32, random: &mut SeededRandom) -> bool {
        let fright = self.fright(fear);
        fright > 0.0 && random.chance(ONE_OF_THEM_RUNS * fright)
    }
}

fn share(fear: i32) -> f32 {
    fear as f32 / MOST
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Someone new, with average nerve, at home, whom no tank has frightened.
    const NEW: Morale = Morale {
        left: MOST,
        experience: 0.0,
        nerve: 1.0,
        met_tanks: false,
        abroad: false,
    };
    /// More than rounding can ever make of it.
    const A_LITTLE: f32 = 0.001;

    fn near(one: f32, other: f32) -> bool {
        (one - other).abs() < A_LITTLE
    }

    /// Any part from 0 to 1, with both ends, but none so close to 1 that rounding hides a step up to it.
    fn part() -> impl Strategy<Value = f32> {
        prop_oneof![1 => Just(0.0), 1 => Just(1.0), 6 => 0.0..=0.999_f32]
    }

    /// Any Fear, Trust or other number from 0 to 100, with both ends.
    fn percent() -> impl Strategy<Value = i32> {
        prop_oneof![1 => Just(0), 1 => Just(100), 6 => 0..=100]
    }

    /// Two parts that clearly differ, the smaller one first.
    fn less_and_more() -> impl Strategy<Value = (f32, f32)> {
        (0.0..0.9_f32).prop_flat_map(|less| (Just(less), less + 0.1..=1.0))
    }

    /// Anyone at all, also with exactly as much left as the rules draw a line at.
    fn anyone() -> impl Strategy<Value = Morale> {
        let lines = [
            0.0,
            LEAST_AT_HOME,
            AFRAID_BELOW - FEAR_HOLDS_THEM,
            AFRAID_BELOW,
            CALM_FROM,
            STEADY_FROM,
            MOST,
        ];
        // In hundredths, so that nobody is closer to a line than rounding can tell.
        let anything = (0..=10_000).prop_map(|hundredths| hundredths as f32 / 100.0);
        let left = prop_oneof![1 => prop::sample::select(lines.to_vec()), 4 => anything];
        (left, part(), 0.8..=1.2_f32, any::<(bool, bool)>()).prop_map(
            |(left, experience, nerve, (met_tanks, abroad))| {
                let mut it = Morale {
                    left,
                    experience,
                    nerve,
                    met_tanks,
                    abroad,
                };
                it.left = it.left.max(it.least());
                it
            },
        )
    }

    /// Anything that can happen to them.
    #[derive(Clone, Copy, Debug)]
    enum Event {
        Loses(usize, usize),
        Shelled,
        MeetsTanks,
        Overrun(f32),
        Raided,
        SeesOthersRun,
        Sees(usize, usize, usize),
        Wins(f32),
        TakesAPoint(bool),
        Rallied(f32),
        Steadied(f32),
        Rests(u64, i32),
    }

    impl Event {
        fn happens_to(self, it: &mut Morale, usual: Morale) {
            match self {
                Self::Loses(fallen, before) => it.loses(fallen, before),
                Self::Shelled => it.is_shelled(),
                Self::MeetsTanks => it.meets_tanks(),
                Self::Overrun(losses) => it.is_overrun(losses),
                Self::Raided => it.is_raided(),
                Self::SeesOthersRun => it.sees_others_run(),
                Self::Sees(fallen, gone, shells) => it.sees(fallen, gone, shells),
                Self::Wins(losses) => it.wins(losses),
                Self::TakesAPoint(is_major) => it.takes_a_point(is_major),
                Self::Rallied(leading) => it.is_rallied(leading),
                Self::Steadied(leading) => it.is_steadied(usual, leading),
                Self::Rests(steps, fear) => it.rests(steps, usual, fear),
            }
        }
    }

    /// So many of them fall, and so many there were. Sometimes that is nobody.
    fn losses() -> impl Strategy<Value = (usize, usize)> {
        let some = (1..60_usize).prop_flat_map(|before| (0..=before, Just(before)));
        prop_oneof![1 => Just((0, 0)), 4 => some]
    }

    /// Any blow, and what it takes from someone who has nothing to soften it.
    fn blow() -> impl Strategy<Value = (Event, f32)> {
        let few = 0..4_usize;
        prop_oneof![
            losses().prop_map(|(fallen, before)| {
                let part = fallen as f32 / before.max(1) as f32;
                (Event::Loses(fallen, before), ALL_LOST * part)
            }),
            Just((Event::Shelled, EVERY_PIECE_UNDER_SHELLS)),
            part().prop_map(|losses| (Event::Overrun(losses), OVERRUN)),
            Just((Event::Raided, RAIDED)),
            Just((Event::SeesOthersRun, OTHERS_RUN)),
            (few.clone(), few.clone(), few).prop_map(|(fallen, gone, shells)| {
                let men = A_MAN_FALLS * fallen as f32 + A_MAN_IS_GONE * gone as f32;
                let all = men + A_SHELL * shells as f32;
                (Event::Sees(fallen, gone, shells), all)
            }),
        ]
    }

    /// Any success, and what it gives.
    fn success() -> impl Strategy<Value = (Event, f32)> {
        prop_oneof![
            part().prop_map(|losses| (Event::Wins(losses), WON)),
            Just((Event::TakesAPoint(false), TOOK_A_POINT)),
            Just((Event::TakesAPoint(true), TOOK_A_MAJOR_POINT)),
            (0.5..=1.5_f32).prop_map(|leading| (Event::Rallied(leading), RALLIES * leading)),
        ]
    }

    fn anything() -> impl Strategy<Value = Event> {
        prop_oneof![
            blow().prop_map(|(event, _)| event),
            success().prop_map(|(event, _)| event),
            Just(Event::MeetsTanks),
            (0.5..=1.5_f32).prop_map(Event::Steadied),
            (0..=24 * HOUR, percent()).prop_map(|(steps, fear)| Event::Rests(steps, fear)),
        ]
    }

    /// The same one, after this.
    fn after(mut it: Morale, change: impl FnOnce(&mut Morale)) -> Morale {
        change(&mut it);
        it
    }

    proptest! {
        #[test]
        fn it_stays_between_what_defenders_keep_and_the_most_whatever_happens(
            start in anyone(),
            usual in anyone(),
            events in prop::collection::vec(anything(), 0..40),
        ) {
            let usual = Morale { left: usual.left.max(start.least()), ..usual };
            let mut it = start;
            for event in events {
                let before = it;
                event.happens_to(&mut it, usual);
                prop_assert!((it.least()..=MOST).contains(&it.left), "{event:?} {it:?}");
                // Nobody forgets what they have been through, or changes who they are.
                prop_assert!((before.experience..=1.0).contains(&it.experience), "{event:?}");
                prop_assert_eq!((it.nerve, it.abroad), (before.nerve, before.abroad));
            }
            // Enough of it breaks anyone, but only an attacker can lose everything.
            let broken = after(it, |it| (0..100).for_each(|_| it.is_overrun(1.0)));
            prop_assert_eq!(broken.left, if it.abroad { 0.0 } else { LEAST_AT_HOME });
            prop_assert!((0..=100).all(|fear| broken.fright(fear) > 0.0 && !broken.is_calm()));
        }

        #[test]
        fn a_blow_costs_its_part_and_less_for_whoever_has_nerve_or_experience(
            (blow, costs) in blow(), it in anyone(), (more_nerve, learns) in (0.0..0.5_f32, part()),
        ) {
            let lost = |by: Morale| by.left - after(by, |it| blow.happens_to(it, by)).left;
            let whole = Morale { left: MOST, ..it };
            // Nothing is lost beyond the least that they keep.
            let softened = costs / (it.nerve * grown(it.experience));
            prop_assert!(near(lost(whole), softened.min(MOST - it.least())), "{}", lost(whole));
            prop_assert!(near(lost(it), softened.min(it.left - it.least())), "{}", lost(it));
            let tougher = [
                Morale { nerve: it.nerve + more_nerve, ..whole },
                whole.with_experience(it.experience.max(learns)),
            ];
            for tougher in tougher {
                prop_assert!(lost(tougher) <= lost(whole) + A_LITTLE);
            }
            let twice_the_nerve = lost(whole.with_nerve(it.nerve * 2.0));
            prop_assert!(twice_the_nerve < lost(whole) || costs == 0.0);
        }

        #[test]
        fn tanks_frighten_once_and_the_nervous_most_until_they_have_rested(
            it in anyone(), more_nerve in 0.1..1.0_f32, rest in 1..=HOUR, times in 1..20,
        ) {
            let it = Morale { met_tanks: false, left: it.left.max(1.0), ..it };
            let meet = |it: Morale| after(it, |it| (0..times).for_each(|_| it.meets_tanks()));
            let met = meet(it);
            let part = 1.0 - met.left / it.left;
            let stays = met.left == it.least();
            let (least, most) = (TANKS_FRIGHTEN_THE_CALM, TANKS_FRIGHTEN_THE_NERVOUS);
            prop_assert!(part <= most + A_LITTLE && (part >= least - A_LITTLE || stays), "{part}");
            prop_assert!(meet(it.with_nerve(it.nerve + more_nerve)).left >= met.left);
            // Experience helps as much as the same nerve does, and only the nervous lose more than average.
            let nerve = it.nerve * grown(it.experience);
            let new = Morale { experience: 0.0, nerve, ..it };
            prop_assert!(near(meet(new).left, met.left));
            prop_assert!(nerve > 1.0 - A_LITTLE || part > TANKS_FRIGHTEN || stays);
            prop_assert!(nerve < 1.0 + A_LITTLE || part < TANKS_FRIGHTEN);
            // The average man without experience loses the average.
            let average = meet(Morale { left: MOST, ..NEW });
            prop_assert!(near(average.left, MOST * (1.0 - TANKS_FRIGHTEN)));

            // Whoever is still shaken has nothing more to fear from them, and whoever has rested does.
            let usual = Morale { left: MOST, ..it };
            let shaken = after(met, |it| it.rests(rest, usual, 0));
            prop_assert_eq!(meet(shaken).left < shaken.left, shaken.left >= MOST);
            let rested = after(met, |it| it.rests(100 * HOUR, usual, 100));
            prop_assert!(meet(rested).left < rested.left);
        }

        #[test]
        fn successes_lift_them_and_only_what_they_live_through_teaches(
            it in anyone(), ((success, gives), (blow, _)) in (success(), blow()),
            (losses, more) in (part(), part()), others in 0..40_usize,
        ) {
            let lifted = after(it, |it| success.happens_to(it, NEW));
            prop_assert!(near(lifted.left, (it.left + gives).min(MOST)));

            // An attack that is lost teaches as much as one that is won, and a hard one more.
            let won = |losses| after(it, |it| it.wins(losses)).experience;
            prop_assert_eq!(after(it, |it| it.is_overrun(losses)).experience, won(losses));
            prop_assert!(near(won(losses), learned(it.experience, an_attack_teaches(losses))));
            prop_assert!(won(losses.max(more)) >= won(losses));
            // Every shell teaches, each less than an attack does. Nothing else that they see does.
            let shelled = after(it, Morale::is_shelled).experience;
            let new = it.experience < 1.0;
            prop_assert_eq!(shelled > it.experience, new);
            prop_assert!(shelled <= won(0.0));
            let learns = after(it, |it| blow.happens_to(it, NEW)).experience;
            let teaches = match blow {
                Event::Shelled | Event::Overrun(_) => true,
                Event::Sees(_, _, shells) => shells > 0,
                _ => false,
            };
            prop_assert_eq!(learns > it.experience, teaches && new);
            if let Event::Sees(_, _, shells) = blow {
                let all = learned(it.experience, A_SHELL_TEACHES * shells as f32);
                prop_assert!(near(learns, all));
            }
            // New men bring none, so what there is belongs to more of them.
            let joined = after(it, |it| it.is_joined(others));
            let all = joined.experience * (others + 1) as f32;
            prop_assert!(near(all, it.experience * others as f32));
            let lived_through = it.with_experience(more);
            prop_assert_eq!(lived_through, Morale { experience: more, ..it });
            prop_assert_eq!((it.left(), it.experience()), (it.left, it.experience));
        }

        #[test]
        fn rest_and_a_leader_bring_back_what_is_usual_and_no_more(
            it in anyone(), usual in anyone(), (fear, more_fear) in (percent(), percent()),
            steps in 0..=10 * HOUR, leading in 0.5..=1.5_f32,
        ) {
            let usual = Morale { left: usual.left.max(it.least()), ..usual };
            let rested = |steps, fear| after(it, |it| it.rests(steps, usual, fear)).left;
            let hours = steps as f32 / HOUR as f32;
            let gains = RESTS * hours;
            if it.left < usual.left {
                prop_assert!(near(rested(steps, 0), (it.left + gains).min(usual.left)));
                // The more they fear, the longer it takes, but it always helps.
                let (less, more) = (fear.min(more_fear), fear.max(more_fear));
                prop_assert!(rested(steps, more) <= rested(steps, less));
                let clearly = steps >= HOUR && usual.left - it.left > gains;
                prop_assert!(!clearly || more < less + 10 || rested(steps, more) < rested(steps, less));
                prop_assert!(!clearly || rested(steps, 100) > it.left);
            } else {
                // Joy goes whatever they fear, but no faster than fright does.
                let left = rested(steps, fear);
                prop_assert_eq!(left, rested(steps, more_fear));
                prop_assert!(left >= usual.left && it.left - left <= gains + A_LITTLE);
                prop_assert!(left < it.left || steps < HOUR || it.left == usual.left);
            }
            // It doesn't matter whether they are looked at in between.
            let twice = after(it, |it| {
                it.rests(steps, usual, fear);
                it.rests(steps, usual, fear);
            });
            prop_assert!((twice.left - rested(2 * steps, fear)).abs() < 0.01);

            let steadied = |leading| after(it, |it| it.is_steadied(usual, leading)).left;
            let most = it.left.max(usual.left);
            prop_assert!(near(steadied(leading), (it.left + STEADIES * leading).min(most)));
        }

        #[test]
        fn the_less_is_left_the_worse_they_look_aim_and_run_and_fear_holds_them_for_longer(
            (it, other) in (anyone(), anyone()), (fear, more_fear) in (percent(), percent()),
            seed: u64,
        ) {
            let (low, high) = if it.left < other.left { (it, other) } else { (other, it) };
            let (less, more) = (fear.min(more_fear), fear.max(more_fear));
            let bad = |mood| match mood {
                Mood::Steady => 0,
                Mood::Shaken => 1,
                Mood::Breaking => 2,
            };
            prop_assert!(low.fright(fear) >= high.fright(fear));
            prop_assert!(bad(low.mood(fear)) >= bad(high.mood(fear)));
            prop_assert!(low.steadiness() <= high.steadiness());
            prop_assert!(it.fright(more) <= it.fright(less));
            prop_assert!(!high.is_calm() || high.fright(fear) == 0.0);
            prop_assert!(high.is_calm() || !low.is_calm());

            // The most Fear holds them for so much longer.
            prop_assert_eq!(it.fright(0) > 0.0, it.left < AFRAID_BELOW);
            prop_assert_eq!(it.fright(100) > 0.0, it.left < AFRAID_BELOW - FEAR_HOLDS_THEM);
            prop_assert_eq!(it.is_calm(), it.left >= CALM_FROM);
            let nothing = Morale { left: 0.0, ..it };
            prop_assert_eq!((nothing.fright(fear), NEW.fright(fear)), (1.0, 0.0));
            // In between it grows evenly.
            let begins = AFRAID_BELOW - FEAR_HOLDS_THEM * share(fear);
            let part = it.left / MOST;
            let partly = Morale { left: part * begins, ..it };
            prop_assert!(near(partly.fright(fear), 1.0 - part));
            let runs = it.fright(fear) > 0.0;
            prop_assert_eq!(it.mood(fear) == Mood::Breaking, runs);
            prop_assert_eq!(it.mood(fear) == Mood::Steady, !runs && it.left >= STEADY_FROM);
            // Even the worst aim isn't nothing, and it gets better evenly.
            let worst = nothing.steadiness();
            prop_assert!(worst > 0.0 && worst < 1.0);
            let steady = worst + (1.0 - worst) * (it.left / STEADY_FROM).min(1.0);
            prop_assert!(near(it.steadiness(), steady));
            prop_assert_eq!(it.steadiness() == 1.0, it.left >= STEADY_FROM);

            // With the same luck, whoever has less left runs whenever the others do, with as many.
            let random = SeededRandom::new(seed);
            let many = |it: Morale| match it.breaks(fear, &mut random.clone()) {
                None => 0,
                Some(Runs::Men(men)) => men,
                Some(Runs::Everyone) => usize::MAX,
            };
            prop_assert!(many(low) >= many(high));
            prop_assert!(low.a_man_runs(fear, &mut random.clone()) || !high.a_man_runs(fear, &mut random.clone()));
            prop_assert!(runs || (many(it) == 0 && !it.a_man_runs(fear, &mut random.clone())));
        }

        #[test]
        fn a_group_is_what_its_men_are_on_average(
            men in prop::collection::vec(anyone(), 1..40), seed: u64,
        ) {
            let abroad = men[0].abroad;
            let men: Vec<_> = men.into_iter().map(|it| Morale { abroad, left: it.left.max(NEW.least()), ..it }).collect();
            let all = Morale::of_all(men.iter().copied()).expect("there are men");
            let total = |of: fn(&Morale) -> f32| men.iter().map(of).sum::<f32>();
            let of: [fn(&Morale) -> f32; 3] = [|it| it.left, |it| it.experience, |it| it.nerve];
            for of in of {
                prop_assert!((of(&all) * men.len() as f32 - total(of)).abs() < 0.05);
            }
            let met = men.iter().filter(|it| it.met_tanks).count();
            prop_assert_eq!(all.met_tanks, met > men.len() - met);
            prop_assert_eq!(all.abroad, abroad);
            prop_assert_eq!(Morale::of_all(men.iter().take(0).copied()), None);

            // Each of them differs from it by up to ten, to both sides, and in nothing else.
            let random = &mut SeededRandom::new(seed);
            let some: Vec<_> = (0..1_000).map(|_| all.of_one(random)).collect();
            let away = some.iter().map(|it| it.left - all.left);
            prop_assert!(away.clone().all(|it| it.abs() <= DIFFER + A_LITTLE));
            let wide = 0.9 * DIFFER;
            prop_assert!(all.left > MOST - DIFFER || away.clone().any(|it| it > wide));
            prop_assert!(all.left < all.least() + DIFFER || away.clone().any(|it| it < -wide));
            for one in some {
                prop_assert!((all.least()..=MOST).contains(&one.left));
                prop_assert_eq!(Morale { left: all.left, ..one }, all);
            }
        }

        #[test]
        fn trust_and_supplies_make_it_and_whoever_has_supplies_doesnt_think_of_running(
            (trust, more_trust) in (percent(), percent()), (supply, more_supply) in (part(), part()),
            fear in percent(),
        ) {
            let usual = |trust, supply| Morale::usual(trust, supply).left;
            let it = Morale::usual(trust, supply);
            prop_assert!((it.least()..=MOST).contains(&it.left));
            prop_assert_eq!(it, Morale { left: it.left, ..NEW });
            prop_assert_eq!(it.abroad(), Morale { abroad: true, ..it });
            if more_trust > trust {
                prop_assert!(usual(more_trust, supply) > it.left);
            }
            if more_supply > supply + A_LITTLE {
                prop_assert!(usual(trust, more_supply) > it.left);
            }
            // Without supplies everyone loses the same part of it, however much they trust.
            let kept = |trust| usual(trust, supply) / usual(trust, 1.0);
            prop_assert!(near(kept(trust), kept(more_trust)));
            let supplied = Morale::usual(trust, 1.0);
            prop_assert!(supplied.is_calm() && supplied.fright(fear) == 0.0);
        }

        #[test]
        fn a_better_commander_keeps_up_everyones(
            it in anyone(), (skill, better) in less_and_more(),
        ) {
            let under = |skill: f32| {
                let mastery = serde_json::from_value(skill.into()).expect("it is a number");
                it.led_by(mastery)
            };
            let (poor, good) = (under(skill), under(better));
            prop_assert!(poor.left < good.left || good.left == it.least() || poor.left == MOST);
            // The average one changes nothing, and none changes anything else about them.
            prop_assert!(near(under(0.5).left, it.left));
            for it_now in [poor, good] {
                prop_assert!((it.least()..=MOST).contains(&it_now.left));
                prop_assert_eq!(Morale { left: it.left, ..it_now }, it);
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 32, ..ProptestConfig::default() })]

        #[test]
        fn they_run_as_often_as_their_fright_says_and_fear_makes_more_of_them_run_together(
            fright in 0.5..=1.0_f32, fear in 50..=100, seed: u64,
        ) {
            const TRIES: usize = 100_000;
            let random = &mut SeededRandom::new(seed);
            // As frightened with this Fear as without any.
            let [fearless, fearful] = [0, fear].map(|fear| {
                let begins = AFRAID_BELOW - FEAR_HOLDS_THEM * share(fear);
                let it = Morale { left: begins * (1.0 - fright), abroad: true, ..NEW };
                let ran: Vec<_> = (0..TRIES).filter_map(|_| it.breaks(fear, random)).collect();
                let times = |who| ran.iter().filter(|it| **it == who).count();
                let alone = (0..TRIES).filter(|_| it.a_man_runs(fear, random)).count();
                let parts = [times(Runs::Everyone), times(Runs::Men(A_SQUAD)), times(Runs::Men(1)), alone];
                parts.map(|times| times as f32 / TRIES as f32)
            });
            // Luck alone is off by more than this less than once in a billion times.
            let is_about = |is: f32, share: f32| {
                let tries = TRIES as f32;
                (is - share).abs() * tries <= 7.0 * (share * tries).sqrt() + 10.0
            };
            let [platoon, squad, ..] = fearless;
            prop_assert!(is_about(platoon, A_PLATOON_RUNS * fright), "{fearless:?}");
            prop_assert!(is_about(squad, (1.0 - platoon) * A_SQUAD_RUNS * fright), "{fearless:?}");
            for [platoon, squad, man, alone] in [fearless, fearful] {
                prop_assert!(is_about(man, (1.0 - platoon - squad) * A_MAN_RUNS * fright), "{man}");
                prop_assert!(is_about(alone, ONE_OF_THEM_RUNS * fright), "{alone}");
            }
            prop_assert!(fearful[0] > platoon && fearful[1] > squad, "{fearless:?} {fearful:?}");
        }
    }
}
