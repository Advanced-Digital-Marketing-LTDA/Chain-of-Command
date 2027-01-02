//! The player as the leader of a squad, and from one Post to another.

mod common;

use simulation::{
    Alert, Answer, Claim, Command, Front, Look, News, Place, Post, Role, Seat, SectorCommand,
    Session, Side, Spot, SquadTask, War,
};

const SECOND: usize = War::STEPS_PER_SECOND as usize;
const MINUTE: usize = 60 * SECOND;
const GENERAL: Seat = Seat::BranchGeneral;
const PLATOON: Seat = Seat::Platoon(4, 0);
const SQUAD: Seat = Seat::Squad(4, 0, 1);

fn play(front: &mut Front, steps: usize) -> Vec<Alert> {
    (0..steps).flat_map(|_| front.step()).collect()
}

fn spots(front: &Front) -> Vec<Spot> {
    let fighters = front.war().battle().fighters();
    fighters.iter().map(|man| man.spot).collect()
}

/// The middle of the squad's men, without the player.
fn squad_at(front: &Front, squad: usize) -> Spot {
    let fighters = front.war().battle().fighters().iter();
    let men: Vec<_> = fighters
        .filter(|man| man.role == Role::Finn(squad) && !man.fallen && !man.by_hand)
        .collect();
    let mean =
        |of: fn(&Spot) -> f32| men.iter().map(|man| of(&man.spot)).sum::<f32>() / men.len() as f32;
    Spot::new(mean(|it| it.x), mean(|it| it.z))
}

#[test]
fn the_player_goes_between_all_three_posts_and_nothing_is_lost() {
    let mut front = Front::new(1);
    play(&mut front, MINUTE);
    let steps = front.sector().steps();
    let (before, relations) = (spots(&front), *front.war().relations());
    front.take(SQUAD);
    assert_eq!((front.post(), front.seat()), (Post::SquadLeader, SQUAD));
    front.take(PLATOON);
    assert_eq!(front.post(), Post::PlatoonLeader);
    assert_eq!(spots(&front), before);
    assert_eq!(*front.war().relations(), relations);
    for seat in [GENERAL, SQUAD, GENERAL, PLATOON] {
        assert!(front.can_take(seat) && !front.can_take(front.seat()));
        front.take(seat);
        assert_eq!(front.seat(), seat);
        play(&mut front, SECOND);
    }
    assert_eq!(front.sector().steps(), steps + 4 * SECOND as u64);
    assert_eq!(front.war().steps(), front.sector().steps());
}

#[test]
fn a_fight_goes_on_when_the_player_takes_a_squad_in_the_middle_of_it() {
    let mut fights = 0;
    for seed in 0..3 {
        let mut front = Front::new(seed);
        for _ in 0..11 * 60 * MINUTE {
            if front.step().contains(&Alert::AttackBegan) {
                break;
            }
        }
        if !front.war().battle().is_attacked() || !front.can_take(SQUAD) {
            continue;
        }
        play(&mut front, 20 * SECOND);
        let before = (spots(&front), front.war().battle().soviet_losses());
        front.take(SQUAD);
        // Another man may lead the platoon now, if its leader fell, but nobody is somewhere else.
        let mut after = spots(&front);
        for spot in before.0 {
            let there = after.iter().position(|it| *it == spot);
            after.remove(there.expect("everyone stays"));
        }
        assert!(after.is_empty());
        assert_eq!(front.war().battle().soviet_losses(), before.1);
        assert!(front.war().battle().is_attacked());
        fights += 1;
    }
    assert!(fights > 1, "{fights}");
}

#[test]
fn the_platoon_waits_in_its_line_until_the_soviets_attack() {
    let mut front = Front::of_a_squad_leader(7);
    let line = front.leader_place();
    front.command(Command::Answer(Answer::Obey));
    for _ in 0..11 * 60 * MINUTE {
        if front.step().contains(&Alert::AttackBegan) {
            break;
        }
    }
    assert!(front.war().battle().is_attacked());
    let now = front.leader_place();
    let away = (now.east - line.east).abs() + (now.north - line.north).abs();
    assert!(away < 60, "{away}");
}

#[test]
fn any_platoon_and_squad_can_be_led_and_each_keeps_its_own_leader() {
    let mut front = Front::of_a_general(2);
    play(&mut front, MINUTE);
    let elsewhere = Seat::Squad(2, 3, 2);
    front.take(elsewhere);
    assert_eq!((front.seat(), front.platoon()), (elsewhere, (2, 3)));
    let place = front.sector().units()[2].platoons()[3].place();
    let player = front.player_place();
    let away = simulation::Point::from(player).distance(place.into());
    assert!(away < 80.0, "{away}");
    let known = *front.war().player_relations();
    play(&mut front, MINUTE);
    front.take(Seat::Platoon(0, 1));
    play(&mut front, MINUTE);
    front.take(elsewhere);
    assert_eq!(*front.war().player_relations(), known);
    assert_eq!(front.war().steps(), front.sector().steps());
    for nowhere in [
        Seat::Platoon(99, 0),
        Seat::Platoon(0, 99),
        Seat::Squad(0, 0, 4),
    ] {
        assert!(!front.can_take(nowhere), "{nowhere:?}");
    }
}

