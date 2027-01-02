use std::f32::consts::PI;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::Land;
use crate::air::Deeds;
use crate::battle::{PLATOON, SQUADS, can_be_a_man_of};
use crate::close_by::{CLOSE_BY, CloseBy};
use crate::day::DAY;
use crate::elsewhere::LeftBehind;
use crate::felled::Felled;
use crate::ground::LINE;
use crate::morale::Morale;
use crate::patrol::seconds_for;
use crate::people::{Event, Names, Person};
use crate::ranks::{Held, Rank, left_in};
use crate::skill::Skills;
use crate::soldier::SoldierPost;
use crate::terrain::{Mover, Point, Strongpoint};
use crate::trace::{Thing, What, Who};
use crate::war::{Parted, steps_in};
use crate::water::Frozen;
use crate::whole_front::WholeFront;
use crate::{
    Alert, ArmyCommand, Automation, Band, Command, Commander, CorpsCommand, Dead, Fighter,
    Formation, General, Look, Mission, Neighbour, Place, Post, Priority, Punishment, Relations,
    Sector, SectorCommand, SeededRandom, Side, Site, Spot, SupremeCommand, TankGun, Task,
    UnitBattle, War, Works, Wreck,
};

/// A line can't be taken up again with Soviets this close to it, in metres.
const TOO_CLOSE: f32 = 500.0;
/// The player notices shells that burst this close to them, and shots at someone this close to them or to a
/// man of their squad. It is news once nobody has shot at them for this long.
const SHELLS_CLOSE: f32 = 60.0;
const BULLETS_CLOSE: f32 = 15.0;
const QUIET_FOR: u64 = steps_in(60);
/// Men of the player's squad who are this close are with them, in metres.
const WITH_THE_PLAYER: f32 = 100.0;
/// With fewer men than this, a Replacement leads another platoon. The Platoon Leader, the sergeant, two
/// runners, the radio man and four Squad Leaders leave one whom the player can be as a soldier.
pub(crate) const ENOUGH_TO_LEAD: usize = 10;

/// The platoon is at a place once it is this close, in metres.
const AT_A_PLACE: f32 = 200.0;
/// The company sends its platoon somewhere else if that is further than this from where it was.
const ELSEWHERE: f32 = 150.0;
/// How long Soviets look for a platoon that has got away from them.
const LOSE_SIGHT_FOR: u64 = steps_in(10 * 60);
/// How much longer than the way there an Order leaves the platoon, on top of twice the way.
const TIME_TO_SET_OUT: u64 = steps_in(15 * 60);
/// A company commander only has to pass on what the Staff has worked out.
const PASSED_ON: f32 = 0.2;
/// The ground moves on with the Platoon Leader once they are this far from the middle of a line in the
/// country, or this close to the edge of a strongpoint.
const MOVES_ON_AFTER: f32 = 40.0;
const LEAVES_A_STRONGPOINT: f32 = 90.0;
/// A platoon takes up a strongpoint once its leader is this close to the middle of the trench.
const TAKES_UP_WITHIN: f32 = 60.0;
/// Works that face south are no use against Soviets who come from further to the side than this.
const FROM_THE_SIDE: f32 = PI / 3.0;
/// Soviets who stay where they are are met at this distance.
const MEETS_AT: RangeInclusive<f32> = 60.0..=110.0;
/// Shells of the Finnish guns are shown one by one if they are meant for a place this close.
const HEARS_GUNS_WITHIN: f32 = 500.0;
/// Bombs fall on more ground than shells.
const HEARS_BOMBS_WITHIN: f32 = 700.0;

/// How often the men fill their pockets from what their company has, while nobody attacks.
const FILLS_POCKETS_EVERY: u64 = steps_in(60);
/// The AI Platoon Leader takes up the line once they are this close to it, in metres.
const TAKES_UP_THE_LINE_WITHIN: f32 = 25.0;

/// Someone whom the player can be, wherever in the sector they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seat {
    /// The Supreme Commander, whom everyone is under.
    SupremeCommander,
    /// The general of the army that the player's division is in.
    ArmyGeneral,
    /// The general of the corps that the player's division is under.
    CorpsGeneral,
    BranchGeneral,
    /// The leader of this platoon, by its company and its number there.
    Platoon(usize, usize),
    /// The leader of this squad of a platoon.
    Squad(usize, usize, usize),
    /// A soldier of a squad, by his number in it, counted from 0.
    Soldier(usize, usize, usize, usize),
}

/// Someone the player has been. What others think of them and what they have learned is theirs alone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Character {
    seat: Seat,
    relations: Relations,
    brings: (Skills, f32),
    /// Which man he is and what he has done today, if he is a soldier.
    serves: Option<(Person, Option<SoldierPost>)>,
}

/// What others think of someone, and what they have learned.
type Someone = (Relations, (Skills, f32));

/// The battle for the sector as a Platoon Leader or Squad Leader plays it: their platoon man by man, and everyone else
/// as the Branch General's map has them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Front {
    pub(crate) random: SeededRandom,
    pub(crate) war: War,
    pub(crate) sector: Sector,
    pub(crate) general: General,
    /// The Sectors beside this one, if the whole front is played.
    pub(crate) others: Option<WholeFront>,
    /// What the player has left behind in each division they have been in.
    pub(crate) elsewhere: Vec<LeftBehind>,
    /// The platoon's company, and which of its platoons it is.
    pub(crate) platoon: (usize, usize),
    at: Point,
    /// The group that the platoon has met in the sector and fights.
    pub(crate) met: Option<usize>,
    /// The ground that the platoon is on.
    pub(crate) site: Site,
    /// Every strongpoint of the sector, as the platoon left it.
    pub(crate) strongpoints: Vec<(Site, Works)>,
    /// Where the platoon was when the player took it over, or when it last took up a line. Its telephone
    /// wire ends there.
    home: Point,
    /// Where its company wants it.
    post: Point,
    /// When the Order was written that the platoon has last made a start on.
    follows: Option<u64>,
    /// The way that the player has chosen on the map, with the next point last.
    way: Vec<Point>,
    /// The same for a player who marches without the platoon.
    own_way: Vec<Point>,
    out_of_sight_until: u64,
    /// Who the player is. The AI does what the others do.
    seat: Seat,
    pub(crate) characters: Vec<Character>,
    /// Whom the player has lost today. Nobody takes their place before tomorrow.
    pub(crate) fell_today: Vec<Seat>,
    /// Whether the AI Platoon Leader has the platoon in its line.
    is_lined_up: bool,
    /// When the mission began of which the player knows that it falls close to the platoon.
    guns_heard: Option<u64>,
    /// The flights whose bombs the player hears falling close to the platoon, by their numbers.
    bombs_heard: Vec<u32>,
    /// How much had been dug and burnt when the platoon last looked around.
    fieldworks_known: usize,
    /// When someone outside the player's own fight has last shot at them or close to them.
    shot_at: Option<u64>,
    close_by: CloseBy,
    /// Fights close by, where everyone is real too.
    pub(crate) neighbours: Vec<Neighbour>,
    /// Everyone else close by, who can fight anyone they see.
    pub(crate) bands: Vec<Band>,
    /// Everyone near the player who is in none of these.
    pub(crate) ranks: Vec<Rank>,
    /// Who is in the ranks that are too far off to tell apart.
    pub(crate) held: Vec<Held>,
    /// Those who have run from the ranks and are still on their way to the rear.
    pub(crate) runaways: Vec<Rank>,
    pub(crate) names: Names,
    /// Who has arrived and left since someone last asked, if anyone wants to know.
    #[serde(skip)]
    pub(crate) log: Option<Vec<Event>>,
}

impl Front {
    pub fn new(seed: u64) -> Self {
        Self::on(Land::summa(), seed)
    }

    fn on(land: Land, seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut sector = Sector::at(land, random.next_u64());
        let general = General::new(&mut sector);
        let (unit, index) = land.finns.player;
        sector.take_by_hand((unit, index), sector.platoon((unit, index)).at);
        Self::with(random, sector, general, Seat::Platoon(unit, index))
    }

    /// The same battle for a player who begins as the leader of a squad.
    pub fn of_a_squad_leader(seed: u64) -> Self {
        Self::at_a_post(seed, Post::SquadLeader)
    }

    /// The same battle for a player who begins as the Branch General.
    pub fn of_a_general(seed: u64) -> Self {
        Self::at_a_post(seed, Post::BranchGeneral)
    }

    /// The same battle for a player who begins at this Post.
    pub fn at_a_post(seed: u64, post: Post) -> Self {
        Self::at_a_post_on(Land::summa(), seed, post)
    }

    fn at_a_post_on(land: Land, seed: u64, post: Post) -> Self {
        match post {
            Post::PlatoonLeader => Self::on(land, seed),
            Post::SquadLeader | Post::Soldier => {
                let mut front = Self::on(land, seed);
                let (unit, index) = front.platoon;
                front.take(if post == Post::Soldier {
                    Seat::Soldier(unit, index, 1, 1)
                } else {
                    Seat::Squad(unit, index, 1)
                });
                front
            }
            Post::CorpsGeneral | Post::ArmyGeneral | Post::SupremeCommander => {
                panic!("one division alone has nobody above it")
            }
            Post::BranchGeneral => {
                let sector = Sector::at(land, seed);
                let general = General::who_waits(&sector);
                let random = SeededRandom::new(seed);
                Self::with(random, sector, general, Seat::BranchGeneral)
            }
        }
    }

    /// The player's battle is one of many that go on side by side, at this place in their line.
    pub fn of_many(seed: u64, post: Post, lands: &[Land], own: usize) -> Self {
        let others = WholeFront::new(seed, lands, Some(own));
        // These are above the general of one of the divisions.
        let above = match post {
            Post::CorpsGeneral => Some(Seat::CorpsGeneral),
            Post::ArmyGeneral => Some(Seat::ArmyGeneral),
            Post::SupremeCommander => Some(Seat::SupremeCommander),
            _ => None,
        };
        let begins_as = above.map_or(post, |_| Post::BranchGeneral);
        let mut front = Self::at_a_post_on(lands[own].in_the_winter_of(seed), seed, begins_as);
        front.others = Some(others);
        front.sector.is_automated_as(&Automation::default(), own);
        front.others_go_along();
        if let Some(seat) = above {
            front.take(seat);
        }
        front
    }

    /// Every other Sector, if the whole front is played.
    pub fn other_sectors(&self) -> Option<&WholeFront> {
        self.others.as_ref()
    }

    /// The history of a whole front would grow without end, so only its last day is kept.
    fn forgets_what_is_long_over(&mut self) {
        if self.others.is_some() {
            self.sector.forgets_all_but_the_last_day();
        }
    }

    /// Whether the next step doesn't have to wait for the rest of the front.
    pub(crate) fn others_are_ready(&self) -> bool {
        let others = self.others.as_ref();
        others.is_none_or(|others| others.is_ready_after(self.sector.steps()))
    }

    /// The rest of the front gets as far as the player's Sector has. Returns whether a Strategic Point has
    /// been lost anywhere.
    pub(crate) fn others_go_along(&mut self) -> bool {
        let others = self.others.as_mut();
        others.is_some_and(|others| others.go_along(&mut self.sector))
    }

    fn with(random: SeededRandom, sector: Sector, general: General, seat: Seat) -> Self {
        let mut front = Self::without_names(random, sector, general, seat);
        front.names_everyone();
        front
    }

    pub(crate) fn without_names(
        mut random: SeededRandom,
        sector: Sector,
        general: General,
        seat: Seat,
    ) -> Self {
        let land = sector.land;
        let player = Some(land.finns.player);
        let player = player.filter(|it| sector.platoon(*it).everyone() >= ENOUGH_TO_LEAD);
        let player = player.unwrap_or_else(|| sector.strongest_platoon());
        let at = sector.platoon(player).at;
        let relations = Relations::new(random.next_u64());
        let platoon = sector.platoon(player);
        let morale = (platoon.morale, usual_morale(&relations, &sector, player.0));
        let new = (Skills::OF_A_NEW_FINN, 0.0);
        let war = War::in_the_sector(
            land,
            random.next_u64(),
            sector.steps(),
            platoon.everyone(),
            morale,
            relations,
            new,
        );
        let built = |part: Strongpoint| {
            let site = Site::strongpoint(land, part.at);
            (site, Works::on(site))
        };
        let mut front = Self {
            random,
            war,
            general,
            others: None,
            elsewhere: Vec::new(),
            platoon: player,
            at,
            met: None,
            site: Site::in_the_country(land, at, land.faces()),
            strongpoints: land.ground.own_strongpoints().map(built).collect(),
            home: at,
            post: sector.units()[player.0].post(player.1),
            follows: None,
            way: Vec::new(),
            own_way: Vec::new(),
            out_of_sight_until: 0,
            seat,
            characters: Vec::new(),
            fell_today: Vec::new(),
            is_lined_up: true,
            guns_heard: None,
            bombs_heard: Vec::new(),
            fieldworks_known: 0,
            shot_at: None,
            close_by: CloseBy::default(),
            neighbours: Vec::new(),
            bands: Vec::new(),
            ranks: Vec::new(),
            held: Vec::new(),
            runaways: Vec::new(),
            names: Names::default(),
            log: None,
            sector,
        };
        front.starts_with_what_there_is();
        front.begins_at(at);
        if front.is_led() {
            front.ranks_go_on();
        }
        front
    }

    pub fn war(&self) -> &War {
        &self.war
    }

    pub fn sector(&self) -> &Sector {
        &self.sector
    }

    /// Where the player's platoon is on the map.
    pub fn place(&self) -> Place {
        self.at.into()
    }

    /// The ground that the platoon is on, from which every `Spot` is measured.
    pub fn site(&self) -> &Site {
        &self.site
    }

    /// Where the Platoon Leader is on the map.
    pub fn leader_place(&self) -> Place {
        self.within(self.leader_at()).into()
    }

    /// Where the player is on the map, if they lead a platoon or a squad.
    pub fn player_place(&self) -> Place {
        let spot = self.war.battle().player().spot;
        self.within(self.site.point(spot)).into()
    }

    /// Where the middle of this squad is on the map, if anyone is left of it.
    pub fn squad_place(&self, squad: usize) -> Option<Place> {
        let middle = self.war.battle().middle_of(squad)?;
        Some(self.within(self.site.point(middle)).into())
    }

    /// The nearest place to this one that is on the map.
    fn within(&self, at: Point) -> Point {
        self.sector.land.ground.within(at)
    }

    /// The way of the platoon from one place to another.
    fn way_from(&self, from: Point, to: Point) -> Vec<Point> {
        let ground = &self.sector.land.ground;
        ground.way_for_men(
            from,
            to,
            Mover::Skis,
            self.sector.land.ice(self.sector.steps()),
        )
    }

    fn leader_at(&self) -> Point {
        self.site.point(self.war.battle().leader().spot)
    }

    /// Where the Order that counts wants the platoon.
    pub fn ordered_to(&self) -> Place {
        self.belongs_at().into()
    }

    /// Where the player and whoever they lead are on their way to, if the player has chosen a place on the map.
    pub fn marches_to(&self) -> Option<Place> {
        let way = if self.is_led_by_the_ai() {
            &self.own_way
        } else {
            &self.way
        };
        way.first().map(|end| (*end).into())
    }

    /// Everyone else who can be seen, as the sector knows them.
    pub fn others_in_sight(&self) -> Vec<Formation> {
        let mut others = self.sector.in_sight();
        others.retain(|it| !self.bands.iter().any(|band| band.is(it)));
        others
    }

    /// Whoever fell today outside the platoon's own fights.
    pub fn others_dead(&self) -> &[Dead] {
        self.sector.dead()
    }

    /// Tanks that nobody can use any more, outside the fights that still go on.
    pub fn wrecks(&self) -> &[Wreck] {
        self.sector.wrecks()
    }

    /// The trees this close to a place that shells have broken.
    pub fn felled_trees(&self, at: Point, within: f32) -> Vec<Felled> {
        let ground = &self.site.land().ground;
        self.war.battle().holes.felled_near(ground, at, within)
    }

    /// Every strongpoint in the trenches from west to east, trench by trench, with what is left of it.
    pub fn strongpoints(&self) -> impl Iterator<Item = (&Site, &Works)> {
        self.strongpoints.iter().map(|(site, works)| {
            let close_by = self.neighbours.iter().find(|it| it.site() == site);
            if self.site.is_built && self.site == *site {
                (site, self.war.battle().works())
            } else if let Some(neighbour) = close_by {
                (site, neighbour.battle().works())
            } else {
                (site, works)
            }
        })
    }

    /// Every bunker on the map, where it stands and whether it still does. In the sector's own fights
    /// they are lost by the number, and not one by one.
    pub fn bunkers(&self) -> Vec<(&Site, Spot, bool)> {
        let mut all = Vec::new();
        for (site, works) in self.strongpoints() {
            let lost = self.sector.bunkers_lost_at(site.line());
            let is_fought_here = self.neighbours.iter().any(|it| it.site() == site);
            let is_its_own = self.site == *site || is_fought_here;
            for (index, bunker) in works.bunkers().iter().enumerate() {
                let stands = !bunker.destroyed && (is_its_own || index >= lost);
                all.push((site, bunker.spot, stands));
            }
        }
        all
    }

