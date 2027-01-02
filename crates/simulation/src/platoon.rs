use serde::{Deserialize, Serialize};

use crate::battle::{
    ATTACK, BURST, FINNISH_AIM, FURTHEST_SHOT, MACHINE_GUN_RELOAD, RIFLE_TAKES, SOVIET_AIM,
};
use crate::footing::{Digging, Footing};
use crate::ground::hit_by_shells;
use crate::jobs::{Craft, Gunners};
use crate::morale::Morale;
use crate::skill::Seasoning;
use crate::soviets::advance;
use crate::tactics::{FinnishDrill, SovietDrill};
use crate::tank::{GUN_AIM, GUN_RELOAD, SEES_ALONE_WITHIN};
use crate::terrain::{Mover, Point, SQUARE};
use crate::unit_battle::{LONE_TANK_DESTROYED, Odds, Scene, hits, metres, rounds, shots};
use crate::water::Frozen;
use crate::weather::Sight;
use crate::{Land, Place, SeededRandom, UnitBattle};

/// A platoon that attacks gives up at these losses, and Soviets who defend run at theirs.
pub(crate) const ATTACK_BREAKS_AT: f32 = 0.4;
const DEFENCE_BREAKS_AT: f32 = 0.6;
/// How well both sides and the tanks hit in such a fight, compared with one shot aimed at one man. With
/// these it goes about the way it does man by man.
const ON_THE_ATTACK: f32 = 0.75;
const AT_ATTACKERS: f32 = 2.7;
/// How much of the attackers' fire counts at night, because they only see where the others' shots flash.
const ATTACKS_AT_FLASHES: f32 = 0.93;
const TANKS_AT_ATTACKERS: f32 = 9.0;

/// The platoons of a company go to a place that is this far away together, in metres.
const SHARES_A_WAY_FROM: f32 = 50_000.0;
/// Each of them goes its own way for so many squares at both ends.
const ALONE_FOR: usize = 30;

/// Finns under a company commander, who move and fight as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Platoon {
    pub(crate) land: Land,
    pub(crate) men: usize,
    pub(crate) at: Point,
    /// The rest of the way, with the next point last.
    pub(crate) way: Vec<Point>,
    pub(crate) fight: Option<Fight>,
    /// Whether it ran from a fight. It attacks nobody until its company goes somewhere else.
    pub(crate) is_beaten: bool,
    pub(crate) morale: Morale,
    /// Whether it has run, and follows no Orders until it is calm again.
    pub(crate) flees: bool,
    /// Men who ran by themselves. They come back once the platoon is calm.
    pub(crate) away: usize,
    /// Whether the player leads it. It is fought for man by man somewhere else, stays where it is, and
    /// this only knows the result.
    pub(crate) by_hand: bool,
    /// Whether it only goes where the player sends it.
    pub(crate) is_manual: bool,
    /// If it was sent somewhere by itself, whether it goes for any enemies on its way there.
    pub(crate) attacks_alone: Option<bool>,
    /// Whether it has just got away from the Soviets, who have lost sight of it.
    pub(crate) is_out_of_sight: bool,
    /// Whether it has broken off a fight on its way back, and nobody has caught up with it since.
    pub(crate) got_away: bool,
    pub(crate) radio_man: bool,
    /// How good he is, and its machine gunners.
    pub(crate) on_the_radio: Craft,
    pub(crate) gunners: Gunners,
    pub(crate) digging: Digging,
}

/// How much better than usual a platoon hits men who stay behind their tanks, and how much better they
/// hit it.
const AT_MEN_BEHIND_TANKS: f32 = 0.6;
const MEN_BEHIND_TANKS_HIT: f32 = 1.3;
/// The same for a platoon that lets the tanks pass and shoots at the men behind them.
const AT_MEN_BEHIND_TANKS_LET_PAST: f32 = 0.85;
const MEN_BEHIND_TANKS_LET_PAST_HIT: f32 = 1.1;
/// Men who lie down and run in turns are hit this much less.
const AT_MEN_WHO_RUSH: f32 = 0.7;
/// How much of the defenders' fire hits a platoon that comes from the side.
const FROM_THE_SIDE_HIT: f32 = 0.7;
/// A platoon thrown out of its position with at least this many men can go back in, from this far.
const CAN_STRIKE_BACK: usize = 15;
const STRIKES_BACK_FROM: f32 = 40.0;

/// A fight between a platoon and one group of Soviets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fight {
    pub group: usize,
    /// Finns in the platoon when it began.
    finns: usize,
    soviets: Attackers,
    /// What the platoon's leader does well.
    drill: FinnishDrill,
    kind: Kind,
}

/// Soviets who fight a platoon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Attackers {
    pub men: usize,
    pub tanks: usize,
    /// From 0 to 1.
    pub experience: f32,
    /// What the ground does for the men and for the tanks.
    pub on_foot: Footing,
    pub in_tanks: Footing,
    /// Whether the men stay behind their tanks, which hide them and keep the platoon down.
    pub behind_tanks: bool,
    /// What their leader does well.
    pub drill: SovietDrill,
    /// How good their machine gunners are at that.
    pub gunners: Craft,
}

