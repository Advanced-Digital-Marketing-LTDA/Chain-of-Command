use serde::{Deserialize, Serialize};

use crate::battle::{Event, Role};
use crate::morale::{FEARS_TANKS_WITHIN, FEELS_SHELLS_WITHIN, Mood, Morale, SEES_WITHIN};
use crate::skill::{an_attack_teaches, grown};
use crate::{Battle, Fighter, SeededRandom, Spot, TankState, War};

/// How close a Platoon Leader has to be to steady men, and to rally those who run, in metres.
const STEADIES_WITHIN: f32 = 12.0;
const RALLIES_WITHIN: f32 = 8.0;
/// How much more an attack teaches a new man among veterans.
const VETERANS_TEACH: f32 = 0.1;

/// What makes the platoon's men stay or run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Nerves {
    /// The Morale that men go back to in quiet hours.
    pub usual: Morale,
    pub fear: i32,
    /// Where shells have landed in this second, and where men started to run in the last one.
    shells: Vec<Spot>,
    gone: Vec<Spot>,
    /// Which squads were running a second ago, so that whoever is rallied from them can stay.
    running: Vec<usize>,
}

impl Nerves {
    pub fn new(usual: Morale, fear: i32) -> Self {
        Self {
            usual,
            fear,
            shells: Vec::new(),
            gone: Vec::new(),
            running: Vec::new(),
        }
    }

    pub fn shell_lands(&mut self, spot: Spot) {
        self.shells.push(spot);
    }
}

/// What every man in the platoon sees and hears in this second.
struct Around<'a> {
    in_danger: bool,
    tanks: Vec<Spot>,
    /// Whether an anti-tank gun stands with them.
    has_a_gun: bool,
    fallen: Vec<Spot>,
    /// Where the Platoon Leader is, unless they fell.
    leader: Option<Spot>,
    /// How well they lead, where 1 is someone new.
    leading: f32,
    /// The same for the player, if they lead a squad.
    squad_leader: Option<(Role, Spot, f32)>,
    nerves: &'a Nerves,
}

impl Around<'_> {
    /// Changes a man's Morale. Returns whether he starts to run.
    fn makes_run(&self, man: &mut Fighter, random: &mut SeededRandom) -> bool {
        let nerves = self.nerves;
        self.changes(man);
        if let Some(leading) = self.is_led_within(STEADIES_WITHIN, man) {
            man.morale.is_steadied(nerves.usual, leading);
        }
        if man.flees {
            let rallied = self.is_led_within(RALLIES_WITHIN, man);
            if let Some(leading) = rallied {
                man.morale.is_rallied(leading);
            }
            let is_rallied = rallied.is_some();
            let comes_back = !self.in_danger || is_rallied;
            man.flees = !(comes_back && man.morale.is_calm());
            return false;
        }
        let runs = self.in_danger && man.morale.a_man_runs(nerves.fear, random);
        if runs {
            man.runs();
        }
        runs
    }

    fn changes(&self, man: &mut Fighter) {
        self.is_seen_by(man);
        if !self.in_danger {
            let second = u64::from(War::STEPS_PER_SECOND);
            let (usual, fear) = (self.nerves.usual, self.nerves.fear);
            man.morale.rests(second, usual, fear);
        }
    }

    fn is_seen_by(&self, man: &mut Fighter) {
        let at = man.spot;
        let close = |spots: &[Spot], within: f32| {
            let near = spots.iter().filter(|spot| spot.distance(at) <= within);
            near.count()
        };
        man.morale.sees(
            close(&self.fallen, SEES_WITHIN),
            close(&self.nerves.gone, SEES_WITHIN),
            close(&self.nerves.shells, FEELS_SHELLS_WITHIN),
        );
        if close(&self.tanks, FEARS_TANKS_WITHIN) > 0 && !self.has_a_gun {
            man.morale.meets_tanks();
        }
    }

    /// How well the best of his leaders this close leads, if there is one.
    fn is_led_within(&self, metres: f32, man: &Fighter) -> Option<f32> {
        let platoon_leader = self.leader.map(|at| (at, self.leading));
        let his = self.squad_leader.filter(|(role, ..)| *role == man.role);
        let squad_leader = his.map(|(_, at, leading)| (at, leading));
        let leaders = [platoon_leader, squad_leader].into_iter().flatten();
        let close = leaders.filter(|(at, _)| at.distance(man.spot) <= metres);
        close.map(|(_, leading)| leading).max_by(f32::total_cmp)
    }
}

