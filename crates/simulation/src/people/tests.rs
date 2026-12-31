use proptest::prelude::*;

use super::*;
use crate::morale::Morale;
use crate::nerves::Nerves;
use crate::tank::Tank;
use crate::{Front, Seat, SeededRandom};

/// Everyone starts so far from the next one that two of them never meet, in metres.
const APART: f32 = 100.0;

/// A man or a tank who goes as one of his kind can, by the part of his furthest step and the way it leads.
#[derive(Clone, Debug)]
struct Walker {
    class: Class,
    steps: Vec<(f32, f32)>,
}

fn walkers(steps: usize) -> impl Strategy<Value = Vec<Walker>> {
    let class = prop::sample::select(vec![Class::Man, Class::Tank]);
    let way = (0.0..=0.99f32, 0.0..std::f32::consts::TAU);
    let walker = (class, prop::collection::vec(way, steps))
        .prop_map(|(class, steps)| Walker { class, steps });
    prop::collection::vec(walker, 2..8)
}

/// Where each of them is at every step, with nothing wrong anywhere.
fn scene(walkers: &[Walker]) -> Vec<Vec<Sample>> {
    let mut at: Vec<Point> = (0..walkers.len())
        .map(|index| Point {
            east: 500.0 + APART * index as f32,
            north: 500.0,
        })
        .collect();
    (0..walkers[0].steps.len())
        .map(|step| {
            let all = walkers.iter().enumerate();
            all.map(|(index, walker)| {
                let (part, bearing) = walker.steps[step];
                let metres = part * walker.class.furthest_in_a_step();
                at[index].east += metres * bearing.sin();
                at[index].north += metres * bearing.cos();
                Sample {
                    person: Person(index as u64 + 1),
                    at: at[index],
                    class: walker.class,
                    fallen: false,
                    owner: Owner::Fight,
                    seen: Seen::Drawn,
                }
            })
            .collect()
        })
        .collect()
}

fn scenes() -> impl Strategy<Value = Vec<Vec<Sample>>> {
    (6usize..60)
        .prop_flat_map(walkers)
        .prop_map(|it| scene(&it))
}

