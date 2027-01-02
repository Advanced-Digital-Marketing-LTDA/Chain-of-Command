//! Hands the simulation to Godot. It holds no rules of its own.

mod air;
mod army;
mod causes;
mod corps;
mod crowd;
mod divisions;
mod enemies;
mod handling;
mod isthmus;
mod land;
mod map;
mod others;
mod player;
mod record;
mod repairs;
mod sector;
mod supplies;
mod supreme;
mod weather;

use std::mem;
use std::time::{Duration, Instant};

use crate::others::{IN_A_TRENCH, LIES_AT, lying, prone};
use crate::supplies::Trucks;
use godot::prelude::*;
use simulation::{
    Alert, Answer, Battle, CantHunt, Carrier, Change, Claim, Command, Cover, Deed, Detachment,
    Dispatches, Ending, Felled, Fighter, Harshness, HitBy, Judgement, Mistake, Mood, News,
    PassedOn, Point, Post, Punishment, RadioHelp, Relations, Report, Role, Seasoning, Session,
    Side, Site, Speed, Spot, SquadPost, Tank, TankState, Task, War, Works,
};

struct ChainOfCommand;

#[gdextension]
unsafe impl ExtensionLibrary for ChainOfCommand {}

/// The War being played, as GDScript sees it.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct WarSession {
    session: Session,
    trucks: Trucks,
    longest_wait: Duration,
}

impl WarSession {
    fn with(session: Session, reloads: bool) -> Gd<Self> {
        Gd::from_object(Self {
            session: if reloads {
                session.with_reloads()
            } else {
                session
            },
            trucks: Trucks::default(),
            longest_wait: Duration::ZERO,
        })
    }
}

#[godot_api]
impl WarSession {
    /// Starts a War in one of the Posts that `post()` names. Death is permanent, unless the player may go
    /// back to earlier saves of it.
    #[func]
    fn start(seed: i64, post: GString, reloads: bool) -> Gd<Self> {
        let post = by_name(&post, &player::POSTS, player::post_name);
        Self::with(Session::new(seed.cast_unsigned(), post), reloads)
    }

    /// Starts the War on the whole Isthmus with this division, by its number in `divisions()`. A leader or
    /// a soldier begins in its covering group, or in its main line.
    #[func]
    fn start_on_the_isthmus(
        seed: i64,
        post: GString,
        reloads: bool,
        division: i32,
        in_the_main_line: bool,
    ) -> Gd<Self> {
        let post = by_name(&post, &player::POSTS, player::post_name);
        let seed = seed.cast_unsigned();
        let mut session = Session::on_the_isthmus(seed, post, whole(division));
        if in_the_main_line {
            session.begins_in_the_main_line();
        }
        Self::with(session, reloads)
    }

    /// How many Sectors there are, with the player's.
    #[func]
    fn sectors(&self) -> i32 {
        let others = self.session.front().other_sectors();
        others.map_or(1, |others| count(others.sectors()))
    }

    /// The longest that the player has waited for the War in one frame since this was last asked, in
    /// milliseconds.
    #[func]
    fn longest_wait(&mut self) -> f64 {
        mem::take(&mut self.longest_wait).as_secs_f64() * 1_000.0
    }

    #[func]
    fn is_general(&self) -> bool {
        self.session.post() == Post::BranchGeneral
    }

    /// Goes on to the next day, once this one is over. Afterwards there may be a winner instead. Returns
    /// whether the player is someone else now, because they fell or lost their Post.
    #[func]
    fn next_day(&mut self) -> bool {
        self.session.next_day()
    }

    /// Whether the player can go back to an earlier save of this War. Otherwise death is permanent.
    #[func]
    fn reloads(&self) -> bool {
        self.session.reloads()
    }

    /// Whether this is a save of this War.
    #[func]
    fn is_saved_in(&self, text: GString) -> bool {
        self.session.is_saved_in(&text.to_string())
    }

    /// Who has won the battle for the sector: finns or soviets. Nothing while it goes on.
    #[func]
    fn winner(&self) -> GString {
        let winner = self.session.sector().winner();
        winner.map(side_name).unwrap_or_default().into()
    }

    /// Plays this much real time. Returns the names of whatever now needs the player.
    #[func]
    fn advance(&mut self, real_seconds: f64) -> PackedStringArray {
        self.advance_within(real_seconds, f64::INFINITY)
    }

    /// The same, but works on the War for only this many seconds. What it hasn't played by then is dropped,
    /// so that a War that takes too long for its speed goes slower instead of freezing the game.
    #[func]
    fn advance_within(&mut self, real_seconds: f64, most_seconds: f64) -> PackedStringArray {
        let began = Instant::now();
        let has_time = || began.elapsed().as_secs_f64() < most_seconds;
        let alerts = self.session.advance_while(real_seconds, has_time);
        self.longest_wait = self.longest_wait.max(began.elapsed());
        self.trucks.follow(self.session.sector());
        alerts.into_iter().map(alert_name).collect()
    }

    /// Local time in seconds from 1970, which is negative in 1939.
    #[func]
    fn unix_time(&self) -> i64 {
        self.time_at(self.steps())
    }

    #[func]
    fn is_paused(&self) -> bool {
        self.session.clock.paused()
    }

    #[func]
    fn set_paused(&mut self, paused: bool) {
        self.session.clock.set_paused(paused);
    }

    /// Seconds in the War for each real second, for every speed from slowest to fastest.
    #[func]
    fn speeds() -> PackedInt32Array {
        Speed::ALL
            .iter()
            .map(|speed| speed.multiplier().cast_signed())
            .collect()
    }

    #[func]
    fn speed(&self) -> i32 {
        self.session.clock.speed().multiplier().cast_signed()
    }

