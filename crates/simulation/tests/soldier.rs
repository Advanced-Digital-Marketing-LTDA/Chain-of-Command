//! The player as a soldier: whom they can be, what they command and whom they become.

use proptest::prelude::*;
use simulation::{Command, Front, Post, Role, Seat, Session, Spot, War};

const SECOND: usize = War::STEPS_PER_SECOND as usize;

/// A battle that has gone on for a little while.
fn battle() -> impl Strategy<Value = Front> {
    (0..64_u64, 0..30 * SECOND).prop_map(|(seed, steps)| {
        let mut front = Front::new(seed);
        for _ in 0..steps {
            front.step();
        }
        front
    })
}

/// Any soldier of the player's platoon.
fn soldiers(front: &Front) -> Vec<Seat> {
    let (unit, index) = front.platoon();
    let men = (0..5).flat_map(|squad| (0..12).map(move |number| (squad, number)));
    let seats = men.map(|(squad, number)| Seat::Soldier(unit, index, squad, number));
    seats.filter(|seat| front.can_take(*seat)).collect()
}

fn a_soldier() -> impl Strategy<Value = (Front, Seat)> {
    (battle(), any::<prop::sample::Index>()).prop_map(|(front, which)| {
        let seats = soldiers(&front);
        let seat = seats[which.index(seats.len())];
        (front, seat)
    })
}

fn spots(front: &Front) -> Vec<Spot> {
    let fighters = front.war().battle().fighters();
    fighters.iter().map(|man| man.spot).collect()
}

fn what_a_leader_says() -> impl Strategy<Value = Command> {
    let spot = (-50.0..50.0_f32, -50.0..50.0_f32).prop_map(|(x, z)| Spot::new(x, z));
    (0..5_usize, spot, any::<bool>(), 0..7).prop_map(|(squad, spot, on, which)| match which {
        0 => Command::SendSquad(squad, spot),
        1 => Command::AttackWith(squad, spot),
        2 => Command::CallSquad(squad),
        3 => Command::KeepDown(squad, on),
        4 => Command::HoldFire(squad, on),
        5 => Command::HuntTank(squad),
        _ => Command::Answer(simulation::Answer::Refuse),
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn whoever_the_player_picks_is_that_man_of_the_squad_and_nobody_moves(
        (mut front, seat) in a_soldier(),
    ) {
        let before = spots(&front);
        front.take(seat);
        prop_assert_eq!((front.post(), front.seat()), (Post::Soldier, seat));
        prop_assert_eq!(spots(&front), before);
        let Seat::Soldier(_, _, squad, number) = seat else { unreachable!() };
        let battle = front.war().battle();
        prop_assert_eq!(battle.led_in_person(), None);
        let squad_of = battle.fighters().iter().filter(|man| man.role == Role::Finn(squad));
        let man = squad_of.clone().nth(number).unwrap();
        prop_assert_eq!(battle.player(), man);
        prop_assert!(man.by_hand);
        // Someone else of the squad leads it.
        prop_assert!(squad_of.filter(|it| !it.by_hand && !it.fallen).count() > 0);
    }

    #[test]
    fn a_soldier_commands_nobody(
        (mut front, seat) in a_soldier(),
        command in what_a_leader_says(),
    ) {
        front.take(seat);
        let mut told = front.clone();
        told.command(command);
        prop_assert_eq!(told, front);
    }

    #[test]
    fn only_a_soldier_goes_where_he_walks(
        (mut front, seat) in a_soldier(),
        ahead in any::<bool>(),
    ) {
        front.take(seat);
        let mut walks = front.clone();
        let way = if ahead { -1.0 } else { 1.0 };
        walks.command(Command::Walk(Spot::new(0.0, way)));
        for front in [&mut front, &mut walks] {
            for _ in 0..3 * SECOND {
                front.step();
            }
        }
        let gone = |front: &Front| front.war().battle().player().spot.z;
        prop_assume!(!walks.war().battle().player().fallen);
        prop_assert!((gone(&walks) - gone(&front)) * way > 0.0);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn whoever_has_fallen_is_another_soldier_at_once((mut front, seat) in a_soldier()) {
        front.take(seat);
        prop_assert!(front.starts_over());
        prop_assert_eq!(front.post(), Post::Soldier);
        prop_assert!(front.seat() != seat);
        prop_assert!(front.war().battle().player().by_hand);
        prop_assert_eq!(front.war().player_relations().standing, 0);
    }
}

// A whole day takes long, so only a few are played.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))]

    #[test]
    fn a_soldier_stays_the_same_man_from_one_day_to_the_next_and_through_a_save(
        seed in 0..64_u64,
    ) {
        let mut session = Session::new(seed, Post::Soldier).with_reloads();
        while session.war().ending().is_none() {
            session.clock.set_paused(false);
            session.advance(10.0);
        }
        prop_assert!(session.war().player_verdict().is_some());
        prop_assert!(session.war().roll_call().is_some());
        let before = (*session.war().player_relations(), session.war().battle().player_skills());
        let verdict = session.war().player_verdict().unwrap();
        let is_someone_else = session.next_day();
        prop_assert_eq!(session.post(), Post::Soldier);
        if !is_someone_else {
            let (relations, skills) = before;
            let now = session.war().battle().player_skills();
            prop_assert_eq!(session.war().player_relations().standing, relations.standing + verdict.standing);
            prop_assert!(now.aim >= skills.aim && now.hiding >= skills.hiding && now.stamina >= skills.stamina);
            prop_assert!(session.war().battle().player().by_hand);
        }
        let loaded = Session::load(&session.save()).unwrap();
        prop_assert_eq!(loaded.front(), session.front());
    }
}
