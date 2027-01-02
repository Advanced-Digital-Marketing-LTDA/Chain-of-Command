//! Who the player is, what they do in first person and what they hear as the leader of a squad.

use godot::prelude::*;
use simulation::{
    Arm, Command, Gait, Hold, JobKind, Kit, Look, Post, Seat, Session, Spot, SquadPost,
    SquadReport, SquadTask, Trade, War,
};

use crate::{WarSession, claim_name, count, land, map, mood_name, seasoning_name, whole};

pub const POSTS: [Post; 6] = [
    Post::ArmyGeneral,
    Post::CorpsGeneral,
    Post::BranchGeneral,
    Post::PlatoonLeader,
    Post::SquadLeader,
    Post::Soldier,
];

pub fn post_name(post: Post) -> &'static str {
    match post {
        Post::ArmyGeneral => "army_general",
        Post::CorpsGeneral => "corps_general",
        Post::BranchGeneral => "general",
        Post::PlatoonLeader => "platoon_leader",
        Post::SquadLeader => "squad_leader",
        Post::Soldier => "soldier",
    }
}

fn is_a_corps_general(post: &GString) -> bool {
    crate::by_name(post, &POSTS, post_name) == Post::CorpsGeneral
}

#[godot_api(secondary)]
impl WarSession {
    /// The player's Post: army_general, corps_general, general, platoon_leader, squad_leader or soldier.
    #[func]
    fn post(&self) -> GString {
        post_name(self.session.post()).into()
    }

    /// The company of the platoon that is fought man by man, and which of its platoons it is.
    #[func]
    fn own_platoon(&self) -> Vector2i {
        let (unit, index) = self.session.front().platoon();
        Vector2i::new(count(unit), count(index))
    }

    /// The squad that the player leads or serves in, or -1.
    #[func]
    pub fn own_squad(&self) -> i32 {
        let battle = self.session.war().battle();
        let squad = battle.led_in_person().or(battle.served_in());
        squad.map_or(-1, count)
    }

    /// Whether the player can become the holder of this Post now: the general of a corps, the general, the
    /// leader of a platoon or of a squad in it, or a soldier of a squad, by the numbers of its company, the
    /// platoon and the squad.
    #[func]
    fn can_take(&self, post: GString, platoon: Vector2i, squad: i32) -> bool {
        if is_a_corps_general(&post) {
            return self.session.front().where_to_take_a_corps().is_some();
        }
        self.seat(&post, platoon, squad).is_some()
    }

    /// Becomes them in the same battle, and pauses it. Whoever becomes a Corps General leads the corps of
    /// their division, or another one if it has none.
    #[func]
    fn take(&mut self, post: GString, platoon: Vector2i, squad: i32) {
        if is_a_corps_general(&post) {
            if let Some(division) = self.session.front().where_to_take_a_corps() {
                self.session.take_in(division, Seat::CorpsGeneral);
            }
            return;
        }
        if let Some(seat) = self.seat(&post, platoon, squad) {
            self.session.take(seat);
        }
    }

    /// Where the player is, as x and z.
    #[func]
    pub fn player_spot(&self) -> Vector2 {
        let player = self.session.war().battle().player();
        self.drawn(player.drawn_at(self.session.part_of_step()))
    }

    /// Where the player is on the map.
    #[func]
    fn player_place(&self) -> Vector2i {
        map::vector(self.session.front().player_place())
    }

    /// How high the player's eyes are above the ground.
    #[func]
    fn player_eyes(&self) -> f32 {
        self.session.war().battle().player_eyes()
    }

    /// How many enemies the player has killed.
    #[func]
    fn kills(&self) -> i64 {
        self.session.war().battle().killed_by_hand().into()
    }

    /// Whether a hit has knocked the player down.
    #[func]
    fn player_is_down(&self) -> bool {
        self.session.war().battle().player().is_down()
    }

    /// How much bullets and shells that only just missed the player trouble them, from 0 to 1.
    #[func]
    fn startled(&self) -> f32 {
        self.session.war().battle().player().startled()
    }

    /// Which way the player faces, in radians to the left of -z.
    #[func]
    fn player_heading(&self) -> f32 {
        self.turned(self.session.war().battle().player().heading)
    }

    #[func]
    fn player_has_fallen(&self) -> bool {
        self.session.war().battle().player().fallen
    }

    /// Charges that the player still carries.
    #[func]
    fn player_charges(&self) -> i32 {
        let charges = self.session.war().battle().player().charges;
        i32::try_from(charges).expect("nobody carries that many")
    }

