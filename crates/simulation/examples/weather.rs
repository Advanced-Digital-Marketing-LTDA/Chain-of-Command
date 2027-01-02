//! Prints what the winters of some seeds are like, month by month: `weather [seeds]`.

use simulation::{Land, War, Water};

fn main() {
    let seeds = std::env::args()
        .nth(1)
        .map_or(20, |it| it.parse().expect("a number"));
    let hour = u64::from(War::STEPS_PER_SECOND) * 3_600;
    println!(
        "month  mean  coldest  warmest  snow cm  storms  fog h  lake  vuoksi  sea  ocean  light h"
    );
    for (name, from, to) in [
        ("Dec", 1, 32),
        ("Jan", 32, 63),
        ("Feb", 63, 92),
        ("Mar", 92, 123),
        ("Apr", 123, 153),
        ("Jul", 214, 245),
    ] {
        let (mut mean, mut storms, mut fog, mut snow) = (0.0, 0, 0, 0.0);
        let (mut coldest, mut warmest) = (f32::INFINITY, f32::NEG_INFINITY);
        let mut ice = [0.0; Water::ALL.len()];
        let mut light = 0.0;
        for seed in 0..seeds {
            let land = Land::on_the_first_day()[0].in_the_winter_of(seed);
            let mut was = false;
            for now in (from * 24..to * 24).map(|it| it * hour) {
                let weather = land.weather_here(now);
                mean += weather.temperature;
                coldest = coldest.min(weather.temperature);
                warmest = warmest.max(weather.temperature);
                storms += u32::from(weather.is_a_storm() && !was);
                was = weather.is_a_storm();
                fog += u32::from(weather.is_foggy());
            }
            let end = to * 24 * hour;
            snow += land.weather_here(end).snow;
            for water in Water::ALL {
                ice[water as usize] += land.ice_on(water, end);
            }
            let [dawn, _, _, dusk] = land.daylight((from + to) / 2 * 24 * hour);
            light = (dusk - dawn) as f32 / hour as f32;
        }
        let all = seeds as f32;
        let hours = ((to - from) * 24) as f32;
        let [lake, vuoksi, sea, ocean] = ice.map(|it| it / all);
        println!(
            "{name}  {:6.1} {coldest:8.1} {warmest:8.1} {:8.0} {:7.1} {:6.0} {lake:5.0} {vuoksi:7.0} {sea:4.0} {ocean:6.0} {light:8.1}",
            mean / all / hours,
            snow / all,
            storms as f32 / all,
            fog as f32 / all,
        );
    }
    for water in Water::ALL {
        for (whom, thick) in [("men", 10.0), ("tanks", 40.0)] {
            let mut days: Vec<u64> = (0..seeds)
                .map(|seed| {
                    let land = Land::on_the_first_day()[0].in_the_winter_of(seed);
                    (0..365)
                        .find(|day| land.ice_on(water, day * 24 * hour) >= thick)
                        .unwrap_or(365)
                })
                .collect();
            days.sort_unstable();
            println!(
                "{water:?} bears {whom} from day {} to {}, half of the winters by day {}",
                days[0],
                days[days.len() - 1],
                days[days.len() / 2]
            );
        }
    }
}
