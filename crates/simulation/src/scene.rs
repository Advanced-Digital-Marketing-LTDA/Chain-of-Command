//! What can be seen from the Platoon Leader's ground beyond their own fight: the men of other platoons,
//! the Soviets who are in sight, and those who fell.

use serde::{Deserialize, Serialize};

use crate::battle::{CUTS_AT, FURTHEST_SHOT};
use crate::footwork::{Stance, own};
use crate::ground::{BARBED_WIRE, LINE};
use crate::people::Person;
use crate::sector::Sector;
use crate::site::Site;
use crate::terrain::Point;
use crate::war::steps_in;
use crate::{Model, Side, Weapon};

/// In a trench, men stand this far apart.
const APART_IN_A_TRENCH: f32 = 2.8;
/// Elsewhere each squad keeps together, with so many men in a row, about this far apart.
const IN_A_ROW: usize = 4;
const APART: f32 = 5.0;
/// Nobody is further than this from where he would be if they were all lined up.
const OUT_OF_LINE: f32 = 1.1;
/// So many squads go side by side, this far apart to the side and to the rear.
const SQUADS_ABREAST: usize = 3;
const BETWEEN_SQUADS: f32 = 24.0;
const BEHIND_THE_FIRST: f32 = 20.0;
/// Tanks drive this far ahead of the men who follow them.
const TANKS_AHEAD: f32 = 14.0;
const BETWEEN_TANKS: f32 = 16.0;
/// Whoever goes through the barbed wire keeps to a gap from this many metres before it to as many behind.
const FILES_THROUGH: f32 = 14.0;
/// How wide they still are there, compared with before.
const IN_THE_GAP: f32 = 0.15;
/// How far to each side of the middle of a strongpoint its bunkers are.
const BUNKERS_AT: f32 = 36.0;
/// Attackers who still come nearer have closed up to the front of the platoon by this distance.
const CLOSES_UP_FROM: f32 = 100.0;
/// How far above the ground men and tanks fire, in metres.
const MUZZLE: f32 = 0.9;
const MUZZLE_OF_A_TANK: f32 = 1.9;
/// How often each weapon fires while a fight goes on, in steps. Men who run and shoot in turns fire half
/// as often.
const RIFLE: u64 = steps_in(9) / 2;
const MACHINE_GUN: u64 = steps_in(3) / 2;
const TANK_GUN: u64 = steps_in(2);
const CANNON: u64 = steps_in(11);
/// Snow covers those who fell first once there are more than this.
const DEAD_SHOWN: usize = 2_000;
/// They lie where they fell until they have been there for this many midnights.
const NIGHTS_UNTIL_BURIED: usize = 3;

/// A platoon or a group of Soviets that stands or goes somewhere.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Formation {
    pub side: Side,
    /// Which one of its side it is.
    pub number: usize,
    pub men: usize,
    pub tanks: usize,
    /// Where its middle is.
    pub at: Point,
    /// Where it looks, as a bearing in radians to the right of north.
    pub faces: f32,
    pub in_a_trench: bool,
    /// How deep the holes of its men are, from 0 to 1.
    pub digs: f32,
    /// How far ahead of the first men its tanks are.
    pub tanks_ahead: f32,
    /// The barbed wire that they go through, if there is any.
    pub wire: Option<Wire>,
    /// Its bunkers with a machine gun, if it defends them.
    pub bunkers: usize,
    /// Which one of the other side it fights.
    pub fights: Option<usize>,
    pub shoots: bool,
    /// Whether they lie in front of the wire while a few men cut it.
    pub lies_down: bool,
    pub runs_back: bool,
    /// Whether these have run from this group, which counts them no more.
    pub have_run: bool,
    /// The places in its ranks of those whom the player shot. Nobody takes them.
    pub gaps: Vec<usize>,
    /// Where each of its men and tanks really is, if they aren't in their places.
    pub stand: Vec<Standing>,
    pub tanks_stand: Vec<Standing>,
}

/// A man or a tank with a place in the ranks, wherever he is now.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub place: usize,
    pub at: Point,
    pub stance: Stance,
}

/// A bullet of the player's has hit someone who is in no fight man by man.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub side: Side,
    /// Which group or platoon he is from, and his place in its ranks.
    pub number: usize,
    pub place: usize,
    pub at: Point,
    /// Whether he had run from it.
    pub had_run: bool,
}