/// Morale, man by man. The Platoon Leader and the player never run by themselves, but the
/// player aims worse with theirs gone.
impl Battle {
    /// Everyone looks around once a second: those who see too much run, and it spreads.
    pub(crate) fn feel(&mut self, now: u64, random: &mut SeededRandom, events: &mut Vec<Event>) {
        let second = u64::from(War::STEPS_PER_SECOND);
        if !now.is_multiple_of(second) {
            return;
        }
        let Some(mut nerves) = self.nerves.take() else {
            return;
        };
        let squads_before = self.squads_running();
        let ran_before = self.count(|man| man.flees);
        let in_danger = self.attack_underway() || !nerves.shells.is_empty();
        let attacking = self.tanks.iter();
        let attacking = attacking.filter(|tank| tank.state == TankState::Attacking);
        let around = Around {
            in_danger,
            tanks: attacking.map(|tank| tank.spot).collect(),
            has_a_gun: self.works.tank_gun.as_ref().is_some_and(|gun| !gun.lost),
            fallen: self.newly_fallen(),
            leader: (!self.leader().fallen).then_some(self.leader().spot),
            leading: self.leading(),
            squad_leader: Some(self.player())
                .filter(|player| self.led.is_some() && player.by_hand && !player.fallen)
                .map(|it| (it.role, it.spot, grown(it.morale.experience()))),
            nerves: &nerves,
        };
        around.changes(&mut self.fighters[0]);
        let by_hand = self.fighters.iter_mut().filter(|man| man.by_hand);
        by_hand.for_each(|man| around.changes(man));
        let men = self
            .fighters
            .iter_mut()
            .filter(|man| !man.fallen && man.is_here() && man.role.is_led())
            .filter(|man| !man.by_hand);
        let mut gone = Vec::new();
        for man in men {
            if around.makes_run(man, random) {
                gone.push(man.spot);
            }
        }
        nerves.shells.clear();
        nerves.gone = gone;
        self.nerves = Some(nerves);
        self.it_spreads();
        if self.count(|man| man.flees) > 0 && ran_before == 0 {
            events.push(Event::MenRan);
        }
        for squad in 0..self.squads() {
            if self.is_running(squad) {
                self.squad_ran(squad);
            }
        }
        let squads = self.squads_running();
        events.extend((squads_before..squads).map(|_| Event::SquadRan));
    }

    /// Where Finns have fallen since this was last asked.
    fn newly_fallen(&mut self) -> Vec<Spot> {
        let mut spots = Vec::new();
        for man in &mut self.fighters {
            if man.fallen && !man.is_missed && man.is_here() && !man.role.is_soviet() {
                man.is_missed = true;
                spots.push(man.spot);
            }
        }
        spots
    }

    /// A squad runs once half of it has, and the platoon once most of its squads have. That takes
    /// everyone along only in the moment when it happens, so whoever is rallied later can stay.
    fn it_spreads(&mut self) {
        let Some(nerves) = &mut self.nerves else {
            return;
        };
        let ran_before = std::mem::take(&mut nerves.running);
        for squad in 0..self.squads() {
            if self.is_running(squad) && !ran_before.contains(&squad) {
                self.squad_runs(squad);
            }
        }
        let are_most = |squads: usize| squads * 2 > self.squads();
        if are_most(self.squads_running()) && !are_most(ran_before.len()) {
            for squad in 0..self.squads() {
                self.squad_runs(squad);
            }
            let with_the_leader = |man: &&mut Fighter| {
                man.can_fight() && matches!(man.role, Role::Sergeant | Role::PlatoonRunner)
            };
            let men = self.fighters.iter_mut().filter(with_the_leader);
            men.for_each(Fighter::runs);
        }
        let running = (0..self.squads()).filter(|squad| self.is_running(*squad));
        let running = running.collect();
        if let Some(nerves) = &mut self.nerves {
            nerves.running = running;
        }
    }

    fn squad_runs(&mut self, squad: usize) {
        let its_men =
            |man: &&mut Fighter| man.role == Role::Finn(squad) && man.can_fight() && !man.by_hand;
        self.fighters
            .iter_mut()
            .filter(its_men)
            .for_each(Fighter::runs);
    }

    fn squads_running(&self) -> usize {
        (0..self.squads())
            .filter(|squad| self.is_running(*squad))
            .count()
    }