    /// How the player's own nerves are, and how much they have been through.
    #[func]
    fn player_state(&self) -> VarDictionary {
        let battle = self.session.war().battle();
        vdict! {
            "mood" => mood_name(battle.player_mood()),
            "seasoning" => seasoning_name(battle.player_seasoning()),
        }
    }

    /// The Skills of the player's character in percent, from 0 for someone who starts from zero to 100 for
    /// a veteran, and how much `breath` they have left.
    #[func]
    fn player_skills(&self) -> VarDictionary {
        let battle = self.session.war().battle();
        let skills = battle.player_skills();
        let percent = |part: f32| (part * 100.0).round() as i32;
        vdict! {
            "aim" => percent(skills.aim),
            "hiding" => percent(skills.hiding),
            "stamina" => percent(skills.stamina),
            "breath" => percent(battle.player_breath()),
        }
    }

    /// Fires where the player's barrel points, from their eyes. Returns whether a bullet has left the barrel. It
    /// hasn't if the weapon wasn't ready or the player threw a charge instead.
    #[func]
    fn fire(&mut self, heading: f32, pitch: f32) -> bool {
        let heading = heading - self.session.front().site().turn();
        let look = Look { heading, pitch };
        let shots = |session: &Session| session.war().battle().bullets_in_the_air();
        let before = shots(&self.session);
        self.session.fires(look);
        shots(&self.session) > before
    }

    /// What the rear sight of the player's weapon is set to, in metres.
    #[func]
    fn sight(&self) -> i32 {
        self.kit().sight.cast_signed()
    }

    /// Sets it a notch further, or back.
    #[func]
    fn set_sight(&mut self, further: bool) {
        self.session.command(Command::SetSight { further });
    }

    #[func]
    fn reload(&mut self) {
        self.session.command(Command::Reload);
    }

    /// Whether the player pushes rounds into their weapon.
    #[func]
    fn is_loading(&self) -> bool {
        let war = self.session.war();
        war.battle().is_loading(war.steps())
    }

    /// Rounds in the player's rifle.
    #[func]
    fn rounds(&self) -> i32 {
        let war = self.session.war();
        war.battle().player().rounds_left(war.steps()).cast_signed()
    }

    /// Rounds that its magazine takes.
    #[func]
    fn magazine(&self) -> i32 {
        self.kit().arm.magazine().cast_signed()
    }

    /// The weapon in the player's hands: m27, mosin, svt38, suomi, lahti_saloranta or degtyarev.
    #[func]
    fn arm(&self) -> GString {
        arm_name(self.kit().arm).into()
    }

    /// Whether it goes on firing while the trigger is pulled.
    #[func]
    fn is_automatic(&self) -> bool {
        self.kit().arm.is_automatic()
    }

    /// Rounds in the player's pockets that fit it.
    #[func]
    fn spare_rounds(&self) -> i32 {
        self.kit().spare().cast_signed()
    }

    #[func]
    fn grenades(&self) -> i32 {
        self.kit().grenades.cast_signed()
    }

    /// Throws a grenade where the player looks.
    #[func]
    fn throw_grenade(&mut self, heading: f32, pitch: f32) {
        let look = Look {
            heading: heading - self.session.front().site().turn(),
            pitch,
        };
        self.session.command(Command::ThrowGrenade(look));
    }

    /// Whether the player bleeds from a `leg` or an `arm`, how many `hits` they have had, and how many
    /// seconds their bandage still takes in `bandaging`, or -1.
    #[func]
    fn wounds(&self) -> VarDictionary {
        let war = self.session.war();
        let wounds = war.battle().player().wounds;
        let left = war.battle().bandaging_takes(war.steps());
        vdict! {
            "leg" => wounds.leg,
            "arm" => wounds.arm,
            "hits" => wounds.hits.cast_signed(),
            "bandaging" => left.map_or(-1.0, |steps| steps as f32 / War::STEPS_PER_SECOND as f32),
        }
    }

    #[func]
    fn bandage(&mut self) {
        self.session.command(Command::Bandage);
    }

    /// What the player can take where they stand: the `arm`, whether there is `more` with it, and whether
    /// it is a `cache`. Empty if nothing lies here.
    #[func]
    fn found(&self) -> VarDictionary {
        let found = self.session.war().battle().found();
        found.map_or_else(VarDictionary::new, |found| {
            vdict! {
                "arm" => arm_name(found.arm),
                "more" => found.has_more,
                "cache" => found.is_a_cache,
            }
        })
    }

    #[func]
    fn take_weapon(&mut self) {
        self.session.command(Command::TakeWeapon);
    }

    #[func]
    fn take_rounds(&mut self) {
        self.session.command(Command::TakeRounds);
    }