    /// The regiment's anti-tank guns, where each stands and whether it still can fire.
    pub fn tank_guns(&self) -> Vec<(&Site, Spot, bool)> {
        let sites = self.strongpoints.iter().map(|(site, _)| site);
        let gun = |site| Some((site, self.sector.tank_gun_at(Site::line(site))?));
        let guns = sites.filter_map(gun);
        guns.map(|(site, gun)| (site, TankGun::SPOT, !gun.lost))
            .collect()
    }

    /// The player shoots at the Soviet nearest to where they aim. The others are everyone outside the
    /// platoon's own fight where they are drawn now.
    pub fn shoots(&mut self, aim: Spot, others: &[Formation]) {
        self.player_sees_strangers();
        self.war.shoots(aim, others);
        self.player_shots_arrive();
    }

    /// The player fires where they look over their weapon.
    pub fn fires(&mut self, look: Look) {
        self.war.fires(look);
    }

    pub fn command(&mut self, command: Command) {
        match command {
            // Where the platoon goes isn't for one of its men to say, but they can go themselves.
            Command::March(place) if self.is_led_by_the_ai() => self.marches_alone(place.into()),
            Command::Walk(way) if way == Spot::new(0.0, 0.0) && !self.own_way.is_empty() => {}
            Command::Walk(_) if self.is_led_by_the_ai() => {
                self.stops_marching();
                self.war.command(command);
            }
            Command::March(place) => self.marches(place.into()),
            Command::Walk(way) if way == Spot::new(0.0, 0.0) && !self.way.is_empty() => {}
            Command::Walk(_) => {
                self.way.clear();
                self.war.command(command);
            }
            _ => self.with_the_trace(|war| war.command(command)),
        }
    }

    /// The platoon does something that belongs into the trace, which the sector keeps.
    fn with_the_trace<T>(&mut self, does: impl FnOnce(&mut War) -> T) -> T {
        std::mem::swap(&mut self.sector.trace, &mut self.war.trace);
        let result = does(&mut self.war);
        std::mem::swap(&mut self.sector.trace, &mut self.war.trace);
        result
    }

    fn marches(&mut self, to: Point) {
        let battle = self.war.battle();
        if battle.is_attacked() || battle.leader().fallen || self.war.ending().is_some() {
            return;
        }
        let from = self.within(self.leader_at());
        self.way = self.way_from(from, to);
        self.way.reverse();
        for squad in 0..self.war.battle().squads() {
            self.with_the_trace(|war| war.command(Command::CallSquad(squad)));
        }
    }

    /// A Squad Leader takes their squad along, and a soldier goes by himself.
    fn marches_alone(&mut self, to: Point) {
        if self.war.battle().player().fallen || self.war.ending().is_some() {
            return;
        }
        self.own_way = self.way_from(self.player_place().into(), to);
        self.own_way.reverse();
        if let Seat::Squad(.., squad) = self.seat {
            self.with_the_trace(|war| war.command(Command::CallSquad(squad)));
        }
    }

    /// Whoever leads the platoon or marches without it stays where they are.
    fn stops_marching(&mut self) {
        if self.is_led_by_the_ai() {
            self.own_way.clear();
            self.stands_still();
        } else if !self.way.is_empty() {
            self.way.clear();
            self.stands_still();
        }
    }

    fn stands_still(&mut self) {
        let stand = Spot::new(0.0, 0.0);
        if self.is_led_by_the_ai() {
            self.war.player_marches(None, stand);
        } else {
            self.war.command(Command::Walk(stand));
        }
    }

    /// Goes on to the next point of the way without the platoon.
    fn player_marches_on(&mut self, alerts: &mut Vec<Alert>) {
        let here: Point = self.site.point(self.war.battle().player().spot);
        let Some(next) = self.own_way.last() else {
            return;
        };
        if self.war.battle().player().fallen {
            self.stops_marching();
            return;
        }
        if here.distance(*next) <= 3.0 {
            self.own_way.pop();
        }
        let Some(ahead) = self.own_way.last().map(|next| self.site.spot(*next)) else {
            self.stops_marching();
            alerts.push(Alert::PlaceReached);
            return;
        };
        let spot = self.war.battle().player().spot;
        let pace = (self.sector.land).pace(here, Mover::Skis, self.sector.steps);
        self.war.player_marches(
            pace.map(crate::battle::pace),
            Spot::new(ahead.x - spot.x, ahead.z - spot.z),
        );
    }

    /// Who has won the battle for the sector, once it is over.
    pub fn winner(&self) -> Option<Side> {
        self.sector.winner()
    }

    /// Whether the player is with the platoon, as its leader or the leader of a squad. Otherwise they
    /// command the sector.
    pub fn is_led(&self) -> bool {
        !matches!(
            self.seat,
            Seat::BranchGeneral | Seat::CorpsGeneral | Seat::ArmyGeneral | Seat::SupremeCommander
        )
    }

    /// Who the player is.
    pub fn seat(&self) -> Seat {
        match self.seat {
            // Others may have joined or left the squad ahead of him.
            Seat::Soldier(unit, index, squad, number) => {
                let number = self.war.battle().number_in_the_squad().unwrap_or(number);
                Seat::Soldier(unit, index, squad, number)
            }
            seat => seat,
        }
    }

    pub fn post(&self) -> Post {
        match self.seat {
            Seat::SupremeCommander => Post::SupremeCommander,
            Seat::ArmyGeneral => Post::ArmyGeneral,
            Seat::CorpsGeneral => Post::CorpsGeneral,
            Seat::BranchGeneral => Post::BranchGeneral,
            Seat::Platoon(..) => Post::PlatoonLeader,
            Seat::Squad(..) => Post::SquadLeader,
            Seat::Soldier(..) => Post::Soldier,
        }
    }

    /// The company of the platoon that is fought man by man, and which of its platoons it is.
    pub fn platoon(&self) -> (usize, usize) {
        self.platoon
    }

    pub fn command_sector(&mut self, command: SectorCommand) {
        if self.seat == Seat::BranchGeneral {
            self.sector.trace.acts_as_the_player();
            self.sector.command(command);
            self.sector.trace.has_acted();
            self.leaves_a_lost_division();
        }
    }

    /// Whether the player can become this one now. Whoever has fallen or lost their men can't lead
    /// before tomorrow.
    pub fn can_take(&self, seat: Seat) -> bool {
        let is_underway = !self.sector.is_day_over() && self.sector.winner().is_none();
        is_underway
            && seat != self.seat()
            && !self.has_fallen(seat)
            && match seat {
                Seat::SupremeCommander => self.others.is_some() && self.sector.has_generals_above(),
                Seat::ArmyGeneral => {
                    self.others.is_some() && self.sector.roll.army_general().is_some()
                }
                Seat::CorpsGeneral => self.others.is_some() && self.sector.roll.corps().is_some(),
                Seat::BranchGeneral => true,
                Seat::Platoon(unit, index) => self.has_enough_men((unit, index), None),
                Seat::Squad(unit, index, squad) => self.has_enough_men((unit, index), Some(squad)),
                Seat::Soldier(unit, index, squad, number) => {
                    self.has_such_a_man((unit, index), squad, number)
                }
            }
    }

    /// The first man of this squad whom the player can become as a soldier, if there is one.
    pub fn a_soldier_to_take(&self, platoon: (usize, usize), squad: usize) -> Option<Seat> {
        let (unit, index) = platoon;
        let mut men = (1..PLATOON).map(|number| Seat::Soldier(unit, index, squad, number));
        men.find(|seat| self.can_take(*seat))
    }

    fn has_fallen(&self, seat: Seat) -> bool {
        let is_the_player = seat == self.seat() && self.is_led();
        self.fell_today.contains(&seat) || is_the_player && self.war.battle().player().fallen
    }

    /// Whether there is such a soldier. The men of another platoon aren't told apart until the player
    /// is among them.
    fn has_such_a_man(&self, platoon: (usize, usize), squad: usize, number: usize) -> bool {
        let battle = self.war.battle();
        if self.platoon != platoon {
            return self.has_enough_men(platoon, Some(squad)) && can_be_a_man_of(squad, number);
        }
        self.war.ending().is_none()
            && squad < battle.squads()
            && battle.can_be_a_soldier(squad, number)
    }

    /// Whether this platoon has anyone left to lead, and this squad of it.
    fn has_enough_men(&self, platoon: (usize, usize), squad: Option<usize>) -> bool {
        let everyone = |(unit, index): (usize, usize)| {
            let company = self.sector.units().get(unit)?;
            Some(company.platoons().get(index)?.everyone())
        };
        let battle = self.war.battle();
        if self.platoon != platoon {
            let is_known = squad.is_none_or(|squad| squad < SQUADS);
            return is_known && everyone(platoon).is_some_and(|men| men >= ENOUGH_TO_LEAD);
        }
        self.war.ending().is_none()
            && match squad {
                Some(squad) => squad < battle.squads() && battle.can_be_led(squad),
                None => !battle.leader().fallen,
            }
    }

    /// Whether the player can go from the sector to their platoon or back now.
    /// The same Post as the player has now, in this platoon.
    pub fn like_mine_in(&self, (unit, index): (usize, usize)) -> Seat {
        match self.seat {
            Seat::SupremeCommander
            | Seat::ArmyGeneral
            | Seat::CorpsGeneral
            | Seat::BranchGeneral => self.seat,
            Seat::Platoon(..) => Seat::Platoon(unit, index),
            Seat::Squad(.., squad) => Seat::Squad(unit, index, squad),
            Seat::Soldier(.., squad, number) => Seat::Soldier(unit, index, squad, number),
        }
    }

    pub fn can_switch(&self) -> bool {
        self.can_take(self.other_post())
    }

    /// The player takes over the other Post, and the AI the one they leave. Everything else goes on.
    pub fn switch(&mut self) {
        self.take(self.other_post());
    }

    /// The sector for whoever leads men there. For the Branch General, their own platoon.
    fn other_post(&self) -> Seat {
        if self.is_led() {
            return Seat::BranchGeneral;
        }
        Seat::Platoon(self.platoon.0, self.platoon.1)
    }

    /// The player is someone else from now on, and the AI whoever they were. Everything else goes on.
    pub fn take(&mut self, seat: Seat) {
        self.becomes(seat, None);
    }

    /// Whether the player has lost their Post for good by tomorrow, because they fell or were punished with
    /// Removal or Execution.
    pub fn loses_the_post(&self) -> bool {
        match self.seat {
            // The next one goes on in the same Post.
            Seat::SupremeCommander | Seat::ArmyGeneral | Seat::CorpsGeneral => false,
            Seat::BranchGeneral => self.sector.loses_its_general(),
            Seat::Platoon(..) => self.war.is_followed_by_a_replacement(),
            Seat::Squad(..) | Seat::Soldier(..) => self.war.loses_the_squad(),
        }
    }

    /// A player who has fallen is the nearest living leader of the same kind at once, in another division if
    /// their own has none left. Returns whether there was one.
    pub fn replaces_the_fallen(&mut self) -> bool {
        self.is_led()
            && self.war.battle().player().fallen
            && (self.starts_over() || self.starts_over_elsewhere())
    }

    /// The player is the nearest other leader of the same kind, whom the squads trust a little less than
    /// the one before and who has no Skills or experience. Returns whether there was one. A division has no
    /// other general.
    pub fn starts_over(&mut self) -> bool {
        let Some(seat) = self.nearest_like_the_player() else {
            return false;
        };
        let trusted = self.war.player_relations().trust;
        let relations = self.someone_new().starting_over(trusted);
        self.becomes(seat, Some((relations, (Skills::NONE, 0.0))));
        true
    }

    fn nearest_like_the_player(&self) -> Option<Seat> {
        let here = self.site.point(self.war.battle().player().spot);
        let units = self.sector.units().iter().enumerate();
        let platoons = units.flat_map(|(unit, company)| {
            let platoons = company.platoons().iter().enumerate();
            platoons.map(move |(index, platoon)| ((unit, index), platoon.at))
        });
        let mut seats = Vec::new();
        for ((unit, index), at) in platoons {
            let is_its_own = (unit, index) == self.platoon;
            match self.seat {
                Seat::SupremeCommander
                | Seat::ArmyGeneral
                | Seat::CorpsGeneral
                | Seat::BranchGeneral => return None,
                Seat::Platoon(..) => seats.push((Seat::Platoon(unit, index), at)),
                Seat::Squad(..) if is_its_own => {
                    let battle = self.war.battle();
                    let squads = (0..battle.squads()).filter_map(|squad| {
                        let middle = battle.middle_of(squad)?;
                        Some((Seat::Squad(unit, index, squad), self.site.point(middle)))
                    });
                    seats.extend(squads);
                }
                Seat::Squad(..) => {
                    seats.extend((0..SQUADS).map(|squad| (Seat::Squad(unit, index, squad), at)));
                }
                Seat::Soldier(..) if is_its_own => {
                    let battle = self.war.battle();
                    for squad in 0..battle.squads() {
                        seats.extend(battle.men_of(squad).enumerate().map(|(number, man)| {
                            let at = self.site.point(battle.fighters()[man].spot);
                            (Seat::Soldier(unit, index, squad, number), at)
                        }));
                    }
                }
                // Its leader comes first.
                Seat::Soldier(..) => {
                    seats.extend(
                        (0..SQUADS).map(|squad| (Seat::Soldier(unit, index, squad, 1), at)),
                    );
                }
            }
        }
        let open = seats.into_iter().filter(|(seat, _)| self.can_take(*seat));
        let away = |it: &(Seat, Point)| it.1.distance(here);
        let nearest = open.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.map(|(seat, _)| seat)
    }

    /// The player is whoever has this seat, or this one in their place.
    fn becomes(&mut self, seat: Seat, someone: Option<Someone>) {
        assert!(self.can_take(seat), "there is someone to be");
        let was_led = self.is_led();
        let was_the_general = self.seat == Seat::BranchGeneral;
        self.own_way.clear();
        self.war.player_marches(None, Spot::new(0.0, 0.0));
        self.leaves_the_neighbours();
        self.follows_the_soldiers();
        self.remembers_the_player();
        self.sector.trace.is_over(Thing::PlayerTookOver);
        let (Seat::Platoon(unit, index)
        | Seat::Squad(unit, index, _)
        | Seat::Soldier(unit, index, ..)) = seat
        else {
            if was_led {
                self.leaves_the_platoon();
            }
            // Nobody sees where they go from now on.
            self.ranks.clear();
            self.runaways.clear();
            if was_the_general {
                self.general.takes_over(&self.sector);
            }
            self.takes_a_headquarters(seat);
            return;
        };
        self.leads_from_above(None, None);
        let is_the_same = self.platoon == (unit, index);
        if was_the_general {
            self.general.takes_over(&self.sector);
        } else if was_led && !is_the_same {
            self.leaves_the_platoon();
        }
        if !is_the_same {
            let leader = someone.filter(|_| matches!(seat, Seat::Platoon(..)));
            self.leads_another((unit, index), leader);
        } else if !was_led {
            self.takes_the_platoon();
        }
        self.seat = match seat {
            Seat::Squad(_, _, squad) => self.takes_a_squad(squad, someone),
            Seat::Soldier(_, _, squad, number) => self.takes_a_man(squad, number, someone),
            // Too few may have been left of it.
            _ => {
                self.war.is_led_by_the_player();
                Seat::Platoon(self.platoon.0, self.platoon.1)
            }
        };
        self.is_lined_up = false;
        let (unit, index) = self.platoon;
        match self.seat {
            Seat::Squad(_, _, squad) | Seat::Soldier(_, _, squad, _) => {
                self.sector
                    .player_takes_over(Who::Squad(unit, index, squad));
            }
            _ if was_led && is_the_same => {
                self.sector.player_takes_over(Who::Platoon(unit, index));
            }
            _ => {}
        }
        self.war.battle.departed = Default::default();
        self.with_the_trace(War::knows_its_radio);
        if !was_led || !is_the_same {
            self.ranks_go_on();
        }
        self.names_everyone();
        if !is_the_same {
            self.meets_the_soldiers();
        }
    }

    /// The player is the general of the division, or someone above them.
    pub(crate) fn takes_a_headquarters(&mut self, seat: Seat) {
        self.seat = seat;
        let roll = &self.sector.roll;
        let leads = |it: Option<&Commander>| it.map(|it| it.leads.clone());
        let (corps, army, who) = match seat {
            Seat::CorpsGeneral => (leads(roll.corps()), None, Who::Above(0)),
            Seat::ArmyGeneral => (None, leads(roll.army()), Who::Above(roll.above.len() - 1)),
            Seat::SupremeCommander => (None, None, Who::SupremeCommander),
            _ => (None, None, Who::General),
        };
        self.leads_from_above(corps, army);
        if let Some(others) = self
            .others
            .as_mut()
            .filter(|_| seat == Seat::SupremeCommander)
        {
            others.has_a_supreme_commander(&mut self.sector);
        }
        self.sector.player_takes_over(who);
    }

