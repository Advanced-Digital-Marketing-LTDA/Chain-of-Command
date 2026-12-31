use serde::{Deserialize, Serialize};

use crate::dispatches::STAFF_TAKES;
use crate::jobs::Craft;
use crate::war::steps_in;
use crate::{Battlefield, SeededRandom, Spot, War};

/// How fast a runner gets through snowy woods, in metres each second.
const RUNNER_PACE: u32 = 2;
/// The telephone wire runs from the platoon to the rear along this line.
const WIRE_X: f32 = -12.0;
const WIRE_STARTS: f32 = 33.0;
/// A shell this close to the wire cuts it.
const SHELL_CUTS_WITHIN: f32 = 6.0;
const REPAIR_TAKES: u64 = steps_in(5 * 60);
/// A radio breaks by itself at some point in this time, so about one in four fails during the day.
pub(crate) const RADIO_LASTS_UP_TO: u64 = steps_in(4 * 24 * 60 * 60);
/// Whoever still has no radio after a Runner went to ask for one sends another after this long.
const ASKS_AGAIN_AFTER: u64 = steps_in(3 * 60 * 60);

/// Chance that whatever kills a radio man breaks his radio too.
pub(crate) const RADIO_IS_HIT_TOO: f32 = 0.5;

/// What carries a message between the platoon and Headquarters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Carrier {
    Telephone,
    Radio,
    Runner,
}

/// What Headquarters has to send before a radio works again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadioHelp {
    Radio,
    RadioMan,
    Both,
}

impl RadioHelp {
    pub(crate) fn for_the_lack_of(radio: bool, radio_man: bool) -> Option<Self> {
        match (radio, radio_man) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Radio),
            (false, true) => Some(Self::RadioMan),
            (false, false) => None,
        }
    }

    pub fn brings_a_radio(self) -> bool {
        self != Self::RadioMan
    }

    pub fn brings_a_man(self) -> bool {
        self != Self::Radio
    }
}

/// What a platoon or company has last asked Headquarters for to get its radio working.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RadioRequest(Option<Asked>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Asked {
    help: RadioHelp,
    at: u64,
    by_runner: bool,
}

impl RadioRequest {
    /// Whether it is time to ask for what is missing now. Headquarters has heard whatever went by
    /// telephone, but a Runner may never have got there.
    pub fn is_due(&mut self, missing: Option<RadioHelp>, carrier: Carrier, now: u64) -> bool {
        let Some(help) = missing else {
            self.0 = None;
            return false;
        };
        let is_known = self.0.is_some_and(|asked| {
            asked.help == help && !(asked.by_runner && now >= asked.at + ASKS_AGAIN_AFTER)
        });
        if !is_known {
            self.0 = Some(Asked {
                help,
                at: now,
                by_runner: carrier == Carrier::Runner,
            });
        }
        !is_known
    }
}

/// The radio of a group of Soviets, the man who carries it, and what is on the way to replace them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GroupRadio {
    /// When it breaks by itself. Nothing yet for a group that hasn't used it.
    breaks_at: Option<u64>,
    has_a_man: bool,
    help_comes_at: Option<u64>,
    /// How many men the group had when this was last looked at.
    men: usize,
}

impl GroupRadio {
    pub fn new(men: usize) -> Self {
        Self {
            breaks_at: None,
            has_a_man: true,
            help_comes_at: None,
            men,
        }
    }

    /// Those who join didn't fall before.
    pub fn is_joined_by(&mut self, men: usize) {
        self.men += men;
    }

    pub fn works(&self, now: u64) -> bool {
        self.has_a_man && self.breaks_at.is_none_or(|at| now < at)
    }

    /// The radio man falls as easily as anyone. A runner then goes to the base to ask for what is
    /// missing, and it takes as long to bring it back.
    pub fn is_looked_after(
        &mut self,
        men: usize,
        metres_to_the_base: f32,
        now: u64,
        random: &mut SeededRandom,
    ) {
        let breaks_at = self
            .breaks_at
            .get_or_insert_with(|| now + random.pick(1..=RADIO_LASTS_UP_TO));
        let fallen = self.men.saturating_sub(men) as f32 / self.men.max(1) as f32;
        self.men = men;
        if self.has_a_man && random.chance(fallen) {
            self.has_a_man = false;
            if random.chance(RADIO_IS_HIT_TOO) {
                *breaks_at = now.min(*breaks_at);
            }
        }
        if self.help_comes_at.is_some_and(|at| now >= at) {
            *self = Self::new(men);
        } else if !self.works(now) && self.help_comes_at.is_none() {
            let there_and_back = 2 * runner_takes(metres_to_the_base);
            self.help_comes_at = Some(now + there_and_back + random.pick(STAFF_TAKES));
        }
    }
}

/// How long a runner takes for this many metres, in steps.
pub(crate) fn runner_takes(metres: f32) -> u64 {
    let way = Location {
        has_wires: false,
        metres_to_headquarters: metres as u32,
    };
    way.trip()
}

