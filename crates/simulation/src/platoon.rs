use serde::{Deserialize, Serialize};

use crate::battle::{ATTACK, FINNISH_AIM, FURTHEST_SHOT, RELOAD, SOVIET_AIM};
use crate::morale::Morale;
use crate::skill::Seasoning;
use crate::soviets::advance;
use crate::tank::{GUN_AIM, GUN_RELOAD, SEES_ALONE_WITHIN};
use crate::terrain::{Mover, Point};
use crate::unit_battle::{
    ATTACKERS_FIRE, LONE_TANK_DESTROYED, Odds, PLATOON_FIRE, TANK_FIRE, hits, metres, shots,
};
use crate::{Cover, Ground, Place, SeededRandom, Terrain, UnitBattle};

/// A platoon that attacks gives up at these losses, and Soviets who defend run at theirs.
const ATTACK_BREAKS_AT: f32 = 0.4;
const DEFENCE_BREAKS_AT: f32 = 0.6;

/// Finns under a company commander, who move and fight as one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Platoon {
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
}

/// A fight between a platoon and one group of Soviets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fight {
    pub group: usize,
    /// Finns in the platoon when it began.
    finns: usize,
    soviets: Attackers,
    kind: Kind,
}

/// Soviets who fight a platoon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Attackers {
    pub men: usize,
    pub tanks: usize,
    /// From 0 to 1.
    pub experience: f32,
}

impl Attackers {
    /// Men who haven't fought before.
    pub fn new(men: usize, tanks: usize) -> Self {
        Self {
            men,
            tanks,
            experience: 0.0,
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
    },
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
    odds: Odds,
}

/// How a fight has gone, once it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Won,
    Overrun,
    /// The platoon broke off, or its attack failed.
    LetGo,
}

impl Platoon {
    pub(crate) fn new(men: usize, at: Point, morale: Morale) -> Self {
        Self {
            men,
            at,
            way: Vec::new(),
            fight: None,
            is_beaten: false,
            morale,
            flees: false,
            away: 0,
            by_hand: false,
        }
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

    pub(crate) fn sets_out(&mut self, to: Point) {
        if self.at == to {
            self.way.clear();
            return;
        }
        let way = Terrain::summa().route(self.at, to, Mover::Skis);
        self.way = way.expect("skiers can go anywhere");
        self.way.reverse();
    }

    pub(crate) fn moves(&mut self, seconds: f32) {
        self.at = advance(self.at, &mut self.way, Mover::Skis, seconds);
    }

    pub(crate) fn is_on_the_way(&self) -> bool {
        let someone_goes = self.everyone() > 0;
        someone_goes && !self.way.is_empty() && !self.is_fighting() && !self.by_hand
    }

    /// Whether it stands in a prepared trench instead of on its way somewhere.
    pub(crate) fn is_entrenched(&self) -> bool {
        self.way.is_empty() && Terrain::is_entrenched(self.at)
    }

    pub(crate) fn is_attacked_by(
        &mut self,
        group: usize,
        soviets: Attackers,
        bunkers: usize,
        barrage: bool,
        random: &mut SeededRandom,
    ) {
        if self.by_hand {
            let kind = Kind::ByHand {
                men: soviets.men,
                tanks: soviets.tanks,
                barrage,
            };
            self.fight = Some(Fight {
                group,
                finns: self.men,
                soviets,
                kind,
            });
            return;
        }
        let finns = self.men;
        let mut battle = UnitBattle::against(
            self.men,
            self.is_entrenched(),
            cover(self.at),
            bunkers,
            soviets,
            self.odds_against(soviets),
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
            kind,
        });
    }

    fn odds_against(&self, soviets: Attackers) -> Odds {
        Odds::between(self.morale.experience(), soviets.experience)
    }

    /// The part of the platoon that this fight has cost so far, from 0 to 1.
    pub(crate) fn lost_in_the_fight(&self) -> f32 {
        let before = self.fight.as_ref().map_or(0, |fight| fight.finns);
        before.saturating_sub(self.men) as f32 / before.max(1) as f32
    }

    pub(crate) fn attacks(&mut self, group: usize, defenders: Attackers, at: Point) {
        let assault = Assault {
            distance: self.at.distance(at).min(FURTHEST_SHOT),
            finns: self.men,
            started_with: self.men,
            soviets: defenders.men,
            tanks: defenders.tanks,
            odds: self.odds_against(defenders),
            finns_cover: cover(self.at),
            soviets_cover: if Terrain::is_entrenched(at) {
                Cover::Trench.chance_left()
            } else {
                cover(at)
            },
        };
        self.fight = Some(Fight {
            group,
            finns: self.men,
            soviets: defenders,
            kind: Kind::Attack(assault),
        });
    }

