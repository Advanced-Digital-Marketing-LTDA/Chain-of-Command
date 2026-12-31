use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::{
    AIMED, ATTACK, BEHIND_THE_LINE, BETWEEN_WAVES, BREAKTHROUGH, COVERS_FROM, CUTTERS, EDGE,
    FIELD_EDGE, FINNISH_AIM, FIRST_WAVE, FURTHEST_SHOT, LIES_DOWN, MACHINE_GUN_RELOAD, MARCH,
    MEN_IN_A_WAVE, MEN_IN_THE_RESERVE, NEAREST_START, PLATOON, REAR, RIFLE_TAKES, SOVIET_AIM,
    SQUADS_OPEN_FIRE_WITHIN, STORM, WAVE_BREAKS_AT, WAVES,
};
use crate::day::is_dark;
use crate::footing::Footing;
use crate::ground::{BARBED_WIRE, CUTTING_TAKES, LINE, hit_by_shells};
use crate::platoon::Attackers;
use crate::sector::IN_THE_DARK;
use crate::shelling::{SHELLED_AREA, SHELLS_BEFORE_AN_ATTACK};
use crate::skill::{FINNS_ARE_BETTER_BY, grown};
use crate::tactics::FinnishDrill;
use crate::tank::{DRIVE, GUN_AIM, GUN_RELOAD, PAST_THE_LINE, SEES_ALONE_WITHIN, TANKS};
use crate::war::{DARK, steps_in};
use crate::{Cover, Ending, SeededRandom, Temperament};

/// How far the last attackers start behind the first.
const DEPTH: f32 = EDGE + NEAREST_START;
/// For how many pieces a wave lies in front of the barbed wire while a few men cut it.
const CUTS_THE_WIRE_FOR: u32 =
    (CUTTING_TAKES as u64).div_ceil(CUTTERS as u64 * UnitBattle::PIECE) as u32;

// Full detail knows where everyone stands. These make up for that. They were chosen so that both
// methods agree over 4,000 days, and have to be chosen again if the rules of combat change.

/// How much of the platoon's fire counts, because men aim at the same few attackers.
pub(crate) const PLATOON_FIRE: f32 = 0.95;
/// How much of that is left against attackers who run back.
const AT_THEIR_BACKS: f32 = 0.8;
/// The attackers' fire counts for more, because the nearest of them are closest to the line.
pub(crate) const ATTACKERS_FIRE: f32 = 1.32;
/// How much of that is left at night, because they only see where the platoon's shots flash.
const AT_FLASHES: f32 = 0.8;
/// How much more of the platoon's fire counts then, because each man aims at whoever is closest to him.
const AT_THE_NEAREST: f32 = 1.6;
/// How much of everyone's fire is left once the platoon has withdrawn into the trees.
const AFTER_WITHDRAWING: f32 = 0.57;
/// A tank's fire counts for more than one round of its machine gun, because it fires bursts and shells.
pub(crate) const TANK_FIRE: f32 = 3.5;
/// Chances for each piece of the battle: that a tank on its own is destroyed, that one with its
/// infantry is, and that a tank destroys a bunker.
pub(crate) const LONE_TANK_DESTROYED: f32 = 0.13;
const ESCORTED_TANK_DESTROYED: f32 = 0.017;
const BUNKER_DESTROYED: f32 = 0.017;
/// Chance that a man is lost between two attacks, as a Runner or to a stray shell.
const LOST_BETWEEN_ATTACKS: f32 = 0.55;
/// Chance for each piece that an attacker in the trench takes a man out there, and that he falls himself.
const MEETS_SOMEONE: f32 = 0.03;
/// A platoon that holds its fire waits until the attackers are this close. Before that they hardly know
/// where to shoot, and then its first shots come as a surprise for a few pieces of the battle.
const HOLDS_FIRE_UNTIL: f32 = 50.0;
const AT_NOBODY_SEEN: f32 = 0.3;
const BY_SURPRISE: f32 = 1.5;
const SURPRISES_FOR: u32 = 3;
/// How far those who follow their own shells have come when the platoon looks up.
const RIGHT_BEHIND_THE_SHELLS: f32 = -50.0;
/// How far from the line the first men of an attack set out.
pub(crate) const ATTACKS_START_AT: f32 = LINE - NEAREST_START;
/// For how many pieces the platoon still keeps down then.
const KEEPS_DOWN_FOR: u32 = 5;
/// Chance for each piece that an assault group this close to the line blows up a bunker.
const BUNKER_BLOWN_UP: f32 = 0.1;
const ASSAULTS_WITHIN: f32 = 45.0;