    /// How long the player still works the bolt or loads.
    #[func]
    fn seconds_until_ready(&self) -> f32 {
        let war = self.session.war();
        war.battle().is_ready_in(war.steps()) as f32 / War::STEPS_PER_SECOND as f32
    }

    /// How far the player's barrel sways to any side, in radians.
    #[func]
    pub fn sways(&self, sights: bool, rests: bool) -> f32 {
        self.session.war().battle().sways(Hold { sights, rests })
    }

    /// How much of a kick the player's stance lets through.
    #[func]
    pub fn lets_a_kick_through(&self, sights: bool, rests: bool) -> f32 {
        let battle = self.session.war().battle();
        battle.lets_a_kick_through(Hold { sights, rests })
    }

    /// Whether there is something here to rest the weapon on.
    #[func]
    fn can_rest(&self) -> bool {
        self.session.war().battle().can_rest()
    }

    #[func]
    fn crouch(&mut self, crouches: bool) {
        self.session.command(Command::Crouch(crouches));
    }

    #[func]
    fn crouches(&self) -> bool {
        self.session.war().battle().crouches()
    }

    #[func]
    fn lie_down(&mut self, lies: bool) {
        self.session.command(Command::Lie(lies));
    }

    #[func]
    fn lies(&self) -> bool {
        self.session.war().battle().lies()
    }

    /// Whether the player walks, and if not, whether they sprint instead of jogging.
    #[func]
    fn go_at(&mut self, walks: bool, sprints: bool) {
        self.session.command(Command::Goes(match () {
            () if walks => Gait::Walks,
            () if sprints => Gait::Sprints,
            () => Gait::Jogs,
        }));
    }

    /// From -1 to the left to 1 to the right.
    #[func]
    fn lean(&mut self, side: f32) {
        self.session.command(Command::Lean(side));
    }

    /// How far to the right the player's head is because they lean, in metres.
    #[func]
    fn leans_by(&self) -> f32 {
        self.session.war().battle().leans_by()
    }

    #[func]
    fn jump(&mut self) {
        self.session.command(Command::Jump);
    }

    /// Has a squad take a place, and shoot on the way there.
    #[func]
    fn attack_with(&mut self, squad: i32, to: Vector2) {
        let to = land::spot_under(self.session.front().site(), to);
        self.session.command(Command::AttackWith(whole(squad), to));
    }

    /// Whether a squad only shoots once it is told to.
    #[func]
    fn hold_fire(&mut self, squad: i32, holds: bool) {
        self.session.command(Command::HoldFire(whole(squad), holds));
    }

    #[func]
    fn is_holding_fire(&self, squad: i32) -> bool {
        self.session.war().battle().is_holding_fire(whole(squad))
    }

    /// Where each squad of the platoon is on the map, with its `number` and `men`. Those that nobody is
    /// left of aren't there.
    #[func]
    fn squad_places(&self) -> Array<VarDictionary> {
        let front = self.session.front();
        let battle = front.war().battle();
        let describe = |squad: usize| {
            let place = front.squad_place(squad)?;
            Some(vdict! {
                "number" => count(squad),
                "men" => count(battle.strength(squad)),
                "at" => map::vector(place),
            })
        };
        (0..battle.squads()).filter_map(describe).collect()
    }

    /// Whether anything the player reports would get to the Platoon Leader.
    #[func]
    fn can_report(&self) -> bool {
        self.session.war().can_report()
    }

    /// Men of the player's squad who have fallen since they took it over.
    #[func]
    fn squad_losses(&self) -> i32 {
        let war = self.session.war();
        let post = war.squad_post().expect("the player leads a squad");
        count(post.losses(war.battle()))
    }

    /// What the Squad Leader wants of a soldier: what the squad does and where, and the job that the player
    /// has been sent on, if any. Empty for anyone else.
    #[func]
    fn duty(&self) -> VarDictionary {
        let war = self.session.war();
        let Some(duty) = war.duty() else {
            return VarDictionary::new();
        };
        let mut described = vdict! {
            "task" => squad_task_name(duty.task),
            "standing" => duty.standing,
        };
        if let Some(to) = duty.task.place() {
            described.set("to", self.on_the_map(to));
        }
        if let Some(metres) = duty.fires_at {
            described.set("fires_at", metres);
        }
        if let Some(job) = duty.job {
            described.set("job", job_name(job.kind));
            described.set("job_is_there", job.is_there);
            described.set("job_at", self.on_the_map(job.to));
            described.set("job_due_at", war.unix_time_at(job.due_at));
        }
        described
    }