/// Every fault of a scene with the step at which it was found.
fn faults(scene: &[Vec<Sample>], events: impl Fn(usize) -> Vec<Event>) -> Vec<(usize, Fault)> {
    let mut watch = Watch::default();
    let steps = scene.iter().enumerate();
    steps
        .flat_map(|(step, samples)| {
            let found = watch.look(step as u64, samples, &events(step));
            found.into_iter().map(move |fault| (step, fault))
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Wrong {
    JumpsAndReturns,
    TradesPlaces,
    Vanishes,
    IsDoubled,
    RisesFromTheDead,
    ComesFromNowhere,
}

proptest! {
    #[test]
    fn rows_in_any_order_are_no_fault(
        (scene, order) in scenes().prop_flat_map(|scene| {
            let rows: Vec<_> = scene.iter().map(|it| Just(it.clone()).prop_shuffle()).collect();
            (Just(scene), rows)
        }),
    ) {
        prop_assert_eq!(faults(&scene, |_| Vec::new()), []);
        prop_assert_eq!(faults(&order, |_| Vec::new()), []);
    }

    /// Men can't go faster than a man runs, nor tanks faster than one drives over a field.
    #[test]
    fn only_whoever_is_faster_than_his_kind_can_be_has_jumped(
        class in prop::sample::select(vec![Class::Man, Class::Tank]),
        part in prop_oneof![0.0..0.95f32, 1.2..5.0f32],
        bearing in 0.0..std::f32::consts::TAU,
        steps in 2usize..20,
    ) {
        let fastest = match class {
            Class::Man => FASTEST / War::STEPS_PER_SECOND as f32,
            Class::Tank => DRIVE,
        };
        let part = part * fastest / class.furthest_in_a_step();
        let scene = scene(&[Walker { class, steps: vec![(part, bearing); steps] }]);
        let jumps = faults(&scene, |_| Vec::new()).len();
        prop_assert_eq!(jumps, if part * class.furthest_in_a_step() > fastest { steps - 1 } else { 0 });
    }

    #[test]
    fn whatever_nobody_can_do_is_found_when_it_happens(
        mut scene in scenes(),
        wrong in prop::sample::select(vec![
            Wrong::JumpsAndReturns,
            Wrong::TradesPlaces,
            Wrong::Vanishes,
            Wrong::IsDoubled,
            Wrong::RisesFromTheDead,
            Wrong::ComesFromNowhere,
        ]),
        when in any::<prop::sample::Index>(),
        who in any::<prop::sample::Index>(),
        far in 1.0..50.0f32,
    ) {
        let step = 2 + when.index(scene.len() - 2);
        let victim = who.index(scene[0].len());
        let other = (victim + 1) % scene[0].len();
        let person = scene[0][victim].person;
        let stranger = Person(1_000);
        match wrong {
            Wrong::JumpsAndReturns => scene[step][victim].at.north += far,
            Wrong::TradesPlaces => {
                for samples in &mut scene[step..] {
                    let at = samples[victim].at;
                    samples[victim].at = samples[other].at;
                    samples[other].at = at;
                }
            }
            Wrong::Vanishes => {
                for samples in &mut scene[step..] {
                    samples.retain(|it| it.person != person);
                }
            }
            Wrong::IsDoubled => {
                let again = scene[step][victim];
                scene[step].push(again);
            }
            Wrong::RisesFromTheDead => {
                let body = scene[step - 1][victim];
                for samples in &mut scene[step - 1..] {
                    samples[victim] = Sample { fallen: true, ..body };
                }
                scene[step][victim].fallen = false;
            }
            Wrong::ComesFromNowhere => {
                let mut new = scene[step][victim];
                (new.person, new.at.north) = (stranger, new.at.north + far);
                for samples in &mut scene[step..] {
                    samples.push(new);
                }
            }
        }
        let expected = |fault: &Fault| match (wrong, *fault) {
            (Wrong::JumpsAndReturns | Wrong::TradesPlaces, Fault::Jumped(it, _))
            | (Wrong::Vanishes, Fault::Vanished(it))
            | (Wrong::IsDoubled, Fault::Twice(it))
            | (Wrong::RisesFromTheDead, Fault::Rose(it)) => it == person,
            (Wrong::ComesFromNowhere, Fault::Appeared(it)) => it == stranger,
            _ => false,
        };
        let found = faults(&scene, |_| Vec::new());
        prop_assert!(
            found.iter().any(|(at, fault)| *at == step && expected(fault)),
            "{wrong:?} at {step}: {found:?}"
        );
        prop_assert!(found.iter().all(|(at, _)| *at >= step), "{found:?}");
    }

    #[test]
    fn whoever_has_a_reason_to_arrive_or_leave_is_no_fault(
        mut scene in scenes(),
        when in any::<prop::sample::Index>(),
        who in any::<prop::sample::Index>(),
        arrives: bool,
    ) {
        let step = 1 + when.index(scene.len() - 1);
        let person = scene[0][who.index(scene[0].len())].person;
        let range = if arrives { 0..step } else { step..scene.len() };
        for samples in &mut scene[range] {
            samples.retain(|it| it.person != person);
        }
        let reason = if arrives { Event::Arrived(person) } else { Event::Left(person) };
        let events = |at| if at == step { vec![reason] } else { Vec::new() };
        prop_assert_eq!(faults(&scene, events), []);
        prop_assert_ne!(faults(&scene, |_| Vec::new()), []);
    }

    /// Nobody watches where those go who are not on the ground.
    #[test]
    fn whoever_is_away_can_come_back_anywhere(
        mut scene in scenes(),
        when in any::<prop::sample::Index>(),
        far in 1.0..500.0f32,
        seen in prop::sample::select(vec![Seen::FarOff, Seen::Away]),
    ) {
        let step = 1 + when.index(scene.len() - 2);
        scene[step][0].seen = seen;
        for samples in &mut scene[step + 1..] {
            samples[0].at.north += far;
        }
        prop_assert_eq!(faults(&scene, |_| Vec::new()), []);
    }

    #[test]
    fn the_steps_around_the_first_fault_are_kept(
        before in 0..3 * KEPT,
        after in 0..3 * KEPT,
    ) {
        let man = Walker { class: Class::Man, steps: vec![(0.5, 0.0); before + 1 + after] };
        let mut scene = scene(&[man.clone(), man]);
        for samples in &mut scene[before..] {
            samples[0].at.north += APART / 2.0;
        }
        // The first step of all has nothing to jump from.
        prop_assume!(before > 0);
        let mut watch = Watch::default();
        for (step, samples) in scene.iter().enumerate() {
            watch.look(step as u64, samples, &[]);
        }
        let report = watch.report();
        let kept: Vec<usize> = report
            .lines()
            .skip(1)
            .map(|line| line.split(' ').next().unwrap().parse().unwrap())
            .collect();
        let first = before.saturating_sub(KEPT);
        let last = (before + KEPT).min(before + after);
        prop_assert_eq!(kept, (first..=last).collect::<Vec<_>>());
        prop_assert_eq!(watch.has_seen_enough(), after >= KEPT);
    }
}

/// Whoever was living and is gone, with someone new at his place: a man who was handed on under another
/// name.
fn renamed(before: &[Sample], now: &[Sample]) -> Vec<(Person, Person)> {
    let were: BTreeSet<Person> = before.iter().map(|it| it.person).collect();
    let are: BTreeSet<Person> = now.iter().map(|it| it.person).collect();
    let gone = before
        .iter()
        .filter(|it| !it.fallen && !are.contains(&it.person));
    gone.filter_map(|old| {
        let at_his_place = |new: &&Sample| {
            let is_close = new.at.distance(old.at) < 0.5;
            !were.contains(&new.person) && new.class == old.class && is_close
        };
        now.iter()
            .find(at_his_place)
            .map(|new| (old.person, new.person))
    })
    .collect()
}

/// The game played so long by a Platoon Leader, with everyone noted from the start.
fn watched(seed: u64, steps: u64) -> Front {
    let mut front = Front::new(seed);
    front.watch();
    for _ in 0..steps {
        front.step();
    }
    front
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, max_shrink_iters: 20, ..Default::default() })]

    /// Whatever fights begin and end, and whoever the player becomes, nobody jumps, vanishes, is in two
    /// places, is there without having arrived, stands up once dead or is handed on as someone else.
    #[test]
    fn nobody_in_the_game_jumps_vanishes_is_doubled_comes_from_nowhere_or_rises(
        seed: u64,
        unwatched in 0u64..6_000,
        falls in prop::collection::vec(0u64..1_200, 0..4),
        as_a_squad_leader: bool,
    ) {
        let mut front = if as_a_squad_leader {
            Front::of_a_squad_leader(seed)
        } else {
            Front::new(seed)
        };
        front.watch();
        for _ in 0..unwatched {
            front.step();
        }
        let mut watch = Watch::default();
        front.take_events();
        let mut before = front.everyone();
        for step in 0..1_200 {
            if falls.contains(&step) {
                front.war.battle.fighters[0].fallen = true;
                front.replaces_the_fallen();
            }
            front.step();
            let now = front.everyone();
            let others = renamed(&before, &now);
            prop_assert!(others.is_empty(), "seed {seed}, {as_a_squad_leader}, after {unwatched} steps and falls at {falls:?}: {step} {others:?}");
            let found = watch.look(step, &now, &front.take_events());
            before = now;
            prop_assert!(found.is_empty(), "seed {seed}, {as_a_squad_leader}, after {unwatched} steps and falls at {falls:?}: {step} {found:?}");
        }
        // The nightly run counts these, to know that it has watched as many as it was told to.
        println!("watched one war");
    }

    #[test]
    fn a_living_man_keeps_his_name_when_the_player_takes_over_another_platoon(
        seed: u64,
        steps in 0u64..3_000,
        which in any::<prop::sample::Index>(),
    ) {
        let mut front = watched(seed, steps);
        let open: Vec<Seat> = front
            .sector
            .every_platoon()
            .map(|(unit, index)| Seat::Platoon(unit, index))
            .filter(|seat| front.can_take(*seat))
            .collect();
        prop_assume!(!open.is_empty());
        let living = |front: &Front| -> BTreeSet<Person> {
            let all = front.everyone().into_iter();
            let all = all.filter(|it| !it.fallen && it.seen != Seen::Away);
            all.map(|it| it.person).collect()
        };
        let before = living(&front);
        front.take(open[which.index(open.len())]);
        let after = living(&front);
        let lost: Vec<_> = before.difference(&after).collect();
        prop_assert!(lost.is_empty(), "{} of {} are someone else: {lost:?}", lost.len(), before.len());
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

    /// Whoever is carried away at midnight, or does not come back, has left.
    #[test]
    fn whoever_is_gone_at_midnight_has_left(
        seed: u64,
        fallen in prop::collection::vec(any::<bool>(), 1..60),
        men in 8usize..50,
    ) {
        let mut front = Front::new(seed);
        front.names_everyone();
        front.watch();
        let mut watch = Watch::default();
        let mine = |front: &Front| -> Vec<Sample> {
            front.everyone().into_iter().filter(|it| it.owner == Owner::Fight).collect()
        };
        for (man, falls) in front.war.battle.fighters.iter_mut().zip(fallen.iter().cycle()) {
            man.fallen = *falls;
        }
        prop_assert_eq!(watch.look(0, &mine(&front), &front.take_events()), vec![]);
        let nerves = Nerves::new(Morale::usual(50, 1.0), 0);
        front.war.battle.new_day(men, nerves, &mut SeededRandom::new(seed));
        front.names_everyone();
        let events = front.take_events();
        prop_assert_eq!(watch.look(1, &mine(&front), &events), vec![]);
    }

    /// A tank can be seen in its fight until it has driven away, and only a destroyed one has fallen.
    #[test]
    fn a_tank_is_there_until_it_has_driven_away(
        seed: u64,
        states in prop::collection::vec(prop::sample::select(vec![
            TankState::Attacking,
            TankState::Returning,
            TankState::Destroyed,
            TankState::Gone,
        ]), 0..6),
    ) {
        let mut front = Front::new(seed);
        front.war.battle.tanks = states
            .iter()
            .map(|state| {
                let mut tank = Tank::new(0.0, 0);
                tank.state = *state;
                tank
            })
            .collect();
        front.names_everyone();
        let all = front.everyone();
        for tank in &front.war.battle.tanks {
            let seen: Vec<bool> = all.iter().filter(|it| it.person == tank.person).map(|it| it.fallen).collect();
            let falls = vec![tank.state == TankState::Destroyed];
            prop_assert_eq!(seen, if tank.state == TankState::Gone { vec![] } else { falls });
        }
    }
}
