//! What the play log says about the War, in plain words.

use godot::prelude::*;
use simulation::{Battle, Side, Spot};

use crate::WarSession;

/// How far around the player the log looks, in metres.
const LOOKS: f32 = 1500.0;

fn sides(battle: &Battle) -> String {
    let here = battle.fighters().iter();
    let here = here.filter(|man| !man.fallen && man.is_here());
    let all = here.clone().count();
    let soviets = here.filter(|man| man.role.is_soviet()).count();
    let finns = all - soviets;
    let shots = battle.shots().len();
    format!("{finns} Finns against {soviets} Soviets, {shots} shots in the air")
}

#[godot_api(secondary)]
impl WarSession {
    /// Where the player and their platoon are and what goes on around them, one thing on each line.
    #[func]
    fn in_words(&self) -> PackedStringArray {
        let front = self.session.front();
        let battle = front.war().battle();
        let at = front.player_place();
        let player = battle.player();
        let mut lines = vec![format!(
            "player at {} {}, {}, {}; platoon {:?}, {}; {}",
            at.east,
            at.north,
            if player.fallen { "fallen" } else { "alive" },
            if battle.player_mood() == simulation::Mood::Steady {
                "steady"
            } else {
                "not steady"
            },
            front.platoon(),
            sides(battle),
            if battle.is_attacked() {
                "attacked"
            } else {
                "not attacked"
            },
        )];
        let around = self.player_spot();
        for (near, site) in self.real_ones_near(around, LOOKS) {
            let away = crate::vector(site.drawn(Spot::new(0.0, 0.0))).distance_to(around);
            lines.push(format!("man by man {away:.0} m away: {}", sides(near)));
        }
        let near = self.others_with_strides().into_iter().filter_map(|it| {
            let it = it.formation;
            let there = crate::land::drawn(it.at, 0.0);
            let away = Vector2::new(there.x, there.z).distance_to(around);
            (away <= LOOKS && it.side == Side::Soviets).then_some((away, it))
        });
        let mut near: Vec<_> = near.collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        lines.extend(near.into_iter().map(|(away, it)| {
            let fights = it
                .fights
                .map_or("nobody".into(), |whom| format!("platoon {whom}"));
            format!(
                "Soviet group {}: {} men and {} tanks {away:.0} m away, fighting {fights}{}{}",
                it.number,
                it.men,
                it.tanks,
                if it.shoots { ", shooting" } else { "" },
                if it.runs_back { ", running back" } else { "" },
            )
        }));
        lines.iter().map(GString::from).collect()
    }
}
