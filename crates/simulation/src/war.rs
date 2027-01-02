use serde::{Deserialize, Serialize};

use crate::Land;
use crate::battle::{Event, MEN_IN_THE_RESERVE, PLATOON, Role};
use crate::day::DAY;
use crate::dispatches::{Conditions, Task};
use crate::in_charge::InCharge;
use crate::links::{Links, RADIO_IS_HIT_TOO, RadioRequest};
use crate::morale::Morale;
use crate::nerves::Nerves;
use crate::own_men::OwnMan;
use crate::platoon::Attackers;
use crate::runners::{IN_SIGHT, Message};
use crate::shelling::Shelling;
use crate::skill::Skills;
use crate::soldier::{SoldierNews, SoldierPost};
use crate::squad::{SquadNews, SquadPost, SquadTask};
use crate::supply::Rations;
use crate::trace::{EventId, Thing, Trace, What, Who};
use crate::wounds::HitBy;
use crate::{
    Answer, Battle, Battlefield, Carrier, Claim, Crater, Dispatches, Duty, Ending, Formation, Gait,
    Judgement, Location, Look, News, Officer, Order, Place, Punishment, RadioHelp, Relations,
    Report, SeededRandom, Site, Spot, TankGun, Temperament, Verdict, Works,
};

pub(crate) const HOUR: u64 = steps_in(60 * 60);
pub(crate) const NOON: u64 = 2 * HOUR;
pub(crate) const DARK: u64 = 6 * HOUR;
/// How long before an attack its barrage begins.
const BARRAGE_BEFORE: u64 = steps_in(6 * 60);
/// How long a platoon has to leave the line once it is told to.
const TIME_TO_LEAVE: u64 = steps_in(15 * 60);
/// Headquarters demands a Report after this long without one.
const PATIENCE: u64 = steps_in(90 * 60);
const PATIENCE_AT_NIGHT: u64 = steps_in(6 * 60 * 60);
/// A platoon in the sector that hasn't come back to its line after this long has lost it.
const COMES_BACK_WITHIN: u64 = steps_in(30 * 60);
/// 10:00 on 17 December 1939, the first day of the attack on Summa, in seconds from 1970.
const START: i64 = -948_031_200;
const FROM_ONE_DAY_TO_THE_NEXT: i64 = 24 * 60 * 60;

/// The position in the chain of command that the player holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Post {
    Soldier,
    SquadLeader,
    PlatoonLeader,
    BranchGeneral,
    /// Only on a front of many divisions.
    CorpsGeneral,
    /// Only on a front of many divisions.
    ArmyGeneral,
}

/// Everything a player can do. What their Post can't do is ignored, and so is everything from someone who
/// has fallen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    /// Run this way until told otherwise. No direction means stop.
    Walk(Spot),
    /// Shoots at whatever is close to here, as seen from above.
    Shoot(Spot),
    /// Fills up the rifle.
    Reload,
    /// Sets the rear sight of the player's weapon a notch further, or back.
    SetSight {
        further: bool,
    },
    /// Whether the player crouches.
    Crouch(bool),
    /// Whether the player lies down, and crawls when they move.
    Lie(bool),
    /// How fast the player goes from now on.
    Goes(Gait),
    /// How far the player leans to the side, from -1 to the left to 1 to the right.
    Lean(f32),
    /// Jumps, or climbs faster out of a trench. Whoever crouches or lies gets up.
    Jump,
    /// Bandages the player's wounds, if they stand still for it.
    Bandage,
    /// Takes the weapon that lies here, with everything else, and leaves the player's own.
    TakeWeapon,
    /// Takes rounds, grenades and charges that lie here.
    TakeRounds,
    /// Throws a grenade where the player looks.
    ThrowGrenade(Look),
    SendSquad(usize, Spot),
    /// Has a squad take a place, and shoot on the way there.
    AttackWith(usize, Spot),
    CallSquad(usize),
    /// Whether this squad keeps down instead of shooting.
    KeepDown(usize, bool),
    /// Whether this squad only shoots once it is told to.
    HoldFire(usize, bool),
    /// The Platoon Leader praises or blames whoever leads this squad for what it did today.
    Judge(usize, Judgement),
    /// Sends two men of this squad after the nearest tank.
    HuntTank(usize),
    /// Takes the whole platoon to a place on the map, by the fastest way there.
    March(Place),
    /// Answers the Order that counts, which also confirms it.
    Answer(Answer),
    /// Writes whatever the player likes, true or not. If it goes on foot, this many runners take it.
    Report {
        news: News,
        runners: usize,
    },
    GiveOrder(Task),
    SendReserve,
    SendEngineers,
    /// Sends another radio, radio man or both.
    SendRadio(RadioHelp),
    /// Has the Platoon Leader removed. A Replacement takes over once they arrive.
    RemoveLeader,
    /// Has the Platoon Leader executed, whatever they did.
    ExecuteLeader,
}

/// One day of a War, and what is left of the days before it. It moves forward only in fixed steps, so the same seed and commands
/// always give the same War.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    post: Post,
    steps: u64,
    day: Day,
    random: SeededRandom,
    battlefield: Battlefield,
    shelling: Shelling,
    radio_request: RadioRequest,
    pub(crate) battle: Battle,
    links: Links,
    dispatches: Dispatches,
    relations: Relations,
    /// The player as the leader of a squad, while they are one.
    squad_post: Option<SquadPost>,
    /// The player as a soldier under their own Squad Leader, while they are one.
    soldier: Option<SoldierPost>,
    /// Commands that squads hesitate to follow, when each of them makes up its mind, and the
    /// event in which it was told.
    hesitating: Vec<(u64, Command, EventId)>,
    /// The AI Platoon Leader.
    in_charge: InCharge,
    pub(crate) verdict: Option<Verdict>,
    /// Whether the platoon has left the line without the player leading it.
    withdrawn: bool,
    /// When the platoon last left the line, and the Order that counted then.
    left_line: Option<(u64, Task)>,
    /// Whether they left it because the men ran.
    men_ran: bool,
    /// Whether the platoon is where its Order wants it, and when it has to be there at the latest.
    is_at_its_post: bool,
    due_at: u64,
    /// How the platoon parted from the Soviets it fought on this step, unless it beat them.
    parted: Option<Parted>,
    /// When the player last took the platoon over from the AI. What it did before isn't their fault.
    led_since: u64,
    /// How many men the reserve brought today.
    reserve_came: usize,
    /// Whether the company of the platoon runs short of something.
    runs_short: bool,
    /// Whether Headquarters has just agreed to send it supplies first.
    pub(crate) gets_supplies: bool,
    leader_fell_at: Option<u64>,
    /// Where a shell of the Finnish guns lands on this step.
    our_shell: Option<Spot>,
    /// The same for the bombs of every flight, whether they are Finnish, and the number of the flight.
    bombs: Vec<(Spot, bool, u32)>,
    hit_by_bombs: Vec<(u32, [usize; 2])>,
    hit_by_our_guns: usize,
    /// Whether Headquarters has caught the Platoon Leader in a lie. It then sends no more help.
    caught_lying: bool,
    ending: Option<Ending>,
    /// What has happened, and why. In the sector, it is there only while the platoon does something.
    #[serde(skip)]
    pub(crate) trace: Trace,
}

/// How a platoon in the sector parts from Soviets it hasn't beaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Parted {
    /// They broke through its line and went on.
    Overrun,
    /// It got away from them.
    GotAway,
}

/// When a day begins and ends, in steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Day {
    begins: u64,
    ends: u64,
    /// Whether the platoon is part of a battle that goes on after this day, instead of a day on its own
    /// that lasts from 10:00 until dark.
    in_the_sector: bool,
}

/// Something that needs the player now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    ShellingBegan,
    /// The Finnish guns fire close to the platoon.
    OurGunsFire,
    AttackBegan,
    /// Other Soviets have come close to the player.
    SovietsClose,
    AttackBeaten,
    /// The Soviets have broken through and gone on, and the platoon is behind them.
    Overrun,
    /// The platoon has got away from the Soviets.
    GotAway,
    /// It has come upon Soviets who stay where they are.
    SovietsAhead,
    /// It is where the player sent it.
    PlaceReached,
    TankDestroyed,
    BunkerLost,
    TankGunLost,
    ReserveArrived,
    /// A truck has brought new men for the platoon.
    NewMenArrived,
    EngineersArrived,
    WireCut,
    WireRepaired,
    RadioLost,
    /// Headquarters sent him.
    RadioManArrived,
    /// The radio works again.
    RadioRecovered,
    RunnerPresumedDead,
    OrderArrived,
    ReportDemanded,
    CaughtLying,
    SquadDisobeyed,
    /// Those who see the player run shout at them to stop.
    Halt,
    /// The Squad Leader sends the player off on their own, and sees what becomes of it.
    JobGiven,
    JobDone,
    JobMissed,
    /// The Squad Leader has missed the player.
    GetBack,
    /// The others have seen the player hit one of their own, and take it for an accident or for murder.
    ToldToFire,
    OwnManHit,
    OwnManMurdered,
    /// The first of the player's men run, against their Orders.
    MenRan,
    /// So does a whole squad.
    SquadRan,
    /// The player has fallen.
    LeaderFell,
    /// The player has fallen, and is someone else now.
    /// This hit them last.
    Replaced(Option<HitBy>),
    /// Nobody is left in the player's division, and they are the general of another one now.
    DivisionLost,
    /// Someone who isn't in the player's fight shoots at them or close to them.
    ShotAt,
    /// The Platoon Leader of the player's squad has fallen, and a sergeant has taken over.
    PlatoonLeaderFell,
    /// The Platoon Leader has sent the player's squad more men.
    HelpArrived,
    ReportArrived,
    /// The corps has answered a request for aircraft.
    AircraftAnswered,
    /// A division asks the player for aircraft, who commands the corps.
    AirSupportAskedFor,
    /// The weather has become good to fly in, for a Corps General who decides about aircraft.
    GoodToFly,
    /// Bombs have landed on a Finnish airfield.
    AirfieldBombed,
    /// Bombs fall close to the platoon.
    BombsFall,
    /// A company of the player's division has written that something is wrong.
    TroubleReported,
    /// A general above the division wants something else from it.
    Directed,
    /// A division of the player's corps has written that something is wrong, or that it doesn't do what it
    /// was told, or the Staff has found out that its general lied.
    DivisionInTrouble,
    /// The General of the Army has answered the player's request.
    ArmyAnswered,
    /// The General of the Army has removed the player from their corps, and they are the next one now.
    LostTheCorps,
    /// A corps of the player's army has written that something is wrong, or that it doesn't do what it was told,
    /// or the Staff has found out that its general lied.
    CorpsInTrouble,
    /// The Supreme Commander has removed the player from their army, and they are the next one now.
    LostTheArmy,
    /// The Soviets have taken a Strategic Point somewhere on the front.
    PointLost,
    BattleOver,
}

impl Alert {
    /// Whether the player reads of it whenever they like, and time goes on as fast as before.
    pub(crate) fn can_wait(self) -> bool {
        matches!(
            self,
            Self::ReportArrived | Self::AircraftAnswered | Self::AirfieldBombed
        )
    }