/// A battle that the player doesn't see, worked out for the platoon and each wave as a whole. It
/// gives about the same results as a `Battle`, for a fraction of the work.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitBattle {
    /// Men standing in the trench and its bunkers.
    in_the_trench: usize,
    /// Men standing outside it, such as the reserve among the trees behind it.
    outside: usize,
    /// What the ground outside the trench does for whoever is there.
    outside_on: Footing,
    /// How much better than usual each side hits the other.
    odds: Odds,
    /// What the lack of ammunition leaves of the fire of each side.
    fire: Odds,
    /// What the platoon's leader does well.
    drill: FinnishDrill,
    /// What the ground does for the tanks.
    in_tanks: Footing,
    finns: usize,
    bunkers: usize,
    withdrew_at: Option<u64>,
    attack: Option<Attack>,
    waves_sent: usize,
    next_wave_at: u64,
    past_the_line: usize,
    soviet_losses: usize,
    tanks_destroyed: usize,
}

/// How much better than usual each side hits the other, where 1 is as good as anyone new.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Odds {
    pub ours: f32,
    pub theirs: f32,
}

impl Odds {
    pub const EVEN: Self = Self {
        ours: 1.0,
        theirs: 1.0,
    };

    /// Finns and Soviets with this much experience, from 0 to 1. It helps them to hit and to hide.
    pub fn between(finns: f32, soviets: f32) -> Self {
        let better = grown(finns) / grown(soviets);
        Self {
            ours: better,
            theirs: 1.0 / (better * (1.0 + FINNS_ARE_BETTER_BY)),
        }
    }
}

/// A fight as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scene {
    /// How far the first attackers are from the line, in metres. It is below 0 once they are past it.
    pub distance: f32,
    pub tanks_ahead: f32,
    pub lies_down: bool,
    pub runs_back: bool,
    pub finns_shoot: bool,
    pub soviets_shoot: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Attack {
    /// Attackers standing who aren't past the line.
    men: usize,
    fallen: usize,
    /// The wave breaks once this many have fallen.
    breaks_at: usize,
    /// How far the first of them have come.
    front: f32,
    tanks: usize,
    tanks_at: f32,
    beaten: bool,
    behind_tanks: bool,
    blows_up_bunkers: bool,
    /// For how many pieces more there is barbed wire ahead that nobody has cut.
    wire_holds_for: u32,
    /// For how many pieces more the platoon keeps down after the shells.
    surprises_for: u32,
    /// For how many pieces the platoon has shot at them.
    shot_at_for: u32,
    /// Whether they shot during the last piece, and whether the platoon did.
    shoots: bool,
    is_shot_at: bool,
}

impl UnitBattle {
    /// Steps between two calls of `advance`.
    pub const PIECE: u64 = steps_in(Self::SECONDS);
    pub(crate) const SECONDS: u64 = 5;

    pub fn new(random: &mut SeededRandom) -> Self {
        Self {
            in_the_trench: PLATOON,
            outside: 0,
            outside_on: Footing::behind(Cover::Trees),
            odds: Odds::EVEN,
            fire: Odds::EVEN,
            drill: FinnishDrill::default(),
            in_tanks: Footing::EVEN,
            finns: PLATOON,
            bunkers: 2,
            withdrew_at: None,
            attack: None,
            waves_sent: 0,
            next_wave_at: random.pick(FIRST_WAVE),
            past_the_line: 0,
            soviet_losses: 0,
            tanks_destroyed: 0,
        }
    }

    /// A platoon that this many Soviets attack where it stands: in a trench with its bunkers, or
    /// outside on this ground.
    pub(crate) fn against(
        men: usize,
        entrenched: bool,
        outside_on: Footing,
        bunkers: usize,
        attackers: Attackers,
        (odds, drill): (Odds, FinnishDrill),
    ) -> Self {
        let (in_the_trench, outside) = if entrenched { (men, 0) } else { (0, men) };
        Self {
            in_the_trench,
            outside,
            outside_on,
            odds,
            fire: Odds::EVEN,
            drill,
            in_tanks: attackers.in_tanks,
            finns: men,
            bunkers,
            withdrew_at: None,
            attack: Some(Attack::by(attackers, entrenched)),
            waves_sent: WAVES,
            next_wave_at: u64::MAX,
            past_the_line: 0,
            soviet_losses: 0,
            tanks_destroyed: 0,
        }
    }