    /// Takes one of `speeds()`.
    #[func]
    fn set_speed(&mut self, multiplier: i32) {
        let speed = Speed::ALL
            .into_iter()
            .find(|speed| speed.multiplier().cast_signed() == multiplier)
            .unwrap_or_else(|| panic!("there is no {multiplier}x speed"));
        self.session.clock.set_speed(speed);
    }

    #[func]
    fn save(&self) -> GString {
        GString::from(&self.session.save())
    }

    /// Replaces this War with a saved one. Returns what went wrong, or nothing if it worked. After
    /// a problem, this War carries on untouched.
    #[func]
    fn load(&mut self, text: GString) -> GString {
        match Session::load(&text.to_string()) {
            Ok(session) => {
                self.session = session;
                self.trucks = Trucks::default();
                GString::new()
            }
            Err(error) => GString::from(&error.to_string()),
        }
    }

    /// Length of each side of the Battlefield in metres.
    #[func]
    fn battlefield_side() -> f32 {
        simulation::Battlefield::SIDE
    }

    /// The middle of the ground around the platoon, as x and z. It moves on with the platoon, and the
    /// trees with it. Everything is drawn in metres with north towards +z and east towards -x.
    #[func]
    fn ground_middle(&self) -> Vector2 {
        self.drawn(Spot::new(0.0, 0.0))
    }

    /// Which way the platoon's line runs from left to right, as x and z.
    #[func]
    fn along_the_line(&self) -> Vector2 {
        self.drawn(Spot::new(1.0, 0.0)) - self.ground_middle()
    }

    /// One transform per fighter of a kind, for a life-size mesh that faces -z. The kinds are
    /// leader, finns, engineers, runners, soviets and player for whoever the player leads a squad as. The fallen lie on their backs.
    #[func]
    fn fighter_transforms(&self, kind: GString, fallen: bool) -> Array<Transform3D> {
        let kind = kind.to_string();
        let wanted = |fighter: &&Fighter| {
            let its_kind = match fighter.role {
                _ if fighter.by_hand => "player",
                Role::Leader => "leader",
                _ if fighter.is_a_runner() => "runners",
                Role::Finn(_) | Role::Sergeant | Role::PlatoonRunner => "finns",
                Role::Engineer => "engineers",
                Role::Runner => "runners",
                Role::Soviet(_) => "soviets",
            };
            its_kind == kind && fighter.fallen == fallen && fighter.is_here()
        };
        let fighters = self.session.war().battle().fighters();
        fighters
            .iter()
            .filter(wanted)
            .map(|fighter| self.transform_of(fighter))
            .collect()
    }

    /// One transform per man of this squad who can still fight.
    #[func]
    fn squad_transforms(&self, squad: i32) -> Array<Transform3D> {
        let role = Role::Finn(whole(squad));
        let fighters = self.session.war().battle().fighters();
        fighters
            .iter()
            .filter(|man| man.role == role && man.can_fight() && !man.by_hand)
            .map(|fighter| self.transform_of(fighter))
            .collect()
    }

    /// One transform per tank here, for a life-size mesh that faces -z.
    #[func]
    fn tank_transforms(&self, destroyed: bool) -> Array<Transform3D> {
        let wanted = |tank: &&Tank| {
            if destroyed {
                tank.state == TankState::Destroyed
            } else {
                tank.runs()
            }
        };
        let tanks = self.session.war().battle().tanks().iter();
        let transform = |tank: &Tank| {
            let place = self.drawn(tank.drawn_at(self.session.part_of_step()));
            let facing = Basis::from_axis_angle(Vector3::UP, self.turned(tank.heading));
            Transform3D::new(facing, on_the_ground(place, 0.0))
        };
        tanks.filter(wanted).map(transform).collect()
    }

    #[func]
    fn tanks_destroyed(&self) -> i32 {
        count(self.session.war().battle().tanks_destroyed())
    }

    /// One transform per bunker, for a life-size mesh.
    #[func]
    fn bunker_transforms(&self, destroyed: bool) -> Array<Transform3D> {
        let bunkers = self.session.front().bunkers().into_iter();
        let transform = |(site, spot, _): (&Site, Spot, bool)| {
            let place = land::shown(site, spot);
            let facing = Basis::from_axis_angle(Vector3::UP, site.turn());
            Transform3D::new(facing, on_the_ground(place, 0.0))
        };
        bunkers
            .filter(|(_, _, stands)| *stands != destroyed)
            .map(transform)
            .collect()
    }

    /// One transform per anti-tank gun, for a life-size mesh that faces -z.
    #[func]
    fn tank_gun_transforms(&self, lost: bool) -> Array<Transform3D> {
        let guns = self.session.front().tank_guns().into_iter();
        let guns = guns.filter(|(_, _, stands)| *stands != lost);
        guns.map(|(site, spot, _)| {
            let facing = Basis::from_axis_angle(Vector3::UP, site.turn());
            Transform3D::new(facing, on_the_ground(crate::land::shown(site, spot), 0.0))
        })
        .collect()
    }

    /// The armor-piercing and high-explosive shells left for the anti-tank gun in the platoon's
    /// strongpoint, or nothing if it has none or lost it.
    #[func]
    fn tank_gun_shells(&self) -> VarDictionary {
        let gun = self.session.war().battle().works().tank_gun;
        let Some(gun) = gun.filter(|gun| !gun.lost) else {
            return VarDictionary::new();
        };
        vdict! { "armor_piercing" => gun.armor_piercing, "high_explosive" => gun.high_explosive }
    }

    /// Two opposite corners of the barbed wire, from the middle of the ground of a strongpoint.
    #[func]
    fn barbed_wire() -> PackedVector2Array {
        Works::barbed_wire().map(vector).into_iter().collect()
    }