    fn leads_from_above(&mut self, corps: Option<String>, army: Option<String>) {
        if let Some(others) = &mut self.others {
            others.is_led(corps, army, &mut self.sector);
        }
    }

    /// The player does something as the general of a corps. Nobody else can.
    pub fn command_corps(&mut self, command: CorpsCommand) {
        let now = self.sector.steps();
        if self.seat == Seat::CorpsGeneral
            && let Some(others) = &mut self.others
        {
            others.desk.command(command, now);
        }
    }

    /// The player does something as the General of the Army. Nobody else can.
    pub fn command_army(&mut self, command: ArmyCommand) {
        let now = self.sector.steps();
        if self.seat == Seat::ArmyGeneral
            && let Some(others) = &mut self.others
        {
            others.command_army(command, now);
        }
    }

    /// The player does something as the Supreme Commander. Nobody else can.
    pub fn command_as_supreme(&mut self, command: SupremeCommand) {
        let now = self.sector.steps();
        if self.seat == Seat::SupremeCommander
            && let Some(others) = &mut self.others
        {
            others.command_as_supreme(command, now);
        }
    }

    /// The war goes on where the corps or the army still has men, once the division that the player has been following has
    /// nobody left. Returns whether there is such a division.
    pub(crate) fn follows_another_division(&mut self) -> bool {
        let Some((own, others)) = self.division().zip(self.others.as_ref()) else {
            return false;
        };
        let fights = |it: &usize| {
            let roll = &others.rolls()[*it];
            let is_led = self.seat == Seat::SupremeCommander
                || others.desk.commands(roll)
                || others.army_desk.commands(roll);
            is_led && *it != own && others.left()[*it].anyone
        };
        let next = (0..others.sectors()).find(fights);
        next.is_some_and(|next| {
            self.goes_over_to(own, next, self.seat);
            true
        })
    }

    /// The general of a corps or an army hears only of what those below them write. Their nights pass without
    /// them.
    fn step_from_above(&mut self) -> Vec<Alert> {
        if self.sector.winner().is_some() {
            return vec![Alert::BattleOver];
        }
        if self.sector.is_day_over() && !self.next_day_of_the_general() {
            return Vec::new();
        }
        self.step_without_the_player();
        let others = self.others.as_mut();
        others.map_or_else(Vec::new, |others| {
            let mut news = others.desk.takes_news();
            news.extend(others.army_desk.takes_news());
            news.extend(others.supreme_desk.takes_news());
            news
        })
    }

    /// Keeps whoever the player is for when they come back, unless they have fallen.
    fn remembers_the_player(&mut self) {
        if !self.is_led() {
            return;
        }
        let (unit, index) = self.platoon;
        let battle = self.war.battle();
        let leads_the_platoon = Character {
            seat: Seat::Platoon(unit, index),
            relations: *self.war.relations(),
            brings: battle.leader_brings(),
            serves: None,
        };
        let mut known = vec![(leads_the_platoon, battle.leader().fallen)];
        if self.war.squad_post().is_some() || self.war.soldier_post().is_some() {
            let soldier = self.war.soldier_post().copied();
            let is_in_a_squad = Character {
                seat: self.seat(),
                relations: *self.war.player_relations(),
                brings: battle.player_brings(),
                serves: soldier.map(|today| (battle.player().person, Some(today))),
            };
            known.push((is_in_a_squad, battle.player().fallen));
        }
        for (character, has_fallen) in known {
            self.characters.retain(|it| it.seat != character.seat);
            if !has_fallen {
                self.characters.push(character);
            } else if character.seat == self.seat() {
                self.fell_today.push(self.seat());
            }
        }
    }

    fn character(&self, seat: Seat) -> Option<Someone> {
        let known = self.characters.iter().find(|it| it.seat == seat)?;
        Some((known.relations, known.brings))
    }

    /// Others have joined or left the squads of the soldiers whom the player has been, so their numbers
    /// may be others by now. Whoever has fallen is forgotten.
    fn follows_the_soldiers(&mut self) {
        let battle = &self.war.battle;
        let (unit, index) = self.platoon;
        self.characters.retain_mut(|it| {
            if !matches!(it.seat, Seat::Soldier(its, which, ..) if (its, which) == (unit, index)) {
                return true;
            }
            let person = it.serves.map(|(person, _)| person);
            let place = person.and_then(|person| battle.place_of(person));
            if let Some((squad, number)) = place {
                it.seat = Seat::Soldier(unit, index, squad, number);
            }
            place.is_some()
        });
    }

    /// The men of this platoon are others than before. The soldiers there whom the player has been are those
    /// with the same numbers.
    fn meets_the_soldiers(&mut self) {
        let battle = &self.war.battle;
        for it in &mut self.characters {
            let (Seat::Soldier(unit, index, squad, number), Some((person, _))) =
                (it.seat, &mut it.serves)
            else {
                continue;
            };
            let man = battle.men_of(squad).nth(number);
            if let Some(man) = man.filter(|_| (unit, index) == self.platoon) {
                *person = battle.fighters[man].person;
            }
        }
    }

    /// The day of each soldier whom the player has been and isn't any more is judged like the player's.
    /// Whoever is taken away for it is forgotten.
    fn judges_the_soldiers(&mut self) {
        if !self.sector.is_day_over() || self.sector.winner().is_some() {
            return;
        }
        let mut characters = std::mem::take(&mut self.characters);
        characters.retain_mut(|it| {
            let Seat::Soldier(unit, index, squad, _) = it.seat else {
                return true;
            };
            let Some((person, today)) = &mut it.serves else {
                return true;
            };
            let Some(mut today) = today.take() else {
                return true;
            };
            let verdict = today.is_judged(&mut self.random);
            let who = (Who::Squad(unit, index, squad), Who::Platoon(unit, index));
            let before = it.relations;
            self.with_the_trace(|war| war.someone_is_judged(who, &before, verdict));
            it.relations = before.after(verdict);
            let stays = verdict.punishment < Some(Punishment::Removal);
            if !stays && (unit, index) == self.platoon {
                self.war.battle.loses_to_the_court(*person);
            }
            stays
        });
        self.characters = characters;
    }

    /// Nobody knows someone new yet.
    fn someone_new(&mut self) -> Relations {
        Relations {
            day: self.war.relations().day,
            ..Relations::new(self.random.next_u64())
        }
    }

    /// The player leads this squad of the platoon, or its strongest one if nobody is left of it.
    fn takes_a_squad(&mut self, squad: usize, someone: Option<Someone>) -> Seat {
        let battle = self.war.battle();
        let squad = if battle.can_be_led(squad) {
            squad
        } else {
            battle.strongest_squad().expect("the platoon has men")
        };
        let seat = Seat::Squad(self.platoon.0, self.platoon.1, squad);
        let known = someone.or_else(|| self.character(seat));
        let relations = match known {
            Some((relations, _)) => relations,
            None => self.someone_new(),
        };
        self.war
            .is_followed_by_a_squad(squad, relations, known.map(|(_, brings)| brings));
        seat
    }

    /// The player is this soldier of the platoon, or else the nearest that there is to him.
    fn takes_a_man(&mut self, squad: usize, number: usize, someone: Option<Someone>) -> Seat {
        let battle = self.war.battle();
        let (squad, number) = (0..battle.squads())
            .map(|later| (squad + later) % battle.squads())
            .find_map(|squad| {
                let men = 0..battle.men_of(squad).count();
                let free = men.filter(|number| battle.can_be_a_soldier(squad, *number));
                let closest = free.min_by_key(|other| other.abs_diff(number));
                closest.map(|number| (squad, number))
            })
            .expect("the platoon has men");
        let seat = Seat::Soldier(self.platoon.0, self.platoon.1, squad, number);
        let known = someone.or_else(|| self.character(seat));
        let relations = match known {
            Some((relations, _)) => relations,
            None => self.someone_new(),
        };
        let brings = known.map(|(_, brings)| brings);
        let mut before = self.characters.iter().filter(|it| it.seat == seat);
        let today = before.find_map(|it| it.serves?.1);
        let today = today.filter(|_| someone.is_none());
        self.war
            .is_followed_by_a_soldier((squad, number), relations, brings, today);
        seat
    }

    fn leaves_the_platoon(&mut self) {
        let (unit, index) = self.platoon;
        let group = self.met.filter(|_| !self.awaits_a_wave());
        let left = left_in(self.war.battle(), &self.site);
        self.leave_the_fight(group, unit * crate::PLATOONS + index, left);
        if self.war.ending().is_none() {
            self.tell_the_sector();
            self.sector.takes_over(self.platoon);
        }
        self.met = None;
        self.way.clear();
        self.own_way.clear();
        self.war.is_led_by_the_player();
        self.war.is_on_the_way(None);
    }

