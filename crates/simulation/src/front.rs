use serde::{Deserialize, Serialize};

use crate::morale::Morale;
use crate::terrain::Point;
use crate::{
    Alert, Command, General, Place, Relations, Sector, SeededRandom, Side, UnitBattle, War,
};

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
    /// Whether the platoon fights the group that attacks it in the sector.
    is_met: bool,
}

impl Front {
    pub fn new(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut sector = Sector::new(random.next_u64());
        let general = General::new(&mut sector);
        let at = sector.platoon(PLATOON).at;
        sector.take_by_hand(PLATOON, at);
        let relations = Relations::new(random.next_u64());
        let platoon = sector.platoon(PLATOON);
        let morale = (platoon.morale, usual_morale(&relations, &sector));
        let war = War::in_the_sector(random.next_u64(), 0, platoon.men(), morale, relations, 0.0);
        Self {
            random,
            war,
            sector,
            general,
            platoon: PLATOON,
            at,
            is_met: false,
        }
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

    pub fn command(&mut self, command: Command) {
        self.war.command(command);
    }

    /// Who has won the battle for the sector, once it is over.
    pub fn winner(&self) -> Option<Side> {
        self.sector.winner()
    }

    /// Moves everything on by one step. Returns whatever needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        if self.war.ending().is_some() {
            return Vec::new();
        }
        self.step_the_sector();
        let mut alerts = self.war.step();
        if alerts.contains(&Alert::ReserveArrived) {
            self.sector
                .reserve_joins(self.platoon, self.war.reserve_came());
        }
        if alerts.contains(&Alert::RadioManArrived) {
            self.sector.reserve_joins(self.platoon, 1);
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
            self.meet_attackers();
        }
        alerts
    }

    fn step_the_sector(&mut self) {
        if self.sector.step().contains(&Alert::ReportArrived) {
            self.general.reads(&mut self.sector);
        }
    }

    /// The sector knows how many are left on both sides.
    fn tell_the_sector(&mut self) {
        let battle = self.war.battle();
        let soviets = self.is_met.then(|| battle.wave_left());
        self.sector.goes_by_hand(self.platoon, battle, soviets);
    }

    /// Whoever attacks the platoon in the sector comes out of the trees here.
    fn meet_attackers(&mut self) {
        let attack = self.sector.new_attack(self.platoon);
        if self.war.battle().is_attacked() {
            return;
        }
        match attack {
            Some((attackers, barrage)) if !self.is_met => {
                self.war.is_attacked_by(attackers, barrage);
                self.is_met = true;
            }
            Some(_) => {
                self.sector.wins_by_hand(self.platoon);
                self.is_met = false;
            }
            None => self.is_met = false,
        }
    }

    /// Goes on at midnight, wherever the platoon is by then. Returns whether it did, which it doesn't
    /// before the player's day is over or once a side has won.
    pub fn next_day(&mut self) -> bool {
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
            .unwrap_or(crate::Terrain::HEADQUARTERS.into());
        self.sector.take_by_hand(self.platoon, self.at);
        let men = self.sector.platoon(self.platoon).men();
        let morale = (
            self.sector.platoon(self.platoon).morale,
            usual_morale(&relations, &self.sector),
        );
        self.war = War::in_the_sector(
            self.random.next_u64(),
            self.sector.steps(),
            men,
            morale,
            relations,
            self.war.leader_experience_tomorrow(),
        );
        self.is_met = false;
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
    use crate::war::HOUR;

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
        front.sector.goes_by_hand(PLATOON, &battle, None);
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
            while front.war.ending().is_none() && front.war.steps() < 2 * HOUR {
                front.step();
            }
            let battle = front.war.battle();
            if battle.is_broken_through() && !battle.leader().fallen {
                lost += 1;
                assert!(front.war.leader_experience_tomorrow() > 0.12);
            }
        }
        assert!(lost > 2, "{lost}");
    }
}
