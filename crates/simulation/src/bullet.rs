//! The way of a bullet, and whom or what it meets on it.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Fighter, Spot};
use crate::flight::{FURTHEST, Load};
use crate::footwork::{Stance, height_from_afar};
use crate::foxholes::DEEP;
use crate::heavy_fire::Hard;
use crate::land::{Lying, LyingKind, Obstacle};
use crate::neighbours::Harm;
use crate::people::Person;
use crate::sight::Shown;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::wounds::{HitBy, Part};
use crate::{Cover, Formation, Hit, SeededRandom, Side, Site, Tank, War};

/// How much lower the floor of a trench is.
pub(crate) const IN_A_TRENCH: f32 = -0.5;
/// How wide a man is to either side, and how high he reaches on his feet and lying down.
const HALF_A_MAN: f32 = 0.3;
pub(crate) const ON_HIS_FEET: f32 = 1.75;
const KNEELING: f32 = 1.1;
const LYING: f32 = 0.6;
const HALF_A_TANK: f32 = 1.4;
const TANK_REACHES: f32 = 2.4;
/// Nothing this close to the muzzle is hit, because that is the man who fires.
const HIS_OWN: f32 = 0.1;
/// How high up himself a man holds his weapon, and how high the guns of a bunker and a tank are, in metres.
const AT_THE_SHOULDER: f32 = 0.85;
const LOOPHOLE: f32 = 1.2;
pub(crate) const TURRET: f32 = 1.9;
/// Someone who keeps this close to a bullet's way isn't shot past, and neither is one this close behind
/// whoever it is meant for.
const TOO_CLOSE_BY: f32 = 0.4;
const RIGHT_BEHIND: f32 = 3.0;
/// How often a bullet that hits does it in the chest or the head, and where that is: how far up him, and for
/// an arm how far to the side.
const VITAL: f32 = 0.78;
const CHEST: f32 = 0.7;
const LEGS: f32 = 0.2;
const ARM: f32 = 0.25;
/// How many are hit for each who is meant to fall, because some are only wounded.
const HITS: f32 = 1.5;
/// How far past him a bullet goes at least that misses, and how much further at most for each metre that he
/// is away, to the side and up or down.
const PAST_HIM: f32 = 0.45;
const WIDE: f32 = 0.06;
const HIGH: f32 = 0.1;
/// How often a bullet that was meant for someone else really hits whoever is in its way. Everyone uses folds
/// in the ground that aren't drawn.
const STRAYS: f32 = 0.05;
/// Whoever is hit this close to where a bullet was meant to hit is the one it was meant for, in metres.
const MEANT: f32 = 2.0;
/// For how many steps it can be seen where a bullet has struck.
const SHOWS_FOR: u64 = steps_in(1);

/// What a bullet meets first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Struck {
    Fighter(usize, Part),
    /// Someone in another fight that is fought man by man.
    Stranger(usize, Part),
    /// Someone outside the platoon's own fight.
    Other(Hit),
    Tank,
    /// A tree, a stump or a fallen trunk.
    Tree,
    /// A boulder.
    Stone,
    Ground,
}

/// What a bullet has struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Into {
    Snow,
    Wood,
    Steel,
    Stone,
    Body,
}

/// Where a bullet has struck.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Landing {
    pub spot: Spot,
    /// How high above the ground.
    pub above: f32,
    pub into: Into,
    at: u64,
}

impl Landing {
    /// How many steps ago that was.
    pub fn age(&self, now: u64) -> u64 {
        now - self.at
    }
}

/// A bullet's way, from wherever it was fired.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Line {
    from: Spot,
    eye: f32,
    /// One metre that way.
    ahead: Spot,
    /// How much it would rise on each metre if it didn't fall.
    rises: f32,
    load: Load,
}

/// Who has fired a bullet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Shooter {
    pub person: Person,
    pub is_soviet: bool,
    /// Whether the player is him.
    pub by_hand: bool,
}

impl Shooter {
    /// Whether he is one man whom others can know again.
    pub(crate) fn is_someone(&self) -> bool {
        self.person != Person::default()
    }
}

/// Where a bullet is fired from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Muzzle {
    pub spot: Spot,
    /// How high it is above everything.
    pub height: f32,
    pub load: Load,
    pub by: Shooter,
}

/// Someone to shoot at.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Body {
    pub spot: Spot,
    /// How far he gets in a step.
    pub moves: Spot,
    /// How high his feet and his head are above everything.
    pub reaches: (f32, f32),
}

/// How a bullet was aimed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Aim {
    /// Along a rifle. It strikes whatever is there.
    ByEye,
    /// By a man of the AI, at someone so many metres away. How often he hits has already been settled, with
    /// everything that covers his target, so only men are in the way before that.
    At(f32),
    /// The same, but he misses.
    Past(f32),
}

/// A bullet on its way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Bullet {
    line: Line,
    aim: Aim,
    pub by: Shooter,
    fired_at: u64,
}

/// Someone has hit a man of his own side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OwnHit {
    pub by: Shooter,
    /// How far away he was, in metres.
    pub metres: f32,
}

impl Line {
    /// From these eyes, in radians to the left of -z and up from the level.
    pub(crate) fn new(from: Spot, eye: f32, (heading, pitch): (f32, f32), load: Load) -> Self {
        let (sin, cos) = heading.sin_cos();
        Self {
            from,
            eye,
            ahead: Spot::new(-sin, -cos),
            rises: pitch.tan(),
            load,
        }
    }

    /// Through this place, so high above everything.
    fn through(muzzle: &Muzzle, there: Spot, height: f32) -> Self {
        let metres = muzzle.spot.distance(there).max(HIS_OWN);
        let rises = (height - muzzle.height + muzzle.load.falls(metres)) / metres;
        let ways = (muzzle.spot.heading_to(there), rises.atan());
        Self::new(muzzle.spot, muzzle.height, ways, muzzle.load)
    }

    /// The same way for a weapon whose sight is set to so many metres.
    pub(crate) fn raised_for(self, metres: f32) -> Self {
        Self {
            rises: self.rises + self.load.raised_for(metres),
            ..self
        }
    }

    pub(crate) fn at(&self, metres: f32) -> Spot {
        let Self { from, ahead, .. } = self;
        Spot::new(from.x + ahead.x * metres, from.z + ahead.z * metres)
    }

    pub(crate) fn height(&self, metres: f32) -> f32 {
        self.eye + self.rises * metres - self.load.falls(metres)
    }

    /// Whether it goes by this close, however high.
    fn passes(&self, spot: Spot, half: f32) -> bool {
        let (x, z) = (spot.x - self.from.x, spot.z - self.from.z);
        (x * self.ahead.z - z * self.ahead.x).abs() <= half
    }

    /// How far along it is closest to this spot.
    pub(crate) fn along(&self, spot: Spot) -> f32 {
        let (x, z) = (spot.x - self.from.x, spot.z - self.from.z);
        x * self.ahead.x + z * self.ahead.z
    }

    /// Where it goes over the straight line between two spots, if it does.
    fn crosses(&self, one: Spot, other: Spot) -> Option<Spot> {
        let aside = |spot: Spot| {
            (spot.x - self.from.x) * self.ahead.z - (spot.z - self.from.z) * self.ahead.x
        };
        let (left, right) = (aside(one), aside(other));
        (left * right < 0.0).then(|| one.between(other, left / (left - right)))
    }

    /// How far along something this wide and high is hit, if it is.
    fn meets(&self, spot: Spot, half: f32, (low, high): (f32, f32)) -> Option<f32> {
        if !self.passes(spot, half) {
            return None;
        }
        let along = self.along(spot);
        let is_hit = along > HIS_OWN && (low..=high).contains(&self.height(along));
        is_hit.then_some(along)
    }

    /// Where a man there is hit who reaches from his feet to his head.
    pub(crate) fn strikes(&self, spot: Spot, metres: f32, (feet, head): (f32, f32)) -> Part {
        const HIPS: f32 = 0.45;
        const HALF_A_CHEST: f32 = 0.2;
        if self.height(metres) < feet + (head - feet) * HIPS {
            Part::Leg
        } else if self.at(metres).distance(spot) > HALF_A_CHEST {
            Part::Arm
        } else {
            Part::Vital
        }
    }
}

impl Bullet {
    pub(crate) fn line(&self) -> Line {
        self.line
    }

    /// How far away it is meant to strike. Only men are in its way before that.
    fn clears(&self) -> f32 {
        match self.aim {
            Aim::ByEye => 0.0,
            Aim::At(metres) | Aim::Past(metres) => metres,
        }
    }

    /// Whether it was meant to hit someone here. Nothing covers him any more.
    fn is_meant_for(&self, metres: f32) -> bool {
        match self.aim {
            Aim::ByEye => true,
            Aim::At(there) => (metres - there).abs() <= MEANT,
            Aim::Past(_) => false,
        }
    }