    /// How far along the barbed wire of a strongpoint there are gaps, as x. The keys are the
    /// strongpoints that have any, in the order of `strongpoints()`.
    #[func]
    fn gaps(&self) -> VarDictionary {
        let mut gaps = VarDictionary::new();
        for (index, (_, works)) in self.session.front().strongpoints().enumerate() {
            if !works.gaps().is_empty() {
                let its: PackedFloat32Array = works.gaps().iter().copied().collect();
                gaps.set(count(index), &its);
            }
        }
        gaps
    }

    #[func]
    fn gap_width() -> f32 {
        Works::GAP_WIDTH
    }

    /// Men in each squad who can still fight. The reserve comes last, once it has arrived.
    #[func]
    fn squad_strengths(&self) -> PackedInt32Array {
        let battle = self.session.war().battle();
        (0..battle.squads())
            .map(|squad| count(battle.strength(squad)))
            .collect()
    }

    /// Whether the sergeant is still with the Platoon Leader.
    #[func]
    fn has_a_sergeant(&self) -> bool {
        self.session.war().battle().with_the_leader(Role::Sergeant) > 0
    }

    /// Runners of the platoon who can still fight. One who carries something isn't there.
    #[func]
    fn runners_left(&self) -> i32 {
        count(
            self.session
                .war()
                .battle()
                .with_the_leader(Role::PlatoonRunner),
        )
    }

    /// How each squad looks: steady, shaken or breaking, or nothing if none of it is left.
    #[func]
    fn squad_moods(&self) -> PackedStringArray {
        let battle = self.session.war().battle();
        let name = |squad| battle.mood(squad).map(mood_name).unwrap_or_default();
        (0..battle.squads())
            .map(|squad| GString::from(name(squad)))
            .collect()
    }

    /// How much each squad has been through: green, seasoned or veteran, or nothing if none of it is
    /// left.
    #[func]
    fn squad_seasonings(&self) -> PackedStringArray {
        let battle = self.session.war().battle();
        let name = |squad| battle.seasoning(squad).map(seasoning_name);
        (0..battle.squads())
            .map(|squad| GString::from(name(squad).unwrap_or_default()))
            .collect()
    }

    /// Men of a squad who have run.
    #[func]
    fn men_running(&self, squad: i32) -> i32 {
        count(self.session.war().battle().men_running(whole(squad)))
    }

    /// Where the platoon is on the map of the sector.
    #[func]
    fn platoon_place(&self) -> Vector2i {
        map::vector(self.session.front().place())
    }

    /// Where the Platoon Leader is on it.
    #[func]
    fn leader_place(&self) -> Vector2i {
        map::vector(self.session.front().leader_place())
    }

    /// Where the Order that counts wants the platoon to be.
    #[func]
    fn ordered_to(&self) -> Vector2i {
        map::vector(self.session.front().ordered_to())
    }

    /// Where the platoon is marching to, or nothing.
    #[func]
    fn marches_to(&self) -> Array<Vector2i> {
        let to = self.session.front().marches_to();
        to.map(map::vector).into_iter().collect()
    }

    /// Whether Soviets are attacking the platoon, or it them. Then nobody marches.
    #[func]
    fn is_fighting(&self) -> bool {
        self.session.war().battle().is_attacked()
    }

    /// Takes the whole platoon to a place on the map.
    #[func]
    fn march(&mut self, to: Vector2i) {
        self.session.command(Command::March(map::place(to)));
    }

    #[func]
    fn walk(&mut self, direction: Vector2) {
        let way = self.session.front().site().way(spot(direction));
        self.session.command(Command::Walk(way));
    }

    #[func]
    fn shoot(&mut self, aim: Vector2) {
        let aim = land::spot_under(self.session.front().site(), aim);
        self.shoots_among_others(aim);
    }

    #[func]
    fn send_squad(&mut self, squad: i32, to: Vector2) {
        let to = land::spot_under(self.session.front().site(), to);
        self.session.command(Command::SendSquad(whole(squad), to));
    }

    #[func]
    fn call_squad(&mut self, squad: i32) {
        self.session.command(Command::CallSquad(whole(squad)));
    }

    /// Has a squad keep down, or open fire again.
    #[func]
    fn keep_down(&mut self, squad: i32, down: bool) {
        self.session.command(Command::KeepDown(whole(squad), down));
    }

    #[func]
    fn is_down(&self, squad: i32) -> bool {
        self.session.war().battle().is_down(whole(squad))
    }

    /// Whether a squad is still making up its mind about a command.
    #[func]
    fn hesitates(&self, squad: i32) -> bool {
        self.session.war().hesitates(whole(squad))
    }

    /// Praises whoever leads a squad for what it did today, or blames him.
    #[func]
    fn judge_squad_leader(&mut self, squad: i32, praises: bool) {
        let judgement = if praises {
            Judgement::Praise
        } else {
            Judgement::Blame
        };
        self.session
            .command(Command::Judge(whole(squad), judgement));
    }

    /// Whether the Platoon Leader can still do that today.
    #[func]
    fn can_judge(&self, squad: i32) -> bool {
        self.session.war().battle().can_be_judged(whole(squad))
    }

    /// What the Platoon Leader thinks of whoever leads this squad, from 0 to 100, or nothing if nobody is
    /// left to lead it, and what the squad does well.
    #[func]
    fn squad_leader(&self, squad: i32) -> VarDictionary {
        let (battle, squad) = (self.session.war().battle(), whole(squad));
        let drill = battle.drill_of(squad);
        let mut told = vdict! {
            "spreads_out" => drill.spreads_out,
            "takes_turns" => drill.takes_turns,
            "places_the_gun" => drill.places_the_gun,
        };
        if let Some(standing) = battle.squad_leaders_standing(squad) {
            told.set("standing", standing);
        }
        told
    }