/// Barbed wire in front of a trench, measured from the first of the men who come at it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    /// How far ahead it is.
    pub ahead: f32,
    /// How far to the right the middle between its two gaps is.
    pub right: f32,
}

/// Someone shoots at someone else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeenShot {
    pub from: Point,
    pub to: Point,
    /// How far above the ground it was fired.
    pub above: f32,
    pub weapon: Weapon,
    /// How many steps ago.
    pub age: u64,
}

impl Formation {
    /// These men stand in the open and face north.
    pub(crate) fn of(side: Side, number: usize, men: usize, at: Point) -> Self {
        Self {
            side,
            number,
            men,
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
            stand: Vec::new(),
            tanks_stand: Vec::new(),
        }
    }

    /// Where each of its men is. Whoever is left keeps his place when others fall.
    pub fn men_in_it(&self) -> impl Iterator<Item = Point> {
        (0..self.men).map(|man| self.place_of(man))
    }

    pub fn tanks_in_it(&self) -> impl Iterator<Item = Point> {
        (0..self.tanks).map(|tank| self.place_of_tank(tank))
    }

    /// Every man's place, and where it is.
    pub(crate) fn ranks(&self) -> impl Iterator<Item = Standing> {
        let places = (0..).filter(|place| !self.gaps.contains(place));
        let all = places.take(self.men);
        all.map(|place| Standing {
            place,
            at: self.at_the_place(place),
            stance: Stance::Up,
        })
    }

    pub(crate) fn tank_ranks(&self) -> impl Iterator<Item = Standing> {
        let all = self.tanks_in_it().enumerate();
        all.map(|(place, at)| Standing {
            place,
            at,
            stance: Stance::Up,
        })
    }

    /// The shots that can be seen now, of a fight that goes on.
    pub fn shots_at(&self, enemy: &Self, now: u64) -> impl Iterator<Item = SeenShot> {
        let men = if self.shoots { self.men } else { 0 };
        let bunkers = if self.shoots { self.bunkers } else { 0 };
        let tanks = if self.runs_back { 0 } else { self.tanks };
        let every = if self.side == Side::Finns || self.lies_down {
            RIFLE
        } else {
            2 * RIFLE
        };
        let rifles =
            (0..men).map(move |man| ((self.place_of(man), MUZZLE), Weapon::Rifle, every, man));
        let machine_guns = (0..bunkers).map(move |bunker| {
            let from = self.beside([-BUNKERS_AT, BUNKERS_AT][bunker % 2], 0.0);
            (
                (from, MUZZLE),
                Weapon::MachineGun,
                MACHINE_GUN,
                100 + bunker,
            )
        });
        let of_tanks = (0..tanks).flat_map(move |tank| {
            let from = (self.place_of_tank(tank), MUZZLE_OF_A_TANK);
            [
                (from, Weapon::MachineGun, TANK_GUN, 200 + tank),
                (from, Weapon::Cannon, CANNON, 300 + tank),
            ]
        });
        let all = rifles.chain(machine_guns).chain(of_tanks);
        all.filter_map(move |((from, above), weapon, every, who)| {
            // Everyone has his own time to shoot.
            let clock = now + mixed(self.number, who) % every;
            let age = clock % every;
            if enemy.men == 0 || age >= weapon.shows_for() {
                return None;
            }
            let target = mixed(who, (clock / every) as usize) as usize % enemy.men;
            let to = enemy.place_of(target);
            (from.distance(to) <= FURTHEST_SHOT).then_some(SeenShot {
                from,
                to,
                above,
                weapon,
                age,
            })
        })
    }

    /// Every third tank is a T-28.
    pub fn model_of(&self, tank: usize) -> Model {
        if self.side == Side::Finns {
            Model::Vickers
        } else if (self.number + tank).is_multiple_of(3) {
            Model::T28
        } else {
            Model::T26
        }
    }

    fn place_of_tank(&self, tank: usize) -> Point {
        if let Some(it) = self.tanks_stand.get(tank) {
            return it.at;
        }
        self.beside(from_the_middle(tank) * BETWEEN_TANKS, self.tanks_ahead)
    }

    /// One of its men is hit.
    pub(crate) fn hit(&self, man: usize) -> Hit {
        Hit {
            side: self.side,
            number: self.number,
            place: self.place_in_the_ranks(man),
            at: self.place_of(man),
            had_run: self.have_run,
        }
    }