    /// Everyone of the platoon with a job that only some men have: which one (machine_gunner, assistant,
    /// radio_man or engineer), his squad unless he is in none, and whether he is green, seasoned or a
    /// veteran at it.
    #[func]
    fn specialists(&self) -> Array<VarDictionary> {
        let specialists = self.session.war().battle().specialists();
        let described = specialists.into_iter().map(|(squad, trade, seasoning)| {
            let mut described = vdict! {
                "trade" => trade_name(trade),
                "seasoning" => seasoning_name(seasoning),
            };
            if let Some(squad) = squad {
                described.set("squad", count(squad));
            }
            described
        });
        described.collect()
    }
}

fn trade_name(trade: Trade) -> &'static str {
    match trade {
        Trade::MachineGunner => "machine_gunner",
        Trade::Assistant => "assistant",
        Trade::RadioMan => "radio_man",
        Trade::Engineer => "engineer",
    }
}

fn arm_name(arm: Arm) -> &'static str {
    match arm {
        Arm::M27 => "m27",
        Arm::Mosin => "mosin",
        Arm::Svt38 => "svt38",
        Arm::Suomi => "suomi",
        Arm::LahtiSaloranta => "lahti_saloranta",
        Arm::Degtyarev => "degtyarev",
    }
}

impl WarSession {
    /// Where a spot around the platoon is on the map.
    fn on_the_map(&self, spot: Spot) -> Vector2i {
        let site = self.session.front().site();
        map::vector(land::ground().within(site.point(spot)).into())
    }

    pub fn kit(&self) -> &Kit {
        &self.session.war().battle().player().kit
    }

    /// The Order of the Platoon Leader that counts for the player's squad. `to` is there unless it follows.
    pub fn describe_squad_order(&self, post: &SquadPost) -> VarDictionary {
        let war = self.session.war();
        let order = post.order(war.steps());
        let task = squad_task_name(order.task);
        let mut described = vdict! {
            "task" => task,
            "written_at" => war.unix_time_at(order.written_at),
            "shouted" => order.shouted,
        };
        if let Some(to) = order.task.place() {
            described.set("to", self.on_the_map(to));
        }
        described
    }

    /// What the player told the Platoon Leader, like the Reports of a platoon. Nothing gets
    /// garbled on so short a way, but the Runner can fall.
    pub fn describe_squad_reports(&self, post: &SquadPost) -> Array<VarDictionary> {
        let war = self.session.war();
        let describe = |report: &SquadReport| {
            let (claim, losses) = (claim_name(report.news.claim), count(report.news.losses));
            vdict! {
                "written_at" => war.unix_time_at(report.written_at),
                "arrives_at" => war.unix_time_at(report.arrives_at.unwrap_or(war.steps())),
                "has_arrived" => report.arrives_at.is_some_and(|at| at <= war.steps()),
                "is_lost" => report.is_lost,
                "written_claim" => claim,
                "written_losses" => losses,
                "read_claim" => claim,
                "read_losses" => losses,
                "true_losses" => count(report.true_losses),
                "is_lie" => report.is_lie,
                "mistake" => "",
                "written_enemies" => &VarDictionary::new(),
                "read_enemies" => &VarDictionary::new(),
            }
        };
        post.reports().iter().map(describe).collect()
    }
}

impl WarSession {
    /// The place in the War that the player can take now, if there is one like this.
    fn seat(&self, post: &GString, platoon: Vector2i, squad: i32) -> Option<Seat> {
        let (unit, index) = (whole(platoon.x), whole(platoon.y));
        let front = self.session.front();
        let seat = match crate::by_name(post, &POSTS, post_name) {
            Post::ArmyGeneral => Seat::ArmyGeneral,
            Post::CorpsGeneral => Seat::CorpsGeneral,
            Post::BranchGeneral => Seat::BranchGeneral,
            Post::PlatoonLeader => Seat::Platoon(unit, index),
            Post::SquadLeader => Seat::Squad(unit, index, whole(squad)),
            Post::Soldier => return front.a_soldier_to_take((unit, index), whole(squad)),
        };
        front.can_take(seat).then_some(seat)
    }
}

fn squad_task_name(task: SquadTask) -> &'static str {
    match task {
        SquadTask::Hold(_) => "squad_hold",
        SquadTask::Withdraw(_) => "squad_withdraw",
        SquadTask::Follow => "squad_follow",
    }
}

fn job_name(job: JobKind) -> &'static str {
    match job {
        JobKind::CarryWord => "carry_word",
        JobKind::FetchRounds => "fetch_rounds",
        JobKind::HuntTank => "hunt_tank",
    }
}