    /// Why this squad can't go after a tank: "no_tank", "no_charge", or nothing if it can.
    #[func]
    fn cannot_hunt(&self, squad: i32) -> GString {
        let why = match self.session.war().battle().can_hunt(whole(squad)) {
            Ok(()) => "",
            Err(CantHunt::NoTank) => "no_tank",
            Err(CantHunt::NoCharge) => "no_charge",
        };
        why.into()
    }

    /// How many men of a squad are after a tank.
    #[func]
    fn hunters(&self, squad: i32) -> i32 {
        count(self.session.war().battle().hunters(whole(squad)))
    }

    /// Sends two men of a squad after the nearest tank.
    #[func]
    fn hunt_tank(&mut self, squad: i32) {
        self.session.command(Command::HuntTank(whole(squad)));
    }

    /// Answers the Order with obey, improvise or refuse.
    #[func]
    fn answer(&mut self, answer: GString) {
        let answer = by_name(
            &answer,
            &[Answer::Obey, Answer::Improvise, Answer::Refuse],
            answer_name,
        );
        self.session.command(Command::Answer(answer));
    }

    /// The answer given to the Order, or nothing so far.
    #[func]
    fn answer_given(&self) -> GString {
        let war = self.session.war();
        let to_the_squad = |post: &SquadPost| post.answer();
        let answer = war
            .squad_post()
            .map_or_else(|| war.dispatches().answer(), to_the_squad);
        answer.map(answer_name).unwrap_or_default().into()
    }

    /// Sends a Report that says holding, need_help, withdrawing, need_engineers or need_supplies, or asks for what
    /// `radio_needs` says. The losses are
    /// whatever the player likes. If it goes on foot, this many runners take it.
    #[func]
    fn report(&mut self, claim: GString, losses: i32, runners: i32) {
        let claims = [
            Claim::Holding,
            Claim::NeedHelp,
            Claim::Withdrawing,
            Claim::NeedEngineers,
            Claim::NeedSupplies,
            Claim::NeedRadio(RadioHelp::Radio),
            Claim::NeedRadio(RadioHelp::RadioMan),
            Claim::NeedRadio(RadioHelp::Both),
        ];
        let news = News {
            claim: by_name(&claim, &claims, claim_name),
            losses: whole(losses),
        };
        let runners = whole(runners);
        self.session.command(Command::Report { news, runners });
    }

    /// Every Report so far, oldest first, with how far it has come.
    #[func]
    fn reports(&self) -> Array<VarDictionary> {
        let war = self.session.war();
        war.squad_post().map_or_else(
            || self.describe_reports(war.dispatches()),
            |post| self.describe_squad_reports(post),
        )
    }

    /// The Order that counts, as the platoon or the player's squad has received it.
    #[func]
    fn order(&self) -> VarDictionary {
        let war = self.session.war();
        if let Some(post) = war.squad_post() {
            return self.describe_squad_order(post);
        }
        let order = war.dispatches().order(war.steps());
        vdict! {
            "task" => task_name(order.task),
            "written_at" => war.unix_time_at(order.written_at),
            "to" => self.ordered_to(),
        }
    }

    /// Standing, trust and fear from 0 to 100. The harshness of the AI Branch General is patient,
    /// strict or harsh.
    #[func]
    fn relations(&self) -> VarDictionary {
        let relations = self.relations_now();
        let harshness = match relations.harshness {
            Harshness::Patient => "patient",
            Harshness::Strict => "strict",
            Harshness::Harsh => "harsh",
        };
        vdict! {
            "standing" => relations.standing,
            "trust" => relations.trust,
            "fear" => relations.fear,
            "harshness" => harshness,
        }
    }

    /// How the day changed standing and trust, and the punishment, if any: warning, worse_support,
    /// removal or execution. Empty until the day is over.
    #[func]
    fn verdict(&self) -> VarDictionary {
        let verdict = match self.session.post() {
            Post::PlatoonLeader | Post::SquadLeader | Post::Soldier => {
                self.session.war().player_verdict()
            }
            Post::BranchGeneral
            | Post::CorpsGeneral
            | Post::ArmyGeneral
            | Post::SupremeCommander => self.session.sector().verdict(),
        };
        let Some(verdict) = verdict else {
            return VarDictionary::new();
        };
        let punishment = match verdict.punishment {
            None => "",
            Some(Punishment::Warning) => "warning",
            Some(Punishment::WorseSupport) => "worse_support",
            Some(Punishment::Removal) => "removal",
            Some(Punishment::Execution) => "execution",
        };
        vdict! {
            "standing" => verdict.standing,
            "trust" => verdict.trust,
            "punishment" => punishment,
        }
    }

    /// The losses a Platoon Leader has to write to get the reserve, or 0 if nothing gets it.
    #[func]
    fn losses_worth_a_reserve(&self) -> i32 {
        let losses = self.session.war().relations().losses_worth_a_reserve();
        losses.map(count).unwrap_or_default()
    }

    /// When the reserve was sent, and when it arrives. Empty until it is sent.
    #[func]
    fn reserve(&self) -> VarDictionary {
        self.describe(self.session.war().dispatches().reserve())
    }

    /// What would carry a Report right now: telephone, radio or runner.
    #[func]
    fn carrier(&self) -> GString {
        carrier_name(self.session.war().carrier()).into()
    }

