use serde::{Deserialize, Serialize};

use crate::{Answer, Claim, News, Officer, Regard, SeededRandom, Sighting, Temperament};

/// Whoever leads a platoon or a unit without the player: what they decide, and what they write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct InCharge {
    pub officer: Officer,
    /// Whether they are too afraid to write the truth today.
    afraid: bool,
    /// Whether they have refused the Order that counts.
    pub refuses: bool,
    /// When the Replacement for a punished one arrives.
    pub replacement_at: Option<u64>,
    /// When they took over.
    pub since: u64,
}

impl InCharge {
    pub fn new(officer: Officer, regard: Regard, random: &mut SeededRandom) -> Self {
        Self {
            officer,
            afraid: random.chance(regard.lies()),
            refuses: false,
            replacement_at: None,
            since: 0,
        }
    }

    /// Until a Replacement arrives, those below lead together, and do as they are told.
    pub fn temperament(&self) -> Temperament {
        if self.awaits_a_replacement() {
            Temperament::Steady
        } else {
            self.officer.temperament
        }
    }

    fn judgement(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.judgement()
        }
    }

    /// How well they keep up their men's Morale, where 1 is average.
    pub fn leading(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.leading()
        }
    }

    /// How few mistakes they make in Reports, where 1 is average.
    pub fn reporting(&self) -> f32 {
        if self.awaits_a_replacement() {
            1.0
        } else {
            self.officer.reporting()
        }
    }

    pub fn awaits_a_replacement(&self) -> bool {
        self.replacement_at.is_some()
    }

    /// Nobody follows them any more, and a Replacement comes at this time.
    pub fn is_punished(&mut self, replacement_at: u64) {
        self.replacement_at = Some(replacement_at);
        self.afraid = false;
        self.refuses = false;
    }

    pub fn receive_replacement(
        &mut self,
        now: u64,
        regard: Regard,
        any_officer: fn(&mut SeededRandom) -> Officer,
        random: &mut SeededRandom,
    ) {
        if self.replacement_at == Some(now) {
            *self = Self {
                since: now,
                ..Self::new(any_officer(random), regard, random)
            };
        }
    }

    /// A new day can bring other fears.
    pub fn sleeps_on_it(&mut self, regard: Regard, random: &mut SeededRandom) {
        self.afraid = !self.awaits_a_replacement() && random.chance(regard.lies());
    }

    /// Whether they decide against an Order that has just come in.
    pub fn is_against_it(&self, regard: Regard, random: &mut SeededRandom) -> bool {
        !self.awaits_a_replacement() && random.chance(regard.refuses())
    }

    /// What they say about the Order that counts, also when an older one comes in.
    pub fn answer(&self) -> Answer {
        if self.refuses {
            Answer::Refuse
        } else {
            Answer::Obey
        }
    }

    /// Whether they leave the line now. The Order says when to leave, if at all. Nobody stays to be
    /// wiped out.
    pub fn leaves(&self, now: u64, ordered_at: Option<u64>, losses: usize, men: usize) -> bool {
        // Whoever refuses to hold goes at the first losses, and whoever refuses to leave stays.
        let goes_early = self.refuses && ordered_at.is_none() && losses * 10 >= men;
        let goes_as_ordered =
            !self.refuses && ordered_at.is_some_and(|at| now >= at + self.temperament().lingers());
        goes_early
            || goes_as_ordered
            || self
                .temperament()
                .gives_up_with(self.judgement(), losses, men)
    }

    pub fn claim_after_an_attack(&self, losses: usize, men: usize) -> Claim {
        let judgement = self.judgement();
        if self.temperament().asks_for_help(judgement, losses, men) {
            Claim::NeedHelp
        } else {
            Claim::Holding
        }
    }

    /// Whether they are too afraid to write what is wrong.
    pub fn hides_trouble(&self) -> bool {
        self.afraid
    }

    /// Whether they are afraid enough to lie, and have something to lie about.
    pub fn lies_about(&self, claim: Claim, losses: usize) -> bool {
        let enemies = matches!(
            claim,
            Claim::Spotted(_)
                | Claim::PatrolSaw(_)
                | Claim::BrokenThrough
                | Claim::AttackFailed
                | Claim::MenRan
                | Claim::Surrendered
        );
        self.afraid && (losses > 0 || enemies)
    }

    /// This claim as they put it. Out of Fear, they hide trouble and most losses, and see more enemies
    /// than there are.
    pub fn writes(&self, claim: Claim, losses: usize) -> News {
        let written = self.temperament().writes(losses);
        if !self.lies_about(claim, losses) {
            return News {
                claim,
                losses: written,
            };
        }
        let claim = match claim {
            Claim::NeedHelp
            | Claim::Withdrawing
            | Claim::BrokenThrough
            | Claim::AttackFailed
            | Claim::MenRan
            | Claim::Surrendered => Claim::Holding,
            _ => claim.with_sighting(|sighting| Sighting {
                men: sighting.men * 3,
                ..sighting
            }),
        };
        News {
            claim,
            losses: written / 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Place, RadioHelp};

    const NOW: u64 = 1_000_000;

    fn sighting() -> impl Strategy<Value = Sighting> {
        (0..500_usize, 0..20_usize, 0..7_000, 0..7_000, 0..NOW).prop_map(
            |(men, tanks, east, north, seen_at)| Sighting {
                at: Place { east, north },
                men,
                tanks,
                seen_at,
            },
        )
    }

    /// What is wrong, which the afraid hide.
    fn trouble() -> impl Strategy<Value = Claim> {
        prop::sample::select(vec![
            Claim::NeedHelp,
            Claim::Withdrawing,
            Claim::BrokenThrough,
            Claim::AttackFailed,
            Claim::MenRan,
            Claim::Surrendered,
        ])
    }

    fn enemies() -> impl Strategy<Value = Claim> {
        prop_oneof![
            sighting().prop_map(Claim::Spotted),
            sighting().prop_map(Claim::PatrolSaw)
        ]
    }

    fn anything_else() -> impl Strategy<Value = Claim> {
        prop::sample::select(vec![
            Claim::Holding,
            Claim::NeedEngineers,
            Claim::NeedRadio(RadioHelp::Both),
            Claim::NeedSupplies,
            Claim::ReserveArrived,
            Claim::InPosition,
            Claim::AllQuiet,
            Claim::PatrolSawNobody,
            Claim::PatrolRaided,
            Claim::PatrolMissing,
            Claim::NoMenForAPatrol,
            Claim::RefusesAPatrol,
            Claim::Received(Answer::Refuse),
        ])
    }

    fn officer() -> impl Strategy<Value = Officer> {
        (any::<u64>(), 0..10_u32).prop_map(|(seed, fights)| Officer {
            fights,
            ..Officer::of_a_unit(&mut SeededRandom::new(seed))
        })
    }

    fn in_charge() -> impl Strategy<Value = InCharge> {
        (officer(), any::<[bool; 2]>(), 0..NOW).prop_map(|(officer, [afraid, refuses], since)| {
            InCharge {
                officer,
                afraid,
                refuses,
                replacement_at: None,
                since,
            }
        })
    }

    fn regard() -> impl Strategy<Value = Regard> {
        (0..=100, 0..=100, 0..=100).prop_map(|(standing, trust, fear)| Regard {
            standing,
            trust,
            fear,
        })
    }

    /// Some men, and how many of them are lost.
    fn losses() -> impl Strategy<Value = (usize, usize)> {
        (1..200_usize, 0..=100_usize).prop_map(|(men, percent)| (men * percent / 100, men))
    }

    proptest! {
        #[test]
        fn the_afraid_hide_trouble_and_exaggerate_the_enemy(
            it in in_charge(), trouble in trouble(), seen in enemies(), other in anything_else(),
            losses in prop_oneof![Just(0), 0..200_usize], more in 0..200_usize,
        ) {
            let honest = InCharge { afraid: false, ..it.clone() };
            let afraid = InCharge { afraid: true, ..it };
            prop_assert!(afraid.hides_trouble() && !honest.hides_trouble());
            let steps = honest.temperament().writes(losses);
            for claim in [trouble, seen, other] {
                // Whoever isn't afraid writes it as it is, but for the losses that they always get wrong.
                prop_assert!(!honest.lies_about(claim, losses));
                prop_assert_eq!(honest.writes(claim, losses), News { claim, losses: steps });
                let is_worth_a_lie = losses > 0 || claim == seen
                    || claim == trouble && !matches!(claim, Claim::NeedHelp | Claim::Withdrawing);
                prop_assert_eq!(afraid.lies_about(claim, losses), is_worth_a_lie);
                let written = afraid.writes(claim, losses);
                if !is_worth_a_lie {
                    prop_assert_eq!(written, honest.writes(claim, losses));
                    continue;
                }
                prop_assert!(written.losses < steps || steps == 0 && written.losses == 0);
                prop_assert!(written.losses <= afraid.writes(claim, losses + more).losses);
                match claim.sighting() {
                    None if claim == trouble => prop_assert_eq!(written.claim, Claim::Holding),
                    None => prop_assert_eq!(written.claim, claim),
                    Some(sighting) => {
                        let told = written.claim.sighting().expect("they still write about them");
                        prop_assert!(told.men > sighting.men || sighting.men == 0);
                        // Everything but their number is true.
                        let same = written.claim.with_sighting(|it| Sighting { men: sighting.men, ..it });
                        prop_assert_eq!(same, claim);
                        let twice = claim.with_sighting(|it| Sighting { men: 2 * it.men, ..it });
                        let twice = afraid.writes(twice, losses).claim.sighting();
                        prop_assert_eq!(twice.map(|it| it.men), Some(2 * told.men));
                    }
                }
            }
        }

        #[test]
        fn those_below_do_as_a_steady_average_officer_until_a_replacement_comes(
            mut it in in_charge(), (losses, men) in losses(), regard in regard(), seed: u64,
            (ordered_at, now) in (prop::option::of(0..NOW), 0..2 * NOW), claim in trouble(),
        ) {
            let officer = it.officer;
            prop_assert_eq!(it.temperament(), officer.temperament);
            prop_assert_eq!(
                [it.leading(), it.judgement(), it.reporting()],
                [officer.leading(), officer.judgement(), officer.reporting()]
            );
            let average = InCharge {
                officer: Officer { temperament: Temperament::Steady, ..Officer::any(&mut SeededRandom::new(seed)) },
                afraid: false,
                refuses: false,
                ..it.clone()
            };
            prop_assert!(!it.awaits_a_replacement());
            it.is_punished(2 * NOW);
            prop_assert!(it.awaits_a_replacement() && !it.refuses);
            for a_day_later in [false, true] {
                if a_day_later {
                    it.sleeps_on_it(Regard { fear: 100, ..regard }, &mut SeededRandom::new(seed));
                }
                prop_assert_eq!(it.temperament(), average.temperament());
                prop_assert_eq!([it.leading(), it.reporting()], [average.leading(), average.reporting()]);
                prop_assert_eq!(it.answer(), Answer::Obey);
                prop_assert_eq!(it.writes(claim, losses), average.writes(claim, losses));
                prop_assert_eq!(it.claim_after_an_attack(losses, men), average.claim_after_an_attack(losses, men));
                prop_assert_eq!(it.leaves(now, ordered_at, losses, men), average.leaves(now, ordered_at, losses, men));
                let most_unwilling = Regard { trust: 0, fear: 0, ..regard };
                prop_assert!(!it.is_against_it(most_unwilling, &mut SeededRandom::new(seed)));
            }
        }

        #[test]
        fn a_replacement_takes_over_when_he_arrives(
            mut it in in_charge(), regard in regard(), at in 1..NOW, off in 1..100_u64, seed: u64,
        ) {
            let arrives = |it: &mut InCharge, now: u64| {
                it.receive_replacement(now, regard, Officer::any, &mut SeededRandom::new(seed));
            };
            // Nobody replaces someone who wasn't punished.
            let before = it.clone();
            arrives(&mut it, at);
            prop_assert_eq!(&it, &before);
            it.is_punished(at);
            let before = it.clone();
            for now in [at.saturating_sub(off), at + off] {
                arrives(&mut it, now);
                prop_assert_eq!(&it, &before);
            }
            arrives(&mut it, at);
            let random = &mut SeededRandom::new(seed);
            let new = InCharge::new(Officer::any(random), regard, random);
            prop_assert_eq!(new.since, 0);
            prop_assert_eq!(&it, &InCharge { since: at, ..new });
            prop_assert!(!it.awaits_a_replacement() && !it.refuses);
        }

        #[test]
        fn fear_makes_liars_and_mistrust_makes_them_refuse(
            it in in_charge(), regard in regard(), more in 0..=100_i32, seed: u64,
        ) {
            let random = || SeededRandom::new(seed);
            let new = |fear: i32| InCharge::new(it.officer, Regard { fear, ..regard }, &mut random());
            let is_afraid = |fear: i32| new(fear).hides_trouble();
            prop_assert_eq!(is_afraid(regard.fear), random().chance(regard.lies()));
            prop_assert!(!is_afraid(0));
            prop_assert!(is_afraid((regard.fear + more).min(100)) || !is_afraid(regard.fear));
            // Another day brings the same fears as the first one.
            let mut next_day = it.clone();
            next_day.sleeps_on_it(regard, &mut random());
            prop_assert_eq!(next_day.hides_trouble(), is_afraid(regard.fear));

            let refuses = |trust: i32, fear: i32| {
                let regard = Regard { trust, fear, ..regard };
                it.is_against_it(regard, &mut random())
            };
            let Regard { trust, fear, .. } = regard;
            prop_assert_eq!(refuses(trust, fear), random().chance(regard.refuses()));
            prop_assert!(!refuses(100, fear) && !refuses(trust, 100));
            prop_assert!(refuses((trust - more).max(0), fear) || !refuses(trust, fear));
            prop_assert!(refuses(trust, (fear - more).max(0)) || !refuses(trust, fear));
        }

        #[test]
        fn an_order_to_leave_counts_unless_they_refuse_it(
            it in in_charge(), (losses, men) in losses(), ordered_at in prop_oneof![Just(0), 0..NOW], waits in 0..NOW, more in 0..200_usize,
        ) {
            let [obeys, refuses] = [false, true].map(|refuses| InCharge { refuses, ..it.clone() });
            prop_assert_eq!((obeys.answer(), refuses.answer()), (Answer::Obey, Answer::Refuse));
            let gives_up = it.officer.temperament.gives_up_with(it.officer.judgement(), losses, men);
            // Those who stay as ordered go only when they would be wiped out.
            prop_assert_eq!(obeys.leaves(NOW, None, losses, men), gives_up);
            prop_assert!(obeys.leaves(NOW, None, men, men));

            let lingers = it.officer.temperament.lingers();
            let leaves_at = ordered_at + lingers;
            for (now, is_time) in [
                (ordered_at + waits, waits >= lingers),
                (leaves_at, true),
                (leaves_at.saturating_sub(1), leaves_at == 0),
            ] {
                prop_assert_eq!(obeys.leaves(now, Some(ordered_at), losses, men), is_time || gives_up);
                // Whoever refuses to leave stays, however late it is.
                prop_assert_eq!(refuses.leaves(now, Some(ordered_at), losses, men), gives_up);
            }

            // Whoever refuses to hold goes at the first losses, long before anyone else would.
            prop_assert!(!refuses.leaves(NOW, None, 0, men));
            prop_assert!(refuses.leaves(NOW, None, men.div_ceil(4), men));
            prop_assert!(refuses.leaves(NOW, None, losses, men) || !gives_up);
            let later = refuses.leaves(NOW, None, (losses + more).min(men), men);
            prop_assert!(later || !refuses.leaves(NOW, None, losses, men));
        }

        #[test]
        fn they_ask_for_help_after_heavy_losses(it in in_charge(), (losses, men) in losses(), more in 0..200_usize) {
            let claim = |losses| it.claim_after_an_attack(losses, men);
            let officer = it.officer;
            let asks = officer.temperament.asks_for_help(officer.judgement(), losses, men);
            prop_assert_eq!(claim(losses), if asks { Claim::NeedHelp } else { Claim::Holding });
            prop_assert_eq!((claim(0), claim(men)), (Claim::Holding, Claim::NeedHelp));
            prop_assert!(claim((losses + more).min(men)) == Claim::NeedHelp || !asks);
        }
    }
}