    /// Leads the platoon from wherever the AI has got to with it, or the strongest one if too few of it
    /// are left.
    fn takes_the_platoon(&mut self) {
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.platoon = self.sector.strongest_platoon();
        }
        let platoon = self.sector.platoon(self.platoon);
        let (at, men, morale) = (platoon.at, platoon.everyone(), platoon.morale);
        self.sector.take_by_hand(self.platoon, at);
        let usual = usual_morale(self.war.relations(), &self.sector, self.platoon.0);
        self.war.is_led_again(men, morale, usual);
        let (unit, index) = self.platoon;
        if let Some((_, leader)) = self.character(Seat::Platoon(unit, index)) {
            self.war.leader_is(leader);
        }
        self.starts_with_what_there_is();
        // Its company passes on where it wants the platoon now, if that has changed.
        self.post = self.belongs_at();
        self.goes_on_from(at);
    }

    /// Leads a platoon that the sector has led until now.
    fn leads_another(&mut self, platoon: (usize, usize), someone: Option<Someone>) {
        self.bunkers_are_shared();
        self.leaves_works(self.war.battle().works().clone());
        // Nothing is left of the last fight but what is written down here.
        let last = self.war.battle().clone();
        self.leaves_the_fallen(&last, self.site);
        self.platoon = platoon;
        let known = someone.or_else(|| self.character(Seat::Platoon(platoon.0, platoon.1)));
        let (relations, leader) =
            known.unwrap_or_else(|| (self.someone_new(), (Skills::OF_A_NEW_FINN, 0.0)));
        let its = self.sector.platoon(platoon);
        let (at, men, morale) = (its.at, its.everyone(), its.morale);
        self.sector.take_by_hand(platoon, at);
        let war = War::in_the_sector(
            self.sector.land,
            self.random.next_u64(),
            self.sector.steps(),
            men,
            (morale, usual_morale(&relations, &self.sector, platoon.0)),
            relations,
            leader,
        );
        let (before, its_site) = (std::mem::replace(&mut self.war, war), self.site);
        self.starts_with_what_there_is();
        self.home = self.sector.units()[platoon.0].post(platoon.1);
        (self.post, self.follows) = (self.home, None);
        self.site = Site::in_the_country(self.sector.land, at, self.sector.land.faces());
        self.goes_on_from(at);
        self.war
            .finds_the_craters_of(&before, &its_site, &self.site);
        let who = (Side::Finns, platoon.0 * crate::PLATOONS + platoon.1);
        if let Some((men, _)) = self.takes_from_the_ranks(who) {
            let spot = |(person, at)| (person, self.site.spot(at));
            let men: Vec<_> = men.into_iter().map(spot).collect();
            self.war.battle.begins_from(Side::Finns, (&men, &[]));
        }
    }

    /// The platoon stands here now, and nobody is fighting it.
    fn goes_on_from(&mut self, at: Point) {
        self.at = at;
        let ground = self.ground_at(at);
        self.goes_to(ground);
        self.war.forms_up();
        self.way.clear();
        self.met = None;
        self.out_of_sight_until = 0;
    }

    /// The strongpoint here, or the country if there is none.
    fn ground_at(&mut self, at: Point) -> Site {
        let near = |site: &Site| site.line().distance(at) <= TAKES_UP_WITHIN;
        let mut strongpoints = self.strongpoints.iter().map(|(site, _)| *site);
        if let Some(site) = strongpoints.find(near) {
            site
        } else if self.sector.land.ground.is_entrenched(at) {
            let site = Site::strongpoint(self.sector.land, at);
            self.strongpoints.push((site, Works::on(site)));
            site
        } else {
            Site::in_the_country(self.sector.land, at, self.sector.land.faces())
        }
    }

    /// Moves everything on by one step. Returns whatever needs the player.
    pub fn step(&mut self) -> Vec<Alert> {
        let alerts = if self.is_led() {
            self.step_with_the_player()
        } else if self.seat != Seat::BranchGeneral {
            self.step_from_above()
        } else {
            self.step_without_the_player()
        };
        if self.sector.steps().is_multiple_of(UnitBattle::PIECE) {
            self.others_go_through_the_wire();
        }
        self.names_everyone();
        alerts
    }

    /// The platoon may part from those who wait to attack it, so they are counted right before.
    pub(crate) fn platoon_fights_on(&mut self) -> Vec<Alert> {
        self.counts_who_waits();
        self.with_the_trace(War::step)
    }

    fn forgets_who_fell_today(&mut self) {
        self.fell_today.clear();
        for left in &mut self.elsewhere {
            left.fell_today.clear();
        }
    }

    /// Where Soviets attack other platoons in a trench, they leave gaps in the barbed wire.
    fn others_go_through_the_wire(&mut self) {
        for gap in self.sector.new_gaps() {
            let away = |site: &Site| site.line().distance(gap);
            let all = self.strongpoints.iter_mut();
            let nearest = all.min_by(|a, b| away(&a.0).total_cmp(&away(&b.0)));
            let (site, works) = nearest.expect("there are strongpoints");
            let x = site.spot(gap).x;
            if *site == self.site {
                self.war.others_open_the_wire(x);
            } else {
                works.opens_at(x);
            }
        }
    }

    /// At midnight the Finns close the gaps wherever no Soviets are close.
    fn others_mend_their_wire(&mut self) {
        for (site, works) in &mut self.strongpoints {
            if !self.sector.soviets_within(TOO_CLOSE, site.line()) {
                works.mend_the_wire();
            }
        }
    }

    fn step_with_the_player(&mut self) -> Vec<Alert> {
        if self.war.ending().is_some() {
            return Vec::new();
        }
        self.neighbours_tell_the_sector();
        // A fight that begins now counts only those who are still there.
        self.bands_lose_their_fallen();
        self.counts_who_waits();
        let is_a_point_lost = self.step_the_sector();
        let is_time_to_look = self.sector.steps().is_multiple_of(UnitBattle::PIECE);
        if is_time_to_look {
            self.leaves_old_neighbours();
            self.keeps_the_bands();
            self.ranks_go_on();
            self.everyone_knows_the_holes();
        }
        self.neighbours_go_on();
        self.bands_go_on();
        // New fights begin after the old ones have moved, so nobody who leaves the ranks moves twice.
        if is_time_to_look {
            self.looks_for_bands();
            self.looks_for_neighbours();
        }
        let mut alerts = Vec::new();
        alerts.extend(is_a_point_lost.then_some(Alert::PointLost));
        self.goes_along(&mut alerts);
        self.player_marches_on(&mut alerts);
        self.is_shelled_by_our_guns(&mut alerts);
        self.is_bombed(&mut alerts);
        // The gun next to the platoon may also fire at others.
        let line = self.site.line();
        if self.war.battle().works().tank_gun.is_some() {
            self.war.has_a_tank_gun(self.sector.tank_gun_at(line));
        }
        let bursts = self.far_shells_arrive();
        self.notices_shots(&bursts, &mut alerts);
        self.sector.soviets_are_close_to(self.platoon);
        self.wave_sets_out();
        // A wave that sets out changes which fights there are, and shots find their targets by these.
        self.player_sees_strangers();
        if self.war.battle().player_has_fired() {
            let others = self.others(1.0).into_iter();
            self.war.battle.others = others.map(|it| it.formation).collect();
        }
        if self.war.is_about_to_be_shelled() && !self.sector.soviet_guns_reach(self.site.line()) {
            self.war.is_out_of_their_reach();
        }
        alerts.extend(self.platoon_fights_on());
        self.player_shots_arrive();
        for hit in std::mem::take(&mut self.war.battle.hits_away) {
            self.others_lose(hit);
        }
        let departed = std::mem::take(&mut self.war.battle.departed);
        if let Some(group) = self.met {
            self.departed_walk_on(group, departed, self.site);
        }
        if let Some(gun) = self.war.battle().works().tank_gun {
            self.sector.tank_gun_goes_by_hand(line, gun);
        }
        let site = self.site;
        self.war.stays_within(|spot| {
            let point = site.point(spot);
            let nearest = site.land().ground.within(point);
            if point == nearest {
                spot
            } else {
                site.spot(nearest)
            }
        });
        let hit = self.war.hit_by_our_guns();
        self.sector.hits_by_hand(self.platoon, hit);
        for (flight, hit) in self.war.hit_by_bombs() {
            self.sector.sky.has_done(flight, Deeds::of_men(hit));
        }
        self.men_arrive(&alerts);
        if let Some(parted) = self.war.parted() {
            self.parts_from_them(parted, &mut alerts);
        }
        if self.war.ending().is_some() {
            self.tell_the_sector();
            // At midnight, a platoon that hasn't been broken through goes on where it is.
            if !self.sector.is_day_over() || self.war.battle().is_broken_through() {
                self.sector.loses_by_hand(self.platoon);
                self.war.loses_its_line();
            }
        } else if self.sector.winner().is_some() {
            self.with_the_trace(War::is_over);
            alerts.push(Alert::BattleOver);
        } else if self.sector.steps().is_multiple_of(UnitBattle::PIECE) {
            self.tell_the_sector();
            self.is_supplied(&mut alerts);
            self.meets_soviets(&mut alerts);
            self.notices_soviets(&mut alerts);
            self.follows_orders();
            if self.is_led_by_the_ai() {
                self.the_ai_leads_on();
            }
        }
        self.marches_on_after(&alerts);
        alerts
    }

    /// The player learns that they are shot at once it has been quiet for a while. In their own fight they
    /// know it already.
    fn notices_shots(&mut self, bursts: &[Point], alerts: &mut Vec<Alert>) {
        let here = self.player_at();
        let is_shelled = bursts.iter().any(|at| at.distance(here) <= SHELLS_CLOSE);
        if !is_shelled && !self.is_shot_at() {
            return;
        }
        let now = self.sector.steps();
        let was_quiet = self.shot_at.is_none_or(|last| now >= last + QUIET_FOR);
        self.shot_at = Some(now);
        if was_quiet && !self.war.battle().is_attacked() {
            alerts.push(Alert::ShotAt);
        }
    }

    /// Where the player is, and the men of their squad who are with them.
    fn player_and_squad_at(&self) -> Vec<Point> {
        let battle = self.war.battle();
        let player = battle.player().spot;
        let its = |man: &&Fighter| {
            let squad = man.role.squad();
            squad.is_some() && (squad == battle.led || squad == battle.serves) && !man.fallen
        };
        let men = battle.fighters().iter().filter(its).map(|man| man.spot);
        let near = men.filter(|spot| spot.distance(player) <= WITH_THE_PLAYER);
        let all = near.chain([player]).map(|spot| self.site.point(spot));
        all.collect()
    }

    /// Whether Soviets outside the player's own fight have just fired at someone close to the player or to
    /// a man of their squad.
    fn is_shot_at(&self) -> bool {
        let now = self.sector.steps();
        let here = self.player_and_squad_at();
        let bands = self.bands.iter().map(|it| (it.battle(), it.site()));
        let neighbours = self.neighbours.iter().map(|it| (it.battle(), it.site()));
        bands.chain(neighbours).any(|(battle, site)| {
            let mut new = battle.shots().iter().filter(|shot| shot.at == now);
            new.any(|shot| {
                let close = if shot.weapon == crate::Weapon::Cannon {
                    SHELLS_CLOSE
                } else {
                    BULLETS_CLOSE
                };
                let to = site.point(shot.to);
                here.iter().any(|at| to.distance(*at) <= close) && battle.is_from_a_soviet(shot)
            })
        })
    }

    /// Only a fight stops whoever marches.
    fn marches_on_after(&mut self, alerts: &[Alert]) {
        if alerts.iter().any(Alert::is_a_fight) {
            self.stops_marching();
        }
    }

    /// Shells of the Finnish guns that fall on the ground around the platoon land there one by one.
    fn is_shelled_by_our_guns(&mut self, alerts: &mut Vec<Alert>) {
        let now = self.sector.steps();
        let missions = self.sector.guns().missions().iter();
        let near = |it: &&Mission| self.fights_close_to(it.at.into(), HEARS_GUNS_WITHIN);
        let Some(&mission) = missions.filter(|it| it.is_firing(now)).find(near) else {
            return;
        };
        let is_close = Point::from(mission.at).distance(self.site.line()) <= HEARS_GUNS_WITHIN;
        if is_close && self.guns_heard != Some(mission.begins_at) {
            self.guns_heard = Some(mission.begins_at);
            alerts.push(Alert::OurGunsFire);
        }
        if let Some(at) = mission.lands_a_shell(now, &mut self.random) {
            let fires = self.sector.guns_fire(mission);
            if is_close {
                self.war.our_shell_lands(self.site.spot(at));
            }
            self.a_shell_lands_among_the_neighbours(at, true, fires);
        }
    }

    /// So do the bombs of both sides.
    fn is_bombed(&mut self, alerts: &mut Vec<Alert>) {
        let now = self.sector.steps();
        let bombing = self.sector.flights().iter().filter(|it| it.is_bombing(now));
        let bombing: Vec<crate::Flight> = bombing.copied().collect();
        self.bombs_heard
            .retain(|heard| bombing.iter().any(|it| it.id == *heard));
        for flight in bombing {
            let middle = Point::from(flight.target);
            if !self.fights_close_to(middle, HEARS_BOMBS_WITHIN) {
                continue;
            }
            let drops = self.sector.drops_bombs(flight);
            let is_close = middle.distance(self.site.line()) <= HEARS_BOMBS_WITHIN;
            if is_close {
                self.sector.trace.is_because(Thing::BombsNear, [drops]);
                if !self.bombs_heard.contains(&flight.id) {
                    self.bombs_heard.push(flight.id);
                    alerts.push(Alert::BombsFall);
                }
            }
            if let Some(at) = flight.lands_a_bomb(now) {
                let is_ours = flight.side == Side::Finns;
                if is_close {
                    self.war.bomb_lands(self.site.spot(at), is_ours, flight.id);
                }
                let hit = self.a_shell_lands_among_the_neighbours(at, is_ours, drops);
                if is_ours {
                    self.sector.sky.has_done(flight.id, Deeds::of_men(hit));
                }
            }
        }
    }

    /// The player commands the sector, and what happens to the platoon is for the AI to deal with.
    fn step_without_the_player(&mut self) -> Vec<Alert> {
        if self.sector.is_day_over() {
            return Vec::new();
        }
        self.tells_who_is_real();
        let mut alerts = self.sector.step();
        if self.general_is_the_ai() {
            self.general.acts_on(&alerts, &mut self.sector);
            // The AI deals with it.
            alerts.retain(|it| *it != Alert::TroubleReported);
        } else {
            self.general
                .asks_for_aircraft_alone(&alerts, &mut self.sector);
        }
        if self.general_is_the_ai() || self.sector.automation.is_air_automatic() {
            alerts.retain(|it| *it != Alert::AircraftAnswered);
        }
        self.goes_with_the_sector();
        self.finds_what_has_changed();
        alerts.extend(self.others_go_along().then_some(Alert::PointLost));
        // The War can end in the middle of a day.
        if self.sector.winner().is_some() && !alerts.contains(&Alert::BattleOver) {
            alerts.push(Alert::BattleOver);
        }
        let news = self.with_the_trace(War::goes_on_without_the_player);
        self.men_arrive(&news);
        alerts
    }

    /// Tanks that are real fire man by man. The sector works out what the others do, also once the player has
    /// gone.
    fn tells_who_is_real(&mut self) {
        if !self.sector.tank_companies.is_empty() {
            self.sector.real = self.bands.iter().map(Band::name).collect();
        }
    }

    /// The sector counts whoever has come to the platoon.
    fn men_arrive(&mut self, alerts: &[Alert]) {
        if alerts.contains(&Alert::ReserveArrived) {
            let came = self.war.reserve_came();
            self.sector.reserve_joins(self.platoon, came);
        }
        if alerts.contains(&Alert::RadioManArrived) {
            self.sector.reserve_joins(self.platoon, 1);
        }
    }

    /// The men draw rounds from their company, and new men join between two fights.
    fn is_supplied(&mut self, alerts: &mut Vec<Alert>) {
        self.counts_the_rounds();
        if self.war.asked_for_supplies() {
            let first = SectorCommand::Prioritise(self.platoon.0, Priority::High);
            let platoon = Who::Platoon(self.platoon.0, self.platoon.1);
            let told = self.sector.trace.why(Thing::Told(platoon));
            self.sector.trace.acts_on(told);
            self.sector.command(first);
            self.sector.trace.has_acted();
        }
        let is_quiet = !self.war.battle().is_attacked();
        if !is_quiet || !self.sector.steps().is_multiple_of(FILLS_POCKETS_EVERY) {
            return;
        }
        self.war.battle.fill_their_pockets();
        let men = self.sector.men_join_by_hand();
        if men > 0 {
            self.with_the_trace(|war| war.new_men_arrive(men));
            self.sector.reserve_joins(self.platoon, men);
            alerts.push(Alert::NewMenArrived);
        }
    }

    /// The company hears how many rounds the platoon has used, and the platoon how many are left.
    fn counts_the_rounds(&mut self) {
        let brought = self.war.battle.takes_stock();
        self.sector.takes_rounds(self.platoon, brought);
        let company = &self.sector.units()[self.platoon.0];
        let short = company.goods().runs_short(company.standing());
        let runs_short = short.count() > 0;
        self.war
            .can_get(self.sector.rounds_for(self.platoon), runs_short);
    }

    /// The platoon that the player takes over has no more rounds than its company can give it.
    fn starts_with_what_there_is(&mut self) {
        self.war.battle.has_only(self.sector.fire_of(self.platoon));
        let its = self.sector.platoon(self.platoon);
        (self.war.battle).knows_its_jobs(its.gunners.craft, its.on_the_radio);
        self.counts_the_rounds();
    }

    /// Returns whether a Strategic Point has been lost anywhere on the front.
    fn step_the_sector(&mut self) -> bool {
        self.tells_who_is_real();
        let alerts = self.sector.step();
        if self.general_is_the_ai() {
            self.general.acts_on(&alerts, &mut self.sector);
        } else {
            self.general
                .asks_for_aircraft_alone(&alerts, &mut self.sector);
        }
        self.goes_with_the_sector();
        self.finds_what_has_changed();
        self.plans_its_way_again();
        self.others_go_along()
    }

    /// The platoon and the player don't march over ice that has become too thin for them.
    fn plans_its_way_again(&mut self) {
        let (land, now) = (self.sector.land, self.sector.steps());
        if !now.is_multiple_of(DAY) {
            return;
        }
        self.marches_around((land.ice(now - 1), land.ice(now)));
    }

    fn marches_around(&mut self, ice: (Frozen, Frozen)) {
        let land = self.sector.land;
        let (platoon, player) = (self.within(self.leader_at()), self.player_place().into());
        let again = |way: &[Point], from: Point| {
            let mut way = way.to_vec();
            land.ground.plans_again(&mut way, from, Mover::Skis, ice);
            way
        };
        let (way, own_way) = (again(&self.way, platoon), again(&self.own_way, player));
        let marched = self.marches_to().is_some();
        (self.way, self.own_way) = (way, own_way);
        if marched && self.marches_to().is_none() {
            self.stands_still();
        }
    }

    /// The sector knows where the platoon is, and how many are left on both sides.
    fn tell_the_sector(&mut self) {
        // Some of those who wait may have fallen since they were last counted.
        self.counts_who_waits();
        let battle = self.war.battle();
        let holds_a_strongpoint = self.site.is_built && battle.anyone_holds();
        self.at = if holds_a_strongpoint {
            self.site.line()
        } else {
            self.within(self.site.point(battle.middle()))
        };
        let soviets = self.met.map(|_| battle.wave_left());
        self.sector
            .goes_by_hand(self.platoon, (battle, self.at), soviets);
        let is_out_of_sight = self.sector.steps() < self.out_of_sight_until;
        self.sector.hides_by_hand(self.platoon, is_out_of_sight);
    }

    /// The player learns of Soviets close by, whoever they fight.
    fn notices_soviets(&mut self, alerts: &mut Vec<Alert>) {
        let player = self.site.point(self.war.battle().player().spot);
        let groups = self.sector.soviets_seen_within(CLOSE_BY, player);
        let is_news = self.close_by.are(&groups, self.sector.steps());
        // An attack on the platoon itself has its own alert.
        if is_news && !self.war.battle().is_attacked() {
            alerts.push(Alert::SovietsClose);
        }
    }

    /// Whoever attacks the platoon in the sector comes at it here, and whoever it has come upon waits
    /// for it.
    fn meets_soviets(&mut self, alerts: &mut Vec<Alert>) {
        let encounter = self.sector.new_fight(self.platoon);
        if self.war.battle().is_attacked() {
            return;
        }
        match encounter {
            Some(met) if self.met.is_none() => {
                self.faces(met.at);
                let fire = self.sector.fire_of(self.platoon);
                self.war.battle.soviets_come_with(fire.theirs);
                if met.they_stay {
                    let away = self.at.distance(met.at);
                    let there = LINE - away.clamp(*MEETS_AT.start(), *MEETS_AT.end());
                    self.war.comes_upon(met.soviets, Spot::new(0.0, there));
                    alerts.push(Alert::SovietsAhead);
                } else {
                    self.war.is_attacked_by(met.soviets, met.barrage);
                }
                self.met = Some(met.group);
            }
            Some(_) => {
                self.sector.wins_by_hand(self.platoon);
                self.met = None;
            }
            None => self.met = None,
        }
    }

    /// The platoon turns towards Soviets. In a strongpoint it stays as it is, unless they come from the
    /// side or from behind.
    fn faces(&mut self, soviets: Point) {
        let bearing = Site::bearing(self.at, soviets);
        if !self.site.is_built || is_from_the_side(&self.site, bearing) {
            self.goes_to(Site::in_the_country(self.sector.land, self.at, bearing));
        }
    }

    /// The ground on which a platoon here fights Soviets who come from there.
    pub(crate) fn ground_facing(&mut self, at: Point, bearing: f32) -> Site {
        let ground = self.ground_at(at);
        if !ground.is_built || is_from_the_side(&ground, bearing) {
            Site::in_the_country(self.sector.land, at, bearing)
        } else {
            ground
        }
    }

    /// The Soviets have broken through and gone on, or the platoon has got away from them.
    pub(crate) fn parts_from_them(&mut self, parted: Parted, alerts: &mut Vec<Alert>) {
        self.out_of_sight_until = self.sector.steps() + LOSE_SIGHT_FOR;
        self.tell_the_sector();
        let is_overrun = parted == Parted::Overrun;
        self.met = None;
        if !self.sector.parts_by_hand(self.platoon, is_overrun) {
            // Surrounded, they gave up.
            self.with_the_trace(War::is_wiped_out);
            alerts.push(Alert::BattleOver);
        }
    }

    /// Without Soviets around, the platoon goes wherever its leader does, and the ground with it.
    fn goes_along(&mut self, alerts: &mut Vec<Alert>) {
        let battle = self.war.battle();
        if battle.leader().fallen || battle.is_attacked() {
            self.way.clear();
            self.war.is_on_the_way(None);
            return;
        }
        let (leader, here) = (battle.leader().spot, self.leader_at());
        if let Some(next) = self.way.last() {
            if here.distance(*next) <= 3.0 {
                self.way.pop();
            }
            let ahead = self.way.last().map_or(leader, |next| self.site.spot(*next));
            if self.way.is_empty() {
                alerts.push(Alert::PlaceReached);
            }
            let direction = Spot::new(ahead.x - leader.x, ahead.z - leader.z);
            if self.is_led_by_the_ai() {
                self.war.leader_goes(direction);
            } else {
                self.war.command(Command::Walk(direction));
            }
        }
        let is_on_the_way = !self.site.is_built || !self.way.is_empty();
        let pace = (self.sector.land).pace(here, Mover::Skis, self.sector.steps);
        let pace = pace.filter(|_| is_on_the_way);
        self.war.is_on_the_way(pace.map(crate::battle::pace));
        let is_off = if self.site.is_built {
            leader.x.abs() > LEAVES_A_STRONGPOINT || leader.z.abs() > LEAVES_A_STRONGPOINT
        } else {
            leader.distance(Spot::new(0.0, LINE)) > MOVES_ON_AFTER
        };
        if is_off {
            let close =
                |site: &Site| *site != self.site && site.line().distance(here) <= TAKES_UP_WITHIN;
            let mut strongpoints = self.strongpoints.iter().map(|(site, _)| *site);
            let to = strongpoints.find(close);
            self.goes_to(to.unwrap_or(Site::in_the_country(
                self.sector.land,
                here,
                self.site.facing(),
            )));
        }
    }

    /// Whether the player is in the platoon without leading it.
    fn is_led_by_the_ai(&self) -> bool {
        matches!(self.post(), Post::SquadLeader | Post::Soldier)
    }

    /// While the player leads a squad or is a soldier, the AI takes the platoon where its Order wants it, and has it take up
    /// its line there. With Soviets there before it, it goes to the support line instead.
    fn the_ai_leads_on(&mut self) {
        let battle = self.war.battle();
        if battle.is_attacked() || battle.leader().fallen {
            self.is_lined_up = false;
            return;
        }
        let (unit, index) = self.platoon;
        if self.sector.units()[unit].leaves_alone(index) {
            return;
        }
        if !self.way.is_empty() {
            return;
        }
        let (post, here) = (self.belongs_at(), self.within(self.leader_at()));
        // Nobody leaves their line because Soviets come closer.
        let there = if here.distance(post) <= TAKES_UP_WITHIN {
            post
        } else {
            self.free_line(post)
        };
        if here.distance(there) > TAKES_UP_THE_LINE_WITHIN {
            self.way = self.way_from(here, there);
            self.way.reverse();
            self.is_lined_up = false;
        } else if !self.is_lined_up {
            let ground = self.ground_at(there);
            if ground != self.site {
                self.goes_to(ground);
            }
            let manual: Vec<bool> = (0..self.war.battle().squads())
                .map(|squad| self.sector.is_a_manual_squad(self.platoon, squad))
                .collect();
            self.with_the_trace(|war| war.takes_up_the_line(&manual));
            self.is_lined_up = true;
        }
    }

    /// This line, or the first one behind it without Soviets close by.
    fn free_line(&self, own: Point) -> Point {
        let behind = self.sector.land.finns.behind.iter();
        let mut lines = std::iter::once(own).chain(behind.map(|at| Point::from(*at)));
        lines
            .find(|at| !self.sector.soviets_within(TOO_CLOSE, *at))
            .unwrap_or(self.sector.land.ground.headquarters.into())
    }

    /// The platoon stays where it is, and the ground around it becomes this one.
    fn goes_to(&mut self, to: Site) {
        self.bunkers_are_shared();
        // It may be the same strongpoint, which stays as damaged as it is.
        self.leaves_works(self.war.battle().works().clone());
        let works = if to.is_built {
            let mut all = self.strongpoints.iter();
            let its_works = all.find(|(site, _)| *site == to).map(|(_, works)| works);
            its_works.expect("it is one of them").clone()
        } else {
            let mut works = self.works_as_they_are(to);
            works.keeps_the_holes_of(self.war.battle().works(), &self.site, &to);
            works
        };
        let tank_gun = self.sector.tank_gun_at(to.line()).filter(|_| to.is_built);
        self.war.is_measured_from(&self.site, &to, works);
        self.war.has_a_tank_gun(tank_gun);
        self.site = to;
        self.bunkers_are_shared();
        let metres = to
            .line()
            .distance(self.sector.land.ground.headquarters.into()) as u32;
        let is_home = to.is_built && to.line().distance(self.home) < 1.0;
        self.war
            .is_away_from_its_wire((!is_home).then_some(metres.max(100)));
    }

    /// What is here, as it is now.
    pub(crate) fn works_on(&self, site: Site) -> Works {
        let mut all = self.strongpoints();
        let its = all.find(|(other, _)| **other == site);
        its.map_or_else(|| self.works_as_they_are(site), |(_, works)| works.clone())
    }

    /// Ground where nobody has built anything before the War, with what has been dug and burnt since.
    fn works_as_they_are(&self, site: Site) -> Works {
        let mut works = Works::on(site);
        self.sector.fieldworks().are_on(&site, &mut works);
        works
    }

    /// The sector hears of the bunkers that were lost around the player's platoon, and the platoon sees those that
    /// engineers have repaired.
    fn bunkers_are_shared(&mut self) {
        if !self.site.is_built {
            return;
        }
        let (line, works) = (self.site.line(), &mut self.war.battle.works);
        let (damaged, destroyed) = works.newly_lost();
        if damaged + destroyed > 0 {
            let is_it = |what: &What| *what == What::BunkerIsLost;
            let mut lost = (self.sector.trace.all().rev()).filter(|(_, it)| is_it(&it.what));
            let why = lost.next().map(|(id, _)| id);
            drop(lost);
            self.sector
                .bunkers_are_lost(line, (damaged, destroyed), why);
        }
        works.has_lost(self.sector.bunkers_lost_at(line));
    }

    /// The player's platoon sees what has just been dug or burnt around it.
    fn finds_what_has_changed(&mut self) {
        let now = self.sector.steps();
        // Bunkers fall in fights, which go on this often.
        if now.is_multiple_of(UnitBattle::PIECE) {
            self.bunkers_are_shared();
        }
        if now.is_multiple_of(crate::sector::LOOKS_EVERY) {
            self.repairs_wait_for_the_player();
        }
        let count = self.sector.fieldworks().count();
        if count != self.fieldworks_known {
            self.fieldworks_known = count;
            let works = &mut self.war.battle.works;
            self.sector.fieldworks().are_on(&self.site, works);
        }
    }

    /// The wire here stays as it was left. How many bunkers are lost is for the sector to count.
    pub(crate) fn keeps_works(&mut self, site: Site, works: &Works) {
        let mut all = self.strongpoints.iter_mut();
        if let Some((_, its)) = all.find(|(other, _)| *other == site) {
            its.has_the_wire_of(works);
        }
    }

    fn leaves_works(&mut self, works: Works) {
        let mut all = self.strongpoints.iter_mut();
        if let Some(its) = all.find(|(site, _)| *site == self.site) {
            its.1 = works;
        }
    }

    /// Where the Order that counts wants the platoon to be.
    fn belongs_at(&self) -> Point {
        match self.war.dispatches().order(self.war.steps()).task {
            Task::Defend(place) | Task::Attack(place) | Task::WithdrawTo(place) => place.into(),
            _ => self.home,
        }
    }

    /// The company passes on where the Branch General wants the platoon.
    fn follows_orders(&mut self) {
        let (unit, index) = self.platoon;
        let company = &self.sector.units()[unit];
        let post = company.post(index);
        if post.distance(self.post) > ELSEWHERE {
            self.post = post;
            let task = company.task_of(index);
            self.with_the_trace(|war| war.is_sent(task, PASSED_ON));
        }
        let now = self.war.steps();
        let written_at = self.war.dispatches().order(now).written_at;
        let there = self.belongs_at();
        let is_there = there.distance(self.at) <= AT_A_PLACE;
        if self.follows != Some(written_at) {
            self.follows = Some(written_at);
            if !is_there {
                let way = self.way_from(self.at, there);
                let takes = steps_in(seconds_for(self.sector.land, self.at, &way) as u64);
                self.war.has_time_until(now + 2 * takes + TIME_TO_SET_OUT);
            }
        }
        self.war.is_at_its_post(is_there);
    }

    /// Goes on at midnight, wherever the platoon is by then. Returns whether it did, which it doesn't
    /// before the player's day is over or once a side has won.
    pub fn next_day(&mut self) -> bool {
        if !self.is_led() {
            return self.next_day_of_the_general();
        }
        let Some(relations) = self.war.relations_tomorrow() else {
            return false;
        };
        self.leaves_the_neighbours();
        self.ranks.clear();
        self.runaways.clear();
        self.remembers_the_player();
        let squad = self.squad_tomorrow();
        if let Some((.., player)) = &squad {
            self.characters.retain(|it| it.seat != player.seat);
        }
        while !self.sector.is_day_over() {
            self.step_the_sector();
        }
        self.judges_the_soldiers();
        if !self.sector.next_day() {
            return false;
        }
        self.others_mend_their_wire();
        self.forgets_what_is_long_over();
        self.the_ai_plans_the_day();
        self.follows = None;
        let stays = self.sector.platoon(self.platoon).by_hand;
        if let Some((.., player)) = &squad
            && let Some((person, _)) = player.serves
            && self.war.loses_the_squad()
        {
            self.war.battle.loses_to_the_court(person);
        }
        if stays && self.sector.platoon(self.platoon).men() >= ENOUGH_TO_LEAD {
            let men = self.sector.platoon(self.platoon).men();
            let usual = usual_morale(&relations, &self.sector, self.platoon.0);
            self.counts_the_rounds();
            self.platoon_goes_on(men, usual, relations);
            self.follows_the_soldiers();
        } else {
            self.takes_up_a_line(relations);
        }
        self.forgets_who_fell_today();
        if let Some((squad, number, character)) = squad {
            // Whoever fell ahead of him has left the squad, and he is still the same man.
            let person = character.serves.map(|(person, _)| person);
            let place = person.and_then(|person| self.war.battle.place_of(person));
            let (squad, number) = match place {
                Some((squad, number)) => (squad, Some(number)),
                None => (squad, number),
            };
            self.goes_on_in_a_squad(squad, number, character);
            self.is_lined_up = false;
        } else {
            self.seat = Seat::Platoon(self.platoon.0, self.platoon.1);
        }
        // Everyone around has their place from the first moment of the day.
        self.ranks_go_on();
        self.names_everyone();
        self.meets_the_soldiers();
        true
    }

    /// The player is in this squad again on a new day.
    fn goes_on_in_a_squad(&mut self, squad: usize, number: Option<usize>, character: Character) {
        let someone = Some((character.relations, character.brings));
        let seat = match number {
            Some(number) => self.takes_a_man(squad, number, someone),
            None => self.takes_a_squad(squad, someone),
        };
        self.characters.retain(|it| it.seat != seat);
        self.characters.push(Character { seat, ..character });
        self.seat = seat;
    }

    /// The squad that the player leads or serves in tomorrow, their number there if they serve, and who
    /// they are by then.
    fn squad_tomorrow(&self) -> Option<(usize, Option<usize>, Character)> {
        let (squad, number) = match self.seat() {
            Seat::Squad(_, _, squad) => (squad, None),
            Seat::Soldier(_, _, squad, number) => (squad, Some(number)),
            Seat::SupremeCommander
            | Seat::ArmyGeneral
            | Seat::CorpsGeneral
            | Seat::BranchGeneral
            | Seat::Platoon(..) => {
                return None;
            }
        };
        let brings = if self.war.loses_the_squad() {
            (Skills::OF_A_NEW_FINN, 0.0)
        } else {
            self.war.battle().player_brings()
        };
        let relations = self.war.squad_relations_tomorrow()?;
        let seat = self.seat();
        Some((
            squad,
            number,
            Character {
                seat,
                relations,
                brings,
                serves: number.map(|_| (self.war.battle().player().person, None)),
            },
        ))
    }

    fn the_ai_plans_the_day(&mut self) {
        if self.general_is_the_ai() {
            self.general.plan_the_day(&mut self.sector);
        }
    }

    /// The platoon goes on wherever the AI has got to with it. Whoever fell today is followed by a
    /// Replacement.
    fn next_day_of_the_general(&mut self) -> bool {
        self.follows_the_soldiers();
        self.judges_the_soldiers();
        if !self.sector.next_day() {
            return false;
        }
        self.others_mend_their_wire();
        self.forgets_what_is_long_over();
        self.the_ai_plans_the_day();
        let before = self.platoon;
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.platoon = self.sector.strongest_platoon();
        }
        let relations = self.war.relations_tomorrow();
        let relations = relations.unwrap_or_else(|| *self.war.relations());
        let men = self.sector.platoon(self.platoon).everyone();
        let usual = usual_morale(&relations, &self.sector, self.platoon.0);
        self.counts_the_rounds();
        self.platoon_goes_on(men, usual, relations);
        if self.platoon == before {
            self.follows_the_soldiers();
        }
        self.follows = None;
        self.forgets_who_fell_today();
        true
    }

    /// The same platoon on a new day, with what the last one has done to its trust.
    fn platoon_goes_on(&mut self, men: usize, usual: Morale, relations: Relations) {
        let before = *self.war.relations();
        let last = self.war.battle().clone();
        self.war.goes_on(men, usual, relations);
        // They are carried away only after a few days. Its wrecks stay with the platoon.
        self.leaves_its_dead(&last, self.site);
        let lie_here = |it: &Person| {
            last.fighters()
                .iter()
                .any(|man| man.fallen && man.person == *it)
        };
        self.war.battle.left.retain(|it| !lie_here(it));
        self.with_the_trace(|war| {
            let night = war.trace.why(Thing::Day);
            war.trust_changes(&before, &night);
            war.trace.squads_are_new();
        });
    }

    fn takes_up_a_line(&mut self, relations: Relations) {
        if self.sector.platoon(self.platoon).everyone() < ENOUGH_TO_LEAD {
            self.sector.let_go(self.platoon);
            self.platoon = self.sector.strongest_platoon();
        }
        let (unit, index) = self.platoon;
        let own = self.sector.units()[unit].post(index);
        self.at = self.free_line(own);
        self.sector.take_by_hand(self.platoon, self.at);
        let men = self.sector.platoon(self.platoon).men();
        let morale = (
            self.sector.platoon(self.platoon).morale,
            usual_morale(&relations, &self.sector, unit),
        );
        self.bunkers_are_shared();
        let left = self.war.battle().works().clone();
        self.leaves_works(left);
        let last = self.war.battle().clone();
        self.leaves_the_fallen(&last, self.site);
        let war = War::in_the_sector(
            self.sector.land,
            self.random.next_u64(),
            self.sector.steps(),
            men,
            morale,
            relations,
            self.war.leader_tomorrow(),
        );
        let (before, its_site) = (std::mem::replace(&mut self.war, war), self.site);
        self.starts_with_what_there_is();
        self.met = None;
        self.begins_at(self.at);
        self.war
            .finds_the_craters_of(&before, &its_site, &self.site);
    }

    /// In a trench, or in the open where the line has none.
    fn begins_at(&mut self, at: Point) {
        if self.sector.land.ground.is_entrenched(at) {
            self.settles_at(at);
        } else {
            let (unit, index) = self.platoon;
            self.post = self.sector.units()[unit].post(index);
            self.home = at;
            self.goes_on_from(at);
        }
    }

    /// The platoon has its line here from now on.
    fn settles_at(&mut self, at: Point) {
        let site = Site::strongpoint(self.sector.land, at);
        self.strongpoints
            .retain(|(other, _)| *other == site || other.line().distance(at) > TAKES_UP_WITHIN);
        if self.strongpoints.iter().all(|(other, _)| *other != site) {
            self.strongpoints.push((site, Works::on(site)));
        }
        self.home = at;
        let (unit, index) = self.platoon;
        self.post = self.sector.units()[unit].post(index);
        self.way.clear();
        self.follows = None;
        // The battle there has begun with works as good as new.
        self.site = Site::in_the_country(self.sector.land, at, self.sector.land.faces());
        self.goes_to(site);
    }
}