    /// The man with this number among those who are left, counted with the gaps.
    pub(crate) fn place_in_the_ranks(&self, man: usize) -> usize {
        if let Some(it) = self.stand.get(man) {
            return it.place;
        }
        let mut places = (0..).filter(|place| !self.gaps.contains(place));
        places.nth(man).expect("there is always another place")
    }

    fn place_of(&self, man: usize) -> Point {
        if let Some(it) = self.stand.get(man) {
            return it.at;
        }
        self.at_the_place(self.place_in_the_ranks(man))
    }

    /// Where this place in the ranks is.
    fn at_the_place(&self, man: usize) -> Point {
        if self.in_a_trench {
            self.beside(from_the_middle(man) * APART_IN_A_TRENCH, 0.0)
        } else {
            let (aside, behind) = self.in_his_squad(man);
            self.beside(self.through_a_gap(aside, behind), -behind)
        }
    }

    /// How far to the side of the middle and behind the front someone belongs. Squads keep apart from each
    /// other, none is lined up with the next, and no two of them look the same.
    fn in_his_squad(&self, man: usize) -> (f32, f32) {
        let size = self.side.men_in_a_squad();
        let (squad, man_in_it) = (man / size, man % size);
        let differs = |what: usize| own(self.number * 8 + what, squad) - 0.5;
        let out_of_line =
            |what: usize| 2.0 * OUT_OF_LINE * (own(self.number * 8 + what, man) - 0.5);
        let row = squad / SQUADS_ABREAST;
        let middle = from_the_middle(squad % SQUADS_ABREAST) + (row % 2) as f32 / 2.0;
        let (rank, file) = (man_in_it / IN_A_ROW, man_in_it % IN_A_ROW);
        let right = (file as f32 - (IN_A_ROW - 1) as f32 / 2.0) * APART + out_of_line(0);
        // One end of each squad hangs back.
        let back = rank as f32 * APART + right * differs(1) + out_of_line(1);
        let aside = middle * BETWEEN_SQUADS + 3.0 * differs(2) + right;
        let behind = row as f32 * BEHIND_THE_FIRST + 8.0 * (differs(3) + 0.5) + back;
        (aside, behind.max(0.0))
    }

    /// How a man keeps himself now.
    pub fn stance_of(&self, man: usize) -> Stance {
        if self.lies_down {
            return Stance::Lies;
        }
        self.stand.get(man).map_or(Stance::Up, |it| it.stance)
    }

    /// How far to the side someone is, who comes together with others where they go through the wire.
    fn through_a_gap(&self, aside: f32, behind: f32) -> f32 {
        let Some(wire) = self.wire.filter(|_| !self.lies_down) else {
            return aside;
        };
        let gap = wire.right
            + if aside < wire.right {
                CUTS_AT[0]
            } else {
                CUTS_AT[1]
            };
        let open = ((wire.ahead + behind).abs() / FILES_THROUGH).clamp(IN_THE_GAP, 1.0);
        gap + (aside - gap) * open
    }

    /// So many metres to the right of its middle and ahead of it.
    fn beside(&self, right: f32, ahead: f32) -> Point {
        let (sin, cos) = self.faces.sin_cos();
        Point {
            east: self.at.east + cos * right + sin * ahead,
            north: self.at.north - sin * right + cos * ahead,
        }
    }
}

/// 0, 1, -1, 2, -2 and so on.
fn from_the_middle(index: usize) -> f32 {
    let far = index.div_ceil(2) as f32;
    if index % 2 == 1 { far } else { -far }
}

/// Any number that is always the same for these two.
fn mixed(one: usize, other: usize) -> u64 {
    let mixed = (one as u64 * 7_919 + other as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    mixed >> 40
}

/// Someone who fell in the last days.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dead {
    pub(crate) person: Person,
    pub side: Side,
    pub at: Point,
    /// How many midnights he has lain here for.
    nights: usize,
}

/// A tank that nobody can use any more.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wreck {
    pub(crate) person: Person,
    pub at: Point,
    /// Where it looks, as a bearing in radians to the right of north.
    pub faces: f32,
    pub model: Model,
}

/// Everyone who fell in the last days, outside the fight that the player leads, and every wreck.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct TheDead {
    all: Vec<Dead>,
    wrecks: Vec<Wreck>,
    /// Those who fell in their places just now: their group, their place and where that is.
    in_the_ranks: Vec<((Side, usize), usize, Point)>,
    /// Who is not shown any more.
    #[serde(skip)]
    pub(crate) left: Vec<Person>,
}