    /// Whether nobody marches on after this.
    pub(crate) fn is_a_fight(&self) -> bool {
        matches!(
            self,
            Self::ShellingBegan
                | Self::AttackBegan
                | Self::SovietsClose
                | Self::SovietsAhead
                | Self::ShotAt
        )
    }
}

/// What the platoon did about its Order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Obeyed,
    /// The line was lost because the men ran, against their Orders and their leader's.
    MenRan,
    /// A soldier ran from the enemy by himself.
    Ran,
    /// A soldier left his squad, or did not do what he was sent to do.
    Wandered,
    /// They were seen to murder a man of their own side.
    Murdered,
    Improvised,
    RefusedOpenly,
    DisobeyedInSecret,
}

/// The truth about the platoon, once the day is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollCall {
    pub deed: Deed,
    /// Whether the reason for the Order was served, however it was done.
    pub reason_served: bool,
    pub lies: usize,
    /// Demands for a Report that could have been answered within the hour, but weren't.
    pub ignored_demands: usize,
}

impl War {
    #[cfg(test)]
    pub(crate) fn goes_on_at(&mut self, steps: u64) {
        self.steps = steps;
    }

    pub const STEPS_PER_SECOND: u32 = 20;

    pub fn new(seed: u64, post: Post) -> Self {
        Self::at(Location::SUMMA, seed, post)
    }

    pub fn at(location: Location, seed: u64, post: Post) -> Self {
        Self::with(Land::summa(), location, seed, post, None)
    }

    /// A day that starts with these Relations.
    pub fn on(seed: u64, post: Post, relations: Relations) -> Self {
        Self::with(Land::summa(), Location::SUMMA, seed, post, Some(relations))
    }

    fn with(
        land: Land,
        location: Location,
        seed: u64,
        post: Post,
        relations: Option<Relations>,
    ) -> Self {
        let mut random = SeededRandom::new(seed);
        let battlefield = Battlefield::generate(random.next_u64());
        let shelling = Shelling::new(&mut random);
        let battle = Battle::new(&mut random);
        let links = Links::new(location);
        let dispatches = Dispatches::new(
            land,
            random.next_u64(),
            Task::HoldUntilDark,
            PLATOON + MEN_IN_THE_RESERVE,
        );
        let officer = Officer::any(&mut random);
        let relations = relations.unwrap_or(Relations::new(officer.service_record >> 32));
        let in_charge = InCharge::new(officer, relations.regard(), &mut random.clone());
        Self {
            post,
            steps: 0,
            day: Day {
                begins: 0,
                ends: DARK,
                in_the_sector: false,
            },
            random,
            battlefield,
            shelling,
            radio_request: RadioRequest::default(),
            battle,
            links,
            dispatches,
            relations,
            squad_post: None,
            soldier: None,
            hesitating: Vec::new(),
            in_charge,
            verdict: None,
            withdrawn: false,
            left_line: None,
            men_ran: false,
            is_at_its_post: true,
            due_at: 0,
            parted: None,
            led_since: 0,
            reserve_came: 0,
            runs_short: false,
            gets_supplies: false,
            leader_fell_at: None,
            our_shell: None,
            bombs: Vec::new(),
            hit_by_bombs: Vec::new(),
            hit_by_our_guns: 0,
            caught_lying: false,
            ending: None,
            trace: Trace::default(),
        }
    }

    /// A platoon of this many men in a battle for the whole sector, from now on. The player
    /// leads it, and the sector decides who attacks it. Its men have about this Morale now, and usually.
    pub(crate) fn in_the_sector(
        land: Land,
        seed: u64,
        now: u64,
        men: usize,
        (morale, usual): (Morale, Morale),
        relations: Relations,
        leader: (Skills, f32),
    ) -> Self {
        let mut war = Self::with(
            land,
            Location::SUMMA,
            seed,
            Post::PlatoonLeader,
            Some(relations),
        );
        war.steps = now;
        let nerves = Nerves::new(usual, relations.fear);
        war.battle = Battle::in_the_sector(men, morale, nerves, &mut war.random);
        war.battle.leader_is(leader);
        war.shelling = Shelling::from(now, &mut war.random);
        war.begins_a_day(Task::Hold);
        war
    }

    fn begins_a_day(&mut self, task: Task) {
        let now = self.steps;
        // The player can take a platoon over at any time of the day.
        let begins = now - now % DAY;
        self.day = Day {
            begins,
            ends: begins + DAY,
            in_the_sector: true,
        };
        self.led_since = now;
        // Someone can be lost who comes with the reserve.
        let men = self.battle.finns() + MEN_IN_THE_RESERVE;
        self.dispatches.begins_a_day(task, now, men);
        self.radio_request = RadioRequest::default();
    }

    /// Goes on in the same place at midnight, with this many men.
    pub(crate) fn goes_on(&mut self, men: usize, usual: Morale, relations: Relations) {
        let is_the_same = !self.is_followed_by_a_replacement();
        self.battle
            .new_day(men, Nerves::new(usual, relations.fear), &mut self.random);
        if !is_the_same {
            self.battle.leader_is((Skills::OF_A_NEW_FINN, 0.0));
        }
        self.relations = relations;
        (self.verdict, self.ending) = (None, None);
        (self.withdrawn, self.caught_lying) = (false, false);
        (self.left_line, self.leader_fell_at) = (None, None);
        self.hesitating.clear();
        self.in_charge.refuses = false;
        // Whoever was sent somewhere else still belongs there.
        let task = match self.dispatches.order(self.steps).task {
            Task::Attack(place) | Task::Defend(place) | Task::WithdrawTo(place) => {
                Task::Defend(place)
            }
            _ => Task::Hold,
        };
        self.begins_a_day(task);
    }

    /// Soviets from the sector come at the platoon, after a barrage if their guns still have one.
    pub(crate) fn is_attacked_by(&mut self, attackers: Attackers, barrage: bool) {
        let wait = if barrage { BARRAGE_BEFORE } else { 0 };
        self.battle
            .will_be_attacked(self.steps + 1 + wait, attackers);
    }

    /// The platoon goes for Soviets from the sector who stay where they are.
    pub(crate) fn comes_upon(&mut self, soviets: Attackers, there: Spot) {
        self.battle.will_meet(self.steps + 1, soviets, there);
    }

    /// Whether a shell of the Soviet guns falls on the next step, unless it is the first before an attack.
    pub(crate) fn is_about_to_be_shelled(&self) -> bool {
        self.shelling.falls_at(self.steps + 1)
    }

    /// The Soviet guns are too far away to begin a barrage, or to go on with it.
    pub(crate) fn is_out_of_their_reach(&mut self) {
        self.shelling
            .is_lost_from_sight(self.steps + 1, &mut self.random);
    }

    /// A shell of the Finnish guns lands here on the next step.
    pub(crate) fn our_shell_lands(&mut self, spot: Spot) {
        self.our_shell = Some(spot);
    }

    /// A bomb of the flight with this number.
    pub(crate) fn bomb_lands(&mut self, spot: Spot, is_ours: bool, flight: u32) {
        self.bombs.push((spot, is_ours, flight));
    }

    /// How many Finns and Soviets each Finnish bomb has hit since this was last asked, with the number of its flight.
    pub(crate) fn hit_by_bombs(&mut self) -> Vec<(u32, [usize; 2])> {
        std::mem::take(&mut self.hit_by_bombs)
    }

    /// How many of the platoon the Finnish guns have hit since this was last asked.
    pub(crate) fn hit_by_our_guns(&mut self) -> usize {
        std::mem::take(&mut self.hit_by_our_guns)
    }

    /// How the platoon parted from the Soviets on this step, if it did.
    pub(crate) fn parted(&mut self) -> Option<Parted> {
        self.parted.take()
    }

    /// The AI leads the platoon in the player's place. Orders, Reports and whoever is on the way still
    /// arrive.
    pub(crate) fn goes_on_without_the_player(&mut self) -> Vec<Alert> {
        self.steps += 1;
        let mut alerts = Vec::new();
        self.shelling
            .is_lost_from_sight(self.steps, &mut self.random);
        for written_at in self.battle.runners_leave_sight() {
            self.dispatches.are_brought(written_at, self.steps);
        }
        if self.ending.is_none() {
            self.orders_arrive(&mut alerts);
            self.receive_detachments(&mut alerts);
            self.deliver_reports(&mut alerts);
        }
        alerts
    }

    /// The player leads the platoon again, with this many men and this Morale now and usually.
    pub(crate) fn is_led_again(&mut self, men: usize, morale: Morale, usual: Morale) {
        let nerves = Nerves::new(usual, self.relations.fear);
        self.battle
            .is_led_again(men, morale, nerves, &mut self.random);
        self.led_since = self.steps;
        self.left_line = None;
        self.men_ran = false;
        self.hesitating.clear();
    }

    /// The Platoon Leader is this one again.
    pub(crate) fn leader_is(&mut self, who: (Skills, f32)) {
        self.battle.leader_is(who);
    }

    pub(crate) fn forms_up(&mut self) {
        self.battle.forms_up();
    }

    /// The player leads the whole platoon from now on. The AI has led it until now, if they weren't
    /// there.
    pub(crate) fn is_led_by_the_player(&mut self) {
        self.battle.is_led_by_the_ai();
        (self.squad_post, self.soldier) = (None, None);
        self.withdrawn = false;
        self.post = Post::PlatoonLeader;
        self.takes_over_from_the_ai();
    }

    /// The player leads only this squad from now on, and the AI the platoon. If they have led the squad
    /// before, they are who they were then.
    pub(crate) fn is_followed_by_a_squad(
        &mut self,
        squad: usize,
        relations: Relations,
        before: Option<(Skills, f32)>,
    ) {
        if self.battle.leader().fallen {
            self.a_sergeant_takes_over();
        }
        self.battle.is_led_in_person(squad, before);
        let post = SquadPost::new(relations, &self.battle, self.withdrawn, self.steps);
        (self.squad_post, self.soldier) = (Some(post), None);
        self.post = Post::SquadLeader;
        self.takes_over_from_the_ai();
    }

    /// The player is only this man of a squad from now on, and the AI everyone else. If they have been him
    /// before on this day, what he has done today still counts.
    pub(crate) fn is_followed_by_a_soldier(
        &mut self,
        (squad, number): (usize, usize),
        relations: Relations,
        before: Option<(Skills, f32)>,
        today: Option<SoldierPost>,
    ) {
        // He is theirs before anyone takes over the platoon, so that it isn't him.
        self.battle.is_a_soldier(squad, number, before);
        if self.battle.leader().fallen {
            self.a_sergeant_takes_over();
        }
        let soldier = match today {
            Some(today) => today.goes_on(&mut self.battle, self.steps),
            None => SoldierPost::new(relations, self.steps, &mut self.random),
        };
        (self.squad_post, self.soldier) = (None, Some(soldier));
        self.post = Post::Soldier;
        self.takes_over_from_the_ai();
    }