/// Whether whoever comes from there comes at the side or the back of what was built here.
fn is_from_the_side(site: &Site, bearing: f32) -> bool {
    let turn = (bearing - site.facing() + PI).rem_euclid(2.0 * PI) - PI;
    turn.abs() > FROM_THE_SIDE
}

/// What the player's men go back to in quiet hours. They trust the player more or less.
fn usual_morale(relations: &Relations, sector: &Sector, company: usize) -> Morale {
    let comfort = sector.units()[company].stores.comfort();
    Morale::usual(relations.trust, comfort).led_by(sector.general_mastery())
}

#[cfg(test)]
impl Front {
    /// It is this late, and nobody attacks.
    pub(crate) fn without_soviets_at(mut self, now: u64) -> Self {
        self.sector.steps = now;
        self.war.goes_on_at(now);
        for group in &mut self.sector.army.groups {
            (group.men, group.tanks) = (0, 0);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The platoon by the main road, in the company in front of Summa.
    const PLATOON: (usize, usize) = (4, 0);
    use crate::platoon::Attackers;
    use crate::terrain::tests::{a_land_at, bears_them, on_the_water};
    use crate::{Role, Water};

    #[test]
    fn a_leader_goes_on_with_what_is_left_of_the_platoon() {
        let mut front = Front::new(1);
        front.met = Some(0);
        front.at = Point::from(crate::Land::summa().ground.headquarters);
        front.sector.let_go(PLATOON);
        front.takes_up_a_line(Relations::new(1));
        assert_eq!(front.platoon, PLATOON);
        let platoon = front.sector.platoon(PLATOON);
        assert!(platoon.by_hand && front.met.is_none());
        assert_eq!(platoon.at, front.sector.units()[4].post(0));
        assert_eq!(front.at, platoon.at);
        assert_eq!(front.war.battle().alive(), platoon.men());
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 16, ..Default::default() })]

