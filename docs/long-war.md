# The long war

What changes on the whole border from day to day, in step 6 of [the full Winter War](winter-war-plan.md#6-the-war-on-the-isthmus). All dates, names and numbers are in `crates/simulation/sectors/long_war.json`, and the divisions that come later are in `isthmus.json` and `border.json`. [Sectors side by side](sectors.md) has the rules for the front itself.

None of this counts in the battle for Summa, where the checks play every Post. It keeps the rules of the pilot.

## New men

Each midnight, a side gets as many men as it really got on average, and never more than it lacks. They wait at the station of their division, and trucks bring them to their companies.

| Side | From | Men a day | Where it comes from |
| --- | --- | --- | --- |
| Finns | 30 November | 445 | About 10,000 trained men waited in the replacement battalions of the Isthmus. They were [used up by 15 January](https://www.doria.fi/bitstream/handle/10024/74421/SM369.pdf). |
| Finns | 16 January | 243 | The 2,800 men who were ordered to the Isthmus in January |
| Finns | 1 February | 463 | About 14,000 men in February and March |
| 7th Army | 17 December | 1,261 | Worked out, see below |
| 13th Army | 26 December | 722 | Worked out, see below |
| 8th Army | 17 December | 770 | Worked out, see below |
| 9th Army | 17 December | 470 | The real number |
| 14th Army | 17 December | 285 | Worked out, see below |
| 15th Army | 12 February | 590 | Worked out, see below |

- **The Finnish numbers are worked out** from those of the Isthmus: the divisions in the north get as many for each battalion.
- **The Soviet numbers are worked out.** The 9th Army got 40,847 men from 17 December to 13 March, which is 0.5% of its average strength a day. The game gives every other army the same share of its own. The 7th and the 13th Army had [on average](https://statehistory.ru/books/pod-red--G-F--Krivosheeva_Rossiya-i-SSSR-v-voynakh-XX-veka--Statisticheskoe-issledovanie/25) 254,290 and 145,640 men.
- **Who gets them:** each division by how many men it lacks. One that fills up behind the front counts three times. A Division General who is out of favour gets none.
- **After 13 March 1940** they keep coming at the last rate.
- **A company that has nobody left** gets no new men. It is gone.

## New divisions

| Division | From | Where |
| --- | --- | --- |
| 6th, later the 3rd | 19 December | Viipuri |
| 21st | 19 January | Kuparsaari |
| 23rd | 7 February | Tammisuo station |

Those who come to the north are on [the page of the border](border.md#who-is-there).

- **On the date,** the division comes with its general, its companies, its trucks and a day's supplies. The player can go over to it like to any other.
- **If the enemy holds the place,** or stands within 2 km of it, the division arrives at the nearest town, station or camp where the Finns have troops. If there is none, it waits for the next midnight.
- **Soviet divisions** come on their real dates at the Finnish division that they really fought, 18 of them from 13 December to 1 February. If the Finns hold the stations there, they come at the nearest division where the Soviets still have one. If the Finns hold them all, they come over the border.
- **Finnish tanks:** 13 come to Honkaniemi station on 25 February, for the general of the 5th Division.
- **New names:** on 1 January 1940 the 6th, 10th and 11th Divisions become the 3rd, 7th and 2nd, and their regiments get new numbers.

## Who commands

- **Real dates:** generals of divisions, corps and armies change on both sides when they really did. I Corps forms on 19 February under Taavetti Laatikainen, and gets the 1st Division that day and the 2nd on 25 February.
- **A player in that Post** stays in it, as the new general, with that man's Skill and with the Standing, Trust and Fear of someone new.
- **If a general is removed early,** the next real one comes early. After the last one comes whoever was next in the chain of command, and then an invented officer with a Skill of 25%.

## Broken divisions

- **Broken:** fewer than half of the men are left in the companies that it still has. From then on its general can ask to be pulled out. An AI general does so in the morning.
- **Who relieves it:** the nearest division within 60 km that has no enemies and at least 75% of its men. If several are broken, the weakest comes first.
- **The exchange:** the broken division stays until most companies of the other one are at its line, for up to four days. Then it goes to the nearest Finnish station at least 8 km behind the line, and fills up there. Nobody walks further than 60 km to rest: without such a station, the division stays at the front.
- **Back:** once it has 75% of its men again, it goes back to its line, and the other one is free.

## What men make of the ground

- **Trenches:** men who stay in one place have holes after two hours and a trench after three days, on both sides. The trench stays for whoever comes there later.
- **Bunkers:** a Division General can have a concrete bunker built in a trench where one is missing. It takes 146 days, because Finland built [two or three a year](https://en.wikipedia.org/wiki/Mannerheim_Line). Work goes on only while a platoon is within 500 m and nobody fights there.
- **Fire:** houses burn in squares of 48 m. Each square under a shelling catches fire with a chance of 40%, and burns for three hours.
- **Burning a village:** a Division General can order it. A platoon within 800 m lights every house within 400 m of the place. An AI general orders it for the villages that it leaves to the enemy when it goes back to another line.
- **What is left** gives no cover. In first person the houses burn and then stand as ruins. Burnt houses give [no warmth](weather.md#what-it-does) either.

## Supplies

- **By train:** what each division really got comes [by train](logistics.md#trains-to-the-front) to the nearest station that its side holds and that trains get to, whichever division's ground that is in. The Staff changes to another one if it is more than 3 km closer, or once the railway has been cut for a day.
- **Trucks** drive to the new station once their old depot has nothing that anyone needs.
- **Stations that were taken from the enemy** don't count.

## Coastal forts

| Fort | Where | Guns | Reach | Shells |
| --- | --- | --- | --- | --- |
| Saarenpää | Koivisto | [Six of 254 mm](https://www.jaegerplatoon.net/COASTAL_ARTILLERY3.htm) | 27.5 km | 815 |
| Kaarnajoki | Ladoga | [Four of 152 mm](https://www.tracesofwar.com/sights/24741/Coastal-Battery-Kaarnajoki.htm) | 20 km | 4,000 |

- **Any Division General** whose front a fort reaches can ask it for fire. It fires one mission at a time, for whoever it can help first, and nobody brings it more shells.
- **They reach no further than the table says,** also when observers move the shells onto the enemy. The map shows the circle while the player picks a place.
- **Saarenpää fights [Soviet battleships](battleships.md)** until the sea freezes, and keeps shells for them.
- **They can't be moved.** A fort that the Soviets take is silent for good.

## On the general's map

- Trenches that the Finns have dug, burning and burnt squares, villages that are to be burnt, bunkers with how much of them is done, and forts with their shells. The trenches of the Soviets aren't there, because Headquarters doesn't know them.
- When someone new commands the player's division or stands above them, or a division comes to the front, the player is told.

## Chosen by Claude

Andrew hasn't confirmed these yet: three days for a trench, 50% and 75% for broken divisions, 60 km and four days for a relief, 8 km behind the line, three times the new men, everything about how fire spreads, 3 km for another station, 25% for invented officers, 35 tanks with each Soviet division, and the 4,000 shells of Kaarnajoki.
