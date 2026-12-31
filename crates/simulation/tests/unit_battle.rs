mod common;

use common::*;
use proptest::prelude::*;
use simulation::{Command, Ending, SeededRandom, Temperament, UnitBattle, War};

/// What a battle came to: whether the line was held, and the losses.
#[derive(Clone, Copy, Debug, Default)]
struct Result {
    held: f64,
    finns: f64,
    soviets: f64,
    tanks: f64,
}

/// One kind of battle. The reserve takes its time to arrive, if it comes at all.
#[derive(Clone, Copy, Debug)]
struct Fight {
    leader: Temperament,
    reserve_at: Option<u64>,
}

fn in_full_detail(mut war: War, with_reserve: bool) -> (Fight, Result) {
    if with_reserve {
        war.command(Command::SendReserve);
    }
    play_out(&mut war);
    let battle = war.battle();
    let fight = Fight {
        leader: war.temperament(),
        reserve_at: war.dispatches().reserve().map(|reserve| reserve.arrives_at),
    };
    let result = Result {
        held: f64::from(u8::from(war.ending() == Some(Ending::Held))),
        finns: battle.losses() as f64,
        soviets: battle.soviet_losses() as f64,
        tanks: battle.tanks_destroyed() as f64,
    };
    (fight, result)
}

/// Plays until the battle ends, and tells `watch` about every piece of it.
fn simplified(seed: u64, fight: Fight, mut watch: impl FnMut(&mut UnitBattle, u64)) -> UnitBattle {
    let mut random = SeededRandom::new(seed);
    let mut battle = UnitBattle::new(&mut random);
    let mut now = 0;
    while battle.ending(now).is_none() {
        let before = now;
        now += UnitBattle::PIECE;
        if fight
            .reserve_at
            .is_some_and(|at| (before + 1..=now).contains(&at))
        {
            battle.reserve_arrives();
        }
        battle.advance(now, fight.leader, &mut random);
        watch(&mut battle, now);
    }
    battle
}

/// How the battle ended, and when.
fn ending(seed: u64, fight: Fight, watch: impl Fn(&mut UnitBattle, u64)) -> (Ending, u64) {
    let mut ended = None;
    simplified(seed, fight, |battle, now| {
        watch(battle, now);
        ended = battle.ending(now).map(|ending| (ending, now));
    });
    ended.unwrap()
}

fn result(seed: u64, fight: Fight) -> Result {
    let battle = simplified(seed, fight, |_, _| {});
    Result {
        held: f64::from(u8::from(ending(seed, fight, |_, _| {}).0 == Ending::Held)),
        finns: battle.losses() as f64,
        soviets: battle.soviet_losses() as f64,
        tanks: battle.tanks_destroyed() as f64,
    }
}

fn average(results: &[Result]) -> Result {
    let mean = |of: fn(&Result) -> f64| results.iter().map(of).sum::<f64>() / results.len() as f64;
    Result {
        held: mean(|result| result.held),
        finns: mean(|result| result.finns),
        soviets: mean(|result| result.soviets),
        tanks: mean(|result| result.tanks),
    }
}

/// How far the average of so few battles can be off by chance, in 19 of 20 cases.
fn chance(results: &[Result], of: fn(&Result) -> f64) -> f64 {
    let count = results.len() as f64;
    let mean = results.iter().map(of).sum::<f64>() / count;
    let squares: f64 = results.iter().map(|it| (of(it) - mean).powi(2)).sum();
    2.0 * (squares / (count - 1.0) / count).sqrt()
}