    /// How far it has come by this step.
    fn gets(&self, now: u64) -> f32 {
        let steps = now.saturating_sub(self.fired_at) as f32;
        self.line.load.gets(steps / War::STEPS_PER_SECOND as f32)
    }

    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        let line = &mut self.line;
        let (here, ahead) = (from.moved(line.from, to), from.moved(line.at(1.0), to));
        (line.from, line.ahead) = (here, Spot::new(ahead.x - here.x, ahead.z - here.z));
    }
}

impl Landing {
    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site) {
        self.spot = from.moved(self.spot, to);
    }
}

impl Battle {
    /// How much higher someone there stands than the ground was before anyone dug or fired into it.
    pub fn floor(&self, spot: Spot) -> f32 {
        let floor = self.floor_without_foxholes(spot);
        match self.works.is_dug_up(spot) {
            0.0 => floor,
            dug => floor.min(-dug),
        }
    }

    /// The same where nobody has dug a hole of his own.
    pub(crate) fn floor_without_foxholes(&self, spot: Spot) -> f32 {
        if self.works.is_in_a_trench(spot) && self.works.dug_in_at(spot) != Some(Cover::Bunker) {
            return IN_A_TRENCH;
        }
        let site = self.works.site();
        site.map_or(0.0, |site| self.holes.rise(site.point(spot)))
    }

    /// How far above everything his feet and his head are.
    pub(crate) fn reaches_from_to(&self, man: &Fighter) -> (f32, f32) {
        let feet = self.height_of(man.spot) + self.floor(man.spot);
        (feet, feet + self.shows(man).tall)
    }

    /// What others can see of him.
    pub(crate) fn shows(&self, man: &Fighter) -> Shown {
        let tall = if self.keeps_down(man) {
            LYING
        } else {
            height_in(self.stance(man))
        };
        Shown {
            spot: man.spot,
            tall,
            stands_at: self.in_his_own_hole(man.spot),
        }
    }

    /// How far above the ground someone stands in a foxhole. It is too small to find from afar by its place alone.
    pub(crate) fn in_his_own_hole(&self, spot: Spot) -> Option<f32> {
        (self.works.is_dug_up(spot) > 0.0).then(|| self.floor(spot))
    }

    pub(crate) fn height_of(&self, spot: Spot) -> f32 {
        self.works
            .site()
            .map_or(0.0, |site| site.land().ground.height(site.here(spot)))
    }

    /// The weapon of this man, as he holds it.
    pub(crate) fn muzzle_of(&self, index: usize) -> Muzzle {
        let man = &self.fighters[index];
        let (feet, head) = self.reaches_from_to(man);
        Muzzle {
            spot: man.spot,
            height: feet + (head - feet) * AT_THE_SHOULDER,
            load: man.kit.arm.load(),
            by: Shooter {
                person: man.person,
                is_soviet: man.role.is_soviet(),
                by_hand: man.by_hand,
            },
        }
    }

    /// The player's own weapon, whatever Post they have.
    pub(crate) fn players_muzzle(&self) -> Muzzle {
        let mut muzzle = self.muzzle_of(self.player_index());
        muzzle.by.by_hand = true;
        muzzle
    }

    /// The machine gun of a bunker, where only Finns are.
    pub(crate) fn muzzle_of_a_bunker(&self, spot: Spot) -> Muzzle {
        Muzzle {
            spot,
            height: self.height_of(spot) + LOOPHOLE,
            load: Load::Finnish,
            by: Shooter {
                person: Person::default(),
                is_soviet: false,
                by_hand: false,
            },
        }
    }

    /// A machine gun of this tank.
    pub(crate) fn muzzle_of_a_tank(&self, tank: &Tank) -> Muzzle {
        let is_soviet = tank.is_soviet();
        Muzzle {
            spot: tank.spot,
            height: self.height_of(tank.spot) + TURRET,
            load: if is_soviet {
                Load::Soviet
            } else {
                Load::Finnish
            },
            by: Shooter {
                person: tank.person,
                is_soviet,
                by_hand: false,
            },
        }
    }

    pub(crate) fn body_of(&self, index: usize) -> Body {
        let man = &self.fighters[index];
        Body {
            spot: man.spot,
            moves: Spot::new(man.spot.x - man.was.x, man.spot.z - man.was.z),
            reaches: self.reaches_from_to(man),
        }
    }

    /// Whether nobody of the shooter's own side is in the way of a bullet from there to someone here, or
    /// right behind him.
    pub(crate) fn has_a_clear_shot(&self, muzzle: &Muzzle, at: Spot) -> bool {
        let line = Line::through(muzzle, at, self.height_of(at) + self.floor(at) + 1.0);
        let up_to = muzzle.spot.distance(at) + RIGHT_BEHIND;
        let is_in_the_way = |spot: Spot, (feet, head): (f32, f32)| {
            let reaches = (feet - TOO_CLOSE_BY, head + TOO_CLOSE_BY);
            let met = line.meets(spot, HALF_A_MAN + TOO_CLOSE_BY, reaches);
            spot != at && spot != muzzle.spot && met.is_some_and(|metres| metres < up_to)
        };
        let is_soviet = muzzle.by.is_soviet;
        let own = self.fighters.iter().filter(|man| {
            man.role.is_soviet() == is_soviet
                && !man.fallen
                && man.is_here()
                && line.passes(man.spot, HALF_A_MAN + TOO_CLOSE_BY)
        });
        let mut own = own.map(|man| (man.spot, self.reaches_from_to(man)));
        let strangers = self.crossfire.strangers.iter();
        let mut strangers = strangers.filter(|it| it.is_soviet == is_soviet);
        !own.any(|(spot, reaches)| is_in_the_way(spot, reaches))
            && !strangers.any(|it| is_in_the_way(it.spot, it.reaches))
    }

    /// A man of the AI fires at someone who falls with this chance. He aims ahead of whoever runs. Most
    /// bullets go past him, and fly on.
    pub(crate) fn lets_fly(
        &mut self,
        muzzle: &Muzzle,
        at: &Body,
        falls: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let after = |moved: f32| {
            Spot::new(
                at.spot.x + at.moves.x * moved,
                at.spot.z + at.moves.z * moved,
            )
        };
        // The bullet flies before he moves, so he has moved one step less when it gets to him.
        let gets_there_in = |moved: f32| {
            muzzle.load.takes(muzzle.spot.distance(after(moved))) * War::STEPS_PER_SECOND as f32
        };
        let mut steps = (0..=u16::MAX).map(f32::from);
        let moved = steps.find(|moved| gets_there_in(*moved) <= moved + 1.0);
        let there = after(moved.expect("no bullet flies for so long"));
        let metres = muzzle.spot.distance(there).max(HIS_OWN);
        let hits = random.chance(falls * HITS);
        let (feet, head) = at.reaches;
        let up = |part: f32| feet + (head - feet) * part;
        let side = if random.chance(0.5) { 1.0 } else { -1.0 };
        let (aside, height) = if !hits {
            let off = PAST_HIM + metres * random.between(0.0, WIDE);
            (off, up(CHEST) + metres * random.between(-HIGH, HIGH))
        } else if random.chance(VITAL) {
            (0.0, up(CHEST))
        } else if random.chance(0.5) {
            (ARM, up(CHEST))
        } else {
            (0.0, up(LEGS))
        };
        let across = side * aside / metres;
        let through = Spot::new(
            there.x + (there.z - muzzle.spot.z) * across,
            there.z - (there.x - muzzle.spot.x) * across,
        );
        self.bullets.push(Bullet {
            line: Line::through(muzzle, through, height),
            aim: if hits {
                Aim::At(metres)
            } else {
                Aim::Past(metres)
            },
            by: muzzle.by,
            fired_at: now,
        });
    }

    /// The player fires along this line.
    pub(crate) fn flies_along(&mut self, line: Line, by: Shooter, now: u64) {
        self.bullets.push(Bullet {
            line,
            aim: Aim::ByEye,
            by,
            fired_at: now,
        });
    }

    /// Whether a bullet of the player's is on its way, who can hit someone much further off than the AI.
    pub(crate) fn player_has_fired(&self) -> bool {
        self.bullets.iter().any(|bullet| bullet.by.by_hand)
    }

    pub fn bullets_in_the_air(&self) -> usize {
        self.bullets.len()
    }

    /// Where bullets have just struck.
    pub fn landings(&self) -> &[Landing] {
        &self.landings
    }

    /// Every bullet gets as far as it does in this step, and strikes whatever is in its way there.
    pub(crate) fn bullets_fly(&mut self, now: u64, random: &mut SeededRandom) {
        self.landings
            .retain(|it| now.saturating_sub(it.at) < SHOWS_FOR);
        for bullet in std::mem::take(&mut self.bullets) {
            let (from, to) = (bullet.gets(now - 1), bullet.gets(now));
            let first = self.first_on(&bullet, (from, to));
            let ends = first.map_or(to, |(_, metres)| metres);
            self.goes_past(&bullet, (from, ends), first.is_some());
            match first {
                Some((struck, metres)) => self.strikes(&bullet, struck, metres, now, random),
                None if to >= FURTHEST => {}
                None => self.bullets.push(bullet),
            }
        }
        self.others.clear();
    }

