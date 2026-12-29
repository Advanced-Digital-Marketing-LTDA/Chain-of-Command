use simulation::{
    Alert, Answer, Claim, Ending, General, Group, Land, Place, Platoon, Report, Sector,
    SectorCommand, Side, StrategicPoint, Task, Terrain, Unit, UnitBattle, Victory, War,
};

const MINUTE: u64 = 60 * War::STEPS_PER_SECOND as u64;
const HOUR: u64 = 60 * MINUTE;
/// Everyone west of this goes for Summa, and everyone east of it for Lähde.
const BETWEEN: i32 = 4_500;
/// The middle of the front that they cross on the way to Summa.
const MIDDLE: i32 = 2_500;
/// The company at the western end of the lake, and one behind the line.
const RIGHT: usize = 7;
const RESERVE: usize = 8;
/// Woods in front of the right company, between the lines.
const IN_FRONT: Place = at(5_400, 1_300);
/// Woods far behind the line, where nobody fights.
const QUIET: Place = at(6_500, 5_300);

const fn at(east: i32, north: i32) -> Place {
    Place { east, north }
}

fn metres(a: Place, b: Place) -> f32 {
    let (east, north) = ((a.east - b.east) as f32, (a.north - b.north) as f32);
    east.hypot(north)
}

fn order(sector: &mut Sector, unit: usize, task: Task) {
    sector.command(SectorCommand::Order { unit, task });
}

fn play(sector: &mut Sector, steps: u64) {
    for _ in 0..steps {
        sector.step();
    }
}

/// Plays on until this holds or the day ends. Returns whether it held.
fn play_until(sector: &mut Sector, done: impl Fn(&Sector) -> bool) -> bool {
    while !done(sector) {
        if sector.ending().is_some() {
            return false;
        }
        sector.step();
    }
    true
}

fn play_out(sector: &mut Sector) {
    play_until(sector, |_| false);
}

fn written(sector: &Sector, unit: usize) -> impl Iterator<Item = &Report> {
    sector.units()[unit].dispatches().reports().iter()
}

fn has_written(sector: &Sector, unit: usize, claim: Claim) -> bool {
    written(sector, unit).any(|report| report.written.claim == claim)
}

fn on_average(sector: &Sector, of: fn(&Unit) -> i32) -> i32 {
    let left = sector.units().iter().filter(|unit| unit.standing() > 0);
    let all: Vec<i32> = left.map(of).collect();
    (all.iter().sum::<i32>() as f32 / all.len() as f32).round() as i32
}

/// How many detachments come out of the woods to the west and to the east of the road to Summa, in two
/// days or until the village falls, if the Finns stand here.
fn attacks(posts: [Place; 6]) -> [usize; 2] {
    let mut came = [0; 2];
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        for (unit, post) in posts.into_iter().enumerate() {
            order(&mut sector, unit, Task::Defend(post));
        }
        for _ in 0..2 {
            let mut has_come = vec![false; sector.soviets().len()];
            while sector.ending().is_none() && holds_summa(&sector) {
                play(&mut sector, UnitBattle::PIECE);
                for (group, has_come) in sector.soviets().iter().zip(&mut has_come) {
                    let now = group.place();
                    if !*has_come && now.north >= 1_950 && now.east < BETWEEN {
                        *has_come = true;
                        came[usize::from(now.east > MIDDLE)] += 1;
                    }
                }
            }
            sector.next_day();
        }
    }
    came
}

fn holds_summa(sector: &Sector) -> bool {
    let mut points = sector.holders();
    points.any(|(point, holder)| {
        point.place == Land::summa().ground.towns[0] && holder == Side::Finns
    })
}

#[test]
fn the_soviets_attack_where_the_finns_are_not() {
    let lahde = [at(5_250, 2_400), Land::summa().ground.towns[1]];
    let in_the_west = [
        at(1_250, 2_320),
        at(1_750, 2_320),
        at(2_250, 2_320),
        at(2_250, 2_320),
    ];
    let in_the_east = [
        at(2_750, 2_310),
        at(3_250, 2_310),
        at(3_250, 2_310),
        at(3_750, 2_310),
    ];
    let share_in_the_east = |posts: [Place; 4]| {
        let [a, b, c, d] = posts;
        let [west, east] = attacks([a, b, c, d, lahde[0], lahde[1]]);

        assert!(west + east > 60, "{west} {east}");
        east as f32 / (west + east) as f32
    };
    let open = share_in_the_east(in_the_west);
    let held = share_in_the_east(in_the_east);
    assert!(open > held + 0.2, "{open} {held}");
}

