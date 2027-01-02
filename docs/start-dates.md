# Starting in any month of the war

**Plan only.** On 2 January 2027 Andrew asked to start a War in a month and year that the player chooses, because not everyone wants to repeat the beginning each time. It is phase 5.5, between [the Leader](leader.md) and [the war on the sea](war-on-the-sea.md), because it needs much research and tuning (COC-140). Terms are in the [glossary](../CONTEXT.md).

## How it plays

- **Before the War starts,** the player picks a year and a month. A small map shows the front of that day, with one or two sentences about what is going on.
- **Then they pick a Post** as today. Only units that were there on that day can be chosen, under the commanders of that day.
- **From then on** the War is as open as any other. Nothing that really happened later is certain.
- **The player's character** starts from zero, as today. Everyone else has the Skill and experience of the weeks that they have fought.

## The starts of the Winter War

Each one is the first day of its month at midnight, except for December, which is the real start of the war on 30 November.

| Where | 1 January 1940 | 1 February 1940 | 1 March 1940 |
| --- | --- | --- | --- |
| Isthmus | The Finns hold the main line. The Soviet attacks [ended on 27 December](https://talvisota.fi/api/wp/v2/pages/1642) | The same line, but [almost three times as many Soviet divisions](https://talvisota.fi/api/wp/v2/pages/1647). Their first attacks before the great one begin on this very day | The Finns have been [going back to the rear line since the evening of 27 February](https://talvisota.fi/api/wp/v2/pages/1651), and the 3rd Division defends Viipuri |
| Ladoga Karelia | The Finns have [cut the northern supply road](https://talvisota.fi/api/wp/v2/pages/1672) of the Soviets at Kitilä | The 168th Division is surrounded at Kitilä, and [several more groups](https://talvisota.fi/api/wp/v2/pages/1672) on the road to Lemetti | Lemetti [has fallen](https://talvisota.fi/api/wp/v2/pages/1277), and Kitilä holds out. A [great attack at Kollaa](https://talvisota.fi/api/wp/v2/pages/1279) begins the next day |
| Suomussalmi and Kuhmo | The 9th Division [attacks the 44th on the Raate road](https://talvisota.fi/api/wp/v2/pages/1292) from this day on | Suomussalmi is quiet. The 9th Division has [attacked at Kuhmo since 29 January](https://talvisota.fi/api/wp/v2/pages/1297) | The Soviet 54th Division is surrounded [in several groups at Kuhmo](https://talvisota.fi/api/wp/v2/pages/1297) |
| Salla | The front is [at Joutsijärvi](https://talvisota.fi/api/wp/v2/pages/1303) | The Soviets have gone back [to Märkäjärvi](https://talvisota.fi/api/wp/v2/pages/1303) | The same place, now held by [Swedish volunteers](https://talvisota.fi/api/wp/v2/pages/1303) |
| Petsamo | The front is [at the Kornettijoki](https://talvisota.fi/api/wp/v2/pages/1305) | The same | The Finns are [back at Nautsi](https://talvisota.fi/api/wp/v2/pages/1305) |

Larger Wars bring their own months, with research of their own: phase 7 for the war in the Soviet Union, and so on.

## How a later start is made

**From a file with the real situation,** one for each start, such as `1940-02.json`. It isn't made by letting the game play the weeks before, because the game's own War soon goes another way than the real one.

**What the game already knows for every date**

- Who commands, which divisions have arrived, their new names, and how many new men come each day: [the long war](long-war.md)
- How long the day is: [weather and daylight](weather.md)
- How many men, tanks and guns each unit came with: [the real forces](real-forces.md)

**What each file adds**

| What | Examples |
| --- | --- |
| The front | The line, who holds each Strategic Point, and who is surrounded |
| Units | Where each one stands, its men, tanks and guns, and what it is doing |
| The ground | Trenches dug since November, destroyed bunkers and bridges, burned villages, cut railways |
| Supply | What lies in the depots, with the units and in the two coastal forts |
| Aircraft | How many of each type are left, and where they are based |
| The country | What [the Leader](leader.md) of phase 5 needs: men called up, production, imports, public support, and how far the peace talks are |
| Until now | The real losses of both sides, which the screen at the end counts separately |

- **Skill, Morale and tiredness** follow from how long a unit has been at the front and what it has lost.
- **The weather** runs from 30 November on, so that snow and ice are as thick as that winter made them. Only the days from the start on are played.
- **Nothing is made up in silence.** A start with a missing number doesn't load. Numbers that no source gives are worked out by a written rule, and Andrew approves them.

## What has to be found

| What | What we have | What is missing |
| --- | --- | --- |
| The front | [talvisota.fi](https://talvisota.fi/en/battles/) tells every sector's battles with dates, and shows maps from Ari Raunio's book of maps, *Sotatoimet* (2013) | The line to within a few hundred meters for each of the three days |
| Where Finnish units stood | The [war diaries in the National Archives of Finland](https://portti.kansallisarkisto.fi/fi/aineisto-oppaat/sotapäiväkirjat) are digital, and some have maps. Some were lost | Each regiment's place on each day. They have to be read one by one, in Finnish |
| Finnish men | [295,000 in November and 364,500 in March](https://lysator.liu.se/nordic/mirror/sa-int/joukottalvisota.html) in all. The [WarSampo data](https://zenodo.org/records/3525056) has the fallen by day and unit, free to use with credit | Men of each division on each day |
| Soviet men | [550,757 on 1 January and 760,578 in early March](https://statehistory.ru/books/pod-red--G-F--Krivosheeva_Rossiya-i-SSSR-v-voynakh-XX-veka--Statisticheskoe-issledovanie/25), and one number for [most divisions](real-forces.md#soviet-divisions) | 1 February, and each division month by month |
| Where Soviet units stood | The [list of Petrozavodsk University](https://winterwar.karelia.ru/site/parts/division/article/116) says for each division when it was in the war and where it fought | Regiments, and exact places |
| Tanks, guns, aircraft, Supply | Numbers for the [start, 8 and 11 February, and the whole war](real-forces.md#totals) | Almost everything for the three days |
| The country | Nothing yet | Everything. It waits for phase 5, which decides what the Leader needs |

Two sources for each front line and each total, where two exist. Where they disagree, the table shows both and the one that the game uses, as in [the real forces](real-forces.md).

## Tuning

- **Numbers of men and material stay real.** Only Skill, tactics, Morale and other modifiers change, as in [Balance](balance.md).
- **First the next two weeks.** From every start, Wars that nobody plays are compared with what really happened in that time: from 1 January quiet on the Isthmus, from 1 February the breakthrough at about the 13th, and from 1 March the fight for Viipuri.
- **Then the end.** The Soviets win most Wars from every start. Later starts are harder for the Finns, and the screen says so before the player chooses.
- **The same modifiers for every start.** If one start needs other values than the rest, its data is wrong or a rule is missing.
- **About 30 Wars for each round.** Those from February and March take far less time than whole ones.

## Steps

| Step | What | Done when | Task |
| --- | --- | --- | --- |
| 1 | Research | This page has a table for each of the three days with a source on every line, and Andrew has approved the numbers that no source gives | COC-141 |
| 2 | The files and the choice on the first screen. February 1940 first, because it has the most known numbers, then January and March | A War starts in each of the four months, with the front and units of that day, at every Post | COC-142 |
| 3 | Tuning | The first weeks go about like the real ones from every start, and the Soviets win most Wars | COC-143 |

**Tests** check rules that hold for every start: nobody stands behind the enemy's front unless they are marked as surrounded, no unit is there before the day on which it arrived, no unit has more men than its full strength, and everyone can be supplied or is surrounded.

## Chosen by Claude

Andrew hasn't confirmed these:

- Only the first day of each month, and no single days such as 11 February
- Files with the real situation instead of Wars played ahead by the game
- February 1940 as the first one to build
- The Soviets win most of the time from every start
- Finland still wins if [no Soviets are in Finland on 13 March](winning.md). From 1 March that is almost out of reach, so better peace terms than the real ones, which come with [the Leader](leader.md#how-a-war-ends), are the win to play for

## Age of the sources

This is history, so the sources are older than six months. The texts of talvisota.fi about the battles are from 2017 and 2018, and nothing newer with more detail was found.
