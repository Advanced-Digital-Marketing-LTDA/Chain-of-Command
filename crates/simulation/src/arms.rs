//! What a man carries: his weapon, his rounds and his grenades.

use serde::{Deserialize, Serialize};

use crate::SeededRandom;
use crate::battle::BOLT;
use crate::flight::NOTCH;
use crate::war::steps_in;

/// Rounds that a man carries besides those in his weapon: about one fire ration of the Finnish army for a
/// rifle, and as many magazines as one man takes along for the others.
const FOR_A_RIFLE: u32 = 55;
const FOR_AN_AUTOMATIC: u32 = 180;
const FOR_A_SUOMI: u32 = 160;
/// How long it takes to push a clip into an empty rifle, and one round into any other.
const NEW_CLIP: u64 = steps_in(5);
const ONE_BY_ONE: u64 = steps_in(3) / 2;
const NEW_MAGAZINE: u64 = steps_in(4);
const NEW_PAN: u64 = steps_in(6);
/// Grenades of the leader of a squad.
const GRENADES: u32 = 2;
/// How many Soviet squad leaders have a self-loading rifle.
const HAS_AN_SVT: f32 = 0.25;

/// The weapons that men of both sides carried at Summa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arm {
    /// The rifle of the Finnish infantry.
    M27,
    /// The Soviet rifle, which fires the same rounds.
    Mosin,
    /// The Soviet self-loading rifle.
    Svt38,
    /// The Finnish submachine gun.
    Suomi,
    /// The Finnish light machine gun.
    LahtiSaloranta,
    /// The Soviet light machine gun.
    Degtyarev,
}

/// Rounds in someone's pockets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rounds {
    /// Finnish and Soviet rifles and light machine guns share these.
    pub rifle: u32,
    pub pistol: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    pub arm: Arm,
    /// Rounds in the weapon now, and those that will be there once it is ready again.
    loaded: u32,
    loading: u32,
    pub carries: Rounds,
    pub grenades: u32,
    /// What the rear sight of his weapon is set to, in metres.
    pub sight: u32,
}

impl Arm {
    pub fn magazine(self) -> u32 {
        match self {
            Self::M27 | Self::Mosin => 5,
            Self::Svt38 => 10,
            Self::Suomi => 40,
            Self::LahtiSaloranta => 20,
            Self::Degtyarev => 47,
        }
    }

    /// Whether it goes on firing while the trigger is pulled.
    pub fn is_automatic(self) -> bool {
        self.rounds_a_minute().is_some()
    }

    fn rounds_a_minute(self) -> Option<u64> {
        match self {
            Self::M27 | Self::Mosin | Self::Svt38 => None,
            Self::Suomi => Some(850),
            Self::LahtiSaloranta => Some(500),
            Self::Degtyarev => Some(550),
        }
    }

    fn is_loaded_by_clip(self) -> bool {
        matches!(self, Self::M27 | Self::Mosin)
    }

    /// Steps until the next round can leave it, with this many left. The rate comes out right on average.
    fn next_round(self, left: u32) -> u64 {
        const TRIGGER: u64 = steps_in(1) / 2;
        const A_MINUTE: u64 = steps_in(60);
        match (self, self.rounds_a_minute()) {
            (_, Some(rate)) => {
                let after = |rounds: u32| u64::from(rounds) * A_MINUTE / rate;
                after(left + 1) - after(left)
            }
            (Self::Svt38, None) => TRIGGER,
            (_, None) => BOLT,
        }
    }

    /// How much further its shots go astray than those of a rifle, because it kicks.
    pub(crate) fn kicks(self) -> f32 {
        match self {
            Self::M27 | Self::Mosin => 1.0,
            Self::Svt38 => 1.3,
            Self::Suomi | Self::LahtiSaloranta | Self::Degtyarev => 2.5,
        }
    }

    /// How much of the time between two aimed rounds of a bolt action rifle its rounds take.
    pub(crate) fn takes(self) -> f32 {
        if self.is_loaded_by_clip() { 1.0 } else { 0.7 }
    }
}

impl Rounds {
    fn for_the(self, arm: Arm) -> u32 {
        if arm == Arm::Suomi {
            self.pistol
        } else {
            self.rifle
        }
    }

    fn of_the(&mut self, arm: Arm) -> &mut u32 {
        if arm == Arm::Suomi {
            &mut self.pistol
        } else {
            &mut self.rifle
        }
    }