    pub(crate) fn is_over(&self) -> bool {
        self.attack.is_none()
    }

    /// What someone who watches the fight sees of it.
    pub(crate) fn scene(&self) -> Option<Scene> {
        self.attack.as_ref().map(|attack| Scene {
            distance: LINE - attack.front,
            tanks_ahead: attack.tanks_at - attack.front,
            lies_down: attack.lies_at_the_wire(),
            runs_back: attack.beaten,
            finns_shoot: attack.is_shot_at,
            soviets_shoot: attack.shoots,
        })
    }

    /// Whether the platoon is on its way to the rear.
    pub(crate) fn withdraws(&self) -> bool {
        self.withdrew_at.is_some()
    }

    /// Whether so many of a wave of this size are past the platoon that it has to run.
    pub(crate) fn is_overrun_by(&self, wave: usize) -> bool {
        self.standing() == 0 || self.past_the_line * MEN_IN_A_WAVE >= wave * BREAKTHROUGH
    }

    /// Whether the platoon has withdrawn all the way to the rear.
    pub(crate) fn is_away(&self, now: u64) -> bool {
        self.withdrew_at.is_some() && self.marched(now) >= REAR - LINE
    }

    /// Shells that hit each of the attackers who still come with this chance.
    pub(crate) fn shell_the_attackers(&mut self, chance: f32, random: &mut SeededRandom) {
        if let Some(attack) = &mut self.attack {
            let fallen = hits(attack.men as f32, chance, random);
            attack.men -= fallen;
            attack.fallen += fallen;
            self.soviet_losses += fallen;
        }
    }

    /// One of the attackers is shot by someone else, before anyone who is past the line already.
    pub(crate) fn loses_an_attacker(&mut self) {
        if let Some(attack) = &mut self.attack {
            if attack.men > 0 {
                attack.men -= 1;
            } else {
                self.past_the_line -= 1;
            }
            attack.fallen += 1;
            self.soviet_losses += 1;
        }
    }

    /// Someone else stops one of the tanks that attack it.
    pub(crate) fn sees_a_tank_stopped(&mut self) {
        let attack = self.attack.as_mut();
        if let Some(attack) = attack.filter(|attack| attack.tanks > 0) {
            attack.tanks -= 1;
            self.tanks_destroyed += 1;
        }
    }

    /// Shells that fall anywhere in an area of this many square metres around it.
    pub(crate) fn shell_the_platoon(&mut self, shells: f32, area: f32, random: &mut SeededRandom) {
        let mut falls = |men, left| hits(men as f32, hit_by_shells(left, shells, area), random);
        self.in_the_trench -= falls(self.in_the_trench, Cover::Trench.shells_left());
        self.outside -= falls(self.outside, self.outside_on.shells);
    }

    pub(crate) fn bunkers(&self) -> usize {
        self.bunkers
    }

    /// Finns who have taken part, fallen or not.
    pub fn finns(&self) -> usize {
        self.finns
    }

    /// Finns who have fallen.
    pub fn losses(&self) -> usize {
        self.finns - self.standing()
    }

    pub fn soviet_losses(&self) -> usize {
        self.soviet_losses
    }

    pub fn tanks_destroyed(&self) -> usize {
        self.tanks_destroyed
    }

    pub fn reserve_arrives(&mut self) {
        self.outside += MEN_IN_THE_RESERVE;
        self.finns += MEN_IN_THE_RESERVE;
    }

    /// The platoon goes to the rear.
    pub fn withdraw(&mut self, now: u64) {
        self.withdrew_at.get_or_insert(now);
    }

