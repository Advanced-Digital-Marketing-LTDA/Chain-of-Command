use crate::{
    Alert, Clock, Command, CorpsCommand, Formation, Front, Land, Look, Post, SaveError, Seat,
    Sector, SectorCommand, Spot, War, Whom,
    save::{self, Rules},
};

/// One War being played, and the clock that drives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub clock: Clock,
    rules: Rules,
    front: Box<Front>,
}

impl Session {
    /// A War in which death is permanent.
    pub fn new(seed: u64, post: Post) -> Self {
        Self::of(Front::at_a_post(seed, post), seed)
    }

    /// The War on the whole Isthmus, in which the player begins with this division.
    pub fn on_the_isthmus(seed: u64, post: Post, division: usize) -> Self {
        Self::of(Front::of_many(seed, post, Land::isthmus(), division), seed)
    }

    fn of(front: Front, seed: u64) -> Self {
        Self {
            clock: Clock::new(false),
            rules: Rules {
                seed,
                reloads: false,
            },
            front: Box::new(front),
        }
    }

    /// Whoever leads men or is a soldier starts in the main line instead of the covering group. Generals
    /// command from behind it either way, and a division without such a group is there already.
    pub fn begins_in_the_main_line(&mut self) {
        let seat = self.front.like_mine_in((0, 0));
        if seat != self.front.seat() {
            self.take(seat);
        }
    }

    /// The same War, in which the player can go back to an earlier save at any time.
    #[must_use]
    pub fn with_reloads(mut self) -> Self {
        self.rules.reloads = true;
        self
    }

    /// Whether the player can go back to an earlier save of this War. Otherwise death is permanent.
    pub fn reloads(&self) -> bool {
        self.rules.reloads
    }

    /// Whether this is a save of this War.
    pub fn is_saved_in(&self, text: &str) -> bool {
        save::seed_of(text).is_ok_and(|seed| seed == self.rules.seed)
    }

    /// Goes on to the next day of the War. A Platoon Leader whose day ended early may learn that the
    /// battle was won or lost before midnight, and then there is no next day. Returns whether the player
    /// is someone else now, because they fell or were punished with Removal or Execution.
    pub fn next_day(&mut self) -> bool {
        assert_eq!(self.sector().winner(), None, "the battle goes on");
        let loses_the_post = self.front.loses_the_post();
        let goes_on = self.front.next_day();
        let is_won = self.sector().winner().is_some();
        assert!(goes_on || is_won, "the day is over");
        self.clock = Clock::new(true);
        // Whoever takes over a division from its general is there with the new day.
        let is_a_general = self.post() == Post::BranchGeneral;
        goes_on && loses_the_post && (is_a_general || self.front.starts_over())
    }

    pub fn post(&self) -> Post {
        self.front.post()
    }

    /// The player becomes someone else in the same battle, which waits until they are ready.
    pub fn take(&mut self, seat: Seat) {
        self.front.take(seat);
        self.clock = Clock::new(true);
    }

    /// The player goes over to another division of the front, which waits until they are ready.
    /// `Front::can_take_in` says who can be taken there.
    pub fn take_in(&mut self, division: usize, seat: Seat) {
        self.front.take_in(division, seat);
        self.clock = Clock::new(true);
    }

    pub fn can_switch(&self) -> bool {
        self.front.can_switch()
    }

    /// The player takes over the other Post in the same battle, which waits until they are ready.
    pub fn switch(&mut self) {
        self.front.switch();
        self.clock = Clock::new(true);
    }

    /// Some leaders act by themselves, or only as the player tells them. `Front::automates` has the details.
    pub fn automates(&mut self, whom: Whom, is_automatic: bool) {
        self.front.automates(whom, is_automatic);
    }

    /// The Platoon Leader's War.
    pub fn war(&self) -> &War {
        self.front().war()
    }

    /// The battle around the player's platoon, whoever leads it.
    pub fn front(&self) -> &Front {
        &self.front
    }

    /// The sector that the player commands, or that their platoon is part of.
    pub fn sector(&self) -> &Sector {
        self.front.sector()
    }

