//! A man who runs from the enemy alone. Those of his own side who see him shout at him to stop, and shoot
//! once he has had his time to turn back.

use crate::SeededRandom;
use crate::battle::{Battle, Event, FINNISH_AIM, FURTHEST_SHOT, Fighter, NEXT_ROUND, Role};
use crate::war::steps_in;

/// How far behind the others of his squad someone is who runs, in metres.
pub(crate) const RUNS_FROM: f32 = 20.0;
/// How long he has to turn back once they have shouted.
pub(crate) const TIME_TO_TURN_BACK: u64 = steps_in(5);

impl Battle {
    /// Those who run alone are told to stop by whoever sees them. A man of the AI who still has his wits
    /// about him does.
    pub(crate) fn halts_those_who_run(
        &mut self,
        now: u64,
        random: &mut SeededRandom,
        events: &mut Vec<Event>,
    ) {
        for index in 0..self.fighters.len() {
            if !self.runs_alone(index) {
                self.fighters[index].halted_at = None;
                continue;
            }
            let man = self.fighters[index];
            if man.halted_at.is_some() || !self.is_seen_by_his_own(index) {
                continue;
            }
            self.fighters[index].halted_at = Some(now);
            if man.by_hand {
                events.push(Event::PlayerHalted);
                continue;
            }
            events.push(Event::Halted);
            self.fighters[index].flees = !random.chance(man.morale.part());
        }
    }

    /// Whether this man of a squad is going to the rear by himself while the others stay. Whoever leads
    /// the player's squad or has been sent off has his own reasons.
    pub(crate) fn runs_alone(&self, index: usize) -> bool {
        let man = &self.fighters[index];
        let Role::Finn(squad) = man.role else {
            return false;
        };
        // A man of the AI only leaves his post once his nerve has broken.
        let leaves = if man.by_hand {
            self.serves.is_some()
        } else {
            man.flees
        };
        let is_sent = man.on_a_job || man.delivery.is_some() || man.hunts.is_some();
        if !leaves || is_sent || man.fallen || !self.attack_underway() || self.squad_has_run(squad)
        {
            return false;
        }
        let others = self.others_of(squad, index);
        others.is_some_and(|others| man.spot.z - others.z > RUNS_FROM)
    }

    fn is_seen_by_his_own(&self, index: usize) -> bool {
        let man = &self.fighters[index];
        let within = self.is_seen_within(man).min(FURTHEST_SHOT);
        self.fighters.iter().enumerate().any(|(other, it)| {
            let is_his_own = it.role == Role::Leader || it.role.is_led();
            other != index
                && is_his_own
                && it.can_fight()
                && !it.flees
                && it.spot.distance(man.spot) <= within
        })
    }

    /// Whether he has had his time and still isn't coming back.
    pub(crate) fn may_be_shot(&self, index: usize, now: u64) -> bool {
        let man = &self.fighters[index];
        let has_had_his_time = man
            .halted_at
            .is_some_and(|at| now >= at + TIME_TO_TURN_BACK);
        has_had_his_time && man.spot.z >= man.was.z && !man.fallen && self.runs_alone(index)
    }

    /// The nearest runaway whom this man sees, if no enemy is closer to him.
    pub(crate) fn runaway_before(
        &self,
        by: usize,
        enemy: Option<usize>,
        now: u64,
    ) -> Option<usize> {
        let from = &self.fighters[by];
        if from.role.is_soviet() {
            return None;
        }
        let away = |index: usize| self.fighters[index].spot.distance(from.spot);
        let closest = enemy.map_or(FURTHEST_SHOT, away).min(FURTHEST_SHOT);
        let runaways = (0..self.fighters.len()).filter(|index| {
            *index != by
                && away(*index) < closest
                && away(*index) <= self.is_seen_within(&self.fighters[*index])
                && self.may_be_shot(*index, now)
        });
        runaways.min_by(|a, b| away(*a).total_cmp(&away(*b)))
    }