    /// Works out what happened since the last piece. The platoon withdraws by itself when its leader
    /// gives up.
    pub fn advance(&mut self, now: u64, leader: Temperament, random: &mut SeededRandom) {
        if now >= self.next_wave_at {
            self.come_under_attack(TANKS[self.waves_sent], random);
            self.waves_sent += 1;
            self.next_wave_at = if self.waves_sent < WAVES {
                now + random.pick(BETWEEN_WAVES)
            } else {
                u64::MAX
            };
        }
        self.fire = Odds::EVEN;
        self.goes_on(now, false, random);
        if leader.gives_up(self.losses(), self.finns) {
            self.withdraw(now);
        }
    }

    /// This many men leave the fight alive.
    pub(crate) fn run_away(&mut self, men: usize) {
        let from_outside = men.min(self.outside);
        self.outside -= from_outside;
        self.in_the_trench -= (men - from_outside).min(self.in_the_trench);
    }

    /// The same, for a platoon whose attacks and leader are decided elsewhere.
    pub(crate) fn fight_on(&mut self, now: u64, fire: Odds, random: &mut SeededRandom) {
        self.fire = fire;
        self.goes_on(now, is_dark(now), random);
    }

    fn goes_on(&mut self, now: u64, dark: bool, random: &mut SeededRandom) {
        if let Some(mut attack) = self.attack.take() {
            self.fight(&mut attack, now, dark, random);
            if attack.is_over() {
                self.lose_a_man_afterwards(random);
            } else {
                self.attack = Some(attack);
            }
        }
    }

    /// How the fight has ended, once the Soviets are through or it is dark.
    pub fn ending(&self, now: u64) -> Option<Ending> {
        let left = self.standing() > 0 && !self.holds(now);
        if self.past_the_line >= BREAKTHROUGH {
            Some(if left {
                Ending::GivenUp
            } else {
                Ending::Overrun
            })
        } else if now >= DARK {
            Some(if self.holds(now) {
                Ending::Held
            } else {
                Ending::GivenUp
            })
        } else {
            None
        }
    }

    pub(crate) fn standing(&self) -> usize {
        self.in_the_trench + self.outside
    }

    fn holds(&self, now: u64) -> bool {
        let still_close = self.marched(now) < BEHIND_THE_LINE - LINE;
        self.standing() > 0 && still_close
    }

    /// Metres that the platoon has gone to the rear.
    fn marched(&self, now: u64) -> f32 {
        let since = self.withdrew_at.map_or(0, |at| now - at);
        (since as f32 * MARCH).min(REAR - LINE)
    }

    /// The barrage falls, and then a wave with this many tanks sets out.
    fn come_under_attack(&mut self, tanks: usize, random: &mut SeededRandom) {
        self.comes_under_a_barrage(random);
        self.attack = Some(Attack::of(MEN_IN_A_WAVE, tanks));
    }

    pub(crate) fn comes_under_a_barrage(&mut self, random: &mut SeededRandom) {
        if self.withdrew_at.is_none() {
            self.shell_the_platoon(SHELLS_BEFORE_AN_ATTACK as f32, SHELLED_AREA, random);
        }
    }

    fn fight(&mut self, attack: &mut Attack, now: u64, dark: bool, random: &mut SeededRandom) {
        attack.moves();
        (attack.shoots, attack.is_shot_at) = (false, false);
        if attack.is_over() {
            return;
        }
        let marched = self.marched(now);
        let marching = self.withdrew_at.is_some() && marched < REAR - LINE;
        let distance = (LINE + marched - attack.front).abs();
        // At night nobody shoots before they are close. Then the flashes show where everyone is, until the
        // attackers run.
        let is_seen = !dark
            || attack.shot_at_for > 0 && !attack.beaten
            || distance <= FURTHEST_SHOT * IN_THE_DARK;
        let closeness = if is_seen {
            (1.0 - distance / FURTHEST_SHOT).max(0.0)
        } else {
            0.0
        };
        let down = attack.keeps_the_platoon_down();
        let waits = self.drill.holds_fire
            && self.withdrew_at.is_none()
            && attack.shot_at_for == 0
            && distance > HOLDS_FIRE_UNTIL;
        let keeps_down = attack.surprises_for > 0;
        attack.surprises_for = attack.surprises_for.saturating_sub(1);
        if !down && !marching && !waits && !keeps_down {
            self.platoon_shoots(attack, closeness, dark, random);
            attack.is_shot_at = closeness > 0.0;
            attack.shot_at_for += u32::from(is_seen);
        }
        if !down && !attack.beaten {
            // Those who run don't shoot.
            let part = if attack.lies_at_the_wire() { 1.0 } else { 0.5 };
            let shots = rounds(attack.men) * part;
            attack.shoots = closeness > 0.0;
            let mut aim =
                SOVIET_AIM * ATTACKERS_FIRE * closeness * self.odds.theirs * self.fire.theirs;
            if waits {
                aim *= AT_NOBODY_SEEN;
            }
            if dark {
                aim *= AT_FLASHES;
            }
            self.under_fire(shots, aim, random);
        }
        if attack.tanks_at > LINE - SEES_ALONE_WITHIN {
            self.fight_tanks(attack, down, random);
        }
        if attack.blows_up_bunkers && !attack.beaten && distance <= ASSAULTS_WITHIN {
            self.lose_bunkers(1.0, BUNKER_BLOWN_UP, random);
        }
        if !attack.beaten && self.withdrew_at.is_none() && attack.front > LINE {
            self.fight_hand_to_hand(attack, random);
        }
        if attack.fallen >= attack.breaks_at {
            attack.beaten = true;
        } else {
            self.past_the_line += attack.gets_through();
        }
    }