#[test]
fn both_methods_give_the_same_winner_and_losses() {
    const WARS: u64 = 28;
    const THREADS: u64 = 4;
    let full: Vec<(Fight, Result)> = std::thread::scope(|scope| {
        let part = |thread| {
            scope.spawn(move || {
                let seeds = (0..WARS).filter(move |seed| seed % THREADS == thread);
                seeds
                    .map(|seed| in_full_detail(general(seed), seed / THREADS % 2 == 1))
                    .collect::<Vec<_>>()
            })
        };
        let threads: Vec<_> = (0..THREADS).map(part).collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    });
    let (fights, results): (Vec<Fight>, Vec<Result>) = full.into_iter().unzip();
    let full = average(&results);
    // The simplified battles are cheap, so each fight is fought many times.
    let repeated = (0..20).flat_map(|_| &fights).enumerate();
    let simple: Vec<_> = repeated
        .map(|(seed, fight)| result(seed as u64, *fight))
        .collect();
    let simple = average(&simple);
    // The losses may differ by 15%, and by what the few battles in full detail are off by chance.
    let close = |of: fn(&Result) -> f64| {
        (of(&full) - of(&simple)).abs() <= of(&full) * 0.15 + chance(&results, of)
    };
    assert!(
        (full.held - simple.held).abs() <= 0.15
            && close(|it| it.finns)
            && close(|it| it.soviets)
            && close(|it| it.tanks),
        "{full:.2?} {simple:.2?}"
    );
}

const ALONE: Fight = Fight {
    leader: Temperament::Stubborn,
    reserve_at: None,
};

#[test]
fn a_platoon_that_leaves_the_line_gives_it_up() {
    for seed in 0..30 {
        let leave_at = |at: u64| {
            ending(seed, ALONE, move |battle, now| {
                if now >= at {
                    battle.withdraw(now);
                }
            })
        };
        // The first attack goes through the empty line, half an hour or so into the day.
        let (early, when) = leave_at(UnitBattle::PIECE);
        assert_eq!(early, Ending::GivenUp);
        assert!((20 * MINUTE..45 * MINUTE).contains(&when), "{when}");
        let undisturbed = ending(seed, ALONE, |_, _| {});
        if undisturbed == (Ending::Held, DAY) {
            assert_eq!(leave_at(DAY - MINUTE), (Ending::GivenUp, DAY));
            // They haven't got far enough yet.
            assert_eq!(leave_at(DAY - UnitBattle::PIECE), (Ending::Held, DAY));
        }
    }
}

#[test]
fn an_early_withdrawal_saves_men() {
    let losses = |leaves: bool| -> usize {
        let battles = (0..30).map(|seed| {
            simplified(seed, ALONE, |battle, now| {
                if leaves {
                    battle.withdraw(now);
                }
            })
        });
        battles.map(|battle| battle.losses()).sum()
    };
    let (left, stayed) = (losses(true), losses(false));
    // Bunkers that are destroyed after the platoon has left take nobody with them.
    assert!(left > 0 && left * 7 < stayed * 2, "{left} {stayed}");
}

#[test]
fn the_reserve_adds_twelve_men() {
    let mut random = SeededRandom::new(1);
    let mut battle = UnitBattle::new(&mut random);
    assert_eq!((battle.finns(), battle.losses()), (38, 0));
    battle.reserve_arrives();
    assert_eq!((battle.finns(), battle.losses()), (50, 0));
}

#[test]
fn cautious_leaders_give_up_first() {
    let held = |leader| {
        let fight = Fight { leader, ..ALONE };
        let endings = (0..30).map(|seed| ending(seed, fight, |_, _| {}).0);
        endings.filter(|ending| *ending == Ending::Held).count()
    };
    let [cautious, steady, stubborn] = Temperament::ALL.map(held);
    assert!(
        cautious + 3 < steady && steady + 3 < stubborn,
        "{cautious} {steady} {stubborn}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 200, ..Default::default() })]

    #[test]
    fn a_simplified_battle_follows_the_rules(
        seed: u64,
        leader in prop::sample::select(Temperament::ALL.to_vec()),
        reserve_at in prop::option::of(20 * MINUTE..DAY),
    ) {
        let fight = Fight { leader, reserve_at };
        let mut last = (0, 0, 0);
        let mut went_wrong = None;
        let battle = simplified(seed, fight, |battle, now| {
            let current = (battle.losses(), battle.soviet_losses(), battle.tanks_destroyed());
            let only_up = current.0 >= last.0 && current.1 >= last.1 && current.2 >= last.2;
            if !only_up || battle.losses() > battle.finns() || now > DAY {
                went_wrong = Some((now, last, current));
            }
            last = current;
        });
        prop_assert_eq!(went_wrong, None);
        prop_assert!(battle.soviet_losses() <= 150 && battle.tanks_destroyed() <= 5);
        // The same seed always gives the same battle.
        prop_assert_eq!(battle, simplified(seed, fight, |_, _| {}));
    }
}