impl Attackers {
    /// Men who haven't fought before.
    pub fn new(men: usize, tanks: usize) -> Self {
        Self {
            men,
            tanks,
            experience: 0.0,
            on_foot: Footing::EVEN,
            in_tanks: Footing::EVEN,
            behind_tanks: false,
            drill: SovietDrill::default(),
            gunners: Craft::TRAINED,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Kind {
    /// The Soviets attack.
    Defence(UnitBattle),
    /// The platoon attacks.
    Attack(Assault),
    /// The Soviets attack the player's platoon. These are the men and tanks they have left.
    ByHand {
        men: usize,
        tanks: usize,
        barrage: bool,
        /// Whether they stay where they are, and the platoon comes to them.
        they_stay: bool,
    },
    /// The player is close enough to watch it, so it is fought man by man somewhere else.
    Watched(Watched),
}

/// How a fight goes that is fought man by man, without the player.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Watched {
    /// Whether the platoon attacks.
    pub attacks: bool,
    pub finns: usize,
    pub soviets: usize,
    pub tanks: usize,
    pub bunkers: usize,
    /// How many bunkers were blown up since someone watches it.
    pub blown_up: usize,
    pub outcome: Option<Outcome>,
    /// Whether the platoon has run against its Orders.
    pub flees: bool,
    /// Whether it was told to break off.
    pub withdraws: bool,
}

/// A fight at the moment when the player comes close enough to watch it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Underway {
    pub attacks: bool,
    /// The Soviets as they were when it began, and the men and tanks they have left.
    pub soviets: Attackers,
    pub left: (usize, usize),
    /// How far apart both sides are, in metres.
    pub distance: f32,
    pub bunkers: usize,
    /// How deep the holes are that the platoon has dug for itself, from 0 to 1.
    pub dug: f32,
}

/// A platoon closing in on Soviets who stay where they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Assault {
    distance: f32,
    finns: usize,
    started_with: usize,
    soviets: usize,
    tanks: usize,
    finns_cover: f32,
    soviets_cover: f32,
    tanks_cover: f32,
    odds: Odds,
}

/// How a fight has gone, once it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Outcome {
    Won,
    Overrun,
    /// The platoon broke off, or its attack failed.
    LetGo,
}

impl Platoon {
    pub(crate) fn new(land: Land, men: usize, at: Point, morale: Morale) -> Self {
        Self {
            land,
            men,
            at,
            way: Vec::new(),
            fight: None,
            is_beaten: false,
            morale,
            flees: false,
            away: 0,
            by_hand: false,
            is_manual: false,
            attacks_alone: None,
            is_out_of_sight: false,
            got_away: false,
            radio_man: men > 0,
            on_the_radio: Craft::TRAINED,
            gunners: Gunners::trained(men),
            digging: Digging::DONE,
        }
    }

    /// Whether the player is close enough to its fight to see everyone in it.
    pub(crate) fn is_watched(&self) -> bool {
        let fight = self.fight.as_ref();
        fight.is_some_and(|fight| fight.watched().is_some())
    }

    pub(crate) fn has_a_radio_man(&self) -> bool {
        self.men > 0 && self.radio_man
    }

    /// Finns standing.
    pub fn men(&self) -> usize {
        self.men
    }

    /// From 0 to 100.
    pub fn morale(&self) -> f32 {
        self.morale.left()
    }

    /// What it has been through, from 0 to 1.
    pub fn experience(&self) -> f32 {
        self.morale.experience()
    }

    pub fn seasoning(&self) -> Seasoning {
        Seasoning::of(self.experience())
    }

    /// Everyone who is here gives up. Returns how many that is.
    pub(crate) fn surrenders(&mut self) -> usize {
        self.fight = None;
        self.way.clear();
        std::mem::take(&mut self.men)
    }

    /// Whether it has run against its Orders.
    pub fn flees(&self) -> bool {
        self.flees
    }

    /// Men who ran by themselves.
    pub fn away(&self) -> usize {
        self.away
    }

    /// Finns who are alive, here or not.
    pub(crate) fn everyone(&self) -> usize {
        self.men + self.away
    }

    pub fn place(&self) -> Place {
        self.at.into()
    }

    pub fn is_fighting(&self) -> bool {
        self.fight.is_some()
    }

    pub(crate) fn sets_out(&mut self, to: Point, now: u64) {
        self.got_away = false;
        if self.at == to {
            self.way.clear();
            return;
        }
        let ground = &self.land.ground;
        self.way = ground.way_for_men(self.at, to, Mover::Skis, self.land.ice(now));
        self.way.reverse();
    }

    /// The way that it has just set out on, if that is long enough for the rest of its company to share it. Looking
    /// for a way through half the country takes long.
    pub(crate) fn way_to_share(&self) -> Option<Vec<Point>> {
        let to = self.way.first()?;
        (self.at.distance(*to) >= SHARES_A_WAY_FROM).then(|| self.way.clone())
    }

