//! Hand grenades, which squad leaders of both sides carry.

use crate::battle::{Battle, Shot, Spot, Weapon};
use crate::heavy_fire::Blow;
use crate::war::steps_in;
use crate::{Fighter, Look, SeededRandom};

/// How long the fuse of a stick grenade burns.
pub(crate) const FUSE: u64 = steps_in(5);
/// How far it can be thrown, in metres, and how fast it leaves the hand for that, in metres a second.
const FURTHEST: f32 = 37.0;
const THROWN_AT: f32 = 19.0;
const GRAVITY: f32 = 9.81;
/// It hits as many men as if it hit everyone this close, in metres. Trees are no help so close to it, and
/// hardly anyone beyond 10 metres is harmed.
const REACHES: f32 = 5.0;
/// How much of that is left if it bursts in a trench or someone is in one. Trenches bend every few metres, so
/// their walls stop most splinters.
const PAST_A_WALL: f32 = 0.2;
/// The AI throws it when an enemy is no further off than this, and not at its own feet.
const THROWS_WITHIN: f32 = 30.0;
const TOO_CLOSE: f32 = 10.0;
/// Chance in each second that someone who could throw one does.
const THROWS: f32 = 0.2;
/// How far off it lands at most for a throw as far as that.
const MISSES_BY: f32 = 4.0;
/// How long a throw takes.
const TAKES: u64 = steps_in(3);

impl Battle {
    /// The player throws a grenade where they look: the higher, the further, up to 45 degrees.
    pub(crate) fn player_throws(&mut self, look: Look, now: u64) {
        let index = self.player_index();
        let player = self.fighters[index];
        if player.fallen || player.ready_at > now {
            return;
        }
        let metres = flies(look.pitch, self.player_eyes());
        let (sin, cos) = look.heading.sin_cos();
        let to = Spot::new(player.spot.x - sin * metres, player.spot.z - cos * metres);
        self.throws(index, to, now);
    }

    fn throws(&mut self, index: usize, to: Spot, now: u64) {
        let man = &mut self.fighters[index];
        let Some(left) = man.kit.grenades.checked_sub(1) else {
            return;
        };
        man.kit.grenades = left;
        man.ready_at = now + TAKES;
        man.wounds.bandaged_at = None;
        man.heading = man.spot.heading_to(to);
        self.shots.push(Shot {
            from: man.spot,
            to,
            weapon: Weapon::Grenade,
            at: now,
            ends_above: 0.0,
        });
    }

    /// Squad leaders of the AI throw theirs at enemies close by, but not where their own men are.
    pub(crate) fn squad_leaders_throw(&mut self, now: u64, random: &mut SeededRandom) {
        if !now.is_multiple_of(steps_in(1)) {
            return;
        }
        let player = self.player_index();
        for index in 0..self.fighters.len() {
            let man = self.fighters[index];
            let is_free = man.can_fight() && man.ready_at <= now && !self.keeps_down(&man);
            if index == player || man.kit.grenades == 0 || !is_free {
                continue;
            }
            let own = self.nearest_enemy(man.role, man.spot);
            let stranger = self
                .stranger_before(&man, own, &self.muzzle_of(index))
                .map(|(at, _)| at);
            let there = match (stranger, own) {
                (Some(stranger), _) => self.crossfire.strangers[stranger].spot,
                (None, Some(enemy)) => self.fighters[enemy].spot,
                (None, None) => continue,
            };
            let metres = there.distance(man.spot);
            let is_safe = !self.has_friends_at(&man, there);
            let in_reach = (TOO_CLOSE..=THROWS_WITHIN).contains(&metres);
            if !in_reach || !is_safe || !random.chance(THROWS) {
                continue;
            }
            let off = MISSES_BY * metres / THROWS_WITHIN;
            let to = Spot::new(
                there.x + random.between(-off, off),
                there.z + random.between(-off, off),
            );
            self.throws(index, to, now);
        }
    }

    fn has_friends_at(&self, man: &Fighter, there: Spot) -> bool {
        let is_friend = |other: &Fighter| {
            !other.fallen
                && other.is_here()
                && other.role.is_soviet() == man.role.is_soviet()
                && other.spot.distance(there) < TOO_CLOSE
        };
        let mut strangers = self.crossfire.strangers.iter();
        let is_friend_elsewhere = strangers.any(|other| {
            other.is_soviet == man.role.is_soviet() && other.spot.distance(there) < TOO_CLOSE
        });
        self.count(is_friend) > 0 || is_friend_elsewhere
    }

    /// A grenade hits whoever is close when its fuse has burned down, on either side.
    pub(crate) fn grenades_burst(&mut self, now: u64, random: &mut SeededRandom) {
        let burst = |shot: &&Shot| shot.weapon == Weapon::Grenade && shot.at + FUSE == now;
        let bursts: Vec<Spot> = self
            .shots
            .iter()
            .filter(burst)
            .map(|shot| shot.to)
            .collect();
        for at in bursts {
            self.grenade_bursts(at, random);
            self.crossfire.heavy.push((None, Blow::Grenade(at)));
        }
    }

    pub(crate) fn grenade_bursts(&mut self, at: Spot, random: &mut SeededRandom) {
        let is_dug_in = |spot: Spot| self.works.is_dug_in(spot);
        let lands_in_a_trench = is_dug_in(at);
        let walls: Vec<bool> = self
            .fighters
            .iter()
            .map(|man| is_dug_in(man.spot))
            .collect();
        for (man, is_dug_in) in self.fighters.iter_mut().zip(walls) {
            if man.fallen || !man.is_here() {
                continue;
            }
            let reach = if is_dug_in || lands_in_a_trench {
                REACHES * PAST_A_WALL
            } else {
                REACHES
            };
            let chance = (-(man.spot.distance(at) / reach).powi(2)).exp();
            man.may_fall(chance, random);
        }
    }