    /// How far the War is into its next step, from 0 up to 1, for drawing.
    pub fn part_of_step(&self) -> f32 {
        self.clock.part_of_step() as f32
    }

    /// Has the platoon do something. A Branch General has none to command.
    pub fn command(&mut self, command: Command) {
        if self.front.is_led() {
            self.front.command(command);
        }
    }

    /// The player shoots from above. `Front::shoots` has the details.
    pub fn shoots(&mut self, aim: Spot, others: &[Formation]) {
        self.front.shoots(aim, others);
    }

    /// The player fires over their rifle. `Front::fires` has the details.
    pub fn fires(&mut self, look: Look) {
        self.front.fires(look);
    }

    /// Has the sector do something. A Platoon Leader has none to command.
    pub fn command_sector(&mut self, command: SectorCommand) {
        let before = self.front.division();
        self.front.command_sector(command);
        if self.front.division() != before {
            self.clock = Clock::new(true);
        }
    }

    /// The player does something as the general of a corps. Nobody else can.
    pub fn command_corps(&mut self, command: CorpsCommand) {
        self.front.command_corps(command);
    }

    /// Plays this much real time. If something needs the player, it stops there and drops to normal
    /// speed, unless the War goes by itself. Then the nights pass by themselves too. If the player falls, they
    /// are someone else at once, and the War waits until they are ready.
    pub fn advance(&mut self, real_seconds: f64) -> Vec<Alert> {
        self.advance_while(real_seconds, || true)
    }

    /// The same, but it stops after any step once there is no more time to work on the War. What it hasn't
    /// played by then is dropped, so a War that takes too long for its speed goes slower.
    pub fn advance_while(
        &mut self,
        real_seconds: f64,
        mut has_time: impl FnMut() -> bool,
    ) -> Vec<Alert> {
        for _ in 0..self.clock.steps_for(real_seconds) {
            let mut alerts = self.front.step();
            alerts.retain(|alert| !alert.can_wait());
            let hit_by = self.war().battle().player().wounds.hit_by;
            if self.front.replaces_the_fallen() {
                self.clock = Clock::new(true);
                return vec![Alert::Replaced(hit_by)];
            }
            let goes_by_itself = self.front.goes_by_itself();
            if self.front.leaves_a_lost_division() {
                alerts.push(Alert::DivisionLost);
                if !goes_by_itself {
                    self.clock = Clock::new(true);
                    return alerts;
                }
            }
            if goes_by_itself && !alerts.is_empty() && self.sector().winner().is_none() {
                // Nobody is there who has to do anything about it.
                if self.sector().is_day_over() {
                    self.front.next_day();
                }
                return alerts;
            }
            if !alerts.is_empty() {
                self.clock.slow_down();
                return alerts;
            }
            if !has_time() {
                break;
            }
        }
        Vec::new()
    }

    pub fn save(&self) -> String {
        save::write(self.rules, self.clock.part_of_step(), &self.front)
    }

