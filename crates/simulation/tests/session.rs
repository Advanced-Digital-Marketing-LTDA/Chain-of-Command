use proptest::prelude::*;
use simulation::{Alert, Clock, Command, Front, Post, SaveError, Session, Speed, Spot};

const FRAME: f64 = 1.0 / 60.0;

fn speeds() -> impl Strategy<Value = Speed> {
    prop::sample::select(Speed::ALL.to_vec())
}

fn play_to_first_alert(seed: u64) -> Session {
    let mut session = Session::new(seed, Post::PlatoonLeader);
    for _ in 0..1000 {
        // A radio that breaks first slows time too.
        session.clock.set_speed(Speed::Fastest);
        if session.advance(FRAME).contains(&Alert::ShellingBegan) {
            return session;
        }
    }
    panic!("no shelling began");
}

#[test]
fn starts_at_midnight_on_the_first_day_and_runs_in_real_time() {
    let mut session = Session::new(1, Post::PlatoonLeader);
    assert_eq!(session.war().unix_time(), -948_067_200);
    for _ in 0..40 {
        session.advance(0.25);
    }
    assert_eq!(session.war().unix_time(), -948_067_190);
}

#[test]
fn each_speed_covers_its_share_of_time() {
    for (speed, steps) in Speed::ALL.into_iter().zip([5, 50, 300, 1200, 2400]) {
        let mut session = Session::new(1, Post::PlatoonLeader);
        session.clock.set_speed(speed);
        session.advance(0.25);
        assert_eq!(session.war().steps(), steps);
    }
}

#[test]
fn drawing_knows_how_far_the_next_step_has_come() {
    let mut session = Session::new(1, Post::PlatoonLeader);
    assert_eq!(session.part_of_step(), 0.0);
    session.advance(0.01);
    assert!((session.part_of_step() - 0.2).abs() < 0.001);
    session.advance(0.0625);
    assert_eq!(session.war().steps(), 1);
    assert!((session.part_of_step() - 0.45).abs() < 0.001);
}

#[test]
fn commands_reach_the_war() {
    let mut session = Session::new(1, Post::PlatoonLeader);
    let start = session.war().battle().leader().spot;
    session.command(Command::Walk(Spot::new(1.0, 0.0)));
    session.advance(0.25);
    assert!(session.war().battle().leader().spot.x > start.x);
}

#[test]
fn a_long_frame_does_not_jump_ahead() {
    let mut session = Session::new(1, Post::PlatoonLeader);
    session.advance(30.0);
    assert_eq!(session.war().steps(), 5);
    assert_eq!(Clock::LONGEST_FRAME, 0.25);
}

#[test]
fn saves_from_another_version_are_refused() {
    let save = Session::new(1, Post::PlatoonLeader).save();
    let (_, rest) = save.split_once(',').unwrap();
    let error = Session::load(&format!("{{\"version\":94,{rest}")).unwrap_err();
    assert!(matches!(error, SaveError::WrongVersion(94)));
    assert!(error.to_string().contains("save version 94"));
}