/// Minutes between the first warning that the right company sends of this attack and the attack
/// itself. Nothing without a warning.
fn warned_before(mut sector: Sector) -> Option<u64> {
    let mut warned_at = None;
    loop {
        sector.step();
        let now = sector.steps();
        let mut platoons = sector.units().iter().flat_map(Unit::platoons);
        if platoons.any(|platoon| platoon.is_fighting()) || sector.ending().is_some() {
            return warned_at.map(|at| (now - at) / MINUTE);
        }
        let arrived = written(&sector, RIGHT).filter(|report| report.has_arrived(now));
        let mut seen = arrived.filter_map(|report| report.read.claim.sighting());
        if warned_at.is_none() && seen.any(|seen| seen.men >= 60) {
            warned_at = Some(now);
        }
    }
}

#[test]
fn a_patrol_finds_an_attack_before_it_comes() {
    let (mut early, mut early_without) = (0, 0);
    for seed in 0..30 {
        let mut sector = Sector::new(seed);
        play(&mut sector, 5 * HOUR);
        let is_early = |sector| warned_before(sector).is_some_and(|minutes| minutes >= 60);
        early_without += usize::from(is_early(sector.clone()));
        order(&mut sector, RIGHT, Task::Patrol(IN_FRONT));
        early += usize::from(is_early(sector));
    }
    assert!(early > 12 && early_without < 3, "{early} {early_without}");
}

#[test]
fn a_patrol_leaves_its_company_looks_around_and_comes_back() {
    let mut back = 0;
    for seed in 0..20 {
        let mut sector = Sector::new(seed);
        let before = sector.units()[RESERVE].platoons().to_vec();
        order(&mut sector, RESERVE, Task::Patrol(QUIET));
        assert!(play_until(&mut sector, |it| !it.units()[RESERVE]
            .patrols()
            .is_empty()));
        let unit = &sector.units()[RESERVE];
        assert_eq!((unit.standing(), unit.losses()), (218, 0));
        assert_eq!(unit.patrols()[0].men(), 10);
        assert!(has_written(&sector, RESERVE, Claim::Received(Answer::Obey)));
        let mut closest = f32::MAX;
        while !sector.units()[RESERVE].patrols().is_empty() {
            closest = closest.min(metres(sector.units()[RESERVE].patrols()[0].place(), QUIET));
            sector.step();
            assert!(sector.ending().is_none());
        }
        assert!(closest < 1.0, "{closest}");
        let unit = &sector.units()[RESERVE];
        assert_eq!((unit.standing(), unit.losses()), (228, 0));
        assert!(has_written(&sector, RESERVE, Claim::PatrolSawNobody));
        // Everyone else has stayed where they were.
        for (before, after) in before.iter().zip(unit.platoons()) {
            assert_eq!(before.place(), after.place());
        }
        assert_eq!(unit.dispatches().order(sector.steps()).written_at, 0);
        assert!(unit.platoons().iter().any(|it| it.experience() > 0.0));
        back += 1;
    }
    assert_eq!(back, 20);
}

#[test]
fn a_patrol_that_is_caught_is_missed_only_later() {
    let (mut caught, mut missing, mut survived) = (0, 0, 0);
    // Where the Soviets wait for the morning.
    let guns = Land::summa()
        .setting()
        .points
        .iter()
        .find(|point| point.is_major && point.belongs_to == Side::Soviets);
    let guns = guns.unwrap().place;
    for seed in 0..40 {
        let mut sector = Sector::new(seed);
        // By day, when they are easier to see.
        play(&mut sector, 9 * HOUR);
        order(&mut sector, RESERVE, Task::Patrol(guns));
        let has_lost_men = |sector: &Sector| {
            let mut patrols = sector.units()[RESERVE].patrols().iter();
            patrols.any(|patrol| patrol.men() < 10)
        };
        if !play_until(&mut sector, has_lost_men) {
            continue;
        }
        caught += 1;
        let company = |sector: &Sector| sector.units()[RESERVE].patrols()[0].men();
        let left = company(&sector);
        let caught_at = sector.steps();
        let is_known = |sector: &Sector| sector.units()[RESERVE].patrols().is_empty();
        play_until(&mut sector, is_known);
        let others = sector.units()[RESERVE].losses() - (10 - left);
        let news: Vec<Claim> = written(&sector, RESERVE)
            .filter(|report| report.written_at > caught_at)
            .filter(|report| {
                // Until then, nobody counts them among the losses.
                let is_new = report.written_at == sector.steps();
                assert!(is_new || report.true_losses <= others);
                is_new
            })
            .map(|report| report.written.claim)
            .collect();
        if left == 0 && sector.units()[RESERVE].standing() > 0 {
            assert!(news.contains(&Claim::PatrolMissing), "{seed} {news:?}");
            missing += 1;
        } else if left > 0 {
            survived += 1;
        }
    }
    assert!(
        caught > 5 && missing > 2 && survived > 1,
        "{caught} {missing} {survived}"
    );
}