    fn joins(&mut self, others: &mut Self) {
        self.rifle += std::mem::take(&mut others.rifle);
        self.pistol += std::mem::take(&mut others.pistol);
    }

    pub fn are_none(self) -> bool {
        self == Self::default()
    }
}

impl Kit {
    /// What a man with this weapon starts out with.
    pub(crate) fn with(arm: Arm) -> Self {
        let mut carries = Rounds::default();
        *carries.of_the(arm) = match arm {
            Arm::M27 | Arm::Mosin | Arm::Svt38 => FOR_A_RIFLE,
            Arm::Suomi => FOR_A_SUOMI,
            Arm::LahtiSaloranta | Arm::Degtyarev => FOR_AN_AUTOMATIC,
        };
        Self {
            arm,
            loaded: arm.magazine(),
            loading: 0,
            carries,
            grenades: 0,
            sight: NOTCH,
        }
    }

    /// What the leader of a squad has.
    pub(crate) fn of_a_leader(self) -> Self {
        Self {
            grenades: GRENADES,
            ..self
        }
    }

    /// What this man of a Finnish squad has, counted from 0. Every other squad has a Suomi in the place of
    /// its light machine gun.
    pub(crate) fn of_a_finn(squad: usize, man: usize) -> Self {
        match man {
            0 => Self::with(Arm::M27).of_a_leader(),
            1 if squad % 2 == 1 => Self::with(Arm::Suomi),
            1 => Self::with(Arm::LahtiSaloranta),
            _ => Self::with(Arm::M27),
        }
    }

    pub(crate) fn of_a_soviet(man: usize, random: &mut SeededRandom) -> Self {
        match man {
            0 if random.chance(HAS_AN_SVT) => Self::with(Arm::Svt38).of_a_leader(),
            0 => Self::with(Arm::Mosin).of_a_leader(),
            1 => Self::with(Arm::Degtyarev),
            _ => Self::with(Arm::Mosin),
        }
    }

    /// Rounds in the weapon, which is ready again at this time.
    pub(crate) fn rounds_left(&self, ready_at: u64, now: u64) -> u32 {
        self.loaded + if now >= ready_at { self.loading } else { 0 }
    }

    /// Whether rounds are being pushed in, if the weapon isn't ready before this time.
    pub fn is_loading(&self, ready_at: u64, now: u64) -> bool {
        self.loading > 0 && now < ready_at
    }

    /// Rounds in his pockets that fit his weapon.
    pub fn spare(&self) -> u32 {
        self.carries.for_the(self.arm)
    }

    /// One round leaves the weapon. Returns how long it takes until it is ready again, if the next one
    /// can follow after `aims`, or as fast as the weapon fires.
    pub(crate) fn fires(&mut self, left: u32, aims: Option<u64>) -> u64 {
        (self.loaded, self.loading) = (left - 1, 0);
        let next = aims.unwrap_or_else(|| self.arm.next_round(self.loaded));
        let loads = if self.loaded == 0 { self.loads(0) } else { 0 };
        next + loads
    }

    /// Fills the weapon up from his pockets. Returns how long that takes.
    pub(crate) fn loads(&mut self, left: u32) -> u64 {
        let spare = self.carries.of_the(self.arm);
        let rounds = (self.arm.magazine() - left).min(*spare);
        *spare -= rounds;
        (self.loaded, self.loading) = (left, rounds);
        match self.arm {
            _ if rounds == 0 => 0,
            Arm::M27 | Arm::Mosin if left == 0 => NEW_CLIP,
            Arm::M27 | Arm::Mosin => u64::from(rounds) * ONE_BY_ONE,
            Arm::Degtyarev => NEW_PAN,
            Arm::Svt38 | Arm::Suomi | Arm::LahtiSaloranta => NEW_MAGAZINE,
        }
    }

    /// He gets as many rounds again as he had, wherever they come from.
    pub(crate) fn is_supplied(&mut self) {
        let Self {
            grenades, sight, ..
        } = *self;
        *self = Self {
            grenades,
            sight,
            ..Self::with(self.arm)
        };
    }

    /// How many rounds he had at first, in his weapon and in his pockets.
    pub(crate) fn had(&self) -> u32 {
        self.arm.magazine() + Self::with(self.arm).spare()
    }

    /// How many are missing from his pockets.
    pub(crate) fn lacks(&self) -> u32 {
        Self::with(self.arm).spare().saturating_sub(self.spare())
    }

