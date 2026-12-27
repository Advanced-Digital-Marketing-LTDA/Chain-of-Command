use serde::{Deserialize, Serialize};

use crate::battle::{ATTACK, FINNISH_AIM, FURTHEST_SHOT, RELOAD, SOVIET_AIM};
use crate::soviets::advance;
use crate::tank::{GUN_AIM, GUN_RELOAD, SEES_ALONE_WITHIN};
use crate::terrain::{Mover, Point};
use crate::unit_battle::{
    ATTACKERS_FIRE, LONE_TANK_DESTROYED, PLATOON_FIRE, TANK_FIRE, hits, metres, shots,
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
}

/// A fight between a platoon and one group of Soviets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fight {
    pub group: usize,
    /// Soviets and tanks when it began.
    men: usize,
    tanks: usize,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Kind {
    /// The Soviets attack.
    Defence(UnitBattle),
    /// The platoon attacks.
    Attack(Assault),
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
    pub(crate) fn new(men: usize, at: Point) -> Self {
        Self {
            men,
            at,
            way: Vec::new(),
            fight: None,
            is_beaten: false,
        }
    }

    /// Finns standing.
    pub fn men(&self) -> usize {
        self.men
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

    /// Whether it stands in a prepared trench instead of on its way somewhere.
    pub(crate) fn is_entrenched(&self) -> bool {
        self.way.is_empty() && Terrain::is_entrenched(self.at)
    }

    pub(crate) fn is_attacked_by(
        &mut self,
        group: usize,
        (men, tanks): (usize, usize),
        bunkers: usize,
        barrage: bool,
        random: &mut SeededRandom,
    ) {
        let mut battle = UnitBattle::against(
            self.men,
            self.is_entrenched(),
            cover(self.at),
            bunkers,
            men,
            tanks,
        );
        if barrage {
            battle.comes_under_a_barrage(random);
        }
        self.men = battle.standing();
        let kind = Kind::Defence(battle);
        self.fight = Some(Fight {
            group,
            men,
            tanks,
            kind,
        });
    }

    pub(crate) fn attacks(&mut self, group: usize, men: usize, tanks: usize, at: Point) {
        let assault = Assault {
            distance: self.at.distance(at).min(FURTHEST_SHOT),
            finns: self.men,
            started_with: self.men,
            soviets: men,
            tanks,
            finns_cover: cover(self.at),
            soviets_cover: if Terrain::is_entrenched(at) {
                Cover::Trench.chance_left()
            } else {
                cover(at)
            },
        };
        self.fight = Some(Fight {
            group,
            men,
            tanks,
            kind: Kind::Attack(assault),
        });
    }

    /// Breaks off as soon as it can.
    pub(crate) fn breaks_off(&mut self, now: u64) {
        if let Some(fight) = &mut self.fight {
            match &mut fight.kind {
                Kind::Defence(battle) => battle.withdraw(now),
                Kind::Attack(assault) => assault.distance = FURTHEST_SHOT + 1.0,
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
                if battle.is_overrun_by(fight.men) {
                    Some(Outcome::Overrun)
                } else if battle.is_away(now) {
                    Some(Outcome::LetGo)
                } else {
                    battle.is_over().then_some(Outcome::Won)
                }
            }
            Kind::Attack(assault) => {
                let outcome = assault.goes_on(fight.men, random);
                self.men = assault.finns;
                outcome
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
            None => {}
        }
    }
}

impl Fight {
    /// The bunkers that still stand around the platoon, if it defends.
    pub fn bunkers(&self) -> usize {
        match &self.kind {
            Kind::Defence(battle) => battle.bunkers(),
            Kind::Attack(_) => 0,
        }
    }

    /// The Soviets and tanks who are left.
    pub fn soviets_left(&self) -> (usize, usize) {
        match &self.kind {
            Kind::Defence(battle) => (
                self.men - battle.soviet_losses(),
                self.tanks - battle.tanks_destroyed(),
            ),
            Kind::Attack(assault) => (assault.soviets, assault.tanks),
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
        let ours = FINNISH_AIM * PLATOON_FIRE * closeness * self.soviets_cover;
        let theirs = SOVIET_AIM * ATTACKERS_FIRE * closeness * self.finns_cover;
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
