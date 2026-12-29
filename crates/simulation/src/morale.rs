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
    use super::*;

    const DRAWS: usize = 40_000;

    fn with(left: f32) -> Morale {
        Morale {
            left,
            experience: 0.0,
            nerve: 1.0,
            met_tanks: false,
            abroad: false,
        }
    }

    fn after(mut morale: Morale, change: impl Fn(&mut Morale)) -> f32 {
        change(&mut morale);
        morale.left
    }

    #[track_caller]
    fn assert_near(is: f32, should_be: f32) {
        assert!((is - should_be).abs() < 0.01, "{is} is not {should_be}");
    }

    /// How often something happens, which may be off by a sixth.
    #[track_caller]
    fn assert_happens(times: usize, share: f32) {
        let is = times as f32 / DRAWS as f32;
        assert!((is / share - 1.0).abs() < 0.17, "{is} is not {share}");
    }

    #[test]
    fn trust_and_supply_make_morale() {
        for (trust, supply, left) in [(0, 1.0, 50.0), (100, 1.0, 90.0), (100, 0.0, 63.0)] {
            assert_near(Morale::usual(trust, supply).left, left);
        }
    }

    #[test]
    fn tanks_frighten_men_once_until_they_have_rested() {
        for (nerve, left) in [(1.0, 59.5), (10.0, 63.0), (0.1, 56.0)] {
            let mut morale = with(70.0).with_nerve(nerve);
            for _ in 0..100 {
                morale.meets_tanks();
            }
            assert_near(morale.left, left);
            morale.rests(1, with(70.0), 0);
            let shaken = morale.left;
            morale.meets_tanks();
            assert_near(morale.left, shaken);
            morale.rests(2 * HOUR, with(70.0), 0);
            assert_near(morale.left, 70.0);
            morale.meets_tanks();
            assert_near(morale.left, left);
        }
    }

    #[test]
    fn it_never_falls_as_far_at_home_as_abroad() {
        let blows: [fn(&mut Morale); 4] = [
            |it| it.falls(MOST),
            |it| it.loses(40, 40),
            |it| it.sees(9, 9, 9),
            |it| (0..1_000).for_each(|_| it.is_shelled()),
        ];
        for blow in blows {
            assert_near(after(with(70.0), blow), 20.0);
            assert_near(after(with(70.0).abroad(), blow), 0.0);
        }
        // They can still run, whatever they fear.
        for fear in [0, 100] {
            assert!(with(20.0).fright(fear) > 0.0 && !with(20.0).is_calm());
        }
        let mut random = SeededRandom::new(1);
        for (all, least) in [(with(20.0), 20.0), (with(0.0).abroad(), 0.0)] {
            let mut men = (0..99).map(|_| all.of_one(&mut random));
            assert!(men.all(|man| man.left >= least && man.abroad == all.abroad));
            let mut frightened = all;
            frightened.meets_tanks();
            assert_near(frightened.left, least);
            assert_eq!(Morale::of_all([all].into_iter()), Some(all));
        }
    }

    #[test]
    fn a_platoon_has_met_tanks_if_most_of_its_men_have() {
        for (met, most) in [(1, false), (2, false), (3, true)] {
            let men = (0..4).map(|man| {
                let mut morale = with(70.0);
                if man < met {
                    morale.meets_tanks();
                }
                morale
            });
            assert_eq!(Morale::of_all(men).unwrap().met_tanks, most);
        }
    }

    #[test]
    fn each_blow_costs_its_part() {
        let of = with(70.0);
        assert_near(after(of, |it| it.loses(10, 40)), 45.0);
        assert_near(after(of, |it| it.loses(0, 0)), 70.0);
        assert_near(after(of, Morale::is_shelled), 69.7);
        assert_near(after(of, |it| it.is_overrun(0.5)), 45.0);
        assert_near(after(of, Morale::sees_others_run), 58.0);
        assert_near(after(of, |it| it.sees(1, 2, 3)), 40.0);
        assert_near(after(with(25.0), |it| it.is_overrun(0.5)), 20.0);
    }

    #[test]
    fn each_success_lifts_them() {
        let of = with(70.0);
        assert_near(after(of, |it| it.wins(0.5)), 80.0);
        assert_near(after(of, |it| it.takes_a_point(false)), 78.0);
        assert_near(after(of, |it| it.takes_a_point(true)), 90.0);
        assert_near(after(of, |it| it.is_rallied(1.0)), 74.0);
        assert_near(after(of, |it| it.is_rallied(1.5)), 76.0);
        assert_near(after(with(95.0), |it| it.wins(0.5)), 100.0);
    }

    #[test]
    fn hard_fights_teach_more_and_lost_ones_teach_too() {
        for (losses, experience) in [(0.0, 0.12), (0.5, 0.27), (1.0, 0.42)] {
            let (mut won, mut lost) = (with(50.0), with(50.0));
            won.wins(losses);
            lost.is_overrun(losses);
            assert_near(won.experience, experience);
            assert_near(lost.experience, experience);
        }
        let mut shelled = with(50.0);
        shelled.is_shelled();
        assert!(shelled.experience > 0.0 && shelled.experience < 0.12);
        let mut close_by = with(50.0);
        close_by.sees(1, 1, 0);
        assert_eq!(close_by.experience, 0.0);
        close_by.sees(0, 0, 4);
        assert!((close_by.experience - 0.02).abs() < 1e-5);
    }

    #[test]
    fn experience_and_nerve_soften_the_blows() {
        let mut veteran = with(100.0).with_experience(1.0);
        assert_near(after(veteran, Morale::sees_others_run), 92.0);
        assert_near(
            after(with(100.0).with_nerve(1.2), Morale::sees_others_run),
            90.0,
        );
        assert_near(
            after(with(100.0).with_nerve(0.8), Morale::sees_others_run),
            85.0,
        );
        veteran.is_joined(3);
        assert_near(veteran.experience, 0.75);
    }

    #[test]
    fn rest_brings_back_what_is_usual() {
        let usual = with(70.0);
        let rested =
            |left, hours, fear| after(with(left), |it| it.rests(hours * HOUR, usual, fear));
        assert_near(rested(20.0, 2, 0), 40.0);
        assert_near(rested(20.0, 2, 100), 30.0);
        assert_near(rested(65.0, 2, 0), 70.0);
        assert_near(rested(90.0, 2, 0), 88.0);
        assert_near(rested(71.0, 2, 0), 70.0);
    }

    #[test]
    fn a_leader_beside_them_steadies_them_up_to_what_is_usual() {
        let steadied = |left| after(with(left), |it| it.is_steadied(with(70.0), 1.0));
        assert_near(
            after(with(50.0), |it| it.is_steadied(with(70.0), 1.5)),
            50.3,
        );
        assert_near(steadied(50.0), 50.2);
        assert_near(steadied(69.9), 70.0);
        assert_near(steadied(90.0), 90.0);
    }

    #[test]
    fn fear_holds_them_for_longer() {
        for (left, fear, fright) in [
            (40.0, 0, 0.0),
            (20.0, 0, 0.5),
            (0.0, 0, 1.0),
            (25.0, 100, 0.0),
            (20.0, 100, 0.2),
        ] {
            assert_near(with(left).fright(fear), fright);
        }
        assert!(with(45.0).is_calm() && !with(44.0).is_calm());
    }

    #[test]
    fn a_squad_looks_shaken_before_it_breaks() {
        for (left, fear, mood) in [
            (39.0, 0, Mood::Breaking),
            (39.0, 100, Mood::Shaken),
            (40.0, 0, Mood::Shaken),
            (54.0, 0, Mood::Shaken),
            (55.0, 0, Mood::Steady),
        ] {
            assert_eq!(with(left).mood(fear), mood);
        }
    }

    #[test]
    fn more_run_at_once_the_more_they_are_afraid() {
        let random = &mut SeededRandom::new(1);
        for (left, fear, platoon, squad, man) in [
            (0.0, 0, 0.02, 0.0294, 0.1141),
            (20.0, 0, 0.01, 0.01485, 0.0585),
            (0.0, 100, 0.06, 0.0846, 0.1033),
        ] {
            let ran: Vec<Runs> = (0..DRAWS)
                .filter_map(|_| with(left).breaks(fear, random))
                .collect();
            let times = |who| ran.iter().filter(|runs| **runs == who).count();
            assert_happens(times(Runs::Everyone), platoon);
            assert_happens(times(Runs::Men(A_SQUAD)), squad);
            assert_happens(times(Runs::Men(1)), man);
        }
        for _ in 0..DRAWS {
            assert_eq!(with(40.0).breaks(0, random), None);
        }
    }

    #[test]
    fn a_frightened_man_runs_sooner() {
        let random = &mut SeededRandom::new(1);
        for (left, share) in [(0.0, 0.02), (20.0, 0.01)] {
            let runs = (0..DRAWS).filter(|_| with(left).a_man_runs(0, random));
            assert_happens(runs.count(), share);
        }
        assert!((0..DRAWS).all(|_| !with(40.0).a_man_runs(0, random)));
    }

    #[test]
    fn a_group_has_the_average_of_its_men() {
        let men = [(20.0, 0.0), (50.0, 0.3)]
            .map(|(left, experience)| with(left).with_experience(experience));
        let of_all = Morale::of_all(men.into_iter()).expect("there are men");
        assert_near(of_all.left, 35.0);
        assert_near(of_all.experience, 0.15);
        assert_eq!(Morale::of_all(std::iter::empty()), None);
    }

    #[test]
    fn men_differ_by_up_to_ten() {
        let random = &mut SeededRandom::new(1);
        let men: Vec<f32> = (0..1_000).map(|_| with(50.0).of_one(random).left).collect();
        assert!(men.iter().all(|left| (40.0..=60.0).contains(left)));
        assert!(men.iter().any(|left| *left < 41.0) && men.iter().any(|left| *left > 59.0));
    }
}