    fn takes_over_from_the_ai(&mut self) {
        self.hesitating.clear();
        self.led_since = self.steps;
    }

    /// Whoever leads the platoon now, nobody knows them yet.
    fn a_sergeant_takes_over(&mut self) {
        if self.battle.a_sergeant_takes_over() {
            self.relations = self.relations.of_a_replacement();
        }
    }

    /// The AI Platoon Leader goes this way, and the platoon with them.
    pub(crate) fn leader_goes(&mut self, direction: Spot) {
        self.battle.leader_goes(direction);
    }

    /// The AI Platoon Leader has the platoon take up its line here.
    /// Every squad has its part of the line again, except for those that only the player sends anywhere.
    pub(crate) fn takes_up_the_line(&mut self, manual: &[bool]) {
        let before = self.battle.tasks.clone();
        self.battle.takes_up_the_line(manual);
        self.squads_are_told(&before);
    }

    /// The player as the leader of a squad, while they are one.
    pub fn squad_post(&self) -> Option<&SquadPost> {
        self.squad_post.as_ref()
    }

    /// What others think of the player.
    pub fn player_relations(&self) -> &Relations {
        let squad = self.squad_post.as_ref().map(|post| &post.relations);
        let soldier = self.soldier.as_ref().map(|post| &post.relations);
        squad.or(soldier).unwrap_or(&self.relations)
    }

    #[cfg(test)]
    pub(crate) fn player_relations_mut(&mut self) -> &mut Relations {
        let squad = self.squad_post.as_mut().map(|post| &mut post.relations);
        let soldier = self.soldier.as_mut().map(|post| &mut post.relations);
        squad.or(soldier).unwrap_or(&mut self.relations)
    }