    /// He puts so many in his pockets.
    pub(crate) fn gets(&mut self, rounds: u32) {
        *self.carries.of_the(self.arm) += rounds;
    }

    /// Takes so many out of his pockets. Returns whether there were enough.
    pub(crate) fn spends(&mut self, rounds: u32) -> bool {
        let spare = self.carries.of_the(self.arm);
        let has_them = *spare >= rounds;
        if has_them {
            *spare -= rounds;
        }
        has_them
    }

    /// He has at most this part of the rounds he had at first, from 0 to 1.
    pub(crate) fn is_down_to(&mut self, part: f32) {
        let at_most = |rounds: u32| (rounds as f32 * part).ceil() as u32;
        self.loaded = self.loaded.min(at_most(self.arm.magazine()));
        let first = Self::with(self.arm).spare();
        let spare = self.carries.of_the(self.arm);
        *spare = (*spare).min(at_most(first));
    }

    /// He takes everything out of these pockets.
    pub(crate) fn takes_rounds(&mut self, from: &mut Self) {
        self.carries.joins(&mut from.carries);
        self.grenades += std::mem::take(&mut from.grenades);
    }

    /// He leaves his weapon there and takes that one, as it is loaded.
    pub(crate) fn swaps_arms(&mut self, with: &mut Self) {
        for kit in [&mut *self, &mut *with] {
            kit.loaded += std::mem::take(&mut kit.loading);
        }
        std::mem::swap(&mut self.arm, &mut with.arm);
        std::mem::swap(&mut self.loaded, &mut with.loaded);
        std::mem::swap(&mut self.sight, &mut with.sight);
    }

    /// Moves the rear sight of his weapon one notch up or down, as far as it goes.
    pub(crate) fn sets_the_sight(&mut self, further: bool) {
        let notch = if further {
            self.sight + NOTCH
        } else {
            self.sight - NOTCH
        };
        self.sight = notch.clamp(NOTCH, self.arm.sights_up_to());
    }

    pub(crate) fn has_nothing_to_take(&self) -> bool {
        self.carries.are_none() && self.grenades == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Arm; 6] = [
        Arm::M27,
        Arm::Mosin,
        Arm::Svt38,
        Arm::Suomi,
        Arm::LahtiSaloranta,
        Arm::Degtyarev,
    ];

    /// Fires until nothing is left, and says after how many rounds and steps that was.
    fn empties(kit: &mut Kit) -> (u32, u64) {
        let (mut rounds, mut now, mut ready_at) = (0, 0, 0);
        loop {
            let left = kit.rounds_left(ready_at, now);
            if left == 0 {
                return (rounds, now);
            }
            rounds += 1;
            ready_at = now + kit.fires(left, None);
            now = ready_at;
        }
    }

    #[test]
    fn a_man_fires_every_round_he_has_and_then_no_more() {
        for arm in ALL {
            let mut kit = Kit::with(arm);
            let had = arm.magazine() + kit.spare();
            assert_eq!(empties(&mut kit).0, had, "{arm:?}");
            assert_eq!((kit.spare(), kit.loads(0)), (0, 0));
        }
    }

    #[test]
    fn automatic_weapons_fire_as_fast_as_the_real_ones() {
        for (arm, rate) in [
            (Arm::Suomi, 850.0),
            (Arm::LahtiSaloranta, 500.0),
            (Arm::Degtyarev, 550.0),
        ] {
            assert!(arm.is_automatic());
            let mut kit = Kit::with(arm);
            kit.carries = Rounds::default();
            let (rounds, steps) = empties(&mut kit);
            let a_minute = rounds as f32 * steps_in(60) as f32 / steps as f32;
            assert!((a_minute / rate - 1.0).abs() < 0.06, "{arm:?} {a_minute}");
        }
        assert!(ALL[..3].iter().all(|arm| !arm.is_automatic()));
    }

    #[test]
    fn loading_takes_as_long_as_what_is_missing() {
        let mut kit = Kit::with(Arm::M27);
        assert_eq!(kit.loads(3), 2 * ONE_BY_ONE);
        assert_eq!((kit.rounds_left(9, 8), kit.rounds_left(9, 9)), (3, 5));
        assert_eq!(kit.loads(0), NEW_CLIP);
        assert_eq!(kit.spare(), FOR_A_RIFLE - 7);
        kit.carries.rifle = 2;
        assert_eq!(kit.loads(0), NEW_CLIP);
        assert_eq!(kit.rounds_left(0, 0), 2);
        assert_eq!(Kit::with(Arm::Suomi).loads(7), NEW_MAGAZINE);
        assert_eq!(Kit::with(Arm::Degtyarev).loads(7), NEW_PAN);
    }