    /// Sets out for a place close to where another platoon goes. It joins that one's way after a while, and leaves
    /// it again before the end. Returns whether it can.
    pub(crate) fn goes_along(&mut self, its_way: &[Point], to: Point, now: u64) -> bool {
        let Some(shared) = its_way.get(ALONE_FOR..its_way.len().saturating_sub(ALONE_FOR)) else {
            return false;
        };
        let (Some(&joins), Some(&leaves)) = (shared.last(), shared.first()) else {
            return false;
        };
        let is_close =
            |a: Point, b: Point| a.distance(b) <= 2.0 * (ALONE_FOR as f32 * SQUARE as f32);
        if !is_close(self.at, joins) || !is_close(leaves, to) {
            return false;
        }
        let (ground, ice) = (&self.land.ground, self.land.ice(now));
        let goes = |from, to| ground.route(from, to, Mover::Skis, ice);
        let (Some(there), Some(rest)) = (goes(self.at, joins), goes(leaves, to)) else {
            return false;
        };
        let is_detour = |way: &[Point]| way.len() > 2 * ALONE_FOR;
        if is_detour(&there) || is_detour(&rest) {
            return false;
        }
        self.got_away = false;
        self.way = there;
        self.way.extend(shared.iter().rev().skip(1));
        self.way.extend(rest);
        self.way.reverse();
        true
    }

    pub(crate) fn plans_again(&mut self, ice: (Frozen, Frozen)) {
        let ground = &self.land.ground;
        ground.plans_again(&mut self.way, self.at, Mover::Skis, ice);
    }

    pub(crate) fn moves(&mut self, now: u64, seconds: f32) {
        self.at = advance(self.land, self.at, &mut self.way, Mover::Skis, now, seconds);
        self.got_away &= self.is_on_the_way();
    }

    pub(crate) fn is_on_the_way(&self) -> bool {
        let someone_goes = self.everyone() > 0;
        someone_goes && !self.way.is_empty() && !self.is_fighting() && !self.by_hand
    }

    /// It digs in where it stays, and only begins while it is quiet. An attack takes it out of its holes.
    pub(crate) fn digs(&mut self, is_quiet: bool, steps: u64) {
        let attacks = self.fight.as_ref().is_some_and(Fight::is_an_attack);
        let stays = self.way.is_empty() && !attacks;
        let is_quiet = is_quiet && !self.is_fighting();
        self.digging.goes_on_if_quiet(stays, is_quiet, steps);
    }

    fn footing(&self) -> Footing {
        Footing::of_infantry(self.land, self.at, self.digging)
    }

    /// Whether it stands in a prepared trench or has dug its own holes.
    pub fn is_dug_in(&self) -> bool {
        self.is_entrenched() || self.digging.is_done()
    }

    /// Whether it stands in a prepared trench instead of on its way somewhere.
    pub(crate) fn is_entrenched(&self) -> bool {
        self.way.is_empty() && self.land.ground.is_entrenched(self.at)
    }

    pub(crate) fn is_attacked_by(
        &mut self,
        group: usize,
        soviets: Attackers,
        bunkers: usize,
        barrage: bool,
        drill: FinnishDrill,
        random: &mut SeededRandom,
    ) {
        if self.by_hand {
            let kind = Kind::ByHand {
                men: soviets.men,
                tanks: soviets.tanks,
                barrage,
                they_stay: false,
            };
            self.fight = Some(Fight {
                group,
                finns: self.men,
                soviets,
                drill,
                kind,
            });
            return;
        }
        let finns = self.men;
        let mut odds = self.odds_against(soviets, drill);
        odds.theirs *= soviets.on_foot.attack;
        let mut battle = UnitBattle::against(
            self.men,
            self.is_entrenched(),
            self.footing(),
            bunkers,
            soviets,
            (odds, drill),
        );
        if barrage {
            battle.comes_under_a_barrage(random);
        }
        self.men = battle.standing();
        let kind = Kind::Defence(battle);
        self.fight = Some(Fight {
            group,
            finns,
            soviets,
            drill,
            kind,
        });
    }

    fn odds_against(&self, soviets: Attackers, drill: FinnishDrill) -> Odds {
        let mut odds = Odds::between(self.morale.experience(), soviets.experience);
        if soviets.behind_tanks {
            let (ours, theirs) = if drill.lets_tanks_pass {
                (AT_MEN_BEHIND_TANKS_LET_PAST, MEN_BEHIND_TANKS_LET_PAST_HIT)
            } else {
                (AT_MEN_BEHIND_TANKS, MEN_BEHIND_TANKS_HIT)
            };
            odds.ours *= ours;
            odds.theirs *= theirs;
        }
        if soviets.drill.rushes {
            odds.ours *= AT_MEN_WHO_RUSH;
        }
        odds
    }

    /// The part of the platoon that this fight has cost so far, from 0 to 1.
    pub(crate) fn lost_in_the_fight(&self) -> f32 {
        let before = self.fight.as_ref().map_or(0, |fight| fight.finns);
        before.saturating_sub(self.men) as f32 / before.max(1) as f32
    }

    /// Attacks these Soviets, who first see it from this many metres.
    pub(crate) fn attacks(
        &mut self,
        group: usize,
        defenders: Attackers,
        at: Point,
        seen_from: f32,
        drill: FinnishDrill,
    ) {
        let footing = self.footing();
        let mut odds = self.odds_against(defenders, drill);
        odds.ours *= footing.attack;
        if drill.goes_around {
            odds.theirs *= FROM_THE_SIDE_HIT;
        }
        let assault = Assault {
            distance: self.at.distance(at).min(seen_from),
            finns: self.men,
            started_with: self.men,
            soviets: defenders.men,
            tanks: defenders.tanks,
            odds,
            finns_cover: footing.hit,
            soviets_cover: defenders.on_foot.hit,
            tanks_cover: defenders.in_tanks.hit,
        };
        self.fight = Some(Fight {
            group,
            finns: self.men,
            soviets: defenders,
            drill,
            kind: Kind::Attack(assault),
        });
    }