    fn strikes(
        &mut self,
        bullet: &Bullet,
        struck: Struck,
        metres: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let is_meant = bullet.is_meant_for(metres);
        let mut into = Into::Body;
        match struck {
            Struck::Fighter(index, part) => {
                let man = self.fighters[index];
                if !is_meant && !random.chance(self.exposed(&man, now) * STRAYS) {
                    into = Into::Snow;
                } else {
                    let is_his_own = man.role.is_soviet() == bullet.by.is_soviet;
                    if is_his_own && !self.may_be_shot(index, now) {
                        let by = bullet.by;
                        self.own_hits.push(OwnHit { by, metres });
                    }
                    self.fighters[index].is_hit(part, HitBy::Bullet, random);
                }
            }
            Struck::Stranger(at, part) => {
                let it = self.crossfire.strangers[at];
                if !is_meant && !random.chance(it.exposed * STRAYS) {
                    into = Into::Snow;
                } else {
                    if it.is_soviet == bullet.by.is_soviet {
                        let by = bullet.by;
                        self.own_hits.push(OwnHit { by, metres });
                    }
                    self.crossfire.away.push((at, Harm::There(part)));
                }
            }
            Struck::Other(hit) => {
                if (hit.side == Side::Soviets) == bullet.by.is_soviet {
                    let by = bullet.by;
                    self.own_hits.push(OwnHit { by, metres });
                }
                self.hits_away.push(hit);
            }
            Struck::Tank => into = Into::Steel,
            Struck::Tree => into = Into::Wood,
            Struck::Stone => into = Into::Stone,
            Struck::Ground => into = Into::Snow,
        }
        let spot = bullet.line.at(metres);
        self.landings.push(Landing {
            spot,
            above: (bullet.line.height(metres) - self.height_of(spot)).max(0.0),
            into,
            at: now,
        });
        if !bullet.by.is_soviet && self.wave_is_near(spot) {
            self.last_fire_at = now;
        }
    }

    /// Bullets that strike this close to Soviets hold their tanks back.
    fn wave_is_near(&self, spot: Spot) -> bool {
        const NEAR: f32 = 10.0;
        let soviets = self.fighters.iter().filter(|man| man.role.is_soviet());
        soviets
            .filter(|man| !man.fallen)
            .any(|man| man.spot.distance(spot) <= NEAR)
    }

    /// The Soviet nearest to this spot who fights others, with where he is and his group.
    pub(crate) fn nearest_of_the_others<'a>(
        &self,
        aim: Spot,
        others: &'a [Formation],
    ) -> Option<(Body, &'a Formation)> {
        let site = self.works.site()?;
        let soviets = others.iter().filter(|group| group.side == Side::Soviets);
        let men = soviets.flat_map(|group| {
            let men = group.men_in_it().enumerate();
            men.map(move |(man, at)| (site.spot(at), group, man))
        });
        let nearest = men.min_by(|a, b| a.0.distance(aim).total_cmp(&b.0.distance(aim)));
        nearest.map(|(spot, group, man)| {
            let body = Body {
                spot,
                moves: Spot::new(0.0, 0.0),
                reaches: self.reaches_in(group, man, spot),
            };
            (body, group)
        })
    }

    /// How high the feet and the head are of this man of a group.
    fn reaches_in(&self, group: &Formation, man: usize, spot: Spot) -> (f32, f32) {
        let floor = if group.in_a_trench {
            IN_A_TRENCH
        } else {
            -DEEP * group.digs
        };
        let feet = self.height_of(spot) + floor;
        (feet, feet + height_in(group.stance_of(man)))
    }

    /// Whom or what of the others a bullet meets, and how far away.
    fn meets_others(&self, line: &Line) -> Vec<(Struck, f32)> {
        const WIDEST: f32 = 150.0;
        let Some(site) = self.works.site() else {
            return Vec::new();
        };
        let mut met = Vec::new();
        let near = |it: &&Formation| site.spot(it.at).distance(line.from) <= FURTHEST + WIDEST;
        for group in self.others.iter().filter(near) {
            for (man, at) in group.men_in_it().enumerate() {
                let spot = site.spot(at);
                if line.passes(spot, HALF_A_MAN)
                    && let Some(metres) =
                        line.meets(spot, HALF_A_MAN, self.reaches_in(group, man, spot))
                {
                    met.push((Struck::Other(group.hit(man)), metres));
                }
            }
            for at in group.tanks_in_it() {
                let spot = site.spot(at);
                let ground = self.height_of(spot);
                let hull = line.meets(spot, HALF_A_TANK, (ground, ground + TANK_REACHES));
                met.extend(hull.map(|metres| (Struck::Tank, metres)));
            }
        }
        met
    }

    /// Whom or what a bullet meets first between these two, if anything, and how far away.
    fn first_on(&self, bullet: &Bullet, (from, to): (f32, f32)) -> Option<(Struck, f32)> {
        let (line, clears) = (&bullet.line, bullet.clears());
        // Whoever comes towards a bullet can't slip past it between two steps.
        let is_there = |spot: Spot, was: Spot, metres: f32| {
            let has_come = (line.along(was) - line.along(spot)).max(0.0);
            (from - has_come..to).contains(&metres)
        };
        let own = self.fighters.iter().enumerate();
        let own = own
            .filter(|(_, man)| !man.fallen && man.is_here() && line.passes(man.spot, HALF_A_MAN));
        let men = own.filter_map(|(index, man)| {
            let reaches = self.reaches_from_to(man);
            let metres = line.meets(man.spot, HALF_A_MAN, reaches)?;
            let part = line.strikes(man.spot, metres, reaches);
            is_there(man.spot, man.was, metres).then_some((Struck::Fighter(index, part), metres))
        });
        let hull = |spot: Spot| {
            let ground = self.height_of(spot);
            line.meets(spot, HALF_A_TANK, (ground, ground + TANK_REACHES))
        };
        let far = self.crossfire.hard.iter();
        let far = far.filter(|(_, what, _)| matches!(what, Hard::Tank(..)));
        let far = far.map(|(.., spot)| *spot);
        let all = self.tanks.iter().map(|tank| tank.spot).chain(far);
        let tanks = all.filter_map(hull);
        let tanks = tanks.filter(|metres| *metres > clears);
        let tanks = tanks.map(|metres| (Struck::Tank, metres));
        let strangers = self.crossfire.strangers.iter().enumerate();
        let strangers = strangers.filter_map(|(index, it)| {
            let metres = line.meets(it.spot, HALF_A_MAN, it.reaches)?;
            let was = Spot::new(it.spot.x - it.moves.x, it.spot.z - it.moves.z);
            let part = line.strikes(it.spot, metres, it.reaches);
            is_there(it.spot, was, metres).then_some((Struck::Stranger(index, part), metres))
        });
        let others = if bullet.by.by_hand {
            self.meets_others(line)
        } else {
            Vec::new()
        };
        let all = tanks.chain(others);
        let all = all.filter(|(_, metres)| (from..to).contains(metres));
        let all = men.chain(strangers).chain(all);
        all.chain(self.stops_at(line, from.max(clears), to))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whether someone here has the trunk of a tree within so many metres.
    pub(crate) fn is_by_a_trunk(&self, spot: Spot, within: f32) -> bool {
        let Some(site) = self.works.site() else {
            return false;
        };
        let (ground, at) = (&site.land().ground, site.point(spot));
        let mut near = self.holes.what_is_left_near(ground, at, within);
        near.any(|it| it.tree().is_some())
    }

    /// Where a bullet strikes the ground, or what stands on it, between these two, if it does.
    fn stops_at(&self, line: &Line, from: f32, to: f32) -> Option<(Struck, f32)> {
        const STEP: f32 = 0.5;
        if to <= from {
            return None;
        }
        let is_on_its_way = |metres: &f32| *metres > from && *metres <= to;
        let struck = self.works.site().and_then(|site| {
            // Also off the map, where the way would otherwise bend along its edge.
            let here = |metres: f32| site.point(line.at(metres));
            let stands = &site.land().ground;
            let all = stands.stands_between(&self.holes, (here(from), here(to)), Lying::REACHES);
            let met = all.into_iter().filter_map(|it| {
                let metres = self.meets_what_stands(site, line, it)?;
                let what = match it {
                    Obstacle::Lying(Lying {
                        kind: LyingKind::Boulder(_),
                        ..
                    }) => Struck::Stone,
                    _ => Struck::Tree,
                };
                is_on_its_way(&metres).then_some((what, metres))
            });
            met.min_by(|a, b| a.1.total_cmp(&b.1))
        });
        let furthest = struck.map_or(to, |(_, metres)| metres);
        let mut steps = (1..=((furthest - from) / STEP).ceil() as u32)
            .map(|step| (from + step as f32 * STEP).min(furthest));
        let is_in_the_ground = |metres: &f32| {
            /// The ground is never this much higher than it looks from afar.
            const AT_MOST: f32 = 0.5;
            let height = line.height(*metres);
            let Some(site) = self.works.site() else {
                return height < 0.0;
            };
            let at = site.point(line.at(*metres));
            let (ground, above) = (&site.land().ground, height - self.holes.rise(at));
            above < height_from_afar(ground, at) + AT_MOST
                && above < ground.height(ground.within(at))
        };
        let ground = steps.find(is_in_the_ground);
        ground.map(|metres| (Struck::Ground, metres)).or(struck)
    }

    /// How far along its way a bullet meets this, if it does.
    fn meets_what_stands(&self, site: &Site, line: &Line, it: Obstacle) -> Option<f32> {
        let spot = |at: Point| site.spot(at);
        let (at, half, height) = match it {
            Obstacle::Tree(tree) => (spot(tree.at()), tree.half_a_trunk(), tree.height),
            Obstacle::Lying(it) => {
                let (at, half) = match it.kind {
                    LyingKind::Trunk(half, bearing) => {
                        let end = |along: f32| {
                            spot(Point {
                                east: it.at.east + bearing.sin() * along,
                                north: it.at.north + bearing.cos() * along,
                            })
                        };
                        (line.crosses(end(-half), end(half))?, HALF_A_MAN)
                    }
                    _ => (spot(it.at), it.nearest_to(it.at).1),
                };
                (at, half, it.height())
            }
        };
        let ground = self.height_of(at);
        line.meets(at, half, (ground, ground + height))
    }
}

