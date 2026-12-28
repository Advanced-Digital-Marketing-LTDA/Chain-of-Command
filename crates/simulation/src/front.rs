use std::f32::consts::PI;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::ground::LINE;
use crate::morale::Morale;
use crate::patrol::seconds_for;
use crate::site::{SOUTH, trees_around};
use crate::terrain::{Mover, Point};
use crate::war::{Parted, steps_in};
use crate::{
    Alert, Command, General, Place, Relations, Sector, SectorCommand, SeededRandom, Side, Site,
    Spot, Task, Terrain, Tree, UnitBattle, War, Works,
};

/// The same trees grow in every war.
const TREES: u64 = 1939;

/// The player leads the platoon on the eastern side of the company in front of Summa.
const PLATOON: (usize, usize) = (1, 2);
/// A line can't be taken up again with Soviets this close to it, in metres.
const TOO_CLOSE: f32 = 500.0;
/// Trenches of the support line, where a platoon goes that has lost its own.
const BEHIND: [Place; 2] = [
    Place {
        east: 3_300,
        north: 3_800,
    },
    Place {
        east: 2_300,
        north: 3_850,
    },
];
/// With fewer men than this, a Replacement leads another platoon.
const ENOUGH_TO_LEAD: usize = 8;

/// The platoon is at a place once it is this close, in metres.
const AT_A_PLACE: f32 = 200.0;
/// The company sends its platoon somewhere else if that is further than this from where it was.
const ELSEWHERE: f32 = 150.0;
/// How long Soviets look for a platoon that has got away from them.
const LOSE_SIGHT_FOR: u64 = steps_in(10 * 60);
/// How much longer than the way there an Order leaves the platoon, on top of twice the way.
const TIME_TO_SET_OUT: u64 = steps_in(15 * 60);
/// A company commander only has to pass on what the Staff has worked out.
const PASSED_ON: f32 = 0.2;
/// The ground moves on with the Platoon Leader once they are this far from the middle of a line in the
/// country, or this close to the edge of a strongpoint.
const MOVES_ON_AFTER: f32 = 40.0;
const LEAVES_A_STRONGPOINT: f32 = 90.0;
/// A platoon takes up a strongpoint once its leader is this close to the middle of the trench.
const TAKES_UP_WITHIN: f32 = 60.0;
/// Works that face south are no use against Soviets who come from further to the side than this.
const FROM_THE_SIDE: f32 = PI / 3.0;
/// Soviets who stay where they are are met at this distance.
const MEETS_AT: RangeInclusive<f32> = 60.0..=110.0;
/// How far trees are drawn around the platoon.
const SHOWS_TREES_WITHIN: f32 = 170.0;

/// The battle for the sector as a Platoon Leader plays it: their platoon man by man, and everyone else
/// as the Branch General's map has them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Front {
    random: SeededRandom,
    war: War,
    pub(crate) sector: Sector,
    general: General,
    /// The platoon's company, and which of its platoons it is.
    platoon: (usize, usize),
    at: Point,
    /// Whether the platoon fights the group that it met in the sector.
    is_met: bool,
    /// The ground that the platoon is on.
    site: Site,
    /// Every strongpoint of the sector, as the platoon left it.
    strongpoints: Vec<(Site, Works)>,
    /// Where the platoon was when the player took it over, or when it last took up a line. Its telephone
    /// wire ends there.
    home: Point,
    /// Where its company wants it.
    post: Point,
    /// When the Order was written that the platoon has last made a start on.
    follows: Option<u64>,
    /// The way that the player has chosen on the map, with the next point last.
    way: Vec<Point>,
    out_of_sight_until: u64,
    /// Whether the player leads the platoon. Otherwise they command the sector, and the AI leads it.
    is_led: bool,
}

