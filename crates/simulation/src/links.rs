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
    use proptest::prelude::*;

    use super::*;
    use crate::battle::EDGE;

    const FEW: u64 = 1_000_000;

    fn carrier() -> impl Strategy<Value = Carrier> {
        prop::sample::select(vec![Carrier::Telephone, Carrier::Radio, Carrier::Runner])
    }

    fn missing() -> impl Strategy<Value = Option<RadioHelp>> {
        any::<[bool; 2]>().prop_map(|[radio, man]| RadioHelp::for_the_lack_of(radio, man))
    }

    fn location() -> impl Strategy<Value = Location> {
        (any::<bool>(), 0..20_000_u32).prop_map(|(has_wires, metres_to_headquarters)| Location {
            has_wires,
            metres_to_headquarters,
        })
    }

    /// Someone who has repaired so much that he is this good at it.
    fn craft() -> impl Strategy<Value = Craft> {
        (0..60_usize).prop_map(|repairs| {
            let mut craft = Craft::NEW;
            (0..repairs).for_each(|_| craft.repairs_something());
            craft
        })
    }

    /// Whether so many of all of them are about this share, further off than chance would ever have it.
    fn is_about(many: usize, all: usize, share: f32) -> bool {
        let (all, share) = (all as f32, share.clamp(0.0, 1.0));
        let by_chance = 6.0 * (all * share * (1.0 - share)).sqrt();
        (many as f32 - all * share).abs() <= by_chance + 1.0
    }

    proptest! {
        #[test]
        fn they_ask_once_for_what_is_missing_and_again_only_after_a_runner(
            days in prop::collection::vec((missing(), carrier(), prop_oneof![
                Just(ASKS_AGAIN_AFTER), Just(ASKS_AGAIN_AFTER - 1), 0..2 * ASKS_AGAIN_AFTER,
            ]), 1..20),
        ) {
            let mut request = RadioRequest::default();
            let (mut now, mut last_asked) = (0, None);
            for (missing, carrier, passes) in days {
                now += passes;
                if missing.is_none() {
                    last_asked = None;
                }
                let is_new = last_asked.is_none_or(|(help, _, _)| Some(help) != missing);
                let may_be_lost = last_asked.is_some_and(|(_, carrier, at)| {
                    carrier == Carrier::Runner && now - at >= ASKS_AGAIN_AFTER
                });
                let asks = missing.is_some() && (is_new || may_be_lost);
                prop_assert_eq!(request.is_due(missing, carrier, now), asks);
                if asks {
                    last_asked = missing.map(|help| (help, carrier, now));
                }
                prop_assert!(!request.is_due(missing, carrier, now), "they have just asked");
            }
        }

        #[test]
        fn headquarters_sends_what_is_missing_and_nothing_else(lacks: [bool; 2]) {
            let help = RadioHelp::for_the_lack_of(lacks[0], lacks[1]);
            let brings = help.map_or([false; 2], |it| [it.brings_a_radio(), it.brings_a_man()]);
            prop_assert_eq!(brings, lacks);
        }

        #[test]
        fn a_group_without_a_working_radio_gets_another_when_a_runner_has_been_to_the_base(
            men in 1..200_usize, joined in 0..50_usize, all_fall: bool, metres in 0..20_000_u16,
            now in 0..FEW, looks in prop::collection::vec(0..=1_000_u64, 0..5), seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let metres = f32::from(metres);
            let mut radio = GroupRadio::new(men);
            prop_assert!(radio.works(now));
            radio.is_looked_after(men, metres, now, random);
            radio.is_joined_by(joined);
            radio.is_looked_after(men + joined, metres, now, random);
            // Nobody fell, so it works until it breaks by itself.
            prop_assert!(radio.has_a_man && radio.works(now));
            let breaks_at = radio.breaks_at.expect("it is in use");
            prop_assert!((now + 1..=now + RADIO_LASTS_UP_TO).contains(&breaks_at));
            prop_assert!(radio.works(breaks_at - 1) && !radio.works(breaks_at));

            let (lost_at, left) = if all_fall { (now, 0) } else { (breaks_at, men + joined) };
            radio.is_looked_after(left, metres, lost_at, random);
            prop_assert!(!radio.works(lost_at));
            let way = 2 * runner_takes(metres);
            let earliest = lost_at + way + STAFF_TAKES.start();
            // Looking at it more often brings nothing sooner or later.
            let mut looks: Vec<u64> = looks.iter().map(|it| lost_at + (earliest - 1 - lost_at) * it / 1_000).collect();
            looks.sort_unstable();
            for at in looks.into_iter().chain([earliest - 1]) {
                radio.is_looked_after(left, metres, at, random);
                prop_assert!(!radio.works(at));
            }
            let latest = lost_at + way + STAFF_TAKES.end();
            radio.is_looked_after(left, metres, latest, random);
            prop_assert!(radio.works(latest));
        }

        #[test]
        fn the_radio_man_falls_as_easily_as_anyone(
            men in 1..100_usize, joined in 0..100_usize, percent in 0..=100_usize, seed: u64,
        ) {
            const GROUPS: usize = 2_000;
            let random = &mut SeededRandom::new(seed);
            let all = men + joined;
            let left = all - all * percent / 100;
            let groups = (0..GROUPS).filter(|_| {
                let mut radio = GroupRadio::new(men);
                radio.is_joined_by(joined);
                radio.is_looked_after(left, 0.0, 0, random);
                // Those who fell before don't fall again.
                radio.is_looked_after(left, 0.0, 0, random);
                radio.has_a_man
            });
            let kept = groups.count();
            prop_assert!(is_about(kept, GROUPS, left as f32 / all as f32), "{kept}");
        }

        #[test]
        fn a_radio_can_break_at_any_time(percent in 0..=100_u64, now in 0..FEW, seed: u64) {
            const RADIOS: usize = 2_000;
            let random = &mut SeededRandom::new(seed);
            let later = now + RADIO_LASTS_UP_TO * percent / 100;
            let mut works = [0; 3];
            for _ in 0..RADIOS {
                let mut of_a_group = GroupRadio::new(1);
                of_a_group.is_looked_after(1, 0.0, now, random);
                let mut links = Links::new(Location::SUMMA, random);
                works[0] += usize::from(of_a_group.works(later));
                works[1] += usize::from(links.radio_works(later - now, true));
                links.gets_a_radio(now, random);
                works[2] += usize::from(links.radio_works(later, true));
            }
            let share = 1.0 - percent as f32 / 100.0;
            prop_assert!(works.iter().all(|many| is_about(*many, RADIOS, share)), "{works:?}");
        }

        #[test]
        fn a_message_takes_the_first_link_that_works(
            location in location(), shell in prop::option::of(-50..50_i32), man_stands: bool,
            hit_at in prop::option::of(0..FEW), now in 0..FEW, seed: u64,
        ) {
            let random = &mut SeededRandom::new(seed);
            let mut links = Links::new(location, random);
            links.gets_a_radio(now, random);
            let lasts_until = links.radio_breaks_at;
            if let Some(at) = hit_at {
                links.radio_is_hit(at);
                // Another hit breaks nothing that is broken.
                links.radio_is_hit(at + 1);
            }
            if let Some(north) = shell {
                links.shell_lands(Spot::new(WIRE_X, WIRE_STARTS + north as f32));
            }
            let radio_works = hit_at.is_none_or(|at| now < at);
            let is_whole = location.has_wires && shell.is_none_or(|north| north < 0);
            let carrier = match (is_whole, radio_works && man_stands) {
                (true, _) => Carrier::Telephone,
                (false, true) => Carrier::Radio,
                (false, false) => Carrier::Runner,
            };
            prop_assert_eq!(links.carrier(now, man_stands), carrier);
            prop_assert_eq!(links.radio_works(now, man_stands), radio_works && man_stands);
            prop_assert!(!links.radio_works(lasts_until, man_stands));
            let help = RadioHelp::for_the_lack_of(!radio_works, !man_stands);
            prop_assert_eq!(links.radio_help(now, man_stands), help);

            links.gets_a_radio(now, random);
            prop_assert!(links.radio_works(now, true));
            // Elsewhere there is no wire.
            links.go_elsewhere(location.metres_to_headquarters + 1);
            prop_assert_eq!(links.carrier(now, true), Carrier::Radio);
            prop_assert_eq!(links.location.metres_to_headquarters, location.metres_to_headquarters + 1);
        }

        #[test]
        fn a_shell_close_to_the_wire_cuts_it_until_it_is_repaired(
            aside in prop_oneof![
                prop::sample::select(vec![-SHELL_CUTS_WITHIN, SHELL_CUTS_WITHIN]), (-2_000..2_000_i32).prop_map(|it| it as f32 / 100.0),
            ],
            north in prop_oneof![Just(0.0), (-5_000..15_000_i32).prop_map(|it| it as f32 / 100.0)],
            location in location(), craft in craft(), is_repaired_a_little: bool, seed: u64,
        ) {
            let mut links = Links::new(location, &mut SeededRandom::new(seed));
            let shell = Spot::new(WIRE_X + aside, WIRE_STARTS + north);
            let hits = location.has_wires && aside.abs() <= SHELL_CUTS_WITHIN && north >= 0.0;
            prop_assert_eq!(links.shell_lands(shell), hits);
            prop_assert_eq!(links.cut_at.is_some(), hits);
            let Some(cut_at) = links.cut_at else {
                return Ok(());
            };
            let [front, rear] = wire();
            // It reaches as far back as anyone can walk.
            prop_assert_eq!(rear.z, EDGE);
            prop_assert!(cut_at.x == front.x && (front.z..=rear.z).contains(&cut_at.z));
            prop_assert!(cut_at.z == shell.z || shell.z > rear.z && cut_at.z == rear.z);
            // The next one finds it cut already, and changes nothing.
            if is_repaired_a_little {
                links.repair(craft);
            }
            let before = links.clone();
            prop_assert!(!links.shell_lands(front));
            prop_assert_eq!(&links, &before);

            let takes = craft.takes(REPAIR_TAKES);
            for step in 1 + u64::from(is_repaired_a_little)..=takes {
                prop_assert_eq!(links.repair(craft), step == takes);
                prop_assert_eq!(links.cut_at.is_none(), step == takes);
            }
            // The next cut is as much work as the first.
            prop_assert!(links.shell_lands(shell));
            prop_assert_eq!(takes == 1, links.repair(craft));
        }

        #[test]
        fn a_runner_takes_as_long_as_the_way_is(metres in 0..20_000_u16, more in 0..20_000_u16) {
            let [takes, takes_longer] = [metres, metres.saturating_add(more)].map(|it| runner_takes(f32::from(it)));
            prop_assert!(takes <= takes_longer);
            let gets = takes as f32 / steps_in(1) as f32 * RUNNER_PACE as f32;
            prop_assert!((gets - f32::from(metres)).abs() < RUNNER_PACE as f32);
            let there = Location { has_wires: false, metres_to_headquarters: metres.into() };
            prop_assert_eq!(there.trip(), takes);
            // Until then, he may still be on his way back.
            prop_assert_eq!(there.runner_overdue(), takes + takes);
        }
    }
}