    /// Goes back at the Soviets who have just thrown it out of its position, if its leader knows how
    /// and enough men are left. Returns whether it does.
    pub(crate) fn strikes_back(&mut self, defenders: Attackers, now: u64) -> bool {
        let Some(fight) = &self.fight else {
            return false;
        };
        let is_able = !fight.is_an_attack() && self.men >= CAN_STRIKE_BACK;
        if !is_able || !fight.drill.strikes_back || defenders.men == 0 {
            return false;
        }
        let (group, drill, finns) = (fight.group, fight.drill, fight.finns);
        // The Soviets are in its holes now.
        self.digging = Digging::default();
        let from = self.land.behind(self.at, STRIKES_BACK_FROM, now);
        self.attacks(group, defenders, from, STRIKES_BACK_FROM, drill);
        // What the first part cost counts too.
        self.fight.as_mut().expect("it attacks").finns = finns;
        true
    }

    /// This many men run by themselves.
    pub(crate) fn men_run(&mut self, men: usize) {
        let men = men.min(self.men);
        self.men -= men;
        self.away += men;
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.run_away(men),
            Some(Kind::Attack(assault)) => assault.finns -= men,
            Some(Kind::ByHand { .. } | Kind::Watched(_)) | None => {}
        }
    }

    /// Whether it stops infantry that wants to get past it.
    pub(crate) fn holds_a_line(&self) -> bool {
        self.men > 0 && !self.flees && !self.gets_away()
    }

    /// Everyone runs, this many metres to the rear.
    pub(crate) fn runs(&mut self, metres: f32, now: u64) {
        self.fight = None;
        self.is_beaten = true;
        self.sets_out(self.land.behind(self.at, metres, now), now);
    }

    /// Without a fight, men calm down after a while, and those who ran come back. Returns whether the
    /// whole platoon had run and can be led again.
    pub(crate) fn rests(&mut self, steps: u64, usual: Morale, fear: i32) -> bool {
        self.morale.rests(steps, usual, fear);
        if !self.morale.is_calm() || self.everyone() == 0 {
            return false;
        }
        self.men += std::mem::take(&mut self.away);
        self.way.is_empty() && std::mem::take(&mut self.flees)
    }

    /// Where its way ends.
    pub(crate) fn goes_to(&self) -> Point {
        self.way.first().copied().unwrap_or(self.at)
    }

    /// Whether it was thrown back, and is calm enough by now to go back to its post.
    pub(crate) fn is_thrown_back(&self) -> bool {
        let is_led = self.men > 0 && !self.flees && !self.by_hand;
        self.is_beaten && is_led && self.way.is_empty() && self.morale.is_calm()
    }

    pub(crate) fn can_attack(&self) -> bool {
        self.men > 0 && !self.is_beaten && !self.flees && !self.by_hand
    }

    /// Whether it is running away, or has got away from a fight and goes on. Nobody on foot catches men on
    /// skis.
    pub(crate) fn gets_away(&self) -> bool {
        self.is_out_of_sight
            || (self.flees || self.is_beaten || self.got_away) && self.is_on_the_way()
    }

    /// Breaks off as soon as it can.
    pub(crate) fn breaks_off(&mut self, now: u64) {
        if let Some(fight) = &mut self.fight {
            match &mut fight.kind {
                Kind::Defence(battle) => battle.withdraw(now),
                Kind::Attack(assault) => assault.distance = FURTHEST_SHOT + 1.0,
                Kind::ByHand { .. } => {}
                Kind::Watched(fight) => fight.withdraws = true,
            }
        }
    }

    /// One piece of the fight. Returns how it went once it is over.
    /// `fire` is what the lack of ammunition leaves of the fire of both sides.
    pub(crate) fn fights_on(
        &mut self,
        now: u64,
        fire: Odds,
        random: &mut SeededRandom,
    ) -> Option<Outcome> {
        let fight = self.fight.as_mut()?;
        match &mut fight.kind {
            Kind::Defence(battle) => {
                battle.fight_on(now, self.land.sight(now), fire, random);
                self.men = battle.standing();
                if battle.is_overrun_by(fight.soviets.men) {
                    Some(Outcome::Overrun)
                } else if battle.is_away(now) {
                    Some(Outcome::LetGo)
                } else {
                    battle.is_over().then_some(Outcome::Won)
                }
            }
            Kind::Attack(assault) => {
                let outcome =
                    assault.goes_on(fight.soviets.men, self.land.sight(now), fire, random);
                self.men = assault.finns;
                outcome
            }
            Kind::ByHand { .. } => None,
            Kind::Watched(fight) => {
                self.men = fight.finns;
                fight.outcome
            }
        }
    }

    /// Shells land all around it. Returns how many Finns they kill.
    pub(crate) fn is_shelled(
        &mut self,
        shells: f32,
        area: f32,
        random: &mut SeededRandom,
    ) -> usize {
        let before = self.men;
        let chance = hit_by_shells(self.footing().shells, shells, area);
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => {
                battle.shell_the_platoon(shells, area, random);
                self.men = battle.standing();
            }
            Some(Kind::Attack(assault)) => {
                assault.finns -= hits(assault.finns as f32, chance, random);
                self.men = assault.finns;
            }
            Some(Kind::ByHand { .. } | Kind::Watched(_)) => {}
            None => self.men -= hits(self.men as f32, chance, random),
        }
        before - self.men
    }

    /// The player's platoon has come upon Soviets who stay where they are.
    pub(crate) fn meets_by_hand(&mut self, group: usize, soviets: Attackers) {
        self.fight = Some(Fight {
            group,
            finns: self.men,
            soviets,
            drill: FinnishDrill::default(),
            kind: Kind::ByHand {
                men: soviets.men,
                tanks: soviets.tanks,
                barrage: false,
                they_stay: true,
            },
        });
    }

    /// Someone else shoots one of the Soviets who fight it.
    pub(crate) fn loses_an_enemy(&mut self) {
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.loses_an_attacker(),
            Some(Kind::Attack(assault)) => assault.soviets -= 1,
            Some(Kind::ByHand { .. } | Kind::Watched(_)) | None => {}
        }
    }

    /// Someone else stops one of the tanks of this group, which may be fighting the platoon.
    pub(crate) fn sees_a_tank_stopped(&mut self, group: usize) {
        let fight = self.fight.as_mut().filter(|fight| fight.group == group);
        match fight.map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.sees_a_tank_stopped(),
            Some(Kind::Attack(assault)) => assault.tanks = assault.tanks.saturating_sub(1),
            Some(Kind::ByHand { .. } | Kind::Watched(_)) | None => {}
        }
    }

    /// Shells hit each of the Soviets who fight it with this chance.
    pub(crate) fn shell_its_enemies(&mut self, chance: f32, random: &mut SeededRandom) -> usize {
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.shell_the_attackers(chance, random),
            Some(Kind::Attack(assault)) => {
                let fallen = hits(assault.soviets as f32, chance, random);
                assault.soviets -= fallen;
                fallen
            }
            Some(Kind::ByHand { .. } | Kind::Watched(_)) | None => 0,
        }
    }
}