impl Front {
    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut sector = Sector::new(random.next_u64());
        let general = General::new(&mut sector);
        sector.take_by_hand(PLATOON, sector.platoon(PLATOON).at);
        Self::with(random, sector, general, true)
    }

    /// The same battle for a player who begins as the Branch General.
    pub fn of_a_general(seed: u64) -> Self {
        let sector = Sector::new(seed);
        let general = General::who_waits(&sector);
        Self::with(SeededRandom::new(seed), sector, general, false)
    }

    fn with(mut random: SeededRandom, sector: Sector, general: General, is_led: bool) -> Self {
        let at = sector.platoon(PLATOON).at;
        let relations = Relations::new(random.next_u64());
        let platoon = sector.platoon(PLATOON);
        let morale = (platoon.morale, usual_morale(&relations, &sector));
        let war = War::in_the_sector(random.next_u64(), 0, platoon.men(), morale, relations, 0.0);
        let built = |at| (Site::strongpoint(at), Works::new());
        let mut front = Self {
            random,
            war,
            general,
            platoon: PLATOON,
            at,
            is_met: false,
            site: Site::strongpoint(at),
            strongpoints: Terrain::strongpoints().into_iter().map(built).collect(),
            home: at,
            post: sector.units()[PLATOON.0].post(PLATOON.1),
            follows: None,
            way: Vec::new(),
            out_of_sight_until: 0,
            is_led,
            sector,
        };
        front.settles_at(at);
        front
    }

    pub fn war(&self) -> &War {
        &self.war
    }

    pub fn sector(&self) -> &Sector {
        &self.sector
    }

    /// Where the player's platoon is on the map.
    pub fn place(&self) -> Place {
        self.at.into()
    }

    /// The ground that the platoon is on, from which every `Spot` is measured.
    pub fn site(&self) -> &Site {
        &self.site
    }

    /// Where the Platoon Leader is on the map.
    pub fn leader_place(&self) -> Place {
        self.leader_at().within_the_map().into()
    }

    fn leader_at(&self) -> Point {
        self.site.point(self.war.battle().leader().spot)
    }

    /// Where the Order that counts wants the platoon.
    pub fn ordered_to(&self) -> Place {
        self.belongs_at().into()
    }

    /// Where the platoon is on its way to, if the player has chosen a place on the map.
    pub fn marches_to(&self) -> Option<Place> {
        self.way.first().map(|end| (*end).into())
    }

    /// The trees around the platoon, as they are drawn.
    pub fn trees(&self) -> Vec<Tree> {
        let sites: Vec<Site> = self.strongpoints.iter().map(|(site, _)| *site).collect();
        trees_around(self.site.line(), SHOWS_TREES_WITHIN, &sites, TREES)
    }

    /// The strongpoint closest to the platoon, if one can be seen from here, with what is left of it.
    pub fn strongpoint(&self) -> Option<(&Site, &Works)> {
        if self.site.is_built {
            return Some((&self.site, self.war.battle().works()));
        }
        let here = self.site.line();
        let away = |site: &Site| site.line().distance(here);
        let all = self.strongpoints.iter();
        let nearest = all.min_by(|a, b| away(&a.0).total_cmp(&away(&b.0)))?;
        (away(&nearest.0) <= SHOWS_TREES_WITHIN * 1.5).then_some((&nearest.0, &nearest.1))
    }

    pub fn command(&mut self, command: Command) {
        match command {
            Command::March(place) => self.marches(place.into()),
            Command::Walk(way) if way == Spot::new(0.0, 0.0) && !self.way.is_empty() => {}
            Command::Walk(_) => {
                self.way.clear();
                self.war.command(command);
            }
            _ => self.war.command(command),
        }
    }

    fn marches(&mut self, to: Point) {
        let battle = self.war.battle();
        if battle.is_attacked() || battle.leader().fallen || self.war.ending().is_some() {
            return;
        }
        let from = self.leader_at().within_the_map();
        let way = Terrain::summa().route(from, to.within_the_map(), Mover::Skis);
        self.way = way.expect("skiers can go anywhere");
        self.way.reverse();
        for squad in 0..self.war.battle().squads() {
            self.war.command(Command::CallSquad(squad));
        }
    }

    /// Who has won the battle for the sector, once it is over.
    pub fn winner(&self) -> Option<Side> {
        self.sector.winner()
    }

    /// Whether the player leads the platoon. Otherwise they command the sector.
    pub fn is_led(&self) -> bool {
        self.is_led
    }

    pub fn command_sector(&mut self, command: SectorCommand) {
        if !self.is_led {
            self.sector.command(command);
        }
    }

    /// Whether the player can take over the other Post now. A Platoon Leader who has fallen or lost
    /// their platoon can't lead it before tomorrow.
    pub fn can_switch(&self) -> bool {
        let is_underway = !self.sector.is_day_over() && self.sector.winner().is_none();
        is_underway && (self.is_led || self.war.ending().is_none())
    }

    /// The player takes over the other Post, and the AI the one they leave. Everything else goes on.
    pub fn switch(&mut self) {
        assert!(self.can_switch(), "there is a day to go on with");
        if self.is_led {
            self.leaves_the_platoon();
        } else {
            self.general.takes_over(&self.sector);
            self.takes_the_platoon();
        }
    }

    fn leaves_the_platoon(&mut self) {
        if self.war.ending().is_none() {
            self.tell_the_sector();
            self.sector.takes_over(self.platoon);
        }
        self.is_met = false;
        self.way.clear();
        self.war.is_on_the_way(None);
        self.is_led = false;
    }

    /// Leads the platoon from wherever the AI has got to with it, or the strongest one if too few of it
    /// are left.
    fn takes_the_platoon(&mut self) {
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.platoon = self.sector.strongest_platoon();
        }
        let platoon = self.sector.platoon(self.platoon);
        let (at, men, morale) = (platoon.at, platoon.everyone(), platoon.morale);
        self.sector.take_by_hand(self.platoon, at);
        let usual = usual_morale(self.war.relations(), &self.sector);
        self.war.is_led_again(men, morale, usual);
        self.at = at;
        // Its company passes on where it wants the platoon now, if that has changed.
        self.post = self.belongs_at();
        let ground = self.ground_at(at);
        self.goes_to(ground);
        self.war.forms_up();
        (self.is_led, self.is_met) = (true, false);
        self.out_of_sight_until = 0;
    }

    /// The strongpoint here, or the country if there is none.
    fn ground_at(&mut self, at: Point) -> Site {
        let near = |site: &Site| site.line().distance(at) <= TAKES_UP_WITHIN;
        let mut strongpoints = self.strongpoints.iter().map(|(site, _)| *site);
        if let Some(site) = strongpoints.find(near) {
            site
        } else if Terrain::is_entrenched(at) {
            let site = Site::strongpoint(at);
            self.strongpoints.push((site, Works::new()));
            site
        } else {
            Site::in_the_country(at, SOUTH)
        }
    }

    /// Moves everything on by one step. Returns whatever needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        if !self.is_led {
            return self.step_without_the_player();
        }
        if self.war.ending().is_some() {
            return Vec::new();
        }
        self.step_the_sector();
        let mut alerts = Vec::new();
        self.goes_along(&mut alerts);
        alerts.extend(self.war.step());
        self.men_arrive(&alerts);
        if let Some(parted) = self.war.parted() {
            self.parts_from_them(parted, &mut alerts);
        }
        if self.war.ending().is_some() {
            self.tell_the_sector();
            // At midnight, a platoon that hasn't been broken through goes on where it is.
            if !self.sector.is_day_over() || self.war.battle().is_broken_through() {
                self.sector.loses_by_hand(self.platoon);
                self.war.loses_its_line();
            }
        } else if self.sector.winner().is_some() {
            self.war.is_over();
            alerts.push(Alert::BattleOver);
        } else if self.sector.steps().is_multiple_of(UnitBattle::PIECE) {
            self.tell_the_sector();
            self.meets_soviets(&mut alerts);
            self.follows_orders();
        }
        alerts
    }

    /// The player commands the sector, and what happens to the platoon is for the AI to deal with.
    fn step_without_the_player(&mut self) -> Vec<Alert> {
        if self.sector.is_day_over() {
            return Vec::new();
        }
        let alerts = self.sector.step();
        let news = self.war.goes_on_without_the_player();
        self.men_arrive(&news);
        alerts
    }

    /// The sector counts whoever has come to the platoon.
    fn men_arrive(&mut self, alerts: &[Alert]) {
        if alerts.contains(&Alert::ReserveArrived) {
            let came = self.war.reserve_came();
            self.sector.reserve_joins(self.platoon, came);
        }
        if alerts.contains(&Alert::RadioManArrived) {
            self.sector.reserve_joins(self.platoon, 1);
        }
    }

    fn step_the_sector(&mut self) {
        if self.sector.step().contains(&Alert::ReportArrived) {
            self.general.reads(&mut self.sector);
        }
    }

    /// The sector knows where the platoon is, and how many are left on both sides.
    fn tell_the_sector(&mut self) {
        let battle = self.war.battle();
        let holds_a_strongpoint = self.site.is_built && battle.anyone_holds();
        self.at = if holds_a_strongpoint {
            self.site.line()
        } else {
            self.site.point(battle.middle()).within_the_map()
        };
        let soviets = self.is_met.then(|| battle.wave_left());
        self.sector
            .goes_by_hand(self.platoon, (battle, self.at), soviets);
        let is_out_of_sight = self.sector.steps() < self.out_of_sight_until;
        self.sector.hides_by_hand(self.platoon, is_out_of_sight);
    }

    /// Whoever attacks the platoon in the sector comes at it here, and whoever it has come upon waits
    /// for it.
    fn meets_soviets(&mut self, alerts: &mut Vec<Alert>) {
        let encounter = self.sector.new_fight(self.platoon);
        if self.war.battle().is_attacked() {
            return;
        }
        match encounter {
            Some(met) if !self.is_met => {
                self.faces(met.at);
                if met.they_stay {
                    let away = self.at.distance(met.at);
                    let there = LINE - away.clamp(*MEETS_AT.start(), *MEETS_AT.end());
                    self.war.comes_upon(met.soviets, Spot::new(0.0, there));
                    alerts.push(Alert::SovietsAhead);
                } else {
                    self.war.is_attacked_by(met.soviets, met.barrage);
                }
                self.is_met = true;
            }
            Some(_) => {
                self.sector.wins_by_hand(self.platoon);
                self.is_met = false;
            }
            None => self.is_met = false,
        }
    }

    /// The platoon turns towards Soviets. In a strongpoint it stays as it is, unless they come from the
    /// side or from behind.
    fn faces(&mut self, soviets: Point) {
        let bearing = Site::bearing(self.at, soviets);
        let turn = (bearing - self.site.facing() + PI).rem_euclid(2.0 * PI) - PI;
        if !self.site.is_built || turn.abs() > FROM_THE_SIDE {
            self.goes_to(Site::in_the_country(self.at, bearing));
        }
    }

    /// The Soviets have broken through and gone on, or the platoon has got away from them.
    fn parts_from_them(&mut self, parted: Parted, alerts: &mut Vec<Alert>) {
        self.out_of_sight_until = self.sector.steps() + LOSE_SIGHT_FOR;
        self.tell_the_sector();
        let is_overrun = parted == Parted::Overrun;
        self.is_met = false;
        if !self.sector.parts_by_hand(self.platoon, is_overrun) {
            // Surrounded, they gave up.
            self.war.is_wiped_out();
            alerts.push(Alert::BattleOver);
        }
    }

    /// Without Soviets around, the platoon goes wherever its leader does, and the ground with it.
    fn goes_along(&mut self, alerts: &mut Vec<Alert>) {
        let battle = self.war.battle();
        if battle.leader().fallen || battle.is_attacked() {
            self.way.clear();
            self.war.is_on_the_way(None);
            return;
        }
        let (leader, here) = (battle.leader().spot, self.leader_at());
        if let Some(next) = self.way.last() {
            if here.distance(*next) <= 3.0 {
                self.way.pop();
            }
            let ahead = self.way.last().map_or(leader, |next| self.site.spot(*next));
            if self.way.is_empty() {
                alerts.push(Alert::PlaceReached);
            }
            let direction = Spot::new(ahead.x - leader.x, ahead.z - leader.z);
            self.war.command(Command::Walk(direction));
        }
        let is_on_the_way = !self.site.is_built || !self.way.is_empty();
        let ground = Terrain::summa().ground(here.within_the_map());
        let pace = ground.pace(Mover::Skis).filter(|_| is_on_the_way);
        self.war.is_on_the_way(pace.map(crate::battle::pace));
        let is_off = if self.site.is_built {
            leader.x.abs() > LEAVES_A_STRONGPOINT || leader.z.abs() > LEAVES_A_STRONGPOINT
        } else {
            leader.distance(Spot::new(0.0, LINE)) > MOVES_ON_AFTER
        };
        if is_off && here.within_the_map() == here {
            let close =
                |site: &Site| *site != self.site && site.line().distance(here) <= TAKES_UP_WITHIN;
            let mut strongpoints = self.strongpoints.iter().map(|(site, _)| *site);
            let to = strongpoints.find(close);
            self.goes_to(to.unwrap_or(Site::in_the_country(here, self.site.facing())));
        }
    }

    /// The platoon stays where it is, and the ground around it becomes this one.
    fn goes_to(&mut self, to: Site) {
        // It may be the same strongpoint, which stays as damaged as it is.
        self.leaves_works(self.war.battle().works().clone());
        let works = if to.is_built {
            let mut all = self.strongpoints.iter();
            let its_works = all.find(|(site, _)| *site == to).map(|(_, works)| works);
            its_works.expect("it is one of them").clone()
        } else {
            Works::none_at(to)
        };
        self.war.is_measured_from(&self.site, &to, works);
        self.site = to;
        let metres = to.line().distance(Terrain::HEADQUARTERS.into()) as u32;
        let is_home = to.is_built && to.line().distance(self.home) < 1.0;
        self.war
            .is_away_from_its_wire((!is_home).then_some(metres.max(100)));
    }

    fn leaves_works(&mut self, works: Works) {
        let mut all = self.strongpoints.iter_mut();
        if let Some(its) = all.find(|(site, _)| *site == self.site) {
            its.1 = works;
        }
    }

    /// Where the Order that counts wants the platoon to be.
    fn belongs_at(&self) -> Point {
        match self.war.dispatches().order(self.war.steps()).task {
            Task::Defend(place) | Task::Attack(place) | Task::WithdrawTo(place) => place.into(),
            _ => self.home,
        }
    }

    /// The company passes on where the Branch General wants the platoon.
    fn follows_orders(&mut self) {
        let (unit, index) = self.platoon;
        let company = &self.sector.units()[unit];
        let post = company.post(index);
        if post.distance(self.post) > ELSEWHERE {
            self.post = post;
            self.war.is_sent(company.task_of(index), PASSED_ON);
        }
        let now = self.war.steps();
        let written_at = self.war.dispatches().order(now).written_at;
        let there = self.belongs_at();
        let is_there = there.distance(self.at) <= AT_A_PLACE;
        if self.follows != Some(written_at) {
            self.follows = Some(written_at);
            if !is_there {
                let way = Terrain::summa().route(self.at, there, Mover::Skis);
                let way = way.expect("skiers can go anywhere");
                let takes = steps_in(seconds_for(self.at, &way) as u64);
                self.war.has_time_until(now + 2 * takes + TIME_TO_SET_OUT);
            }
        }
        self.war.is_at_its_post(is_there);
    }

    /// Goes on at midnight, wherever the platoon is by then. Returns whether it did, which it doesn't
    /// before the player's day is over or once a side has won.
    pub fn next_day(&mut self) -> bool {
        if !self.is_led {
            return self.next_day_of_the_general();
        }
        let Some(relations) = self.war.relations_tomorrow() else {
            return false;
        };
        while !self.sector.is_day_over() {
            self.step_the_sector();
        }
        if !self.sector.next_day() {
            return false;
        }
        self.general.plan_the_day(&mut self.sector);
        self.follows = None;
        let stays = self.sector.platoon(self.platoon).by_hand;
        if stays && self.sector.platoon(self.platoon).men() >= ENOUGH_TO_LEAD {
            let men = self.sector.platoon(self.platoon).men();
            let usual = usual_morale(&relations, &self.sector);
            self.war.goes_on(men, usual, relations);
        } else {
            self.takes_up_a_line(relations);
        }
        true
    }

    /// The platoon goes on wherever the AI has got to with it. Whoever fell today is followed by a
    /// Replacement.
    fn next_day_of_the_general(&mut self) -> bool {
        if !self.sector.next_day() {
            return false;
        }
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.platoon = self.sector.strongest_platoon();
        }
        let relations = self.war.relations_tomorrow();
        let relations = relations.unwrap_or_else(|| *self.war.relations());
        let men = self.sector.platoon(self.platoon).everyone();
        let usual = usual_morale(&relations, &self.sector);
        self.war.goes_on(men, usual, relations);
        self.follows = None;
        true
    }

    fn takes_up_a_line(&mut self, relations: Relations) {
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.sector.let_go(self.platoon);
            self.platoon = self.sector.strongest_platoon();
        }
        let (unit, index) = self.platoon;
        let own = self.sector.units()[unit].post(index);
        let lines = std::iter::once(own).chain(BEHIND.map(Point::from));
        let is_free = |at: &Point| !self.sector.soviets_within(TOO_CLOSE, *at);
        self.at = lines
            .into_iter()
            .find(is_free)
            .unwrap_or(Terrain::HEADQUARTERS.into());
        self.sector.take_by_hand(self.platoon, self.at);
        let men = self.sector.platoon(self.platoon).men();
        let morale = (
            self.sector.platoon(self.platoon).morale,
            usual_morale(&relations, &self.sector),
        );
        let left = self.war.battle().works().clone();
        self.leaves_works(left);
        self.war = War::in_the_sector(
            self.random.next_u64(),
            self.sector.steps(),
            men,
            morale,
            relations,
            self.war.leader_experience_tomorrow(),
        );
        self.is_met = false;
        self.settles_at(self.at);
    }

    /// The platoon has its line here from now on.
    fn settles_at(&mut self, at: Point) {
        let site = Site::strongpoint(at);
        self.strongpoints
            .retain(|(other, _)| *other == site || other.line().distance(at) > AT_A_PLACE);
        if self.strongpoints.iter().all(|(other, _)| *other != site) {
            self.strongpoints.push((site, Works::new()));
        }
        self.home = at;
        let (unit, index) = self.platoon;
        self.post = self.sector.units()[unit].post(index);
        self.way.clear();
        self.follows = None;
        // The battle there has begun with works as good as new.
        self.site = Site::in_the_country(at, SOUTH);
        self.goes_to(site);
    }
}

