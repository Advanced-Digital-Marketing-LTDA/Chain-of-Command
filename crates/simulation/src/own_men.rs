//! What becomes of someone who shoots a man of his own side. It depends on what the others saw.

use crate::battle::{Battle, Event, FURTHEST_SHOT, Role};
use crate::bullet::OwnHit;

/// Nobody hits a man of his own by accident from this close, in metres.
const POINT_BLANK: f32 = 15.0;

/// What the others make of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OwnMan {
    Accident,
    Murder,
}

/// Whoever hits one of his own from close by means it, and so does whoever does it again on the same day.
fn looks_like(metres: f32, seen_before: u32) -> OwnMan {
    if metres <= POINT_BLANK || seen_before > 0 {
        OwnMan::Murder
    } else {
        OwnMan::Accident
    }
}

impl Battle {
    /// Whoever has been seen to hit a man of his own side answers for it. A man of the AI who has murdered
    /// someone is led away. The player and the Platoon Leader are judged once the day is over.
    pub(crate) fn own_men_were_hit(&mut self, events: &mut Vec<Event>) {
        for hit in std::mem::take(&mut self.own_hits) {
            let Some(by) = self.who_fired(&hit) else {
                continue;
            };
            if !self.his_own_see_him(by) {
                continue;
            }
            let man = &mut self.fighters[by];
            let what = looks_like(hit.metres, man.own_men_hit);
            man.own_men_hit += 1;
            man.has_murdered |= what == OwnMan::Murder;
            if man.is_led_away() && man.role.is_soviet() {
                man.goes_back_home();
            }
            events.push(Event::OwnManHit {
                by_the_player: hit.by.by_hand,
                role: man.role,
                what,
            });
        }
    }

    /// What they did yesterday has been dealt with.
    pub(crate) fn own_men_are_dealt_with(&mut self) {
        for man in &mut self.fighters {
            (man.own_men_hit, man.has_murdered) = (0, false);
        }
    }

    fn who_fired(&self, hit: &OwnHit) -> Option<usize> {
        if hit.by.by_hand {
            return Some(self.player_index());
        }
        // Whoever has no name fires from a bunker or a tank.
        let mut men = self.fighters.iter();
        men.position(|man| hit.by.is_someone() && man.person == hit.by.person)
    }