        /// Whoever leads the platoon.
        #[test]
        fn nobody_marches_on_over_ice_that_thaws(
            at in on_the_water(), leads: bool,
        ) {
            let its = a_land_at(at).division();
            let all = Land::on_the_first_day();
            let division = all.iter().position(|it| it.division() == its).expect("it is there");
            let post = if leads { Post::PlatoonLeader } else { Post::SquadLeader };
            let mut front = Front::of_many(1, post, all, division);
            let home = front.within(front.leader_at());
            (front.way, front.own_way) = (vec![at, home], vec![at, home]);
            let thick = Frozen::of([100.0; Water::ALL.len()]);
            front.marches_around((thick, thick));
            prop_assert!(front.way.contains(&at) && front.own_way.contains(&at));
            front.marches_around((thick, Frozen::OPEN));
            prop_assert!(!front.way.contains(&at) && !front.own_way.contains(&at));
            for next in front.way.iter().chain(&front.own_way) {
                prop_assert!(bears_them(*next, Mover::Skis, Frozen::OPEN));
            }
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 6, ..Default::default() })]

        /// The Soviets shell the player's platoon on quiet days too, but only while their guns reach it. Guns
        /// whose infantry goes back stop in the middle of a barrage.
        #[test]
        fn only_guns_that_reach_the_platoon_shell_it(
            division in 0..Land::on_the_first_day().len(), seed: u64,
            trench: proptest::sample::Index, ahead in 2_000.0..4_000.0_f32,
        ) {
            let land = Land::on_the_first_day()[division];
            let mut front = Front::on(land, seed);
            proptest::prop_assume!(!front.strongpoints.is_empty());
            // The platoon holds any of the division's strongpoints.
            let (site, works) = trench.get(&front.strongpoints).clone();
            (front.site, front.war.battle.works) = (site, works);
            let line = site.line();
            front.sector.units[front.platoon.0].platoons[front.platoon.1].at = line;
            let all = front.sector.army.groups.clone();
            // The Soviets stay this far ahead of the line, so that nobody attacks.
            let shells = |front: &mut Front, metres: f32, minutes: u64| {
                let mut groups = all.clone();
                groups.iter_mut().for_each(|it| it.at = land.beside(line, (0.0, -metres)));
                let before = front.war.craters().last().copied();
                let has_fallen = |front: &Front| front.war.craters().last().copied() != before;
                for _ in 0..steps_in(minutes * 60) {
                    front.sector.army.groups.clone_from(&groups);
                    front.step();
                    if has_fallen(front) {
                        break;
                    }
                }
                front.sector.army.groups.clone_from(&groups);
                (has_fallen(front), front.sector.soviet_guns_reach(line))
            };
            let (fall, reach) = shells(&mut front, ahead, 16);
            proptest::prop_assert_eq!(fall, reach);
            proptest::prop_assert_eq!(shells(&mut front, 60_000.0, 1), (false, false));
        }
    }

    /// A front whose guns fire at a place this far from the platoon for a whole mission, with what the
    /// player was told and every crater when it was new.
    fn under_our_guns(seed: u64, metres: f32) -> (Front, Vec<Alert>, Vec<crate::Crater>) {
        let mut front = Front::new(seed);
        let line = front.site.line();
        let at = Point {
            north: line.north - metres,
            ..line
        };
        front.sector.command(SectorCommand::Shell(at.into()));
        let ends = front.sector.guns().missions()[0].begins_at + Mission::LASTS;
        let (mut alerts, mut craters) = (Vec::new(), Vec::new());
        while front.sector.steps() < ends && front.war.ending().is_none() {
            alerts.extend(front.step());
            let newest = front.war.craters().iter().rev();
            craters.extend(newest.take_while(|it| it.age(front.war.steps()) == 0));
        }
        (front, alerts, craters)
    }

    #[test]
    fn our_guns_leave_craters_and_hit_the_platoon_if_it_is_there() {
        let mut hit = 0;
        for seed in 0..8 {
            let (front, alerts, craters) = under_our_guns(seed, 0.0);
            let told = alerts.iter().filter(|it| **it == Alert::OurGunsFire);
            assert_eq!(told.count(), 1);
            let line = Spot::new(0.0, LINE);
            let within = craters
                .iter()
                .filter(|it| Spot::new(it.x, it.z).distance(line) <= 101.0);
            assert!(within.count() >= Mission::SHELLS, "{seed}");
            assert!(front.sector.hit_by_our_guns() <= front.war.battle().losses());
            hit += front.sector.hit_by_our_guns();
        }
        assert!(hit > 3, "{hit}");
    }

    #[test]
    fn the_first_shell_of_our_guns_is_noted_as_theirs() {
        let mut front = Front::new(3);
        front.step();
        let at = front.site.line().into();
        front.sector.command(SectorCommand::Shell(at));
        let lands_at = front.sector.guns().missions()[0].begins_at;
        assert!(!lands_at.is_multiple_of(UnitBattle::PIECE));
        while front.sector.steps() < lands_at {
            front.step();
        }
        let trace = front.sector.trace();
        let why = trace.why(Thing::GunsFired);
        assert_eq!(why.len(), 1);
        assert_eq!(trace.get(why[0]).what, crate::What::GunsFire(at));
        assert!(trace.get(why[0]).at == lands_at);
    }

    #[test]
    fn our_guns_are_not_seen_from_far_away() {
        let (front, alerts, _) = under_our_guns(1, HEARS_GUNS_WITHIN + 50.0);
        assert!(!alerts.contains(&Alert::OurGunsFire));
        assert_eq!(front.sector.hit_by_our_guns(), 0);
    }

    #[test]
    fn our_guns_hit_the_soviets_who_attack_the_platoon() {
        let mut fallen = 0;
        for seed in 0..6 {
            let mut front = Front::new(seed);
            front.war.is_attacked_by(Attackers::new(60, 0), false);
            for step in 0..200 {
                front
                    .war
                    .our_shell_lands(Spot::new((step % 21) as f32 * 5.0 - 50.0, -70.0));
                front.war.step();
                let soviets = front.war.battle().fighters().iter();
                if step == 100 {
                    fallen += soviets
                        .filter(|it| it.role.is_soviet() && it.fallen)
                        .count();
                }
            }
        }
        assert!(fallen > 30, "{fallen}");
    }

    /// Runs one way until nothing changes any more, and returns where that was.
    fn runs(front: &mut Front, east: f32, north: f32) -> Point {
        let mut before = front.leader_at();
        for minute in 0.. {
            for _ in 0..steps_in(60) {
                let here = front.leader_at();
                let ahead = Point {
                    east: here.east + east,
                    north: here.north + north,
                };
                let (from, to) = (front.site.spot(here), front.site.spot(ahead));
                front.command(Command::Walk(Spot::new(to.x - from.x, to.z - from.z)));
                front.step();
            }
            let now = front.leader_at();
            if now.distance(before) < 1.0 {
                break;
            }
            assert!(minute < 240, "it never ends");
            before = now;
        }
        front.leader_at()
    }

    #[test]
    fn a_leader_can_go_as_far_as_the_map_does() {
        let (west, south) = (0.0, 0.0);
        let (east, north) = (
            (crate::Terrain::WIDTH - 1) as f32,
            (crate::Terrain::DEPTH - 1) as f32,
        );
        for (way, reaches) in [
            ((0.0, 1.0), |at: Point, edge: [f32; 4]| at.north - edge[3]),
            ((-1.0, 0.0), |at: Point, edge: [f32; 4]| at.east - edge[0]),
            ((1.0, 0.0), |at: Point, edge: [f32; 4]| at.east - edge[1]),
        ] as [((f32, f32), fn(Point, [f32; 4]) -> f32); 3]
        {
            let mut front = Front::new(1);
            let there = runs(&mut front, way.0, way.1);
            let off = reaches(there, [west, east, south, north]);
            assert!(off.abs() < 1.0, "{way:?} {there:?}");
        }
    }

    #[test]
    fn a_leader_is_not_held_back_while_soviets_attack() {
        for way in [-1.0, 1.0] {
            let mut front = Front::new(1);
            front.war.is_attacked_by(Attackers::new(60, 0), false);
            for _ in 0..steps_in(60) {
                front.command(Command::Walk(Spot::new(way, 0.0)));
                front.step();
            }
            let line = Point::from(front.sector.platoon(PLATOON).place());
            assert!(front.leader_at().distance(line) > 100.0);
        }
    }

    #[test]
    fn a_replacement_leads_another_platoon_once_the_own_one_is_lost() {
        let mut front = Front::new(1);
        let mut battle = front.war.battle().clone();
        battle.fighters.truncate(ENOUGH_TO_LEAD - 1);
        front
            .sector
            .goes_by_hand(PLATOON, (&battle, front.at), None);
        front.takes_up_a_line(Relations::new(1));
        assert_ne!(front.platoon, PLATOON);
        assert!(front.sector.platoon(front.platoon).by_hand);
        assert!(!front.sector.platoon(PLATOON).by_hand);
    }

    fn falls(front: &mut Front) {
        let player = front.war.battle().player_index();
        front.war.battle.fighters[player].fallen = true;
    }

    /// Who the player is, as others and they themselves know them.
    fn stats(front: &Front) -> (i32, i32, f32, f32) {
        let relations = front.war.player_relations();
        let skills = front.war.battle().player_skills();
        (
            relations.standing,
            relations.trust,
            skills.aim,
            skills.stamina,
        )
    }

    /// Whether Headquarters doesn't know the player, who has no Skills, while the squads give them a chance.
    fn is_new(front: &Front) -> bool {
        let (standing, trust, aim, stamina) = stats(front);
        (standing, aim, stamina) == (0, 0.0, 0.0) && (30..50).contains(&trust)
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 16, ..Default::default() })]

        #[test]
        fn squads_trust_the_next_leader_a_bit_less_than_the_one_who_fell(
            seed: u64, trust in 0..=100, leads_a_squad: bool,
        ) {
            let mut front = if leads_a_squad { Front::of_a_squad_leader(seed) } else { Front::new(seed) };
            front.war.player_relations_mut().trust = trust;
            falls(&mut front);
            proptest::prop_assert!(front.replaces_the_fallen());
            let next = front.war.player_relations().trust;
            proptest::prop_assert!(next < trust.max(50) && next >= trust - 15, "{} {}", trust, next);
        }
    }

    #[test]
    fn a_fallen_platoon_leader_is_the_nearest_other_one_at_once() {
        let mut front = Front::new(1);
        assert!(!front.replaces_the_fallen());
        assert_eq!(stats(&front), (50, 50, 0.5, 0.5));
        let here = Point::from(front.leader_place());
        falls(&mut front);
        assert!(front.replaces_the_fallen());
        let Seat::Platoon(unit, index) = front.seat() else {
            panic!("they lead a platoon");
        };
        assert_ne!((unit, index), PLATOON);
        assert!(is_new(&front));
        assert!(!front.war.battle().player().fallen);
        let away = |platoon| front.sector.platoon(platoon).at.distance(here);
        for (other, company) in front.sector.units().iter().enumerate() {
            for platoon in 0..company.platoons().len() {
                let is_closer = away((other, platoon)) < away((unit, index)) - 1.0;
                assert!(!is_closer || (other, platoon) == PLATOON);
            }
        }
        // Nobody takes the place of the dead before tomorrow.
        assert!(!front.can_take(Seat::Platoon(PLATOON.0, PLATOON.1)));
        assert!(!front.replaces_the_fallen());
        falls(&mut front);
        assert!(front.replaces_the_fallen());
        assert_ne!(front.platoon, PLATOON);
        assert_ne!(front.platoon, (unit, index));
    }

    #[test]
    fn a_fallen_squad_leader_leads_the_nearest_squad_of_the_same_platoon() {
        let mut front = Front::of_a_squad_leader(1);
        let leaders = *front.war.relations();
        let player = front.war.battle().player().spot;
        let away = |front: &Front, squad| {
            let middle = front.war.battle().middle_of(squad);
            middle.expect("it has men").distance(player)
        };
        let others = [0, 2, 3].map(|squad| away(&front, squad));
        falls(&mut front);
        assert!(front.replaces_the_fallen());
        let Seat::Squad(unit, index, squad) = front.seat() else {
            panic!("they lead a squad");
        };
        assert_eq!((unit, index), PLATOON);
        assert_ne!(squad, 1);
        let nearest = others.into_iter().fold(f32::INFINITY, f32::min);
        assert_eq!(away(&front, squad), nearest);
        assert!(is_new(&front));
        // What others think of the Platoon Leader hasn't changed.
        assert_eq!(*front.war.relations(), leaders);
    }

    #[test]
    fn a_squad_leader_whose_platoon_is_gone_leads_a_squad_of_another() {
        let mut front = Front::of_a_squad_leader(1);
        for man in &mut front.war.battle.fighters {
            man.fallen = true;
        }
        assert!(front.replaces_the_fallen());
        assert!(matches!(front.seat(), Seat::Squad(..)));
        assert_ne!(front.platoon, PLATOON);
        assert!(is_new(&front));
        // The Platoon Leader there is an ordinary one.
        assert_eq!(front.war.relations().standing, 50);
    }

    #[test]
    fn someone_who_started_over_is_still_that_one_after_a_look_at_the_map() {
        let mut front = Front::new(1);
        falls(&mut front);
        front.replaces_the_fallen();
        let seat = front.seat();
        front.take(Seat::BranchGeneral);
        assert!(!front.loses_the_post() && !front.starts_over());
        front.take(seat);
        assert!(is_new(&front));
    }

    #[test]
    fn a_lost_attack_teaches_the_leader_too() {
        let mut lost = 0;
        for seed in 0..12 {
            let mut front = Front::new(seed);
            front.war.loses_its_line();
            assert_eq!(front.war.leader_tomorrow().1, 0.0);
            front.war.is_attacked_by(Attackers::new(120, 5), false);
            // Whoever stays in the trench falls there.
            front.command(Command::Walk(Spot::new(1.0, 0.0)));
            let mut alerts = Vec::new();
            while alerts.is_empty() && front.war.ending().is_none() {
                alerts = front.step();
                alerts.retain(|alert| [Alert::Overrun, Alert::GotAway].contains(alert));
            }
            if !alerts.is_empty() {
                lost += 1;
                assert!(front.war.leader_tomorrow().1 > 0.12);
            }
        }
        assert!(lost > 0, "{lost}");
    }

    #[test]
    fn whoever_the_platoon_has_killed_stays_dead_when_its_leader_leaves_a_fight() {
        let mut fights = 0;
        for seed in 0..6 {
            let mut front = Front::new(seed);
            while front.war.ending().is_none() {
                front.step();
                let fight = front.sector.platoon(PLATOON).fight.as_ref();
                let Some(fight) = fight.filter(|_| front.met.is_some() && front.can_switch())
                else {
                    continue;
                };
                let known = fight.soviets_left().0;
                let left = front.war.battle().wave_left().0;
                if left < known {
                    let lost = front.sector.soviet_losses();
                    front.switch();
                    assert!(
                        front.sector.soviet_losses() >= lost + known - left,
                        "{seed}"
                    );
                    fights += 1;
                    break;
                }
            }
        }
        assert!(fights > 2, "{fights}");
    }

    #[test]
    fn a_leader_who_comes_back_is_sent_where_the_company_went_meanwhile() {
        let mut front = Front::new(5);
        front.step();
        front.switch();
        let to = Place {
            east: 2_900,
            north: 3_600,
        };
        let task = Task::Defend(to);
        front.command_sector(SectorCommand::Order { unit: 4, task });
        for _ in 0..steps_in(4 * 60 * 60) {
            front.step();
        }
        front.switch();
        let company = &front.sector.units()[PLATOON.0];
        let post = company.post(PLATOON.1);
        assert!(post.distance(front.home) > ELSEWHERE);
        for _ in 0..steps_in(60 * 60) {
            front.step();
        }
        assert!(Point::from(front.ordered_to()).distance(post) <= ELSEWHERE);
    }

    #[test]
    fn soviets_leave_gaps_in_the_wire_of_other_platoons_until_nobody_is_close() {
        let mut front = Front::new(3);
        front.switch();
        let gaps = |front: &Front| {
            let works = front.strongpoints().map(|(_, works)| works.gaps().len());
            works.sum::<usize>()
        };
        while gaps(&front) < 4 && !front.sector.is_day_over() {
            front.step();
        }
        assert!(gaps(&front) >= 4);
        front
            .strongpoints
            .iter_mut()
            .for_each(|(_, works)| works.opens_at(0.0));
        front.others_mend_their_wire();
        // The platoon mends its own.
        let own = front.site;
        for (site, works) in front.strongpoints().filter(|(site, _)| **site != own) {
            let are_close = front.sector.soviets_within(TOO_CLOSE, site.line());
            assert_eq!(works.gaps().is_empty(), !are_close);
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 16, ..Default::default() })]

        /// The same bunkers are destroyed when the leader comes back, and the sector has heard of them by then.
        #[test]
        fn a_strongpoint_stays_damaged_when_its_leader_leaves_and_comes_back(
            seed: u64, lost in proptest::collection::vec(proptest::prelude::any::<bool>(), 2),
        ) {
            let mut front = Front::new(seed);
            let mut damaged = front.war.battle().works().clone();
            for (bunker, is_lost) in damaged.bunkers_mut().iter_mut().zip(&lost) {
                bunker.destroyed = *is_lost;
            }
            let site = front.site;
            front.war.is_measured_from(&site, &site, damaged.clone());
            front.switch();
            front.switch();
            for bunker in damaged.bunkers_mut() {
                bunker.is_known = bunker.destroyed;
            }
            proptest::prop_assert_eq!(front.war.battle().works(), &damaged);
        }

        /// The sector knows of each bunker that is lost around the player once, and what became of it. Once engineers
        /// have repaired them, they stand around the player as well.
        #[test]
        fn bunkers_around_the_player_are_the_same_ones(
            seed: u64, lost in proptest::collection::vec(proptest::option::of(proptest::prelude::any::<bool>()), 1..4),
        ) {
            let mut front = Front::new(seed);
            front.war.battle.works = Works::new();
            let line = front.site.line();
            let bunkers = front.war.battle.works.bunkers_mut();
            for (bunker, harm) in bunkers.iter_mut().zip(&lost) {
                bunker.destroyed = harm.is_some();
                bunker.is_blown_up = *harm == Some(true);
            }
            let (all, blown_up) = bunkers.iter().fold((0, 0), |(all, up), it| {
                (all + usize::from(it.destroyed), up + usize::from(it.is_blown_up))
            });
            for _ in 0..2 {
                front.bunkers_are_shared();
                proptest::prop_assert_eq!(front.sector.bunkers_lost_at(line), all);
                let harms = front.sector.repairs().into_iter().filter(|it| {
                    it.what == crate::Broken::Bunker(crate::Harm::Destroyed)
                });
                proptest::prop_assert_eq!(harms.count(), blown_up);
            }
            front.sector.engineers = crate::engineers::Engineers::of_a_division(line);
            front.bunkers_are_shared();
            proptest::prop_assert!(front.war.battle.works.bunkers().iter().all(|it| !it.destroyed));
        }
    }

    #[test]
    fn new_men_join_the_platoon_of_the_player_when_a_truck_brings_them() {
        let mut front = Front::new(1);
        front.sector.units[PLATOON.0].platoons[PLATOON.1].men -= 3;
        assert!((0..3).all(|_| front.sector.man_joins(PLATOON.0)));
        let men = front.war.battle().alive();
        let alerts: Vec<Alert> = (0..FILLS_POCKETS_EVERY)
            .flat_map(|_| front.step())
            .collect();
        assert!(alerts.contains(&Alert::NewMenArrived));
        assert_eq!(front.war.battle().alive(), men + 3);
        assert_eq!(front.sector.men_join_by_hand(), 0);
    }

    #[test]
    fn a_leader_who_comes_back_finds_only_the_rounds_that_are_left() {
        let mut front = Front::new(1);
        front.switch();
        front.sector.units[PLATOON.0].stores.goods = crate::Goods::default();
        front.switch();
        let finns = front.war.battle().fighters().iter();
        assert!(finns.clone().count() > 0);
        assert_eq!(finns.map(|it| it.kit.spare()).sum::<u32>(), 0);
        assert_eq!(front.war.battle().rations.ours, 0);
    }

    #[test]
    fn a_leader_who_asks_for_supplies_gets_them_first() {
        let mut front = Front::new(1);
        assert!(!front.war.runs_short());
        front.sector.units[PLATOON.0].stores.goods = crate::Goods::default();
        for _ in 0..UnitBattle::PIECE {
            front.step();
        }
        assert!(front.war.runs_short());
        assert_eq!(front.sector.priority(PLATOON.0), Priority::Normal);
        front.war.gets_supplies = true;
        for _ in 0..UnitBattle::PIECE {
            front.step();
        }
        assert_eq!(front.sector.priority(PLATOON.0), Priority::High);
    }

    /// A quiet front just before midnight, with the player as a soldier.
    fn a_soldier_before_midnight(seed: u64) -> Front {
        Front::at_a_post(seed, Post::Soldier).without_soviets_at(steps_in(24 * 3600) - 20)
    }

    /// Plays on until the day is over.
    fn stays_up(front: &mut Front) {
        while front.war.ending().is_none() && !front.sector.is_day_over() {
            front.step();
        }
    }

    /// Every man whom the player can become as a soldier.
    fn soldiers_to_take(front: &Front) -> Vec<Seat> {
        let (unit, index) = front.platoon;
        let seats = (0..5).flat_map(|squad| (0..12).map(move |it| (squad, it)));
        let seats = seats.map(|(squad, it)| Seat::Soldier(unit, index, squad, it));
        seats.filter(|it| front.can_take(*it)).collect()
    }

    /// Where the player finds this man of their platoon.
    fn seat_of(front: &Front, person: Person) -> Option<Seat> {
        let (squad, number) = front.war.battle.place_of(person)?;
        Some(Seat::Soldier(
            front.platoon.0,
            front.platoon.1,
            squad,
            number,
        ))
    }

    /// Any of those who can be a soldier, and some who fall while the player is someone else.
    fn men() -> impl proptest::strategy::Strategy<Value = (proptest::sample::Index, Vec<usize>)> {
        use proptest::prelude::*;
        (
            any::<proptest::sample::Index>(),
            proptest::collection::vec(1..38_usize, 0..8),
        )
    }

    /// The General, the leader of the same platoon or another man of it.
    fn someone_else(front: &Front, which: usize) -> Seat {
        let (unit, index) = front.platoon;
        match which {
            0 => Seat::BranchGeneral,
            1 => Seat::Platoon(unit, index),
            _ => soldiers_to_take(front)[0],
        }
    }

    fn fall(front: &mut Front, fallen: Vec<usize>, except: Person) {
        for man in fallen {
            if let Some(man) = front.war.battle.fighters.get_mut(man) {
                man.fallen |= man.person != except && man.role.is_led();
            }
        }
    }

    fn a_day() -> impl proptest::strategy::Strategy<Value = crate::SoldierDay> {
        use proptest::prelude::*;
        let times = || 0..4_usize;
        let day = (times(), times(), times(), times(), any::<(bool, bool)>());
        day.prop_map(
            |(done, dodged, wandered, accidents, (ran, murdered))| crate::SoldierDay {
                done,
                dodged,
                wandered,
                accidents,
                ran,
                murdered,
            },
        )
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

        #[test]
        fn the_battle_goes_on_at_midnight_until_a_side_wins(
            seed in 0..64_u64,
            (_, fallen) in men(),
            winner in proptest::option::of(proptest::sample::select(vec![
                (Side::Finns, crate::Victory::CalledOff), (Side::Soviets, crate::Victory::Surrender),
            ])),
        ) {
            let before_midnight = steps_in(24 * 3600) - 20;
            let mut front = Front::new(seed).without_soviets_at(before_midnight);
            // Its day isn't over yet.
            proptest::prop_assert!(!front.next_day());
            let leader = front.war.battle.player().person;
            fall(&mut front, fallen, leader);
            stays_up(&mut front);
            proptest::prop_assume!(!front.war.battle().leader().fallen);
            front.sector.won = winner;
            let evening = front.clone();
            proptest::prop_assert_eq!(front.next_day(), winner.is_none());
            if winner.is_none() {
                proptest::prop_assert_eq!(front.war.steps(), steps_in(24 * 3600));
                proptest::prop_assert_eq!(front.war.ending(), None);
                proptest::prop_assert_eq!(front.war.battle().losses(), 0);
                proptest::prop_assert_eq!(front.sector.losses(), evening.sector.losses());
                proptest::prop_assert_eq!(
                    front.war.relations().day,
                    evening.war.relations().day + 1
                );
                // Whoever held the line is still there, with craters and all.
                proptest::prop_assert_eq!(front.war.battle.leader().person, leader);
                proptest::prop_assert_eq!(front.place(), evening.place());
                proptest::prop_assert_eq!(front.war.craters(), evening.war.craters());
                proptest::prop_assert!(front.war.battle().alive() >= evening.war.battle().alive());
            }
        }

        /// The holes, the wrecks and the dead stay where they are, whomever the player leads and after midnight too.
        #[test]
        fn what_a_fight_leaves_behind_stays_when_the_player_goes_elsewhere(
            seed in 0..64_u64,
            (_, fallen) in men(),
            shells in proptest::collection::vec((-150.0..150.0_f32, 150.0..400.0_f32), 1..12),
            (unit, index) in (0..9_usize, 0..crate::PLATOONS),
            (goes_elsewhere, sleeps) in proptest::prop_oneof![
                proptest::strategy::Just((true, false)), proptest::strategy::Just((false, true)),
                proptest::strategy::Just((true, true)),
            ],
        ) {
            let before_midnight = steps_in(24 * 3600) - 20;
            let mut front = Front::new(seed).without_soviets_at(before_midnight);
            let leader = front.war.battle.player().person;
            for (x, z) in shells {
                front.war.our_shell_lands(Spot::new(x, z));
                front.war.fight(None, &mut Vec::new());
            }
            fall(&mut front, fallen, leader);
            front.names_everyone();
            let holes = front.holes();
            let site = *front.site();
            let fell = front.war.battle().fighters().iter().filter(|it| it.fallen);
            let fell: Vec<(Person, Point)> = fell.map(|it| (it.person, site.point(it.spot))).collect();
            let other = Seat::Platoon(unit, index);
            proptest::prop_assume!(!goes_elsewhere || front.can_take(other));
            if goes_elsewhere {
                front.take(other);
            }
            if sleeps {
                stays_up(&mut front);
                proptest::prop_assert!(front.next_day());
            }
            let all = Point { east: 0.0, north: 0.0 };
            proptest::prop_assert!(holes.near(all, f32::INFINITY).next().is_some());
            let now = front.holes();
            for hole in holes.near(all, f32::INFINITY) {
                let is_there = now.near(hole.at, 0.1).any(|it| it.radius == hole.radius);
                proptest::prop_assert!(is_there, "{hole:?}");
            }
            for (person, at) in fell {
                let bodies: Vec<Point> = front.others_dead().iter().filter(|it| it.person == person).map(|it| it.at).collect();
                proptest::prop_assert!(bodies.len() == 1 && bodies[0].distance(at) < 0.1, "{person:?}: {bodies:?}");
            }
        }

        #[test]
        fn a_soldier_who_lives_is_the_same_man_the_next_day_whoever_has_fallen_around_him(
            seed in 0..64_u64,
            (which, fallen) in men(),
        ) {
            let mut front = a_soldier_before_midnight(seed);
            let seats = soldiers_to_take(&front);
            front.take(seats[which.index(seats.len())]);
            let man = front.war.battle.player().person;
            fall(&mut front, fallen, man);
            stays_up(&mut front);
            // The Soviet guns may have hit him in his last hour.
            proptest::prop_assume!(!front.war.battle.player().fallen);
            proptest::prop_assert!(front.next_day());
            proptest::prop_assert_eq!(front.war.battle.player().person, man);
            proptest::prop_assert_eq!(Some(front.seat()), seat_of(&front, man));
        }

        #[test]
        fn a_soldier_whom_the_player_comes_back_to_still_has_his_day_and_his_job(
            seed in 0..64_u64,
            (which, fallen) in men(),
            day in a_day(),
            standing in 0..=100,
            away in 0..3_usize,
            is_sent in proptest::prelude::any::<bool>(),
        ) {
            let mut front = Front::at_a_post(seed, Post::Soldier);
            let seats = soldiers_to_take(&front);
            front.take(seats[which.index(seats.len())]);
            let man = front.war.battle.player().person;
            let post = front.war.soldier_mut();
            (post.day, post.relations.standing) = (day, standing);
            if is_sent {
                // The worst soldier of all gets the next job.
                post.day = crate::SoldierDay::default();
                (post.relations.standing, post.next_job_at) = (0, 0);
            }
            front.step();
            let before = *front.war.soldier_post().unwrap();
            proptest::prop_assert!(before.job().is_some() || !is_sent);
            let away = someone_else(&front, away);
            front.take(away);
            // The day isn't over yet.
            if away == Seat::BranchGeneral {
                proptest::prop_assert!(!front.next_day());
            }
            proptest::prop_assert!(front.war.battle.player().person != man);
            fall(&mut front, fallen, man);
            let seat = seat_of(&front, man).unwrap();
            proptest::prop_assume!(front.can_take(seat));
            front.take(seat);
            let after = front.war.soldier_post().unwrap();
            proptest::prop_assert_eq!(front.war.battle.player().person, man);
            proptest::prop_assert_eq!(after.day(), before.day());
            proptest::prop_assert_eq!(after.standing(), before.standing());
            proptest::prop_assert_eq!(after.job().map(|it| (it.kind, it.due_at)), before.job().map(|it| (it.kind, it.due_at)));
            proptest::prop_assert_eq!(front.war.battle.player().on_a_job, before.job().is_some());
        }

        #[test]
        fn a_soldier_of_another_platoon_still_has_his_day_when_the_player_comes_back_there(
            seed in 0..64_u64,
            (which, _) in men(),
            day in a_day(),
            (unit, index) in (0..9_usize, 0..crate::PLATOONS),
            leads_first in proptest::prelude::any::<bool>(),
        ) {
            let mut front = Front::at_a_post(seed, Post::Soldier);
            let own = front.platoon;
            proptest::prop_assume!((unit, index) != own);
            let seats = soldiers_to_take(&front);
            let seat = seats[which.index(seats.len())];
            front.take(seat);
            front.war.soldier_mut().day = day;
            let there = front.a_soldier_to_take((unit, index), 0);
            proptest::prop_assume!(there.is_some());
            front.take(there.unwrap());
            proptest::prop_assert_eq!(front.war.soldier_post().unwrap().day(), crate::SoldierDay::default());
            if leads_first {
                front.take(Seat::Platoon(own.0, own.1));
            }
            proptest::prop_assume!(front.can_take(seat));
            front.take(seat);
            proptest::prop_assert_eq!(front.seat(), seat);
            proptest::prop_assert_eq!(front.war.soldier_post().unwrap().day(), day);
        }

        #[test]
        fn a_soldier_is_judged_at_night_for_his_day_even_if_the_player_is_someone_else_by_then(
            seed in 0..64_u64,
            (which, fallen) in men(),
            day in a_day(),
            standing in 0..=100,
            away in 0..3_usize,
        ) {
            let mut front = a_soldier_before_midnight(seed);
            let seats = soldiers_to_take(&front);
            front.take(seats[which.index(seats.len())]);
            let man = front.war.battle.player().person;
            let post = front.war.soldier_mut();
            (post.day, post.relations.standing) = (day, standing);
            let did = post.standing();
            let away = someone_else(&front, away);
            front.take(away);
            fall(&mut front, fallen, man);
            stays_up(&mut front);
            proptest::prop_assert!(front.next_day());
            let trace = front.sector.trace.all();
            let executed = trace.map(|(_, event)| event.what).any(|what| {
                matches!(what, crate::What::Punishes(_, Punishment::Execution))
            });
            let seat = seat_of(&front, man);
            proptest::prop_assert!(!(executed && seat.is_some()), "he is dead");
            proptest::prop_assume!(seat.is_some_and(|it| front.can_take(it)));
            let is_known = front.character(seat.unwrap()).is_some();
            front.take(seat.unwrap());
            let after = front.war.soldier_post().unwrap();
            proptest::prop_assert_eq!(after.day(), crate::SoldierDay::default());
            let is_clean = !day.ran && day.dodged + day.wandered == 0;
            let trace = front.sector.trace.all();
            let executed = trace.map(|(_, event)| event.what).any(|what| {
                matches!(what, crate::What::Punishes(_, Punishment::Execution))
            });
            proptest::prop_assert_eq!(is_known, !executed);
            if is_known && is_clean {
                proptest::prop_assert!(after.standing() >= did);
            } else if is_known {
                proptest::prop_assert_eq!(after.standing(), did);
            }
        }

        #[test]
        fn whoever_goes_on_in_a_squad_stays_the_same_man_even_if_he_gets_another_place(
            seed in 0..64_u64,
            serves in proptest::prelude::any::<bool>(),
            squad in 0..4_usize,
            number in 0..14_usize,
            fallen in proptest::collection::vec(0..38_usize, 0..12),
            standing in 0..=100,
            experience in 1.0..5.0_f32,
        ) {
            let post = if serves { Post::Soldier } else { Post::SquadLeader };
            let mut front = Front::at_a_post(seed, post);
            for man in fallen {
                if let Some(man) = front.war.battle.fighters.get_mut(man) {
                    man.fallen = true;
                }
            }
            let relations = Relations { standing, ..*front.war.player_relations() };
            let brings = (Skills::OF_A_NEW_FINN, experience);
            let serves = serves.then(|| (front.war.battle.player().person, None));
            let character = Character { seat: front.seat(), relations, brings, serves };
            front.goes_on_in_a_squad(squad, serves.map(|_| number), character);
            proptest::prop_assert_eq!(front.war.player_relations().standing, standing);
            proptest::prop_assert_eq!(front.war.battle.player_brings().1, experience);
            proptest::prop_assert_eq!(front.character(front.seat), Some((relations, brings)));
        }

        #[test]
        fn the_ai_takes_the_platoon_where_it_belongs_whatever_the_man_whom_the_player_plays_does(
            seed in 0..64_u64,
            serves in proptest::prelude::any::<bool>(),
            (east, north) in (-300.0..300.0_f32, 100.0..400.0_f32),
            (x, z) in (-1.0..1.0_f32, -1.0..1.0_f32),
        ) {
            let post = if serves { Post::Soldier } else { Post::SquadLeader };
            let mut front = Front::at_a_post(seed, post);
            let here = front.leader_at();
            front.home = Point { east: here.east + east, north: here.north + north };
            let home = front.home;
            let (before, player) = (here.distance(home), front.war.battle.player().spot);
            let player = front.site.point(player);
            for step in 0..600 {
                if step == 100 {
                    // Neither his own way nor a march that he has no say in changes that of the platoon.
                    front.command(Command::Walk(Spot::new(x, z)));
                    front.command(Command::March(Point { east: 0.0, north: 0.0 }.into()));
                }
                if step == 99 {
                    let now = front.site.point(front.war.battle.player().spot);
                    proptest::prop_assert!(now.distance(player) < 0.1, "nobody else walks for the player");
                }
                front.step();
            }
            let after = front.leader_at().distance(home);
            proptest::prop_assert!(after < before - 10.0, "{} is not closer than {}", after, before);
        }

        #[test]
        fn whoever_becomes_a_soldier_is_the_man_they_chose_even_if_the_leader_has_fallen(
            seed in 0..64_u64,
            left in proptest::collection::btree_set(4..38_usize, 1..5),
            which in proptest::prelude::any::<proptest::sample::Index>(),
        ) {
            let mut front = Front::at_a_post(seed, Post::Soldier);
            // Few enough are left that the one they choose is often the next to lead.
            for (index, man) in front.war.battle.fighters.iter_mut().enumerate() {
                man.fallen |= man.role.is_led() && !left.contains(&index) || index == 0;
            }
            let seats = soldiers_to_take(&front);
            proptest::prop_assume!(!seats.is_empty());
            let seat = seats[which.index(seats.len())];
            let Seat::Soldier(_, _, squad, number) = seat else { unreachable!() };
            let man = front.war.battle.men_of(squad).nth(number).unwrap();
            let spot = front.war.battle.fighters[man].spot;
            front.take(seat);
            proptest::prop_assert_eq!(front.seat, seat);
            proptest::prop_assert!(!front.war.battle.player().fallen);
            proptest::prop_assert_eq!(front.war.battle.player().spot, spot);
        }

        #[test]
        fn a_squad_has_no_more_soldiers_to_take_than_men_and_the_first_of_them_is_offered(
            seed in 0..64_u64,
            unit in 0..9_usize,
            index in 0..crate::PLATOONS,
            squad in 0..SQUADS,
        ) {
            let front = Front::at_a_post(seed, Post::Soldier);
            let seats = (0..38).map(|it| Seat::Soldier(unit, index, squad, it));
            let open: Vec<Seat> = seats.filter(|it| front.can_take(*it)).collect();
            proptest::prop_assert!(open.len() <= crate::battle::size_of(squad));
            let offered = front.a_soldier_to_take((unit, index), squad);
            let is_any = open.iter().any(|it| !matches!(it, Seat::Soldier(.., 0)));
            proptest::prop_assert_eq!(offered.is_some(), is_any);
            proptest::prop_assert!(offered.is_none_or(|it| open.contains(&it)));
        }

        #[test]
        fn a_soldier_who_is_executed_is_gone_the_next_day_and_whoever_lives_is_not(
            seed in 0..64_u64,
            (which, _) in men(),
            ran in proptest::prelude::any::<bool>(),
        ) {
            let mut front = a_soldier_before_midnight(seed);
            let seats = soldiers_to_take(&front);
            front.take(seats[which.index(seats.len())]);
            let man = front.war.battle.player().person;
            let post = front.war.soldier_mut();
            (post.day.ran, post.relations.standing) = (ran, 0);
            stays_up(&mut front);
            proptest::prop_assume!(!front.war.battle.player().fallen);
            let verdict = front.war.player_verdict().unwrap();
            let executed = verdict.punishment == Some(Punishment::Execution);
            proptest::prop_assert_eq!(executed, ran, "nobody has a lower Standing");
            proptest::prop_assert!(front.next_day());
            proptest::prop_assert_eq!(seat_of(&front, man).is_none(), executed);
            proptest::prop_assert_eq!(front.war.battle.player().person == man, !executed);
        }
    }

    /// The player as a Squad Leader or a soldier early on the first day, and a place this far away.
    fn someone_who_marches(seed: u64, leads: bool, (east, north): (i32, i32)) -> (Front, Place) {
        let post = if leads {
            Post::SquadLeader
        } else {
            Post::Soldier
        };
        let front = Front::at_a_post(seed, post);
        let from = front.player_place();
        let to = Place {
            east: from.east + east,
            north: from.north + north,
        };
        (front, to)
    }

    fn aside() -> impl proptest::strategy::Strategy<Value = (i32, i32)> {
        use proptest::strategy::Strategy;
        // The Soviets are in the south.
        (-900..900_i32, 0..900_i32).prop_filter("far enough", |(east, north)| {
            f64::from(*east).hypot(f64::from(*north)) > 200.0
        })
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

        #[test]
        fn whoever_marches_alone_gets_there_and_only_a_squad_leader_takes_men_along(
            seed in 0..64_u64, leads: bool, aside in aside(),
        ) {
            let (mut front, to) = someone_who_marches(seed, leads, aside);
            let platoon = front.sector.platoon(front.platoon).at;
            let squad = match front.seat() {
                Seat::Squad(.., squad) | Seat::Soldier(_, _, squad, _) => squad,
                _ => unreachable!(),
            };
            let away = |place: Place| f64::from(place.east - to.east).hypot(f64::from(place.north - to.north));
            front.command(Command::March(to));
            proptest::prop_assert_eq!(front.marches_to(), Some(to));
            let mut arrived = false;
            // Nobody needs longer than this through the deepest snow.
            for _ in 0..crate::war::steps_in(60 * 60) {
                let alerts = front.step();
                arrived |= alerts.contains(&Alert::PlaceReached);
                proptest::prop_assume!(arrived || !alerts.iter().any(|it| it.is_a_fight()));
                if arrived {
                    break;
                }
            }
            proptest::prop_assert!(arrived);
            proptest::prop_assert!(away(front.player_place()) <= 10.0);
            proptest::prop_assert_eq!(front.marches_to(), None);
            proptest::prop_assert_eq!(front.sector.platoon(front.platoon).at, platoon);
            let its = front.squad_place(squad).unwrap();
            proptest::prop_assert_eq!(away(its) < 100.0, leads);
        }

        #[test]
        fn the_player_hears_of_shells_close_by_once_it_has_been_quiet_for_a_minute(
            seed in 0..64_u64,
            shells in proptest::collection::vec((0..2 * QUIET_FOR, 0.0..2.0 * SHELLS_CLOSE), 1..12),
        ) {
            let mut front = Front::new(seed);
            front.shot_at = None;
            let here = front.player_at();
            let (mut now, mut last) = (front.sector.steps(), None);
            for (later, away) in shells {
                now += later;
                front.sector.steps = now;
                let mut alerts = Vec::new();
                let there = Point { east: here.east + away, ..here };
                front.notices_shots(&[there], &mut alerts);
                let is_close = there.distance(here) <= SHELLS_CLOSE;
                let is_news = is_close && last.is_none_or(|last| now - last >= QUIET_FOR);
                proptest::prop_assert_eq!(alerts, if is_news { vec![Alert::ShotAt] } else { vec![] });
                if is_close {
                    last = Some(now);
                }
            }
        }

        /// However many flights bomb at once, each of their bombs lands among the platoon, and the player is
        /// told of each flight once.
        #[test]
        fn every_flight_overhead_drops_all_its_bombs_and_is_heard_once(
            seed in 0..64_u64,
            flights in proptest::collection::vec((0..400_u64, proptest::bool::ANY), 1..5),
        ) {
            let mut front = Front::new(seed);
            let target = front.site.line().into();
            let flights: Vec<crate::Flight> = flights.into_iter().zip(0..).map(|((later, is_ours), id)| {
                let side = if is_ours { Side::Finns } else { Side::Soviets };
                let flight = crate::Flight::on_its_way(side, crate::AirMission::CloseSupport, target);
                // They come from different airfields and meet here.
                let leaves_at = 2 * crate::war::HOUR + later - flight.arrives_at();
                crate::Flight { id, leaves_at, ..flight }
            }).collect();
            front.sector.sky.flights.clone_from(&flights);
            let mut craters = front.war.craters().to_vec();
            let (mut alerts, mut fallen) = (Vec::new(), 0);
            let (men, mut hit) = (front.war.battle().alive(), vec![[0; 2]; flights.len()]);
            let until = flights.iter().map(|it| it.arrives_at() + it.bombs_fall_for()).max().unwrap();
            for now in 2 * crate::war::HOUR..=until {
                front.sector.steps = now;
                let land = flights.iter().filter_map(|it| it.lands_a_bomb(now));
                let land: Vec<Spot> = land.map(|at| front.site.spot(at)).collect();
                fallen += land.len();
                front.is_bombed(&mut alerts);
                front.war.fight(None, &mut Vec::new());
                let new = front.war.craters().iter().filter(|it| !craters.contains(it));
                let new: Vec<_> = new.collect();
                // Each leaves its own, unless another of the same moment lands around its middle.
                let is_in = |it: &crate::Crater, at: Spot| Spot::new(it.x, it.z).distance(at) < it.radius;
                proptest::prop_assert!(new.len() <= land.len());
                proptest::prop_assert!(land.iter().all(|at| new.iter().any(|it| is_in(it, *at))));
                let apart = land.iter().filter(|at| land.iter().filter(|it| it.distance(**at) < 2.5).count() == 1);
                proptest::prop_assert!(new.len() >= apart.count());
                craters = front.war.craters().to_vec();
                for (flight, [finns, soviets]) in front.war.hit_by_bombs() {
                    let all = &mut hit[flight as usize];
                    *all = [all[0] + finns, all[1] + soviets];
                }
            }
            proptest::prop_assert!(fallen > 0);
            // Each Finnish flight is told of its own hits, and nobody is told of Soviet ones.
            let by_finns: usize = hit.iter().map(|it| it[0]).sum();
            proptest::prop_assert!(by_finns <= men - front.war.battle().alive());
            proptest::prop_assert_eq!(by_finns, front.war.hit_by_our_guns());
            for (flight, hit) in flights.iter().zip(&hit) {
                proptest::prop_assert!(flight.side == Side::Finns || *hit == [0, 0]);
            }
            proptest::prop_assert_eq!(alerts, vec![Alert::BombsFall; flights.len()]);
        }

        /// Whether they lead their squad or are one of its men, only those of it who are with them count.
        #[test]
        fn the_player_is_warned_of_shots_at_themselves_and_at_their_squad(
            seed in 0..64_u64, serves: bool, from_a_soviet: bool, ago in 0..2_u64,
            is_a_shell: bool, (other_squad, fallen) in (proptest::bool::weighted(0.2), proptest::bool::weighted(0.2)),
            mate in proptest::prop_oneof![proptest::strategy::Just(WITH_THE_PLAYER), 0.0..2.0 * WITH_THE_PLAYER],
            shot_at in -WITH_THE_PLAYER..3.0 * WITH_THE_PLAYER,
        ) {
            let mut front = Front::of_a_squad_leader(seed).without_soviets_at(crate::day::NOON);
            front.shot_at = None;
            let battle = &mut front.war.battle;
            let squad = battle.led.unwrap();
            if serves {
                (battle.led, battle.serves) = (None, Some(squad));
            }
            // On one line with the player: one man of a squad, and nobody else of theirs.
            let player = battle.player_index();
            battle.fighters[player].spot = Spot::new(0.0, 0.0);
            battle.fighters.retain(|man| man.by_hand || man.role != Role::Finn(squad));
            let mut man = Fighter::new(Role::Finn(squad + usize::from(other_squad)), Spot::new(mate, 0.0), 0);
            man.fallen = fallen;
            battle.fighters.push(man);
            let here = front.player_at();
            let resting = &mut front.sector.army.groups[0];
            (resting.men, resting.at) = (50, Point { north: here.north + 100.0, ..here });
            front.looks_for_bands();
            let to = front.site.point(Spot::new(shot_at, 0.0));
            let (now, band) = (front.sector.steps(), &mut front.bands[0]);
            let from = band.battle.fighters.iter().find(|man| man.role.is_soviet()).unwrap().spot;
            let from = if from_a_soviet { from } else { Spot::new(from.x, from.z + 500.0) };
            let weapon = if is_a_shell { crate::Weapon::Cannon } else { crate::Weapon::Rifle };
            let shot = crate::Shot { from, to: band.site().spot(to), weapon, at: now - ago, ends_above: 0.0 };
            band.battle.shots = vec![shot];
            let mut alerts = Vec::new();
            front.notices_shots(&[], &mut alerts);
            let close = if is_a_shell { SHELLS_CLOSE } else { BULLETS_CLOSE };
            let is_with_them = !other_squad && !fallen && mate <= WITH_THE_PLAYER;
            let off = shot_at.abs().min(if is_with_them { (shot_at - mate).abs() } else { f32::MAX });
            // On the map, places are only exact to a few centimetres.
            proptest::prop_assume!((off - close).abs() > 0.1);
            let is_warned = off < close && from_a_soviet && ago == 0;
            proptest::prop_assert_eq!(alerts.contains(&Alert::ShotAt), is_warned);
        }

        #[test]
        fn a_platoon_that_marches_into_soviets_who_stay_fights_them_and_stops(
            seed in 0..64_u64, metres in 600.0..900.0_f32, men in 30..60_usize, are_there: bool,
        ) {
            // At the start of the day no shells have come yet to stop the march.
            let front = Front::new(seed);
            let now = front.sector.steps();
            let mut front = front.without_soviets_at(now);
            // North of the line there is nobody else.
            let at = Point { north: front.at.north + metres, ..front.at };
            let men = if are_there { men } else { 0 };
            front.sector.army.groups[0] = crate::Group::guarding(front.sector.land, men, at);
            let mut met = false;
            for _ in 0..steps_in(30 * 60) {
                // The march stops once for Soviets who are close, and then the player goes on.
                if front.marches_to().is_none() {
                    front.command(Command::March(at.into()));
                }
                let alerts = front.step();
                if alerts.contains(&Alert::SovietsAhead) {
                    met = true;
                    break;
                }
                if alerts.contains(&Alert::PlaceReached) {
                    break;
                }
            }
            proptest::prop_assert_eq!(met, are_there);
            proptest::prop_assert_eq!(front.war.battle().is_attacked(), are_there);
            if are_there {
                proptest::prop_assert!(front.at.distance(at) > 20.0);
            }
        }

        #[test]
        fn only_shells_and_soviets_end_a_march(
            seed in 0..64_u64, leads: bool, aside in aside(),
            others in proptest::collection::vec(proptest::sample::select(vec![
                Alert::HelpArrived, Alert::ReportArrived, Alert::OurGunsFire, Alert::PointLost,
            ]), 0..4),
            fight in proptest::option::of(proptest::sample::select(vec![
                Alert::ShellingBegan, Alert::AttackBegan, Alert::SovietsClose, Alert::SovietsAhead,
                Alert::ShotAt,
            ])),
            is_first: bool,
        ) {
            let (mut front, to) = someone_who_marches(seed, leads, aside);
            front.command(Command::March(to));
            let mut alerts = others;
            let is_a_fight = fight.is_some();
            let at = if is_first { 0 } else { alerts.len() };
            alerts.splice(at..at, fight);
            front.marches_on_after(&alerts);
            proptest::prop_assert_eq!(front.marches_to(), (!is_a_fight).then_some(to));
        }

        #[test]
        fn a_step_by_hand_or_a_fight_ends_a_march(
            seed in 0..64_u64, leads: bool, aside in aside(), by_hand: bool, steps in 0..600_u64,
        ) {
            let (mut front, to) = someone_who_marches(seed, leads, aside);
            front.command(Command::March(to));
            for _ in 0..steps {
                front.step();
            }
            proptest::prop_assume!(front.marches_to().is_some());
            // Letting go of the keys doesn't stop anyone.
            front.command(Command::Walk(Spot::new(0.0, 0.0)));
            proptest::prop_assert!(front.marches_to().is_some());
            if by_hand {
                front.command(Command::Walk(Spot::new(0.0, 1.0)));
            } else {
                // Soviets are right there.
                let at = Point::from(front.player_place());
                front.sector.army.groups[0].at = Point { north: at.north - 60.0, ..at };
                for _ in 0..crate::war::steps_in(60) {
                    if front.step().iter().any(|it| it.is_a_fight()) {
                        break;
                    }
                }
            }
            proptest::prop_assert_eq!(front.marches_to(), None);
        }
    }
}