    /// Whatever bursts here hits men this far compared with a shell of 76 mm.
    /// Whether anyone here can be hit by the splinters of a shell that bursts there.
    pub(crate) fn splinters_reach(&self, at: Spot, throws: f32) -> bool {
        let mut here = self.fighters.iter().filter(|it| !it.fallen && it.is_here());
        here.any(|man| {
            let cover = self.works.cover_at(man.spot);
            cover.hit_by_a_shell(man.spot.distance(at) / throws, man.spot != man.was) > 0.0
        })
    }

    pub(crate) fn splinters_fly(&mut self, at: Spot, throws: f32, random: &mut SeededRandom) {
        for man in &mut self.fighters {
            if man.fallen || !man.is_here() {
                continue;
            }
            let cover = self.works.cover_at(man.spot);
            let on_his_feet = man.spot != man.was;
            let chance = cover.hit_by_a_shell(man.spot.distance(at) / throws, on_his_feet);
            man.may_fall(chance, random);
        }
    }
}

/// How far a grenade flies that is thrown at this angle from this high.
fn flies(pitch: f32, high: f32) -> f32 {
    let (sin, cos) = pitch.sin_cos();
    let up = THROWN_AT * sin;
    let seconds = (up + (up * up + 2.0 * GRAVITY * high.max(0.0)).sqrt()) / GRAVITY;
    (THROWN_AT * cos * seconds).min(FURTHEST)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Role;
    use crate::arms::{Arm, Kit};

    /// The player with grenades, and a squad leader of theirs beside them.
    fn throwers() -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters.truncate(2);
        for (man, x) in battle.fighters.iter_mut().zip([0.0, 5.0]) {
            (man.spot, man.was) = (Spot::new(x, 0.0), Spot::new(x, 0.0));
            man.kit = Kit::with(Arm::M27).of_a_leader();
        }
        battle
    }

    fn soviet_at(battle: &mut Battle, spot: Spot) {
        battle.fighters.push(Fighter::new(Role::Soviet(0), spot, 0));
    }

    fn looks(pitch: f32) -> Look {
        Look {
            heading: 0.0,
            pitch,
            sights: false,
        }
    }

    #[test]
    fn a_grenade_flies_further_the_higher_it_is_thrown() {
        let flights = [-1.0, -0.3, 0.0, 0.2, 0.5].map(|pitch| flies(pitch, 1.6));
        assert!(
            flights.is_sorted_by(|less, more| less < more),
            "{flights:?}"
        );
        assert!((flights[2] - 10.85).abs() < 0.05, "{}", flights[2]);
        assert_eq!(flies(0.78, 1.6), FURTHEST);
        assert!(flies(1.5, 1.6) < 10.0);
    }

    #[test]
    fn the_player_throws_where_they_look_until_they_have_none_left() {
        let mut battle = throwers();
        battle.player_throws(looks(0.0), 1);
        let shot = battle.shots()[0];
        assert_eq!(
            (shot.weapon, shot.from),
            (Weapon::Grenade, Spot::new(0.0, 0.0))
        );
        assert!((shot.to.z + flies(0.0, 1.6)).abs() < 1e-3 && shot.to.x.abs() < 1e-3);
        // Both hands are busy for a while.
        battle.player_throws(looks(0.0), 2);
        assert_eq!(battle.shots().len(), 1);
        battle.player_throws(looks(0.0), 1 + TAKES);
        battle.player_throws(looks(0.0), 1 + 2 * TAKES);
        assert_eq!((battle.shots().len(), battle.player().kit.grenades), (2, 0));
    }

    #[test]
    fn a_grenade_bursts_after_five_seconds_and_hits_whoever_is_close() {
        let random = &mut SeededRandom::new(1);
        let mut battle = throwers();
        let there = Spot::new(0.0, -flies(0.0, 1.6));
        for metres in [0.2, 30.0] {
            soviet_at(&mut battle, Spot::new(there.x + metres, there.z));
        }
        battle.player_throws(looks(0.0), 0);
        for now in 0..FUSE {
            battle.grenades_burst(now, random);
            assert!(!battle.fighters[2].fallen);
        }
        battle.grenades_burst(FUSE, random);
        let hurt = |man: usize| battle.fighters[man].fallen || battle.fighters[man].wounds.hits > 0;
        assert!(hurt(2) && !hurt(3) && !hurt(0));
    }

    #[test]
    fn squad_leaders_throw_at_enemies_close_by_but_not_at_their_own() {
        let throws = |metres: f32, change: fn(&mut Battle)| {
            let random = &mut SeededRandom::new(1);
            let mut battle = throwers();
            soviet_at(&mut battle, Spot::new(5.0, -metres));
            change(&mut battle);
            (0..steps_in(60)).for_each(|now| battle.squad_leaders_throw(now, random));
            let near = |shot: &Shot| shot.to.distance(Spot::new(5.0, -metres)) < 1.5 * MISSES_BY;
            assert!(battle.shots().iter().all(near));
            assert_eq!(battle.player().kit.grenades, 2);
            battle.shots().len()
        };
        assert_eq!(throws(20.0, |_| {}), 2);
        assert_eq!(throws(8.0, |_| {}), 0);
        assert_eq!(throws(31.0, |_| {}), 0);
        assert_eq!(
            throws(20.0, |battle| battle.fighters[1].kit.grenades = 0),
            0
        );
        let a_friend_is_there = |battle: &mut Battle| {
            battle.fighters[0].spot = Spot::new(5.0, -15.0);
        };
        assert_eq!(throws(20.0, a_friend_is_there), 0);
    }
}