fn height_in(stance: Stance) -> f32 {
    match stance {
        Stance::Up => ON_HIS_FEET,
        Stance::Kneels => KNEELING,
        Stance::Lies => LYING,
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use proptest::prelude::*;

    use super::*;
    use crate::aim::tests::alone;
    use crate::battle::Role;
    use crate::flight::tests::any_load;
    use crate::footwork::what_stands_near;
    use crate::ground::LINE;
    use crate::neighbours::Stranger;
    use crate::scene::Standing;
    use crate::terrain::{Place, Terrain};
    use crate::{Hole, Land, Model, Tree, Works};

    const FROM: Spot = Spot { x: 0.0, z: -10.0 };

    fn trees_around(site: &Site, spot: Spot, within: f32) -> Vec<Tree> {
        let land = site.land();
        let all = what_stands_near(&land.ground, site.here(spot), within);
        all.filter_map(Obstacle::tree).collect()
    }

    fn lying_around(site: &Site, spot: Spot, within: f32) -> bool {
        let here = site.here(spot);
        let land = site.land();
        let all = what_stands_near(&land.ground, here, within + Lying::REACHES);
        all.filter_map(Obstacle::lying)
            .any(|it| it.nearest_to(here).0.distance(here) <= within)
    }

    fn muzzle(load: Load, is_soviet: bool) -> Muzzle {
        Muzzle {
            spot: FROM,
            height: 1.5,
            load,
            by: Shooter {
                person: Person::default(),
                is_soviet,
                by_hand: false,
            },
        }
    }

    /// A Soviet of another fight who stands there.
    fn one_man(at: Point) -> Formation {
        Formation {
            side: Side::Soviets,
            number: 0,
            men: 1,
            tanks: 0,
            at,
            faces: 0.0,
            in_a_trench: false,
            digs: 0.0,
            tanks_ahead: 0.0,
            wire: None,
            bunkers: 0,
            fights: None,
            shoots: false,
            lies_down: false,
            runs_back: false,
            have_run: false,
            gaps: Vec::new(),
            stand: vec![Standing {
                place: 0,
                at,
                stance: Stance::Up,
            }],
            tanks_stand: Vec::new(),
        }
    }

    /// Nobody but these men, who stand in the open, each so far away in this direction.
    fn field(men: &[(bool, f32, f32)]) -> Battle {
        let mut battle = alone();
        battle.fighters[0].is_nobody();
        for (is_soviet, metres, heading) in men {
            let role = if *is_soviet {
                Role::Soviet(0)
            } else {
                Role::Finn(0)
            };
            let spot = Line::new(FROM, 0.0, (*heading, 0.0), Load::Finnish).at(*metres);
            battle.fighters.push(Fighter::new(role, spot, 0));
        }
        battle
    }

    /// Lets every bullet fly to its end. Returns in which step the first one struck something.
    fn all_fly(battle: &mut Battle) -> Option<u64> {
        let random = &mut SeededRandom::new(1);
        let mut struck = None;
        for now in 1..200 {
            battle.bullets_fly(now, random);
            if !battle.landings.is_empty() {
                struck = struck.or(Some(now));
            }
        }
        assert!(battle.bullets_in_the_air() == 0);
        struck
    }

    fn is_struck(battle: &Battle, man: usize) -> bool {
        battle.fighters[man].fallen || battle.fighters[man].wounds.hits > 0
    }

    /// Where the player looks, straight at someone's belt so many metres away.
    fn at_the_belt(metres: f32, load: Load) -> Line {
        Line::new(FROM, 1.5, (0.0, (-0.6_f32 / metres).atan()), load)
    }

    /// From so many tenths to so many.
    fn tenths(from: i32, to: i32) -> impl Strategy<Value = f32> {
        (from..=to).prop_map(|it| it as f32 / 10.0)
    }

    /// Where a level barrel is and which way it points.
    fn barrel() -> impl Strategy<Value = (Spot, f32, f32, Load)> {
        let spot = (tenths(-900, 900), tenths(-900, 900));
        let spot = spot.prop_map(|(x, z)| Spot::new(x, z));
        (spot, tenths(1, 20), -PI..PI, any_load())
    }

    fn pitched((from, eye, heading, load): (Spot, f32, f32, Load), pitch: f32) -> Line {
        Line::new(from, eye, (heading, pitch), load)
    }

    /// So far along a line, and so far to its side.
    fn beside(line: &Line, along: f32, aside: f32) -> Spot {
        let there = line.at(along);
        Spot::new(
            there.x + line.ahead.z * aside,
            there.z - line.ahead.x * aside,
        )
    }

    /// Out of the player's own rifle.
    fn by_hand(line: Line) -> Bullet {
        let by = muzzle(line.load, false).by;
        Bullet {
            line,
            aim: Aim::ByEye,
            by: Shooter {
                by_hand: true,
                ..by
            },
            fired_at: 0,
        }
    }

    /// The player anywhere in the Sector, and a level barrel above the ground where they are.
    fn in_the_country() -> impl Strategy<Value = (Battle, (Spot, f32, f32, Load))> {
        let along = |side: i32| (0..side).prop_map(|it| it as f32);
        let at = (along(Terrain::WIDTH), along(Terrain::DEPTH));
        let parts = (at, -PI..PI, -PI..PI, tenths(5, 20), any_load());
        parts.prop_map(|((east, north), faces, heading, eye, load)| {
            let mut battle = alone();
            let site = Site::in_the_country(Land::summa(), Point { east, north }, faces);
            battle.works = Works::on(site);
            let from = battle.player().spot;
            let eye = ground_at(&battle, from) + eye;
            (battle, (from, eye, heading, load))
        })
    }

    /// How high the ground is there, as the map of the Sector says.
    fn ground_at(battle: &Battle, spot: Spot) -> f32 {
        let site = battle.works.site().expect("it is in the country");
        site.land().ground.height(site.here(spot))
    }

    /// Someone or something that a bullet can meet.
    #[derive(Clone, Copy, Debug)]
    enum What {
        Man(Role),
        Stranger,
        Tank,
        /// These are in nobody's way any more.
        Dead,
        Away,
    }

    fn what() -> impl Strategy<Value = What> {
        prop::sample::select(vec![
            What::Man(Role::Soviet(0)),
            What::Man(Role::Finn(0)),
            What::Stranger,
            What::Tank,
            What::Dead,
            What::Away,
        ])
    }

    proptest! {
        #[test]
        fn a_bullet_strikes_where_the_sights_point_only_at_the_distance_they_are_set_to(
            load in any_load(),
            notch in 1..5_u32,
            other in 1..5_u32,
        ) {
            let metres = (notch * 100) as f32;
            let line = at_the_belt(metres, load);
            let sight = |set_to: u32| line.raised_for((set_to * 100) as f32).height(metres);
            prop_assert!((sight(notch) - 0.9).abs() < 0.01);
            prop_assert_eq!(sight(other) > sight(notch) + 0.01, other > notch);
            prop_assert_eq!(sight(other) < sight(notch) - 0.01, other < notch);
            let mut battle = field(&[(true, metres, 0.0)]);
            battle.flies_along(line.raised_for(metres), muzzle(load, false).by, 0);
            all_fly(&mut battle);
            prop_assert!(is_struck(&battle, 1));
        }

        #[test]
        fn a_bullet_takes_its_time_and_stops_at_whoever_is_first_in_its_way(
            load in any_load(),
            is_soviet in any::<bool>(),
            men in prop::collection::vec((any::<bool>(), 10.0..200.0_f32), 1..5),
        ) {
            let line = at_the_belt(100.0, load).raised_for(100.0);
            let reaches = |metres: f32| (0.0..1.75).contains(&line.height(metres));
            prop_assume!(men.iter().all(|(_, metres)| reaches(*metres)));
            let placed: Vec<_> = men.iter().map(|(side, metres)| (*side, *metres, 0.0)).collect();
            let mut battle = field(&placed);
            battle.flies_along(line, muzzle(load, is_soviet).by, 0);
            let struck_at = all_fly(&mut battle).unwrap();
            let away = |man: usize| men[man].1;
            let first = (0..men.len()).min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap();
            for man in 0..men.len() {
                prop_assert_eq!(is_struck(&battle, man + 1), man == first);
            }
            let seconds = struck_at as f32 / War::STEPS_PER_SECOND as f32;
            prop_assert!((0.0..=0.051).contains(&(seconds - load.takes(away(first)))));
            // Whoever hits a man of his own side answers for it.
            prop_assert_eq!(battle.own_hits.len(), usize::from(men[first].0 == is_soviet));
        }

        #[test]
        fn the_ai_leads_whoever_runs_and_hits_as_often_as_it_should(
            seed in any::<u64>(),
            load in any_load(),
            metres in 5.0..105.0_f32,
            runs in (-0.17..0.17_f32, -0.17..0.17_f32),
            hits in any::<bool>(),
        ) {
            let mut battle = field(&[(true, metres, 0.0)]);
            battle.fighters[1].was =
                Spot::new(battle.fighters[1].spot.x - runs.0, battle.fighters[1].spot.z - runs.1);
            let random = &mut SeededRandom::new(seed);
            let body = battle.body_of(1);
            battle.lets_fly(&muzzle(load, false), &body, if hits { 1.0 } else { 0.0 }, 0, random);
            for now in 1..40 {
                battle.bullets_fly(now, random);
                let man = &mut battle.fighters[1];
                man.was = man.spot;
                man.spot = Spot::new(man.spot.x + runs.0, man.spot.z + runs.1);
            }
            prop_assert_eq!(is_struck(&battle, 1), hits);
        }

        #[test]
        fn whoever_runs_through_a_bullet_between_two_steps_is_hit_and_whoever_was_already_past_it_is_not(
            load in any_load(),
            metres in 10.0..90.0_f32,
            (runs, share) in (0.1..3.0_f32, 0.0..3.0_f32),
        ) {
            prop_assume!((share - 1.0).abs() > 0.05);
            let mut battle = field(&[(true, metres, 0.0)]);
            let spot = battle.fighters[1].spot;
            // He has come this far towards whoever fires.
            battle.fighters[1].was = Spot::new(spot.x, spot.z - runs);
            let bullet = Bullet {
                line: at_the_belt(metres, load),
                aim: Aim::ByEye,
                by: muzzle(load, false).by,
                fired_at: 0,
            };
            let from = metres + runs * share;
            let met = battle.first_on(&bullet, (from, from + 5.0));
            prop_assert_eq!(matches!(met, Some((Struck::Fighter(1, _), _))), share < 1.0);
        }

        #[test]
        fn the_player_hits_men_of_other_fights_less_often_when_they_lie_down_or_are_further_away(
            seed: u64, near in 30.0..50.0_f32, further in 40.0..60.0_f32,
        ) {
            const SHOTS: usize = 1_000;
            let hits = |metres: f32, lies_down: bool| {
                let at = Point { east: 2_000.0, north: 2_000.0 };
                let site = Site::in_the_country(Land::summa(), at, 0.0);
                let mut battle = field(&[]);
                battle.works = Works::on(site);
                battle.fighters[0].fallen = false;
                (battle.fighters[0].spot, battle.fighters[0].was) = (FROM, FROM);
                let aim = Spot::new(FROM.x, FROM.z - metres);
                let group = Formation { lies_down, ..one_man(site.point(aim)) };
                let random = &mut SeededRandom::new(seed);
                for _ in 0..SHOTS {
                    battle.fighters[0].ready_at = 0;
                    battle.fighters[0].kit.is_supplied();
                    battle.player_shoots(aim, std::slice::from_ref(&group), 1, random);
                }
                assert_eq!(battle.bullets.len(), SHOTS);
                battle.bullets.iter().filter(|it| matches!(it.aim, Aim::At(_))).count()
            };
            let stands = hits(near, false);
            prop_assert!(stands > hits(near, true));
            prop_assert!(stands > hits(near + further, false));
        }

        #[test]
        fn nobody_fires_while_one_of_his_own_is_in_the_way(
            load in any_load(),
            is_soviet in any::<bool>(),
            metres in 20.0..100.0_f32,
            part in 0.1..0.9_f32,
            aside in 1.0..10.0_f32,
        ) {
            let clear = |others_side: bool, away: f32, aside: f32| {
                let mut battle = field(&[(!is_soviet, metres, 0.0), (others_side, away, 0.0)]);
                battle.fighters[2].spot.x += aside;
                let there = battle.fighters[1].spot;
                battle.has_a_clear_shot(&muzzle(load, is_soviet), there)
            };
            prop_assert!(!clear(is_soviet, metres * part, 0.0));
            prop_assert!(!clear(is_soviet, metres + 1.0, 0.0));
            prop_assert!(clear(!is_soviet, metres * part, 0.0));
            prop_assert!(clear(is_soviet, metres * part, aside));
            prop_assert!(clear(is_soviet, metres + RIGHT_BEHIND + 1.0, 0.0));
            // The same goes for men of other fights.
            let mut battle = field(&[(!is_soviet, metres, 0.0)]);
            let between = Spot::new(FROM.x, FROM.z - metres * part);
            battle.crossfire.strangers = vec![Stranger::in_the_open(between, is_soviet)];
            let there = battle.fighters[1].spot;
            prop_assert!(!battle.has_a_clear_shot(&muzzle(load, is_soviet), there));
        }

        #[test]
        fn a_bullet_may_not_pass_close_over_or_under_one_of_his_own(
            load in any_load(),
            is_soviet in any::<bool>(),
            metres in 20.0..100.0_f32,
            part in 0.1..0.9_f32,
            (gap, tall) in (0.0..1.0_f32, 0.2..1.8_f32),
            is_over in any::<bool>(),
        ) {
            prop_assume!((gap - TOO_CLOSE_BY).abs() > 0.01);
            let mut battle = field(&[(!is_soviet, metres, 0.0)]);
            let there = battle.fighters[1].spot;
            let from = muzzle(load, is_soviet);
            let line = Line::through(&from, there, battle.height_of(there) + battle.floor(there) + 1.0);
            let between = Spot::new(FROM.x, FROM.z - metres * part);
            let passes_at = line.height(line.along(between));
            let mut friend = Stranger::in_the_open(between, is_soviet);
            friend.reaches = if is_over {
                (passes_at - gap - tall, passes_at - gap)
            } else {
                (passes_at + gap, passes_at + gap + tall)
            };
            battle.crossfire.strangers = vec![friend];
            prop_assert_eq!(battle.has_a_clear_shot(&from, there), gap > TOO_CLOSE_BY);
        }

        #[test]
        fn soviets_hold_their_tanks_back_only_where_finnish_bullets_strike_close_to_them(
            is_soviet in any::<bool>(),
            away in 0.0..30.0_f32,
            heading in -3.0..3.0_f32,
            now in 1..1_000_u64,
        ) {
            prop_assume!((away - 10.0).abs() > 0.1);
            let mut battle = field(&[(true, away, heading)]);
            let bullet = Bullet {
                line: Line::new(FROM, 1.5, (0.0, 0.0), Load::Finnish),
                aim: Aim::ByEye,
                by: muzzle(Load::Finnish, is_soviet).by,
                fired_at: 0,
            };
            battle.strikes(&bullet, Struck::Ground, 0.0, now, &mut SeededRandom::new(1));
            prop_assert_eq!(battle.last_fire_at == now, !is_soviet && away < 10.0);
            // The place where it struck gets older with every step.
            let landing = *battle.landings().last().unwrap();
            prop_assert_eq!(landing.age(now), 0);
            prop_assert_eq!(landing.age(2 * now), now);
        }

        #[test]
        fn whoever_is_in_a_trench_far_off_shows_less_of_himself(
            east in 500..3_500_i32,
            north in 500..3_500_i32,
            stance in prop::sample::select(vec![Stance::Up, Stance::Kneels, Stance::Lies]),
        ) {
            let at = Point { east: east as f32, north: north as f32 };
            let mut battle = field(&[]);
            battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
            let reaches = |in_a_trench: bool| {
                let group = Formation {
                    in_a_trench,
                    stand: vec![Standing { place: 0, at, stance }],
                    ..one_man(at)
                };
                battle.nearest_of_the_others(FROM, &[group]).unwrap().0.reaches
            };
            let (trench, open) = (reaches(true), reaches(false));
            prop_assert!(trench.0 < open.0 && trench.1 < open.1);
        }

        #[test]
        fn a_tank_holds_its_fire_only_for_men_of_its_own_side(
            model in prop::sample::select(vec![Model::T26, Model::T28, Model::Vickers]),
            metres in 30.0..100.0_f32,
            is_soviet in any::<bool>(),
        ) {
            let mut tank = Tank::that_stays(FROM, 0);
            tank.model = model;
            // One of them stands right in front of the other.
            let battle = field(&[(!tank.is_soviet(), metres, 0.0), (is_soviet, metres - 1.5, 0.0)]);
            let clear = battle.has_a_clear_shot(&battle.muzzle_of_a_tank(&tank), battle.fighters[1].spot);
            prop_assert_eq!(clear, is_soviet != tank.is_soviet());
        }

        #[test]
        fn a_stray_bullet_harms_only_as_much_as_cover_lets_it(
            seed in any::<u64>(),
            metres in 5.0..60.0_f32,
            behind in 5.0..30.0_f32,
            is_covered in any::<bool>(),
            own_side in any::<bool>(),
        ) {
            const BULLETS: usize = 300;
            let mut battle = field(&[]);
            let there = Spot::new(FROM.x, FROM.z - metres - behind);
            let mut stranger = Stranger::in_the_open(there, own_side);
            stranger.exposed = if is_covered { 0.0 } else { 1.0 };
            battle.crossfire.strangers = vec![stranger];
            // They were meant for someone else, who isn't there any more.
            let stray = Bullet {
                line: Line::through(&muzzle(Load::Soviet, true), there, 0.9),
                aim: Aim::At(metres),
                by: muzzle(Load::Soviet, true).by,
                fired_at: 0,
            };
            battle.bullets = vec![stray; BULLETS];
            let random = &mut SeededRandom::new(seed);
            for now in 1..40 {
                battle.bullets_fly(now, random);
            }
            let harmed = battle.crossfire.away.len();
            prop_assert_eq!(harmed > 0, !is_covered);
            prop_assert!(harmed < BULLETS);
            prop_assert_eq!(battle.own_hits.len(), if own_side { harmed } else { 0 });
        }

        #[test]
        fn a_bullet_goes_over_whoever_keeps_low_enough(
            metres in 10.0..90.0_f32,
            height in 0.05..1.9_f32,
            stance in prop::sample::select(vec![Stance::Up, Stance::Kneels, Stance::Lies]),
        ) {
            let mut battle = field(&[(true, metres, 0.0)]);
            battle.fighters[1].stops = stance;
            let (_, head) = battle.reaches_from_to(&battle.fighters[1]);
            prop_assume!((height - head).abs() > 0.02);
            let line = Line::through(&muzzle(Load::Finnish, false), battle.fighters[1].spot, height);
            battle.flies_along(line, muzzle(Load::Finnish, false).by, 0);
            all_fly(&mut battle);
            prop_assert_eq!(is_struck(&battle, 1), height < head);
        }

        #[test]
        fn hills_and_trees_stop_bullets(
            east in 500..3_500_i32,
            north in 500..3_500_i32,
            heading in -3.0..3.0_f32,
            pitch in -0.1..0.03_f32,
        ) {
            let land = Land::summa();
            let at = Point { east: east as f32, north: north as f32 };
            let mut battle = field(&[]);
            battle.works = Works::on(Site::in_the_country(land, at, 0.0));
            let eye = battle.height_of(FROM) + 1.5;
            let line = Line::new(FROM, eye, (heading, pitch), Load::Finnish);
            let bullet = Bullet {
                line,
                aim: Aim::ByEye,
                by: muzzle(Load::Finnish, false).by,
                fired_at: 0,
            };
            let gets = battle.first_on(&bullet, (0.0, FURTHEST));
            let end = gets.map_or(FURTHEST, |(_, metres)| metres);
            // Until then it was in the air.
            for part in 1..100 {
                let metres = end * part as f32 / 100.0 - 0.5;
                prop_assert!(metres < 0.0 || line.height(metres) >= battle.height_of(line.at(metres)));
            }
            let over = line.height(end) - battle.height_of(line.at(end));
            match gets {
                Some((Struck::Ground, _)) => prop_assert!((-0.5..=0.0).contains(&over)),
                Some((Struck::Tree | Struck::Stone, _)) => prop_assert!(over > -0.5),
                Some(other) => prop_assert!(false, "{other:?}"),
                None => {}
            }
            // Nothing gets past the trunk of a tree.
            let site = *battle.works.site().unwrap();
            for tree in trees_around(&site, line.at(20.0), 4.0) {
                let stands = site.under(Spot::new(tree.x, tree.z));
                let metres = stands.distance(FROM);
                prop_assume!(metres > 1.0);
                let line = Line::through(
                    &Muzzle { height: eye, ..muzzle(Load::Finnish, false) },
                    stands,
                    battle.height_of(stands) + 1.0,
                );
                let stopped = battle.first_on(&Bullet { line, ..bullet }, (0.0, FURTHEST));
                prop_assert!(stopped.unwrap().1 <= metres + 0.5);
            }
        }

        #[test]
        fn a_trunk_is_close_by_exactly_if_a_tree_stands_within_reach(
            (east, north) in (500..3_500_i32, 500..3_500_i32),
            (left, up) in (-2.0..2.0_f32, -2.0..2.0_f32),
            within in 0.5..4.0_f32,
        ) {
            let mut battle = field(&[]);
            let at = Point { east: east as f32, north: north as f32 };
            battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
            let site = *battle.works.site().unwrap();
            let here = Place::from(site.point(FROM));
            // Trees stand in squares of 4 metres.
            let around = Place { east: here.east / 4 * 4 - 40, north: here.north / 4 * 4 - 40 };
            let trees = site.land().ground.trees(around, 80);
            let stands = |tree: &crate::Tree| site.under(Spot::new(tree.x, tree.z));
            // Most places in the woods have no trunk in reach, so look next to one as well.
            let by_one = trees.first().map(stands).filter(|it| it.distance(FROM) < 20.0);
            for spot in [Some(FROM), by_one].into_iter().flatten() {
                let spot = Spot::new(spot.x + left, spot.z + up);
                let nearest = trees.iter().map(|tree| stands(tree).distance(spot)).fold(f32::MAX, f32::min);
                prop_assume!((nearest - within).abs() > 0.01);
                prop_assert_eq!(battle.is_by_a_trunk(spot, within), nearest < within);
            }
            // A shell that falls right beside them breaks them all.
            if let Some(tree) = by_one {
                battle.holes = [Hole { at: site.point(tree), radius: 2.5 }].into_iter().collect();
                prop_assert!(!battle.is_by_a_trunk(tree, within));
            }
        }

        #[test]
        fn a_tree_stops_a_bullet_only_once_it_has_got_there(
            (east, north) in (500..3_500_i32, 500..3_500_i32), step in 1.0..60.0_f32,
        ) {
            let mut battle = field(&[]);
            let at = Point { east: east as f32, north: north as f32 };
            battle.works = Works::on(Site::in_the_country(Land::summa(), at, 0.0));
            let eye = battle.height_of(FROM) + 1.5;
            let site = *battle.works.site().unwrap();
            for tree in trees_around(&site, FROM, 6.0) {
                let stands = site.under(Spot::new(tree.x, tree.z));
                if stands.distance(FROM) <= 1.0 {
                    continue;
                }
                let from = Muzzle { height: eye, ..muzzle(Load::Finnish, false) };
                let line = Line::through(&from, stands, battle.height_of(stands) + 1.0);
                let there = line.along(stands);
                for part in 0..20 {
                    let (from, to) = (part as f32 * step / 10.0, (part + 1) as f32 * step / 10.0);
                    let met = battle.stops_at(&line, from, to);
                    prop_assert!(met.is_none_or(|(_, at)| from < at && at <= to), "{met:?} {from} {to}");
                    if let Some((Struck::Tree, at)) = met {
                        // Another one may stand in between.
                        let others = trees_around(&site, line.at(at), 0.5);
                        let fallen = lying_around(&site, line.at(at), 0.5);
                        prop_assert!(!others.is_empty() || fallen);
                        prop_assert!(at <= there + tree.half_a_trunk() || others.iter().all(|it| *it != tree));
                    }
                }
            }
        }

        #[test]
        fn a_bullet_goes_on_the_same_way_when_the_ground_is_measured_anew(
            turns in (-3.0..3.0_f32, -3.0..3.0_f32),
            heading in -3.0..3.0_f32,
            metres in 0.0..500.0_f32,
        ) {
            let site = |east: f32, turn: f32| {
                Site::in_the_country(Land::summa(), Point { east, north: 2_000.0 }, turn)
            };
            let (here, there) = (site(2_000.0, turns.0), site(2_300.0, turns.1));
            let mut bullet = Bullet {
                line: Line::new(FROM, 1.5, (heading, 0.01), Load::Soviet),
                aim: Aim::ByEye,
                by: muzzle(Load::Soviet, true).by,
                fired_at: 0,
            };
            let before = here.point(bullet.line.at(metres));
            bullet.is_measured_from(&here, &there);
            prop_assert!(there.point(bullet.line.at(metres)).distance(before) < 1.0);
        }

        #[test]
        fn a_bullet_flies_straight_ahead_and_only_ever_falls_below_its_barrel(
            barrel in barrel(), pitch in -1.0..1.0_f32, metres in 0.0..900.0_f32, more in 0.1..50.0_f32,
        ) {
            let (from, eye, heading, _) = barrel;
            let line = pitched(barrel, pitch);
            let (near, far) = (line.at(metres), line.at(metres + more));
            prop_assert!((from.distance(near) - metres).abs() < 0.01);
            prop_assert!((near.distance(far) - more).abs() < 0.01);
            let off = (from.heading_to(line.at(100.0)) - heading).abs();
            prop_assert!(off.min(2.0 * PI - off) < 0.01);
            prop_assert_eq!(line.height(0.0), eye);
            prop_assert!(line.height(metres) <= eye + pitch.tan() * metres + 0.001);
            // It falls just as far whichever way the barrel points.
            let rises = line.height(metres) - pitched(barrel, 0.0).height(metres);
            prop_assert!((rises - pitch.tan() * metres).abs() < 0.01, "{rises}");
        }

        #[test]
        fn a_bullet_meets_only_what_is_in_its_way(
            barrel in barrel(), pitch in -0.1..0.1_f32, along in tenths(-1_000, 1_000), aside in tenths(-30, 30),
            half in tenths(1, 20), low in tenths(-60, 60), high in tenths(1, 30),
        ) {
            let line = pitched(barrel, pitch);
            let height = line.height(along);
            // Rounding decides about whatever is just touched.
            let gaps = [along - HIS_OWN, aside.abs() - half, height - low, height - low - high];
            let is_touched = gaps.iter().any(|gap| gap.abs() < 0.01);
            let meets = line.meets(beside(&line, along, aside), half, (low, low + high));
            let is_in_the_way = along > HIS_OWN && aside.abs() < half && (low..low + high).contains(&height);
            prop_assert!(is_touched || meets.is_some() == is_in_the_way);
            prop_assert!(meets.is_none_or(|metres| (metres - along).abs() < 0.01));
        }

        #[test]
        fn where_a_man_is_hit_depends_on_how_high_and_how_far_aside(
            barrel in barrel(), along in tenths(10, 1_000), feet in tenths(-20, 20), tall in tenths(5, 20),
            part in 0.0..=1.0_f32, higher in 0.0..=1.0_f32, aside in 0.0..=1.0_f32, further in 0.0..=1.0_f32,
            left: bool,
        ) {
            let level = pitched(barrel, 0.0);
            // A bullet that comes in at this part of his height, and this far from his middle.
            let hit = |part: f32, aside: f32| {
                let falls = level.eye - level.height(along);
                let line = Line { eye: feet + tall * part + falls, ..level };
                let aside = if left { -aside } else { aside } * HALF_A_MAN;
                line.strikes(beside(&line, along, aside), along, (feet, feet + tall))
            };
            prop_assert_eq!([hit(0.0, aside), hit(1.0, 0.0), hit(1.0, 1.0)], [Part::Leg, Part::Vital, Part::Arm]);
            let is_leg = |part| hit(part, aside) == Part::Leg;
            prop_assert!(is_leg(part) || !is_leg(part.max(higher)));
            prop_assert_eq!(is_leg(part), hit(part, further) == Part::Leg);
            // The further from his middle, the less it hits what kills him.
            prop_assert!(hit(part, aside) == Part::Vital || hit(part, aside.max(further)) != Part::Vital);
        }

        #[test]
        fn a_bullet_hits_whoever_is_first_in_its_way(
            barrel in barrel(),
            sight in 1..5_u32,
            all in prop::collection::vec((what(), 1..450_i32, any::<bool>()), 0..8),
            behind in any::<bool>(),
        ) {
            let level = Line { eye: LYING / 2.0, ..pitched(barrel, 0.0) };
            let line = level.raised_for((sight * 100) as f32);
            let mut battle = alone();
            // The one who fires is in nobody's way, least of all his own.
            battle.fighters[0].spot = line.from;
            // It ends in the snow, where the ground is looked at every half a metre.
            let ends = (1..=2 * FURTHEST as i32).map(|it| it as f32 / 2.0);
            let ends = ends.into_iter().find(|metres| line.height(*metres) < 0.0).unwrap();
            let mut can_be_first = vec![(Struck::Ground, ends)];
            let mut nearest = ends;
            for (what, metres, is_aside) in all {
                let metres = metres as f32;
                let half = if matches!(what, What::Tank) { HALF_A_TANK } else { HALF_A_MAN };
                let way = if behind { -metres } else { metres };
                let spot = beside(&line, way, half * if is_aside { 1.1 } else { 0.9 });
                // Rounding can decide which part of him it is.
                let parts = |reaches: (f32, f32)| [-0.02, 0.0, 0.02].map(|off| line.strikes(spot, metres + off, reaches));
                let (struck, reaches): (Vec<_>, _) = match what {
                    What::Man(_) | What::Dead | What::Away => {
                        let role = if let What::Man(role) = what { role } else { Role::Soviet(0) };
                        let mut man = Fighter::new(role, spot, 0);
                        if matches!(what, What::Away) {
                            man.is_nobody();
                        }
                        man.fallen = matches!(what, What::Dead);
                        let reaches = battle.reaches_from_to(&man);
                        // Trenches are for another test.
                        if reaches.0 < 0.0 {
                            continue;
                        }
                        battle.fighters.push(man);
                        let who = battle.fighters.len() - 1;
                        (parts(reaches).map(|part| Struck::Fighter(who, part)).into(), reaches)
                    }
                    What::Stranger => {
                        let stranger = Stranger::in_the_open(spot, true);
                        battle.crossfire.strangers.push(stranger);
                        let who = battle.crossfire.strangers.len() - 1;
                        let reaches = stranger.reaches;
                        (parts(reaches).map(|part| Struck::Stranger(who, part)).into(), reaches)
                    }
                    What::Tank => {
                        battle.tanks.push(Tank::that_stays(spot, 0));
                        (vec![Struck::Tank], (0.0, TANK_REACHES))
                    }
                };
                let is_there = !behind && !is_aside && !matches!(what, What::Dead | What::Away);
                let height = line.height(metres);
                let (feet, head) = reaches;
                // Rounding decides about whoever is just touched.
                if is_there && (feet - 0.01..head + 0.01).contains(&height) {
                    can_be_first.extend(struck.into_iter().map(|it| (it, metres)));
                }
                if is_there && (feet + 0.01..head - 0.01).contains(&height) {
                    nearest = nearest.min(metres);
                }
            }
            let (struck, metres) = battle.first_on(&by_hand(line), (0.0, FURTHEST)).unwrap();
            prop_assert!(metres <= nearest + 0.01, "{metres} {nearest}");
            // Any of those who are equally close can be the one.
            let mut firsts = can_be_first.iter().filter(|it| (it.1 - metres).abs() < 0.01);
            prop_assert!(firsts.any(|it| it.0 == struck), "{struck:?} {metres}");
        }

        #[test]
        fn whoever_gets_down_is_harder_to_hit(x in tenths(-500, 500), z in tenths(-200, 200), keeps_down: bool) {
            let mut battle = alone();
            battle.down = vec![keeps_down; battle.down.len()];
            let height = |role: Role, spot: Spot, stance: Stance| {
                let mut man = Fighter::new(role, spot, 0);
                (man.was, man.stops) = (spot, stance);
                battle.reaches_from_to(&man)
            };
            let there = Spot::new(x, z);
            let stances = [Stance::Up, Stance::Kneels, Stance::Lies];
            let all = stances.map(|stance| height(Role::Finn(0), there, stance));
            prop_assert!(all.iter().all(|(feet, head)| *feet == 0.0 && head > feet));
            if keeps_down {
                // Nobody gets lower than that.
                prop_assert!(all.iter().all(|it| *it == all[2]));
            } else {
                prop_assert!(all[0].1 > all[1].1 && all[1].1 > all[2].1);
            }
            // A trench hides part of him, whatever he does.
            let in_a_trench = height(Role::Finn(0), Spot::new(x / 2.0, LINE + 1.0), Stance::Kneels);
            let up = if keeps_down { all[2] } else { all[0] };
            prop_assert!(in_a_trench.0 < 0.0 && in_a_trench.1 < up.1);
            prop_assert!((in_a_trench.1 - in_a_trench.0 - up.1).abs() < 1e-4);
        }

        #[test]
        fn no_bullet_gets_through_a_hill_or_a_tree(
            (battle, barrel) in in_the_country(), pitch in -0.2..0.1_f32, lower in 0.0..0.2_f32,
        ) {
            const FAR: f32 = 400.0;
            let line = pitched(barrel, pitch);
            let gets = |line: Line| battle.first_on(&by_hand(line), (0.0, FAR));
            let stopped = gets(line);
            let metres = stopped.map_or(FAR, |it| it.1);
            prop_assert!(metres > 0.0 && metres <= FAR, "{metres}");
            let above = |metres: f32| line.height(metres) - ground_at(&battle, line.at(metres));
            // Half a metre is as exactly as the ground is looked at.
            let mut on_the_way = (1..).map(|it| it as f32 / 2.0).take_while(|it| *it < metres - 0.5);
            prop_assert!(on_the_way.all(|it| above(it) >= -0.01));

            let site = battle.works.site().expect("it is in the country");
            let from = site.here(line.from);
            let all: Vec<Obstacle> = what_stands_near(&site.land().ground, from, metres + Lying::REACHES + 1.0).collect();
            let trees: Vec<Tree> = all.iter().filter_map(|it| it.tree()).collect();
            let trunks: Vec<f32> = trees
                .iter()
                .filter_map(|tree| {
                    let stands = site.under(Spot::new(tree.x, tree.z));
                    let ground = ground_at(&battle, stands);
                    // Just a little thinner than it is, so that rounding doesn't decide.
                    line.meets(stands, tree.half_a_trunk() - 0.01, (ground, ground + tree.height - 0.01))
                })
                .collect();
            prop_assert!(trunks.iter().all(|trunk| *trunk > metres - 0.5), "{metres} {trunks:?}");
            let is_a_trunk = trees.iter().any(|tree| {
                let stands = site.under(Spot::new(tree.x, tree.z));
                stands.distance(line.at(metres)) < tree.half_a_trunk() + 0.01
            });
            // What lies on the ground stops it only as high as that is, and all of it does.
            let strikes = |boulders: bool| all.iter().filter_map(|it| it.lying()).any(|it| {
                let here = site.here(line.at(metres));
                let (nearest, reach) = it.nearest_to(here);
                let on_it = reach.max(HALF_A_MAN) + 0.01;
                let is_a_boulder = matches!(it.kind, LyingKind::Boulder(_));
                is_a_boulder == boulders && nearest.distance(here) < on_it && above(metres) < it.height() + 0.5
            });
            for it in all.iter().filter_map(|it| it.lying()) {
                let low = (1..).map(|it| it as f32 / 4.0).take_while(|it| *it < metres - 2.0 * Lying::REACHES);
                let inside = low.filter(|metres| {
                    let here = site.here(line.at(*metres));
                    let (nearest, reach) = it.nearest_to(here);
                    let is_round = !matches!(it.kind, LyingKind::Trunk(..));
                    is_round && nearest.distance(here) < reach / 3.0 && above(*metres) < it.height() / 3.0
                });
                prop_assert_eq!(inside.count(), 0);
            }
            match stopped {
                None => {}
                Some((Struck::Ground, _)) => prop_assert!(above(metres) < 0.01),
                Some((Struck::Tree, _)) => prop_assert!(is_a_trunk || strikes(false)),
                Some((Struck::Stone, _)) => prop_assert!(strikes(true)),
                Some(other) => prop_assert!(false, "{other:?}"),
            }

            // The lower it is aimed, the sooner it is stopped.
            let sooner = gets(pitched(barrel, pitch - lower)).map_or(FAR, |it| it.1);
            prop_assert!(sooner <= metres + 0.51, "{sooner} {metres}");
        }

        #[test]
        fn the_players_bullet_hits_whoever_fights_others_as_high_as_he_is(
            (battle, barrel) in in_the_country(), along in tenths(20, 9_000), place in 0..50_usize,
            who in 0..3_u8, is_aside: bool, in_a_trench: bool, stance in prop::sample::select(vec![Stance::Up, Stance::Kneels, Stance::Lies]),
        ) {
            let mut battle = battle;
            let site = *battle.works.site().expect("it is in the country");
            let half = if who == 2 { HALF_A_TANK } else { HALF_A_MAN };
            let spot = beside(&pitched(barrel, 0.0), along, half * if is_aside { 1.2 } else { 0.8 });
            let at = site.point(spot);
            let ground = ground_at(&battle, site.spot(at));
            let floor = if in_a_trench && who < 2 { IN_A_TRENCH } else { 0.0 };
            let tall = if who == 2 { TANK_REACHES } else { height_in(stance) };
            let aimed_at = |height: f32| pitched(barrel, ((height - barrel.1) / along).atan()).raised_for(along);
            let stand = vec![Standing { place, at, stance }];
            let side = if who == 0 { Side::Soviets } else { Side::Finns };
            let nobody = Formation { in_a_trench, ..Formation::of(side, 7, 0, at) };
            let group = if who == 2 {
                Formation { tanks: 1, tanks_stand: stand, ..nobody.clone() }
            } else {
                Formation { men: 1, stand, ..nobody.clone() }
            };
            let mut meets = |line: Line, group: &Formation| {
                battle.others = vec![group.clone()];
                battle.first_on(&by_hand(line), (0.0, FURTHEST))
            };
            // Close to the top of his head, as far down as he is.
            let line = aimed_at(ground + floor + 0.9 * tall);
            let without = meets(line, &nobody);
            let with = meets(line, &group);
            let ends = without.map_or(FURTHEST, |it| it.1);
            if is_aside || ends < along - 0.05 {
                prop_assert_eq!(with, without);
            } else {
                let expected = if who == 2 { Struck::Tank } else { Struck::Other(group.hit(0)) };
                let is_hit = with.is_some_and(|(struck, metres)| struck == expected && (metres - along).abs() < 0.05);
                // Rounding decides which of two comes first if they are at the same place.
                let is_a_tie = (ends - along).abs() <= 0.05;
                prop_assert!(is_hit || is_a_tie && with == without, "{with:?} {along}");
            }
            // It passes over whoever is lower than that.
            let line = aimed_at(ground + floor + tall + 0.05);
            prop_assert_eq!(meets(line, &group), meets(line, &nobody));
        }

        #[test]
        fn the_nearest_soviet_is_found_among_all_others(
            (battle, barrel) in in_the_country(),
            groups in prop::collection::vec((any::<bool>(), 0..20_usize, tenths(-2_000, 2_000), tenths(-2_000, 2_000)), 0..5),
        ) {
            let site = battle.works.site().expect("it is in the country");
            let groups: Vec<Formation> = groups
                .into_iter()
                .enumerate()
                .map(|(number, (is_soviet, men, x, z))| {
                    let side = if is_soviet { Side::Soviets } else { Side::Finns };
                    Formation::of(side, number, men, site.point(Spot::new(x, z)))
                })
                .collect();
            let aim = pitched(barrel, 0.0).at(10.0);
            let soviets = groups.iter().filter(|it| it.side == Side::Soviets);
            let mut away = soviets.flat_map(Formation::men_in_it).map(|at| site.spot(at).distance(aim));
            match battle.nearest_of_the_others(aim, &groups) {
                None => prop_assert!(away.next().is_none()),
                Some((body, group)) => {
                    prop_assert!(away.all(|it| it >= body.spot.distance(aim)));
                    prop_assert_eq!(group.side, Side::Soviets);
                    prop_assert!(group.men_in_it().any(|at| site.spot(at) == body.spot));
                    // He stands on the ground there.
                    prop_assert!((body.reaches.0 - ground_at(&battle, body.spot)).abs() < 0.01);
                }
            }
            // On the strongpoint's own ground there are no others.
            prop_assert!(alone().nearest_of_the_others(aim, &groups).is_none());
        }
    }

    #[test]
    fn it_matters_where_a_bullet_hits() {
        proptest!(|(
            aside in -0.3..0.3_f32,
            height in 0.0..1.0_f32,
            feet in -1.0..3.0_f32,
            tall in 0.6..1.75_f32,
        )| {
            prop_assume!((aside.abs() - 0.2).abs() > 0.01 && (height - 0.45).abs() > 0.01);
            let there = Spot::new(FROM.x + aside, FROM.z - 20.0);
            let through = Spot::new(FROM.x, FROM.z - 20.0);
            let up = feet + tall * height;
            let line = Line::through(&muzzle(Load::Finnish, false), through, up);
            let part = line.strikes(there, 20.0, (feet, feet + tall));
            let expected = if height < 0.45 {
                Part::Leg
            } else if aside.abs() > 0.2 {
                Part::Arm
            } else {
                Part::Vital
            };
            prop_assert_eq!(part, expected);
        });
    }
}