impl TheDead {
    pub fn all(&self) -> &[Dead] {
        &self.all
    }

    pub fn wrecks(&self) -> &[Wreck] {
        &self.wrecks
    }

    pub fn is_wrecked(&mut self, wreck: Wreck) {
        self.wrecks.push(wreck);
    }

    /// Has each body named that has no name yet.
    pub fn names(&mut self, mut name: impl FnMut(&mut Person)) {
        for it in &mut self.all {
            name(&mut it.person);
        }
        for it in &mut self.wrecks {
            name(&mut it.person);
        }
    }

    /// So many men of a formation have fallen where they stood. It counts only those who are left.
    pub fn fell(&mut self, left: &Formation, fallen: usize) {
        let ranks = (left.men..left.men + fallen).map(|man| left.place_in_the_ranks(man));
        let ranks: Vec<_> = ranks
            .map(|place| ((left.side, left.number), place, left.at_the_place(place)))
            .collect();
        let nameless = ranks.iter().map(|it| (Person::default(), it.2));
        self.lie_at(left.side, nameless);
        self.in_the_ranks.extend(ranks);
    }

    pub fn lie_at(&mut self, side: Side, places: impl IntoIterator<Item = (Person, Point)>) {
        let dead = places.into_iter().map(|(person, at)| Dead {
            person,
            side,
            at,
            nights: 0,
        });
        self.all.extend(dead);
        let too_many = self.all.len().saturating_sub(DEAD_SHOWN);
        let gone = self.all.drain(..too_many);
        self.left.extend(gone.map(|it| it.person));
    }

    /// Whoever had this place in the ranks and has just fallen was still on his way to it. Returns whether
    /// anyone has fallen there.
    pub fn fell_there(
        &mut self,
        who: (Side, usize),
        place: usize,
        person: Person,
        there: Point,
    ) -> bool {
        let mut fell = self.in_the_ranks.iter();
        let fell = fell.position(|it| (it.0, it.1) == (who, place));
        fell.is_some_and(|index| {
            self.lies(index, person, there);
            true
        })
    }

    /// Someone on his way to another group is needed there no more, because as many have fallen in it just
    /// now. He is the one of them who lies closest.
    /// Returns whether anyone of his side has fallen whom he can be.
    pub fn fell_on_his_way(&mut self, side: Side, person: Person, there: Point) -> bool {
        let all = self.in_the_ranks.iter().enumerate();
        let its = all.filter(|(_, it)| it.0.0 == side);
        let away = its.map(|(index, it)| (index, it.2.distance(there)));
        let nearest = away.min_by(|a, b| a.1.total_cmp(&b.1));
        nearest.is_some_and(|(index, _)| {
            self.lies(index, person, there);
            true
        })
    }

    fn lies(&mut self, index: usize, person: Person, there: Point) {
        let ((side, _), _, at) = self.in_the_ranks.swap_remove(index);
        let body = |it: &&mut Dead| it.side == side && it.at == at;
        if let Some(dead) = self.all.iter_mut().rfind(body) {
            (dead.person, dead.at) = (person, there);
        }
    }

    /// The sector goes on.
    pub fn go_on(&mut self) {
        self.in_the_ranks.clear();
    }

    /// At midnight, whoever has lain here for a few nights is carried away.
    pub fn are_buried(&mut self) {
        for it in &mut self.all {
            it.nights += 1;
        }
        let gone = self
            .all
            .extract_if(.., |it| it.nights >= NIGHTS_UNTIL_BURIED);
        self.left.extend(gone.map(|it| it.person));
    }
}

impl Sector {
    /// How a lent tank company stands or goes.
    pub(crate) fn formation_of_tanks(&self, company: usize) -> Formation {
        let its = &self.tank_companies[company];
        let next = its.way.last();
        Formation {
            tanks: its.tanks,
            faces: next.map_or(self.land.faces(), |next| Site::bearing(its.at, *next)),
            ..Formation::of(Side::Finns, self.number_of_tanks(company), 0, its.at)
        }
    }

    /// The tank companies that aren't lost, by their numbers.
    pub(crate) fn tanks_left(&self) -> impl Iterator<Item = usize> {
        (0..self.tank_companies.len()).filter(|it| self.tank_companies[*it].tanks > 0)
    }