/// What the player's men go back to in quiet hours. They trust the player more or less.
fn usual_morale(relations: &Relations, sector: &Sector) -> Morale {
    Morale::usual(relations.trust, sector.supply()).led_by(sector.general_mastery())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platoon::Attackers;

    #[test]
    fn a_leader_goes_on_with_what_is_left_of_the_platoon() {
        let mut front = Front::new(1);
        front.is_met = true;
        front.at = Point::from(crate::Terrain::HEADQUARTERS);
        front.sector.let_go(PLATOON);
        front.takes_up_a_line(Relations::new(1));
        assert_eq!(front.platoon, PLATOON);
        let platoon = front.sector.platoon(PLATOON);
        assert!(platoon.by_hand && !front.is_met);
        assert_eq!(platoon.at, front.sector.units()[1].post(2));
        assert_eq!(front.at, platoon.at);
        assert_eq!(front.war.battle().alive(), platoon.men());
    }

    #[test]
    fn a_replacement_leads_another_platoon_once_the_own_one_is_lost() {
        let mut front = Front::new(1);
        let mut battle = front.war.battle().clone();
        battle.fighters.truncate(ENOUGH_TO_LEAD - 1);
        front
            .sector
            .goes_by_hand(PLATOON, (&battle, front.at), None);
        front.takes_up_a_line(Relations::new(1));
        assert_ne!(front.platoon, PLATOON);
        assert!(front.sector.platoon(front.platoon).by_hand);
        assert!(!front.sector.platoon(PLATOON).by_hand);
    }

    #[test]
    fn a_lost_attack_teaches_the_leader_too() {
        let mut lost = 0;
        for seed in 0..24 {
            let mut front = Front::new(seed);
            front.war.loses_its_line();
            assert_eq!(front.war.leader_experience_tomorrow(), 0.0);
            front.war.is_attacked_by(Attackers::new(80, 5), false);
            let mut alerts = Vec::new();
            while alerts.is_empty() && front.war.ending().is_none() {
                alerts = front.step();
                alerts.retain(|alert| [Alert::Overrun, Alert::GotAway].contains(alert));
            }
            if !alerts.is_empty() {
                lost += 1;
                assert!(front.war.leader_experience_tomorrow() > 0.12);
            }
        }
        assert!(lost > 2, "{lost}");
    }

    #[test]
    fn whoever_the_platoon_has_killed_stays_dead_when_its_leader_leaves_a_fight() {
        let mut fights = 0;
        for seed in 0..6 {
            let mut front = Front::new(seed);
            while front.war.ending().is_none() {
                front.step();
                let fight = front.sector.platoon(PLATOON).fight.as_ref();
                let Some(fight) = fight.filter(|_| front.is_met && front.can_switch()) else {
                    continue;
                };
                let known = fight.soviets_left().0;
                let left = front.war.battle().wave_left().0;
                if left < known {
                    let lost = front.sector.soviet_losses();
                    front.switch();
                    assert!(
                        front.sector.soviet_losses() >= lost + known - left,
                        "{seed}"
                    );
                    fights += 1;
                    break;
                }
            }
        }
        assert!(fights > 2, "{fights}");
    }

    #[test]
    fn a_strongpoint_stays_damaged_when_its_leader_leaves_and_comes_back() {
        let mut front = Front::new(1);
        let mut damaged = Works::new();
        damaged.bunkers_mut()[0].destroyed = true;
        let site = front.site;
        front.war.is_measured_from(&site, &site, damaged.clone());
        front.switch();
        front.switch();
        assert_eq!(front.war.battle().works(), &damaged);
    }

    #[test]
    fn a_leader_who_comes_back_is_sent_where_the_company_went_meanwhile() {
        let mut front = Front::new(5);
        front.step();
        front.switch();
        let to = Place {
            east: 2_900,
            north: 3_600,
        };
        let task = Task::Defend(to);
        front.command_sector(SectorCommand::Order { unit: 1, task });
        for _ in 0..steps_in(4 * 60 * 60) {
            front.step();
        }
        front.switch();
        let company = &front.sector.units()[PLATOON.0];
        let post = company.post(PLATOON.1);
        assert!(post.distance(front.home) > ELSEWHERE);
        for _ in 0..steps_in(60 * 60) {
            front.step();
        }
        assert!(Point::from(front.ordered_to()).distance(post) <= ELSEWHERE);
    }
}