    /// Whether at least half of a squad's men have run.
    pub fn is_running(&self, squad: usize) -> bool {
        let ran = self.men_running(squad);
        ran > 0 && ran >= self.count(|man| man.role == Role::Finn(squad) && man.has_stayed())
    }

    /// Men of a squad who have left it out of fear.
    pub fn men_running(&self, squad: usize) -> usize {
        self.count(|man| man.role == Role::Finn(squad) && man.flees && !man.fallen)
    }

    /// Whether more of the platoon's men have run than are left.
    pub(crate) fn has_run(&self) -> bool {
        let ran = self.count(|man| man.flees && !man.fallen);
        ran > 0 && ran >= self.count(|man| man.role.is_led() && man.has_stayed())
    }

    /// How a squad looks to its leader, or nothing if none of it is left.
    pub fn mood(&self, squad: usize) -> Option<Mood> {
        if self.is_running(squad) {
            return Some(Mood::Breaking);
        }
        let fear = self.nerves.as_ref().map_or(0, |nerves| nerves.fear);
        let its_men = |man: &&Fighter| man.role == Role::Finn(squad) && !man.fallen;
        let men = self.fighters.iter().filter(its_men);
        Morale::of_all(men.map(|man| man.morale)).map(|morale| morale.mood(fear))
    }

    /// The Morale of everyone who is left, on average.
    pub(crate) fn morale(&self) -> Option<Morale> {
        let men = self.fighters.iter();
        let men = men.filter(|man| man.role.is_led() && !man.fallen);
        Morale::of_all(men.map(|man| man.morale))
    }

    /// The player's own nerves.
    pub fn player_mood(&self) -> Mood {
        let mood = self.player().morale.mood(0);
        if self.nerves.is_some() {
            mood
        } else {
            Mood::Steady
        }
    }