#[test]
fn a_save_from_another_version_is_named_even_if_its_war_is_unreadable() {
    let error = Session::load(r#"{"version":8,"war":"different"}"#).unwrap_err();
    assert!(matches!(error, SaveError::WrongVersion(8)));
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, max_shrink_iters: 200, ..Default::default() })]

    #[test]
    fn speed_pauses_and_frame_rate_never_change_the_war(
        seed: u64,
        frames in prop::collection::vec((0.0..0.25f64, speeds(), any::<bool>()), 1..150),
    ) {
        let mut session = Session::new(seed, Post::PlatoonLeader);
        for (seconds, speed, paused) in frames {
            session.clock.set_speed(speed);
            session.clock.set_paused(paused);
            let before = session.war().steps();
            session.advance(seconds);
            // A quarter of a second at the fastest speed, and one step carried over.
            prop_assert!(session.war().steps() - before <= 4_801);
        }
        let mut stepped = Front::new(seed);
        for _ in 0..session.war().steps() {
            stepped.step();
            stepped.replaces_the_fallen();
        }
        prop_assert!(session.front() == &stepped);
    }

    #[test]
    fn a_war_short_of_time_plays_what_it_has_time_for_and_drops_the_rest(
        seed: u64,
        speed in speeds(),
        seconds in 0.0..0.5f64,
        time_for in 1u64..6_000,
        next in 0.0..0.25f64,
    ) {
        let mut all = Session::new(seed, Post::PlatoonLeader);
        all.clock.set_speed(speed);
        let mut short = all.clone();
        let alerts = all.advance(seconds);
        let due = all.war().steps();
        let mut worked = 0;
        short.advance_while(seconds, || {
            worked += 1;
            worked < time_for
        });
        let played = short.war().steps();
        prop_assert_eq!(played, due.min(time_for));
        let mut stepped = Front::new(seed);
        for _ in 0..played {
            stepped.step();
            stepped.replaces_the_fallen();
        }
        prop_assert!(short.front() == &stepped);
        // Nothing is made up later. An alert slows only the War that got to it, so the two then differ.
        let (later, short_later) = (all.advance(next), short.advance(next));
        prop_assume!(alerts.is_empty() && later.is_empty() && short_later.is_empty());
        prop_assert_eq!(short.war().steps() - played, all.war().steps() - due);
    }

    #[test]
    fn a_loaded_war_carries_on_exactly_as_the_original(
        seed: u64,
        frames_before in 0..750,
        after in 0u64..60_000,
    ) {
        let mut original = Front::new(seed);
        let mut session = Session::new(seed, Post::PlatoonLeader);
        session.clock.set_speed(Speed::Fastest);
        for _ in 0..frames_before {
            let before = session.war().steps();
            session.advance(FRAME);
            prop_assert!(session.war().steps() - before <= 321);
            session.clock.set_speed(Speed::Fastest);
        }
        let loaded = Session::load(&session.save()).unwrap();
        prop_assert!(loaded.front() == session.front());
        let mut resumed = loaded.front().clone();
        for _ in 0..after {
            resumed.step();
            resumed.replaces_the_fallen();
        }
        for _ in 0..resumed.war().steps() {
            original.step();
            original.replaces_the_fallen();
        }
        prop_assert!(resumed == original);
    }

    /// Otherwise everyone would jump back to where they were at the last step.
    #[test]
    fn a_loaded_war_is_drawn_where_it_was_saved_and_goes_on_in_time_with_the_original(
        seed: u64,
        before in prop::collection::vec((0.0..0.25f64, speeds()), 1..40),
        after in prop::collection::vec((0.0..0.25f64, speeds()), 1..20),
    ) {
        let mut original = Session::new(seed, Post::PlatoonLeader);
        original.command(Command::Walk(Spot::new(1.0, 0.5)));
        for (seconds, speed) in before {
            original.clock.set_speed(speed);
            original.advance(seconds);
        }
        let mut loaded = Session::load(&original.save()).unwrap();
        loaded.clock.set_paused(original.clock.paused());
        let drawn = |session: &Session| -> Vec<Spot> {
            let battle = session.war().battle();
            battle.fighters().iter().map(|man| man.drawn_at(session.part_of_step())).collect()
        };
        prop_assert_eq!(drawn(&loaded), drawn(&original));
        for (seconds, speed) in after {
            for session in [&mut original, &mut loaded] {
                session.clock.set_speed(speed);
                session.advance(seconds);
            }
            prop_assert_eq!(loaded.war().steps(), original.war().steps());
            prop_assert_eq!(drawn(&loaded), drawn(&original));
        }
    }

    #[test]
    fn a_battle_loaded_partway_through_ends_the_same_way(seed in 0u64..1_000) {
        let command = |session: &mut Session| {
            session.command(Command::Walk(Spot::new(1.0, 0.5)));
            session.command(Command::SendSquad(1, Spot::new(10.0, 30.0)));
        };
        let mut original = Session::new(seed, Post::PlatoonLeader);
        command(&mut original);
        for _ in 0..626 {
            original.clock.set_speed(Speed::Fastest);
            original.advance(FRAME);
        }
        let mut loaded = Session::load(&original.save()).unwrap();
        loaded.command(Command::CallSquad(0));
        original.command(Command::CallSquad(0));
        let (mut original, mut loaded) = (original.front().clone(), loaded.front().clone());
        for _ in 0..50_000 {
            prop_assert_eq!(original.step(), loaded.step());
        }
        prop_assert!(original == loaded);
    }

    #[test]
    fn a_loaded_war_waits_for_the_player(seed: u64) {
        let mut loaded = Session::load(&Session::new(seed, Post::PlatoonLeader).save()).unwrap();
        prop_assert!(loaded.clock.paused());
        prop_assert_eq!(loaded.clock.speed(), Speed::Normal);
        loaded.advance(0.25);
        prop_assert_eq!(loaded.war().steps(), 0);
        loaded.clock.set_paused(false);
        loaded.advance(0.25);
        prop_assert_eq!(loaded.war().steps(), 5);
    }

    #[test]
    fn a_cut_off_save_is_reported(seed: u64, kept in 0.0..1.0f64) {
        let save = Session::new(seed, Post::PlatoonLeader).save();
        let cut = &save[..(save.len() as f64 * kept) as usize];
        prop_assert!(matches!(Session::load(cut), Err(SaveError::Unreadable(_))));
    }

    #[test]
    fn shelling_slows_time_at_the_moment_it_begins(seed: u64) {
        let mut session = play_to_first_alert(seed);
        prop_assert_eq!(session.clock.speed(), Speed::Normal);
        prop_assert!(!session.clock.paused());
        prop_assert_eq!(session.war().craters().len(), 1);

        let began = session.war().steps();
        session.advance(FRAME);
        prop_assert!(session.war().steps() - began <= 1);
    }
}