    /// How the platoon stands or goes.
    pub(crate) fn formation_of(&self, (unit, index): (usize, usize)) -> Formation {
        let platoon = self.platoon((unit, index));
        let in_a_trench = platoon.is_entrenched();
        let faces = match platoon.way.last() {
            Some(next) => Site::bearing(platoon.at, *next),
            None if in_a_trench => self.land.ground.trench_faces(platoon.at),
            None => self.land.faces(),
        };
        let number = unit * crate::PLATOONS + index;
        let standing = Formation {
            faces,
            in_a_trench,
            digs: platoon.digging.foxholes(self.land, platoon.at),
            ..Formation::of(Side::Finns, number, platoon.men, platoon.at)
        };
        let Some(fight) = &platoon.fight else {
            return standing;
        };
        let Some(scene) = fight.scene() else {
            return standing;
        };
        let fighting = Formation {
            fights: Some(fight.group),
            shoots: scene.finns_shoot,
            bunkers: fight.bunkers(),
            faces: self.looks_at_its_enemy((unit, index)),
            ..standing
        };
        if fight.is_an_attack() {
            let soviets = self.soviets()[fight.group].at;
            Formation {
                at: soviets.towards(
                    platoon.at,
                    scene.distance / platoon.at.distance(soviets).max(1.0),
                ),
                in_a_trench: false,
                digs: 0.0,
                ..fighting
            }
        } else {
            fighting
        }
    }

    /// Where a platoon that fights looks. From a trench it is straight ahead, unless they come from the
    /// side.
    fn looks_at_its_enemy(&self, which: (usize, usize)) -> f32 {
        let platoon = self.platoon(which);
        let fight = platoon.fight.as_ref().expect("it fights");
        let there = Site::bearing(platoon.at, self.soviets()[fight.group].at);
        if !platoon.is_entrenched() {
            return there;
        }
        let ahead = self.land.ground.trench_faces(platoon.at);
        if (there - ahead).cos() > 0.5 {
            ahead
        } else {
            there
        }
    }

    pub(crate) fn formation_of_soviets(&self, number: usize) -> Formation {
        let fights_it = |which: &(usize, usize)| self.is_met_by(*which) == Some(number);
        match self.every_platoon().find(fights_it) {
            Some(which) => self.fighting(number, which),
            None => self.waiting(number),
        }
    }

    /// The Soviets who this platoon fights, unless the player leads it.
    fn is_met_by(&self, which: (usize, usize)) -> Option<usize> {
        let fight = self.platoon(which).fight.as_ref()?;
        fight.scene().map(|_| fight.group)
    }

    fn waiting(&self, number: usize) -> Formation {
        let group = &self.soviets()[number];
        Formation {
            side: Side::Soviets,
            number,
            men: group.men,
            tanks: group.tanks,
            at: group.at,
            // They come from the south.
            faces: group
                .goes_to()
                .map_or(0.0, |next| Site::bearing(group.at, next)),
            in_a_trench: false,
            digs: group.digging.foxholes(self.land, group.at),
            tanks_ahead: TANKS_AHEAD,
            wire: None,
            bunkers: 0,
            fights: None,
            shoots: false,
            lies_down: false,
            runs_back: false,
            have_run: false,
            gaps: group.gaps.clone(),
            stand: Vec::new(),
            tanks_stand: Vec::new(),
        }
    }

    /// Soviets in a fight with this platoon.
    fn fighting(&self, number: usize, which: (usize, usize)) -> Formation {
        let standing = self.waiting(number);
        let platoon = self.platoon(which);
        let fight = platoon.fight.as_ref().expect("they fight it");
        let scene = fight.scene().expect("the player doesn't lead it");
        let faces = Site::bearing(standing.at, platoon.at);
        let fighting = Formation {
            fights: Some(which.0 * crate::PLATOONS + which.1),
            shoots: scene.soviets_shoot,
            faces,
            ..standing.clone()
        };
        if fight.is_an_attack() {
            return fighting;
        }
        // They come straight at its line, and close up to its middle on the way.
        let looks = self.looks_at_its_enemy(which);
        let line = Formation {
            at: platoon.at,
            faces: looks,
            ..standing
        };
        let (sin, cos) = looks.sin_cos();
        let to_the_right = (standing.at.east - platoon.at.east) * cos
            - (standing.at.north - platoon.at.north) * sin;
        let still_aside = to_the_right * (scene.distance / CLOSES_UP_FROM).clamp(0.0, 1.0);
        let from_the_line = LINE - (BARBED_WIRE.start() + BARBED_WIRE.end()) / 2.0;
        // They look the other way, so what is on the platoon's right is on their left.
        let wire = Wire {
            ahead: scene.distance - from_the_line,
            right: still_aside,
        };
        Formation {
            at: line.beside(still_aside, scene.distance),
            faces: looks + std::f32::consts::PI,
            tanks_ahead: scene.tanks_ahead,
            wire: platoon.is_entrenched().then_some(wire),
            lies_down: scene.lies_down,
            runs_back: scene.runs_back,
            ..fighting
        }
    }