    /// The Report that asks for what the radio needs to work again, or nothing if it works.
    #[func]
    fn radio_needs(&self) -> GString {
        let help = self.session.war().radio_help();
        let claim = help.map(|help| claim_name(Claim::NeedRadio(help)));
        claim.unwrap_or_default().into()
    }

    #[func]
    fn radio_works(&self) -> bool {
        self.session.war().radio_works()
    }

    /// Minutes a runner takes to reach Headquarters.
    #[func]
    fn runner_minutes(&self) -> i32 {
        minutes(self.session.war().location().trip())
    }

    #[func]
    fn runners_out(&self) -> i32 {
        count(self.session.war().battle().runners_out())
    }

    /// Men who could carry a Report.
    #[func]
    fn possible_runners(&self) -> i32 {
        count(self.session.war().battle().possible_runners())
    }

    /// The two ends of the telephone wire, from the middle of its strongpoint. None where there are no
    /// wires.
    #[func]
    fn wire(&self) -> PackedVector2Array {
        if self.session.war().location().has_wires {
            simulation::wire()
                .map(|end| self.drawn(end))
                .into_iter()
                .collect()
        } else {
            PackedVector2Array::new()
        }
    }

    /// Where the wire is cut, from the same place, or nothing while it is whole.
    #[func]
    fn wire_cuts(&self) -> PackedVector2Array {
        self.session
            .war()
            .wire_cut_at()
            .into_iter()
            .map(|cut| self.drawn(cut))
            .collect()
    }

    /// Picks one of this many lines for their service record. It is the same all through a War.
    #[func]
    fn service_record(&self, lines: i32) -> i32 {
        let lines = u64::try_from(lines).expect("there are lines to pick from");
        i32::try_from(self.session.war().service_record() % lines).expect("it is less than lines")
    }

    /// The truth once the day is over: what the platoon did (obeyed, men_ran, improvised, refused_openly,
    /// disobeyed_in_secret or murdered, if the player murdered an own man), whether the Order's reason was served, and the lies and ignored demands.
    #[func]
    fn roll_call(&self) -> VarDictionary {
        let Some(roll_call) = self.session.war().roll_call() else {
            return VarDictionary::new();
        };
        let deed = match roll_call.deed {
            Deed::Obeyed => "obeyed",
            Deed::MenRan => "men_ran",
            Deed::Improvised => "improvised",
            Deed::RefusedOpenly => "refused_openly",
            Deed::DisobeyedInSecret => "disobeyed_in_secret",
            Deed::Ran => "ran",
            Deed::Wandered => "wandered",
            Deed::Murdered => "murdered",
        };
        let mut described = vdict! {
            "deed" => deed,
            "reason_served" => roll_call.reason_served,
            "lies" => count(roll_call.lies),
            "ignored_demands" => count(roll_call.ignored_demands),
        };
        if let Some(soldier) = self.session.war().soldier_post() {
            let day = soldier.day();
            described.set("jobs_done", count(day.done));
            described.set("jobs_missed", count(day.dodged));
        }
        described
    }

    /// How the day ended: held, overrun or given_up. Nothing while the fight goes on.
    #[func]
    fn ending(&self) -> GString {
        let ending = match self.session.post() {
            Post::PlatoonLeader | Post::SquadLeader | Post::Soldier => self.session.war().ending(),
            Post::BranchGeneral => self.session.sector().ending(),
            // Nights pass without them, so their day ends only with the war.
            Post::CorpsGeneral | Post::ArmyGeneral | Post::SupremeCommander => {
                let sector = self.session.sector();
                sector.ending().filter(|_| sector.winner().is_some())
            }
        };
        let name = match ending {
            None => "",
            Some(Ending::Held) => "held",
            Some(Ending::Overrun) => "overrun",
            Some(Ending::GivenUp) => "given_up",
        };
        name.into()
    }

    #[func]
    fn finns(&self) -> i32 {
        count(self.session.war().battle().finns())
    }

    #[func]
    fn losses(&self) -> i32 {
        count(self.session.war().battle().losses())
    }

    #[func]
    fn soviet_losses(&self) -> i32 {
        count(self.session.war().battle().soviet_losses())
    }

    /// The craters this close to a drawn x and z, for a mesh one metre in radius. They are the buffer of a MultiMesh.
    #[func]
    fn craters(&self, around: Vector2, within: f32) -> PackedFloat32Array {
        let craters = self.session.war().craters().iter();
        let drawn = craters.map(|it| (self.drawn(Spot::new(it.x, it.z)), it.radius));
        let near = drawn.filter(|(place, _)| place.distance_to(around) <= within);
        buffer(near.map(|(place, radius)| lying_at(place.x, place.y, radius)))
    }

    /// The broken trees this close to a drawn x and z: where each stood, and buffers of MultiMeshes with the lying
    /// spruces and pines, for meshes one metre tall, and with what is left standing, for a trunk one metre wide.
    #[func]
    fn felled_trees(&self, around: Vector2, within: f32) -> VarDictionary {
        let at = land::point_under(around.x, around.y);
        let all = self.session.front().felled_trees(at, within);
        let drawn = |it: &Felled| {
            let stood = Point {
                east: -it.tree.x,
                north: it.tree.z,
            };
            land::drawn(stood, 0.0)
        };
        let lies = |pines: bool| {
            let those = all.iter().filter(move |it| it.tree.is_a_pine() == pines);
            buffer(those.map(|it| fallen(drawn(it), it.bearing, it.tree.height)))
        };
        let snags = all.iter().map(|it| {
            let at = drawn(it);
            standing_at(at.x, at.z, 2.0 * it.tree.half_a_trunk())
        });
        let places: PackedVector2Array = all
            .iter()
            .map(|it| {
                let at = drawn(it);
                Vector2::new(at.x, at.z)
            })
            .collect();
        let mut felled = VarDictionary::new();
        felled.set("stood", &places);
        felled.set("spruces", &lies(false));
        felled.set("pines", &lies(true));
        felled.set("snags", &buffer(snags));
        felled
    }

