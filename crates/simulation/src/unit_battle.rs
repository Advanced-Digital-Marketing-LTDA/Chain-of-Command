use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::battle::{
    AIMED, ATTACK, BEHIND_THE_LINE, BETWEEN_WAVES, BREAKTHROUGH, COVERS_FROM, CUTTERS, EDGE,
    FIELD_EDGE, FINNISH_AIM, FIRST_WAVE, FURTHEST_SHOT, LIES_DOWN, MACHINE_GUN_RELOAD, MARCH,
    MEN_IN_A_WAVE, MEN_IN_THE_RESERVE, NEAREST_START, PLATOON, REAR, RIFLE_TAKES, SOVIET_AIM,
    SQUADS_OPEN_FIRE_WITHIN, STORM, WAVE_BREAKS_AT, WAVES,
};
use crate::footing::Footing;
use crate::ground::{BARBED_WIRE, CUTTING_TAKES, LINE, hit_by_shells};
use crate::platoon::Attackers;
use crate::shelling::{SHELLED_AREA, SHELLS_BEFORE_AN_ATTACK};
use crate::skill::{FINNS_ARE_BETTER_BY, grown};
use crate::tactics::FinnishDrill;
use crate::tank::{DRIVE, GUN_AIM, GUN_RELOAD, PAST_THE_LINE, SEES_ALONE_WITHIN, TANKS};
use crate::war::{DARK, steps_in};
use crate::weather::Sight;
use crate::{Cover, Ending, SeededRandom, Temperament};

/// How far the last attackers start behind the first.
const DEPTH: f32 = EDGE + NEAREST_START;
/// For how many pieces a wave lies in front of the barbed wire while a few men cut it.
const CUTS_THE_WIRE_FOR: u32 =
    (CUTTING_TAKES as u64).div_ceil(CUTTERS as u64 * UnitBattle::PIECE) as u32;

// Full detail knows where everyone stands. These make up for that. They were chosen so that both
// methods agree, and have to be chosen again if the rules of combat change.