    /// The first attackers are in the trench, and whoever meets one there fights until one of them falls.
    fn fight_hand_to_hand(&mut self, attack: &mut Attack, random: &mut SeededRandom) {
        let there = (attack.men as f32 * attack.part_past(LINE)).ceil();
        let falls = |odds: f32, men: usize, random: &mut SeededRandom| {
            hits(there, MEETS_SOMEONE * odds, random).min(men)
        };
        let fallen = falls(self.odds.ours, attack.men, random);
        let lost = falls(self.odds.theirs, self.standing(), random);
        attack.men -= fallen;
        attack.fallen += fallen;
        self.soviet_losses += fallen;
        self.run_away(lost);
    }

    fn platoon_shoots(
        &mut self,
        attack: &mut Attack,
        closeness: f32,
        dark: bool,
        random: &mut SeededRandom,
    ) {
        // The Platoon Leader has other things to do.
        let rifles = rounds(self.standing().saturating_sub(1));
        let mut aim = FINNISH_AIM * PLATOON_FIRE * closeness * attack.cover().chance_left();
        aim *= self.odds.ours * self.fire.ours;
        if dark {
            aim *= AT_THE_NEAREST;
        }
        if attack.lies_at_the_wire() {
            aim *= LIES_DOWN;
        }
        if attack.beaten {
            aim *= AT_THEIR_BACKS;
        }
        if self.drill.holds_fire && attack.shot_at_for < SURPRISES_FOR {
            aim *= BY_SURPRISE;
        }
        // Someone has to work them.
        let machine_guns = self.bunkers.min(self.in_the_trench);
        let fallen = if self.withdrew_at.is_some() {
            hits(rifles, aim * AFTER_WITHDRAWING, random)
        } else {
            hits(
                rifles + shots(machine_guns, MACHINE_GUN_RELOAD),
                aim,
                random,
            )
        };
        let fallen = fallen.min(attack.men);
        attack.men -= fallen;
        attack.fallen += fallen;
        self.soviet_losses += fallen;
    }

    /// Everyone is as likely to be shot at, but not to be hit.
    fn under_fire(&mut self, shots: f32, aim: f32, random: &mut SeededRandom) {
        for _ in 0..whole(shots, random) {
            let target = random.unit() * self.standing() as f32;
            let in_the_trench = target < self.in_the_trench as f32;
            let left = if self.withdrew_at.is_some() {
                self.outside_on.hit * AFTER_WITHDRAWING
            } else if in_the_trench {
                Cover::Trench.chance_left()
            } else {
                self.outside_on.hit
            };
            if self.standing() > 0 && random.chance(aim * left) {
                if in_the_trench {
                    self.in_the_trench -= 1;
                } else {
                    self.outside -= 1;
                }
            }
        }
    }