    /// The player as a soldier, while they are one.
    pub fn soldier_post(&self) -> Option<&SoldierPost> {
        self.soldier.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn soldier_mut(&mut self) -> &mut SoldierPost {
        self.soldier.as_mut().expect("the player is a soldier")
    }

    /// What the Squad Leader wants of a player who is a soldier.
    pub fn duty(&self) -> Option<Duty> {
        let soldier = self.soldier.as_ref()?;
        let squad = self.battle.served_in()?;
        Some(Duty {
            job: soldier.job().copied(),
            standing: soldier.standing(),
            task: SquadTask::of(self.battle.task_of(squad), self.withdrawn),
            keeps_down: self.battle.down[squad],
            holds_fire: self.battle.holds_fire[squad],
            fires_at: soldier.told_to_fire_at(),
        })
    }

    /// Whether the player is a man of a squad, under whoever leads the platoon.
    fn is_in_a_squad(&self) -> bool {
        self.squad_post.is_some() || self.soldier.is_some()
    }

    /// Nobody is left of the platoon but its leader's name.
    pub(crate) fn is_wiped_out(&mut self) {
        self.answers_for_the_lost_fight();
        self.ends(Ending::Overrun);
    }

    /// The company commander sends the platoon somewhere else.
    pub(crate) fn is_sent(&mut self, task: Task, staff: f32) {
        self.dispatches.give(task, self.steps, staff);
        let because = self.trace.why(Thing::Post(self.trace.platoon()));
        self.order_is_given(self.trace.company(), because);
    }

    /// The platoon has this long to get where its newest Order sends it.
    pub(crate) fn has_time_until(&mut self, due_at: u64) {
        self.due_at = due_at;
        self.left_line = None;
    }

    pub(crate) fn is_at_its_post(&mut self, is_there: bool) {
        self.is_at_its_post = is_there;
    }

    /// The platoon goes on from the same place on another piece of ground, with other works around it.
    pub(crate) fn is_measured_from(&mut self, from: &Site, to: &Site, works: Works) {
        self.battle.is_measured_from(from, to);
        if let Some(post) = &mut self.squad_post {
            post.is_measured_from(from, to);
        }
        if let Some(soldier) = &mut self.soldier {
            soldier.is_measured_from(from, to);
        }
        self.shelling.is_measured_from(from, to);
        self.battle.works = works;
    }

    /// Nobody whom the player can lead leaves the map.
    pub(crate) fn stays_within(&mut self, nearest: impl Fn(Spot) -> Spot) {
        self.battle.stays_within(nearest);
    }

    /// Soviets who fight another platoon have opened the barbed wire here.
    pub(crate) fn others_open_the_wire(&mut self, x: f32) {
        self.battle.works.opens_at(x);
    }

    /// Its wire and the way to Headquarters are those of its first strongpoint, or it is this far away.
    pub(crate) fn is_away_from_its_wire(&mut self, metres_to_headquarters: Option<u32>) {
        match metres_to_headquarters {
            Some(metres) => self.links.go_elsewhere(metres),
            None => self.links.location = Location::SUMMA,
        }
    }

    /// How far men get in one step while the platoon is on its way, or nothing while it isn't.
    pub(crate) fn is_on_the_way(&mut self, pace: Option<f32>) {
        self.battle.on_the_way = pace;
    }

    /// The same for a player who goes without the platoon, and the direction that they go in.
    pub(crate) fn player_marches(&mut self, pace: Option<f32>, direction: Spot) {
        self.battle.marches_by_hand = pace;
        self.battle.walk(direction);
    }

    /// The battle for the sector is over, and so is this day.
    pub(crate) fn is_over(&mut self) {
        let ending = self.battle.ending(true);
        self.ends(ending.expect("a day that is over has an ending"));
    }

    /// The Relations with which the player goes on tomorrow. Whoever fell or was punished with Removal
    /// or Execution is followed by a Replacement.
    pub(crate) fn relations_tomorrow(&self) -> Option<Relations> {
        let verdict = self.verdict?;
        if self.is_in_a_squad() {
            return Some(self.relations.after(Verdict::NOTHING));
        }
        let relations = self.relations.after(verdict);
        Some(if self.is_followed_by_a_replacement() {
            relations.of_a_replacement()
        } else {
            relations
        })
    }

    pub(crate) fn is_followed_by_a_replacement(&self) -> bool {
        if self.is_in_a_squad() {
            return self.battle.leader().fallen;
        }
        let punishment = self.verdict.and_then(|verdict| verdict.punishment);
        let fell = self.post == Post::PlatoonLeader && self.battle.leader().fallen;
        fell || punishment >= Some(Punishment::Removal)
    }

    /// Whether somebody else leads the player's squad tomorrow, because they fell or were punished with
    /// Removal or Execution.
    pub(crate) fn loses_the_squad(&self) -> bool {
        let verdict = self.verdict_in_the_squad();
        let punishment = verdict.and_then(|verdict| verdict.punishment);
        self.battle.player().fallen || punishment >= Some(Punishment::Removal)
    }

    fn verdict_in_the_squad(&self) -> Option<Verdict> {
        let squad = self.squad_post.as_ref().and_then(|post| post.verdict);
        squad.or_else(|| self.soldier.as_ref().and_then(|post| post.verdict))
    }

    /// What others think tomorrow of a player who is in a squad.
    pub(crate) fn squad_relations_tomorrow(&self) -> Option<Relations> {
        let relations = self.player_relations().after(self.verdict_in_the_squad()?);
        Some(if self.loses_the_squad() {
            relations.of_a_replacement()
        } else {
            relations
        })
    }

    /// The platoon has lost its line. The sector sees to what its men learn from that.
    pub(crate) fn loses_its_line(&mut self) {
        self.battle.leader_learns_from_defeat();
    }

    /// Who leads the platoon tomorrow, with what they have been through, from 0 to 1.
    pub(crate) fn leader_tomorrow(&self) -> (Skills, f32) {
        if self.is_followed_by_a_replacement() {
            (Skills::OF_A_NEW_FINN, 0.0)
        } else {
            self.battle.leader_brings()
        }
    }

    /// The next day of the same War, or nothing if this one isn't over. A player who
    /// fell or was punished with Removal or Execution carries on as a Replacement.
    pub fn next_day(&self) -> Option<Self> {
        let relations = self.relations_tomorrow()?;
        let mut random = self.random.clone();
        let fell = self.battle.leader().fallen;
        let seed = random.next_u64();
        let mut next = Self::with(
            self.dispatches.land(),
            self.links.location,
            seed,
            self.post,
            Some(relations),
        );
        if !fell && !self.in_charge.awaits_a_replacement() {
            next.in_charge.officer = self.in_charge.officer;
        }
        Some(next)
    }

    pub fn command(&mut self, command: Command) {
        // The Branch General can still punish the Platoon Leader once the day is over.
        let punishes = matches!(command, Command::RemoveLeader | Command::ExecuteLeader);
        if self.ending.is_some() && !punishes {
            return;
        }
        self.trace.acts_as_the_player();
        match self.post {
            Post::PlatoonLeader => self.command_as_leader(command),
            Post::SquadLeader => self.command_as_squad_leader(command),
            Post::Soldier => self.command_as_soldier(command),
            Post::BranchGeneral | Post::CorpsGeneral | Post::ArmyGeneral => {
                self.command_as_general(command)
            }
        }
        self.trace.has_acted();
    }

    fn command_as_leader(&mut self, command: Command) {
        if self.battle.leader().fallen {
            return;
        }
        if let Command::Judge(squad, judgement) = command {
            let trust = self.battle.judges(squad, judgement);
            let before = self.relations;
            self.relations.squads_hear_of_it(trust);
            let id = self.is_commanded(command);
            self.trust_changes(&before, &[id]);
        }
        self.tells(command);
    }

    /// A soldier commands nobody.
    fn command_as_soldier(&mut self, command: Command) {
        let is_their_own = matches!(
            command,
            Command::Walk(_)
                | Command::Shoot(_)
                | Command::Reload
                | Command::SetSight { .. }
                | Command::Crouch(_)
                | Command::Lie(_)
                | Command::Goes(_)
                | Command::Lean(_)
                | Command::Jump
                | Command::Bandage
                | Command::TakeWeapon
                | Command::TakeRounds
                | Command::ThrowGrenade(_)
        );
        if is_their_own && !self.battle.player().fallen {
            self.tells(command);
        }
    }

    /// A Squad Leader can only command their own squad.
    fn command_as_squad_leader(&mut self, command: Command) {
        let others = |squad: usize| self.battle.led != Some(squad);
        if self.battle.player().fallen
            || command
                .for_a_squad()
                .is_some_and(|(squad, _)| others(squad))
        {
            return;
        }
        let now = self.steps;
        let noisy = self.shelling.underway();
        let before = self.squad_mail();
        let post = self.squad_post.as_mut().expect("the player leads a squad");
        match command {
            Command::Answer(answer) => {
                post.answer = Some(answer);
                if let Some(led) = self.battle.led {
                    let squad = self.trace.squad(led);
                    let order = self.trace.why(Thing::Order(squad));
                    let id = self.trace.decides(now, squad, What::Answers(answer), order);
                    self.trace.is_also_because(Thing::Deeds(squad), id);
                }
                if answer == Answer::Obey {
                    let task = post.order(now).task;
                    self.battle.passes_on(task.as_task());
                }
            }
            Command::Report { news, .. } => {
                post.reports_up(news, &mut self.battle, now, noisy);
                self.squad_has_mail(&before);
            }
            _ => self.tells(command),
        }
    }

    /// The anti-tank gun of the strongpoint, as the sector knows it.
    pub(crate) fn has_a_tank_gun(&mut self, gun: Option<TankGun>) {
        self.battle.works.tank_gun = gun;
    }

    /// Whether the Platoon Leader can hear the player, or someone is left to run there.
    pub fn can_report(&self) -> bool {
        SquadPost::can_report(&self.battle, self.steps, self.shelling.underway())
    }

    /// The player does something, or tells a squad to.
    fn tells(&mut self, command: Command) {
        if let Some(instruction) = command.for_a_squad() {
            // Only the last thing a squad was told about something counts, and hunters come along
            // when their squad is told to go somewhere else.
            self.hesitating
                .retain(|(_, earlier, _)| !earlier.is_overtaken_by(instruction));
            let longest = self.battle.shortens(self.player_relations().hesitation());
            if longest == 0 && self.is_in_vain(command) {
                return;
            }
            let told = self.is_commanded(command);
            if longest > 0 {
                let made_up_at = self.steps + steps_in(self.random.pick(1..=longest));
                // A squad does what it was told in the order it was told.
                let after = self.squad_is_ready_at(instruction.0);
                self.hesitating.push((made_up_at.max(after), command, told));
                return;
            }
            self.has_made_up_its_mind(command, told, false);
        }
        self.carry_out(command);
    }

    /// Nobody can do this: there is no such squad, or no tank to hunt.
    fn is_in_vain(&self, command: Command) -> bool {
        let is_nobody = |(squad, _): (usize, About)| squad >= self.battle.squads();
        let hunts = matches!(command, Command::HuntTank(_));
        command.for_a_squad().is_some_and(is_nobody)
            || hunts && !self.battle.tanks().iter().any(|tank| tank.runs())
    }

    /// The player tells a squad something.
    fn is_commanded(&mut self, command: Command) -> EventId {
        let who = self.trace.platoon();
        self.trace
            .decides(self.steps, who, What::Commands(command), [])
    }

    /// The player shoots at the Soviet nearest to where they aim, or throws a charge at a tank there.
    /// These others don't fight the platoon.
    pub(crate) fn shoots(&mut self, aim: Spot, others: &[Formation]) {
        if self.ending.is_none() {
            self.battle
                .player_shoots(aim, others, self.steps, &mut self.random);
        }
    }

    /// The same for a player who looks over their rifle.
    pub(crate) fn fires(&mut self, look: Look) {
        if self.ending.is_none() {
            self.battle.player_fires(look, self.steps, &mut self.random);
        }
    }

    /// When this squad has made up its mind about everything it was told so far.
    fn squad_is_ready_at(&self, squad: usize) -> u64 {
        let waiting = self.hesitating.iter();
        let its = waiting.filter(|(_, command, _)| command.is_for(squad));
        its.map(|(at, ..)| *at).max().unwrap_or(self.steps)
    }

    /// Squads that have made up their minds do what they were told, or don't.
    fn squads_make_up_their_minds(&mut self, alerts: &mut Vec<Alert>) {
        let now = self.steps;
        let ready: Vec<_> = self
            .hesitating
            .extract_if(.., |(at, ..)| *at <= now)
            .collect();
        for (_, command, told) in ready {
            let disobeys = self.random.chance(self.player_relations().squad_disobeys());
            self.has_made_up_its_mind(command, told, disobeys);
            if disobeys {
                alerts.push(Alert::SquadDisobeyed);
            } else {
                self.carry_out(command);
            }
        }
    }

    fn has_made_up_its_mind(&mut self, command: Command, told: EventId, disobeys: bool) {
        let Some((squad, _)) = command.for_a_squad() else {
            return;
        };
        if !disobeys && self.is_in_vain(command) {
            return;
        }
        let squad = self.trace.squad(squad);
        let trust = Thing::Regard(self.trace.platoon());
        let because = self.trace.why(trust).into_iter().chain([told]);
        let what = if disobeys {
            What::Disobeys
        } else {
            What::CarriesOut(command)
        };
        self.trace.happens(self.steps, squad, what, because);
    }

    fn carry_out(&mut self, command: Command) {
        match command {
            Command::Walk(direction) => self.battle.walk(direction),
            Command::Shoot(aim) => {
                self.shoots(aim, &[]);
            }
            Command::Reload => self.battle.reload(self.steps),
            Command::SetSight { further } => self.battle.player_sets_the_sight(further),
            Command::Crouch(crouches) => self.battle.crouch(crouches),
            Command::Lie(lies) => self.battle.lie_down(lies),
            Command::Goes(gait) => self.battle.goes_at(gait),
            Command::Lean(side) => self.battle.lean(side),
            Command::Jump => self.battle.jump(),
            Command::Bandage => self.battle.player_bandages(self.steps),
            Command::TakeWeapon => self.battle.player_takes(true, self.steps),
            Command::TakeRounds => self.battle.player_takes(false, self.steps),
            Command::ThrowGrenade(look) => self.battle.player_throws(look, self.steps),
            Command::SendSquad(squad, spot) => self.battle.send(squad, spot),
            Command::AttackWith(squad, spot) => self.battle.attack(squad, spot),
            Command::CallSquad(squad) => self.battle.follow(squad),
            Command::HoldFire(squad, holds) => self.battle.hold_fire(squad, holds),
            Command::KeepDown(squad, down) => self.battle.keep_down(squad, down),
            Command::HuntTank(squad) => self.battle.hunt(squad),
            Command::Answer(answer) => {
                if self.dispatches.answer != Some(answer) {
                    self.dispatches.answer = Some(answer);
                    self.report(self.truly(Claim::Received(answer)), 1);
                }
            }
            Command::Report { news, runners } => self.report(news, runners),
            Command::March(_)
            | Command::Judge(..)
            | Command::GiveOrder(_)
            | Command::SendReserve
            | Command::SendEngineers
            | Command::SendRadio(_)
            | Command::RemoveLeader
            | Command::ExecuteLeader => {}
        }
    }

    fn command_as_general(&mut self, command: Command) {
        match command {
            // A platoon can't be sent elsewhere by itself.
            Command::GiveOrder(
                Task::Defend(_)
                | Task::WithdrawTo(_)
                | Task::Attack(_)
                | Task::Patrol(_)
                | Task::SendPlatoon { .. },
            ) => {}
            Command::GiveOrder(task) => self.dispatches.give(task, self.steps, 1.0),
            Command::SendReserve if self.relations.has_a_reserve() => {
                self.dispatches.send_reserve(self.steps);
            }
            Command::SendEngineers => self.dispatches.send_engineers(self.steps),
            Command::SendRadio(help) => self.dispatches.send_radio(help, self.steps),
            Command::RemoveLeader => self.punish_leader(Punishment::Removal),
            Command::ExecuteLeader => self.punish_leader(Punishment::Execution),
            _ => {}
        }
    }

    /// Nobody is punished twice, or after they have fallen.
    fn punish_leader(&mut self, punishment: Punishment) {
        if !self.leader_can_be_punished() {
            return;
        }
        let guilty = self.leader_is_guilty();
        self.relations.punish_officer(punishment, guilty);
        let replacement_at = self.dispatches.arrives_after_a_march(self.steps);
        self.in_charge.is_punished(replacement_at);
    }

    pub fn leader_can_be_punished(&self) -> bool {
        !self.in_charge.awaits_a_replacement() && !self.battle.leader().fallen
    }

    /// Whether the AI Platoon Leader has lied or disobeyed since they took over.
    fn leader_is_guilty(&self) -> bool {
        let since = self.in_charge.since;
        let mut reports = self.dispatches.reports().iter();
        let lied = reports.any(|report| report.is_lie && report.written_at >= since);
        // What the platoon did before a Replacement came isn't their fault.
        let their_doing =
            since <= self.day.begins || self.left_line.is_some_and(|(at, _)| at >= since);
        let disobeyed = their_doing && self.judge().disobeyed();
        self.in_charge.officer.offended || lied || disobeyed
    }

    /// Moves the War on by one step. Returns whatever now needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        self.steps += 1;
        let now = self.steps;
        let mut alerts = Vec::new();
        let attack_ahead = self.battle.next_wave_at() == now + BARRAGE_BEFORE;
        if self.ending.is_none() && attack_ahead && self.shelling.prepare_attack(now) {
            alerts.push(Alert::ShellingBegan);
            self.soviet_guns_fire();
        }
        let landed = if self.battle.works.are_missing() && !self.battle.is_attacked() {
            self.shelling.is_lost_from_sight(now, &mut self.random);
            None
        } else {
            self.shelling.step(now, &mut self.random)
        };
        if landed.as_ref().is_some_and(|shell| shell.begins) {
            alerts.push(Alert::ShellingBegan);
            self.soviet_guns_fire();
        }
        if self.ending.is_none() {
            self.squads_make_up_their_minds(&mut alerts);
            self.in_charge.receive_replacement(
                now,
                self.relations.regard(),
                Officer::any,
                &mut self.random,
            );
            if now == 1 && self.leads_itself() && self.officer_refuses() {
                self.answer_for_themselves();
            }
            for written_at in self.dispatches.come_in_sight(now, IN_SIGHT) {
                self.battle.a_runner_comes(written_at, now);
            }
            self.fight(landed.map(|shell| shell.spot), &mut alerts);
            self.deliver_orders(&mut alerts);
            // What a Report asks for can only be sent once what was sent before has arrived.
            self.receive_detachments(&mut alerts);
            self.deliver_reports(&mut alerts);
            self.squad_hears(&mut alerts);
            self.soldier_serves(&mut alerts);
            self.watch_the_line();
            if self.day.in_the_sector {
                self.parts_from_the_soviets(&mut alerts);
            }
            self.ending = self.battle.ending(now >= self.day.ends);
            if self.day.in_the_sector && self.ending == Some(Ending::Held) && !self.is_at_its_post {
                self.ending = Some(Ending::GivenUp);
            }
            if self.has_left_for_good() {
                self.ending = Some(Ending::GivenUp);
            }
            if let Some(ending) = self.ending {
                self.ends(ending);
                alerts.push(Alert::BattleOver);
            }
        }
        let general_hears =
            |alert: &Alert| matches!(alert, Alert::ReportArrived | Alert::BattleOver);
        match self.post {
            // The rest happens at the front, out of the Branch General's sight.
            Post::BranchGeneral | Post::CorpsGeneral | Post::ArmyGeneral => {
                alerts.retain(general_hears)
            }
            Post::PlatoonLeader => alerts.retain(|alert| *alert != Alert::ReportArrived),
            Post::SquadLeader | Post::Soldier => {
                alerts.retain(|alert| !alert.is_for_the_platoon_leader());
            }
        }
        alerts
    }