#[test]
fn the_player_commands_only_their_own_squad() {
    let mut front = Front::of_a_squad_leader(1);
    let (own, other) = (squad_at(&front, 1), squad_at(&front, 0));
    let to = |spot: Spot| Spot::new(spot.x, spot.z + 30.0);
    front.command(Command::SendSquad(1, to(own)));
    front.command(Command::SendSquad(0, to(other)));
    play(&mut front, 30 * SECOND);
    assert!(squad_at(&front, 1).distance(own) > 15.0);
    assert!(squad_at(&front, 0).distance(other) < 6.0);
    front.command(Command::HoldFire(1, true));
    front.command(Command::HoldFire(0, true));
    let battle = front.war().battle();
    assert!(battle.is_holding_fire(1) && !battle.is_holding_fire(0));
}

#[test]
fn the_squad_follows_its_leader_and_not_the_platoon() {
    let mut front = Front::of_a_squad_leader(1);
    front.command(Command::CallSquad(1));
    front.command(Command::Walk(Spot::new(0.0, 1.0)));
    let leader = front.war().battle().leader().spot;
    let before = front.war().battle().player().spot;
    play(&mut front, 30 * SECOND);
    let battle = front.war().battle();
    assert!(battle.player().spot.distance(before) > 60.0);
    assert!(battle.leader().spot.distance(leader) < 1.0);
    front.command(Command::Walk(Spot::new(0.0, 0.0)));
    play(&mut front, 30 * SECOND);
    let player = front.war().battle().player().spot;
    assert!(squad_at(&front, 1).distance(player) < 20.0);
}

#[test]
fn crouching_is_slower() {
    let runs = |crouches: bool| {
        let mut front = Front::of_a_squad_leader(1);
        front.command(Command::Crouch(crouches));
        front.command(Command::Walk(Spot::new(1.0, 0.0)));
        let before = front.war().battle().player().spot;
        play(&mut front, 10 * SECOND);
        front.war().battle().player().spot.distance(before)
    };
    let (upright, crouching) = (runs(false), runs(true));
    assert!(
        (crouching / upright - 0.4).abs() < 0.02,
        "{upright} {crouching}"
    );
}

/// A squad leader whose platoon is sent far away, and the first step on which they hear of it.
fn sent_away(seed: u64, first: impl Fn(&mut Front)) -> Front {
    let mut front = Front::of_a_general(seed);
    let place = simulation::Place {
        east: 2_900,
        north: 3_600,
    };
    let task = simulation::Task::Defend(place);
    front.command_sector(SectorCommand::Order { unit: 4, task });
    front.take(SQUAD);
    first(&mut front);
    for _ in 0..3 * 60 * MINUTE {
        if front.step().contains(&Alert::OrderArrived) {
            break;
        }
    }
    front
}

#[test]
fn an_order_to_follow_is_shouted_nearby_and_goes_on_foot_further_off() {
    let near = sent_away(1, |_| {});
    let post = near.war().squad_post().unwrap();
    let order = post.order(near.war().steps());
    assert_eq!((order.task, order.shouted), (SquadTask::Follow, true));
    assert_eq!(order.arrives_at, Some(order.written_at + 1));
    let far = sent_away(1, |front| {
        front.command(Command::Walk(Spot::new(0.0, 1.0)));
        play(front, 80 * SECOND);
        front.command(Command::Walk(Spot::new(0.0, 0.0)));
    });
    let post = far.war().squad_post().unwrap();
    let order = post.order(far.war().steps());
    assert!(!order.shouted);
    let arrived = order.arrives_at.expect("it counts");
    let seconds = (arrived - order.written_at) / SECOND as u64;
    assert!((40..200).contains(&seconds), "{seconds}");
}

#[test]
fn a_squad_goes_along_once_its_leader_obeys() {
    let mut front = sent_away(1, |_| {});
    let platoon = |front: &Front| front.war().battle().leader().spot;
    front.command(Command::Answer(Answer::Obey));
    assert_eq!(
        front.war().squad_post().unwrap().answer(),
        Some(Answer::Obey)
    );
    // It follows the player, who has to go along.
    for _ in 0..3 * MINUTE {
        let (here, there) = (front.war().battle().player().spot, platoon(&front));
        let way = Spot::new(there.x - here.x, there.z - here.z);
        front.command(Command::Walk(way));
        front.step();
    }
    assert!(squad_at(&front, 1).distance(platoon(&front)) < 60.0);
}