/// What a platoon finds where it is stationed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub has_wires: bool,
    pub metres_to_headquarters: u32,
}

impl Location {
    pub const SUMMA: Self = Self {
        has_wires: true,
        metres_to_headquarters: 3_600,
    };

    /// How long a runner takes to reach Headquarters, in steps.
    pub fn trip(&self) -> u64 {
        u64::from(self.metres_to_headquarters / RUNNER_PACE * War::STEPS_PER_SECOND)
    }

    /// When a runner who hasn't come back is presumed dead, in steps after he left.
    pub fn runner_overdue(&self) -> u64 {
        2 * self.trip()
    }
}

/// The telephone wire and the radio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Links {
    pub location: Location,
    pub cut_at: Option<Spot>,
    repaired_for: u64,
    radio_breaks_at: u64,
}

impl Links {
    pub fn new(location: Location, random: &mut SeededRandom) -> Self {
        Self {
            location,
            cut_at: None,
            repaired_for: 0,
            radio_breaks_at: random.pick(1..=RADIO_LASTS_UP_TO),
        }
    }

    /// The platoon has gone this far from Headquarters. The only wire is the one it left.
    pub fn go_elsewhere(&mut self, metres_to_headquarters: u32) {
        self.location = Location {
            has_wires: false,
            metres_to_headquarters,
        };
    }

    pub fn carrier(&self, now: u64, radio_man_stands: bool) -> Carrier {
        if self.location.has_wires && self.cut_at.is_none() {
            Carrier::Telephone
        } else if self.radio_works(now, radio_man_stands) {
            Carrier::Radio
        } else {
            Carrier::Runner
        }
    }

    pub fn gets_a_radio(&mut self, now: u64, random: &mut SeededRandom) {
        self.radio_breaks_at = now + random.pick(1..=RADIO_LASTS_UP_TO);
    }

    pub fn radio_is_hit(&mut self, now: u64) {
        self.radio_breaks_at = self.radio_breaks_at.min(now);
    }

    pub fn radio_help(&self, now: u64, radio_man_stands: bool) -> Option<RadioHelp> {
        RadioHelp::for_the_lack_of(now >= self.radio_breaks_at, !radio_man_stands)
    }

    pub fn radio_works(&self, now: u64, radio_man_stands: bool) -> bool {
        radio_man_stands && now < self.radio_breaks_at
    }

    /// Returns whether this shell cut a wire that was whole.
    pub fn shell_lands(&mut self, spot: Spot) -> bool {
        let hits = (spot.x - WIRE_X).abs() <= SHELL_CUTS_WITHIN && spot.z >= WIRE_STARTS;
        if !hits || !self.location.has_wires || self.cut_at.is_some() {
            return false;
        }
        self.cut_at = Some(Spot::new(WIRE_X, spot.z.min(wire_ends())));
        self.repaired_for = 0;
        true
    }

    /// One more step of work on the cut. Returns whether the wire is whole again.
    pub fn repair(&mut self, by: Craft) -> bool {
        self.repaired_for += 1;
        let done = self.repaired_for >= by.takes(REPAIR_TAKES);
        if done {
            self.cut_at = None;
        }
        done
    }
}

/// Where the wire runs, from the platoon to the edge of the Battlefield.
pub fn wire() -> [Spot; 2] {
    [
        Spot::new(WIRE_X, WIRE_STARTS),
        Spot::new(WIRE_X, wire_ends()),
    ]
}

/// As far back as anyone on the Battlefield can walk.
fn wire_ends() -> f32 {
    Battlefield::SIDE / 2.0 - 3.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_000;

    #[test]
    fn a_group_that_loses_its_radio_man_gets_another_after_a_runner_has_asked_for_him() {
        let random = &mut SeededRandom::new(1);
        let mut radio = GroupRadio::new(50);
        radio.is_looked_after(50, 1_000.0, NOW, random);
        assert!(radio.works(NOW));
        // Everyone fell, so he did too.
        radio.is_looked_after(0, 1_000.0, NOW, random);
        assert!(!radio.works(NOW));
        let way = 2 * runner_takes(1_000.0);
        assert_eq!(way, steps_in(1_000));
        radio.is_looked_after(0, 1_000.0, NOW + way, random);
        assert!(!radio.works(NOW + way));
        let latest = NOW + way + STAFF_TAKES.end();
        radio.is_looked_after(0, 1_000.0, latest, random);
        assert!(radio.works(latest));
    }

    #[test]
    fn the_radio_of_a_group_breaks_by_itself_within_four_days() {
        let random = &mut SeededRandom::new(2);
        let works_after = |time: u64, random: &mut SeededRandom| {
            let mut radio = GroupRadio::new(50);
            radio.is_looked_after(50, 1_000.0, 0, random);
            radio.works(time)
        };
        let day = RADIO_LASTS_UP_TO / 4;
        let left = (0..400).filter(|_| works_after(day, random)).count();
        assert!((260..340).contains(&left), "{left}");
        assert!((0..50).all(|_| !works_after(RADIO_LASTS_UP_TO, random)));
    }
}