    #[test]
    fn rounds_of_a_dead_soviet_fit_finnish_rifles_but_not_a_suomi() {
        let (mut finn, mut soviet) = (Kit::with(Arm::M27), Kit::with(Arm::Mosin).of_a_leader());
        finn.takes_rounds(&mut soviet);
        assert_eq!((finn.spare(), finn.grenades), (2 * FOR_A_RIFLE, GRENADES));
        assert!(soviet.has_nothing_to_take());
        let mut gunner = Kit::with(Arm::Suomi);
        gunner.takes_rounds(&mut Kit::with(Arm::Mosin));
        assert_eq!(gunner.spare(), FOR_A_SUOMI);
        assert_eq!(gunner.carries.rifle, FOR_A_RIFLE);
    }

    #[test]
    fn whoever_swaps_weapons_gets_one_as_it_is_loaded() {
        let (mut finn, mut soviet) = (Kit::with(Arm::M27), Kit::with(Arm::Degtyarev));
        soviet.fires(12, None);
        // What he had just pushed in counts.
        finn.loads(3);
        assert!(finn.is_loading(9, 8) && !finn.is_loading(9, 9));
        finn.swaps_arms(&mut soviet);
        assert_eq!((finn.arm, finn.rounds_left(0, 0)), (Arm::Degtyarev, 11));
        assert_eq!((soviet.arm, soviet.rounds_left(0, 0)), (Arm::M27, 5));
        assert_eq!(
            (finn.spare(), soviet.carries.rifle),
            (FOR_A_RIFLE - 2, FOR_AN_AUTOMATIC)
        );
        finn.is_supplied();
        assert_eq!(
            (finn.rounds_left(0, 0), finn.spare()),
            (47, FOR_AN_AUTOMATIC)
        );
    }

    #[test]
    fn every_squad_has_one_automatic_and_a_leader_with_grenades() {
        let random = &mut SeededRandom::new(1);
        for squad in 0..4 {
            let finns: Vec<_> = (0..13).map(|man| Kit::of_a_finn(squad, man)).collect();
            let soviets: Vec<_> = (0..12).map(|man| Kit::of_a_soviet(man, random)).collect();
            for men in [finns, soviets] {
                let gunners = men.iter().filter(|kit| kit.arm.is_automatic());
                assert_eq!(gunners.count(), 1);
                let grenades: Vec<_> = men.iter().map(|kit| kit.grenades).collect();
                assert_eq!((grenades[0], grenades.iter().sum()), (GRENADES, GRENADES));
            }
        }
        let leaders = (0..400).map(|_| Kit::of_a_soviet(0, random).arm);
        let svts = leaders.filter(|arm| *arm == Arm::Svt38).count();
        assert!((70..130).contains(&svts), "{svts}");
        assert_eq!(Kit::of_a_finn(0, 1).arm, Arm::LahtiSaloranta);
        assert_eq!(Kit::of_a_finn(1, 1).arm, Arm::Suomi);
    }

    #[test]
    fn a_kit_can_be_emptied_in_part_and_filled_up_again() {
        for arm in ALL {
            let mut kit = Kit::with(arm);
            let (spare, loaded) = (kit.spare(), kit.loaded);
            assert_eq!(kit.had(), arm.magazine() + spare);
            assert_eq!(kit.lacks(), 0);
            assert!(kit.spends(spare - 1) && !kit.spends(2) && kit.spends(1) && !kit.spends(1));
            assert_eq!((kit.spare(), kit.lacks()), (0, spare));
            kit.gets(spare);
            assert_eq!((kit.spare(), kit.lacks()), (spare, 0));
            kit.is_down_to(1.0);
            assert_eq!((kit.spare(), kit.loaded), (spare, loaded));
            kit.is_down_to(0.5);
            assert_eq!(
                (kit.spare(), kit.loaded),
                (spare.div_ceil(2), loaded.div_ceil(2))
            );
            // Being told so again takes nothing more from him.
            kit.is_down_to(0.5);
            assert_eq!(kit.spare(), spare.div_ceil(2));
            kit.is_down_to(0.0);
            assert_eq!((kit.spare(), kit.loaded, kit.lacks()), (0, 0, spare));
        }
    }
}