/// What the platoon's fire counts for.
pub(crate) const PLATOON_FIRE: f32 = 1.3;
/// How much of that is left against attackers who run back.
const AT_THEIR_BACKS: f32 = 0.8;
/// The attackers' fire counts for more, because the nearest of them are closest to the line.
pub(crate) const ATTACKERS_FIRE: f32 = 2.0;
/// How much of that is left at night, because they only see where the platoon's shots flash.
const AT_FLASHES: f32 = 0.8;
/// How much more of the platoon's fire counts then, because each man aims at whoever is closest to him.
const AT_THE_NEAREST: f32 = 1.6;
/// How much of everyone's fire is left once the platoon has withdrawn into the trees.
const AFTER_WITHDRAWING: f32 = 0.57;
/// A tank's fire counts for more than one round of its machine gun, because it fires bursts and shells.
pub(crate) const TANK_FIRE: f32 = 3.7;
/// Chances for each piece of the battle: that a tank on its own is destroyed, that one with its
/// infantry is, and that a tank destroys a bunker.
pub(crate) const LONE_TANK_DESTROYED: f32 = 0.18;
const ESCORTED_TANK_DESTROYED: f32 = 0.017;
const BUNKER_DESTROYED: f32 = 0.017;
/// Chance that a man is lost between two attacks, as a Runner or to a stray shell.
const LOST_BETWEEN_ATTACKS: f32 = 0.55;
/// Chance for each piece that an attacker in the trench takes a man out there, and that he falls himself.
const MEETS_SOMEONE: f32 = 0.045;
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
    /// How many bunkers assault groups have blown up. Tanks have shot the others that are lost.
    blown_up: usize,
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
            blown_up: 0,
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
            blown_up: 0,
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
    pub(crate) fn shell_the_attackers(&mut self, chance: f32, random: &mut SeededRandom) -> usize {
        let Some(attack) = &mut self.attack else {
            return 0;
        };
        let fallen = hits(attack.men as f32, chance, random);
        attack.men -= fallen;
        attack.fallen += fallen;
        self.soviet_losses += fallen;
        fallen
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

    /// How many bunkers assault groups have blown up.
    pub(crate) fn blown_up(&self) -> usize {
        self.blown_up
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
        self.goes_on(now, Sight::ON_A_CLEAR_DAY, random);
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
    pub(crate) fn fight_on(
        &mut self,
        now: u64,
        sight: Sight,
        fire: Odds,
        random: &mut SeededRandom,
    ) {
        self.fire = fire;
        self.goes_on(now, sight, random);
    }

    fn goes_on(&mut self, now: u64, sight: Sight, random: &mut SeededRandom) {
        if let Some(mut attack) = self.attack.take() {
            self.fight(&mut attack, now, sight, random);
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

    fn fight(&mut self, attack: &mut Attack, now: u64, sight: Sight, random: &mut SeededRandom) {
        attack.moves();
        (attack.shoots, attack.is_shot_at) = (false, false);
        if attack.is_over() {
            return;
        }
        let marched = self.marched(now);
        let marching = self.withdrew_at.is_some() && marched < REAR - LINE;
        let distance = (LINE + marched - attack.front).abs();
        // At night nobody shoots before they are close. Then the flashes show where everyone is, until the
        // attackers run. Through snow and fog nobody sees even those.
        let dark = sight.dark;
        let shows_itself = !dark || attack.shot_at_for > 0 && !attack.beaten;
        let is_seen =
            distance <= sight.of(FURTHEST_SHOT) || shows_itself && distance <= sight.visibility;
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
            let before = self.bunkers;
            self.lose_bunkers(1.0, BUNKER_BLOWN_UP, random);
            self.blown_up += before - self.bunkers;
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
    use proptest::sample::select;

    use super::*;
    use crate::day::NOON;

    /// So many that chance hardly shows.
    const MANY: usize = 100_000;
    const FAR_FROM_THE_REAR: u64 = NOON;

    /// Whether this many hits are this share of those, give or take what chance does to both.
    fn is_about(hits: usize, share: f32, of: usize) -> bool {
        let (hits, share, of) = (hits as f64, f64::from(share), of as f64);
        (hits - share * of).abs() <= 6.0 * (hits + share * share * of + 20.0).sqrt()
    }

    /// From nothing to all of it, in hundredths.
    fn part() -> impl Strategy<Value = f32> {
        (0..=100_u8).prop_map(|part| f32::from(part) / 100.0)
    }

    fn odds() -> impl Strategy<Value = f32> {
        (50..=150_u8).prop_map(|odds| f32::from(odds) / 100.0)
    }

    fn attack_of(men: usize, front: f32) -> Attack {
        Attack {
            front,
            wire_holds_for: 0,
            ..Attack::of(men, 0)
        }
    }

    /// A platoon in a trench, with others outside it in the open.
    fn platoon(in_the_trench: usize, outside: usize, bunkers: usize) -> UnitBattle {
        UnitBattle {
            in_the_trench,
            outside,
            finns: in_the_trench + outside,
            ..UnitBattle::against(
                0,
                true,
                Footing::EVEN,
                bunkers,
                Attackers::new(0, 0),
                (Odds::EVEN, FinnishDrill::default()),
            )
        }
    }

    /// Through clear air.
    fn seen(dark: bool) -> Sight {
        Sight {
            dark,
            ..Sight::ON_A_CLEAR_DAY
        }
    }

    fn only(ours: f32, theirs: f32) -> Odds {
        Odds { ours, theirs }
    }

    /// Attackers who fall in one piece of the platoon's fire.
    fn shot_by(
        platoon: &UnitBattle,
        attack: &Attack,
        closeness: f32,
        dark: bool,
        seed: u64,
    ) -> usize {
        let (mut platoon, mut attack) = (platoon.clone(), *attack);
        let before = attack.men;
        platoon.platoon_shoots(&mut attack, closeness, dark, &mut SeededRandom::new(seed));
        assert_eq!(platoon.soviet_losses, attack.fallen);
        assert_eq!(attack.men + attack.fallen, before);
        attack.fallen
    }

    /// Finns who fall in one piece of a fight in which the platoon itself hits nobody.
    fn lost_to(platoon: &UnitBattle, attack: &Attack, dark: bool, seed: u64) -> usize {
        let (mut platoon, mut attack) = (platoon.clone(), *attack);
        platoon.fire = only(0.0, platoon.fire.theirs);
        platoon.fight(
            &mut attack,
            FAR_FROM_THE_REAR,
            seen(dark),
            &mut SeededRandom::new(seed),
        );
        platoon.losses()
    }

    #[derive(Clone, Copy, Debug)]
    enum Helps {
        MoreRifles,
        MachineGuns,
        Experience(f32),
        Ammunition(f32),
        ComingCloser(f32),
        ThemAtTheWire,
        ThemRunning,
        ThemInTheTrees,
        Night,
        Surprise,
        Withdrawing,
    }

    #[derive(Clone, Debug)]
    enum Quiet {
        Tanks,
        Shells,
        Marching,
        HoldsFire,
        Night,
        TooFar,
        Running,
    }

    /// One thing that happens to a fight from outside, or a piece of it.
    #[derive(Clone, Copy, Debug)]
    enum Happens {
        Goes,
        Reserve,
        Withdraws,
        Shot,
        TankStopped,
        Shells(f32),
        ShellsOnThem(f32),
        RunAway(usize),
    }

    fn happens() -> impl Strategy<Value = Happens> {
        prop_oneof![
            20 => Just(Happens::Goes),
            1 => Just(Happens::Reserve),
            1 => Just(Happens::Withdraws),
            1 => Just(Happens::Shot),
            1 => Just(Happens::TankStopped),
            1 => (0..40_u8).prop_map(|shells| Happens::Shells(shells.into())),
            1 => part().prop_map(|chance| Happens::ShellsOnThem(chance / 5.0)),
            1 => (0..5_usize).prop_map(Happens::RunAway),
        ]
    }

    proptest! {
        #[test]
        fn everyone_who_is_not_stopped_gets_past_the_line(
            men in 1..1_000_usize, tanks in 0..5_usize, entrenched: bool, some_fall: bool, falls in prop::collection::vec(0..4_usize, 400),
        ) {
            let mut attack = Attack::by(Attackers::new(men, tanks), entrenched);
            let (mut through, mut fallen, mut pieces) = (0, 0, 0);
            for falls in falls {
                attack.moves();
                let falls = if some_fall { falls.min(attack.men) } else { 0 };
                (attack.men, fallen) = (attack.men - falls, fallen + falls);
                let now = attack.gets_through();
                through += now;
                prop_assert_eq!(attack.men + fallen + through, men);
                // The first of them are there before the last.
                prop_assert!(now == 0 || attack.front > BEHIND_THE_LINE);
                prop_assert!(attack.men == 0 || attack.front < BEHIND_THE_LINE + DEPTH);
                pieces += u8::from(now > 0);
                if !some_fall {
                    // As many as are there by now, rounded up in every piece.
                    let there = men as f32 * attack.part_past(BEHIND_THE_LINE);
                    prop_assert!((-0.01..=f32::from(pieces) + 0.01).contains(&(through as f32 - there)));
                }
            }
            prop_assert_eq!(attack.men, 0);
        }

        #[test]
        fn experience_helps_whoever_has_more_of_it(finns in part(), soviets in part(), more in part()) {
            let odds = Odds::between(finns, soviets);
            let (better, worse) = (Odds::between(finns + more, soviets), Odds::between(finns, soviets + more));
            if more > 0.0 {
                prop_assert!(better.ours > odds.ours && better.theirs < odds.theirs);
                prop_assert!(worse.ours < odds.ours && worse.theirs > odds.theirs);
            }
            // Only the Finns' own advantage is left between those who have been through the same.
            let same = Odds::between(finns, finns);
            prop_assert!((same.ours - 1.0).abs() < 1e-5 && same.theirs < 1.0);
            prop_assert!((odds.ours * odds.theirs - same.theirs).abs() < 1e-5);
        }

        /// Beside the wire, they need as long as the ground takes at their pace.
        #[test]
        fn attackers_come_on_at_the_pace_of_where_they_are(from in -9_000..5_000_i32, beaten: bool) {
            let from = from as f32 / 100.0;
            let mut attack = attack_of(10, from);
            attack.beaten = beaten;
            attack.moves();
            let moved = attack.front - from;
            let is = |pace| (moved - metres(pace)).abs() < 0.001;
            if beaten {
                prop_assert!(is(-ATTACK));
                prop_assert_eq!(attack.men == 0, attack.front < -EDGE);
            } else if from > *BARBED_WIRE.end() {
                prop_assert!(is(STORM));
            } else if from > -FIELD_EDGE {
                prop_assert!(is(ATTACK / 2.0));
            } else if from <= NEAREST_START {
                prop_assert!(is(ATTACK));
            } else {
                // Once they stop to shoot, they do so for the rest of the way.
                let mut behind = attack_of(10, from - 1.0);
                behind.moves();
                prop_assert!(is(ATTACK) || is(ATTACK / 2.0));
                prop_assert!(behind.front - from + 1.0 > moved - 0.001);
            }
            prop_assert!(metres(STORM) > metres(ATTACK) && metres(ATTACK) > 0.0);
        }

        #[test]
        fn wire_holds_them_until_it_is_cut_or_a_tank_is_past_it(from in -9_000..-400_i32, tanks_at in -6_000..4_000_i32, tanks in 0..3_usize) {
            let mut held = Attack {
                front: from as f32 / 100.0,
                tanks_at: tanks_at as f32 / 100.0,
                ..Attack::of(10, tanks)
            };
            let mut free = Attack { wire_holds_for: 0, ..held };
            let mut lay_for = 0;
            for _ in 0..200 {
                let was_flat = tanks > 0 && held.tanks_at > *BARBED_WIRE.end();
                let was_there = held.lies_at_the_wire();
                held.moves();
                free.moves();
                prop_assert!(!free.lies_at_the_wire());
                prop_assert_eq!(held.tanks_at, free.tanks_at);
                prop_assert!(held.tanks_at <= PAST_THE_LINE);
                if held.front < COVERS_FROM {
                    prop_assert_eq!(held.front, free.front);
                    prop_assert!(!held.lies_at_the_wire());
                } else if held.wire_holds_for > 0 {
                    prop_assert!(held.lies_at_the_wire() && held.front == COVERS_FROM);
                    prop_assert!(!(was_there && was_flat));
                }
                lay_for += u32::from(held.front == COVERS_FROM);
            }
            // Cutters work for as long as the wire takes, and no longer.
            let work = |pieces: u32| u64::from(pieces) * UnitBattle::PIECE * CUTTERS as u64;
            prop_assert!(lay_for >= 1 && work(lay_for - 1) < u64::from(CUTTING_TAKES));
            if tanks == 0 {
                prop_assert!(work(lay_for) >= u64::from(CUTTING_TAKES));
            }
            let mut beaten = Attack { front: COVERS_FROM, beaten: true, ..Attack::of(10, 0) };
            prop_assert!(!beaten.lies_at_the_wire());
            beaten.beaten = false;
            prop_assert!(beaten.lies_at_the_wire());
        }

        #[test]
        fn tanks_drive_on_and_stop_past_the_line(tanks_at in -6_000..6_000_i32) {
            let tanks_at = (tanks_at as f32 / 100.0).min(PAST_THE_LINE);
            let mut attack = Attack { tanks_at, ..Attack::of(10, 1) };
            attack.moves();
            let drove = attack.tanks_at - tanks_at;
            prop_assert!((drove - metres(DRIVE)).abs() < 0.001 || attack.tanks_at == PAST_THE_LINE && drove >= 0.0 && drove < metres(DRIVE));
        }

        #[test]
        fn an_attack_starts_as_its_leader_and_the_ground_have_it(men in 0..200_usize, tanks in 0..5_usize, wire: bool, follows: bool, blows_up: bool, behind: bool) {
            let soviets = Attackers {
                behind_tanks: behind,
                drill: crate::tactics::SovietDrill {
                    follows_the_barrage: follows,
                    blows_up_bunkers: blows_up,
                    ..Default::default()
                },
                ..Attackers::new(men, tanks)
            };
            let attack = Attack::by(soviets, wire);
            prop_assert_eq!((attack.men, attack.tanks, attack.fallen), (men, tanks, 0));
            prop_assert_eq!((attack.behind_tanks, attack.blows_up_bunkers), (behind, blows_up));
            prop_assert_eq!(attack.wire_holds_for > 0, wire);
            // Whoever follows the shells is closer, and the platoon still keeps down.
            prop_assert_eq!(attack.front > NEAREST_START, follows);
            prop_assert!(attack.front < LINE);
            let battle = platoon(5, 0, 0);
            let scene = UnitBattle { attack: Some(attack), ..battle }.scene().unwrap();
            prop_assert_eq!(scene.distance == ATTACKS_START_AT, !follows);
            prop_assert_eq!(attack.surprises_for > 0, follows);
            prop_assert!(!attack.beaten);
            // The last of them start at the edge.
            if !follows {
                prop_assert_eq!(attack.part_past(-EDGE), 1.0);
                prop_assert!(attack.part_past(1.0 - EDGE) < 1.0);
                prop_assert_eq!(attack.part_past(NEAREST_START), 0.0);
                prop_assert!(attack.part_past(NEAREST_START - 1.0) > 0.0);
            }
        }

        #[test]
        fn twice_the_weapons_or_half_the_reload_give_twice_the_shots(weapons in 1..500_usize, times in 2..5_usize, reload in 1..200_u64, longer in 1..200_u64) {
            let is = |a: f32, b: f32| (a - b).abs() <= b.abs() * 1e-4;
            let once = shots(weapons, reload..=reload);
            prop_assert!(is(once * reload as f32, weapons as f32 * UnitBattle::PIECE as f32));
            prop_assert!(is(shots(weapons * times, reload..=reload), once * times as f32));
            prop_assert!(is(shots(weapons, reload..=reload + 2 * longer), shots(weapons, reload + longer..=reload + longer)));
            prop_assert!(is(rounds(weapons * times), rounds(weapons) * times as f32));
            prop_assert!(rounds(weapons) > shots(weapons, RIFLE_TAKES));
        }

        #[test]
        fn hits_come_out_at_tries_times_chance(tries in 0..2_000_u32, chance in part(), seed: u64) {
            let tries = tries as f32 / 100.0;
            let random = &mut SeededRandom::new(seed);
            let (mut all, mut some) = (0, 0);
            for _ in 0..1_000 {
                let sure = hits(tries, 1.0, random);
                prop_assert!(sure == tries.floor() as usize || sure == tries.ceil() as usize);
                all += sure;
                some += hits(tries, chance, random);
                prop_assert_eq!(hits(tries, 0.0, random), 0);
            }
            prop_assert!(is_about(all, tries, 1_000));
            prop_assert!(is_about(some, chance * tries, 1_000));
        }

        /// Everything that helps the platoon to hit, or hinders it, does so by its own share.
        #[test]
        fn each_thing_that_changes_the_fire_of_the_platoon_does_so_by_its_share(
            helps in prop_oneof![
                Just(Helps::MoreRifles), Just(Helps::MachineGuns), odds().prop_map(Helps::Experience),
                odds().prop_map(Helps::Ammunition), odds().prop_map(Helps::ComingCloser),
                Just(Helps::ThemAtTheWire), Just(Helps::ThemRunning), Just(Helps::ThemInTheTrees), Just(Helps::Night), Just(Helps::Surprise),
                Just(Helps::Withdrawing),
            ],
            in_the_trench in 0..MANY, seed: u64,
        ) {
            let before = platoon(in_the_trench, MANY - in_the_trench, 0);
            let men = attack_of(10 * MANY, COVERS_FROM);
            let (mut now, mut them, mut closeness, mut dark) = (before.clone(), men, 0.5, false);
            let share = match helps {
                Helps::MoreRifles => { now.outside += MANY; 2.0 }
                Helps::MachineGuns => {
                    // There are more of them than men in the trench to work them.
                    now.bunkers = MANY;
                    1.0 + shots(in_the_trench, MACHINE_GUN_RELOAD) / rounds(MANY)
                }
                Helps::Experience(odds) => { now.odds.ours = odds; odds }
                Helps::Ammunition(left) => { now.fire.ours = left; left }
                Helps::ComingCloser(closer) => { closeness *= closer; closer }
                Helps::ThemAtTheWire => { them.wire_holds_for = 1; LIES_DOWN }
                Helps::ThemRunning => { them.beaten = true; AT_THEIR_BACKS }
                Helps::ThemInTheTrees => { them.front = -FIELD_EDGE - 1.0; Cover::Trees.chance_left() }
                Helps::Night => { dark = true; AT_THE_NEAREST }
                Helps::Surprise => { now.drill.holds_fire = true; BY_SURPRISE }
                // Nobody is at the machine guns then.
                Helps::Withdrawing => { (now.withdrew_at, now.bunkers) = (Some(0), MANY); AFTER_WITHDRAWING }
            };
            let usual = shot_by(&before, &men, 0.5, false, seed);
            prop_assert!(usual > 1_000);
            let fell = shot_by(&now, &them, closeness, dark, seed ^ 1);
            prop_assert!(is_about(fell, share, usual), "{fell} instead of {share} * {usual}");
            // The first shots surprise them, and later ones don't.
            now.drill.holds_fire = true;
            now.bunkers = 0;
            now.withdrew_at = None;
            now.odds = Odds::EVEN;
            now.fire = Odds::EVEN;
            now.outside = before.outside;
            let later = Attack { shot_at_for: SURPRISES_FOR, ..men };
            prop_assert!(is_about(shot_by(&now, &later, 0.5, false, seed ^ 2), 1.0, usual));
        }

        #[test]
        fn a_platoon_never_shoots_more_men_than_there_are(finns in 0..200_usize, men in 0..20_usize, seed: u64) {
            let fell = shot_by(&platoon(finns, 0, 2), &attack_of(men, 0.0), 1.0, true, seed);
            prop_assert!(fell <= men);
            // Its leader has other things to do.
            prop_assert!(finns != 1 || shot_by(&platoon(0, 1, 2), &attack_of(MANY, 0.0), 1.0, true, seed) == 0);
        }

        /// Everyone is as likely to be shot at, and then his cover decides.
        #[test]
        fn cover_decides_who_falls_under_fire(inside in 1..100_u32, hit in part(), withdraws: bool, seed: u64) {
            let inside = inside as usize * MANY / 10;
            let all = 10 * MANY;
            let mut there = platoon(inside, all - inside, 0);
            there.outside_on = Footing::new(1.0, hit, 1.0);
            there.withdrew_at = withdraws.then_some(0);
            let (before_inside, before_outside) = (there.in_the_trench, there.outside);
            let shots = 20_000_usize;
            there.under_fire(shots as f32, 0.5, &mut SeededRandom::new(seed));
            let part = |men: usize| men as f32 / all as f32;
            let left = if withdraws { hit * AFTER_WITHDRAWING } else { Cover::Trench.chance_left() };
            let left_outside = if withdraws { left } else { hit };
            prop_assert!(is_about(before_inside - there.in_the_trench, 0.5 * left * part(before_inside), shots));
            prop_assert!(is_about(before_outside - there.outside, 0.5 * left_outside * part(before_outside), shots));
            // Nobody is left to hit after the last of them.
            let mut few = platoon(inside % 5, 3, 0);
            few.under_fire(2_000.0, 1.0, &mut SeededRandom::new(seed));
            prop_assert_eq!(few.standing(), 0);
        }

        /// Everything that helps the attackers to hit, or hinders them, does so by its own share.
        #[test]
        fn each_thing_that_changes_the_attackers_fire_does_so_by_its_share(
            what in 0..7_u8, by in odds(), to in -70..15_i32, seed: u64,
        ) {
            let there = platoon(0, 10 * MANY, 0);
            let far = attack_of(MANY, COVERS_FROM - metres(ATTACK) / 2.0);
            let (mut now, mut them, mut dark) = (there.clone(), far, false);
            // Those whom the platoon has shot at know where it is.
            them.shot_at_for = 1;
            let after = |attack: Attack| { let mut attack = attack; attack.moves(); attack.front };
            let closeness = |attack: Attack| 1.0 - (LINE - after(attack)) / FURTHEST_SHOT;
            let share = match what {
                0 => { them.men *= 2; 2.0 }
                1 => { now.odds.theirs = by; by }
                2 => { now.fire.theirs = by; by }
                3 => { them.front = to as f32; closeness(them) / closeness(far) }
                4 => { dark = true; AT_FLASHES }
                // Those who lie down don't have to run half of the time.
                5 => { them.wire_holds_for = CUTS_THE_WIRE_FOR; 2.0 }
                _ => {
                    // Nobody has shown them where the platoon is.
                    (them.shot_at_for, now.drill.holds_fire) = (0, true);
                    them.front = -45.0;
                    AT_NOBODY_SEEN * closeness(them) / closeness(far)
                }
            };
            let usual = lost_to(&there, &far, false, seed);
            prop_assert!(usual > 1_000);
            let fell = lost_to(&now, &them, dark, seed ^ 1);
            prop_assert!(is_about(fell, share, usual), "{what}: {fell} instead of {share} * {usual}");
        }

        /// Both sides shoot by day, unless something keeps one of them from it.
        #[test]
        fn each_side_shoots_unless_something_keeps_it_from_it(
            quiet in prop::option::of(select(vec![Quiet::Tanks, Quiet::Shells, Quiet::Marching, Quiet::HoldsFire, Quiet::Night, Quiet::TooFar, Quiet::Running])),
            front in -2_300..-500_i32, seed: u64,
        ) {
            let front = front as f32 / 100.0;
            let mut there = platoon(MANY, 0, 0);
            let mut them = attack_of(MANY, front);
            let (mut now, mut dark) = (FAR_FROM_THE_REAR, false);
            let (finns, soviets) = match quiet {
                None => (true, true),
                Some(Quiet::Tanks) => {
                    (them.tanks, them.tanks_at, them.front) = (1, -20.0, front - 25.0);
                    (false, false)
                }
                Some(Quiet::Shells) => { them.surprises_for = 1; (false, true) }
                Some(Quiet::Marching) => { there.withdrew_at = Some(now); now += UnitBattle::PIECE; (false, true) }
                Some(Quiet::HoldsFire) => {
                    there.drill.holds_fire = true;
                    them.front -= HOLDS_FIRE_UNTIL;
                    (false, true)
                }
                Some(Quiet::Night) => { dark = true; them.front -= 40.0; (false, false) }
                Some(Quiet::TooFar) => { them.front = LINE - FURTHEST_SHOT - 20.0; (false, false) }
                Some(Quiet::Running) => { them.beaten = true; (true, false) }
            };
            let was = them;
            there.fight(&mut them, now, seen(dark), &mut SeededRandom::new(seed));
            prop_assert_eq!((them.is_shot_at, them.shoots), (finns, soviets));
            prop_assert_eq!((them.fallen > 0, there.losses() > 0), (finns, soviets));
            prop_assert_eq!(them.shot_at_for > was.shot_at_for, finns || matches!(quiet, Some(Quiet::TooFar)));
            prop_assert_eq!(them.surprises_for, 0);
            there.attack = Some(them);
            let scene = there.scene().unwrap();
            prop_assert_eq!((scene.finns_shoot, scene.soviets_shoot, scene.runs_back), (finns, soviets, them.beaten));
            prop_assert_eq!((scene.distance, scene.tanks_ahead), (LINE - them.front, them.tanks_at - them.front));
            prop_assert_eq!(scene.lies_down, them.lies_at_the_wire());
        }

        /// The darkness hides both sides from afar, until the platoon's shots give everyone away.
        #[test]
        fn at_night_they_see_each_other_when_close_or_shooting(front in -8_000..2_000_i32, shot_at_for in 0..3_u32, beaten: bool, seed: u64) {
            let mut there = platoon(MANY, 0, 0);
            let mut them = attack_of(MANY, front as f32 / 100.0);
            (them.shot_at_for, them.beaten) = (shot_at_for, beaten);
            there.fight(&mut them, FAR_FROM_THE_REAR, seen(true), &mut SeededRandom::new(seed));
            let is_close = LINE - them.front <= seen(true).of(FURTHEST_SHOT);
            let sees = is_close || shot_at_for > 0 && !beaten;
            prop_assert_eq!(them.is_shot_at, sees);
            prop_assert_eq!(them.shot_at_for, shot_at_for + u32::from(sees));
            prop_assert_eq!(them.shoots, sees && !beaten);
        }

        /// A platoon that holds its fire waits until they are close, and shoots from then on.
        #[test]
        fn fire_is_held_until_they_are_close(front in -8_000..2_000_i32, shot_at_for in 0..2_u32, withdrew: bool, seed: u64) {
            let mut there = platoon(MANY, 0, 0);
            there.drill.holds_fire = true;
            // It has been at the rear for a while.
            there.withdrew_at = withdrew.then_some(0);
            let mut them = attack_of(MANY, front as f32 / 100.0);
            them.shot_at_for = shot_at_for;
            there.fight(&mut them, FAR_FROM_THE_REAR, Sight::ON_A_CLEAR_DAY, &mut SeededRandom::new(seed));
            let distance = LINE - them.front;
            let shoots = if withdrew { distance + REAR - LINE < FURTHEST_SHOT } else { shot_at_for > 0 || distance <= HOLDS_FIRE_UNTIL };
            prop_assert_eq!(them.is_shot_at, shoots);
        }

        /// Tanks ahead of their infantry keep the platoon down, until they or the infantry are close.
        #[test]
        fn tanks_ahead_keep_the_platoon_down(front in -8_000..3_000_i32, tanks_at in -6_000..4_500_i32, tanks in 0..2_usize, beaten: bool) {
            let attack = Attack { beaten, tanks_at: tanks_at as f32 / 100.0, ..Attack { tanks, ..attack_of(9, front as f32 / 100.0) } };
            let is_down = attack.keeps_the_platoon_down();
            prop_assert_eq!(is_down, !beaten && tanks > 0 && attack.tanks_at < LINE && LINE - attack.front > SQUADS_OPEN_FIRE_WITHIN);
        }

        #[test]
        fn men_in_the_trench_meet_those_who_get_there(front in 0..6_000_i32, ours in odds(), theirs in odds(), withdraws: bool, beaten: bool, seed: u64) {
            let mut there = platoon(MANY, 0, 0);
            (there.odds, there.fire) = (only(ours, theirs), only(0.0, 0.0));
            there.withdrew_at = withdraws.then_some(FAR_FROM_THE_REAR);
            let mut them = attack_of(MANY, front as f32 / 100.0);
            them.beaten = beaten;
            there.fight(&mut them, FAR_FROM_THE_REAR, Sight::ON_A_CLEAR_DAY, &mut SeededRandom::new(seed));
            // From the first at the line to the last, a field and the woods behind it further back.
            let there_now = ((them.front - LINE) / (EDGE + NEAREST_START)).clamp(0.0, 1.0);
            let meets = if beaten || withdraws { 0.0 } else { there_now * MEETS_SOMEONE };
            prop_assert!(is_about(them.fallen, meets * ours, MANY));
            prop_assert!(is_about(there.losses(), meets * theirs, MANY));
            prop_assert_eq!(there.soviet_losses, them.fallen);
            prop_assert_eq!(them.men + them.fallen + there.past_the_line, MANY);
            prop_assert!(meets > 0.0 || them.fallen + there.losses() == 0);
        }

        /// Hand to hand, nobody falls twice.
        #[test]
        fn nobody_falls_twice_in_the_trench(finns in 0..5_usize, men in 0..200_usize, seed: u64) {
            let mut there = platoon(finns, 0, 0);
            there.odds = only(1.1 / MEETS_SOMEONE, 1.1 / MEETS_SOMEONE);
            let mut them = attack_of(men, LINE + EDGE);
            there.fight_hand_to_hand(&mut them, &mut SeededRandom::new(seed));
            prop_assert_eq!(them.men + them.fallen, men);
            prop_assert_eq!(there.losses(), finns.min(men));
        }

        #[test]
        fn tanks_and_those_who_hunt_them(
            tanks in MANY / 10..MANY, men in 0..8_usize, front in 0..20_i32, tanks_at in 20..45_i32,
            finns in select(vec![0, 1, 2, 10 * MANY, 10 * MANY, 10 * MANY]), attack_on in odds(), hit in odds(), lets_pass: bool, behind: bool, withdraws: bool, down: bool, seed: u64,
        ) {
            let mut there = platoon(0, finns, 10 * MANY);
            there.in_tanks = Footing::new(attack_on, hit, 1.0);
            there.drill.lets_tanks_pass = lets_pass;
            there.withdrew_at = withdraws.then_some(0);
            let mut them = Attack { tanks, tanks_at: tanks_at as f32, behind_tanks: behind, ..attack_of(men, front as f32) };
            there.fight_tanks(&mut them, down, &mut SeededRandom::new(seed));
            let destroyed = tanks - them.tanks;
            prop_assert_eq!(there.tanks_destroyed, destroyed);
            let has_escort = men > 3 && front as f32 > LINE - 20.0 && (behind || !lets_pass);
            let chance = if has_escort { ESCORTED_TANK_DESTROYED } else { LONE_TANK_DESTROYED };
            // Tanks shoot first, and nobody of a small platoon is left after that.
            let hunts = finns > MANY && !withdraws && tanks_at as f32 > LINE;
            prop_assert!(is_about(destroyed, if hunts { chance * hit } else { 0.0 }, tanks), "{destroyed} of {tanks}");
            prop_assert!(hunts || destroyed == 0);
            let bunkers = 10 * MANY - there.bunkers;
            let share = if down { 0.0 } else { BUNKER_DESTROYED };
            prop_assert!(is_about(bunkers, share, them.tanks));
            prop_assert!(!down || bunkers == 0);
            let fell = there.losses();
            if finns > MANY {
                let guns = shots(tanks, GUN_RELOAD);
                let aim = GUN_AIM * TANK_FIRE * attack_on * if withdraws { AFTER_WITHDRAWING } else { 1.0 };
                prop_assert!(is_about(fell, aim, guns as usize));
            } else {
                prop_assert_eq!(fell, finns);
            }
        }

        /// A single man hunts no tanks, but two do.
        #[test]
        fn someone_besides_the_leader_has_to_hunt(finns in 0..3_usize, seed: u64) {
            let mut there = platoon(0, finns, 0);
            there.in_tanks = Footing::new(0.0, 1.0, 1.0);
            let mut them = Attack { tanks: MANY, tanks_at: PAST_THE_LINE, ..attack_of(0, 0.0) };
            there.fight_tanks(&mut them, false, &mut SeededRandom::new(seed));
            prop_assert_eq!(them.tanks < MANY, finns > 1);
        }

        /// Tanks shoot once they see anyone at all, however far their infantry is.
        #[test]
        fn tanks_shoot_at_whoever_they_see(tanks_at in -4_000..4_000_i32, seed: u64) {
            let mut there = platoon(0, MANY, 0);
            let mut them = Attack { tanks: 1_000, tanks_at: tanks_at as f32 / 100.0, ..attack_of(0, -90.0) };
            there.fight(&mut them, FAR_FROM_THE_REAR, Sight::ON_A_CLEAR_DAY, &mut SeededRandom::new(seed));
            prop_assert_eq!(there.losses() > 0, them.tanks_at > LINE - SEES_ALONE_WITHIN);
        }

        #[test]
        fn a_man_falls_with_each_bunker_unless_they_are_gone(men in 0..10_usize, bunkers in 0..10_usize, tries in 0..15_u8, withdraws: bool, seed: u64) {
            let mut there = platoon(men, 3, bunkers);
            there.withdrew_at = withdraws.then_some(0);
            there.lose_bunkers(tries.into(), 1.0, &mut SeededRandom::new(seed));
            let fell = bunkers.min(tries.into());
            prop_assert_eq!(there.bunkers(), bunkers - fell);
            prop_assert_eq!((there.in_the_trench, there.outside), (if withdraws { men } else { men.saturating_sub(fell) }, 3));
        }

        #[test]
        fn assault_groups_blow_up_bunkers_when_close(front in -6_000..2_000_i32, can: bool, beaten: bool, seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let mut there = platoon(1, 0, 1);
            there.fire = only(0.0, 0.0);
            let mut them = attack_of(20, front as f32 / 100.0);
            (them.blows_up_bunkers, them.beaten) = (can, beaten);
            let (mut blown_up, mut distance) = (0, 0.0);
            for _ in 0..1_000 {
                let (mut there, mut them) = (there.clone(), them);
                there.fight(&mut them, FAR_FROM_THE_REAR, Sight::ON_A_CLEAR_DAY, random);
                blown_up += 1 - there.bunkers;
                distance = LINE - them.front;
            }
            let does = can && !beaten && distance <= ASSAULTS_WITHIN;
            let share = if does { BUNKER_BLOWN_UP } else { 0.0 };
            prop_assert!(is_about(blown_up, share, 1_000));
            prop_assert_eq!(blown_up > 0, does);
        }

        /// An attack that is over may still cost a man in the trench.
        #[test]
        fn a_man_may_be_lost_after_an_attack(men in 0..5_usize, withdraws: bool, attacked: bool, still_coming: bool, seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let mut lost = 0;
            for _ in 0..1_000 {
                let mut there = platoon(men, 2, 0);
                there.withdrew_at = withdraws.then_some(0);
                there.attack = attacked.then(|| attack_of(usize::from(still_coming), NEAREST_START - 40.0));
                there.fight_on(FAR_FROM_THE_REAR, Sight::ON_A_CLEAR_DAY, Odds::EVEN, random);
                prop_assert_eq!(there.is_over(), !(attacked && still_coming) || there.attack.is_none());
                prop_assert_eq!(there.outside, 2);
                lost += men - there.in_the_trench;
            }
            let may = attacked && !still_coming && !withdraws && men > 0;
            let share = if may { LOST_BETWEEN_ATTACKS } else { 0.0 };
            prop_assert!(is_about(lost, share, 1_000));
            prop_assert!(may || lost == 0);
        }

        #[test]
        fn shells_hit_by_the_cover_men_have(shells in 1..60_u8, on in part(), withdraws: bool, chance in part(), seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let mut there = platoon(MANY, MANY, 0);
            there.outside_on = Footing::new(1.0, 1.0, on);
            let expected = |left| hit_by_shells(left, shells.into(), SHELLED_AREA);
            there.shell_the_platoon(shells.into(), SHELLED_AREA, random);
            prop_assert!(is_about(MANY - there.in_the_trench, expected(Cover::Trench.shells_left()), MANY));
            prop_assert!(is_about(MANY - there.outside, expected(on), MANY));
            // The barrage before an attack falls on a trench that they have left.
            let mut left = platoon(MANY, 0, 0);
            left.withdrew_at = withdraws.then_some(0);
            left.comes_under_a_barrage(random);
            prop_assert_eq!(left.losses() == 0, withdraws);
            // Shells on the attackers.
            there.attack = Some(attack_of(MANY, 0.0));
            there.shell_the_attackers(chance, random);
            let them = there.attack.unwrap();
            prop_assert!(is_about(them.fallen, chance, MANY));
            prop_assert_eq!((them.men, there.soviet_losses), (MANY - them.fallen, them.fallen));
        }

        /// Whatever happens in a fight, everyone who came to it is counted once.
        #[test]
        fn everyone_in_a_fight_is_counted_once(
            finns in 0..60_usize, men in 0..150_usize, tanks in 0..5_usize, bunkers in 0..4_usize, entrenched: bool, blows_up: bool, follows: bool,
            what in prop::collection::vec(happens(), 1..300), start in 0..crate::day::DAY, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let soviets = Attackers {
                drill: crate::tactics::SovietDrill { follows_the_barrage: follows, blows_up_bunkers: blows_up, ..Default::default() },
                ..Attackers::new(men, tanks)
            };
            let mut battle = UnitBattle::against(finns, entrenched, Footing::behind(Cover::Trees), bunkers, soviets, (Odds::EVEN, FinnishDrill::default()));
            prop_assert_eq!((battle.finns(), battle.losses(), battle.bunkers(), battle.is_over()), (finns, 0, bunkers, false));
            prop_assert_eq!(battle.outside == 0, entrenched || finns == 0);
            let (mut now, mut came, mut withdrew) = (start, finns, None);
            for what in what {
                let before = battle.clone();
                match what {
                    Happens::Goes => { now += UnitBattle::PIECE; battle.fight_on(now, Sight::ON_A_CLEAR_DAY, Odds::EVEN, random); }
                    Happens::Reserve => { battle.reserve_arrives(); came += MEN_IN_THE_RESERVE; }
                    Happens::Withdraws => { battle.withdraw(now); withdrew = withdrew.or(Some(now)); }
                    Happens::Shot => if battle.attack.is_some_and(|attack| attack.men > 0) || battle.past_the_line > 0 { battle.loses_an_attacker(); },
                    Happens::TankStopped => battle.sees_a_tank_stopped(),
                    Happens::Shells(shells) => battle.shell_the_platoon(shells, SHELLED_AREA, random),
                    Happens::ShellsOnThem(chance) => {
                        let told = battle.shell_the_attackers(chance, random);
                        prop_assert_eq!(told, battle.soviet_losses - before.soviet_losses);
                    }
                    Happens::RunAway(men) => {
                        battle.run_away(men);
                        prop_assert_eq!(battle.standing(), before.standing().saturating_sub(men));
                    }
                }
                prop_assert_eq!(battle.finns(), came);
                prop_assert_eq!(battle.losses() + battle.standing(), came);
                prop_assert!(battle.losses() >= before.losses() && battle.bunkers() <= before.bunkers());
                prop_assert!(battle.past_the_line + battle.soviet_losses() <= men && battle.tanks_destroyed() <= tanks);
                prop_assert_eq!((battle.withdraws(), battle.withdrew_at), (withdrew.is_some(), withdrew));
                prop_assert!(battle.soviet_losses >= before.soviet_losses && battle.tanks_destroyed >= before.tanks_destroyed);
                let Some(attack) = battle.attack else {
                    prop_assert!(battle.is_over() && battle.scene().is_none());
                    continue;
                };
                prop_assert_eq!(attack.men + battle.past_the_line + attack.fallen, men);
                prop_assert_eq!(attack.fallen, battle.soviet_losses());
                prop_assert_eq!(attack.tanks + battle.tanks_destroyed(), tanks);
                if let (Happens::Shot, Some(had)) = (what, before.attack) {
                    let hit = usize::from(had.men + before.past_the_line > 0);
                    prop_assert_eq!(attack.fallen, had.fallen + hit);
                    prop_assert!(had.men == 0 || battle.past_the_line == before.past_the_line);
                }
                if let (Happens::TankStopped, Some(had)) = (what, before.attack) {
                    prop_assert_eq!(attack.tanks, had.tanks.saturating_sub(1));
                }
                if let (Happens::Goes, Some(had)) = (what, before.attack) {
                    // Enough of them have fallen, and nobody of a beaten attack gets through.
                    prop_assert_eq!(attack.beaten, had.beaten || attack.fallen >= men * WAVE_BREAKS_AT / MEN_IN_A_WAVE);
                    prop_assert!(!attack.beaten || battle.past_the_line == before.past_the_line);
                }
            }
        }

        #[test]
        fn a_platoon_is_overrun_once_enough_are_past_it(standing in 0..3_usize, wave in 1..300_usize, past in 0..300_usize) {
            let mut battle = platoon(standing, 0, 0);
            battle.past_the_line = past.min(wave);
            let is_overrun = battle.is_overrun_by(wave);
            // The share of a full wave that breaks through.
            let share = battle.past_the_line as f64 / wave as f64 - BREAKTHROUGH as f64 / MEN_IN_A_WAVE as f64;
            prop_assert!(share.abs() < 1e-9 && is_overrun || is_overrun == (standing == 0 || share > 0.0));
            battle.past_the_line = wave;
            prop_assert!(battle.is_overrun_by(wave));
        }

        #[test]
        fn a_platoon_that_withdraws_is_away_after_its_march(at in 0..DARK, after in 0..1_000_u64, again in 0..1_000_u64) {
            let mut battle = platoon(20, 5, 0);
            prop_assert!(!battle.is_away(DARK) && battle.marched(DARK) == 0.0 && battle.holds(at));
            battle.withdraw(at);
            battle.withdraw(at + again);
            let now = at + after;
            let marched = battle.marched(now);
            let way = REAR - LINE;
            prop_assert!((marched - (after as f32 * MARCH).min(way)).abs() < 0.001);
            prop_assert_eq!(battle.is_away(now), marched >= way);
            prop_assert!(battle.is_away(at + 1_000_000) && !battle.is_away(at));
            prop_assert_eq!(battle.holds(now), marched < BEHIND_THE_LINE - LINE);
            (battle.in_the_trench, battle.outside) = (0, 0);
            prop_assert!(!battle.holds(at));
        }

        #[test]
        fn a_day_ends_by_who_is_left_and_who_is_through(standing in 0..2_usize, past in 0..2 * BREAKTHROUGH, now in 0..2 * DARK, withdrew in prop::option::of(0..2_000_u64)) {
            let mut battle = platoon(0, standing, 0);
            battle.past_the_line = past;
            battle.withdrew_at = withdrew.map(|ago| now.saturating_sub(ago));
            let ending = battle.ending(now);
            let (is_through, is_dark) = (past >= BREAKTHROUGH, now >= DARK);
            prop_assert_eq!(ending.is_some(), is_through || is_dark);
            if ending.is_some() {
                let holds = battle.holds(now);
                let expected = if is_through && (holds || standing == 0) {
                    Ending::Overrun
                } else if holds {
                    Ending::Held
                } else {
                    Ending::GivenUp
                };
                prop_assert_eq!(ending, Some(expected));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: ProptestConfig::default().cases.div_ceil(4), ..Default::default() })]

        /// Waves come one after the other, each with its tanks, until the last has come.
        #[test]
        fn waves_come_one_after_the_other(seed: u64, leader in select(Temperament::ALL.to_vec())) {
            let random = &mut SeededRandom::new(seed);
            let mut battle = UnitBattle::new(random);
            prop_assert_eq!((battle.standing(), battle.waves_sent, battle.is_over()), (PLATOON, 0, true));
            let (mut now, mut last) = (0, None);
            while now < DARK {
                now += UnitBattle::PIECE;
                let before = battle.clone();
                battle.fire = only(0.1, 0.1);
                battle.advance(now, leader, random);
                prop_assert_eq!(battle.fire, Odds::EVEN);
                let has_to = leader.gives_up(battle.losses(), battle.finns());
                prop_assert_eq!(battle.withdraws(), before.withdraws() || has_to);
                if battle.waves_sent > before.waves_sent {
                    prop_assert_eq!(battle.waves_sent, before.waves_sent + 1);
                    let wait = now - last.unwrap_or(0);
                    let (from, to) = if last.is_none() { FIRST_WAVE } else { BETWEEN_WAVES }.into_inner();
                    prop_assert!((from..=to + UnitBattle::PIECE).contains(&wait), "{wait}");
                    last = Some(now);
                    let wave = battle.attack.unwrap();
                    prop_assert_eq!((wave.men, wave.tanks), (MEN_IN_A_WAVE, TANKS[before.waves_sent]));
                }
            }
            prop_assert_eq!(battle.waves_sent, WAVES);
        }
    }
}