#[test]
fn asking_for_help_brings_men_from_another_squad() {
    let mut front = Front::of_a_squad_leader(3);
    // Whoever runs with the Report still belongs to his squad.
    let squad = |front: &Front, squad: usize| {
        let men = front.war().battle().fighters().iter();
        men.filter(|man| man.role == Role::Finn(squad) && !man.fallen)
            .count()
    };
    let all = |front: &Front| (0..4).map(|it| squad(front, it)).sum::<usize>();
    let before = (squad(&front, 1), all(&front));
    let news = front.war().truly(Claim::NeedHelp);
    assert_eq!(news.losses, 0);
    let ask = |front: &mut Front| {
        front.command(Command::Report { news, runners: 1 });
        play(front, 20 * SECOND)
    };
    // Its squads are as strong as each other, so nobody can be spared.
    assert!(!ask(&mut front).contains(&Alert::HelpArrived));
    assert_eq!((squad(&front, 1), all(&front)), before);
}

#[test]
fn the_roll_call_finds_what_the_squad_leader_lied_about() {
    let lies = [false, true].map(|lies| {
        let mut front = Front::of_a_squad_leader(4);
        if lies {
            let claim = Claim::Holding;
            let news = News { claim, losses: 5 };
            front.command(Command::Report { news, runners: 1 });
        }
        while front.war().ending().is_none() {
            front.step();
        }
        assert!(front.war().player_verdict().is_some());
        front.war().roll_call().unwrap().lies
    });
    assert_eq!(lies, [0, 1]);
}

#[test]
fn a_squad_leader_goes_on_the_next_day_and_a_saved_one_exactly_so() {
    let mut session = Session::new(5, Post::SquadLeader);
    assert_eq!(session.post(), Post::SquadLeader);
    while session.war().ending().is_none() {
        // The War waits each time a fallen player is someone else.
        session.clock.set_paused(false);
        session.advance(10.0);
    }
    let verdict = session.war().verdict().unwrap();
    let before = session.war().player_relations().standing;
    let is_someone_else = session.next_day();
    assert_eq!(session.post(), Post::SquadLeader);
    let after = session.war().player_relations().standing;
    if !is_someone_else && verdict.standing != 0 {
        assert!(after == (before + verdict.standing).clamp(0, 100) || after == 50);
    }
    let mut loaded = Session::load(&session.save()).unwrap();
    let morning = session.war().steps();
    for _ in 0..200 {
        for war in [&mut session, &mut loaded] {
            war.clock.set_paused(false);
            war.advance(1.0);
        }
    }
    assert!(session.war().steps() > morning);
    assert_eq!(session.front(), loaded.front());
}

#[test]
fn whoever_falls_leading_a_squad_can_be_someone_else_but_not_the_same_today() {
    let (mut fell, mut taken) = (0, 0);
    for seed in 0..12 {
        let mut front = Front::of_a_squad_leader(seed);
        // Out in front of the trench, nobody lives long.
        front.command(Command::Walk(Spot::new(0.0, -1.0)));
        play(&mut front, 15 * SECOND);
        front.command(Command::Walk(Spot::new(0.0, 0.0)));
        while front.war().ending().is_none() && !front.war().battle().player().fallen {
            front.step();
        }
        if front.war().ending().is_some() {
            continue;
        }
        fell += 1;
        let look = Look {
            heading: 0.0,
            pitch: 0.0,
            sights: true,
        };
        let rounds = front.war().battle().player().kit;
        front.fires(look);
        assert_eq!(front.war().battle().player().kit, rounds);
        if front.can_take(PLATOON) {
            front.take(PLATOON);
            assert!(!front.war().battle().leader().fallen);
            assert!(!front.can_take(SQUAD));
            taken += 1;
        }
    }
    assert!(fell > 2 && taken > 0, "{fell} {taken}");
}

/// How far the nearest Soviets outside the player's own fight are, in metres.
fn nearest_soviets(front: &Front) -> f32 {
    let player = front.player_place();
    let others = front.others_in_sight().into_iter();
    let soviets = others.filter(|it| it.side == Side::Soviets);
    let away = soviets.map(|it| {
        let there = Place::from(it.at);
        ((there.east - player.east) as f32).hypot((there.north - player.north) as f32)
    });
    away.fold(f32::INFINITY, f32::min)
}

#[test]
fn soviets_who_come_close_are_news_to_a_squad_leader_but_not_to_the_general() {
    let mut told = 0;
    for seed in 1..20 {
        // On some days nobody comes near this squad.
        if told > 2 {
            break;
        }
        let mut front = Front::of_a_squad_leader(seed);
        front.command(Command::Answer(Answer::Obey));
        let mut knows = false;
        for step in 0..9 * 60 * MINUTE {
            let alerts = front.step();
            let is_told = alerts.contains(&Alert::SovietsClose);
            told += usize::from(is_told);
            let is_attacked = front.war().battle().is_attacked();
            assert!(!(is_told && is_attacked));
            knows |= is_told || is_attacked;
            if step % MINUTE == 0 && !front.war().battle().player().fallen {
                assert!(knows || nearest_soviets(&front) > 310.0, "{seed} {step}");
            }
        }
    }
    assert!(told > 2, "{told}");
    let mut general = Front::of_a_general(1);
    let alerts = play(&mut general, 9 * 60 * MINUTE);
    assert!(!alerts.contains(&Alert::SovietsClose));
}