    /// Someone has been seen to hit a man of his own side. The player and the Platoon Leader answer to
    /// those around them for that.
    fn own_man_is_hit(&mut self, by_the_player: bool, role: Role, what: OwnMan) {
        let Some(id) = self.own_man_was_hit(by_the_player, role, what) else {
            return;
        };
        if role == Role::Leader {
            let before = self.relations;
            self.relations.has_hit_an_own_man(what);
            self.trust_changes(&before, &[id]);
        } else if by_the_player && let Some(soldier) = &mut self.soldier {
            soldier.has_hit_an_own_man(what);
        } else if by_the_player && let Some(post) = &mut self.squad_post {
            post.relations.has_hit_an_own_man(what);
        }
    }

    /// The player's Squad Leader sees what they do, and sends them on jobs.
    fn soldier_serves(&mut self, alerts: &mut Vec<Alert>) {
        let Some(soldier) = &mut self.soldier else {
            return;
        };
        let news = soldier.step(&mut self.battle, self.steps, &mut self.random);
        for news in news {
            self.soldier_has_done(news);
            alerts.push(match news {
                SoldierNews::Sent(_) => Alert::JobGiven,
                SoldierNews::Done(_) => Alert::JobDone,
                SoldierNews::Dodged(_) => Alert::JobMissed,
                SoldierNews::Wandered => Alert::GetBack,
                SoldierNews::ToldToFire(_) => Alert::ToldToFire,
                SoldierNews::Ran => continue,
            });
        }
    }

    /// Orders go down to the player's squad, and its Reports go up.
    fn squad_hears(&mut self, alerts: &mut Vec<Alert>) {
        let before = self.squad_mail();
        let Some(post) = &mut self.squad_post else {
            return;
        };
        let now = self.steps;
        if self.battle.wants_something_else() {
            post.is_told(
                &mut self.battle,
                self.withdrawn,
                now,
                self.shelling.underway(),
            );
        }
        let news = post.step(&mut self.battle, now, self.shelling.underway());
        self.squad_has_mail(&before);
        for news in news {
            alerts.push(match news {
                SquadNews::OrderArrived => Alert::OrderArrived,
                SquadNews::HelpArrived => {
                    self.squad_is_helped();
                    Alert::HelpArrived
                }
            });
        }
    }

    fn ends(&mut self, ending: Ending) {
        self.ending = Some(ending);
        self.battle.count_the_missing();
        let verdict = self.judge_the_player(ending);
        self.verdict = Some(verdict);
        self.player_is_judged();
    }

    /// In the sector, a platoon that has lost its line goes on somewhere else, as long as someone leads
    /// it.
    fn parts_from_the_soviets(&mut self, alerts: &mut Vec<Alert>) {
        if self.battle.leader().fallen {
            return;
        }
        let parted = if self.battle.has_got_away() {
            Parted::GotAway
        } else if self.battle.is_broken_through() {
            if self.battle.anyone_holds() {
                Parted::Overrun
            } else {
                Parted::GotAway
            }
        } else {
            return;
        };
        self.battle.leader_learns_from_defeat();
        self.battle.is_left_alone();
        self.parted = Some(parted);
        alerts.push(match parted {
            Parted::Overrun => Alert::Overrun,
            Parted::GotAway => Alert::GotAway,
        });
    }

    /// In the sector, a platoon without a leader that has been away from its line for a while doesn't
    /// get it back.
    fn has_left_for_good(&self) -> bool {
        let left = self.left_line.map(|(at, _)| at);
        let is_led = !self.battle.leader().fallen;
        self.day.in_the_sector
            && !is_led
            && left.is_some_and(|at| self.steps >= at + COMES_BACK_WITHIN)
    }

    /// How long Headquarters waits for a Report before it demands one.
    fn patience(&self) -> u64 {
        if self.day.in_the_sector && self.battle.sight(self.steps).dark {
            PATIENCE_AT_NIGHT
        } else {
            PATIENCE
        }
    }

    /// The same War with a radio that is already broken.
    #[must_use]
    pub fn without_a_radio(mut self) -> Self {
        self.links.radio_is_broken = true;
        self
    }

    /// One step of the battle, and of what it does to the links with Headquarters.
    pub(crate) fn fight(&mut self, shell: Option<Spot>, alerts: &mut Vec<Alert>) {
        let now = self.steps;
        let radio_worked = self.radio_works();
        let radio_man_stood = self.battle.radio_man_stands();
        let mut events = self.battle.step(now, &mut self.random);
        let ours = self.our_shell.take();
        let bombs = std::mem::take(&mut self.bombs);
        for spot in ours.into_iter().chain(bombs.iter().map(|it| it.0)) {
            self.shelling.is_joined_by(now, spot, &mut self.random);
        }
        let shells = [
            (shell, false, Thing::SovietShells, None),
            (ours, true, Thing::GunsFired, None),
        ];
        let shells = shells
            .into_iter()
            .filter_map(|(spot, is_ours, whose, flight)| Some((spot?, is_ours, whose, flight)));
        let bombs = bombs
            .into_iter()
            .map(|(spot, is_ours, flight)| (spot, is_ours, Thing::BombsNear, Some(flight)));
        for (spot, is_ours, whose, flight) in shells.chain(bombs) {
            let (before, soviets) = (self.battle.alive(), self.battle.soviet_losses());
            events.extend(self.battle.shell_lands(spot, &mut self.random));
            self.shell_has_landed(whose);
            if is_ours {
                let hit = before - self.battle.alive();
                self.hit_by_our_guns += hit;
                if let Some(flight) = flight {
                    let soviets = self.battle.soviet_losses() - soviets;
                    self.hit_by_bombs.push((flight, [hit, soviets]));
                }
            }
            if self.links.shell_lands(spot) {
                self.dispatches.wire_is_cut(now);
                self.wire_changes(true);
                alerts.push(Alert::WireCut);
            }
        }
        for event in &events {
            if let Event::OwnManHit {
                by_the_player,
                role,
                what,
            } = *event
            {
                self.own_man_is_hit(by_the_player, role, what);
                if by_the_player {
                    alerts.push(match what {
                        OwnMan::Accident => Alert::OwnManHit,
                        OwnMan::Murder => Alert::OwnManMurdered,
                    });
                }
            }
        }
        let is_shelled = self.trace.has(Thing::UnderFire);
        let is_a_second = now.is_multiple_of(u64::from(Self::STEPS_PER_SECOND));
        if is_shelled || !events.is_empty() || is_a_second {
            self.squads_fare(&[]);
        }
        let platoon = self.trace.platoon();
        for event in &events {
            match event {
                Event::AttackBegan => alerts.push(Alert::AttackBegan),
                Event::AttackBeaten => alerts.push(Alert::AttackBeaten),
                Event::LeaderFell if self.is_in_a_squad() => {
                    let fell = self.is_hit(platoon, What::LeaderFalls);
                    let before = self.relations;
                    self.a_sergeant_takes_over();
                    let id = self.happens(platoon, What::SergeantTakesOver, [fell]);
                    self.trust_changes(&before, &[id]);
                    alerts.push(Alert::PlatoonLeaderFell);
                }
                Event::LeaderFell => {
                    self.player_falls(platoon);
                    self.leader_fell_at = Some(now);
                    alerts.push(Alert::LeaderFell);
                }
                Event::PlayerFell => {
                    let squad = self.battle.players_squad();
                    let led = squad.map_or(platoon, |squad| self.trace.squad(squad));
                    self.player_falls(led);
                    // The Platoon Leader tells the squad what to do from now on.
                    self.battle.passes_on(self.battle.wanted);
                    alerts.push(Alert::LeaderFell);
                }
                Event::RunnerFell(report) => {
                    self.dispatches.runner_fell(*report);
                    self.report_may_be_lost(*report);
                }
                Event::TankDestroyed => alerts.push(Alert::TankDestroyed),
                Event::BunkerLost => {
                    self.is_hit(platoon, What::BunkerIsLost);
                    alerts.push(Alert::BunkerLost);
                }
                Event::TankGunLost => {
                    self.is_hit(platoon, What::TankGunIsLost);
                    alerts.push(Alert::TankGunLost);
                }
                Event::MenRan => {
                    let squads = 0..self.battle.squads();
                    let men = squads.map(|squad| self.battle.men_running(squad)).sum();
                    self.is_hit(platoon, What::MenRun(men));
                    alerts.push(Alert::MenRan);
                }
                Event::SquadRan => alerts.push(Alert::SquadRan),
                Event::Halted | Event::OwnManHit { .. } => {}
                Event::PlayerHalted => alerts.push(Alert::Halt),
                Event::Delivered(Message::FromHeadquarters(written_at)) => {
                    self.dispatches.are_brought(*written_at, now);
                }
                Event::Delivered(message) => {
                    let post = self.squad_post.as_mut().expect("the player leads a squad");
                    post.is_brought(*message, now);
                }
                Event::MessageLost(message) => {
                    self.squad_message_is_lost(*message);
                    if let Some(post) = &mut self.squad_post {
                        post.is_lost(*message, now);
                    }
                }
                Event::RunnerPresumedDead => alerts.push(Alert::RunnerPresumedDead),
            }
        }
        let radio_man_fell = radio_man_stood && !self.battle.radio_man_is_alive();
        if radio_man_fell && self.random.chance(RADIO_IS_HIT_TOO) {
            self.links.radio_is_broken = true;
        }
        if radio_worked && !self.radio_works() {
            self.radio_changes(false);
            alerts.push(Alert::RadioLost);
        }
        self.trace.is_over(Thing::UnderFire);
        let at_work = self.battle.engineers_work(self.links.cut_at);
        if at_work.is_some_and(|craft| self.links.repair(craft)) {
            self.battle.engineers_have_repaired_it();
            self.wire_changes(false);
            alerts.push(Alert::WireRepaired);
        }
        if self.links.cut_at.is_none() && self.battle.engineers_go_back() {
            self.dispatches.engineers_are_back();
            self.engineers_have_left();
        }
        if self.leads_itself() {
            self.lead(events.contains(&Event::AttackBeaten));
            if alerts.contains(&Alert::WireCut) && !self.battle.engineer_stands() {
                self.asks_for(Claim::NeedEngineers);
                self.report(self.as_they_write(Claim::NeedEngineers), 1);
            }
            let missing = self.radio_help();
            let is_due = self.radio_request.is_due(missing, self.carrier(), now);
            if is_due && let Some(help) = missing {
                // Its man may have been lost where nobody fought man by man.
                self.knows_its_radio();
                self.asks_for(Claim::NeedRadio(help));
                self.report(self.as_they_write(Claim::NeedRadio(help)), 1);
            }
            self.trace.has_acted();
        }
    }

    /// Whether the platoon acts without the player.
    fn leads_itself(&self) -> bool {
        self.post != Post::PlatoonLeader || self.battle.leader().fallen
    }

