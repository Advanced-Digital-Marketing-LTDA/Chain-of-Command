# The air

Aircraft and anti-aircraft guns over the whole border, step 10 of [the full Winter War](winter-war-plan.md#10-the-air). All numbers are in `crates/simulation/sectors/air.json`.

The battle for Summa, where the checks play every Post, has no aircraft. It keeps the rules of the pilot.

## Who decides

Andrew's decisions of 1 January 2027:

- **Aircraft are counted.** Each corps has its own, and whoever is shot down is gone. Every screen that sends aircraft shows how many are left.
- **The Corps General decides** where all of them go. A Division General asks the corps for close air support, to hit troops near the front, and can ask for each kind once a day. A request that nobody could fly, because of the dark, the weather or because all were in the air, doesn't count.
- **The corps goes for targets behind the front:** supply points, stations and railways. It sees every enemy aircraft in the air, so that it can send its fighters there. Of the enemy on the ground it sees only [what was reported](air-and-reconnaissance.md#enemies-on-every-map), as divisions in an area and never as exact units.
- **The answer comes within 15 minutes.** The AI answers within one. A player who commands the corps hears of every request, and time slows down for it. Without an answer in 15 minutes the division gets none.
- **The General of the Army** decides about no aircraft. While the player has the army, the AI sends those of every corps and of the reserve. The General sees all of them on the map, and in an Air tab how many each corps has left and what they do. So does a Division General for their own corps.
- **"Automate air missions"** (U) leaves only the aircraft to the Staffs, whoever else is manual. Those of the divisions ask, and that of the corps answers and sends. It counts on every Post until the player turns it off.

## The Air Missions

| Air Mission | Key | Who comes | What they do |
| --- | --- | --- | --- |
| Bombers | T | 3 aircraft | Drop 5 bombs of 100 kg each, up to 300 m from the place |
| Fighters | V | 4 aircraft | Circle over the place for about 40 minutes and attack Soviet aircraft within 5 km |
| Reconnaissance | L | 1 aircraft | Circles twice and reports whom it sees |

- **The answer** is when they will be there, or why nobody comes: darkness, bad weather, no aircraft left, all in the air, all of them have flown today, the last ones are kept for others, or the Corps General said no.
- **The corps screen** has an Air tab with the requests, every Air Mission underway, and how many aircraft are left, in the air, lost, and able to fly today. T, V and L send them. A click close to a Strategic Point or a railway means that target.
- **[Weather](weather.md)** grounds both sides alike. Nobody flies to a place where clouds cover more than half of the sky, where one sees less than 3 km, in a storm, or below -40 °C.
- **Standing:** if the AI decides, a general with 50 or more gets aircraft as long as any are left. Below that, some are kept for the others, and with a Standing of 0 only the first of the day are granted.
- **The AI's Corps General** sends fighters to where bombs fell in the last hour, as long as half of the day's flights are left for the divisions. From the middle of the day on, bombers that no division has asked for go for a supply point of the Soviets.
- **They start** from the airfield closest to the target. The Finns have Suur-Merijoki, [Värtsilä](https://www.geocities.ws/finnmilpge/fmp_faf_lelv16.html) and [Rovaniemi](https://www.geocities.ws/finnmilpge/fmp_faf_f19.html), and the Soviets Levashovo, [Besovets and Murmashi](https://slon-76.livejournal.com/5822.html), and [Ukhta](https://slon-76.livejournal.com/11424.html).
- **On the map,** a mission on its way has an orange ring with the time of arrival.
- **The player's men hear and see them,** from above and in first person, and see the bombs fall.

## Reports

When a flight has landed, its crews tell what they did. The report stays in the Air tab for a day, for the Corps General, the Division General and the General of the Army.

- **Bombers:** how many Soviets were hit, how much of their supplies was destroyed and how many trucks or columns of sleds, where a railway was cut, and whether houses burn. Hits on Finns are told too, and so is that the bombs hit nothing.
- **Fighters:** whether they met Soviet aircraft, and how many they shot down
- **Everyone:** how many Soviets they saw, in how many places, and how many of them were shot down. If nobody came back, nobody knows what they did.

Three bombers that hit a supply depot destroy about 4% of what lies there, one to three tons in the first days. Over a group of men in the open they hit 10 to 30, and over dug-in ones about 3.

## What aircraft do

- **Bombs** hit everyone who is there, on both sides, like shells of the same weight. They set fire to houses.
- **Bombs cut a railway** if they land within 5 m of it. [Repair crews](logistics.md) need 3 hours, as for shells.
- **Bombs destroy supplies.** Each one that falls around a depot destroys what lies within 15 m of it, with the goods spread over the 300 m that bombs reach.
- **Spotting:** enemies under an aircraft come on the map of the corps at once and on the Situation Map for an hour, like those whom other Finns have seen. Own platoons are marked where they are. Men in woods are harder to see than those in the open.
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
- **Sorties on a day with flying weather:** all of them, divided by those days. For the Soviets, 675 bombers at first and 1,680 in March. The number for the Finns follows from the aircraft that they have left. Each hour of bad weather keeps its share of the Soviet bombers at home.
- **Bombs of a Soviet bomber:** 590 kg, from the tons and the sorties.
- **Fights:** one Soviet aircraft for every 23 fighters who meet them, and one Finnish one for every 122 aircraft.
- **Shells a day for each gun:** 13 of 20 mm and 17 of 40 mm, from the aircraft that they shot down and the shots that each took.
- **Losses:** the Finns lose the aircraft themselves. Soviets who lose more than the real ones have fewer flights from then on.
- **Finnish aircraft,** all those in the country:

| Kind | 30 November | Later | Flights a day for each |
| --- | --- | --- | --- |
| Fighters | 40 | 2 on 2 January, 30 on 2 February, 13 on 11 February, 30 on 16 February | 2 |
| Bombers | 15 | 10 on 21 January, 12 on 26 February | 0.65 |
| Reconnaissance | 60 | None | 0.23 |

The country had [about 40 Fokker D.XXI, 15 Blenheims and 60 aircraft for reconnaissance](https://www.mannerheim.fi/13_erity/ilmasota.htm). [30 Gladiators, 30 Moranes and the Fiats](https://www.oocities.org/finnmilpge/fmp_faf_fighters.html) came during the War, and so did 22 Blenheims. The flights a day are set so that they fly about as often as the real ones did: 67 fighters a day at first and about 175 later, with 13 bombers and 13 aircraft for reconnaissance.

## Chosen by Claude

Andrew hasn't confirmed these.

- The limits for clouds and for how far one sees. Only the cold is from a source, which says that [flights stopped at -40 to -42 °C](https://uchzap.petrsu.ru/).
- That the Finns have three airfields and the Soviets four
- How many aircraft fly together, how fast and how high, and that Soviet bombers fly in nines
- Bombs of 100 kg that fall up to 300 m from the place
- 2 guns at each place, and the chance of a 40 mm gun for the Soviet ones
- No heavy 76 mm guns, because no source says how many shots they needed
- The rule for Standing, and that it counts only with a corps of the AI
- That new aircraft go to whichever division has the fewest for its companies, so that the Isthmus gets about two thirds of them, and that the 1st Division, which is straight under the army, has some of its own until a corps gets it
- That a division takes its aircraft along when it goes to another corps, except for those in the air, and that those of a division that is wiped out stay with its corps
- That a request that nobody could fly doesn't count, and that a player's silence means no
- When the AI's Corps General sends aircraft on its own
- How close a bomb has to land to cut a railway or destroy supplies
- The aircraft that were under repair count as the others do
- That two in five Soviet flights go for the line, and that they fly four times as often where the main attack is as where nobody attacks
- That the crews' reports of hits are exact, that the numbers of those they saw are estimates, and that a report comes when they land and doesn't slow time
- When an AI general asks: for bombers once it knows of 150 Soviets in one place, at least 800 m from its own men