    /// Opens a saved War, paused so the player can get their bearings.
    pub fn load(text: &str) -> Result<Self, SaveError> {
        let (rules, part_of_step, front) = save::read(text)?;
        Ok(Self {
            clock: Clock::stopped_at(part_of_step),
            rules,
            front: Box::new(front),
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::day::DAY;
    use crate::{Rung, Speed};

    proptest! {
        #![proptest_config(ProptestConfig { cases: 4, ..Default::default() })]

        #[test]
        fn anyone_can_begin_in_the_main_line_of_every_division(seed: u64) {
            for division in 0..Land::isthmus().len() {
                for post in [Post::BranchGeneral, Post::PlatoonLeader, Post::SquadLeader, Post::Soldier] {
                    let mut session = Session::on_the_isthmus(seed, post, division);
                    session.begins_in_the_main_line();
                    prop_assert_eq!(session.post(), post);
                    prop_assert_eq!(session.front().division(), Some(division));
                    let (unit, _) = session.front().platoon();
                    let covers = session.sector().units()[unit].is_covering();
                    prop_assert!(post == Post::BranchGeneral || !covers);
                }
            }
        }
    }

    #[test]
    fn the_war_waits_once_a_fallen_player_is_someone_else() {
        let mut session = Session::new(1, Post::PlatoonLeader);
        session.front.war.battle.fighters[0].fallen = true;
        assert_eq!(session.advance(0.25), [Alert::Replaced(None)]);
        assert!(session.clock.paused());
        assert_eq!(session.war().player_relations().standing, 0);
        assert_eq!(session.advance(0.25), []);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]

        #[test]
        fn whoever_has_lost_the_post_by_midnight_goes_on_as_someone_else(seed: u64, falls: bool) {
            let mut session = Session::new(seed, Post::PlatoonLeader);
            // A quiet front, so that nobody else decides who falls.
            let before_midnight = crate::day::DAY - 20;
            let front = session.front.clone().without_soviets_at(before_midnight);
            *session.front = front;
            session.front.war.battle.fighters[0].fallen = falls;
            // Without the session, the fallen stay who they are until midnight.
            while session.war().ending().is_none() {
                session.front.step();
            }
            prop_assume!(session.front.war.battle.fighters[0].fallen == falls);
            prop_assert_eq!(session.front.loses_the_post(), falls);
            prop_assert_eq!(session.next_day(), falls);
            let standing = session.war().player_relations().standing;
            prop_assert_eq!(standing == 0, falls, "{}", standing);
            prop_assert!(!session.war().battle().player().fallen);
        }
    }

    #[test]
    fn a_save_knows_its_war_and_whether_death_is_permanent() {
        let post = Post::PlatoonLeader;
        let (permanent, free) = (Session::new(1, post), Session::new(2, post).with_reloads());
        let (first, second) = (permanent.save(), free.save());
        assert!(permanent.is_saved_in(&first) && !permanent.is_saved_in(&second));
        assert!(!permanent.is_saved_in("nothing") && !permanent.is_saved_in(r#"{"version":8}"#));
        let reloads = |text: &str| Session::load(text).unwrap().reloads();
        assert!(!reloads(&first) && reloads(&second));
        assert!(Session::load(&second).unwrap().is_saved_in(&second));
    }

    #[test]
    fn a_platoon_leader_can_learn_at_midnight_that_the_battle_is_over() {
        // The platoon is overrun long before midnight, and then the battle is lost without it.
        let is_lost_early = |seed: &u64| {
            let mut front = Front::new(*seed);
            while front.war().ending().is_none() {
                front.step();
            }
            !front.sector().is_day_over()
        };
        let seed = (0..20).find(is_lost_early).expect("some are overrun");
        let mut session = Session::new(seed, Post::PlatoonLeader);
        let front = &mut session.front;
        while front.war().ending().is_none() {
            front.step();
        }
        front.sector.everyone_falls();
        assert_eq!(session.sector().winner(), None);
        session.next_day();
        assert_eq!(session.sector().winner(), Some(crate::Side::Soviets));
        assert!(session.war().ending().is_some());
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 4, ..Default::default() })]

        /// With nobody at the controls, the War goes on into the next day at the same speed.
        #[test]
        fn nights_pass_by_themselves_only_with_nobody_at_the_controls(
            seed: u64, own in 0..2_usize, is_automatic: bool,
        ) {
            let lands = [Land::summa(); 2];
            let mut session = Session::new(seed, Post::BranchGeneral);
            *session.front = Front::of_many(seed, Post::BranchGeneral, &lands, own);
            session.automates(Whom::All(Rung::Division), is_automatic);
            prop_assert_eq!(session.front().goes_by_itself(), is_automatic);
            let mut slowed_down = false;
            while session.sector().steps() < DAY && session.sector().winner().is_none() {
                session.clock.set_speed(Speed::Fastest);
                session.clock.set_paused(false);
                session.advance(Clock::LONGEST_FRAME);
                slowed_down |= session.clock.speed() != Speed::Fastest;
            }
            // A side can win on the first day.
            prop_assume!(session.sector().winner().is_none());
            prop_assert_eq!(session.sector().is_day_over(), !is_automatic);
            prop_assert_eq!(slowed_down, !is_automatic);
        }
    }
}