impl Fight {
    pub fn is_an_attack(&self) -> bool {
        match self.kind {
            Kind::Attack(_) => true,
            Kind::Watched(fight) => fight.attacks,
            Kind::Defence(_) | Kind::ByHand { .. } => false,
        }
    }

    /// How it goes man by man, if the player watches it.
    pub fn watched(&self) -> Option<Watched> {
        match self.kind {
            Kind::Watched(fight) => Some(fight),
            _ => None,
        }
    }

    /// Whether the player could watch it from now on. Whoever is running back already is let go.
    pub fn can_be_watched(&self) -> bool {
        self.watched().is_none() && self.scene().is_some_and(|scene| !scene.runs_back)
    }

    /// The player watches it from now on.
    pub fn is_watched(&mut self, finns: usize, dug: f32) -> Underway {
        let scene = self.scene().expect("someone still fights");
        let underway = Underway {
            attacks: self.is_an_attack(),
            soviets: self.soviets,
            left: self.soviets_left(),
            distance: scene.distance,
            bunkers: self.bunkers(),
            dug,
        };
        self.kind = Kind::Watched(Watched {
            attacks: underway.attacks,
            finns,
            soviets: underway.left.0,
            tanks: underway.left.1,
            bunkers: underway.bunkers,
            blown_up: 0,
            outcome: None,
            flees: false,
            withdraws: matches!(&self.kind, Kind::Defence(battle) if battle.withdraws()),
        });
        underway
    }

    /// What has happened there since.
    pub fn goes_man_by_man(&mut self, now: Watched) {
        if let Kind::Watched(fight) = &mut self.kind {
            let withdraws = fight.withdraws;
            *fight = Watched { withdraws, ..now };
        }
    }

    /// Whether shells fall first and whether the Soviets wait for the platoon, if the player fights it.
    pub fn begins_by_hand(&self) -> Option<(bool, bool)> {
        match self.kind {
            Kind::ByHand {
                barrage, they_stay, ..
            } => Some((barrage, they_stay)),
            Kind::Defence(_) | Kind::Attack(_) | Kind::Watched(_) => None,
        }
    }

    /// What the player's platoon has left of the Soviets so far.
    pub fn goes_by_hand(&mut self, left: (usize, usize)) {
        if let Kind::ByHand { men, tanks, .. } = &mut self.kind {
            (*men, *tanks) = left;
        }
    }

    /// The Soviets as they were when it began.
    pub fn soviets(&self) -> Attackers {
        self.soviets
    }

    /// What someone who watches the fight sees of it. Whoever leads one by hand sees it for themselves.
    pub fn scene(&self) -> Option<Scene> {
        match &self.kind {
            Kind::Defence(battle) => battle.scene(),
            Kind::Attack(assault) => Some(Scene {
                distance: assault.distance.max(0.0),
                tanks_ahead: 0.0,
                lies_down: false,
                runs_back: false,
                finns_shoot: true,
                soviets_shoot: true,
            }),
            Kind::ByHand { .. } | Kind::Watched(_) => None,
        }
    }