    fn fight_tanks(&mut self, attack: &mut Attack, down: bool, random: &mut SeededRandom) {
        let aim = GUN_AIM * TANK_FIRE * self.in_tanks.attack;
        self.under_fire(shots(attack.tanks, GUN_RELOAD), aim, random);
        // Only the Platoon Leader is left to go after them.
        let nobody_hunts = self.withdrew_at.is_some() || self.standing() <= 1;
        if attack.tanks_at > LINE && !nobody_hunts {
            // Tanks that were let past have lost their infantry, unless it keeps right behind them.
            let are_alone = self.drill.lets_tanks_pass && !attack.behind_tanks;
            let chance = if attack.escorts_tanks() && !are_alone {
                ESCORTED_TANK_DESTROYED
            } else {
                LONE_TANK_DESTROYED
            };
            let chance = chance * self.in_tanks.hit;
            let destroyed = hits(attack.tanks as f32, chance, random);
            attack.tanks -= destroyed;
            self.tanks_destroyed += destroyed;
        }
        if !down {
            self.lose_bunkers(attack.tanks as f32, BUNKER_DESTROYED, random);
        }
    }

    fn lose_bunkers(&mut self, tries: f32, chance: f32, random: &mut SeededRandom) {
        let destroyed = hits(tries, chance, random).min(self.bunkers);
        self.bunkers -= destroyed;
        if self.withdrew_at.is_none() {
            // One of the men inside falls with it.
            self.in_the_trench = self.in_the_trench.saturating_sub(destroyed);
        }
    }

    fn lose_a_man_afterwards(&mut self, random: &mut SeededRandom) {
        if self.withdrew_at.is_none()
            && self.in_the_trench > 0
            && random.chance(LOST_BETWEEN_ATTACKS)
        {
            self.in_the_trench -= 1;
        }
    }
}

impl Attack {
    fn of(men: usize, tanks: usize) -> Self {
        Self {
            men,
            fallen: 0,
            breaks_at: men * WAVE_BREAKS_AT / MEN_IN_A_WAVE,
            front: NEAREST_START,
            tanks,
            tanks_at: -EDGE,
            beaten: false,
            behind_tanks: false,
            blows_up_bunkers: false,
            wire_holds_for: CUTS_THE_WIRE_FOR,
            surprises_for: 0,
            shot_at_for: 0,
            shoots: false,
            is_shot_at: false,
        }
    }

    fn by(attackers: Attackers, wire: bool) -> Self {
        let mut attack = Self::of(attackers.men, attackers.tanks);
        if !wire {
            attack.wire_holds_for = 0;
        }
        attack.behind_tanks = attackers.behind_tanks;
        attack.blows_up_bunkers = attackers.drill.blows_up_bunkers;
        if attackers.drill.follows_the_barrage {
            attack.front = RIGHT_BEHIND_THE_SHELLS;
            attack.surprises_for = KEEPS_DOWN_FOR;
        }
        attack
    }

    fn is_over(&self) -> bool {
        self.men == 0 && (self.beaten || self.tanks == 0)
    }

    fn moves(&mut self) {
        let run = metres(ATTACK);
        if self.beaten {
            self.front -= run;
            if self.front < -EDGE {
                self.men = 0;
            }
            return;
        }
        // In range, they stop half the time to shoot, until they are past the wire.
        let pace = if self.front > *BARBED_WIRE.end() {
            metres(STORM)
        } else if self.is_in_range() {
            run / 2.0
        } else {
            run
        };
        self.front += pace;
        if self.wire_holds_for > 0 && self.front >= COVERS_FROM {
            self.front = COVERS_FROM;
            // Tanks flatten it.
            let is_flat = self.tanks > 0 && self.tanks_at > *BARBED_WIRE.end();
            self.wire_holds_for = if is_flat { 0 } else { self.wire_holds_for - 1 };
        }
        self.tanks_at = (self.tanks_at + metres(DRIVE)).min(PAST_THE_LINE);
    }

    fn is_in_range(&self) -> bool {
        self.front > -FIELD_EDGE - 20.0
    }

    fn cover(&self) -> Cover {
        if self.front.abs() > FIELD_EDGE {
            Cover::Trees
        } else {
            Cover::None
        }
    }

    /// Men keep down while tanks come ahead of their infantry.
    fn keeps_the_platoon_down(&self) -> bool {
        !self.beaten
            && self.tanks > 0
            && self.tanks_at < LINE
            && self.front < LINE - SQUADS_OPEN_FIRE_WITHIN
    }