    pub(crate) fn shoots_at_a_runaway(
        &mut self,
        by: usize,
        at: usize,
        now: u64,
        random: &mut SeededRandom,
    ) {
        if !self.has_a_round(by, now) {
            return;
        }
        let fighter: Fighter = self.fighters[by];
        let next = random.pick(NEXT_ROUND) as f32 * fighter.kit.arm.takes();
        self.fires(by, now, Some(next as u64));
        self.fighters[by].heading = fighter.spot.heading_to(self.fighters[at].spot);
        self.shoot(
            fighter.spot,
            at,
            FINNISH_AIM * fighter.shoots(),
            now,
            random,
        );
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::arms::{Arm, Kit};
    use crate::battle::{PLATOON, Spot};
    use crate::morale::Morale;
    use crate::nerves::Nerves;

    const SQUAD: usize = 1;
    const HERE: Spot = Spot { x: 0.0, z: 100.0 };

    /// A platoon in a fight, whose men all stand at one place, and one man of a squad who isn't its
    /// leader, with his number there.
    fn fight() -> impl Strategy<Value = (Battle, usize)> {
        (any::<u64>(), 1..6_usize).prop_map(|(seed, number)| {
            let usual = Morale::usual(100, 1.0);
            let nerves = Nerves::new(usual, 0);
            let random = &mut SeededRandom::new(seed);
            let mut battle = Battle::in_the_sector(PLATOON, usual, nerves, random);
            battle.wave_fighting = true;
            for man in &mut battle.fighters {
                (man.spot, man.was) = (HERE, HERE);
            }
            let index = battle.men_of(SQUAD).nth(number).unwrap();
            (battle, index)
        })
    }

    /// Puts him this far behind the others, on his way further back.
    fn goes_back(battle: &mut Battle, index: usize, metres: f32) {
        let man = &mut battle.fighters[index];
        man.spot = Spot::new(HERE.x, HERE.z + metres);
        man.was = Spot::new(HERE.x, HERE.z + metres - 0.1);
    }

    fn shouted(battle: &mut Battle, now: u64) -> Vec<Event> {
        let mut events = Vec::new();
        battle.halts_those_who_run(now, &mut SeededRandom::new(now), &mut events);
        events
    }

    /// A man who runs: the player in the ranks, or a man of the AI whose nerve has broken.
    fn runs(battle: &mut Battle, index: usize, is_the_player: bool) {
        if is_the_player {
            battle.fighters[index].by_hand = true;
            battle.serves = Some(SQUAD);
        } else {
            battle.fighters[index].flees = true;
            // Nothing is left of the man's wits, so that he doesn't turn back.
            battle.fighters[index].morale = Morale::usual(0, 0.0).broken();
        }
    }

    proptest! {
        #[test]
        fn only_who_is_far_behind_his_squad_in_a_fight_is_told_to_stop(
            (mut battle, index) in fight(),
            metres in -60.0..90.0_f32,
            is_the_player in any::<bool>(),
            is_fighting in any::<bool>(),
        ) {
            prop_assume!((metres - RUNS_FROM).abs() > 0.1);
            runs(&mut battle, index, is_the_player);
            goes_back(&mut battle, index, metres);
            battle.wave_fighting = is_fighting;
            let events = shouted(&mut battle, 0);
            let is_told = is_fighting && metres > RUNS_FROM;
            prop_assert_eq!(battle.fighters[index].halted_at.is_some(), is_told);
            let told = if is_the_player { Event::PlayerHalted } else { Event::Halted };
            prop_assert_eq!(events, if is_told { vec![told] } else { vec![] });
        }

        #[test]
        fn nobody_stops_a_squad_that_runs_together(
            (mut battle, index) in fight(),
            metres in 30.0..90.0_f32,
        ) {
            let squad: Vec<usize> = battle.men_of(SQUAD).collect();
            for man in squad {
                runs(&mut battle, man, false);
                goes_back(&mut battle, man, metres);
            }
            shouted(&mut battle, 0);
            prop_assert!(!battle.runs_alone(index));
            prop_assert!(battle.fighters.iter().all(|man| man.halted_at.is_none()));
        }

        #[test]
        fn he_is_shot_only_once_his_time_is_up_and_he_doesnt_come_back(
            (mut battle, index) in fight(),
            metres in 30.0..60.0_f32,
            at in 0..1000_u64,
            later in 0..3 * TIME_TO_TURN_BACK,
            comes_back in any::<bool>(),
            is_the_player in any::<bool>(),
        ) {
            runs(&mut battle, index, is_the_player);
            goes_back(&mut battle, index, metres);
            shouted(&mut battle, at);
            if comes_back {
                battle.fighters[index].was.z += 1.0;
            }
            // Telling him again doesn't give him more time.
            shouted(&mut battle, at + later);
            let is_fair = !comes_back && later >= TIME_TO_TURN_BACK;
            prop_assert_eq!(battle.may_be_shot(index, at + later), is_fair);
            let friend = battle.men_of(SQUAD).next().unwrap();
            prop_assert_eq!(battle.runaway_before(friend, None, at + later), is_fair.then_some(index));
        }

        #[test]
        fn back_with_the_others_he_is_left_alone_and_gets_his_time_again(
            (mut battle, index) in fight(),
            metres in 30.0..60.0_f32,
        ) {
            runs(&mut battle, index, true);
            goes_back(&mut battle, index, metres);
            shouted(&mut battle, 0);
            goes_back(&mut battle, index, 0.0);
            shouted(&mut battle, TIME_TO_TURN_BACK);
            goes_back(&mut battle, index, metres);
            shouted(&mut battle, 2 * TIME_TO_TURN_BACK);
            prop_assert!(!battle.may_be_shot(index, 2 * TIME_TO_TURN_BACK));
        }

        #[test]
        fn a_man_of_the_ai_who_has_his_wits_about_him_turns_back(
            (mut battle, index) in fight(),
        ) {
            battle.fighters[index].flees = true;
            battle.fighters[index].morale = Morale::usual(100, 1.0).whole();
            goes_back(&mut battle, index, 40.0);
            shouted(&mut battle, 0);
            prop_assert!(!battle.fighters[index].flees);
        }

        #[test]
        fn who_is_sent_off_or_leads_the_squad_is_nobody_s_runaway(
            (mut battle, index) in fight(),
            metres in 30.0..60.0_f32,
            leads in any::<bool>(),
        ) {
            goes_back(&mut battle, index, metres);
            if leads {
                battle.fighters[index].by_hand = true;
                battle.led = Some(SQUAD);
            } else {
                runs(&mut battle, index, true);
                battle.fighters[index].on_a_job = true;
            }
            prop_assert!(!battle.runs_alone(index));
        }

        #[test]
        fn the_next_round_at_a_runaway_comes_sooner_from_a_weapon_that_loads_itself(
            (battle, index) in fight(),
            metres in 30.0..60.0_f32,
            now in 0..1000_u64,
            seed in any::<u64>(),
        ) {
            let by = battle.men_of(SQUAD).next().unwrap();
            let ready_in = |arm| {
                let mut battle = battle.clone();
                goes_back(&mut battle, index, metres);
                battle.fighters[by].kit = Kit::with(arm);
                battle.shoots_at_a_runaway(by, index, now, &mut SeededRandom::new(seed));
                battle.fighters[by].ready_at - now
            };
            let (bolt, loads_itself) = (ready_in(Arm::M27), ready_in(Arm::Svt38));
            prop_assert!(NEXT_ROUND.contains(&bolt));
            // A good part sooner, and not only a moment.
            prop_assert!(5 * loads_itself < 4 * bolt);
        }

        #[test]
        fn a_better_shot_hits_a_runaway_more_often_and_who_cannot_shoot_never_does(
            (battle, index) in fight(),
            metres in 30.0..60.0_f32,
            shooting in 0.5..1.0_f32,
            seed in 0..u64::MAX / 2,
        ) {
            let by = battle.men_of(SQUAD).next().unwrap();
            let hits = |shooting: f32| {
                let hits = (seed..seed + 400).filter(|seed| {
                    let mut battle = battle.clone();
                    goes_back(&mut battle, index, metres);
                    battle.fighters[by].skills.shooting = shooting;
                    let before = battle.fighters[index];
                    battle.shoots_at_a_runaway(by, index, 0, &mut SeededRandom::new(*seed));
                    let man = battle.fighters[index];
                    man.fallen || man.wounds != before.wounds
                });
                hits.count()
            };
            prop_assert_eq!(hits(0.0), 0);
            prop_assert!(hits(5.0 * shooting) > hits(shooting));
        }
    }
}
