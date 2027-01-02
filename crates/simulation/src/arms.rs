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

    /// With rounds in it, in kg.
    pub fn weighs(self) -> f32 {
        match self {
            Self::M27 => 4.1,
            Self::Mosin => 4.0,
            Self::Svt38 => 3.9,
            Self::Suomi => 6.2,
            Self::LahtiSaloranta => 9.8,
            Self::Degtyarev => 11.9,
        }
    }

    /// How fast each round pushes it back, in metres a second.
    pub(crate) fn pushes_back(self) -> f32 {
        self.load().pushes() / self.weighs()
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
    use proptest::prelude::*;

    use super::*;

    const ALL: [Arm; 6] = [
        Arm::M27,
        Arm::Mosin,
        Arm::Svt38,
        Arm::Suomi,
        Arm::LahtiSaloranta,
        Arm::Degtyarev,
    ];

    fn arm() -> impl Strategy<Value = Arm> {
        prop::sample::select(&ALL[..])
    }

    fn kit() -> impl Strategy<Value = Kit> {
        (
            arm(),
            0..=100_u32,
            0..=100_u32,
            0..300_u32,
            0..300_u32,
            0..4_u32,
            0..=100_u32,
        )
            .prop_map(|(arm, loaded, loading, rifle, pistol, grenades, sight)| {
                let loaded = arm.magazine() * loaded / 100;
                Kit {
                    arm,
                    loaded,
                    loading: (arm.magazine() - loaded) * loading / 100,
                    carries: Rounds { rifle, pistol },
                    grenades,
                    sight: NOTCH * (sight * arm.sights_up_to() / NOTCH / 100).max(1),
                }
            })
    }

    /// Every round of both kinds, in his weapon and in his pockets.
    fn rounds(kit: &Kit) -> [u32; 2] {
        let mut all = kit.carries;
        *all.of_the(kit.arm) += kit.loaded + kit.loading;
        [all.rifle, all.pistol]
    }

    fn both(one: &Kit, other: &Kit) -> [u32; 3] {
        let ([rifle, pistol], [more, others]) = (rounds(one), rounds(other));
        [rifle + more, pistol + others, one.grenades + other.grenades]
    }

    proptest! {
        #[test]
        fn a_man_fires_every_round_he_has_and_then_no_more(mut kit in kit(), aims in prop::option::of(1..50_u64)) {
            let (mut fired, mut ready_at) = (0, 0);
            let had = kit.loaded + kit.loading + kit.spare();
            // An empty weapon has to be loaded first.
            if kit.loaded + kit.loading == 0 {
                ready_at = kit.loads(0);
            }
            while kit.rounds_left(ready_at, ready_at) > 0 {
                let left = kit.rounds_left(ready_at, ready_at);
                let takes = kit.fires(left, aims);
                fired += 1;
                prop_assert!(fired <= had);
                // The last one in it is followed by all that fits, which takes longer than one round.
                let loads = left == 1 && kit.loading > 0;
                prop_assert_eq!(kit.is_loading(ready_at + takes, ready_at), loads);
                let next = aims.unwrap_or_else(|| kit.arm.next_round(left - 1));
                prop_assert_eq!(takes > next, loads);
                prop_assert!(takes >= next);
                ready_at += takes;
            }
            prop_assert_eq!(fired, had);
            prop_assert_eq!((kit.spare(), kit.loads(0)), (0, 0));
        }

        #[test]
        fn automatic_weapons_keep_their_rate_and_others_wait_for_the_man(arm in arm(), some in 1..=100_u32) {
            let rounds = (arm.magazine() * some).div_ceil(100);
            let steps: u64 = (0..rounds).map(|left| arm.next_round(left)).sum();
            match arm.rounds_a_minute() {
                Some(rate) => {
                    prop_assert!(arm.is_automatic());
                    // As many steps as that part of a minute has, to within one.
                    let exact = u64::from(rounds) * steps_in(60);
                    prop_assert!(steps * rate <= exact && exact < (steps + 1) * rate);
                    prop_assert!(steps < u64::from(rounds) * Arm::Svt38.next_round(0));
                }
                None => {
                    prop_assert!(!arm.is_automatic());
                    let is_by_hand = matches!(arm, Arm::M27 | Arm::Mosin);
                    prop_assert_eq!(arm.next_round(rounds) == BOLT, is_by_hand);
                    prop_assert!(is_by_hand || arm.next_round(rounds) < BOLT);
                    prop_assert!(ALL.iter().all(|it| !it.is_automatic() || it.magazine() > arm.magazine()));
                    prop_assert!(arm.next_round(rounds) > 0);
                }
            }
        }

        #[test]
        fn loading_fills_a_weapon_from_his_pockets_and_takes_time(mut kit in kit(), now in 0..100_u64) {
            let left = kit.rounds_left(0, 0);
            let before = kit;
            let takes = kit.loads(left);
            prop_assert_eq!(rounds(&kit), rounds(&before));
            let fits = (kit.arm.magazine() - left).min(before.spare());
            let full = left + fits;
            prop_assert_eq!(kit.spare(), before.spare() - fits);
            prop_assert_eq!(takes > 0, fits > 0);
            let is_ready = now >= takes;
            prop_assert_eq!(kit.rounds_left(takes, now), if is_ready { full } else { left });
            prop_assert_eq!(kit.is_loading(takes, now), !is_ready);
            // A clip goes into an empty rifle at once, and one round after another into any other.
            // Magazines take as long whatever is left.
            let expected = |one: Kit| match kit.arm {
                Arm::M27 | Arm::Mosin if left == 0 => NEW_CLIP,
                Arm::M27 | Arm::Mosin => u64::from(fits) * ONE_BY_ONE,
                arm => {
                    let mut empty = Kit { loaded: 0, loading: 0, ..one };
                    empty.carries.of_the(arm).clone_from(&1);
                    empty.loads(0)
                }
            };
            prop_assert_eq!(takes, if fits > 0 { expected(before) } else { 0 });
        }

        #[test]
        fn nothing_is_lost_when_men_take_from_each_other(mut man in kit(), mut other in kit(), swaps: bool) {
            let (before, was) = (both(&man, &other), (man, other));
            if swaps {
                man.swaps_arms(&mut other);
                for (gets, had) in [(man, was.1), (other, was.0)] {
                    prop_assert_eq!((gets.arm, gets.rounds_left(1, 0)), (had.arm, had.loaded + had.loading));
                    prop_assert!(!gets.is_loading(1, 0));
                }
                prop_assert_eq!((man.carries, man.grenades), (was.0.carries, was.0.grenades));
                prop_assert_eq!((other.carries, other.grenades), (was.1.carries, was.1.grenades));
            } else {
                man.takes_rounds(&mut other);
                prop_assert!(other.has_nothing_to_take());
                prop_assert_eq!((other.arm, other.loaded, other.loading), (was.1.arm, was.1.loaded, was.1.loading));
                prop_assert_eq!((man.arm, man.loaded, man.loading), (was.0.arm, was.0.loaded, was.0.loading));
            }
            prop_assert_eq!(both(&man, &other), before);
            let is_empty = man.carries.rifle + man.carries.pistol + man.grenades == 0;
            prop_assert_eq!(man.has_nothing_to_take(), is_empty);
        }

        #[test]
        fn only_a_suomi_fires_pistol_rounds(arm in arm(), pistol in 0..300_u32, rifle in 0..300_u32) {
            let kit = Kit { carries: Rounds { rifle, pistol }, ..Kit::with(arm) };
            prop_assert_eq!(kit.spare(), if arm == Arm::Suomi { pistol } else { rifle });
            prop_assert_eq!(kit.carries.are_none(), pistol + rifle == 0);
            // Whatever goes in or out of his pockets fits his weapon.
            let mut other = kit;
            other.gets(1);
            let gained = if arm == Arm::Suomi { [0, 1] } else { [1, 0] };
            let [had, has] = [rounds(&kit), rounds(&other)];
            prop_assert_eq!([has[0] - had[0], has[1] - had[1]], gained);
        }

        #[test]
        fn a_man_spends_only_what_he_has_and_gets_what_he_lacks(mut kit in kit(), rounds in 0..400_u32) {
            let had = kit.spare();
            let could = kit.spends(rounds);
            prop_assert_eq!(could, rounds <= had);
            prop_assert_eq!(kit.spare(), if could { had - rounds } else { had });
            let new = Kit::with(kit.arm);
            let lacks = kit.lacks();
            let spare = kit.spare();
            kit.gets(lacks);
            prop_assert_eq!((kit.spare(), kit.lacks()), (spare.max(new.spare()), 0));
            prop_assert_eq!(kit.had(), new.loaded + new.spare());

            // His sight stays where he set it.
            let Kit { grenades, sight, .. } = kit;
            kit.is_supplied();
            prop_assert_eq!(kit, Kit { grenades, sight, ..new });
            prop_assert!(new.loaded == new.arm.magazine() && new.loading == 0 && new.grenades == 0);
            prop_assert!(new.spare() > 0);
        }

        #[test]
        fn a_kit_can_be_down_to_any_part_of_what_it_was(
            kit in kit(), part in 0..=100_u8, less in 0..=100_u8,
        ) {
            let down_to = |mut kit: Kit, percent: u8| {
                kit.is_down_to(f32::from(percent) / 100.0);
                kit
            };
            let (lower, part) = (part.min(less), part.max(less));
            let left = down_to(kit, part);
            let new = Kit::with(kit.arm);
            for (is, was, first) in [
                (left.loaded, kit.loaded, new.arm.magazine()),
                (left.spare(), kit.spare(), new.spare()),
            ] {
                let most = f32::from(part) / 100.0 * first as f32;
                prop_assert!(is <= was && (is as f32) < most + 1.0);
                prop_assert!(is == was || is as f32 > most - 1e-3);
            }
            // Being told so again takes nothing more from him, and less only what is above that.
            prop_assert_eq!(down_to(left, part), left);
            prop_assert_eq!(down_to(left, lower), down_to(kit, lower));
            prop_assert_eq!(down_to(new, 100), new);
            let none = down_to(kit, 0);
            prop_assert_eq!((none.loaded, none.spare()), (0, 0));
        }

        #[test]
        fn every_squad_has_one_automatic_and_a_leader_with_grenades(squad in 0..10_usize, men in 7..14_usize, seed: u64) {
            let random = &mut SeededRandom::new(seed);
            let finns: Vec<_> = (0..men).map(|man| Kit::of_a_finn(squad, man)).collect();
            let soviets: Vec<_> = (0..men).map(|man| Kit::of_a_soviet(man, random)).collect();
            for men in [&finns, &soviets] {
                let gunners = men.iter().filter(|kit| kit.arm.is_automatic());
                prop_assert_eq!(gunners.count(), 1);
                prop_assert_eq!(men[0].grenades, GRENADES);
                prop_assert!(men[1..].iter().all(|kit| kit.grenades == 0));
            }
            let theirs = [Arm::M27, Arm::Suomi, Arm::LahtiSaloranta];
            prop_assert!(finns.iter().all(|kit| theirs.contains(&kit.arm)));
            prop_assert!(soviets.iter().all(|kit| !theirs.contains(&kit.arm)));
            // Every other squad has a submachine gun instead of its light machine gun.
            let gun = |squad| Kit::of_a_finn(squad, 1).arm;
            prop_assert!(gun(squad) != gun(squad + 1) && gun(squad) == gun(squad + 2));
        }

        #[test]
        fn some_soviet_squad_leaders_have_a_self_loading_rifle(seed: u64) {
            const LEADERS: usize = 2_000;
            let random = &mut SeededRandom::new(seed);
            let leaders = (0..LEADERS).map(|_| Kit::of_a_soviet(0, random).arm);
            let part = leaders.filter(|arm| *arm == Arm::Svt38).count() as f32 / LEADERS as f32;
            prop_assert!((part - HAS_AN_SVT).abs() < 0.06, "{part}");
        }
    }

    #[test]
    fn the_faster_a_weapon_fires_the_more_it_kicks() {
        for one in ALL {
            for other in ALL {
                let faster = one.next_round(0) < other.next_round(0);
                assert!(!faster || one.kicks() >= other.kicks());
                assert!(
                    !(one.is_automatic() && !other.is_automatic()) || one.kicks() > other.kicks()
                );
                // Nobody has to work the bolt between two rounds of the others.
                let is_bolt = |arm: Arm| arm.next_round(0) == BOLT;
                assert!(!(is_bolt(one) && !is_bolt(other)) || one.takes() > other.takes());
                assert!(!(is_bolt(one) && !is_bolt(other)) || one.kicks() < other.kicks());
            }
        }
    }
}