    fn lies_at_the_wire(&self) -> bool {
        !self.beaten && self.wire_holds_for > 0 && self.front >= COVERS_FROM
    }

    fn escorts_tanks(&self) -> bool {
        self.men > 3 && self.front > LINE - 20.0
    }

    /// How many of them have got this far, from 0 to 1.
    fn part_past(&self, z: f32) -> f32 {
        ((self.front - z) / DEPTH).clamp(0.0, 1.0)
    }

    /// Takes out whoever got past the line in this piece, and says how many.
    fn gets_through(&mut self) -> usize {
        let now = self.part_past(BEHIND_THE_LINE);
        // Past the wire, they storm.
        let before = self.part_past(BEHIND_THE_LINE + metres(STORM));
        if now <= before {
            return 0;
        }
        let share = (now - before) / (1.0 - before);
        let through = (self.men as f32 * share).ceil() as usize;
        self.men -= through;
        through
    }
}

/// Metres covered at this pace in one piece of the battle.
pub(crate) fn metres(pace: f32) -> f32 {
    pace * UnitBattle::PIECE as f32
}

/// Rounds that this many rifles fire in one piece of a fight, each counting for as many as it hits more
/// often.
pub(crate) fn rounds(rifles: usize) -> f32 {
    shots(rifles, RIFLE_TAKES) * AIMED
}

/// Shots that this many weapons fire in one piece of the battle.
pub(crate) fn shots(weapons: usize, reload: RangeInclusive<u64>) -> f32 {
    let steps = (reload.start() + reload.end()) as f32 / 2.0;
    weapons as f32 * UnitBattle::PIECE as f32 / steps
}

/// A whole number that comes out at this on average.
fn whole(number: f32, random: &mut SeededRandom) -> usize {
    number as usize + usize::from(random.chance(number.fract()))
}

pub(crate) fn hits(tries: f32, chance: f32, random: &mut SeededRandom) -> usize {
    (0..whole(tries, random))
        .filter(|_| random.chance(chance))
        .count()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn everyone_who_is_not_stopped_gets_past_the_line(
            men in 1..1_000_usize, tanks in 0..5_usize, entrenched: bool, falls in prop::collection::vec(0..4_usize, 400),
        ) {
            let mut attack = Attack::by(Attackers::new(men, tanks), entrenched);
            let (mut through, mut fallen) = (0, 0);
            for falls in falls {
                attack.moves();
                let falls = falls.min(attack.men);
                (attack.men, fallen) = (attack.men - falls, fallen + falls);
                let now = attack.gets_through();
                through += now;
                prop_assert_eq!(attack.men + fallen + through, men);
                // The first of them are there before the last.
                prop_assert!(now == 0 || attack.front > BEHIND_THE_LINE);
                prop_assert!(attack.men == 0 || attack.front < BEHIND_THE_LINE + DEPTH);
            }
            prop_assert_eq!(attack.men, 0);
        }
    }

    #[test]
    fn whoever_has_been_through_more_hits_more_and_is_hit_less() {
        for (finns, soviets, ours, theirs) in [
            (0.0, 0.0, 1.0, 1.0 / 1.1),
            (1.0, 0.0, 1.5, 1.0 / 1.65),
            (0.0, 1.0, 1.0 / 1.5, 1.5 / 1.1),
            (1.0, 1.0, 1.0, 1.0 / 1.1),
        ] {
            let odds = Odds::between(finns, soviets);
            assert!((odds.ours - ours).abs() < 1e-5 && (odds.theirs - theirs).abs() < 1e-5);
        }
    }

    /// How many pieces pass until the first attackers are in the trench.
    fn arrives_after(entrenched: bool, tanks: usize) -> u32 {
        let mut attack = Attack::by(Attackers::new(50, tanks), entrenched);
        let mut pieces = 0;
        while attack.front < LINE {
            attack.moves();
            pieces += 1;
        }
        pieces
    }

    #[test]
    fn wire_holds_a_wave_until_it_is_cut_or_a_tank_has_flattened_it() {
        let in_the_open = arrives_after(false, 0);
        let held_for = arrives_after(true, 0) - in_the_open;
        assert!((CUTS_THE_WIRE_FOR - 1..=CUTS_THE_WIRE_FOR).contains(&held_for));
        assert!(arrives_after(true, 2) <= in_the_open + 1);
    }
}