    /// The shells that landed a moment ago, with how many seconds ago as w.
    #[func]
    fn bursts(&self) -> PackedVector4Array {
        const SEEN_FOR: f32 = 6.0;
        let war = self.session.war();
        let part = self.session.part_of_step();
        // The newest is the last.
        let bursts = war.craters().iter().rev().map(|crater| {
            let steps = crater.age(war.steps()) as f32 + part;
            let at = on_the_ground(self.drawn(Spot::new(crater.x, crater.z)), 0.0);
            Vector4::new(at.x, at.y, at.z, steps / War::STEPS_PER_SECOND as f32)
        });
        bursts.take_while(|burst| burst.w < SEEN_FOR).collect()
    }
}

impl WarSession {
    fn relations_now(&self) -> &Relations {
        match self.session.post() {
            Post::PlatoonLeader | Post::SquadLeader | Post::Soldier => {
                self.session.war().player_relations()
            }
            Post::BranchGeneral
            | Post::CorpsGeneral
            | Post::ArmyGeneral
            | Post::SupremeCommander => self.session.sector().relations(),
        }
    }

    fn steps(&self) -> u64 {
        match self.session.post() {
            Post::PlatoonLeader | Post::SquadLeader | Post::Soldier => self.session.war().steps(),
            Post::BranchGeneral
            | Post::CorpsGeneral
            | Post::ArmyGeneral
            | Post::SupremeCommander => self.session.sector().steps(),
        }
    }

    /// Local time after this many steps of the day, in seconds from 1970.
    fn time_at(&self, steps: u64) -> i64 {
        match self.session.post() {
            Post::PlatoonLeader | Post::SquadLeader | Post::Soldier => {
                self.session.war().unix_time_at(steps)
            }
            Post::BranchGeneral
            | Post::CorpsGeneral
            | Post::ArmyGeneral
            | Post::SupremeCommander => self.session.sector().unix_time_at(steps),
        }
    }

    fn describe_reports(&self, dispatches: &Dispatches) -> Array<VarDictionary> {
        let now = self.steps();
        let describe = |report: &Report| {
            vdict! {
                "written_at" => self.time_at(report.written_at),
                "arrives_at" => self.time_at(report.arrives_at),
                "has_arrived" => report.has_arrived(now),
                "is_lost" => report.is_lost(),
                "carrier" => carrier_name(report.carrier),
                "written_claim" => claim_name(report.written.claim),
                "written_losses" => count(report.written.losses),
                "read_claim" => claim_name(report.read.claim),
                "read_losses" => count(report.read.losses),
                "true_losses" => count(report.true_losses),
                "is_lie" => report.is_lie,
                "mistake" => report.mistake.map(mistake_name).unwrap_or_default(),
                "passed_on" => &self.passed_on(&report.passed_on),
                "contradicts" => dispatches.contradicts_an_earlier(report, now),
                "written_enemies" => &self.enemies_in(report.written.claim),
                "read_enemies" => &self.enemies_in(report.read.claim),
            }
        };
        dispatches.reports().iter().map(describe).collect()
    }

    /// The officers who have passed on an Order or a Report by now, in this order, and what Headquarters knows
    /// that they have changed: stops_short, later, more_losses, fewer_losses, more_enemies or hides_trouble.
    fn passed_on(&self, officers: &[Option<PassedOn>]) -> Array<VarDictionary> {
        let sector = self.session.sector();
        let describe = |it: &PassedOn| {
            let change = match sector.known_change(it) {
                None => "",
                Some(Change::StopsShort) => "stops_short",
                Some(Change::Later) => "later",
                Some(Change::MoreLosses) => "more_losses",
                Some(Change::FewerLosses) => "fewer_losses",
                Some(Change::MoreEnemies) => "more_enemies",
                Some(Change::HidesTrouble) => "hides_trouble",
            };
            vdict! {
                "by" => count(it.by),
                "name" => it.name.to_string().as_str(),
                "at" => self.time_at(it.at),
                "change" => change,
            }
        };
        let officers = officers.iter().flatten();
        let by_now = officers.filter(|it| it.at <= sector.steps());
        by_now.map(describe).collect()
    }

    fn describe(&self, sent: Option<Detachment>) -> VarDictionary {
        let Some(sent) = sent else {
            return VarDictionary::new();
        };
        vdict! {
            "sent_at" => self.time_at(sent.sent_at),
            "arrives_at" => self.time_at(sent.arrives_at),
            "has_arrived" => sent.arrives_at <= self.steps(),
        }
    }

    fn transform_of(&self, fighter: &Fighter) -> Transform3D {
        let battle = self.session.war().battle();
        self.transform_in((battle, self.session.front().site()), fighter)
    }

    /// The same in any fight that is fought man by man, on the ground where it is.
    fn transform_in(&self, (battle, site): (&Battle, &Site), fighter: &Fighter) -> Transform3D {
        let place = fighter.drawn_at(self.session.part_of_step());
        let heading = fighter.heading + site.turn();
        let mut facing = Basis::from_axis_angle(Vector3::UP, heading);
        let mut height = if battle.works().cover_at(place) == Cover::Bunker {
            IN_A_TRENCH
        } else {
            battle.floor(place)
        };
        if fighter.fallen {
            facing = lying(facing);
            height += LIES_AT;
        } else if battle.keeps_down(fighter) {
            facing = facing * Basis::from_scale(Vector3::new(1.0, 0.6, 1.0));
        } else if battle.lies_down(fighter) {
            facing = prone(facing);
            height += LIES_AT;
        }
        let place = crate::land::shown(site, place);
        Transform3D::new(facing, on_the_ground(place, height))
    }