    /// This many men run by themselves.
    pub(crate) fn men_run(&mut self, men: usize) {
        let men = men.min(self.men);
        self.men -= men;
        self.away += men;
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.run_away(men),
            Some(Kind::Attack(assault)) => assault.finns -= men,
            Some(Kind::ByHand { .. }) | None => {}
        }
    }

    /// Everyone runs, this many metres to the rear.
    pub(crate) fn runs(&mut self, metres: f32) {
        self.fight = None;
        self.is_beaten = true;
        let back = Point {
            north: self.at.north + metres,
            ..self.at
        };
        self.sets_out(back.within_the_map());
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

    /// Breaks off as soon as it can.
    pub(crate) fn breaks_off(&mut self, now: u64) {
        if let Some(fight) = &mut self.fight {
            match &mut fight.kind {
                Kind::Defence(battle) => battle.withdraw(now),
                Kind::Attack(assault) => assault.distance = FURTHEST_SHOT + 1.0,
                Kind::ByHand { .. } => {}
            }
        }
    }

    /// One piece of the fight. Returns how it went once it is over.
    pub(crate) fn fights_on(&mut self, now: u64, random: &mut SeededRandom) -> Option<Outcome> {
        let fight = self.fight.as_mut()?;

        match &mut fight.kind {
            Kind::Defence(battle) => {
                battle.fight_on(now, random);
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
                let outcome = assault.goes_on(fight.soviets.men, random);
                self.men = assault.finns;
                outcome
            }
            Kind::ByHand { .. } => None,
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
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => {
                battle.shell_the_platoon(shells, area, random);
                self.men = battle.standing();
            }
            Some(Kind::Attack(assault)) => {
                let chance = Cover::None.hit_by(shells, area);
                assault.finns -= hits(assault.finns as f32, chance, random);
                self.men = assault.finns;
            }
            Some(Kind::ByHand { .. }) => {}
            None => {
                let cover = if self.is_entrenched() {
                    Cover::Trench
                } else {
                    Cover::None
                };
                self.men -= hits(self.men as f32, cover.hit_by(shells, area), random);
            }
        }
        before - self.men
    }

    /// Shells hit each of the Soviets who fight it with this chance.
    pub(crate) fn shell_its_enemies(&mut self, chance: f32, random: &mut SeededRandom) {
        match self.fight.as_mut().map(|fight| &mut fight.kind) {
            Some(Kind::Defence(battle)) => battle.shell_the_attackers(chance, random),
            Some(Kind::Attack(assault)) => {
                assault.soviets -= hits(assault.soviets as f32, chance, random);
            }
            Some(Kind::ByHand { .. }) | None => {}
        }
    }
}

impl Fight {
    /// Whether shells fall first, if the player fights it.
    pub fn begins_by_hand(&self) -> Option<bool> {
        match self.kind {
            Kind::ByHand { barrage, .. } => Some(barrage),
            Kind::Defence(_) | Kind::Attack(_) => None,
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

    /// The bunkers that still stand around the platoon, if it defends.
    pub fn bunkers(&self) -> usize {
        match &self.kind {
            Kind::Defence(battle) => battle.bunkers(),
            Kind::Attack(_) | Kind::ByHand { .. } => 0,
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
        }
    }
}

impl Assault {
    fn goes_on(&mut self, soviets_before: usize, random: &mut SeededRandom) -> Option<Outcome> {
        if self.distance > FURTHEST_SHOT {
            return Some(Outcome::LetGo);
        }
        // They stop half the time to shoot.
        self.distance -= metres(ATTACK) / 2.0;
        let closeness = 1.0 - self.distance.max(0.0) / FURTHEST_SHOT;
        let ours = FINNISH_AIM * PLATOON_FIRE * closeness * self.soviets_cover * self.odds.ours;
        let theirs = SOVIET_AIM * ATTACKERS_FIRE * closeness * self.finns_cover * self.odds.theirs;
        let fallen = hits(shots(self.finns, RELOAD) / 2.0, ours, random);
        let tanks = GUN_AIM * TANK_FIRE * self.finns_cover;
        let lost = hits(shots(self.soviets, RELOAD), theirs, random)
            + hits(shots(self.tanks, GUN_RELOAD), tanks * closeness, random);
        self.soviets -= fallen.min(self.soviets);
        self.finns -= lost.min(self.finns);
        if self.distance < SEES_ALONE_WITHIN {
            self.tanks -= hits(self.tanks as f32, LONE_TANK_DESTROYED, random);
        }
        let lost = (self.started_with - self.finns) as f32;
        let fallen = (soviets_before - self.soviets) as f32;
        if lost >= self.started_with as f32 * ATTACK_BREAKS_AT {
            Some(Outcome::LetGo)
        } else if fallen >= soviets_before as f32 * DEFENCE_BREAKS_AT || self.distance <= 0.0 {
            Some(Outcome::Won)
        } else {
            None
        }
    }
}

fn cover(at: Point) -> f32 {
    let cover = match Terrain::summa().ground(at) {
        Ground::Woods | Ground::Village => Cover::Trees,
        Ground::Open | Ground::Swamp | Ground::Ice | Ground::Road => Cover::None,
    };
    cover.chance_left()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PLATOON;

    #[test]
    fn a_platoon_whose_men_have_all_run_gathers_behind_once_they_are_calm() {
        let post = Point::from(Terrain::SUMMA_VILLAGE);
        let usual = Morale::usual(50, 1.0);
        let mut platoon = Platoon::new(30, post, usual);
        platoon.men_run(30);
        platoon.flees = true;
        platoon.runs(800.0);
        assert_eq!((platoon.men(), platoon.away()), (0, 30));
        while platoon.is_on_the_way() {
            platoon.moves(60.0);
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
        let mut there = anywhere
            .filter(|at| Terrain::summa().ground(*at) == ground && !Terrain::is_entrenched(*at));
        let at = there.next().expect("there is some");
        let attack = |seed| {
            let random = &mut SeededRandom::new(seed);
            let mut platoon = Platoon::new(PLATOON, at, Morale::usual(50, 1.0));
            platoon.is_attacked_by(0, Attackers::new(50, 0), 0, true, random);
            let mut now = 0;
            while platoon.fights_on(now, random).is_none() {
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
}
