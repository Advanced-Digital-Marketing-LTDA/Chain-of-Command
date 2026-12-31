//! The player goes over to another division. The one they leave goes on like every other Sector.

use serde::{Deserialize, Serialize};

use crate::front::{Character, ENOUGH_TO_LEAD};
use crate::day::DAY;
use crate::ranks::Held;
use crate::trace::{Thing, Who};
use crate::whole_front::Quarter;
use crate::{Front, Seat, Site, Works, battle::SQUADS};

/// What waits in a division for the player, until they come back to it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct LeftBehind {
    /// Whom the player has been there.
    characters: Vec<Character>,
    pub fell_today: Vec<Seat>,
    strongpoints: Vec<(Site, Works)>,
    held: Vec<Held>,
}

impl Front {
    /// The number of the player's division, if the whole front is played.
    pub fn division(&self) -> Option<usize> {
        self.other_sectors()?.own()
    }

    /// Whether the player can become this one in this division now. Nobody goes over in the last minute of a
    /// day.
    pub fn can_take_in(&self, division: usize, seat: Seat) -> bool {
        let Some(others) = self.other_sectors() else {
            return false;
        };
        if others.own() == Some(division) {
            return self.can_take(seat);
        }
        let is_underway = !self.sector.is_day_over() && !others.next_meeting().is_multiple_of(DAY);
        let left = self.elsewhere.get(division);
        is_underway
            && left.is_none_or(|left| !left.fell_today.contains(&seat))
            && others.look_at(division, |sector| {
                let has_men = |unit: usize, index: usize| {
                    let company = sector.units().get(unit);
                    let platoon = company.and_then(|it| it.platoons().get(index));
                    platoon.is_some_and(|platoon| platoon.everyone() >= ENOUGH_TO_LEAD)
                };
                match seat {
                    Seat::BranchGeneral => {
                        let (unit, index) = sector.strongest_platoon();
                        has_men(unit, index)
                    }
                    Seat::Platoon(unit, index) => has_men(unit, index),
                    Seat::Squad(unit, index, squad) | Seat::Soldier(unit, index, squad, _) => {
                        squad < SQUADS && has_men(unit, index)
                    }
                }
            }) == Some(true)
    }

    /// The player is this one in this division from now on. In another division, they are there within a
    /// minute of the War. If too few men are left of the platoon by then, they join the strongest one.
    pub fn take_in(&mut self, division: usize, seat: Seat) {
        assert!(self.can_take_in(division, seat), "there is someone to be");
        let Some(own) = self.division().filter(|own| *own != division) else {
            self.take(seat);
            return;
        };
        if self.is_led() {
            self.take(Seat::BranchGeneral);
        }
        self.goes_over_to(own, division);
        if seat != Seat::BranchGeneral {
            self.take(if self.can_take(seat) {
                seat
            } else {
                let (unit, index) = self.sector.strongest_platoon();
                match seat {
                    Seat::Squad(..) => Seat::Squad(unit, index, 0),
                    Seat::Soldier(..) => Seat::Soldier(unit, index, 1, 1),
                    _ => Seat::Platoon(unit, index),
                }
            });
        }
    }

    /// The Division General of one division becomes that of another one.
    fn goes_over_to(&mut self, own: usize, division: usize) {
        let mut others = self.others.take().expect("there are other divisions");
        self.sector.trace.is_over(Thing::PlayerTookOver);
        self.sector.real.clear();
        self.general.takes_over(&self.sector);
        let left = Quarter {
            sector: self.sector.clone(),
            general: self.general.clone(),
        };
        let there = others.changes_places(left, division);
        let mut elsewhere = std::mem::take(&mut self.elsewhere);
        elsewhere.resize_with(others.sectors(), LeftBehind::default);
        elsewhere[own] = LeftBehind {
            characters: std::mem::take(&mut self.characters),
            fell_today: std::mem::take(&mut self.fell_today),
            strongpoints: std::mem::take(&mut self.strongpoints),
            held: std::mem::take(&mut self.held),
        };
        let known = std::mem::take(&mut elsewhere[division]);
        let random = self.random.clone();
        let (names, log) = (self.names, self.log.take());
        *self = Self::without_names(random, there.sector, there.general, Seat::BranchGeneral);
        self.characters = known.characters;
        self.fell_today = known.fell_today;
        self.held = known.held;
        for (site, works) in known.strongpoints {
            match self.strongpoints.iter_mut().find(|(it, _)| *it == site) {
                Some((_, its)) => *its = works,
                None => self.strongpoints.push((site, works)),
            }
        }
        (self.names, self.log) = (names, log);
        self.elsewhere = elsewhere;
        self.others = Some(others);
        self.others_go_along();
        self.names_everyone();
        self.sector.player_takes_over(Who::General);
    }
}