    pub(crate) fn every_platoon(&self) -> impl Iterator<Item = (usize, usize)> {
        let units = self.units().iter().enumerate();
        units.flat_map(|(unit, it)| (0..it.platoons().len()).map(move |index| (unit, index)))
    }

    /// Where Soviets have just gone through the barbed wire in front of a trench, out of the player's
    /// own fight.
    pub(crate) fn new_gaps(&self) -> Vec<Point> {
        let mut gaps = Vec::new();
        for which in self.every_platoon() {
            let Some(number) = self.is_met_by(which) else {
                continue;
            };
            let group = self.fighting(number, which);
            let Some(wire) = group.wire.filter(|_| !group.lies_down) else {
                continue;
            };
            if wire.ahead <= FILES_THROUGH / 2.0 && !group.runs_back {
                gaps.extend(CUTS_AT.map(|aside| group.beside(wire.right + aside, wire.ahead)));
            }
        }
        gaps
    }

    /// Every platoon and the Soviets that any Finn can see, except in fights that are fought man by man.
    pub(crate) fn in_sight(&self) -> Vec<Formation> {
        let finns = self.every_platoon().filter(|which| {
            let platoon = self.platoon(*which);
            platoon.men > 0 && !platoon.by_hand && !platoon.is_watched()
        });
        let mut all: Vec<_> = finns.map(|which| self.formation_of(which)).collect();
        all.extend(self.tanks_left().map(|it| self.formation_of_tanks(it)));
        let by_hand = self.every_platoon().map(|which| self.platoon(which));
        let by_hand = by_hand.filter(|platoon| platoon.by_hand || platoon.is_watched());
        let met = by_hand.filter_map(|platoon| platoon.fight.as_ref().map(|fight| fight.group));
        let met: Vec<usize> = met.collect();
        let seen = self.soviets().iter().enumerate().filter(|(number, group)| {
            group.is_there() && !met.contains(number) && self.any_finn_sees(group.at)
        });
        all.extend(seen.map(|(number, _)| self.formation_of_soviets(number)));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::SOUTH;

    const PLATOON: Formation = Formation {
        side: Side::Finns,
        number: 0,
        men: 40,
        tanks: 2,
        at: Point {
            east: 1_000.0,
            north: 2_000.0,
        },
        faces: SOUTH,
        in_a_trench: false,
        digs: 0.0,
        tanks_ahead: TANKS_AHEAD,
        wire: None,
        bunkers: 2,
        fights: None,
        shoots: true,
        lies_down: false,
        runs_back: false,
        have_run: false,
        gaps: Vec::new(),
        stand: Vec::new(),
        tanks_stand: Vec::new(),
    };

    #[test]
    fn whoever_is_shot_leaves_a_gap_where_he_stood() {
        let before: Vec<Point> = PLATOON.men_in_it().collect();
        let mut left = PLATOON;
        for (man, place) in [(3, 3), (3, 4), (0, 0), (36, 39)] {
            let hit = left.hit(man);
            assert_eq!((hit.place, hit.at), (place, before[place]));
            left.men -= 1;
            left.gaps.push(hit.place);
        }
        let stand: Vec<usize> = (0..39).filter(|it| ![0, 3, 4].contains(it)).collect();
        assert!(
            left.men_in_it()
                .eq(stand.into_iter().map(|place| before[place]))
        );
    }

    #[test]
    fn men_keep_their_places_when_others_fall_right_where_they_stood() {
        let before: Vec<Point> = PLATOON.men_in_it().collect();
        let left = Formation { men: 33, ..PLATOON };
        assert!(left.men_in_it().eq(before[..33].iter().copied()));
        let mut dead = TheDead::default();
        dead.fell(&left, 7);
        let places: Vec<Point> = dead.all().iter().map(|it| it.at).collect();
        assert_eq!(places, before[33..]);
        for _ in 0..DEAD_SHOWN {
            dead.fell(&left, 7);
        }
        assert_eq!(dead.all().len(), DEAD_SHOWN);
    }

    proptest::proptest! {
        /// Whoever falls lies there through the next nights, then he is carried away and has left. Wrecks stay.
        #[test]
        fn the_dead_stay_for_a_few_days_and_wrecks_for_good(
            days in proptest::collection::vec(0..40_u32, 1..9),
            wrecks in 0..5_u32,
        ) {
            let at = PLATOON.at;
            let mut dead = TheDead::default();
            for number in 0..u64::from(wrecks) {
                dead.is_wrecked(Wreck { person: Person::of(number), at, faces: SOUTH, model: Model::T28 });
            }
            let mut names = u64::from(wrecks)..;
            let fell: Vec<Vec<Person>> = days.iter().map(|fell| {
                names.by_ref().take(*fell as usize).map(Person::of).collect()
            }).collect();
            for (day, today) in fell.iter().enumerate() {
                dead.lie_at(Side::Finns, today.iter().map(|it| (*it, at)));
                let first = (day + 1).saturating_sub(NIGHTS_UNTIL_BURIED);
                proptest::prop_assert!(dead.all().iter().map(|it| it.person).eq(fell[first..=day].concat()));
                proptest::prop_assert_eq!(&dead.left, &fell[..first].concat());
                dead.are_buried();
            }
            proptest::prop_assert_eq!(dead.wrecks().len(), wrecks as usize);
        }
    }

    #[test]
    fn nobody_stands_on_anyone_else_and_tanks_drive_ahead() {
        for in_a_trench in [false, true] {
            let platoon = Formation {
                in_a_trench,
                ..PLATOON
            };
            let men: Vec<Point> = platoon.men_in_it().collect();
            for (index, man) in men.iter().enumerate() {
                assert!(man.distance(platoon.at) < 70.0);
                assert!(men[..index].iter().all(|other| other.distance(*man) > 2.5));
                // Along a trench that faces south, they all stand in it.
                assert!(!in_a_trench || (man.north - platoon.at.north).abs() < 0.01);
            }
            for tank in platoon.tanks_in_it() {
                assert!((tank.north - (platoon.at.north - TANKS_AHEAD)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn squads_keep_together_and_apart_from_each_other_and_none_looks_like_the_next() {
        for number in 0..20 {
            let group = Formation {
                number,
                men: 60,
                side: Side::Soviets,
                ..PLATOON
            };
            let men: Vec<Point> = group.men_in_it().collect();
            let squads: Vec<&[Point]> = men.chunks(12).collect();
            let middle = |squad: &[Point]| {
                let sum = squad
                    .iter()
                    .fold((0.0, 0.0), |it, man| (it.0 + man.east, it.1 + man.north));
                let men = squad.len() as f32;
                Point {
                    east: sum.0 / men,
                    north: sum.1 / men,
                }
            };
            for (index, squad) in squads.iter().enumerate() {
                assert!(squad.iter().all(|man| man.distance(middle(squad)) < 16.0));
                for other in &squads[..index] {
                    let apart = middle(squad).distance(middle(other));
                    assert!((14.0..75.0).contains(&apart), "{number}: {apart}");
                    // The same man of another squad stands somewhere else in it.
                    let shape = |it: &[Point]| it[3].east - it[0].east;
                    assert!((shape(squad) - shape(other)).abs() > 0.0001);
                }
            }
            // No row is a straight line.
            let row = &men[..4];
            let slope = |a: Point, b: Point| (b.north - a.north) / (b.east - a.east);
            assert!((slope(row[0], row[1]) - slope(row[1], row[2])).abs() > 0.0005);
        }
    }

    #[test]
    fn whoever_lies_in_a_fight_far_away_or_has_got_down_is_seen_so() {
        assert_eq!(PLATOON.stance_of(3), Stance::Up);
        let lies = Formation {
            lies_down: true,
            ..PLATOON
        };
        assert_eq!(lies.stance_of(3), Stance::Lies);
        let mut kneels = PLATOON;
        kneels.stand = PLATOON.ranks().collect();
        kneels.stand[3].stance = Stance::Kneels;
        assert_eq!(
            (kneels.stance_of(3), kneels.stance_of(4)),
            (Stance::Kneels, Stance::Up)
        );
    }

    #[test]
    fn men_only_go_through_the_wire_where_it_is_open() {
        for ahead in [-20.0, -7.0, 0.0, 7.0, 20.0] {
            let wire = Wire { ahead, right: 9.0 };
            let group = Formation {
                wire: Some(wire),
                ..PLATOON
            };
            let from_the_wire = |man: &Point| (group.at.north - ahead) - man.north;
            for man in group.men_in_it() {
                if from_the_wire(&man).abs() < 1.0 {
                    // Looking south, west is on the right.
                    let right = group.at.east - man.east - wire.right;
                    assert!(
                        CUTS_AT.iter().any(|gap| (gap - right).abs() < 5.0),
                        "{right}"
                    );
                }
            }
            let lying = Formation {
                lies_down: true,
                ..group
            };
            assert!(lying.men_in_it().eq(PLATOON.men_in_it()));
        }
    }

    #[test]
    fn everyone_who_fights_is_seen_shooting_as_often_as_he_does() {
        let enemy = Formation {
            side: Side::Soviets,
            at: Point {
                east: 1_000.0,
                north: 1_965.0,
            },
            faces: 0.0,
            bunkers: 0,
            ..PLATOON
        };
        let began = |one: &Formation, other: &Formation, weapon| {
            let shots = (0..9_000).flat_map(|now| one.shots_at(other, now).collect::<Vec<_>>());
            shots
                .filter(|shot| shot.weapon == weapon && shot.age == 0)
                .count() as u64
        };
        let finns = Formation {
            tanks: 0,
            ..PLATOON
        };
        assert_eq!(began(&finns, &enemy, Weapon::Rifle), 40 * 9_000 / RIFLE);
        let bursts = began(&finns, &enemy, Weapon::MachineGun);
        assert_eq!(bursts, 2 * 9_000 / MACHINE_GUN);
        assert_eq!(began(&enemy, &finns, Weapon::Rifle), 20 * 9_000 / RIFLE);
        let shells = began(&enemy, &finns, Weapon::Cannon);
        assert!((80..=82).contains(&shells), "{shells}");
        let lying = Formation {
            lies_down: true,
            ..enemy.clone()
        };
        assert_eq!(began(&lying, &finns, Weapon::Rifle), 40 * 9_000 / RIFLE);
        let quiet = Formation {
            shoots: false,
            ..finns.clone()
        };
        let far = Formation {
            at: Point {
                east: 1_000.0,
                north: 1_700.0,
            },
            ..enemy.clone()
        };
        for (one, other) in [
            (quiet, enemy.clone()),
            (finns.clone(), far),
            (
                enemy,
                Formation {
                    men: 0,
                    ..finns.clone()
                },
            ),
        ] {
            assert_eq!(
                (0..500)
                    .flat_map(|now| one.shots_at(&other, now).collect::<Vec<_>>())
                    .count(),
                0
            );
        }
    }

    #[test]
    fn soviets_come_at_a_trench_step_by_step_and_open_its_wire() {
        let mut sector = Sector::new(3);
        let (mut lay, mut opened, mut inside) = (0, 0, 0);
        for _ in 0..12 * 60 * 60 / 5 {
            for _ in 0..crate::UnitBattle::PIECE {
                sector.step();
            }
            opened += sector.new_gaps().len();
            for it in sector.in_sight() {
                let (Some(wire), Some(platoon)) = (it.wire, it.fights) else {
                    continue;
                };
                let platoon =
                    sector.formation_of((platoon / crate::PLATOONS, platoon % crate::PLATOONS));
                assert_eq!(platoon.fights, Some(it.number));
                // The line that they fight for is some twenty metres behind the wire.
                let from_the_line = it.at.distance(platoon.at);
                assert!(from_the_line >= (wire.ahead + 20.0).abs() - 0.5);
                if it.lies_down {
                    assert!((wire.ahead - 11.0).abs() < 0.01 && it.shoots, "{wire:?}");
                    lay += 1;
                }
                inside += usize::from(wire.ahead < -20.0);
            }
            if sector.is_day_over() || (lay > 3 && opened > 3 && inside > 0) {
                break;
            }
        }
        assert!(
            lay > 3 && opened > 3 && inside > 0,
            "{lay} {opened} {inside}"
        );
    }
}
