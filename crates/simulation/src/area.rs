//! A division's Sector moves with its men. Once most of its companies are closer to another line than to the
//! one that the division holds, that line is its front: its posts, its Headquarters, its telephones and what
//! the Soviets go for next are there from then on.

use crate::front::Front;
use crate::sector::{PART_OF_A_TRENCH, Sector};
use crate::setting::Land;
use crate::terrain::Point;
use crate::trace::{Thing, What, Who};
use crate::unit::Unit;
use crate::war::steps_in;
use crate::{Side, Site, Works};

/// How often the Staff looks where everyone is.
const LOOKS_EVERY: u64 = steps_in(10 * 60);

impl Land {
    /// How far it is from here to the nearest part of the line, in metres.
    pub(crate) fn away_from_the_line(self, at: Point) -> f32 {
        Point::from(self.front.parts[self.part_at(at)]).distance(at)
    }
}

/// The line that most of these men are closest to, or the one they hold as long as no other has most of
/// them.
fn line_of(held: Land, men: &[Point]) -> Land {
    let lines = held.lines();
    let nearest = |at: &Point| {
        let away = |land: &Land| land.away_from_the_line(*at);
        let by_distance = |a: &Land, b: &Land| away(a).total_cmp(&away(b));
        lines.iter().copied().min_by(by_distance)
    };
    let nearest: Vec<Land> = men.iter().filter_map(nearest).collect();
    let has_most = |land: &Land| {
        let there = nearest.iter().filter(|it| *it == land).count();
        2 * there > men.len()
    };
    lines.into_iter().find(has_most).unwrap_or(held)
}

impl Sector {
    /// Where the companies are that hold the line. Those who cover it are ahead of everyone else.
    fn companies_of_the_line(&self) -> Vec<Point> {
        let companies = self.units.iter();
        let there = companies.filter(|unit| !unit.is_covering() && unit.standing() > 0);
        there.map(Unit::command_post).collect()
    }

    /// The Sector goes where its men have gone, and the guns follow them.
    pub(crate) fn goes_with_its_men(&mut self) {
        if !self.steps.is_multiple_of(LOOKS_EVERY) || !self.land.ground.is_isthmus {
            return;
        }
        let land = line_of(self.land, &self.companies_of_the_line());
        if land != self.land {
            self.moves_to(land);
        }
        self.tank_guns_follow();
    }

    fn moves_to(&mut self, land: Land) {
        self.land = land;
        for unit in &mut self.units {
            unit.moves_to(land);
        }
        for company in &mut self.tank_companies {
            company.dispatches.moves_to(land);
        }
        self.army.moves_to(land);
        self.holders.moves_to(land);
        self.known_holders.moves_to(land);
        // New wires are laid from the new Headquarters.
        self.cut_wires = vec![None; land.ground.telephones.len()];
        for wire in 0..self.cut_wires.len() {
            self.trace.is_over(Thing::Wire(wire));
        }
        self.morning.majors = self.holders.majors_of(Side::Finns);
        let companies = (0..self.units.len()).map(|unit| Thing::Post(Who::Company(unit)));
        let because = self.trace.why_all(companies);
        self.happens(Who::General, What::MovesTheFront(land.line()), because);
    }

    /// Every gun that isn't in the line is drawn to a free place there, first to those by the roads. One whose
    /// platoon fights stays with it.
    fn tank_guns_follow(&mut self) {
        let is_near = |a: Point, b: Point| a.distance(b) < PART_OF_A_TRENCH;
        let posts = self.land.finns.posts.iter();
        let posts = posts.map(|post| self.land.ground.positions(*post)[0]);
        let mut places = self.land.ground.by_the_main_roads();
        places.extend(posts);
        let is_needed = |at: Point| {
            let mut there = self.units.iter().flat_map(Unit::platoons);
            there.any(|it| (it.is_fighting() || it.by_hand) && is_near(it.at, at))
        };
        let moves = |at: Point| {
            let away = self.land.away_from_the_line(at);
            let lines = self.land.lines().into_iter();
            let is_closer = |other: Land| other.away_from_the_line(at) < away;
            lines.map(is_closer).any(|it| it) && !is_needed(at)
        };
        let guns = self.tank_guns.iter().enumerate();
        let left = guns.filter(|(_, (at, gun))| !gun.lost && moves(*at));
        let left: Vec<usize> = left.map(|(index, _)| index).collect();
        for gun in left {
            let taken = |at: &Point| self.tank_guns.iter().any(|(gun, _)| is_near(*gun, *at));
            let free = places.iter().find(|at| !taken(at));
            self.tank_guns[gun].0 = *free.expect("a line has more posts than guns");
        }
    }
}

impl Front {
    /// The player's platoon gets its Orders from the new Headquarters, and learns of the strongpoints there.
    pub(crate) fn goes_with_the_sector(&mut self) {
        let land = self.sector.land;
        if self.war.dispatches().land() == land {
            return;
        }
        self.war.moves_to(land);
        // Whatever the platoon hasn't been in yet is as it was built.
        for part in land.ground.own_strongpoints() {
            let site = Site::strongpoint(land, part.at);
            if self.strongpoints.iter().all(|(known, _)| *known != site) {
                self.strongpoints.push((site, Works::on(site)));
            }
        }
    }
}
