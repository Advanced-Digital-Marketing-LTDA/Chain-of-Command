# Cut-off Supply, and Supply from the air

**Plan only.** Andrew asked for both on 1 January 2027: the first for the next phase, which is [phase 3](command-levels.md#when-each-level-comes), and the second for a later one. Tasks: COC-121 for cut-off Supply and COC-122 for drops from the air. Words in capitals are in the [glossary](../CONTEXT.md).

[Logistics](logistics.md) has what is built.

## No Supply past enemy lines

Trains, trucks and sleds never cross enemy lines. The second the enemy takes a strategic point between units and their nearest supply point, those units are cut off from it.

### What the game does today

| | It already stops | It still gets through |
| --- | --- | --- |
| Trains, and lorries beyond the last station | They only use stations that their side holds. Without a way through such stations, none come | Nothing checks whether the enemy holds the ground between two stations |
| Trucks | They keep 300 m away from enemies that the Staff knows of, and from their own side's places that the enemy has taken. A unit without such a way is cut off | They drive around a taken place, across country if they have to, so the units behind it still get Supply. They don't keep away from places that were the enemy's from the start |
| Trucks on their way | Enemies within 250 m can stop them | They don't look for another way when a place ahead of them falls |
| The choice of a station | It has to be held, and trains have to get there | The closest one is chosen, even if the enemy is between it and the division |

In the battle for Summa, goods also come to a depot each midnight as long as it is held, even if the enemy is all around it.

### The rules

- **A strategic point that the enemy holds closes what runs past it:** every road and railway within 1,500 m, and the ground beside them. Nobody drives around it across country.
- **At once.** It counts from the moment the point changes hands, and not from the next time the Staff looks.
- **The same for everything that moves Supply:** trains, trucks, sleds, and the new men who ride with them.
- **Another supply point** takes over only if the way from it is open all along. It is chosen by its way to the units, and not by distance alone. If there is none, the units are cut off.
- **Whoever is already on the way** stops before the closed stretch, and turns back or takes an open way. Those who are right there when the point falls can be lost, as today.
- **Attackers keep their Supply.** The place that they attack lies ahead of them, and only what lies behind them can cut them off.
- **It opens again** once the point is retaken. Blown-up tracks still have to be [repaired](logistics.md#trains-to-the-front) first.
- **Cut-off units live on what they have,** and then run short as [today](logistics.md#what-the-pilot-uses): they fire less, go hungry and lose Morale.
- **The general sees it:** the map marks the units that are cut off and the point that did it. The news is a Report, like every other.
- **Raids stay as they are.** A Patrol holds no strategic point. It can still blow up a track or stop a truck, which is a loss and not a closed way.
- **Both sides** follow the same rules, and the AI goes for points that cut the enemy off and retakes those that cut off its own men.

### Steps

Each is a pull request of its own.

1. One check says whether a way is open, and trains, trucks and sleds all use it.
2. Trucks and sleds on the way turn back when a point falls, and the station is chosen by its open way.
3. The map and the Supply Report show who is cut off, and by which point.
4. The AI of both sides picks targets by what they cut off.

**Done when:** taking the last open strategic point behind a unit stops everything that goes to it at once, retaking the point opens the way again, and no train, truck or sled ever drives past a place that the enemy holds.

## Supply from the air

A general has Supply dropped to units that are cut off. It is a mechanic for every Theater, and each side starts a War with its own number of supply aircraft, which can be 0.

### What really happened in the Winter War

The Soviets did it. They had no aircraft only for this, and used bombers.

- **Kuhmo:** the surrounded 54th Division got its Supply [only by air for 45 days](http://airpages.ru/ru/tb3bp.shtml), from TB-3 and SB bombers. It [held out until the peace](https://en.wikipedia.org/wiki/Battle_of_Kuhmo), and built an airfield on a frozen lake.
- **Ladoga Karelia:** the 168th Division was [supplied by air and held out](https://www.rkka.ru/oper/finn/okrujenye.htm) until the end of the war.
- **Lemetti:** it failed for the 18th Division and the 34th Tank Brigade. They reported on 19 February that the R-5 aircraft had [dropped everything to the enemy](https://www.rkka.ru/oper/finn/okrujenye.htm) that day, and a garrison nearby was dying of hunger.
- **How:** food, cartridges and clothes fell [without parachutes from 50 to 400 m](http://airpages.ru/ru/tb3bp.shtml). Shells, radios and batteries had parachutes, and fuel fell in tanks or barrels.
- **The price:** [three TB-3 were shot down](http://airpages.ru/ru/tb3bp.shtml) on these flights, by ordinary machine guns and rifles. Supply flights cost more TB-3 than anything else did.
- **The Finns' answer:** their guns kept the aircraft high, so loads [drifted over to them](https://seura.fi/ilmiot/historia/kuoleman-divisioona/). They also copied the Soviets' signal, a cross in the snow with fires at its ends, and the aircraft dropped boxes and sacks to them.

**The Finns:** none of the sources found shows a Finnish supply drop in this war. They had [five Junkers](https://www.oocities.org/finnmilpge/fmp_faf_searecon.html) for liaison and transport. Aircraft of this type [supplied patrols behind the enemy's lines](https://en.wikipedia.org/wiki/Junkers_W_34) only in the next war, from 1941.

### The numbers in each War

| | Supply aircraft |
| --- | --- |
| Soviets, Winter War | The TB-3, SB and R-5 that were really there. Whichever carries Supply doesn't bomb that day |
| Finns, Winter War | 0 |
| Other Theaters | What each side really had |

### The rules

- **It is a kind of [Air Mission](air-and-reconnaissance.md#kinds-of-air-mission).** The Corps General sends it, and a Division General can ask for it. The AI does the same.
- **Nothing appears from nowhere.** The load leaves a depot near the airfield and stays in [the books](logistics.md#trains-to-the-front) as delivered, lost or in enemy hands.
- **An aircraft carries little.** A drop keeps a surrounded unit alive for a while, and never replaces a road.
- **Low or high:** a low drop lands close but is easy to shoot at. A high one is safer and drifts.
- **Loads can miss.** What falls outside the unit's ground goes to whoever gets there first, by the rules for [captured supplies](phase-5.md#captured-supplies).
- **The smaller the surrounded ground, the more is lost.**
- **Signals:** the men on the ground mark the place, and the enemy can set out a false mark.
- **Weather and darkness** ground these flights like [all others](air.md).
- **Landing:** a surrounded unit with enough open ground or thick ice can clear an airfield. Aircraft then land, bring more and take wounded men out.
- **With 0 supply aircraft,** nobody can ask for a drop, and the screen doesn't offer one.

### Steps

Each is a pull request of its own.

1. Each side has a number of supply aircraft in the file of its War, and a load goes from a depot to a unit by air.
2. Drift, lost loads, loads for the enemy and fire from the ground.
3. Generals order and ask for drops, the AI too, and they are on the map.
4. Signals, false marks and airfields on ice.

**Done when:** a surrounded unit lives on what is dropped to it, loads can miss and fall to the enemy, and a side with 0 supply aircraft never gets a drop.

It needs surrounded units, which come with [the rest of the border](winter-war-plan.md#11-the-rest-of-the-border-and-the-way-to-helsinki) in phase 2, and it belongs with [the motti](phase-5.md#motti-and-the-wars-other-tactics) in phase 5.

## Still to be found

- How many Soviet aircraft flew Supply on each day, and how many tons they dropped
- What one TB-3, SB or R-5 carried on such a flight
- How much of it reached the men it was for

## Chosen by Claude

Andrew hasn't confirmed these.

- That a point closes what is within 1,500 m. That is as far as holding a crossroads speeds up its roads today
- That another supply point can take over if its way is open
- That attackers aren't cut off by the place they attack
- That drops come in phase 5, with the motti
- That bombers which carry Supply don't bomb that day
- Who sends drops, and false marks and airfields on ice as a part of it