    /// The platoon follows its Order as its leader's Temperament allows, but won't stay to be wiped
    /// out.
    fn lead(&mut self, attack_beaten: bool) {
        // With the player's squad in the sector, the platoon goes back once nobody is after it.
        let is_safe = self.is_in_a_squad() && self.day.in_the_sector && !self.battle.is_attacked();
        if is_safe {
            self.withdrawn = false;
        }
        if self.withdrawn {
            return;
        }
        if self.steps.is_multiple_of(u64::from(Self::STEPS_PER_SECOND)) {
            self.battle.squads_decide();
        }
        let (losses, finns) = (self.battle.losses(), self.battle.finns());
        let order = self.dispatches.order(self.steps);
        let leaves_at = match order.task {
            Task::HoldUntilNoon => Some(NOON),
            Task::Withdraw => order.arrives_at,
            Task::HoldUntilDark
            | Task::Hold
            | Task::SendReport
            | Task::Defend(_)
            | Task::WithdrawTo(_)
            | Task::Attack(_)
            | Task::Patrol(_)
            | Task::SendPlatoon { .. } => None,
        };
        if !is_safe && self.in_charge.leaves(self.steps, leaves_at, losses, finns) {
            self.withdrawn = true;
            self.battle.withdraw();
            self.goes_back(leaves_at.is_some());
            self.report(self.as_they_write(Claim::Withdrawing), 1);
        } else if attack_beaten {
            self.asks_for(Claim::Holding);
            self.report(self.as_they_write(self.claim_after_an_attack()), 1);
        }
    }

    /// The AI Platoon Leader has the platoon go back.
    pub(crate) fn goes_back(&mut self, is_ordered: bool) {
        let platoon = self.trace.platoon();
        let why = [
            Thing::Order(platoon),
            Thing::Fight(platoon),
            Thing::Blows,
            Thing::Nerves(platoon),
        ];
        // A player who led it might have stayed, whatever the platoon has lost.
        let leader = (self.post == Post::PlatoonLeader).then_some(Thing::PlayerFell);
        let why = why.into_iter().chain(leader);
        let because = self.trace.why_all(why);
        let what = What::Withdraws { is_ordered };
        let id = self.trace.happens(self.steps, platoon, what, because);
        self.trace.acts_on([id]);
    }

    fn claim_after_an_attack(&self) -> Claim {
        self.in_charge
            .claim_after_an_attack(self.battle.losses(), self.battle.finns())
    }

    /// This claim with the losses that whoever the player leads has had.
    pub fn truly(&self, claim: Claim) -> News {
        let post = self.squad_post.as_ref();
        News {
            claim,
            losses: post.map_or(self.battle.losses(), |post| post.losses(&self.battle)),
        }
    }

    fn as_they_write(&self, claim: Claim) -> News {
        self.in_charge.writes(claim, self.battle.losses())
    }

    fn officer_refuses(&mut self) -> bool {
        self.in_charge
            .is_against_it(self.relations.regard(), &mut self.random)
    }

    /// The AI Platoon Leader says openly that they won't follow the Order.
    fn answer_for_themselves(&mut self) {
        self.in_charge.refuses = true;
        self.dispatches.answer = Some(Answer::Refuse);
        let platoon = self.trace.platoon();
        let because = [Thing::Order(platoon), Thing::Regard(platoon)];
        let because = self.trace.why_all(because);
        let task = self.dispatches.order(self.steps).task;
        let what = What::Refuses(task);
        let id = self.trace.happens(self.steps, platoon, what, because);
        self.trace.acts_on([id]);
        self.report(self.as_they_write(Claim::Received(Answer::Refuse)), 1);
    }

    /// Sends a Report by the best carrier there is. On foot, it needs someone to run.
    fn report(&mut self, news: News, runners: usize) {
        let conditions = self.conditions();
        let runners = runners.min(self.battle.possible_runners());
        if conditions.carrier == Carrier::Runner && runners == 0 {
            return;
        }
        let truth = self.battle.losses();
        let false_claim = match news.claim {
            Claim::Holding => !self.battle.anyone_holds() || !self.is_at_its_post,
            Claim::NeedEngineers => self.links.cut_at.is_none(),
            Claim::NeedRadio(help) => self.radio_help() != Some(help),
            Claim::NeedSupplies => !self.runs_short,
            _ => false,
        };
        let is_lie = if self.leads_itself() {
            // A Temperament that colours a Report isn't lying.
            self.in_charge.lies_about(news.claim, truth)
        } else {
            false_claim || news.losses != truth
        };
        let killed = self
            .dispatches
            .report(news, truth, 0, is_lie, runners, conditions);
        if conditions.carrier == Carrier::Radio {
            self.battle.a_message_goes_by_radio();
        }
        self.has_written();
        let report = self.dispatches.reports().len() - 1;
        let back_at = self.steps + self.links.location.runner_overdue();
        self.battle.send_runners(report, &killed, back_at);
    }

    fn conditions(&self) -> Conditions {
        Conditions {
            now: self.steps,
            carrier: self.carrier(),
            trip: self.links.location.trip(),
            shelling: self.shelling.underway(),
            attack: self.battle.attack_underway(),
            care: self.in_charge.reporting(),
            on_the_radio: self.battle.on_the_radio(),
        }
    }

    fn deliver_orders(&mut self, alerts: &mut Vec<Alert>) {
        if self.post != Post::BranchGeneral
            && self.steps - self.dispatches.last_contact(self.steps).max(self.led_since)
                >= self.patience()
        {
            self.dispatches.give(Task::SendReport, self.steps, 1.0);
            let platoon = self.trace.platoon();
            let silence = [Thing::Wrote(platoon), Thing::Told(platoon), Thing::Day];
            let because = self.trace.why_all(silence);
            self.order_is_given(Who::General, because);
        }
        self.orders_arrive(alerts);
    }

    fn orders_arrive(&mut self, alerts: &mut Vec<Alert>) {
        if !self.dispatches.orders_move(self.steps) {
            return;
        }
        let arriving = self.dispatches.move_orders(self.conditions());
        let arrived = self.orders_have_moved();
        for (mut order, id) in arriving.into_iter().zip(arrived) {
            order.event = Some(id);
            self.trace.acts_on([id]);
            self.receive(order, alerts);
        }
        self.trace.has_acted();
    }

    fn receive(&mut self, order: Order, alerts: &mut Vec<Alert>) {
        let demand = order.task == Task::SendReport;
        // An old Order that was overtaken by a newer one changes nothing.
        let counts = !demand && self.dispatches.order(self.steps) == order;
        if counts {
            self.dispatches.answer = self.leads_itself().then_some(Answer::Obey);
            self.in_charge.refuses = false;
        }
        if !self.leads_itself() {
            alerts.push(if demand {
                Alert::ReportDemanded
            } else {
                Alert::OrderArrived
            });
        } else if demand {
            let claim = if self.withdrawn {
                Claim::Withdrawing
            } else {
                self.claim_after_an_attack()
            };
            self.report(self.as_they_write(claim), 1);
        } else if counts && !self.withdrawn && self.officer_refuses() {
            self.answer_for_themselves();
        } else {
            let answer = self.in_charge.answer();
            self.report(self.as_they_write(Claim::Received(answer)), 1);
        }
    }

    fn deliver_reports(&mut self, alerts: &mut Vec<Alert>) {
        for number in 0..self.dispatches.reports().len() {
            let report = self.dispatches.reports()[number];
            if report.arrives_at != self.steps || report.is_lost() {
                continue;
            }
            self.report_has_arrived(number);
            alerts.push(Alert::ReportArrived);
            if self.post != Post::BranchGeneral {
                self.headquarters_reads(&report, alerts);
            }
        }
        self.trace.has_acted();
    }

    /// With the player at the front, Headquarters decides by itself. It believes what it reads until
    /// it catches a lie, and it won't back a refusal.
    fn headquarters_reads(&mut self, report: &Report, alerts: &mut Vec<Alert>) {
        let now = self.steps;
        if !self.caught_lying && self.dispatches.exposes_a_lie(report, now) {
            self.caught_lying = true;
            let platoon = self.trace.platoon();
            let told = self.trace.why(Thing::Told(platoon));
            let what = What::CatchesALie(platoon);
            let id = self.trace.happens(now, Who::General, what, told);
            self.trace.is_because(Thing::Caught, [id]);
            alerts.push(Alert::CaughtLying);
        }
        if self.caught_lying {
            return;
        }
        let mut orders = self.dispatches.orders().iter();
        let told_to_leave =
            orders.any(|order| order.task == Task::Withdraw && !self.presumed_lost(order));
        if report.read.losses * 2 >= self.battle.finns() && !told_to_leave {
            self.dispatches.give(Task::Withdraw, now, 1.0);
            let told = self.trace.why(Thing::Told(self.trace.platoon()));
            self.order_is_given(Who::General, told);
        }
        let platoon = self.trace.platoon();
        if self.dispatches.heard_a_refusal(now) {
            return;
        }
        match report.read.claim {
            Claim::NeedHelp => {
                let enough = self.relations.losses_worth_a_reserve();
                if enough.is_some_and(|enough| report.read.losses >= enough) {
                    if self.dispatches.reserve().is_none() {
                        self.help_is_sent(Thing::Reserve, What::SendsTheReserve(platoon));
                    }
                    self.dispatches.send_reserve(now);
                }
            }
            Claim::NeedEngineers if self.relations.gets_support() => {
                if self.dispatches.engineers().is_none() {
                    self.help_is_sent(Thing::Engineers, What::SendsEngineers(platoon));
                }
                self.dispatches.send_engineers(now);
            }
            Claim::NeedSupplies if self.relations.gets_support() => self.gets_supplies = true,
            Claim::NeedRadio(help) if self.relations.gets_support() => {
                let sent = self.dispatches.radio();
                if sent.is_none_or(|(sent, _)| sent.arrives_at <= now) {
                    self.help_is_sent(Thing::Radio, What::SendsRadio(platoon, help));
                }
                self.dispatches.send_radio(help, now);
            }
            _ => {}
        }
    }

    fn receive_detachments(&mut self, alerts: &mut Vec<Alert>) {
        let arrives_now = |sent: Option<crate::Detachment>| {
            sent.is_some_and(|sent| sent.arrives_at == self.steps)
        };
        let (reserve, engineers) = (
            arrives_now(self.dispatches.reserve()),
            arrives_now(self.dispatches.engineers()),
        );
        let had_radio = self.radio_works();
        if reserve {
            // Whatever has changed before isn't because of them.
            self.squads_fare(&[]);
            self.reserve_came = self.battle.reserve_arrives(&mut self.random);
            let men = self.reserve_came;
            let id = self.help_is_there(Thing::Reserve, What::IsSupplied { men });
            self.squads_fare(&[id]);
            self.trace.is_also_because(Thing::Blows, id);
            self.trace.acts_on([id]);
            if self.withdrawn {
                self.battle.withdraw();
            }
            if self.leads_itself() {
                self.report(self.as_they_write(Claim::ReserveArrived), 1);
            }
            self.trace.has_acted();
            alerts.push(Alert::ReserveArrived);
        }
        if let Some(help) = self.dispatches.radio_arriving(self.steps) {
            if help.brings_a_man() {
                self.battle.radio_man_arrives(&mut self.random);
                self.dispatches.men_join(1);
                alerts.push(Alert::RadioManArrived);
            }
            if help.brings_a_radio() {
                self.links.radio_is_broken = false;
            }
        }
        if !had_radio && self.radio_works() {
            self.radio_changes(true);
            alerts.push(Alert::RadioRecovered);
        }
        if engineers {
            self.battle.engineers_arrive();
            self.help_is_there(Thing::Engineers, What::EngineersArrive);
            alerts.push(Alert::EngineersArrived);
        }
    }

