//! Hand grenades, which squad leaders of both sides carry.

use crate::battle::{Battle, Shot, Spot, Weapon};
use crate::heavy_fire::Blow;
use crate::war::steps_in;
use crate::wounds::HitBy;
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
        if player.fallen || player.is_down() || player.ready_at > now {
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
            by_hand: index == self.player_index(),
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
            let is_free =
                man.can_fight() && !man.is_down() && man.ready_at <= now && !self.keeps_down(&man);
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
        let bursts: Vec<(Spot, bool)> = self
            .shots
            .iter()
            .filter(burst)
            .map(|shot| (shot.to, shot.by_hand))
            .collect();
        for (at, by_hand) in bursts {
            self.grenade_bursts(at, by_hand, random);
            self.crossfire
                .heavy
                .push((None, Blow::Grenade(at, by_hand)));
        }
    }

    pub(crate) fn grenade_bursts(&mut self, at: Spot, by_hand: bool, random: &mut SeededRandom) {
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
            man.may_fall(chance, HitBy::Grenade, random);
            let is_killed = man.fallen && man.role.is_soviet();
            self.killed_by_hand += u32::from(is_killed && by_hand);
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
            man.may_fall(chance, HitBy::Shell, random);
        }
        self.bursts_beside_them(at, throws);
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
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    use proptest::prelude::*;

    use super::*;
    use crate::Role;
    use crate::arms::{Arm, Kit};
    use crate::battle::FINDS_HIDDEN_WITHIN;
    use crate::ground::LINE;
    use crate::neighbours::Stranger;

    const SECOND: u64 = steps_in(1);
    const PLAYER: usize = 0;
    const MAN: usize = 1;

    fn stands(role: Role, spot: Spot) -> Fighter {
        let mut man = Fighter::new(role, spot, 0);
        man.kit = Kit::with(Arm::M27);
        man
    }

    /// The player and whoever else is there.
    fn scene(player: Spot, others: &[(Role, Spot)]) -> Battle {
        let mut battle = Battle::new(&mut SeededRandom::new(1));
        battle.fighters = vec![stands(Role::Leader, player)];
        let others = others.iter().map(|(role, spot)| stands(*role, *spot));
        battle.fighters.extend(others);
        battle
    }

    fn role(is_soviet: bool) -> Role {
        if is_soviet {
            Role::Soviet(0)
        } else {
            Role::Finn(0)
        }
    }

    fn looks(heading: f32, pitch: f32) -> Look {
        Look { heading, pitch }
    }

    proptest! {
        #[test]
        fn a_grenade_falls_to_the_ground_where_it_lands(
            pitch in -1.4..1.5_f32, high in 0.0..3.0_f32, more in 0.01..0.3_f32,
        ) {
            let metres = flies(pitch, high);
            prop_assert!((0.0..=FURTHEST).contains(&metres));
            if metres < FURTHEST {
                let seconds = metres / (THROWN_AT * pitch.cos());
                let above = high + THROWN_AT * pitch.sin() * seconds - GRAVITY * seconds * seconds / 2.0;
                prop_assert!(above.abs() < 0.02, "{above}");
                prop_assert!(flies(pitch, high + more) >= metres);
            }
            // The higher, the further, up to 45 degrees less what the thrower's own height gives.
            if pitch + more < FRAC_PI_4 - 0.15 {
                prop_assert!(flies(pitch + more, high) >= metres);
            }
            // From below the ground it flies as from the ground.
            prop_assert_eq!(flies(pitch, -high), flies(pitch, 0.0));
        }

        #[test]
        fn the_player_throws_where_they_look_while_they_can(
            x in -20..20_i8, z in -20..20_i8, heading in -PI..PI, pitch in -0.5..0.7_f32,
            grenades in 0..4_u32, fallen: bool, ready_at in 0..100_u64, now in 0..100_u64,
        ) {
            let from = Spot::new(f32::from(x), f32::from(z));
            let mut battle = scene(from, &[]);
            let player = &mut battle.fighters[PLAYER];
            (player.fallen, player.ready_at, player.kit.grenades) = (fallen, ready_at, grenades);
            player.wounds.bandaged_at = Some(500);
            let before = battle.clone();
            battle.player_throws(looks(heading, pitch), now);
            if fallen || ready_at > now || grenades == 0 {
                prop_assert_eq!(battle, before);
                return Ok(());
            }
            let [shot] = battle.shots() else { panic!("one throw") };
            let player = battle.player();
            prop_assert_eq!((shot.weapon, shot.from, shot.at), (Weapon::Grenade, from, now));
            let metres = flies(pitch, battle.player_eyes());
            prop_assert!((shot.to.distance(from) - metres).abs() < 1e-3);
            let off = (from.heading_to(shot.to) - heading).abs();
            prop_assert!(off.min(2.0 * PI - off) < 1e-3, "{off}");
            prop_assert_eq!(player.heading, from.heading_to(shot.to));
            prop_assert_eq!(player.kit.grenades, grenades - 1);
            prop_assert_eq!(player.wounds.bandaged_at, None);

            // Both hands are busy for a while.
            battle.player_throws(looks(heading, pitch), now + TAKES - 1);
            prop_assert_eq!(battle.shots().len(), 1);
            battle.player_throws(looks(heading, pitch), now + TAKES);
            prop_assert_eq!(battle.shots().len() as u32, grenades.min(2));
        }

        #[test]
        fn a_grenade_bursts_when_its_fuse_has_burned_down_and_not_again(
            thrown_at in 0..10_000_u64, is_soviet: bool, other_weapon: bool, seed: u64,
        ) {
            let (random, there) = (&mut SeededRandom::new(seed), Spot::new(0.0, 0.0));
            let far = Spot::new(10.0 * REACHES, 0.0);
            let mut battle = scene(far, &[(role(is_soviet), there), (role(is_soviet), far)]);
            let weapon = if other_weapon { Weapon::Rifle } else { Weapon::Grenade };
            battle.shots.push(Shot { from: far, to: there, weapon, at: thrown_at, ends_above: 0.0, by_hand: false });
            for now in thrown_at..=thrown_at + 2 * FUSE {
                battle.grenades_burst(now, random);
                let has_burst = !other_weapon && now >= thrown_at + FUSE;
                // Nobody survives one at his feet, on either side.
                prop_assert_eq!(battle.fighters[MAN].fallen, has_burst);
                let bursts = usize::from(has_burst);
                prop_assert_eq!(battle.crossfire.heavy.len(), bursts);
            }
            for unhurt in [PLAYER, MAN + 1] {
                prop_assert!(!battle.fighters[unhurt].fallen && battle.fighters[unhurt].wounds.hits == 0);
            }
        }

        #[test]
        fn every_enemy_whom_a_grenade_of_the_players_kills_is_counted(
            men in proptest::collection::vec((any::<bool>(), 0.0..6.0_f32), 0..6), by_hand: bool, seed: u64,
        ) {
            let who = |is_soviet| if is_soviet { Role::Soviet(0) } else { Role::Finn(0) };
            let men: Vec<_> = men.iter().map(|(is_soviet, x)| (who(*is_soviet), Spot::new(*x, 0.0))).collect();
            let mut battle = scene(Spot::new(0.0, -90.0), &men);
            battle.grenade_bursts(Spot::new(0.0, 0.0), by_hand, &mut SeededRandom::new(seed));
            let dead = battle.fighters.iter().filter(|man| man.fallen && man.role.is_soviet()).count();
            prop_assert_eq!(battle.killed_by_hand as usize, if by_hand { dead } else { 0 });
        }

        #[test]
        fn a_grenade_hits_whoever_is_close_and_walls_stop_most_of_it(
            decimetres in 0..60_u8, closer in 0.0..1.0_f32, seed: u64, who_is_in in 0..3_u8,
        ) {
            let in_front_of_the_trench = crate::Works::trench()[0].z;
            let after = |man: Spot, at: Spot| {
                let mut battle = scene(Spot::new(0.0, -90.0), &[(Role::Finn(0), man)]);
                battle.grenade_bursts(at, false, &mut SeededRandom::new(seed));
                let man = battle.fighters[MAN];
                (man.fallen, man.wounds)
            };
            let metres = f32::from(decimetres) / 10.0;
            let open = |metres| after(Spot::new(metres, 0.0), Spot::new(0.0, 0.0));
            let (hit, nearer) = (open(metres), open(metres * closer));
            prop_assert!(nearer.0 || !hit.0);
            // The walls make it as if he were so much further away.
            let short = metres * PAST_A_WALL;
            let (inside, outside) = (in_front_of_the_trench + short / 2.0, in_front_of_the_trench - short / 2.0);
            let (man, at) = match who_is_in {
                0 => (Spot::new(0.0, inside), Spot::new(0.0, outside - 1e-3)),
                1 => (Spot::new(0.0, outside - 1e-3), Spot::new(0.0, inside)),
                _ => (Spot::new(0.0, LINE), Spot::new(short, LINE)),
            };
            if who_is_in == 2 {
                prop_assert_eq!(after(man, at), hit);
            }
            // There, he is no safer than a little closer by, and no worse off than a little further away.
            let further = open(metres + 0.1);
            prop_assert!(after(man, at).0 || !further.0);
            let nearer = open((metres - 0.1).max(0.0));
            prop_assert!(nearer.0 || !after(man, at).0);
        }

        #[test]
        fn a_grenade_hits_as_many_as_if_it_hit_everyone_so_close(seed: u64) {
            const MEN: usize = 2_000;
            const WITHIN: f32 = 3.0 * REACHES;
            let random = &mut SeededRandom::new(seed);
            let men: Vec<_> = (0..MEN)
                .map(|_| {
                    let (metres, way) = (WITHIN * random.between(0.0, 1.0).sqrt(), random.between(0.0, 2.0 * PI));
                    (Role::Soviet(0), Spot::new(metres * way.sin(), metres * way.cos()))
                })
                .collect();
            let mut battle = scene(Spot::new(0.0, -90.0), &men);
            battle.grenade_bursts(Spot::new(0.0, 0.0), false, random);
            let fell = battle.fighters.iter().filter(|it| it.fallen).count() as f32 / MEN as f32;
            prop_assert!((fell - (REACHES / WITHIN).powi(2)).abs() < 0.045, "{fell}");
        }
    }

    /// What a squad leader has before him.
    #[derive(Clone, Copy, Debug)]
    struct Before {
        is_soviet: bool,
        /// To the enemy, and from the enemy to a friend of his.
        metres: f32,
        friend: f32,
        grenades: u32,
        /// Whether these belong to another fight.
        strange_enemy: bool,
        strange_friend: bool,
        friend_fell: bool,
        is_busy: bool,
        flees: bool,
        /// Whether his squad was told to keep down. Only Finnish squads are.
        is_down: bool,
    }

    fn before() -> impl Strategy<Value = Before> {
        // Quarters of a metre, and often exactly at a limit.
        let quarters = |limits: &'static [f32]| {
            prop_oneof![
                2 => (4..=160_u8).prop_map(|it| f32::from(it) / 4.0),
                1 => prop::sample::select(limits),
            ]
        };
        let metres = quarters(&[
            TOO_CLOSE,
            TOO_CLOSE - 0.25,
            FINDS_HIDDEN_WITHIN,
            FINDS_HIDDEN_WITHIN + 0.25,
            THROWS_WITHIN,
            THROWS_WITHIN + 0.25,
        ]);
        let friend = quarters(&[TOO_CLOSE, TOO_CLOSE - 0.25]);
        let rarely = || prop::bool::weighted(0.15);
        (
            any::<[bool; 4]>(),
            metres,
            friend,
            0..4_u32,
            rarely(),
            rarely(),
            rarely(),
        )
            .prop_map(
                |(
                    [is_soviet, strange_enemy, strange_friend, friend_fell],
                    metres,
                    friend,
                    grenades,
                    is_busy,
                    flees,
                    is_down,
                )| {
                    Before {
                        is_soviet,
                        metres,
                        friend,
                        grenades,
                        strange_enemy,
                        strange_friend,
                        friend_fell,
                        is_busy,
                        flees,
                        is_down,
                    }
                },
            )
    }

    proptest! {
        #[test]
        fn squad_leaders_throw_at_enemies_close_by_but_not_at_their_own(it in before(), seed: u64) {
            let random = &mut SeededRandom::new(seed);
            // The player is out of it, far behind.
            let mut battle = scene(Spot::new(0.0, 90.0), &[(role(it.is_soviet), Spot::new(0.0, 0.0))]);
            battle.fighters[PLAYER].kit.grenades = 5;
            battle.fighters[PLAYER].fallen = true;
            let enemy = Spot::new(0.0, -it.metres);
            // Beside the enemy, so that he is never closer to the thrower.
            let friend = Spot::new(it.friend, -it.metres);
            for (is_soviet, spot, is_strange, fallen) in [
                (!it.is_soviet, enemy, it.strange_enemy, false),
                (it.is_soviet, friend, it.strange_friend, it.friend_fell),
            ] {
                if is_strange {
                    battle.crossfire.strangers.push(Stranger::in_the_open(spot, is_soviet));
                } else {
                    let mut man = stands(role(is_soviet), spot);
                    man.fallen = fallen;
                    battle.fighters.push(man);
                }
            }
            let man = &mut battle.fighters[MAN];
            (man.kit.grenades, man.flees) = (it.grenades, it.flees);
            battle.down[0] = it.is_down;
            // Whoever keeps down doesn't throw, and is only found from close by. Strangers aren't of his squad.
            let is_hidden = it.is_down && it.is_soviet && !it.strange_enemy && it.metres > FINDS_HIDDEN_WITHIN;
            let keeps_down = it.is_down && !it.is_soviet || is_hidden;
            let man = &mut battle.fighters[MAN];
            // Long enough that nobody waits by chance alone.
            let lasts = 200 * SECOND;
            if it.is_busy {
                man.ready_at = lasts;
            }
            (0..lasts).for_each(|now| battle.squad_leaders_throw(now, random));

            let is_safe = it.friend >= TOO_CLOSE || it.friend_fell && !it.strange_friend;
            let in_reach = (TOO_CLOSE..=THROWS_WITHIN).contains(&it.metres);
            let throws = in_reach && is_safe && !it.is_busy && !it.flees && !keeps_down;
            let thrown = battle.shots();
            prop_assert_eq!(thrown.len() as u32, if throws { it.grenades } else { 0 }, "{:?}", it);
            // The further, the less exactly.
            let off = MISSES_BY * it.metres / THROWS_WITHIN;
            for shot in thrown {
                prop_assert_eq!(shot.from, Spot::new(0.0, 0.0));
                prop_assert!((shot.to.x - enemy.x).abs() <= off + 1e-3 && (shot.to.z - enemy.z).abs() <= off + 1e-3);
            }
            let times: Vec<_> = thrown.iter().map(|it| it.at).collect();
            prop_assert!(times.windows(2).all(|pair| pair[1] >= pair[0] + TAKES));
            prop_assert!(times.iter().all(|at| at.is_multiple_of(SECOND)));
        }

        #[test]
        fn a_leader_misses_to_every_side_and_by_more_the_further_he_throws(
            metres in TOO_CLOSE..THROWS_WITHIN, seed: u64,
        ) {
            const THROWS: usize = 400;
            let random = &mut SeededRandom::new(seed);
            let enemy = Spot::new(0.0, -metres);
            let mut battle = scene(Spot::new(0.0, 90.0), &[(Role::Finn(0), Spot::new(0.0, 0.0)), (Role::Soviet(0), enemy)]);
            battle.fighters[MAN].kit.grenades = THROWS as u32;
            // Twice as long as it takes him on average.
            let seconds = (2.0 * THROWS as f32 / super::THROWS) as u64;
            for second in 0..seconds {
                let now = second * SECOND;
                battle.fighters[MAN].ready_at = now;
                battle.squad_leaders_throw(now, random);
            }
            prop_assert_eq!(battle.shots().len(), THROWS);
            let most = MISSES_BY * metres / THROWS_WITHIN;
            for misses in [|to: Spot, at: Spot| to.x - at.x, |to: Spot, at: Spot| to.z - at.z] {
                let off = battle.shots().iter().map(|shot| misses(shot.to, enemy) / most);
                let (least, furthest) = (off.clone().fold(0.0, f32::min), off.fold(0.0, f32::max));
                // Only one set of 400 throws in a billion leaves the last tenth on a side empty.
                prop_assert!((-1.01..-0.9).contains(&least) && (0.9..1.01).contains(&furthest), "{least} {furthest}");
            }
        }

        #[test]
        fn only_the_ai_throws_by_itself(is_soviet: bool, seed: u64) {
            let mut battle = scene(Spot::new(0.0, 0.0), &[(Role::Soviet(0), Spot::new(0.0, -2.0 * TOO_CLOSE))]);
            // Without grenades of their own, nobody throws at the player either.
            battle.fighters[PLAYER].kit.grenades = u32::from(!is_soviet);
            let random = &mut SeededRandom::new(seed);
            (0..200 * SECOND).for_each(|now| battle.squad_leaders_throw(now, random));
            prop_assert!(battle.shots().is_empty());
        }

        #[test]
        fn splinters_hit_only_whom_they_can_reach(
            metres in 0.0..60.0_f32, throws in 0.2..3.0_f32, walks: bool, state in 0..4_u8, seed: u64,
        ) {
            let at = Spot::new(0.0, 0.0);
            let scene = |metres: f32, walks: bool| {
                let mut battle = scene(Spot::new(0.0, 90.0), &[(Role::Soviet(0), Spot::new(metres, 0.0))]);
                // The player lies dead far away.
                battle.fighters[PLAYER].fallen = true;
                battle.fighters[MAN].was.x += if walks { 0.1 } else { 0.0 };
                battle
            };
            let hits = |mut battle: Battle, throws| {
                let before = battle.fighters[MAN];
                battle.splinters_fly(at, throws, &mut SeededRandom::new(seed));
                let man = battle.fighters[MAN];
                (man.wounds != before.wounds || man.fallen != before.fallen, man.fallen)
            };
            let battle = scene(metres, walks);
            let reaches = battle.splinters_reach(at, throws);
            let (is_hit, fell) = hits(battle, throws);
            prop_assert!(reaches || !is_hit);
            prop_assert!(hits(scene(0.0, walks), throws).1);
            prop_assert!(!scene(100.0 * throws, walks).splinters_reach(at, throws));
            // Closer by, on his feet or from a bigger shell, it is no better.
            prop_assert!(hits(scene(metres / 2.0, walks), throws).1 || !fell);
            prop_assert!(hits(scene(metres, true), throws).1 || !fell);
            prop_assert!(hits(scene(metres, walks), 2.0 * throws).1 || !fell);
            // One that throws twice as far hits a man there as another does at half the distance.
            let (twice, half) = (scene(metres, walks), scene(metres / 2.0, walks));
            prop_assert_eq!(twice.splinters_reach(at, 2.0 * throws), half.splinters_reach(at, throws));
            prop_assert_eq!(hits(twice, 2.0 * throws), hits(half, throws));

            // The dead and those who are away are left alone, right where it bursts too.
            let mut gone = scene(0.0, walks);
            let man = &mut gone.fighters[MAN];
            if state > 0 {
                man.is_nobody();
                man.fallen = state == 1;
            } else {
                man.fallen = true;
            }
            prop_assert!(!gone.splinters_reach(at, throws));
            let before = gone.clone();
            gone.splinters_fly(at, throws, &mut SeededRandom::new(seed));
            gone.grenade_bursts(at, false, &mut SeededRandom::new(seed));
            prop_assert_eq!(gone, before);
        }

        #[test]
        fn a_grenade_thrown_straight_up_comes_back_down(high in 0.0..3.0_f32) {
            prop_assert!(flies(FRAC_PI_2, high) < 0.01);
            prop_assert!(flies(-FRAC_PI_2, high) < 0.01);
        }
    }
}
