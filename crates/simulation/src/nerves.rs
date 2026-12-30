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
                .filter(|player| player.by_hand && !player.fallen)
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
        ran > 0 && ran >= self.strength(squad)
    }

    /// Men of a squad who have left it out of fear.
    pub fn men_running(&self, squad: usize) -> usize {
        self.count(|man| man.role == Role::Finn(squad) && man.flees && !man.fallen)
    }

    /// Whether more of the platoon's men have run than are left.
    pub(crate) fn has_run(&self) -> bool {
        let ran = self.count(|man| man.flees && !man.fallen);
        ran > 0 && ran >= self.count(|man| man.can_fight() && man.role.is_led())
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
    use crate::tank::{Tank, TankState};

    const SECOND: u64 = War::STEPS_PER_SECOND as u64;

    /// A full platoon, whose men all have this much Morale and see no reason to change.
    fn platoon(trust: i32, supply: f32) -> Battle {
        let usual = Morale::usual(trust, supply);
        let random = &mut SeededRandom::new(1);
        let mut battle = Battle::in_the_sector(PLATOON, usual, Nerves::new(usual, 0), random);
        for man in &mut battle.fighters {
            man.morale = usual;
        }
        battle
    }

    const EVERYONE: [usize; 4] = [7, 10, 7, 10];

    fn some_run(battle: &mut Battle, squad: usize, men: usize) {
        let its_men = battle.fighters.iter_mut();
        let its_men = its_men.filter(|man| man.role == Role::Finn(squad));
        its_men.take(men).for_each(Fighter::runs);
    }

    fn running(battle: &Battle) -> [usize; 4] {
        [0, 1, 2, 3].map(|squad| battle.men_running(squad))
    }

    #[test]
    fn a_squad_follows_once_half_of_it_has_run() {
        let mut battle = platoon(50, 1.0);
        battle.it_spreads();
        assert_eq!((running(&battle), battle.squads_running()), ([0; 4], 0));
        some_run(&mut battle, 1, 4);
        battle.it_spreads();
        assert_eq!(
            (running(&battle), battle.squads_running()),
            ([0, 4, 0, 0], 0)
        );
        assert_eq!(battle.mood(1), Some(Mood::Steady));
        some_run(&mut battle, 1, 5);
        battle.it_spreads();
        assert_eq!(
            (running(&battle), battle.squads_running()),
            ([0, 10, 0, 0], 1)
        );
        assert_eq!(battle.mood(1), Some(Mood::Breaking));
    }

    #[test]
    fn the_platoon_follows_once_most_squads_have_run() {
        let mut battle = platoon(50, 1.0);
        some_run(&mut battle, 0, 4);
        some_run(&mut battle, 2, 4);
        battle.it_spreads();
        assert_eq!(
            (running(&battle), battle.squads_running()),
            ([7, 0, 7, 0], 2)
        );
        some_run(&mut battle, 3, 5);
        battle.it_spreads();
        assert_eq!((running(&battle), battle.squads_running()), (EVERYONE, 4));
        // The sergeant and the runners go with them.
        assert_eq!(battle.count(|man| man.can_fight()), 1);
        assert!(!battle.leader().flees);
    }

    #[test]
    fn the_platoon_has_run_once_more_are_gone_than_left() {
        let mut battle = platoon(50, 1.0);
        assert!(!battle.has_run());
        // 18 of the 37 whom the Platoon Leader commands, and then one more.
        some_run(&mut battle, 1, 10);
        some_run(&mut battle, 3, 8);
        assert!(!battle.has_run());
        some_run(&mut battle, 3, 9);
        assert!(battle.has_run());
    }

    #[test]
    fn a_squad_that_has_fallen_is_not_running() {
        let mut battle = platoon(50, 1.0);
        for man in &mut battle.fighters {
            man.fallen = man.role == Role::Finn(1);
        }
        assert_eq!((battle.squads_running(), battle.mood(1)), (0, None));
        some_run(&mut battle, 0, 4);
        battle.it_spreads();
        assert_eq!(running(&battle), [7, 0, 0, 0]);
    }

    #[test]
    fn men_under_shells_run_until_it_is_quiet() {
        let random = &mut SeededRandom::new(1);
        let mut battle = platoon(0, 0.0);
        battle.fighters[0].spot = Spot::new(0.0, 500.0);
        let mut events = Vec::new();
        let mut now = 0;
        while running(&battle) != EVERYONE {
            let shell = Spot::new(0.0, -500.0);
            battle.nerves.as_mut().unwrap().shell_lands(shell);
            battle.feel(now, random, &mut events);
            now += SECOND;
            assert!(now < 3_600 * SECOND, "nobody runs");
        }
        let times = |event| events.iter().filter(|it| **it == event).count();
        assert_eq!((times(Event::MenRan), times(Event::SquadRan)), (1, 4));

        battle.nerves.as_mut().unwrap().usual = Morale::usual(50, 1.0);
        battle.feel(now + 1, random, &mut events);
        for man in &mut battle.fighters {
            man.morale = Morale::usual(50, 1.0);
        }
        assert_eq!(running(&battle), EVERYONE);
        battle.feel(now + SECOND, random, &mut events);
        assert_eq!(running(&battle), [0; 4]);
        assert_eq!(events.len(), 5);
    }

    #[test]
    fn a_leader_close_by_brings_men_back_under_shells() {
        let random = &mut SeededRandom::new(1);
        let mut battle = platoon(50, 1.0);
        let leader = battle.leader().spot;
        for (index, away) in [(1, 7.0), (2, 9.0)] {
            let man = &mut battle.fighters[index];
            man.spot = Spot::new(leader.x, leader.z + away);
            man.morale = Morale::usual(0, 0.0);
            man.runs();
        }
        for second in 0..10 {
            battle
                .nerves
                .as_mut()
                .unwrap()
                .shell_lands(Spot::new(0.0, -500.0));
            battle.feel(second * SECOND, random, &mut Vec::new());
        }
        assert!(!battle.fighters[1].flees);
        assert!(battle.fighters[2].flees);
        // The other one is only steadied.
        assert!((battle.fighters[2].morale.left() - 37.0).abs() < 0.01);
    }

    #[test]
    fn men_who_see_someone_fall_lose_heart_once() {
        let random = &mut SeededRandom::new(1);
        let mut battle = platoon(50, 1.0);
        let at = Spot::new(0.0, 200.0);
        for (index, away) in [(1, 0.0), (2, 10.0), (3, 11.0)] {
            battle.fighters[index].spot = Spot::new(at.x + away, at.z);
        }
        battle.fighters[1].fallen = true;
        battle.feel(0, random, &mut Vec::new());
        let left = |battle: &Battle, index: usize| battle.fighters[index].morale.left();
        assert!((left(&battle, 2) - 58.0).abs() < 0.01);
        assert_eq!(left(&battle, 3), 70.0);
        battle.feel(SECOND, random, &mut Vec::new());
        assert!((left(&battle, 2) - 58.0).abs() < 0.01);
    }

    #[test]
    fn a_tank_close_by_frightens_men_once_unless_a_gun_stands_with_them() {
        for (gun, left) in [(None, 59.5), (Some(false), 70.0), (Some(true), 59.5)] {
            let random = &mut SeededRandom::new(1);
            let mut battle = platoon(50, 1.0);
            let at = Spot::new(0.0, 200.0);
            for (index, away) in [(1, 20.0), (2, 21.0)] {
                battle.fighters[index].spot = Spot::new(at.x + away, at.z);
            }
            battle.works.tank_gun = gun.map(|lost| {
                let mut gun = crate::tank_gun::at_first(crate::Land::summa())[0].1;
                gun.lost = lost;
                gun
            });
            let mut tank = Tank::that_stays(at, 0);
            tank.state = TankState::Attacking;
            battle.tanks = vec![tank];
            for second in 0..5 {
                // Something is still going on, so nobody rests.
                let nerves = battle.nerves.as_mut().unwrap();
                nerves.shell_lands(Spot::new(0.0, -500.0));
                battle.feel(second * SECOND, random, &mut Vec::new());
            }
            assert!((battle.fighters[1].morale.left() - left).abs() < 0.01);
            assert_eq!(battle.fighters[2].morale.left(), 70.0);
        }
    }

    #[test]
    fn only_those_who_stand_are_glad_of_a_victory() {
        let mut battle = platoon(50, 1.0);
        some_run(&mut battle, 1, 10);
        assert_eq!(battle.morale().unwrap().left(), 70.0);
        battle.everyone_wins(0.0);
        let left = battle.morale().unwrap().left();
        assert!((left - (70.0 + 10.0 * 27.0 / 37.0)).abs() < 0.01);
    }

    #[test]
    fn those_who_ran_learn_as_much_as_those_who_stood() {
        let mut battle = platoon(50, 1.0);
        some_run(&mut battle, 1, 10);
        let mut fallen = battle.fighters.iter_mut();
        let fallen = fallen.find(|man| man.role == Role::Finn(0)).unwrap();
        fallen.runs();
        fallen.fallen = true;
        let alive = battle.alive();
        battle.everyone_wins(0.5);
        let learned =
            |man: &&Fighter| man.morale.experience() == battle.leader().morale.experience();
        assert!(battle.leader().morale.experience() > 0.0);
        assert_eq!(battle.fighters.iter().filter(learned).count(), alive);
    }

    proptest! {
        #[test]
        fn whoever_a_leader_rallies_stays_while_the_others_run_on(
            (trust, seed) in (50..=100, any::<u64>()),
            squads_run in prop::collection::vec(any::<bool>(), 4),
            close in prop::collection::vec(prop::bool::weighted(0.7), PLATOON),
            metres in 0.0..RALLIES_WITHIN - 0.01, again in 0..4_usize,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = platoon(trust, 1.0);
            for squad in (0..4).filter(|squad| squads_run[*squad]) {
                some_run(&mut battle, squad, PLATOON);
            }
            let (leader, far) = (Spot::new(0.0, 200.0), Spot::new(0.0, 500.0));
            // Shells fall somewhere else, so nobody comes back by himself.
            let a_second = |battle: &mut Battle, random: &mut SeededRandom| {
                battle.nerves.as_mut().unwrap().shell_lands(Spot::new(0.0, -500.0));
                battle.feel(0, random, &mut Vec::new());
            };
            for man in &mut battle.fighters {
                man.spot = far;
            }
            battle.fighters[0].spot = leader;
            a_second(&mut battle, random);
            let ran: Vec<bool> = battle.fighters.iter().map(|man| man.flees).collect();
            // The Platoon Leader runs over to some of them, and then away again.
            for (man, close) in battle.fighters.iter_mut().zip(&close).skip(1) {
                man.spot = if *close { Spot::new(leader.x + metres, leader.z) } else { far };
            }
            a_second(&mut battle, random);
            battle.fighters[0].spot = Spot::new(0.0, -200.0);
            for _ in 0..5 {
                for (index, man) in battle.fighters.iter().enumerate() {
                    prop_assert_eq!(man.flees, ran[index] && !close[index], "{:?}", man.role);
                }
                a_second(&mut battle, random);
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