    /// Whether anyone else of his side who still has his wits about him sees this man.
    pub(crate) fn his_own_see_him(&self, index: usize) -> bool {
        let man = &self.fighters[index];
        let within = self.is_seen_within(man).min(FURTHEST_SHOT);
        self.fighters.iter().enumerate().any(|(other, it)| {
            let is_a_witness = it.role == Role::Leader || it.role.is_led() || it.role.is_soviet();
            other != index
                && is_a_witness
                && it.role.is_soviet() == man.role.is_soviet()
                && it.can_fight()
                && it.is_here()
                && it.spot.distance(man.spot) <= within
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::battle::{Fighter, Spot};
    use crate::bullet::Shooter;
    use crate::people::Names;
    use crate::{Look, SeededRandom};

    const HERE: Spot = Spot { x: 0.0, z: 0.0 };

    /// One man, and another of his side so far away, or of the other side.
    fn two(role: Role, by_hand: bool, away: f32, is_an_enemy: bool) -> Battle {
        let mut battle = crate::aim::tests::alone();
        battle.fighters[0].is_nobody();
        let other = if role.is_soviet() == is_an_enemy {
            Role::Finn(0)
        } else {
            Role::Soviet(0)
        };
        let mut man = Fighter::new(role, HERE, 0);
        man.by_hand = by_hand;
        Names::default().name(&mut man.person);
        if by_hand {
            battle.serves = Some(0);
        }
        battle.fighters.push(man);
        let there = Spot::new(HERE.x, HERE.z + away);
        battle.fighters.push(Fighter::new(other, there, 0));
        battle
    }

    fn hits(battle: &mut Battle, metres: f32) -> Vec<Event> {
        let man = battle.fighters[1];
        let by = Shooter {
            person: man.person,
            is_soviet: man.role.is_soviet(),
            by_hand: man.by_hand,
        };
        battle.own_hits = vec![OwnHit { by, metres }];
        let mut events = Vec::new();
        battle.own_men_were_hit(&mut events);
        events
    }

    fn someone() -> impl Strategy<Value = (Role, bool)> {
        let who = prop_oneof![Just(Role::Finn(0)), Just(Role::Soviet(0))];
        (who, any::<bool>()).prop_map(|(role, by_hand)| (role, by_hand && !role.is_soviet()))
    }

    proptest! {
        #[test]
        fn whatever_the_player_fires_is_theirs_in_every_post(
            seed in any::<u64>(),
            (leads_the_platoon, leads_a_squad) in any::<(bool, bool)>(),
            metres in 6.0..15.0_f32,
        ) {
            let mut battle = two(Role::Finn(0), !leads_the_platoon, 5.0, false);
            if leads_the_platoon {
                battle.fighters[0] = Fighter::new(Role::Leader, HERE, 0);
                battle.fighters[1].is_nobody();
            } else if leads_a_squad {
                (battle.led, battle.serves) = (Some(0), None);
            }
            // The player looks towards -z.
            let friend = &mut battle.fighters[2];
            friend.spot = Spot::new(HERE.x, HERE.z - metres);
            (friend.was, friend.goal) = (friend.spot, friend.spot);
            // Someone has to see it.
            battle.fighters.push(Fighter::new(Role::Finn(0), Spot::new(HERE.x + 5.0, HERE.z), 0));
            let random = &mut SeededRandom::new(seed);
            let mut from_above = battle.clone();
            from_above.player_shoots(battle.fighters[2].spot, &[], 0, random);
            prop_assert!(from_above.player_has_fired());
            let pitch = (-0.7 / metres).atan();
            battle.player_fires(Look { heading: 0.0, pitch, sights: true }, 0, random);
            prop_assert!(battle.player_has_fired());
            for now in 1..20 {
                battle.bullets_fly(now, random);
            }
            let mut events = Vec::new();
            battle.own_men_were_hit(&mut events);
            let is_told = |event: &Event| matches!(event, Event::OwnManHit { by_the_player: true, .. });
            prop_assert!(events.len() == 1 && events.iter().all(is_told), "{:?}", events);
        }

        #[test]
        fn only_what_someone_of_his_own_sees_counts(
            (role, by_hand) in someone(),
            away in 1.0..200.0_f32,
            is_an_enemy in any::<bool>(),
            metres in 1.0..200.0_f32,
        ) {
            prop_assume!((away - FURTHEST_SHOT).abs() > 0.1);
            let mut battle = two(role, by_hand, away, is_an_enemy);
            let is_seen = !is_an_enemy && away < FURTHEST_SHOT;
            prop_assert_eq!(hits(&mut battle, metres).len(), usize::from(is_seen));
            prop_assert_eq!(battle.fighters[1].own_men_hit, u32::from(is_seen));
            // Nobody asks twice.
            prop_assert!(battle.own_hits.is_empty());
        }

        #[test]
        fn one_hit_from_afar_is_an_accident_and_anything_else_is_murder(
            (role, by_hand) in someone(),
            hit in prop::collection::vec(1.0..60.0_f32, 1..4),
        ) {
            prop_assume!(hit.iter().all(|metres| (metres - POINT_BLANK).abs() > 0.1));
            let mut battle = two(role, by_hand, 5.0, false);
            for (number, metres) in hit.into_iter().enumerate() {
                let events = hits(&mut battle, metres);
                let what = if number > 0 || metres < POINT_BLANK {
                    OwnMan::Murder
                } else {
                    OwnMan::Accident
                };
                let told = Event::OwnManHit { by_the_player: by_hand, role, what };
                prop_assert_eq!(events, vec![told]);
                let man = &battle.fighters[1];
                prop_assert_eq!(man.has_murdered, what == OwnMan::Murder);
                // The player fights on until the day is over.
                prop_assert_eq!(man.can_fight(), by_hand || what == OwnMan::Accident);
            }
        }
    }
}