    /// Notes when the platoon leaves the line, and forgets it if anyone goes back.
    fn watch_the_line(&mut self) {
        if self.battle.anyone_holds() && self.is_at_its_post {
            self.left_line = None;
        } else if self.steps < self.due_at {
            // It is still on the way.
        } else if self.left_line.is_none() && self.battle.anyone_left() {
            self.left_line = Some((self.steps, self.dispatches.order(self.steps).task));
            self.men_ran = self.battle.has_run();
        }
    }

    /// The truth about what the player led, once the day is over.
    pub fn roll_call(&self) -> Option<RollCall> {
        self.ending?;
        let platoon = self.judge();
        Some(match (&self.squad_post, &self.soldier) {
            (Some(post), _) => post.roll_call(&self.battle, platoon.reason_served),
            (None, Some(soldier)) => soldier.roll_call(),
            (None, None) => platoon,
        })
    }

    /// The truth so far.
    fn judge(&self) -> RollCall {
        let reports = self.dispatches.reports().iter();
        RollCall {
            deed: self.deed(),
            reason_served: self.reason_served(),
            lies: reports.filter(|report| report.is_lie).count(),
            ignored_demands: self.ignored_demands(),
        }
    }

    fn judge_the_player(&mut self, ending: Ending) -> Verdict {
        let losses = self.battle.losses() as f32 / self.battle.finns() as f32;
        let roll_call = self.judge();
        self.in_charge.officer.offended = self.leads_itself() && self.leader_is_guilty();
        match self.post {
            Post::BranchGeneral | Post::CorpsGeneral | Post::ArmyGeneral => {
                Relations::judge_general(ending, losses)
            }
            Post::SquadLeader => {
                let post = self.squad_post.as_mut().expect("the player leads a squad");
                post.is_judged(&self.battle, roll_call.reason_served, &mut self.random)
            }
            Post::Soldier => {
                let soldier = self.soldier.as_mut().expect("the player is a soldier");
                soldier.is_judged(&mut self.random)
            }
            // The dead aren't punished.
            Post::PlatoonLeader if self.battle.leader().fallen => Verdict::NOTHING,
            Post::PlatoonLeader => self
                .relations
                .judge_leader(roll_call, losses, &mut self.random),
        }
    }

    pub fn relations(&self) -> &Relations {
        &self.relations
    }

    /// What the day has changed for the player, once it is over.
    pub fn verdict(&self) -> Option<Verdict> {
        self.verdict
    }

    /// The same for the player as the leader of a squad, while they are one.
    pub fn player_verdict(&self) -> Option<Verdict> {
        if self.is_in_a_squad() {
            self.verdict_in_the_squad()
        } else {
            self.verdict
        }
    }

    /// Whether this squad is still making up its mind about a command.
    pub fn hesitates(&self, squad: usize) -> bool {
        let mut waiting = self.hesitating.iter();
        waiting.any(|(_, command, _)| command.is_for(squad))
    }

    fn deed(&self) -> Deed {
        if self.battle.leader().has_murdered {
            return Deed::Murdered;
        }
        let order = self.dispatches.order(self.steps);
        let left_too_early = match self.left_line {
            Some((
                at,
                Task::HoldUntilDark
                | Task::Hold
                | Task::Defend(_)
                | Task::Attack(_)
                | Task::WithdrawTo(_),
            )) => Some(at),
            Some((at, Task::HoldUntilNoon)) if at < NOON => Some(at),
            _ => None,
        };
        let overrun = self.ending == Some(Ending::Overrun);
        if left_too_early.is_some() && self.men_ran || overrun && self.battle.has_run() {
            return Deed::MenRan;
        }
        let held_until = match self.left_line {
            Some((at, _)) => Some(at),
            None => self.battle.anyone_left().then_some(self.steps),
        };
        let told_to_leave_at = match order.task {
            Task::Withdraw => order.arrives_at,
            Task::HoldUntilNoon => order.arrives_at.map(|at| at.max(NOON)),
            Task::HoldUntilDark
            | Task::Hold
            | Task::SendReport
            | Task::Defend(_)
            | Task::WithdrawTo(_)
            | Task::Attack(_)
            | Task::Patrol(_)
            | Task::SendPlatoon { .. } => None,
        };
        let stayed_too_long = told_to_leave_at
            .map(|told| told + TIME_TO_LEAVE)
            .filter(|latest| held_until >= Some(*latest));
        let Some(disobeyed_at) = left_too_early.or(stayed_too_long) else {
            return Deed::Obeyed;
        };
        // Whatever they answer afterwards comes too late to make it open.
        match self.dispatches.answer_before(disobeyed_at) {
            Some(Answer::Improvise) => Deed::Improvised,
            Some(Answer::Refuse) => Deed::RefusedOpenly,
            Some(Answer::Obey) | None => Deed::DisobeyedInSecret,
        }
    }

    /// Holding buys time for those behind the line, and withdrawing saves the men.
    fn reason_served(&self) -> bool {
        match self.dispatches.order(self.steps).task {
            Task::Withdraw => self.battle.losses() * 2 < self.battle.finns(),
            Task::HoldUntilNoon => self.steps >= NOON,
            Task::HoldUntilDark
            | Task::Hold
            | Task::SendReport
            | Task::Defend(_)
            | Task::WithdrawTo(_)
            | Task::Attack(_)
            | Task::Patrol(_)
            | Task::SendPlatoon { .. } => self.steps >= self.day.ends && self.is_at_its_post,
        }
    }

    fn ignored_demands(&self) -> usize {
        let reports = self.dispatches.reports();
        let ignored = |asked: &u64| {
            let in_time = *asked..=asked + HOUR;
            let was_there = self
                .leader_fell_at
                .is_none_or(|fell| !in_time.contains(&fell));
            let answered = reports
                .iter()
                .any(|report| in_time.contains(&report.written_at));
            let was_led = *asked >= self.led_since;
            *in_time.end() <= self.steps && was_there && was_led && !answered
        };
        let orders = self.dispatches.orders().iter();
        orders
            .filter(|order| order.task == Task::SendReport)
            .filter_map(|order| order.arrives_at)
            .filter(ignored)
            .count()
    }

    pub fn post(&self) -> Post {
        self.post
    }

    /// Steps taken since the War began.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    pub fn unix_time(&self) -> i64 {
        self.unix_time_at(self.steps)
    }

    /// Local time after this many steps of this day.
    pub fn unix_time_at(&self, steps: u64) -> i64 {
        if self.day.in_the_sector {
            self.dispatches.land().unix_time(steps)
        } else {
            unix_time(self.relations.day, steps)
        }
    }

    pub fn battlefield(&self) -> &Battlefield {
        &self.battlefield
    }

    /// Whether the platoon's company runs short of something, which its leader can ask for.
    pub fn runs_short(&self) -> bool {
        self.runs_short
    }

    /// What its company still has for it, and whether that is too little.
    pub(crate) fn can_get(&mut self, rations: Rations, runs_short: bool) {
        self.battle.rations = rations;
        self.runs_short = runs_short;
    }

    /// Whether the General has just decided to send the company its supplies first.
    pub(crate) fn asked_for_supplies(&mut self) -> bool {
        std::mem::take(&mut self.gets_supplies)
    }

    /// New men have come on a truck.
    pub(crate) fn new_men_arrive(&mut self, men: usize) {
        // Whatever has changed before isn't because of them.
        self.squads_fare(&[]);
        self.battle.new_men_arrive(men, &mut self.random);
        self.dispatches.men_join(men);
        let id = self.help_is_there(Thing::NewMen, What::IsSupplied { men });
        self.squads_fare(&[id]);
        self.trace.is_also_because(Thing::Blows, id);
    }

    /// How many men the reserve brought when it last came.
    pub(crate) fn reserve_came(&self) -> usize {
        self.reserve_came
    }

    pub(crate) fn dispatches_mut(&mut self) -> &mut Dispatches {
        &mut self.dispatches
    }

    pub(crate) fn squad_post_mut(&mut self) -> &mut SquadPost {
        self.squad_post.as_mut().expect("the player leads a squad")
    }

    pub fn battle(&self) -> &Battle {
        &self.battle
    }

    /// Its division holds another line, with other Headquarters.
    pub(crate) fn moves_to(&mut self, land: Land) {
        self.dispatches.moves_to(land);
    }

    pub fn dispatches(&self) -> &Dispatches {
        &self.dispatches
    }

    /// Whether the runner with this Order should have been back by now.
    pub fn presumed_lost(&self, order: &Order) -> bool {
        let overdue_at = order.leaves_at + self.links.location.runner_overdue();
        order.arrives_at.is_none() && self.steps >= overdue_at
    }

    pub fn location(&self) -> Location {
        self.links.location
    }

    /// What would carry a Report right now.
    pub fn carrier(&self) -> Carrier {
        self.links.carrier(self.battle.radio_man_stands())
    }

    /// What it takes to get the radio working, if it doesn't.
    pub fn radio_help(&self) -> Option<RadioHelp> {
        self.links.radio_help(self.battle.radio_man_stands())
    }

    pub fn radio_works(&self) -> bool {
        self.links.radio_works(self.battle.radio_man_stands())
    }

    /// Where the telephone wire is cut, if it is.
    pub fn wire_cut_at(&self) -> Option<Spot> {
        self.links.cut_at
    }

    /// The AI Platoon Leader, as Headquarters knows them.
    pub fn officer(&self) -> Officer {
        self.in_charge.officer
    }

    pub fn temperament(&self) -> Temperament {
        self.officer().temperament
    }

    /// A number that picks the line of their service record to show.
    pub fn service_record(&self) -> u64 {
        self.officer().service_record
    }

    /// How the day ended, or nothing while the fight goes on.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// Every crater that has been left so far, the newest last.
    pub fn craters(&self) -> &[Crater] {
        self.shelling.craters()
    }

    /// It begins on ground where others have fought before, and they measured it from there.
    pub(crate) fn finds_the_craters_of(&mut self, last: &Self, from: &Site, to: &Site) {
        self.shelling.has_craters(last.craters().to_vec());
        self.shelling.is_measured_from(from, to);
    }
}

impl Alert {
    /// A Squad Leader doesn't hear of these.
    fn is_for_the_platoon_leader(self) -> bool {
        matches!(
            self,
            Self::WireCut
                | Self::WireRepaired
                | Self::RadioLost
                | Self::RadioRecovered
                | Self::RunnerPresumedDead
                | Self::EngineersArrived
                | Self::NewMenArrived
                | Self::CaughtLying
                | Self::ReportArrived
        )
    }
}

impl Command {
    fn is_overtaken_by(&self, (squad, about): (usize, About)) -> bool {
        self.for_a_squad().is_some_and(|(its, earlier)| {
            let ends_the_hunt = (earlier, about) == (About::Tanks, About::Going);
            its == squad && (earlier == about || ends_the_hunt)
        })
    }