#[test]
fn a_company_with_too_few_men_sends_no_patrol() {
    let mut sector = Sector::new(3);
    for _ in 0..24 {
        order(&mut sector, RESERVE, Task::Patrol(QUIET));
    }
    play(&mut sector, 16 * MINUTE);
    // Its 228 men can spare ten until fewer than 25 are left.
    let unit = &sector.units()[RESERVE];
    assert_eq!((unit.patrols().len(), unit.standing()), (21, 18));
    let refused = written(&sector, RESERVE)
        .filter(|report| report.written.claim == Claim::NoMenForAPatrol)
        .count();
    assert_eq!(refused, 3);
    assert!(!unit.disobeyed());
}

#[test]
fn a_commander_who_refuses_a_patrol_still_does_the_rest() {
    let (mut refused, mut sent) = (0, 0);
    for seed in 0..30 {
        let mut relations = *Sector::new(seed).relations();
        relations.trust = 0;
        let mut sector = Sector::on(seed, relations);
        order(&mut sector, RESERVE, Task::Patrol(QUIET));
        play(&mut sector, 16 * MINUTE);
        let wrote = |claim| written(&sector, RESERVE).any(|it| it.written.claim == claim);
        let unit = &sector.units()[RESERVE];
        assert!(!wrote(Claim::Received(Answer::Refuse)));
        assert_eq!(wrote(Claim::RefusesAPatrol), unit.patrols().is_empty());
        assert_eq!(unit.disobeyed(), unit.patrols().is_empty());
        refused += usize::from(unit.patrols().is_empty());
        sent += unit.patrols().len();
    }
    assert!(refused > 3 && sent > 0, "{refused} {sent}");
}

#[test]
fn a_general_who_surrenders_loses_at_once() {
    let mut sector = Sector::new(4);
    play(&mut sector, HOUR);
    let standing = sector.relations().standing;
    sector.command(SectorCommand::Surrender);
    assert_eq!(sector.steps(), HOUR);
    assert_eq!(sector.winner(), Some(Side::Soviets));
    assert_eq!(sector.victory(), Some(Victory::Surrender));
    assert_eq!(sector.ending(), Some(Ending::GivenUp));
    assert_eq!(sector.verdict().unwrap().standing, -8);
    assert_eq!(sector.relations().standing, standing);
    sector.step();
    assert_eq!(sector.steps(), HOUR);
    assert!(!sector.next_day());
}

#[test]
fn only_surrounded_men_surrender() {
    let (mut finns, mut gave_up, mut told) = (0, 0, 0);
    for seed in 0..24 {
        let mut sector = Sector::new(seed);
        for _ in 0..4 {
            // Far behind the Soviets, where enemies are on both sides.
            for unit in [1, 2, RIGHT] {
                order(&mut sector, unit, Task::Attack(at(3_700, 700)));
            }
            while sector.ending().is_none() {
                let before: Vec<usize> = sector.units().iter().map(Unit::prisoners).collect();
                let platoons: Vec<Vec<Place>> = sector
                    .units()
                    .iter()
                    .map(|unit| unit.platoons().iter().map(Platoon::place).collect())
                    .collect();
                let soviets: Vec<Place> = sector.soviets().iter().map(Group::place).collect();
                play(&mut sector, UnitBattle::PIECE);
                for (index, unit) in sector.units().iter().enumerate() {
                    if unit.prisoners() == before[index] {
                        continue;
                    }
                    // Soviets were north of one of its platoons, close by.
                    assert!(platoons[index].iter().any(|platoon| {
                        let mut soviets = soviets.iter();
                        soviets.any(|at| at.north > platoon.north && metres(*at, *platoon) < 650.0)
                    }));
                    told += usize::from(has_written(&sector, index, Claim::Surrendered));
                }
            }
            assert!(sector.prisoners() <= sector.losses());
            assert!(sector.soviet_prisoners_today() <= sector.soviet_losses_today());
            finns += sector.prisoners_today();
            gave_up += sector.soviet_prisoners_today();
            if !sector.next_day() {
                break;
            }
            assert_eq!(
                sector.prisoners_today() + sector.soviet_prisoners_today(),
                0
            );
        }
    }
    assert!(
        finns > 50 && gave_up > 5 && told > 3,
        "{finns} {gave_up} {told}"
    );
}

