# The air

Aircraft and anti-aircraft guns over the Isthmus, step 10 of [the full Winter War](winter-war-plan.md#10-the-air). All numbers are in `crates/simulation/sectors/air.json`.

The battle for Summa, where the checks play every Post, has no aircraft. It keeps the rules of the pilot.

## Asking for aircraft

A Division General asks for one of three Air Missions over a place on the map. There are no generals of the air force, and the AI generals ask in the same way.

| Air Mission | Key | Who comes | What they do |
| --- | --- | --- | --- |
| Bombers | T | 3 aircraft | Drop 5 bombs of 100 kg each, up to 300 m from the place |
| Fighters | V | 4 aircraft | Circle over the place for about 40 minutes and attack Soviet aircraft within 5 km |
| Reconnaissance | L | 1 aircraft | Circles twice and reports whom it sees |

- **The answer** comes within a minute: when they will be there, or why nobody comes. The reasons are darkness, bad weather, that all of them have flown today, or that the last ones are kept for others.
- **[Weather](weather.md)** grounds both sides alike. Nobody flies to a place where clouds cover more than half of the sky, where one sees less than 3 km, in a storm, or below -40 °C.
- **Standing:** from 50 on, a general gets aircraft as long as any are left. Below that, some are kept for the others, and with a Standing of 0 only the first of the day are granted.
- **On the map,** a mission on its way has an orange ring with the time of arrival.
- **The player's men hear and see them,** from above and in first person, and see the bombs fall.

## What aircraft do

- **Bombs** hit everyone who is there, on both sides, like shells of the same weight. They set fire to houses.
- **Spotting:** enemies under an aircraft come on the Situation Map for an hour, like those whom other Finns have seen. Own platoons are marked where they are. Men in woods are harder to see than those in the open.
- **The Soviets** spread their flights over the daylight and fly most where their army attacks. Two in five go for Finns whom they know of in the line, and the others for stations and towns that Finnish supplies come through. Their crews tell the Soviet commander whom they saw.
- **Fights:** a Finnish flight that meets a Soviet one fights once. Only fighters shoot anyone down.

## Anti-aircraft guns

They never move. They stop firing once the Soviets hold the place.

| Guns | Where | From |
| --- | --- | --- |
| 2 of 40 mm each | Viipuri, Tali, Muolaa, Äyräpää station and the railway north of Kiviniemi | 30 November |
| 2 of 20 mm | Headquarters of every division | 1 February |
| 2 batteries of 4 | The two Soviet places closest to the front of each division | 30 November |

Each shot has the same small chance to hit. It takes 474 shots of 20 mm for each aircraft, or 392 of 40 mm, as [the real guns did](https://www.jaegerplatoon.net/AA_GUNS1.htm).

## Numbers from the sources

- **Finnish flights:** [5,963 sorties, 193 aircraft shot down and 49 lost in fights](https://www.oocities.org/finnmilpge/fmp_faf_statistics39_40.html). Fighters flew [about 800 sorties in the second month and 2,000 in the third](https://www.mannerheim.fi/13_erity/ilmasota.htm). Blenheims flew 423 missions and Fokker C.X 587, and a Blenheim "could carry only five bombs, or half of the normal bomb load", writes Carl-Fredrik Geust.
- **Soviet flights:** 84,000 sorties, 44,000 of them by bombers, with 26,000 tons of bombs, on 39 days with flying weather.
- **Soviet losses:** [540 aircraft, 269 of them in fights](https://uchzap.petrsu.ru/).
- **Finnish guns:** [474 shots of 20 mm](https://www.jaegerplatoon.net/AA_GUNS1.htm) and [392 of 40 mm](https://www.jaegerplatoon.net/AA_GUNS2.htm) for each aircraft. The places of the 40 mm guns follow [this list](https://www.geocities.ws/finnmilpge/fmp_faf_it39_40.html).

## Worked out from them

- **Flying weather:** the Soviets flew on 39 of the 105 days, and with the limits above the game has flying weather in about 38% of its daylight.
- **Sorties on a day with flying weather** over the Isthmus: 63% of all of them, divided by those days. For the Soviets, 425 bombers at first and 1,060 in March. For the Finns, 42 fighters, 110 from 30 January on, 8 bombers and 8 aircraft for reconnaissance. Each hour of bad weather keeps its share of the Soviet bombers at home.
- **Bombs of a Soviet bomber:** 590 kg, from the tons and the sorties.
- **Fights:** one Soviet aircraft for every 23 fighters who meet them, and one Finnish one for every 122 aircraft.
- **Shells a day for each gun:** 13 of 20 mm and 17 of 40 mm, from the aircraft that they shot down and the shots that each took.
- **Losses:** a side that loses more than the real one has fewer flights from then on.

## Chosen by Claude

Andrew hasn't confirmed these.

- The limits for clouds and for how far one sees. Only the cold is from a source, which says that [flights stopped at -40 to -42 °C](https://uchzap.petrsu.ru/).
- The same 63% for the Finns as for the Soviets
- How many aircraft fly together, how fast and how high, and that Soviet bombers fly in nines
- Bombs of 100 kg that fall up to 300 m from the place
- 2 guns at each place, and the chance of a 40 mm gun for the Soviet ones
- No heavy 76 mm guns, because no source says how many shots they needed
- The rule for Standing
- That two in five Soviet flights go for the line, and that they fly four times as often where the main attack is as where nobody attacks
- When an AI general asks: for bombers once it knows of 150 Soviets in one place, at least 800 m from its own men
