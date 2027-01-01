# Weather and daylight

Every War has a winter of its own. Its random seed decides the weather of each day, within what that month was really like in Leningrad. The same seed always brings the same winter. The code is in `crates/simulation/src/weather.rs` and `water.rs`.

## The winter

| Month | Mean of a day | Coldest and warmest day | Days with snow or rain | Falls on such a day |
| --- | --- | --- | --- | --- |
| December 1939 | -6.1 °C | -16.8 and 1.9 °C | 39% | 1.8 mm |
| January 1940 | -14.6 °C | -32.5 and 0.4 °C | 48% | 1.3 mm |
| February 1940 | -14.5 °C | -24.8 and 0.3 °C | 38% | 2.2 mm |
| March 1940 | -8.4 °C | -17.6 and 0.6 °C | 32% | 2.0 mm |

- These are counted from the [daily records of the weather station of Leningrad](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/RSM00026063.dly). April to November follow the same records, in case the War goes on.
- Cold and mild spells last for days. Nights are colder than days, most of all under a clear sky.
- The weather moves from the west to the east, at 36 km an hour. So snow reaches the western end of the front first.
- **Daylight** is worked out from the date and the latitude of the Isthmus. The sun is up for less than six hours in late December.
- A Sector that is no part of a War, such as the one that the tests use, has the same calm, clear day of -10 °C every day.

## What it does

- **Sight:** snow, fog and darkness shorten how far everyone sees, on both sides, from a patrol to a tank gun. Nobody sees further than the air lets him.
- **Snowstorm:** it snows, the wind blows at 10 m/s or more, and one sees 500 m at most. Soviets who attack stop where they are until it is over, also right in front of the Finns, and nobody sets out to attack. Trucks of both sides stand still, and horse sleds go on. Whoever goes back goes on. Everyone else moves at 60% of the usual pace.
- **Plans:** the Soviet commander waits with an attack for a day if Headquarters expects three hours of storm in its daylight. The Finnish general sends nobody to strike back or to raid in a storm.
- **Snow on the ground** slows men on foot, tanks, trucks and sleds away from the roads, the more the deeper it lies. It slows tanks and sleds less than men. Roads are kept clear. Men on skis need 10 cm of it.
- **Cold** makes men use up their winter goods faster, up to two and a half times as fast as at -10 °C. In houses they need half as much, as long as the houses stand.
- **Frostbite** takes Soviet men who aren't in a fight, every hour that it feels colder than -15 °C. Wind makes it feel colder.

## Ice

Nobody crosses open water. Cold makes ice, and a thaw takes it away again. It bears men and horse sleds from 10 cm and tanks and trucks from 40 cm. A frozen lake is a way like any other, for both sides. A Soviet group with tanks only crosses ice that bears its tanks. When a thaw takes the ice away, everyone whose way leads over it plans another one, and whoever stands on it goes ashore first.

| Water | Bore men in the war | Bore tanks in the war |
| --- | --- | --- |
| Lakes | 15 December 1939 | 1 January 1940 |
| The Vuoksi, Suvanto and the Taipale, where the current is | 25 December 1939 | 20 January 1940 |
| The Gulf of Finland, the Bay of Viipuri and Lake Ladoga | 15 January 1940 | 23 February 1940 |

- How fast each water freezes is set so that the real cold of 1939 and 1940 leads to about these days. In another winter it is earlier or later. In the middle one of 200 winters, lakes bear men on 9 December, the Vuoksi on 18 December and the sea on 17 January.
- **What the sources say:** the Soviets [crossed the ice of Suvanto at Kelja](https://en.wikipedia.org/wiki/Battle_of_Kelja) on 25 December. The sea [began to freeze at the end of December](https://en.wikipedia.org/wiki/Naval_warfare_in_the_Winter_War). In late February the ice of the Bay of Viipuri [bore heavy tanks](https://en.wikipedia.org/wiki/Battle_of_Vyborg_Bay_(1940)).

## What the player sees

- The Overview tab of a Division General tells the weather, the light of the day and what Headquarters expects of the next 24 hours. The forecast can be three hours and three degrees off, and can miss a snowfall.
- It also says how thick the ice of each water is, whom it bears, and in how many days it will bear the next ones if it stays as cold.
- The map draws open water, ice for men and ice for tanks in three colors.
- A storm that begins or ends, and water that freezes or thaws, are events of the War with their [causes](causes.md).
- In first person, clouds dim the light, snow falls as thickly and as slanted as it does in the Sector, and haze closes the view where sight ends.

## Chosen by Claude

The sources give no numbers for these:

- the 10 m/s and 500 m of a snowstorm, how much harder drifting snow makes it to see, and the 60% pace
- how often there is fog, on a quarter of the dry days above -6 °C and on one in twenty below
- how much the snow slows whom, and the 5 cm of it on the first day
- how much warmth men need in the cold, and in houses
- frostbite: 0.06% of the men a day at ten degrees below the limit, and four times that at twenty. The Soviets really had [at least 61,506 sick or frostbitten men](https://en.wikipedia.org/wiki/Winter_War).
- the 10 cm and 40 cm of ice, the days on which the lakes froze, on which the sea bore men and on which the Vuoksi bore tanks
- how wrong a forecast can be