    /// Where a spot around the platoon is drawn.
    fn drawn(&self, spot: Spot) -> Vector2 {
        land::shown(self.session.front().site(), spot)
    }

    fn turned(&self, heading: f32) -> f32 {
        heading + self.session.front().site().turn()
    }
}

fn alert_name(alert: Alert) -> GString {
    let name = match alert {
        Alert::ShellingBegan => "shelling_began",
        Alert::BombsFall => "bombs_fall",
        Alert::AirfieldBombed => "airfield_bombed",
        Alert::AircraftAnswered => "aircraft_answered",
        Alert::AirSupportAskedFor => "air_support_asked_for",
        Alert::GoodToFly => "good_to_fly",
        Alert::OurGunsFire => "our_guns_fire",
        Alert::AttackBegan => "attack_began",
        Alert::SovietsClose => "soviets_close",
        Alert::AttackBeaten => "attack_over",
        Alert::Overrun => "overrun",
        Alert::GotAway => "got_away",
        Alert::SovietsAhead => "soviets_ahead",
        Alert::PlaceReached => "place_reached",
        Alert::TankDestroyed => "tank_destroyed",
        Alert::BunkerLost => "bunker_lost",
        Alert::TankGunLost => "tank_gun_lost",
        Alert::ReserveArrived => "reserve_arrived",
        Alert::EngineersArrived => "engineers_arrived",
        Alert::WireCut => "wire_cut",
        Alert::WireRepaired => "wire_repaired",
        Alert::RadioLost => "radio_lost",
        Alert::RadioManArrived => "radio_man_arrived",
        Alert::RadioRecovered => "radio_recovered",
        Alert::RunnerPresumedDead => "runner_presumed_dead",
        Alert::OrderArrived => "order_arrived",
        Alert::ReportDemanded => "report_demanded",
        Alert::SquadDisobeyed => "squad_disobeyed",
        Alert::MenRan => "men_ran",
        Alert::SquadRan => "squad_ran",
        Alert::CaughtLying => "caught_lying",
        Alert::LeaderFell => "leader_fell",
        Alert::Replaced(None) => "replaced",
        Alert::Replaced(Some(HitBy::Bullet)) => "replaced_by_bullet",
        Alert::Replaced(Some(HitBy::Shell)) => "replaced_by_shell",
        Alert::Replaced(Some(HitBy::Grenade)) => "replaced_by_grenade",
        Alert::Replaced(Some(HitBy::Hand)) => "replaced_by_hand",
        Alert::ShotAt => "shot_at",
        Alert::PlatoonLeaderFell => "platoon_leader_fell",
        Alert::HelpArrived => "help_arrived",
        Alert::NewMenArrived => "new_men_arrived",
        Alert::Directed => "directed",
        Alert::ReportArrived => "report_arrived",
        Alert::TroubleReported => "trouble_reported",
        Alert::DivisionInTrouble => "division_in_trouble",
        Alert::ArmyAnswered => "army_answered",
        Alert::LostTheCorps => "lost_the_corps",
        Alert::CorpsInTrouble => "corps_in_trouble",
        Alert::LostTheArmy => "lost_the_army",
        Alert::PointLost => "point_lost",
        Alert::BattleOver => "battle_over",
        Alert::DivisionLost => "division_lost",
        Alert::Halt => "halt",
        Alert::JobGiven => "job_given",
        Alert::JobDone => "job_done",
        Alert::JobMissed => "job_missed",
        Alert::GetBack => "get_back",
        Alert::ToldToFire => "told_to_fire",
        Alert::OwnManHit => "own_man_hit",
        Alert::OwnManMurdered => "own_man_murdered",
    };
    name.into()
}

fn mood_name(mood: Mood) -> &'static str {
    match mood {
        Mood::Steady => "steady",
        Mood::Shaken => "shaken",
        Mood::Breaking => "breaking",
    }
}

fn seasoning_name(seasoning: Seasoning) -> &'static str {
    match seasoning {
        Seasoning::Green => "green",
        Seasoning::Seasoned => "seasoned",
        Seasoning::Veteran => "veteran",
    }
}

fn side_name(side: Side) -> &'static str {
    match side {
        Side::Finns => "finns",
        Side::Soviets => "soviets",
    }
}

fn answer_name(answer: Answer) -> &'static str {
    match answer {
        Answer::Obey => "obey",
        Answer::Improvise => "improvise",
        Answer::Refuse => "refuse",
    }
}

fn claim_name(claim: Claim) -> &'static str {
    match claim {
        Claim::Holding => "holding",
        Claim::NeedHelp => "need_help",
        Claim::Withdrawing => "withdrawing",
        Claim::NeedEngineers => "need_engineers",
        Claim::NeedSupplies => "need_supplies",
        Claim::NeedRadio(RadioHelp::Radio) => "need_radio",
        Claim::NeedRadio(RadioHelp::RadioMan) => "need_radio_man",
        Claim::NeedRadio(RadioHelp::Both) => "need_radio_and_man",
        Claim::ReserveArrived => "reserve_arrived",
        Claim::InPosition => "in_position",
        Claim::BrokenThrough => "broken_through",
        Claim::MenRan => "men_ran",
        Claim::Surrendered => "surrendered",
        Claim::AttackFailed => "attack_failed",
        Claim::AllQuiet => "all_quiet",
        Claim::Spotted(_) => "spotted",
        Claim::PatrolSaw(_) => "patrol_saw",
        Claim::PatrolSawNobody => "patrol_saw_nobody",
        Claim::PatrolRaided => "patrol_raided",
        Claim::PatrolMissing => "patrol_missing",
        Claim::NoMenForAPatrol => "no_men_for_a_patrol",
        Claim::RefusesAPatrol => "refuses_a_patrol",
        Claim::Received(Answer::Obey) => "will_obey",
        Claim::Received(Answer::Improvise) => "will_improvise",
        Claim::Received(Answer::Refuse) => "refuses",
    }
}