    fn is_for(&self, squad: usize) -> bool {
        self.for_a_squad().is_some_and(|(its, _)| its == squad)
    }

    /// The squad that this tells what to do, and what about.
    fn for_a_squad(&self) -> Option<(usize, About)> {
        match self {
            Self::SendSquad(squad, _) | Self::AttackWith(squad, _) | Self::CallSquad(squad) => {
                Some((*squad, About::Going))
            }
            Self::HoldFire(squad, _) => Some((*squad, About::Waiting)),
            Self::KeepDown(squad, _) => Some((*squad, About::Shooting)),
            Self::HuntTank(squad) => Some((*squad, About::Tanks)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum About {
    Going,
    Shooting,
    Waiting,
    Tanks,
}

/// Local time in seconds from 1970, this many steps into a day of the War.
pub(crate) fn unix_time(day: u32, steps: u64) -> i64 {
    let days_before = i64::from(day) * FROM_ONE_DAY_TO_THE_NEXT;
    START + days_before + (steps / u64::from(War::STEPS_PER_SECOND)).cast_signed()
}

/// How many steps a length of time in the War takes.
pub(crate) const fn steps_in(seconds: u64) -> u64 {
    seconds * War::STEPS_PER_SECOND as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Point;

    #[test]
    fn an_order_that_a_newer_one_has_overtaken_is_not_why_the_squad_acts() {
        let mut war = crate::Front::of_a_squad_leader(2).war;
        let mut battle = war.battle.clone();
        let squad = war.trace.squad(battle.led.unwrap());
        let before = war.squad_mail();
        for _ in 0..2 {
            war.squad_post_mut().is_told(&mut battle, false, 0, false);
        }
        war.squad_has_mail(&before);
        let before = war.squad_mail();
        let mut why = Vec::new();
        for (number, now) in [(2, 10), (1, 20)] {
            war.steps = now;
            let order = Message::ToTheSquad(number);
            war.squad_post_mut().is_brought(order, now);
            war.squad_has_mail(&before);
            why.push(war.trace.why(Thing::Order(squad)));
        }
        let arrived = war.trace.all();
        let arrived = arrived.filter(|(_, it)| matches!(it.what, What::SquadOrderArrives(_)));
        let arrived: Vec<_> = arrived.map(|(id, _)| id).collect();
        assert_eq!(arrived.len(), 2);
        assert_eq!(why, [[arrived[0]], [arrived[0]]]);
    }

    #[test]
    fn headquarters_orders_a_withdrawal_again_once_its_runner_is_presumed_dead() {
        for seed in 0..20 {
            let mut war = War::new(seed, Post::PlatoonLeader);
            let half = war.battle.finns() / 2 + 1;
            let mut men = war.battle.fighters.iter_mut().rev();
            men.by_ref().take(half).for_each(|man| man.fallen = true);
            let losses = war.battle.losses();
            let news = News {
                claim: Claim::Holding,
                losses,
            };
            war.command(Command::Report { news, runners: 1 });
            let mut report = *war.dispatches.reports().last().expect("it was just sent");
            report.read = news;
            let withdrawals = |war: &War| {
                let orders = war.dispatches.orders().iter();
                orders.filter(|it| it.task == Task::Withdraw).count()
            };
            war.headquarters_reads(&report, &mut Vec::new());
            assert_eq!(withdrawals(&war), 1);
            let leaves_at = war.dispatches.orders().last().unwrap().leaves_at;
            let overdue_at = leaves_at + war.links.location.runner_overdue();
            for (now, given) in [(leaves_at, 1), (overdue_at - 1, 1), (overdue_at, 2)] {
                war.steps = now;
                war.headquarters_reads(&report, &mut Vec::new());
                assert_eq!(withdrawals(&war), given, "{seed} {now}");
            }
        }
    }

    #[test]
    fn help_with_the_radio_arrives_even_if_more_is_asked_for_at_that_moment() {
        let mut war = War::new(1, Post::PlatoonLeader);
        war.links.radio_is_broken = true;
        war.dispatches.send_radio(RadioHelp::Radio, 0);
        let (sent, _) = war.dispatches.radio().unwrap();
        // One of these Reports is read on the step on which the radio arrives.
        let claim = Claim::NeedRadio(RadioHelp::Radio);
        let is_read_then = |report: &Report| report.arrives_at == sent.arrives_at;
        war.steps = 1;
        while !war.dispatches.reports().iter().any(is_read_then) {
            war.steps = war.steps % sent.arrives_at + 1;
            let conditions = war.conditions();
            war.dispatches
                .report(war.truly(claim), 0, 0, false, 1, conditions);
        }
        war.steps = sent.arrives_at - 1;
        assert!(!war.radio_works());
        war.step();
        assert_eq!(war.radio_help(), None);
    }

    #[test]
    fn headquarters_sends_supplies_first_to_whoever_asks_unless_they_are_punished() {
        for (punishment, gets) in [(None, true), (Some(Punishment::WorseSupport), false)] {
            let mut relations = Relations::new(1);
            relations.punishment = punishment;
            let mut war = War::on(1, Post::PlatoonLeader, relations);
            let news = News {
                claim: Claim::NeedSupplies,
                losses: 0,
            };
            war.command(Command::Report { news, runners: 1 });
            let hours = steps_in(60 * 60);
            let asked = (0..hours).any(|_| {
                war.step();
                war.asked_for_supplies()
            });
            assert_eq!(asked, gets, "{punishment:?}");
            assert!(!war.asked_for_supplies());
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

        #[test]
        fn a_hunt_goes_on_after_the_same_tank_wherever_the_ground_is_measured_from(
            seed in 0..64_u64,
            (east, north) in (-900.0..900.0_f32, -900.0..900.0_f32),
            facing in 0.0..std::f32::consts::TAU,
            (x, z) in (-60.0..60.0_f32, 10.0..60.0_f32),
        ) {
            let mut war = crate::Front::at_a_post(seed, Post::Soldier).war;
            let me = war.battle.player_index();
            let here = war.battle.fighters[me].spot;
            war.battle.fighters[me].charges = 1;
            let mut tank = crate::tank::Tank::new(0.0, 0);
            tank.spot = Spot::new(here.x + x, here.z - z);
            war.battle.tanks = vec![tank];
            let soldier = war.soldier.as_mut().unwrap();
            soldier.relations.standing = 0;
            let now = 1_000_000;
            soldier.step(&mut war.battle, now, &mut war.random);
            proptest::prop_assert_eq!(soldier.job().unwrap().kind, crate::JobKind::HuntTank);

            let land = crate::Land::summa();
            let from = Site::in_the_country(land, Point { east: 0.0, north: 0.0 }, 0.0);
            let to = Site::in_the_country(land, Point { east, north }, facing);
            war.is_measured_from(&from, &to, Works::on(to));
            let soldier = war.soldier.as_mut().unwrap();
            soldier.step(&mut war.battle, now + 1, &mut war.random);
            let after = soldier.job().map(|job| job.to);
            proptest::prop_assert_eq!(after, Some(war.battle.tanks[0].spot));
        }

        #[test]
        fn a_platoon_leader_is_replaced_once_he_falls_or_is_removed_and_a_squad_only_sees_him_fall(
            seed in 0..64_u64,
            which in 0..3_usize,
            fell in proptest::prelude::any::<bool>(),
            harsh in 0..5_usize,
        ) {
            let post = [Post::PlatoonLeader, Post::SquadLeader, Post::Soldier][which];
            let mut war = crate::Front::at_a_post(seed, post).war;
            let punishment = [
                None,
                Some(Punishment::Warning),
                Some(Punishment::WorseSupport),
                Some(Punishment::Removal),
                Some(Punishment::Execution),
            ][harsh];
            war.verdict = Some(Verdict { punishment, ..Verdict::NOTHING });
            war.battle.fighters[0].fallen = fell;
            let is_removed = post == Post::PlatoonLeader && harsh >= 3;
            proptest::prop_assert_eq!(war.is_followed_by_a_replacement(), fell || is_removed);
        }

        #[test]
        fn a_platoon_that_withdrew_goes_back_once_nobody_is_after_it(
            seed in 0..64_u64,
            serves in proptest::prelude::any::<bool>(),
            is_attacked in proptest::prelude::any::<bool>(),
        ) {
            let post = if serves { Post::Soldier } else { Post::SquadLeader };
            let mut war = crate::Front::at_a_post(seed, post).war;
            war.withdrawn = true;
            if is_attacked {
                let soviets = crate::platoon::Attackers::new(20, 0);
                war.battle.will_be_attacked(war.steps + 1_000, soviets);
            }
            war.lead(false);
            proptest::prop_assert_eq!(war.withdrawn, is_attacked);
        }

        #[test]
        fn only_a_soldier_has_a_duty_and_it_is_what_his_squad_was_told(
            seed in 0..64_u64,
            which in 0..3_usize,
            (keeps_down, holds_fire) in proptest::prelude::any::<(bool, bool)>(),
            (has_a_job, leaves) in proptest::prelude::any::<(bool, bool)>(),
            place in proptest::option::of((-50.0_f32..50.0, -50.0_f32..50.0)),
        ) {
            use crate::battle::Task as SquadIs;
            let place = place.map(|(x, z)| Spot::new(x, z));
            let post = [Post::PlatoonLeader, Post::SquadLeader, Post::Soldier][which];
            let mut war = crate::Front::at_a_post(seed, post).war;
            // The other squads are told the opposite.
            war.battle.down.fill(!keeps_down);
            war.battle.holds_fire.fill(!holds_fire);
            for squad in 0..crate::battle::SQUADS {
                war.battle.wants(squad, place.map_or(SquadIs::Hold(Spot::new(99.0, 99.0)), |_| SquadIs::Follow));
            }
            war.withdrawn = leaves;
            if let Some(squad) = war.battle.served_in() {
                (war.battle.down[squad], war.battle.holds_fire[squad]) = (keeps_down, holds_fire);
                war.battle.wants(squad, place.map_or(SquadIs::Follow, SquadIs::Hold));
            }
            if let Some(soldier) = &mut war.soldier {
                let random = &mut SeededRandom::new(seed);
                for _ in 0..200 {
                    if has_a_job && soldier.job().is_none() {
                        soldier.next_job_at = war.steps;
                        soldier.step(&mut war.battle, war.steps, random);
                    }
                }
            }
            let duty = war.duty();
            proptest::prop_assert_eq!(duty.is_some(), post == Post::Soldier);
            if let Some(duty) = duty {
                let soldier = war.soldier_post().unwrap();
                proptest::prop_assert_eq!(duty.standing, soldier.standing());
                proptest::prop_assert_eq!(duty.job.is_some(), has_a_job);
                proptest::prop_assert_eq!(duty.job, soldier.job().copied());
                let task = match place {
                    Some(place) if leaves => SquadTask::Withdraw(place),
                    Some(place) => SquadTask::Hold(place),
                    None => SquadTask::Follow,
                };
                proptest::prop_assert_eq!(duty.task, task);
                proptest::prop_assert_eq!((duty.keeps_down, duty.holds_fire), (keeps_down, holds_fire));
            }
        }
    }
}