    /// The rounds that so many Finns and the Soviets have fired in the last piece of it, if they had enough.
    /// Fights that are fought man by man count their own.
    pub fn rounds_fired(&self, finns: usize) -> (f32, f32) {
        let Some(scene) = self.scene() else {
            return (0.0, 0.0);
        };
        let from = |shoots: bool, men: usize| if shoots { shots(men, RIFLE_TAKES) } else { 0.0 };
        let machine_guns = shots(self.bunkers().min(finns), MACHINE_GUN_RELOAD) * BURST as f32;
        let bunkers = if scene.finns_shoot { machine_guns } else { 0.0 };
        let (soviets, _) = self.soviets_left();
        (
            from(scene.finns_shoot, finns) + bunkers,
            // They run half the time.
            from(scene.soviets_shoot, soviets) / 2.0,
        )
    }

    /// How many bunkers Soviets with charges have blown up around it.
    pub fn blown_up(&self) -> usize {
        match &self.kind {
            Kind::Defence(battle) => battle.blown_up(),
            Kind::Attack(_) | Kind::ByHand { .. } => 0,
            Kind::Watched(fight) => fight.blown_up,
        }
    }

    /// The bunkers that still stand around the platoon, if it defends.
    pub fn bunkers(&self) -> usize {
        match &self.kind {
            Kind::Defence(battle) => battle.bunkers(),
            Kind::Attack(_) | Kind::ByHand { .. } => 0,
            Kind::Watched(fight) => fight.bunkers,
        }
    }

    /// The Soviets and tanks who are left.
    pub fn soviets_left(&self) -> (usize, usize) {
        match &self.kind {
            Kind::Defence(battle) => (
                self.soviets.men - battle.soviet_losses(),
                self.soviets.tanks - battle.tanks_destroyed(),
            ),
            Kind::Attack(assault) => (assault.soviets, assault.tanks),
            Kind::ByHand { men, tanks, .. } => (*men, *tanks),
            Kind::Watched(fight) => (fight.soviets, fight.tanks),
        }
    }
}

