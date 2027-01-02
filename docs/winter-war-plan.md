# The full Winter War

The plan for phase 2, after the [pilot](pilot-plan.md): from one regiment at Summa to the whole war between Finland and the Soviet Union. It is a proposal until Andrew approves it, and nothing here is built. [The whole front](whole-front.md) has the rules that Andrew settled. Terms are in the [glossary](../CONTEXT.md).

Phase 2 answers one question: does what one squad does matter to the whole war, and does what the Supreme Commander does reach that squad?

## What the pilot taught

| What happened | What phase 2 does about it |
| --- | --- |
| The Order and Report loop was fun in its rough form, at step 4. | Every new Post gets a rough, playable version of its loop first. |
| The first map, with blocks for companies, was replaced by the real ground. Six companies became the nine that were there, and 1,800 Soviets became 14,000. | The real forces and the real ground come before the rules that use them. |
| A platoon held in one small area wasn't fun. | Nobody is ever locked into an area. The player can walk out of any battle into the next one. |
| Soviets behind the lines ignored the player, because fights were one platoon against another. | Anyone can fight anyone, across the borders of divisions and corps too. |
| Step 9 was built before Andrew's questions were answered, and had to be rebuilt. | Each step starts with a round of questions, and is built once they are answered. |
| Finns won 75% of battles, and 54% with other numbers of trucks and shells. | The balance is measured after every step that changes it. It is set last, and never with the number of men or equipment. |
| Nobody could see why something happened, until every event [stored its cause](https://github.com/Advanced-Digital-Marketing-LTDA/Chain-of-Command/pull/36). | Everything new is an event with a cause, at all seven levels. |

## How big it is

The pilot is one Finnish regiment of three battalions against 14,000 Soviets.

| | At the start | At the end | In pilots |
| --- | --- | --- | --- |
| [Finnish battalions](https://lysator.liu.se/nordic/mirror/sa-int/joukottalvisota.html) | 100 | 182 | 33 to 61 |
| [Soviet men](https://en.wikipedia.org/wiki/Winter_War) | about 450,000 | up to 760,000 | 32 to 54 |

So the whole war is up to about 61 times the pilot. This is what that means, measured on 29 December 2026 on one processor core of a cloud machine:

| | The pilot | 61 pilots side by side | What it has to be |
| --- | --- | --- | --- |
| One day of war | 0.7 to 1.0 s | About 55 s | Under 90 s at the highest speed, 960×, with drawing on top |
| All 105 days, for one balance test | | About 95 minutes | Under 10 minutes on four cores |
| The longest single step | 3.5 ms | Up to 0.2 s, if all plan at once | Under 4 ms |
| A saved game | 0.9 MB after one day, 2.7 MB after four | About 4 GB after 105 days, if it keeps growing like that | Under 50 MB |

- **Speed** is within reach, as long as each part of the front only looks at its own neighbours. It needs several cores, and quiet parts that cost almost nothing.
- **Saves** are the real problem, because they hold the history of every event and its cause. That history adds about 0.6 MB a day. Without it a save stays at 0.45 MB, which is 27 MB for 61 pilots. So the full war's saves leave the long history out. Andrew decided this on 29 December 2026.
- **At 480×,** [the fastest speed](performance.md#what-is-built), 105 days take 5 hours and 15 minutes. That fits the 4 to 6 hours planned for a War in the upper Posts.

## Steps

Each step ends with something Andrew can check, a build to play in every step but the second, and starts only when Andrew says so. The tasks are on the board.

The order follows what depends on what:

- **The largest risk comes first,** so it is known early whether the whole war fits in the game.
- **The rules of fighting are finished at Summa** before the war is built on them. Every change to them means tuning the [calculated battles](adr/0002-full-detail-only-near-the-player.md) again.
- **The Supreme Commander comes last of the Posts,** once every front and every aircraft they decide about exists.

### 1. Many battles at once

The rules stop being written for Summa alone. The ground, the starting places, the units and the direction of the enemy become data, and one War can hold many Sectors next to each other. Task: COC-86.

- Units see, fight and move across the border between two Sectors.
- Sectors are calculated on several cores, and the same seed still gives the same War.
- A quiet Sector costs almost nothing.
- Saved games of the full war leave out the long history of events, until the wider monitoring system that is being built can keep it small.

This is the largest risk of phase 2, so everything else waits for it.

Built, and described in [Sectors side by side](sectors.md) with what was measured.

**Done when:** Summa still plays exactly as before, and 61 copies of it run side by side at 960× and 60 frames per second on Andrew's machine, within the limits in the table above. **This is the first point to stop or change the plan.**

### 2. The real forces

A table with a source for every line: each division, brigade and regiment of both sides, its men, guns, tanks and aircraft, its commander, where it stood, and the day it arrived. Task: COC-70. It touches no code, so it can run beside step 1. The table is [real-forces.md](real-forces.md).

- Where sources disagree, the table shows both numbers and the one the game uses.
- Commanders down to the Division Generals are real people. Their starting skill comes from their record, as with Gorelenko and Isakson.

**Done when:** every unit in the table has a source, and Andrew has approved the numbers.

### 3. The Soldier

The player becomes any Finnish soldier at Summa, in first person. Tasks: COC-19, COC-52, COC-74.

- They get Orders from their Squad Leader, and can ignore them at the cost of Standing.
- The Squad Leader also sends them off alone, for rounds, with messages or after tanks. Bad Standing brings the worst jobs, and then punishment.
- Whoever runs alone against Orders is told to stop, and has five seconds to turn back. Then their own squad and whoever is close enough to see it shoot at them.
- AI soldiers get good and poor tactics by skill.

Built. [First person](first-person.md#the-soldier) has the rules for the Soldier, and [Skill and experience](skill-and-experience.md#tactics-of-a-soldier) those for tactics.

**Done when:** the player can live through a day as a private, and obeying, wandering off and running away each end differently.

### 4. Weapons and jobs

- Tanks that fight tanks: COC-72. Finnish tanks appear only on their real dates, so none fight at Summa in December 1939. Andrew decided this on 30 December 2026. Their first fight in play comes with step 6.
  - The Division General they are lent to gives them Orders, and higher Posts decide who gets them.
- Skills for radio men, engineers and machine gunners: COC-57.
- [Bullet drop](first-person.md#bullet-drop): COC-79.

They change how men and tanks fight, so they come before the war is built on that. Task: COC-87, with these three under it.

Built. [First person](first-person.md#bullet-drop) has the rules for bullets, and [Skill and experience](skill-and-experience.md#skills) those for jobs.

**Done when:** each works at every Post it touches.

### 5. The ground of the Isthmus

The Karelian Isthmus from the border to Viipuri, one to one, made by a program from real data and corrected by hand where the fighting was. Task: COC-88. [What it is made from and how it works](isthmus.md).

- **Heights** come from the [Copernicus elevation model](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM), one point every 30 metres. It was measured from 2010 on and includes treetops, so woods have to be taken off.
- **Woods, swamps, roads, railways and villages** come from the Finnish [1:100,000 maps of 1928-51](https://vanhatpainetutkartat.maanmittauslaitos.fi/karjalankartat/info_lueminut.pdf), which cover the whole Isthmus and Ladoga Karelia. The game gets its own drawing of them, not the scans.
- **Trenches, bunkers and wires** follow the Mannerheim Line. Each bunker stands where it really stood if a source gives the spot, and the others are spread evenly along their part of the line. Summa keeps the ground it has.
- The ground loads around the player, who can walk from one end to the other.
- Everything has to be drawn from a point near the player. Today it is drawn from the corner of the map. At 100 km from there, places come only in steps of 8 millimetres, and the rifle in the player's hands would shake.

**Done when:** Andrew walks from Summa to Taipale without a loading screen, at 60 frames per second, and the small map shows the right place all the way.

### 6. The war on the Isthmus

The war starts on 30 November 1939 and runs by itself, with AI generals at every level on both sides. Tasks: COC-17, COC-58, COC-93, COC-100 to COC-103.

- **Finland:** the Army of the Isthmus, with [II Corps and III Corps](https://en.wikipedia.org/wiki/Army_of_the_Isthmus). I Corps forms on 19 February 1940, [the date the forces table uses](real-forces.md#finnish-command).
- **Soviet Union:** the [7th Army](https://en.wikipedia.org/wiki/7th_Army_(Soviet_Union)), later joined by the 13th Army.
- **Division General:** commands a real division. That is three regiments, three times the pilot. The player can take over any Finnish division.
- **The start:** everyone begins where they really stood on 30 November 1939. The [covering groups](real-forces.md#finnish-smaller-units) stand between the border and the main line, with Orders to delay the Soviets. They answer to the Division General and have no Post of their own, and the player can be any Platoon Leader, Squad Leader or Soldier in them.
- **Where the player starts:** anywhere. They pick any Finnish character on the map, and switch to any other whenever they like.
- **Retreat:** nobody is made to retreat on a date. It is a decision of the generals, AI or player. Behind the main line lie [an intermediate line and a rear line](https://fi.wikipedia.org/wiki/Mannerheim-linja), both weaker. The Finns stop at the border when they push the Soviets back, but their guns can fire across it.
- **Building defenses:** both sides can. Holes take hours and a trench takes days. Concrete bunkers take as long as they really did: before the war, Finland built [two or three a year](https://en.wikipedia.org/wiki/Mannerheim_Line). [Asking for a certain defense](new-ways-to-fight.md#requesting-defenses) comes in phase 4.
- **Marching:** a click on the big map sends the player there, as Platoon Leader, Squad Leader or Soldier, and time can be sped up. Those they lead come along. The march stops when the clock slows down for a fight.
- **Houses can burn**, from shells or because a general orders it before a retreat. A burned house gives no cover and no shelter.
- **Attacks:** the Soviet generals choose when and where. They pause when they are too weak and wait for more men.
- **The moving front:** a division's Sector moves with its men. The Corps General decides which ground each division has.
- **Losses:** each side gets only as many replacements a day as it really got. After 13 March 1940 they go on at the rate of the last weeks. They trickle in, so a bloody week hurts for longer. This replaces the pilot's rule that every loss is back within four nights.
- **Broken divisions:** a division that has lost most of its men can be pulled out at its general's request. It fills up behind the front and comes back. One that is surrounded and wiped out is gone for good.
- **Changes of command** happen on their real dates. A player in that Post stays in it, as the new general with that man's real starting skill, Standing and Trust. If a general dies or is removed earlier, the next real one takes over early, and after the last one whoever is next in the chain of command. Once no real person is left, an invented officer with low skill follows. Much later, a switch can turn the historical dates off.
- **Tanks break down** on long marches, on both sides. At Honkaniemi, [6 of 13 Finnish tanks](https://en.wikipedia.org/wiki/Battle_of_Honkaniemi) were left to attack.
- **New units** arrive on their real dates. If the Soviets hold the place, they arrive at the nearest city, supply point or camp to it where Finnish troops are. The same goes for the Soviets. The [21st Division joined the army on 19 January and the 23rd on 7 February](https://www.oocities.org/finnmilpge/fmp_div39_40.html).
- **Automation:** the player can make [anyone automatic or manual](command-levels.md#automation), one by one or a whole level at once. A choice also counts for everyone below.
- **Orders from above:** the Division General now gets Orders from an AI Corps General, and can ignore them or retreat without asking. At every level, Standing goes up if that turns out well and down if it turns out badly. When it falls too low, Removal follows.
- **The clock** goes back to normal speed when something important happens to the command the player has, and when any Strategic Point is lost, major or minor, anywhere on the front.
- **Supply, until step 8:** each division's real daily amount appears at the nearest station that its side holds, and trucks take it from there.
- **Ice:** the lakes, the rivers and Vyborg Bay freeze as [the cold](weather.md#ice) has it, first for men and later for tanks. Until then nobody crosses open water, so it decides where the Soviets can go in the first weeks. In March 1940 the ice on the bay was [thick enough for heavy tanks](https://en.wikipedia.org/wiki/Battle_of_Vyborg_Bay_(1940)), and the Soviets crossed it to get behind Viipuri.
- **Coastal forts:** [Koivisto and Kaarnajoki](https://en.wikipedia.org/wiki/Winter_War) have their real guns, which can't be moved. The generals nearby can ask them for fire. There are no ships.
- **Surrender:** a Division General who surrenders gives up only their own division, and the War goes on. The player is then the nearest other Division General and starts from zero.
- **Winning, until step 11:** the Soviets win by holding all of Viipuri for 24 hours. Finland wins if [no Soviets are left on its territory](whole-front.md#the-course-of-the-war) on 13 March 1940 or any day after it. Only the Isthmus counts until then. Until one of the two happens, the War goes on.

**Done when:** a War with nobody at the controls runs from 30 November 1939 to 13 March 1940 or until the Soviets win, the front moves, and Andrew can take over a division, a platoon, a squad or a soldier anywhere in it. With the generals above the divisions manual, a planned attack still goes ahead and no general above the division changes a plan.

It is built in four parts. Each ends with a build to play, and the next one starts only when Andrew says so.

| Part | What it brings | Task |
| --- | --- | --- |
| 1. The first days | The real forces and generals at their real places on 30 November, the covering groups, open water and the dates on which it freezes, marches with a click on the map, breakdowns of tanks, and the fight back to the main line | COC-100, COC-58 |
| 2. The generals | Corps and Army Generals who plan on both sides, Orders to the Division General, a front that moves, and automatic or manual for anyone | COC-101, COC-93 |
| 3. The long war | Arrivals, replacements, broken divisions, changes of command, building defenses, burning houses, Supply at the stations and coastal forts | COC-102 |
| 4. Winning | Winning, losing and surrender, whole Wars from start to end at full speed, and [the balance](balance.md) | COC-103 |

All four parts are built. [Sectors side by side](sectors.md) has the rules of the first two and what was measured, [the long war](long-war.md) those of the third, [Winning the war](winning.md) those of the fourth, and [the weather](weather.md#ice) the days on which the water freezes.

### 7. Weather and daylight

Temperature, clouds, wind, snow, fog, ice and the length of the day, as in [The whole front](whole-front.md#weather). Task: COC-64. Supply, aircraft and the generals' plans all depend on it.

**Done when:** a snowstorm stops an attack or a convoy, a frozen lake opens a way around the line, and the Situation Map says so in time for the player to use it.

This is built. [Weather and daylight](weather.md) has the rules, the sources and the numbers that Claude chose.

### 8. Trains, railheads and raids

Supply starts at national depots and comes by train to railheads, then by truck, horse and sled. Tasks: COC-53, COC-55. Built, and described in [horse sleds](logistics.md#horse-sleds) and [trains to the front](logistics.md#trains-to-the-front).

- What reaches the national depots each day is the historical amount, until the Leader runs the factories in phase 5.
- Repair crews and raids on supply roads work for both sides. [Captured supplies](new-ways-to-fight.md#captured-supplies) come in phase 4.
- Every load is counted from the day it comes into the War until it is used, destroyed or lost, and the count adds up over the whole map.

**Done when:** cutting a railway is felt at the front days later, in every division that depended on it, and the Supply Report explains why.

### 9. Corps General and Army General

Two Posts with a map and Reports of their own. Tasks: COC-51, COC-50.

- **Corps General:** gives divisions their areas and objectives and moves reserves. They see Division Generals and nothing below.
- **Army General:** splits the front between corps and picks the main effort. They see Corps Generals.
- Their Orders are obeyed, bent, refused and lied about as at every other level.
- The Corps General comes first, and is built: [The Corps General](corps.md) has the rules. So is the Army General: [The Army General](army.md).

**Done when:** a wrong Report from one division can make the player move the wrong reserve, and an Order from the Army General changes what a single platoon does the next day.

### 10. The air

Air Missions, aerial reconnaissance and anti-aircraft guns, as in [The whole front](whole-front.md#aircraft). Tasks: COC-63, COC-39, COC-71. [The air](air.md) has what is built.

**Done when:** a general's request is accepted or refused with a reason, the player sees the aircraft from the ground, and bad weather grounds both sides.

### 11. The rest of the border, and the way to Helsinki

Task: COC-89.

- **Ladoga Karelia,** where IV Corps fought the 8th Army, and **the north,** where the 9th and 14th Armies attacked.
- There is no continuous line there. Columns on single roads are cut off and surrounded, so Supply decides these battles. The full [motti tactics](new-ways-to-fight.md#motti-and-the-wars-other-tactics) come in phase 4.
- **Southern Finland from Viipuri to Helsinki,** because the Soviets win by taking Helsinki.
- [The whole border](border.md) has what is built.

**Done when:** in AI Wars on the whole border the Soviets sometimes take Helsinki and are sometimes held, and a surrounded Soviet division can hold out, break out or surrender.

### 12. Supreme Commander

Splits men, Supply and aircraft between the Isthmus, IV Corps and the north, and decides on big retreats. Task: COC-20. Nobody can remove them until the Leader is in the game.

They also mark [objectives](supreme-commander.md#objectives) for all Corps Generals or for chosen ones: attack here, or capture this place by a date, starting on a date.

**Done when:** sending the reserve to one front and not to another decides a War, and the player can follow that decision down to one squad.

### 13. Balance and playtest

Whole Wars are played by AI generals, many times, and the skill, tactics and other modifiers are set from the result. Task: COC-90.

- The goal is that the Soviets take Helsinki in about 18 of 24 Wars, the mirror image of the pilot, and that Finland still holds out in the others. How many days a test War lasts is settled in this step.
- Until the full map and its battles exist, nothing tests the balance, not even at Summa. From then on, a balance test checks that the Soviets win most of the time. It runs locally before a change goes to GitHub, never on GitHub. Andrew decided this on 30 December 2026.
- The numbers of men and equipment stay historical.
- An active player should do better than an AI general. A player who does nothing should lose sooner.

**Done when:** Andrew has played a War until the Soviets won or for as long as they wanted, with as many changes of Post as they like, and says it works.

## Rules for every step

- **One start:** from step 6 on, the player always starts the war on the whole Isthmus. Summa stays only as the place where tests check that every Post works. Andrew decided this on 30 December 2026.
- **Both sides** follow every new rule, and the AI commanders know it.
- **Tests:** functional, property and mutation tests, with the same goal of 80%. Whole Wars are too long for a pull request, so those tests run at night.
- **Saves** from an older build can't be loaded, as in the pilot.
- **One monitoring file:** each time the game is played, it writes over the last one. It stays small enough for Andrew to send. Andrew asked for this on 29 December 2026.
- **Frame rate:** every build holds 60 frames per second on Andrew's machine.

## What Andrew still has to decide

**The maps the ground is drawn from.** Both sources ask for a credit line, so the ground would be the one part of the game that isn't CC0. The Finnish map agency says that [maps older than 70 years may be published freely](https://vanhatpainetutkartat.maanmittauslaitos.fi/karjalankartat/info_lueminut.pdf), and also that commercial use of its scans needs permission. The proposal is to use both, name them in the game, and get that permission before the game is sold.

This is a proposal too: 18 of 24.

## Not in phase 2

- Commanders of regiments, battalions and companies who are simulated one by one: phase 3.
- The Leader, production, imports and peace talks: phase 5.
- [Starting in any month of the war](start-dates.md): phase 5.5.
- [Stealth, special missions, air command, captured supplies and motti tactics](new-ways-to-fight.md): phase 4.
- [Requesting defenses](new-ways-to-fight.md#requesting-defenses): phase 4.
- [Better graphics](pilot-plan.md#later-better-graphics-and-battle-effects) and [a more detailed map](pilot-plan.md#later-a-more-detailed-map): phase 4.5.
- A playable Soviet side.
