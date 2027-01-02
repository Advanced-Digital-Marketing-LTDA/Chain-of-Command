# The air

Aircraft and anti-aircraft guns over the whole border, step 10 of [the full Winter War](winter-war-plan.md#10-the-air). All numbers are in `crates/simulation/sectors/air.json`.

The battle for Summa, where the checks play every Post, has no aircraft. It keeps the rules of the pilot.

## Who decides

Andrew's decisions of 1 January 2027:

- **Aircraft are counted.** Each corps has its own, and whoever is shot down is gone. Every screen that sends aircraft shows how many are left.
- **The Corps General decides** where all of them go. A Division General asks the corps for close air support, to hit troops near the front, and can ask for each kind once a day. A request that nobody could fly, because of the weather or because all were in the air, doesn't count.
- **The corps goes for targets behind the front:** supply points, stations and railways. It sees every enemy aircraft in the air, so that it can send its fighters there. Of the enemy on the ground it sees only [what was reported](air-and-reconnaissance.md#enemies-on-every-map), as divisions in an area and never as exact units.
- **The answer comes within 15 minutes.** The AI answers within one. A player who commands the corps hears of every request, and time slows down for it. Without an answer in 15 minutes the division gets none.
- **The General of the Army** decides about no aircraft. While the player has the army, the AI sends those of every corps and of the reserve. The General sees all of them on the map, and in an Air tab how many each corps has left and what they do. So does a Division General for their own corps.
- **"Automate air missions"** (U) leaves only the aircraft to the Staffs, whoever else is manual. Those of the divisions ask, and that of the corps answers and sends. It counts on every Post until the player turns it off.

## The Air Missions

| Air Mission | Key for the corps | For the division | Usually | What they do |
| --- | --- | --- | --- | --- |
| Interdiction | T | | 3 bombers | Bomb a depot, a railway or houses behind the front. Their bombs fall within 100 m of a depot or a railway, or all over a village. |
| Airfield attack | F | | 3 bombers | Bomb the aircraft, the fuel and bombs, and the runway of a Soviet airfield. Every one of them is on the map. |
| Close air support | G | T | 3 bombers | Bomb troops. The bombs fall up to 300 m from the place. |
| Fighter patrol | V | V | 4 fighters | Circle over the place for about 40 minutes and attack Soviet aircraft within 5 km |
| Interception | I | | 4 fighters | Wait on the ground for 12 hours, and [meet Soviet bombers](#interceptions) that go to a place within 30 km |
| Reconnaissance | L | L | 1 aircraft | Circles twice and reports whom it sees |
| [Supply drop](cut-off-supply.md#supply-from-the-air) | S | S | 1 transport | Drops supplies to men who are cut off. Only a side that has transports is offered it, so the Finns are not |

Each Finnish bomber drops 5 bombs of 100 kg.

**The Corps General plans each of them** in the Air tab, after a click on the map:

- **How many go,** from one to all that are free then. A corps can send every bomber at once, even more than it usually flies in a day. What is too much is missing on the next days.
- **An escort** of fighters for bombers. Soviet fighters fight the escort first. Without one, one bomber in ten is lost for each Soviet fighter that gets through.
- **When:** now, or at a day and time up to 30 days ahead. "Next good weather" picks the next good hours in the forecast. Whoever is planned is set aside and can't go elsewhere at that hour. The plan can be called off until they set out.
- **If the weather is bad then:** keep waiting and look again each day at that time, call it off, or fly anyway.
- **Depot or town:** where both are in one place, the bombers go for the one that the player picks.
- **The screen tells what to expect** before anyone goes: when they arrive, the forecast, the chance to hit with its reasons, how many bombs should land where they are aimed, and how much of a depot, a town or an airfield they destroy.

**Rules**

- **Damage follows from the bombs that hit.** Each one destroys the goods within 15 m of it and sets houses within 30 m on fire, and bombs on what is destroyed already add nothing. Once 90% is gone, the target is leveled and nothing useful is left.
- **At an airfield** the bombs fall up to 300 m from the middle, where the aircraft and ten stores of fuel and bombs stand. Each bomb that gets through counts for itself: on a clear day, 15 bombers destroy about 17% of both and put 8 craters in the runway, and 37 destroy about 37%. [One crater closes it](repairs.md#guns-at-airfields).
- **Good weather to fly** is light, with no more than half of the sky under clouds, a sight of at least 3 km, no storm, and no less than -40 °C.
- **Darkness halves the chance to hit or to find anyone.** Clouds, fog and snowfall take up to half too, and both multiply. Anti-aircraft guns and fighters see as badly.
- **Nobody flies** in a storm or below -40 °C, whatever they were told. That goes for both sides, as the [weather](weather.md) does.
- **Good to fly:** the Air tab says whether it is good to fly now and until when, or when it should be in the next three days. With "Tell me when it is good to fly", the Corps General gets a message once a day at most.
- **A Division General** asks for close air support, a fighter patrol or reconnaissance with the usual number, and chooses whether they wait for good weather. The Corps General sends them as asked, plans them anew, or refuses.
- **The answer** is when they will be there, or why nobody comes: bad weather, no aircraft left, all in the air, all of them have flown today, the last ones are kept for others, all are moving to another airfield, theirs is closed or has no fuel and bombs, or the Corps General said no.
- **Standing:** if the AI decides, a general with 50 or more gets aircraft as long as any are left. Below that, some are kept for the others, and with a Standing of 0 only the first of the day are granted.
- **The AI's Corps General** sends a fighter patrol to where bombs fell in the last hour, as long as half of the day's flights are left for the divisions, and keeps other fighters on the ground to guard its supplies. From the middle of the day on, bombers that no division has asked for go for a supply point of the Soviets, with half of the free fighters as an escort. The AI of both sides flies by day and in good weather.
- **They start** from the airfield [where they stand](#where-aircraft-stand), and come back to it. If a corps has some at several airfields, they go from the one that can send the most of those who are wanted, and of those the closest. Airfields have [guns, and can be bombed](repairs.md#guns-at-airfields). The Finns have Suur-Merijoki, Immola, Ruokolahti, [Värtsilä](https://www.geocities.ws/finnmilpge/fmp_faf_lelv16.html) and [Rovaniemi](https://www.geocities.ws/finnmilpge/fmp_faf_f19.html), and the Soviets Levashovo, [Besovets and Murmashi](https://slon-76.livejournal.com/5822.html), and [Ukhta](https://slon-76.livejournal.com/11424.html).
- **Every aircraft takes fuel and bombs** from its airfield, escorts too. If there is less than they need, fewer go, and bombers come first.
- **On the map,** a mission on its way has an orange ring with the time of arrival.
- **The player's men hear and see them,** from above and in first person, and see the bombs fall.

## Reports

When a flight has landed, its crews tell what they did. The report stays in the Air tab for a day, for the Corps General, the Division General and the General of the Army.

- **Bombers:** how many Soviets were hit, how much of their supplies was destroyed and how many trucks or columns of sleds, where a railway was cut, how many aircraft were destroyed on the ground, the craters in a runway, and whether houses burn. Hits on Finns are told too, and so is that the bombs hit nothing.
- **Fighters:** whether they met Soviet aircraft, and how many they shot down
- **Everyone:** how many Soviets they saw, in how many places, and how many of them were shot down. If nobody came back, nobody knows what they did.

Over a group of men in the open they hit 10 to 30, and over dug-in ones about 3.

## What aircraft do

- **Bombs** hit everyone who is there, on both sides, like shells of the same weight. They set fire to houses.
- **Bombs cut a railway** if they land within 5 m of it. [Repair crews](logistics.md) need 3 hours, as for shells.
- **Spotting:** enemies under an aircraft come on the map of the corps at once and on the Situation Map for an hour, like those whom other Finns have seen. Own platoons are marked where they are. Men in woods are harder to see than those in the open.
- **The Soviets** spread their flights over the daylight and fly most where their army attacks. Two in five go for Finns whom they know of in the line, in nines. The others go for stations and towns that Finnish supplies come through, with one to three nines at once. Their fighters patrol first where bombs fell in the last hours. Their crews tell the Soviet commander whom they saw.
- **Fights:** a Finnish flight that meets a Soviet one fights once. Only fighters shoot anyone down. An escort fights before the bombers do.

## Anti-aircraft guns

Only a Corps General [moves them](repairs.md#guns-at-airfields). They stop firing once the Soviets hold the place.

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

## The Finnish aircraft

Andrew asked for the real types on 2 January 2027. Every aircraft has one. The Air tab names how many of each type a corps has left, which ones fly each Air Mission, and what is still to come from abroad. Reports name the types that flew.

| Type | Kind | 30 November | From abroad during the War |
| --- | --- | --- | --- |
| Fokker D.XXI | Fighter | 41 | |
| Bristol Bulldog | Fighter | 15 | |
| Gloster Gladiator | Fighter | | 30 from Britain: 10 each on 18 January, 2 and 16 February |
| Morane-Saulnier MS.406 | Fighter | | 30 from France: 2 on 4 February, 14 each on 16 and 29 February |
| Fiat G.50 | Fighter | | 23 from Italy: 1 each on 18 December and 2 January, 7 on 11 February, 6 on 25 February, 8 on 8 March. 9 more on 23 March, if the War lasts that long |
| Hawker Hurricane | Fighter | | 10 from Britain on 10 March |
| Bristol Blenheim I | Bomber | 18 | 12 from Britain on 26 February |
| Bristol Blenheim IV | Bomber | | 10 from Britain on 21 January |
| Fokker C.V and C.X | Reconnaissance | 65 | |

- **The numbers at the start** are [41 Fokker D.XXI, 15 Bulldogs, 18 Blenheims and 65 older Fokkers](https://en.wikipedia.org/wiki/Aerial_warfare_in_the_Winter_War). The 18 Blenheims were [bought from Britain](https://www.oocities.org/finnmilpge/fmp_faf_bombers.html). Those built under license in Finland were only finished in the Continuation War.
- **The days of the arrivals** come from [the list of fighters](https://www.oocities.org/finnmilpge/fmp_faf_fighters.html) and [the list of bombers](https://www.oocities.org/finnmilpge/fmp_faf_bombers.html). The Gladiators came between 18 January and 16 February, the Moranes between 4 and 29 February, the Hurricanes between 7 and 10 March, and 13 Fiats in February and 17 in March.
- **Left out, because they flew no Air Missions in the War:** the Brewsters, of which [six were in Finland by 13 March](https://www.oocities.org/finnmilpge/fmp_faf_fighters.html), the Lysanders, which came in [March and April](https://www.oocities.org/finnmilpge/fmp_faf_searecon.html), the Gauntlets, which were [trainers](https://www.oocities.org/finnmilpge/fmp_faf_trainers.html), and the Caudrons, which came in [May](https://www.oocities.org/finnmilpge/fmp_faf_fighters.html).
- **Not in the game yet:** the Ripons, and the Gladiators and Harts of the Swedish volunteers.

**How each fighter fights** follows from [how its squadron did](https://www.oocities.org/finnmilpge/fmp_faf_statistics39_40.html). All Finnish fighters together flew 3,846 sorties, shot down 170 aircraft and lost 23.

| Type | Sorties | Shot down | Lost in fights | Shoots down | Is shot down |
| --- | --- | --- | --- | --- | --- |
| Fokker D.XXI | 2,388 | 122 | 10 | 1.16 times as often as all | 0.70 times |
| Bristol Bulldog | 1,170 | 34 | 12 | 0.66 times | 1.72 times |
| Gloster Gladiator | [600](http://surfcity.kund.dalnet.se/gladiator_finland.htm) | 34 | 11 | 1.28 times | 3.07 times |
| Morane-Saulnier MS.406 | 288 | 14 | 1 | 1.10 times | 0.58 times |
| Fiat G.50 | 215 | [11](https://warfarehistorynetwork.com/article/david-vs-goliath/) | 1 | 1.16 times | 0.78 times |

- **The Bulldog** has the numbers of its whole squadron, which flew Gladiators and Fiats later. The Hurricane fights like all fighters together.
- **Not every aircraft can fly.** [10 of the 15 Bulldogs were in working order, and most Fiats were grounded](https://www.oocities.org/finnmilpge/fmp_faf_fighters.html) with technical problems. So two in three Bulldogs and two in five Fiats add to the flights of a day.
- **Who goes** is drawn from those who stand at the airfield. Types of which more can fly go more often.
- **If a bomb destroys an aircraft that waits for its takeoff,** one of another type takes its place, if the corps has one there.

**Flights a day for each aircraft that can fly:** 2 for fighters, 0.55 for bombers and 0.21 for reconnaissance. They are set so that the Finns fly about as often as the real ones did: about 100 fighters a day at first and 150 later, with 10 bombers and 14 aircraft for reconnaissance.

## Where aircraft stand

Andrew asked for this on 2 January 2027: aircraft move from one airfield to another in a realistic time, so that fighters wait where they are needed.

- **Every aircraft has an airfield.** At first it is the one closest to the corps. New ones join the others of their division.
- **The Corps General moves them** in the Air tab, under "Where they stand": the fighters, bombers or reconnaissance aircraft that came with one division, to any Finnish airfield that can be used.
- **How long it takes:** the ground crew loads its trucks for 2 hours, drives at 30 km/h on a road that is 1.3 times as long as the straight way, and unloads for 2 hours. From Immola to Suur-Merijoki that is about 6.5 hours. The list names the time before the choice is made.
- **They can't fly until then.** The aircraft fly over after the loading, as soon as the weather lets them, both airfields are without craters, and everyone is back.
- **If their airfield is closed when they come back,** they land at the closest open one and stand there, where a raid can hit them. They can't be sent from there, and fly back once theirs is open and the weather lets them.
- **They leave by themselves** once the enemy is within 5 km.
- **The AI's Corps General** moves aircraft to an airfield that is at least 30 km closer to their division than theirs, or if theirs has no ice any more.
- **Real squadrons moved often.** In the War, the flights of the fighter squadron LeLv 24 [changed airfields every few days](https://www.oocities.org/finnmilpge/fmp_faf_lelv24.html).

## Interceptions

- **The player marks a place,** and the fighters wait at their airfield. They go for every Soviet bomber whose target is within 30 km of it.
- **They are there a minute before the bombers.** Fighters fly 110 m/s and bombers 90 m/s, and the fighters leave 3 minutes after they have heard of them at the earliest. If that is too late, they stay on the ground.
- **The map shows where they are in time.** A line around each airfield with fighters holds every place that they reach before bombers from the closest open Soviet airfield. The planner names both times.
- **To guard more,** the general moves the fighters closer, or closes the Soviet airfield with bombs.

## Chosen by Claude

Andrew hasn't confirmed these.

- The limits for clouds and for how far one sees. Only the cold is from a source, which says that [flights stopped at -40 to -42 °C](https://uchzap.petrsu.ru/).
- That the Finns have five airfields and the Soviets four
- How many aircraft fly together, how fast and how high, and that Soviet bombers fly in nines
- Bombs of 100 kg that fall up to 300 m from the place, or 100 m for Finnish crews who aim at a depot or a railway
- That a bomb destroys goods within 15 m and houses within 30 m, and that a target counts as leveled at 90%
- That aircraft and stores at an airfield stand within 300 m of its middle
- That one bomber in ten is lost for each fighter that gets through
- That fighters wait on the ground for 12 hours, take off after 3 minutes, are there a minute before the bombers, and guard 30 km around
- How long aircraft need to move, and when the AI moves them. No source says how long a squadron took
- That a corps can send more than it usually flies in a day, and flies less on the next days for it
- That the AI flies by day and in good weather only
- That an Air Mission is called off in bad weather unless the player chooses something else, and that the message about good weather comes once a day
- That a division only chooses whether its aircraft wait for good weather, and the corps everything else
- That Soviet fighters patrol in fours
- 2 guns at each place, and the chance of a 40 mm gun for the Soviet ones
- No heavy 76 mm guns, because no source says how many shots they needed
- The rule for Standing, and that it counts only with a corps of the AI
- That new aircraft go to whichever division has the fewest for its companies, so that the Isthmus gets about two thirds of them, and that the 1st Division, which is straight under the army, has some of its own until a corps gets it
- That a division takes its aircraft along when it goes to another corps, except for those in the air, and that those of a division that is wiped out stay with its corps
- That a request that nobody could fly doesn't count, and that a player's silence means no
- When the AI's Corps General sends aircraft on its own
- How close a bomb has to land to cut a railway or destroy supplies
- On which days between the first and the last the aircraft from abroad come, and that two in five Fiats can fly
- That the Fiats flew 215 sorties, which is as many for each aircraft they shot down as the Fokker D.XXI
- That all types of one kind fly as fast, carry as many bombs and see as much
- That two in five Soviet flights go for the line, and that they fly four times as often where the main attack is as where nobody attacks
- That the crews' reports of hits are exact, that the numbers of those they saw are estimates, and that a report comes when they land and doesn't slow time
- When an AI general asks: for bombers once it knows of 150 Soviets in one place, at least 800 m from its own men