fn task_name(task: Task) -> &'static str {
    match task {
        Task::HoldUntilDark => "hold_until_dark",
        Task::HoldUntilNoon => "hold_until_noon",
        Task::Hold => "hold",
        Task::Withdraw => "withdraw",
        Task::SendReport => "send_report",
        Task::Defend(_) => "defend",
        Task::WithdrawTo(_) => "withdraw_to",
        Task::Attack(_) => "attack",
        Task::Patrol(_) => "patrol",
        Task::SendPlatoon { attacks: true, .. } => "platoon_attacks",
        Task::SendPlatoon { .. } => "send_platoon",
    }
}

fn minutes(steps: u64) -> i32 {
    i32::try_from(steps / u64::from(War::STEPS_PER_SECOND) / 60).expect("a trip takes hours")
}

fn carrier_name(carrier: Carrier) -> &'static str {
    match carrier {
        Carrier::Telephone => "telephone",
        Carrier::Radio => "radio",
        Carrier::Runner => "runner",
    }
}

fn mistake_name(mistake: Mistake) -> &'static str {
    match mistake {
        Mistake::Panic => "panic",
        Mistake::CutWire => "cut_wire",
        Mistake::BadSignal => "bad_signal",
        Mistake::ShakenRunner => "shaken_runner",
        Mistake::HumanError => "human_error",
    }
}

fn by_name<T: Copy>(name: &GString, all: &[T], name_of: fn(T) -> &'static str) -> T {
    let name = name.to_string();
    let found = all.iter().find(|each| name_of(**each) == name);
    *found.unwrap_or_else(|| panic!("there is no {name}"))
}

fn whole(number: i32) -> usize {
    usize::try_from(number).expect("nothing here is counted below 0")
}

fn count(number: usize) -> i32 {
    i32::try_from(number).expect("a battle has only a few hundred fighters")
}

fn spot(vector: Vector2) -> Spot {
    Spot::new(vector.x, vector.y)
}

fn vector(spot: Spot) -> Vector2 {
    Vector2::new(spot.x, spot.z)
}

/// Each one is turned its own way, so that they don't all look the same.
fn standing_at(x: f32, z: f32, scale: f32) -> Transform3D {
    let turned = Basis::from_axis_angle(Vector3::UP, own_number(x, z) * std::f32::consts::TAU);
    let size = Basis::from_scale(Vector3::splat(scale));
    Transform3D::new(turned * size, on_the_ground(Vector2::new(x, z), 0.0))
}

/// The same for something that reaches a metre to every side and lies along the slope of the ground.
fn lying_at(x: f32, z: f32, scale: f32) -> Transform3D {
    let level = standing_at(x, z, scale);
    let height = |x: f32, z: f32| on_the_ground(Vector2::new(x, z), 0.0).y;
    let east = (height(x + scale, z) - height(x - scale, z)) / (2.0 * scale);
    let south = (height(x, z + scale) - height(x, z - scale)) / (2.0 * scale);
    let slope = Basis::from_cols(
        Vector3::new(1.0, east, 0.0),
        Vector3::UP,
        Vector3::new(0.0, south, 1.0),
    );
    Transform3D::new(slope * level.basis, level.origin)
}

/// A tree that has broken off a little above its foot and lies in this direction, with its tip on the ground.
fn fallen(foot: Vector3, bearing: f32, tall: f32) -> Transform3D {
    /// How high it broke, and how far above the ground its branches keep the tip, as parts of its height.
    const BROKE_AT: f32 = 0.04;
    const TIP_ABOVE: f32 = 0.02;
    let (sin, cos) = bearing.sin_cos();
    let broke = foot + Vector3::UP * (BROKE_AT * tall);
    let under_its_tip = Vector2::new(foot.x - sin * tall, foot.z + cos * tall);
    let tip = on_the_ground(under_its_tip, TIP_ABOVE * tall);
    let along = (tip - broke).normalized();
    let aside = along.cross(Vector3::UP).normalized();
    let rolled = Basis::from_cols(aside, along, aside.cross(along))
        * Basis::from_axis_angle(
            Vector3::UP,
            own_number(foot.x, foot.z) * std::f32::consts::TAU,
        );
    Transform3D::new(rolled * Basis::from_scale(Vector3::splat(tall)), broke)
}

/// From 0 to 1, always the same for what stands here.
fn own_number(x: f32, z: f32) -> f32 {
    (x * 12.9898 + z * 78.233).sin().abs() * 437.585 % 1.0
}

/// Something drawn at this x and z, this far above the ground.
fn on_the_ground(at: Vector2, above: f32) -> Vector3 {
    land::drawn(land::point_under(at.x, at.y), above)
}

/// Transforms as the buffer of a MultiMesh, which takes them all at once.
fn buffer(transforms: impl Iterator<Item = Transform3D>) -> PackedFloat32Array {
    let numbers = transforms.flat_map(|it| rows(it).into_iter().flatten());
    numbers.collect()
}

fn rows(transform: Transform3D) -> [[f32; 4]; 3] {
    let row = |row: Vector3, origin: f32| [row.x, row.y, row.z, origin];
    let [x, y, z] = transform.basis.rows;
    let origin = transform.origin;
    [row(x, origin.x), row(y, origin.y), row(z, origin.z)]
}