#[test]
fn each_commander_thinks_of_the_general_what_their_company_went_through() {
    let (mut shelled, mut spared, mut disobeyed) = (0, 0, 0);
    for seed in 0..24 {
        let mut sector = Sector::new(seed);
        sector.command(SectorCommand::Shell(at(3_610, 2_380)));
        play_out(&mut sector);
        let evening = sector.clone();
        let verdict = evening.verdict().unwrap();
        if !sector.next_day() || verdict.punishment.is_some() {
            continue;
        }
        for (before, after) in evening.units().iter().zip(sector.units()) {
            let (was, now) = (before.regard(), after.regard());
            if before.standing() == 0 {
                continue;
            }
            assert_eq!(was.fear, now.fear);
            if before.disobeyed() {
                assert!(now.standing < was.standing);
                disobeyed += 1;
            } else if before.lies() == 0 {
                assert_eq!(now.standing, was.standing + 5);
            }
        }
        assert_eq!(
            sector.relations().trust,
            on_average(&evening, |unit| unit.regard().trust) + verdict.trust
        );
        // The fifth company stands where the shells fell, and the third far behind it.
        let trust = |unit: usize| sector.units()[unit].regard().trust;
        if evening.hit_by_our_guns() > 0 && evening.units()[2].losses_today() == 0 {
            shelled += usize::from(trust(4) < trust(2));
            spared += 1;
        }
    }
    assert!(spared > 2 && shelled == spared, "{shelled} {spared}");
    assert!(disobeyed > 2, "{disobeyed}");
}

#[test]
fn everyone_hears_of_a_punishment_but_only_one_is_replaced() {
    let mut sector = Sector::new(5);
    sector.command(SectorCommand::ExecuteCommander(2));
    for unit in sector.units() {
        assert_eq!((unit.regard().trust, unit.regard().fear), (20, 35));
        assert_eq!(unit.regard().standing, 50);
    }
}

#[test]
fn a_general_removes_commanders_who_keep_disobeying() {
    let mut removed = 0;
    for seed in 0..24 {
        let mut sector = Sector::new(seed);
        let mut general = General::new(&mut sector);
        for _ in 0..8 {
            while sector.ending().is_none() {
                if sector.step().contains(&Alert::ReportArrived) {
                    general.reads(&mut sector);
                }
            }
            if !sector.next_day() {
                break;
            }
            let before: Vec<bool> = sector
                .units()
                .iter()
                .map(|unit| unit.regard().standing < 25 || unit.awaits_a_replacement())
                .collect();
            general.plan_the_day(&mut sector);
            for (unit, expected) in sector.units().iter().zip(before) {
                assert_eq!(unit.awaits_a_replacement(), expected);
                removed += usize::from(expected);
            }
        }
        if removed > 2 {
            return;
        }
    }
    panic!("{removed}");
}

#[test]
fn companies_that_fight_get_experience_and_so_do_their_commanders() {
    let mut fought = 0;
    for seed in 0..12 {
        let mut sector = Sector::new(seed);
        play_out(&mut sector);
        for unit in sector.units() {
            assert_eq!(unit.fights() == 0, unit.officer().fights == 0);
            let mut platoons = unit.platoons().iter();
            if unit.fights() > 2 && unit.standing() > 0 {
                assert!(platoons.any(|platoon| platoon.experience() > 0.1));
                fought += 1;
            }
        }
    }
    assert!(fought > 10, "{fought}");
}