impl Assault {
    fn goes_on(
        &mut self,
        soviets_before: usize,
        sight: Sight,
        fire: Odds,
        random: &mut SeededRandom,
    ) -> Option<Outcome> {
        if self.distance > FURTHEST_SHOT {
            return Some(Outcome::LetGo);
        }
        // They stop half the time to shoot.
        let is_close = self.distance <= 0.0;
        self.distance -= metres(ATTACK) / 2.0;
        let is_seen = self.distance <= sight.visibility;
        let closeness = if is_seen {
            1.0 - self.distance.max(0.0) / FURTHEST_SHOT
        } else {
            0.0
        };
        let seen = if sight.dark { ATTACKS_AT_FLASHES } else { 1.0 };
        let ours = ON_THE_ATTACK
            * seen
            * FINNISH_AIM
            * closeness
            * self.soviets_cover
            * self.odds.ours
            * fire.ours;
        let theirs = AT_ATTACKERS
            * SOVIET_AIM
            * closeness
            * self.finns_cover
            * self.odds.theirs
            * fire.theirs;
        // Once they are there, nobody runs anymore.
        let part = if is_close { 1.0 } else { 0.5 };
        let fallen = hits(rounds(self.finns) * part, ours, random);
        let tanks = TANKS_AT_ATTACKERS * GUN_AIM * self.finns_cover;
        let lost = hits(rounds(self.soviets), theirs, random)
            + hits(shots(self.tanks, GUN_RELOAD), tanks * closeness, random);
        self.soviets -= fallen.min(self.soviets);
        self.finns -= lost.min(self.finns);
        if self.distance < SEES_ALONE_WITHIN {
            self.tanks -= hits(
                self.tanks as f32,
                LONE_TANK_DESTROYED * self.tanks_cover,
                random,
            );
        }
        let lost = (self.started_with - self.finns) as f32;
        let fallen = (soviets_before - self.soviets) as f32;
        let are_beaten = if soviets_before == 0 {
            self.tanks == 0
        } else {
            fallen >= soviets_before as f32 * DEFENCE_BREAKS_AT
        };
        if lost >= self.started_with as f32 * ATTACK_BREAKS_AT {
            Some(Outcome::LetGo)
        } else if are_beaten {
            Some(Outcome::Won)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ground;
    use crate::battle::PLATOON;
    use crate::day::NOON;

    /// Uses none of the good tactics.
    const POOR: FinnishDrill = FinnishDrill {
        holds_fire: false,
        lets_tanks_pass: false,
        goes_around: false,
        strikes_back: false,
    };

    #[test]
    fn a_platoon_whose_men_have_all_run_gathers_behind_once_they_are_calm() {
        let post = Point::from(Land::summa().ground.towns[0]);
        let usual = Morale::usual(50, 1.0);
        let mut platoon = Platoon::new(Land::summa(), 30, post, usual);
        platoon.men_run(30);
        platoon.flees = true;
        platoon.runs(800.0, 0);
        assert_eq!((platoon.men(), platoon.away()), (0, 30));
        while platoon.is_on_the_way() {
            platoon.moves(0, 60.0);
        }
        assert!(platoon.rests(1, usual, 0));
        assert_eq!((platoon.men(), platoon.away()), (30, 0));
        assert!((platoon.at.distance(post) - 800.0).abs() < 50.0);
    }
    /// What the same attacks cost platoons on this ground, away from the trenches.
    fn losses_on(ground: Ground) -> usize {
        let anywhere = (0..7_000).step_by(100).map(|east| Point {
            east: east as f32,
            north: 1_900.0,
        });
        let mut there = anywhere.filter(|at| {
            Land::summa().ground.ground(*at) == ground && !Land::summa().ground.is_entrenched(*at)
        });
        let at = there.next().expect("there is some");
        let attack = |seed| {
            let random = &mut SeededRandom::new(seed);
            let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(50, 1.0));
            // In foxholes they are as safe anywhere.
            platoon.digging = Digging::default();
            platoon.is_attacked_by(0, Attackers::new(50, 0), 0, true, POOR, random);
            let mut now = 0;
            while platoon.fights_on(now, Odds::EVEN, random).is_none() {
                now += UnitBattle::PIECE;
            }
            PLATOON - platoon.men()
        };
        (0..400).map(attack).sum()
    }

    #[test]
    fn the_same_attack_costs_more_men_in_the_open() {
        let (open, woods) = (losses_on(Ground::Open), losses_on(Ground::Woods));
        assert!(2 * open > 3 * woods, "{open} {woods}");
    }

    #[test]
    fn men_behind_their_tanks_hit_more_and_are_hit_less() {
        let at = Point::from(Land::summa().ground.towns[0]);
        let platoon = Platoon::new(Land::summa(), 40, at, Morale::usual(50, 1.0));
        let soviets = Attackers::new(50, 3);
        let alone = platoon.odds_against(soviets, POOR);
        let behind = Attackers {
            behind_tanks: true,
            ..soviets
        };
        let lets_tanks_pass = FinnishDrill {
            lets_tanks_pass: true,
            ..POOR
        };
        for (drill, ours, theirs) in [(POOR, 0.6, 1.3), (lets_tanks_pass, 0.85, 1.1)] {
            let together = platoon.odds_against(behind, drill);
            assert!((together.ours - ours * alone.ours).abs() < 1e-5);
            assert!((together.theirs - theirs * alone.theirs).abs() < 1e-5);
        }
    }

    #[test]
    fn an_attack_that_is_seen_late_costs_fewer_men() {
        let at = Point::from(Land::summa().ground.towns[0]);
        let losses = |seen_from: f32| -> usize {
            let attack = |seed| {
                let random = &mut SeededRandom::new(seed);
                let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(50, 1.0));
                platoon.at.north += 110.0;
                platoon.attacks(0, Attackers::new(45, 0), at, seen_from, POOR);
                while platoon.fights_on(0, Odds::EVEN, random).is_none() {}
                PLATOON - platoon.men()
            };
            (0..200).map(attack).sum()
        };
        let (day, night) = (losses(110.0), losses(44.0));
        assert!(night * 20 < day * 19, "{night} {day}");
    }