    /// The attack cost this part of the platoon. New men learn more from it next to veterans.
    pub(crate) fn everyone_wins(&mut self, losses: f32) {
        // Without nerves nobody learns either.
        if self.nerves.is_none() {
            return;
        }
        let veterans = self.morale().map_or(0.0, Morale::experience);
        for man in &mut self.fighters {
            if man.can_fight() {
                man.morale.wins(losses);
            } else if man.flees && !man.fallen {
                // Whoever ran has been through it too, but isn't glad.
                man.morale.learns(an_attack_teaches(losses));
            } else {
                continue;
            }
            man.morale.learns(veterans * VETERANS_TEACH);
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::PLATOON;
    use crate::platoon::Attackers;
    use crate::tank::Tank;
    use crate::tank_gun::TankGun;

    const SECOND: u64 = War::STEPS_PER_SECOND as u64;
    /// Where those stand whom a test looks at, where everyone else is, and where a shell frightens nobody.
    const HERE: Spot = Spot { x: 0.0, z: 200.0 };
    const OTHERS: Spot = Spot { x: 0.0, z: 500.0 };
    const FAR: Spot = Spot { x: 0.0, z: -500.0 };

    /// A platoon of so many men with any Morale, Fear and experience, whose leader is out of sight. The
    /// player may lead one of its squads.
    fn a_platoon_of(men: impl Strategy<Value = usize>) -> impl Strategy<Value = Battle> {
        // In hundredths: proptest 1.12.0 can panic when it draws a float just below 0.8.
        let nerve = (80..=120).prop_map(|part| part as f32 / 100.0);
        let feels = prop::collection::vec((0.0..=100.0_f32, 0.0..=1.0_f32, nerve), PLATOON);
        let led = prop::option::of(0..4_usize);
        let usual = (0..=100, 0.0..=1.0_f32, 0..=100);
        (men, usual, feels, led, any::<u64>()).prop_map(
            |(men, (trust, supply, fear), feels, led, seed)| {
                let random = &mut SeededRandom::new(seed);
                let usual = Morale::usual(trust, supply);
                let mut battle =
                    Battle::in_the_sector(men, usual, Nerves::new(usual, fear), random);
                for (man, (left, experience, nerve)) in battle.fighters.iter_mut().zip(feels) {
                    man.morale = with(left).with_experience(experience).with_nerve(nerve);
                    man.spot = HERE;
                }
                battle.fighters[0].spot = OTHERS;
                if let Some(squad) = led.filter(|squad| battle.can_be_led(*squad)) {
                    battle.is_led_in_person(squad, None);
                }
                battle
            },
        )
    }

    /// The same, after any of its men have run and fallen. In some squads that is nobody, in others everyone.
    fn a_shaken_platoon() -> impl Strategy<Value = Battle> {
        let often = || prop::collection::vec(prop_oneof![Just(0), Just(10), 0..=10], 5);
        let fates = prop::collection::vec((0..10, 0..10), PLATOON);
        (a_platoon_of(1..=PLATOON), often(), often(), fates).prop_map(
            |(mut battle, runs, falls, fates)| {
                let all = battle.fighters.iter_mut().zip(fates).skip(1);
                for (man, (run, fall)) in all {
                    let squad = man.role.squad().unwrap_or(4);
                    man.flees = run < runs[squad] && !man.by_hand;
                    man.fallen = fall < falls[squad];
                }
                battle
            },
        )
    }

    /// Someone new who has so much Morale left, but never less than defenders keep.
    fn with(left: f32) -> Morale {
        let mut it = Morale::usual(100, 1.0);
        it.rises(100.0);
        it.falls(100.0 - left);
        it
    }

    /// Someone who has lost everything.
    fn broken() -> Morale {
        let mut it = with(0.0).abroad();
        it.falls(100.0);
        it
    }

    /// So far away in this direction. Whole metres are measured along x, so that nothing is rounded.
    fn away(from: Spot, metres: f32, turn: f32) -> Spot {
        let turn = if metres.fract() == 0.0 { 0.0 } else { turn };
        Spot::new(from.x + metres * turn.cos(), from.z + metres * turn.sin())
    }

    /// A place within this many metres, also exactly so far away, or outside. In centimetres, so that
    /// nobody is closer to the line than rounding can tell.
    fn place(within: f32) -> impl Strategy<Value = (f32, bool)> {
        let line = (100.0 * within) as i32;
        prop_oneof![1 => Just(line), 4 => 0..=line, 4 => line + 1..2 * line]
            .prop_map(move |far| (far as f32 / 100.0, far <= line))
    }

    /// Everyone looks around once, in the middle of a fight that is somewhere else.
    fn a_second_of_the_fight(battle: &mut Battle, random: &mut SeededRandom) -> Vec<Event> {
        let mut events = Vec::new();
        battle.nerves.as_mut().unwrap().shell_lands(FAR);
        battle.feel(0, random, &mut events);
        events
    }

    fn better(one: Option<f32>, other: Option<f32>) -> Option<f32> {
        one.into_iter().chain(other).max_by(f32::total_cmp)
    }

    /// Those who are left of the men for whom this holds.
    fn left_of(battle: &Battle, test: impl Fn(&Fighter) -> bool) -> Vec<Fighter> {
        let men = battle.fighters.iter().copied();
        men.filter(|man| !man.fallen && test(man)).collect()
    }

    /// Whether at least half of these men have run.
    fn half_ran(men: &[Fighter]) -> bool {
        let ran = men.iter().filter(|man| man.flees).count();
        ran > 0 && 2 * ran >= men.len()
    }

    /// What someone can have close to them.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Sight {
        Fallen,
        FallenSoviet,
        Shell,
        Tank,
        BeatenTank,
        TankNextToAGun,
        TankNextToALostGun,
    }

    fn sight() -> impl Strategy<Value = (Sight, (f32, bool))> {
        let all = [
            Sight::Fallen,
            Sight::FallenSoviet,
            Sight::Shell,
            Sight::Tank,
            Sight::BeatenTank,
            Sight::TankNextToAGun,
            Sight::TankNextToALostGun,
        ];
        prop::sample::select(all.to_vec()).prop_flat_map(|sight| {
            let within = match sight {
                Sight::Fallen | Sight::FallenSoviet => SEES_WITHIN,
                Sight::Shell => FEELS_SHELLS_WITHIN,
                _ => FEARS_TANKS_WITHIN,
            };
            (Just(sight), place(within))
        })
    }

    proptest! {
           #[test]
           fn a_squad_runs_once_half_of_it_has_and_everyone_once_most_squads_have(
               before in a_shaken_platoon(),
           ) {
               let mut battle = before.clone();
               battle.it_spreads();
               let squads: Vec<_> = (0..before.squads())
                   .map(|squad| half_ran(&left_of(&before, |man| man.role == Role::Finn(squad))))
                   .collect();
               let everyone = 2 * squads.iter().filter(|ran| **ran).count() > squads.len();
               for (was, is) in before.fighters.iter().zip(&battle.fighters) {
                   let is_free = was.role.is_led() && !was.fallen && !was.by_hand;
                   let goes = everyone || was.role.squad().is_some_and(|squad| squads[squad]);
                   prop_assert_eq!(is.flees, was.flees || is_free && goes);
                   let mut same = *was;
    (same.flees, same.hunts) = (is.flees, is.hunts);
    prop_assert_eq!(*is, same);
               }
               let after = battle.clone();
               battle.it_spreads();
               prop_assert_eq!(battle, after);
           }

           #[test]
           fn a_platoon_and_its_squads_look_the_way_their_men_feel(mut battle in a_shaken_platoon()) {
               let average = |men: &[Fighter]| Morale::of_all(men.iter().map(|man| man.morale));
               let fear = battle.nerves.as_ref().unwrap().fear;
               for squad in 0..battle.squads() {
                   let men = left_of(&battle, |man| man.role == Role::Finn(squad));
                   let looks = average(&men).map(|all| all.mood(fear));
                   let ran = half_ran(&men);
                   prop_assert_eq!(battle.is_running(squad), ran);
                   prop_assert_eq!(battle.men_running(squad), men.iter().filter(|man| man.flees).count());
                   prop_assert_eq!(battle.mood(squad), if ran { Some(Mood::Breaking) } else { looks });
               }
               let men = left_of(&battle, |man| man.role.is_led());
               prop_assert_eq!(battle.has_run(), half_ran(&men));
               prop_assert_eq!(battle.morale(), average(&men));
               // Nobody scares the player into anything, so they only see what they feel themselves.
               prop_assert_eq!(battle.player_mood(), battle.player().morale.mood(0));
               battle.nerves = None;
               prop_assert_eq!(battle.player_mood(), Mood::Steady);
           }

        #[test]
        fn an_errand_makes_no_squad_look_as_if_it_ran(
            before in a_shaken_platoon(), runners in 1..=PLATOON,
        ) {
            let mut battle = before.clone();
            for _ in 0..runners {
                if battle.fighters.iter().any(Fighter::can_run) {
                    battle.send_runners(0, &[false], u64::MAX);
                }
            }
            for squad in 0..before.squads() {
                prop_assert_eq!(battle.is_running(squad), before.is_running(squad));
            }
            prop_assert_eq!(battle.has_run(), before.has_run());
        }

           #[test]
           fn a_victory_gladdens_those_who_stood_and_teaches_everyone_who_is_left(
               before in a_shaken_platoon(), losses in 0.0..=1.0_f32,
           ) {
               let after = |mut battle: Battle, losses| {
                   battle.everyone_wins(losses);
                   battle
               };
               let battle = after(before.clone(), losses);
               for (was, is) in before.fighters.iter().zip(&battle.fighters) {
                   let glad = is.morale.left() > was.morale.left();
                   let learned = is.morale.experience() > was.morale.experience();
                   let knows_all = was.morale.experience() > 0.999;
                   prop_assert_eq!(glad, !was.fallen && !was.flees && was.morale.left() < 100.0);
                   prop_assert!(learned != was.fallen || knows_all);
                   prop_assert!(was.morale.left() == is.morale.left() || glad);
               }
               // Whoever ran learns as much as they would have learned by staying.
               let mut stood = before.clone();
               stood.fighters.iter_mut().for_each(|man| man.flees = false);
               for (ran, stood) in battle.fighters.iter().zip(&after(stood, losses).fighters) {
                   let more = ran.morale.experience() - stood.morale.experience();
                   prop_assert!(more.abs() < 0.001);
               }
               // The more the others have been through, the more someone new learns from them.
               let learns = |others: f32| {
                   let mut battle = before.clone();
                   for man in &mut battle.fighters {
                       man.morale = man.morale.with_experience(others);
                   }
                   battle.fighters[0].morale = with(50.0);
                   after(battle, losses).leader().morale.experience()
               };
               let mut alone = with(50.0);
               alone.wins(losses);
               prop_assert!((learns(0.0) - alone.experience()).abs() < 0.001);
               let is_alone = left_of(&before, |man| man.role.is_led()).is_empty();
               prop_assert!(is_alone || (learns(0.0) < learns(0.5) && learns(0.5) < learns(1.0)));
               // Where nobody has nerves, nothing changes.
               let mut without = before;
    without.nerves = None;
               prop_assert_eq!(after(without.clone(), losses), without);
           }

           #[test]
           fn everyone_loses_heart_once_over_what_happens_close_to_them(
               mut battle in a_platoon_of(Just(PLATOON)), who in 0..PLATOON - 4, times in 1..4_usize,
               (sight, (metres, is_close)) in sight(), turn in 0.0..std::f32::consts::TAU, seed: u64,
           ) {
               let random = &mut SeededRandom::new(seed);
               for man in &mut battle.fighters {
                   man.spot = OTHERS;
               }
               let calm = with(100.0);
               (battle.fighters[who].spot, battle.fighters[who].morale) = (HERE, calm);
               let there = away(HERE, metres, turn);
               let fallen = &mut battle.fighters[PLATOON - times..];
               match sight {
                   Sight::Fallen => fallen.iter_mut().for_each(|man| {
                       (man.spot, man.fallen) = (there, true);
                   }),
                   Sight::FallenSoviet => fallen.iter_mut().for_each(|man| {
                       (man.spot, man.fallen, man.role) = (there, true, Role::Soviet(0));
                   }),
                   Sight::Shell => {
                       let nerves = battle.nerves.as_mut().unwrap();
                       (0..times).for_each(|_| nerves.shell_lands(there));
                   }
                   _ => {
                       let mut tank = Tank::that_stays(there, 0);
                       tank.state = match sight {
                           Sight::BeatenTank => TankState::Returning,
                           _ => TankState::Attacking,
                       };
                       battle.tanks = vec![tank; times];
                   }
               }
               battle.works.tank_gun = match sight {
                   Sight::TankNextToAGun | Sight::TankNextToALostGun => {
                       let (_, mut gun) = crate::tank_gun::at_first(crate::Land::summa())[0];
                       gun.lost = sight == Sight::TankNextToALostGun;
                       Some::<TankGun>(gun)
                   }
                   _ => None,
               };
               let mut shaken = calm;
               match sight {
                   _ if !is_close => {}
                   Sight::Fallen => shaken.sees(times, 0, 0),
                   Sight::Shell => shaken.sees(0, 0, times),
                   Sight::Tank | Sight::TankNextToALostGun => shaken.meets_tanks(),
                   Sight::FallenSoviet | Sight::BeatenTank | Sight::TankNextToAGun => {}
               }
               // Between two seconds nobody looks.
               let before = battle.clone();
               battle.feel(1 + seed % (SECOND - 1), random, &mut Vec::new());
               prop_assert_eq!(&battle, &before);
               for _ in 0..3 {
                   a_second_of_the_fight(&mut battle, random);
                   prop_assert_eq!(battle.fighters[who].morale, shaken);
               }
           }

           #[test]
           fn a_leader_close_by_steadies_and_rallies_men_the_better_the_more_they_know(
               mut battle in a_platoon_of(Just(PLATOON)), (squad, who) in (0..4_usize, 1..PLATOON),
               leaders in prop::array::uniform2((place(RALLIES_WITHIN), place(STEADIES_WITHIN), any::<[bool; 2]>())),
               (player_leads, seed) in any::<(bool, u64)>(), turn in 0.0..std::f32::consts::TAU,
           ) {
               battle.is_led_by_the_ai();
               if player_leads {
                   battle.is_led_in_person(squad, None);
               }
               // The player doesn't run, but the next man can.
            let who = if battle.fighters[who].by_hand { who % (PLATOON - 1) + 1 } else { who };
               let usual = with(100.0);
               battle.nerves = Some(Nerves::new(usual, 0));
               let was = battle.fighters[who];
               for (index, man) in battle.fighters.iter_mut().enumerate() {
                   if index != who {
                       (man.spot, man.morale) = (OTHERS, usual.with_experience(man.morale.experience()));
                   }
               }
               battle.fighters[who].spot = HERE;
               battle.fighters[who].flees = true;
               // The best of those whom he follows counts, wherever the others are.
               let (mut rallies, mut steadies) = (None::<f32>, None::<f32>);
               let player = battle.player_index();
               let both = [Some(0), player_leads.then_some(player)];
               for (leader, (to_rally, to_steady, [fell, is_close])) in both.into_iter().zip(leaders) {
                   let Some(leader) = leader else { continue };
                   let metres = if is_close { to_rally.0 } else { to_steady.0 };
                   let man = &mut battle.fighters[leader];
                   (man.spot, man.fallen, man.is_missed) = (away(HERE, metres, turn), fell, true);
                   if !fell && (leader == 0 || man.role == was.role) {
                       let leads = Some(grown(man.morale.experience()));
                       rallies = better(rallies, leads.filter(|_| metres <= RALLIES_WITHIN));
                       steadies = better(steadies, leads.filter(|_| metres <= STEADIES_WITHIN));
                   }
               }
               a_second_of_the_fight(&mut battle, &mut SeededRandom::new(seed));
               let mut morale = was.morale;
               if let Some(leads) = steadies {
                   morale.is_steadied(usual, leads);
               }
               if let Some(leads) = rallies {
                   morale.is_rallied(leads);
               }
               prop_assert_eq!(battle.fighters[who].morale, morale);
               // Under shells only a leader brings him back.
               prop_assert_eq!(battle.fighters[who].flees, rallies.is_none() || !morale.is_calm());
           }

           #[test]
           fn men_rest_and_come_back_once_they_are_calm_and_nobody_attacks(
               mut battle in a_platoon_of(Just(PLATOON)), who in 0..PLATOON, attacked: bool, seed: u64,
           ) {
               let random = &mut SeededRandom::new(seed);
               for (index, man) in battle.fighters.iter_mut().enumerate() {
                   if index != who {
                       man.morale = with(100.0);
                   }
               }
               // None of his leaders is close.
            let was = &mut battle.fighters[who];
            was.spot = FAR;
               was.flees = was.role.is_led() && !was.by_hand;
               let was = *was;
               if attacked {
                   battle.will_be_attacked(1, Attackers::new(20, 0));
                   battle.step(1, random);
               }
               battle.feel(0, random, &mut Vec::new());
               let nerves = battle.nerves.as_ref().unwrap();
               let mut morale = was.morale;
               if !attacked {
                   morale.rests(SECOND, nerves.usual, nerves.fear);
               }
               prop_assert_eq!(battle.fighters[who].morale, morale);
               prop_assert_eq!(battle.fighters[who].flees, was.flees && (attacked || !morale.is_calm()));
           }

           #[test]
           fn only_frightened_men_run_and_only_in_a_fight_and_each_flight_is_told_once(
               mut battle in a_shaken_platoon(), is_quiet: bool, seed: u64,
           ) {
               let random = &mut SeededRandom::new(seed);
               for _ in 0..30 {
                   let before = battle.clone();
                   let mut events = Vec::new();
                   if !is_quiet {
                       battle.nerves.as_mut().unwrap().shell_lands(FAR);
                   }
                   battle.feel(0, random, &mut events);
                   let fear = before.nerves.as_ref().unwrap().fear;
                   let mut anyone_ran = false;
                   for (was, is) in before.fighters.iter().zip(&battle.fighters) {
                       let runs = is.flees && !was.flees;
                       prop_assert!(!runs || was.role.is_led() && !was.fallen && !was.by_hand);
                       prop_assert!(!was.fallen || is.flees == was.flees);
                       anyone_ran |= runs;
                   }
                   // In quiet hours, nobody follows anyone but those who had run before.
                   let had_run = before.fighters.iter().any(|man| man.flees);
                   let is_frightened = |man: &Fighter| man.morale.fright(fear) > 0.0 && !man.fallen;
                   let may_run = !is_quiet && battle.fighters.iter().any(is_frightened);
                   prop_assert!(!anyone_ran || had_run || may_run);
                   let runs = battle.fighters.iter().any(|man| man.flees);
                   let told = |event| events.iter().filter(|it| **it == event).count();
                   prop_assert_eq!(told(Event::MenRan), usize::from(runs && !had_run));
                   let running = |battle: &Battle| {
                       let squads = 0..battle.squads();
                       squads.filter(|squad| battle.is_running(*squad)).count()
                   };
                   let more = running(&battle).saturating_sub(running(&before));
                   prop_assert_eq!(told(Event::SquadRan), more);
                   prop_assert_eq!(events.len(), told(Event::MenRan) + more);
                   // It is held against a squad for the rest of the day.
                   let mut held = before;
                   for squad in 0..battle.squads() {
                       if battle.is_running(squad) {
                           held.squad_ran(squad);
                       }
                   }
                   prop_assert!(battle.days == held.days);
               }
           }

           #[test]
           fn someone_without_any_morale_runs_in_a_fight_and_those_close_to_him_lose_heart_once(
               mut battle in a_platoon_of(Just(PLATOON)), (who, sees) in (1..PLATOON, 1..PLATOON - 1),
               (metres, is_close) in place(SEES_WITHIN), turn in 0.0..std::f32::consts::TAU, seed: u64,
           ) {
               // Anyone else in the platoon, counted on from him.
            let sees = (who + sees - 1) % (PLATOON - 1) + 1;
            // No leader steadies him.
            battle.is_led_by_the_ai();
               let random = &mut SeededRandom::new(seed);
               for man in &mut battle.fighters {
                   (man.spot, man.morale) = (OTHERS, with(100.0));
               }
               battle.fighters[sees].spot = away(HERE, metres, turn);
               battle.fighters[who].spot = HERE;
               battle.fighters[who].morale = broken();
               for _ in 0..100 {
                   battle.feel(0, random, &mut Vec::new());
                   prop_assert!(!battle.fighters[who].flees);
                   battle.fighters[who].morale = broken();
               }
               // He runs in every fiftieth second or so, and in one of so many for certain.
               let ran = (0..2_000).any(|_| {
                   a_second_of_the_fight(&mut battle, random);
                   battle.fighters[who].flees
               });
               prop_assert!(ran);
               let calm = battle.fighters[sees].morale;
               let mut shaken = calm;
               if is_close {
                   shaken.sees(0, 1, 0);
               }
               for _ in 0..3 {
                   a_second_of_the_fight(&mut battle, random);
                   prop_assert_eq!(battle.fighters[sees].morale, shaken);
               }
           }

        #[test]
        fn a_new_day_finds_everyone_back_and_someone_to_lead_and_to_serve(
            mut battle in a_shaken_platoon(), men in crate::front::ENOUGH_TO_LEAD..=PLATOON, seed: u64,
        ) {
            let nerves = battle.nerves.clone().expect("they have nerves");
            battle.new_day(men, nerves, &mut SeededRandom::new(seed));
            prop_assert_eq!(battle.alive(), men);
            prop_assert!(battle.fighters.iter().all(|man| !man.flees));
            prop_assert!(battle.strongest_squad().is_some());
            let serves = |squad| (0..PLATOON).any(|number| battle.can_be_a_soldier(squad, number));
            prop_assert!((0..battle.squads()).any(serves));
        }

        #[test]
        fn whoever_a_leader_rallies_stays_while_the_others_run_on(
            mut battle in a_platoon_of(Just(PLATOON)), seed: u64,
            squads_run in prop::collection::vec(any::<bool>(), 4),
            close in prop::collection::vec(prop::bool::weighted(0.7), PLATOON),
            metres in 0.0..RALLIES_WITHIN - 0.01, again in 0..4_usize,
        ) {
            let random = &mut SeededRandom::new(seed);
            battle.is_led_by_the_ai();
            for man in &mut battle.fighters {
                (man.spot, man.morale) = (OTHERS, with(100.0));
                man.flees = man.role.squad().is_some_and(|squad| squads_run[squad]);
            }
            battle.fighters[0].spot = HERE;
            a_second_of_the_fight(&mut battle, random);
            let ran: Vec<bool> = battle.fighters.iter().map(|man| man.flees).collect();

            // The Platoon Leader runs over to some of them, and then away again.
            for (man, close) in battle.fighters.iter_mut().zip(&close).skip(1) {
                man.spot = if *close { away(HERE, metres, 0.0) } else { OTHERS };
            }
            a_second_of_the_fight(&mut battle, random);
            battle.fighters[0].spot = FAR;
            for _ in 0..5 {
                for (index, man) in battle.fighters.iter().enumerate() {
                    prop_assert_eq!(man.flees, ran[index] && !close[index], "{:?}", man.role);
                }
                a_second_of_the_fight(&mut battle, random);
            }
            // Once half of a squad runs again, all of it does.
            if !battle.is_running(again) {
                while !battle.is_running(again) {
                    let mut men = battle.fighters.iter_mut();
                    let stands = |man: &&mut Fighter| man.role == Role::Finn(again) && !man.flees;
                    men.find(stands).expect("some of them stand").runs();
                }
                battle.it_spreads();
                prop_assert_eq!(battle.strength(again), 0);
            }
        }
    }
}