    #[test]
    fn a_platoon_that_attacks_lone_tanks_has_to_destroy_them() {
        let random = &mut SeededRandom::new(1);
        let at = Point::from(Land::summa().ground.towns[0]);
        let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(50, 1.0));
        platoon.attacks(0, Attackers::new(0, 1), at, 0.0, POOR);
        let outcome = loop {
            if let Some(outcome) = platoon.fights_on(0, Odds::EVEN, random) {
                break outcome;
            }
        };
        let (_, tanks) = platoon.fight.as_ref().unwrap().soviets_left();
        assert_eq!(tanks == 0, outcome == Outcome::Won);
    }

    /// Men lost by a platoon in the open woods and by fifty Soviets who attack it, and how often it is
    /// overrun, over many fights.
    fn costs(ours: FinnishDrill, theirs: SovietDrill, tanks: usize) -> (usize, usize, usize) {
        let at = Point::from(Land::summa().ground.towns[0]);
        costs_at(at, 50, ours, theirs, tanks)
    }

    /// The same in a trench with two bunkers, against eighty Soviets.
    fn costs_in_a_trench(theirs: SovietDrill) -> (usize, usize, usize) {
        costs_at(
            Point::from(Land::summa().ground.trenches[0][0]),
            80,
            POOR,
            theirs,
            0,
        )
    }

    fn costs_at(
        at: Point,
        attackers: usize,
        ours: FinnishDrill,
        theirs: SovietDrill,
        tanks: usize,
    ) -> (usize, usize, usize) {
        let mut costs = (0, 0, 0);
        for seed in 0..2_000 {
            let random = &mut SeededRandom::new(seed);
            let mut platoon = Platoon::new(Land::summa(), 30, at, Morale::usual(50, 1.0));
            let soviets = Attackers {
                drill: theirs,
                ..Attackers::new(attackers, tanks)
            };
            platoon.is_attacked_by(0, soviets, 2, false, ours, random);
            let mut now = NOON;
            let outcome = loop {
                now += UnitBattle::PIECE;
                if let Some(outcome) = platoon.fights_on(now, Odds::EVEN, random) {
                    break outcome;
                }
            };
            let (men, _) = platoon.fight.as_ref().unwrap().soviets_left();
            costs.0 += 30 - platoon.men();
            costs.1 += attackers - men;
            costs.2 += usize::from(outcome == Outcome::Overrun);
        }
        costs
    }

    #[test]
    fn each_good_tactic_of_the_finns_helps_them() {
        let poor = costs(POOR, SovietDrill::default(), 0);
        let holds_fire = FinnishDrill {
            holds_fire: true,
            ..POOR
        };
        let good = costs(holds_fire, SovietDrill::default(), 0);
        assert!(good.0 * 10 < poor.0 * 9, "{good:?} {poor:?}");
        let poor = costs(POOR, SovietDrill::default(), 3);
        let lets_tanks_pass = FinnishDrill {
            lets_tanks_pass: true,
            ..POOR
        };
        let good = costs(lets_tanks_pass, SovietDrill::default(), 3);
        assert!(good.0 < poor.0, "{good:?} {poor:?}");
    }

    #[test]
    fn each_good_tactic_of_the_soviets_helps_them() {
        let none = SovietDrill::default();
        let poor = costs_in_a_trench(none);
        for drill in [
            SovietDrill {
                rushes: true,
                ..none
            },
            SovietDrill {
                follows_the_barrage: true,
                ..none
            },
            SovietDrill {
                blows_up_bunkers: true,
                ..none
            },
        ] {
            let good = costs_in_a_trench(drill);
            assert!(good.2 > poor.2, "{drill:?} {good:?} {poor:?}");
        }
    }

    #[test]
    fn a_platoon_that_goes_around_loses_fewer_men() {
        let at = Point::from(Land::summa().ground.towns[0]);
        let losses = |drill: FinnishDrill| -> usize {
            let attack = |seed| {
                let random = &mut SeededRandom::new(seed);
                let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(50, 1.0));
                platoon.at.north += 110.0;
                platoon.attacks(0, Attackers::new(30, 0), at, 110.0, drill);
                while platoon.fights_on(0, Odds::EVEN, random).is_none() {}
                PLATOON - platoon.men()
            };
            (0..200).map(attack).sum()
        };
        let goes_around = FinnishDrill {
            goes_around: true,
            ..POOR
        };
        assert!(losses(goes_around) * 10 < losses(POOR) * 9);
    }

    #[test]
    fn only_a_platoon_with_enough_men_and_a_good_leader_strikes_back_and_only_once() {
        let strikes_back = |men, strikes_back| {
            let drill = FinnishDrill {
                strikes_back,
                ..POOR
            };
            let at = Point::from(Land::summa().ground.towns[0]);
            let mut platoon = Platoon::new(Land::summa(), men, at, Morale::usual(50, 1.0));
            let random = &mut SeededRandom::new(1);
            let soviets = Attackers::new(50, 0);
            platoon.is_attacked_by(0, soviets, 0, false, drill, random);
            let first = platoon.strikes_back(soviets, 0);
            assert!(!platoon.strikes_back(soviets, 0));
            first
        };
        assert!(strikes_back(15, true));
        assert!(!strikes_back(14, true) && !strikes_back(15, false));
    }

    /// Fights the same attacks with this much fire and says how many Finns and Soviets fell.
    fn fallen_with(fire: Odds, storms: bool) -> [usize; 2] {
        let mut fallen = [0; 2];
        for seed in 0..60 {
            let random = &mut SeededRandom::new(seed);
            let at = Point::from(Land::summa().ground.towns[0]);
            let mut platoon = Platoon::new(Land::summa(), PLATOON, at, Morale::usual(50, 1.0));
            let soviets = Attackers::new(50, 0);
            if storms {
                let from = Point {
                    north: at.north - 100.0,
                    ..at
                };
                platoon.attacks(0, soviets, from, 100.0, POOR);
            } else {
                platoon.is_attacked_by(0, soviets, 0, true, POOR, random);
            }
            for now in 0..200 {
                if platoon
                    .fights_on(now * UnitBattle::PIECE, fire, random)
                    .is_some()
                {
                    break;
                }
                let fight = platoon.fight.as_ref().unwrap();
                let left = fight.soviets_left().0;
                if left < 25 || platoon.men < PLATOON / 2 {
                    break;
                }
            }
            fallen[0] += PLATOON - platoon.men;
            fallen[1] += 50 - platoon.fight.as_ref().map_or(0, |it| it.soviets_left().0);
        }
        fallen
    }

    #[test]
    fn whoever_has_few_rounds_kills_fewer() {
        for storms in [false, true] {
            let even = fallen_with(Odds::EVEN, storms);
            let we_have_few = fallen_with(
                Odds {
                    ours: 0.2,
                    theirs: 1.0,
                },
                storms,
            );
            let they_have_few = fallen_with(
                Odds {
                    ours: 1.0,
                    theirs: 0.2,
                },
                storms,
            );
            assert!(we_have_few[1] * 5 < even[1] * 4, "{even:?} {we_have_few:?}");
            assert!(
                they_have_few[0] * 5 < even[0] * 4,
                "{even:?} {they_have_few:?}"
            );
        }
    }
}
