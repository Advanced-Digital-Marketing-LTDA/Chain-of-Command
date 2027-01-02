# Logistics

Andrew's decisions of 27 December 2026 for how [Supply](../CONTEXT.md) works across the [command levels](command-levels.md). The trucks and depots of the pilot are [built](#what-the-pilot-uses), and so are the [trains of the Isthmus](#trains-to-the-front) and the [horse sleds](#horse-sleds). The rest is a plan. Terms are in the [glossary](../CONTEXT.md).

## Where Supply comes from

1. Factories and imports, run by the Leader, fill national depots.
2. Trains take it from there to railheads near the front.
3. Trucks, horses and sleds take it from the railheads to the units.

Nothing appears from nowhere.

## The goods

Each kind is tracked separately, but calibers are not.

| Goods | Without it |
| --- | --- |
| Rifle ammunition | Men can't shoot |
| Shells | Guns are silent |
| Food | Hunger, sickness and lower Morale |
| Fuel | Tanks and trucks stop |
| Winter equipment | Cold, sickness and lower Morale |
| Medical supplies | More of the wounded die |
| Weapons | Lost ones aren't replaced, and new men have none |

## Moving it

- Every train and convoy is tracked with a cargo, a route and an arrival time.
- It can be attacked and cut off. If it is destroyed, its cargo is gone.
- Roads, railways and depots only handle so much. One road can't feed a whole corps, and traffic jams happen.
- Trucks, horses, sleds and trains are limited too. They can be lost and have to be replaced. Trucks burn fuel, and horses eat.
- Snow slows trucks and blocks roads until they are cleared. Sleds cross snow and frozen lakes.
- Wounded men ride back on emptied convoys. New men compete with cargo for space.

## Calculated in the background

The vast majority of this is calculated in the background and reported to the player, as in Gary Grigsby's games. In [War in the East 2](https://dornshuld.chemistry.msstate.edu/rules/wite2/25-0.html), the player sets priorities for headquarters and depots, the game moves the freight by itself, and reports and logs show the result.

- The simulation moves every load as numbers. Trains and convoys are only drawn when they are near the player.
- The player sets priorities, reads the results and steps in when something goes wrong. Nobody has to send trucks one by one.
- Each general gets a regular Supply Report about their own sector: what arrived, what was lost on the way, what is running short, and which roads and railways are full or cut.

## Damage, raids and capture

- Each sector has a few repair crews for railways, roads and bridges. Its general sends them where they matter most.
- Units can attack convoys and cut roads.
- They can take enemy stocks from phase 4 on. [Captured supplies](new-ways-to-fight.md#captured-supplies) has the rules.
- The Soviets follow the same rules, so cutting their supply road starves an attack.

## What each level decides

| Level | Decides |
| --- | --- |
| Leader | Production and imports |
| Supreme Commander | How Supply is split between sectors |
| Army General and Corps General | Routes and depots |
| Division General | High, normal or low priority for each regiment, battalion or company |
| Platoon Leader and Squad Leader | What to ask for, and how to share out what they have |
| Soldier | What they carry themselves |

The Staff runs every convoy by default.

## Knowing what there is

Stocks are known only through [Reports](orders-and-reports.md), which can be late, wrong, lies or lost. A general can believe a company has ammunition when it doesn't.

Commanders can ask for more than they need, or hide what they have. Fear and Trust drive this, like other lies.

## When it is built

- **Pilot, step 12, built on 29 December 2026:** trucks, depots, ammunition, food, fuel, shells and winter equipment, on the Summa map.
- **Phase 2, step 8:** trains, repair crews and raids, on the Isthmus, and horse sleds.
- **With the higher levels:** production, imports and the rest.

## What the pilot uses

On the whole front, everything comes [by train](#trains-to-the-front) instead.

The rules are the same for both sides. Andrew hasn't confirmed the numbers yet.

**Depots and trucks**

- Each side has two depots: the Finns their western and eastern supply points, and the Soviets their supply point and supply road. Goods come in at midnight, by the share of them that the side still holds, and are split between those it holds.
- When a depot is taken, everything in it is destroyed, with the trucks that stand there. New men who waited there come another night.
- The Finns have 12 trucks and the Soviets 6. One lost truck a night is replaced. On the Isthmus each division has 36, and up to three a night are replaced.
- A truck carries 1,500 kg, and a man counts for 75 kg of it. Loading and unloading take 40 minutes each. A depot loads six trucks at a time.
- Trucks drive 5 m/s on the snowy roads and 1 to 1.5 m/s beside them. They burn 1 kg of fuel per km, and stop within 500 m of whoever they are for.
- Everyone within 100 m on the same road slows a truck down.

**Danger**

- Trucks keep 300 m away from enemies their Staff knows of. A company that can't be reached that way is cut off.
- A strategic point that the enemy holds [closes the roads and railways past it](cut-off-supply.md#no-supply-past-enemy-lines), and the ground beside them.
- Enemies within 250 m of a truck stop it with a chance of 10% each minute. Shells of the guns can destroy it too. Once a truck should have been back, the others keep 300 m away from where it was lost for a day.
- The Staff gives a truck up only when it is overdue, so a loss is reported hours later.

**What units keep and use**

| Goods | A unit keeps | It uses |
| --- | --- | --- |
| Rifle ammunition | 220 rounds for each man | What it fires |
| Food | Two days | 1.5 kg for each man a day |
| Winter equipment | Two days | 0.3 kg for each man a day |
| Fuel | 200 kg for each tank | 120 kg for each tank a day |

- With less than a quarter of its ammunition, a unit fires less to make it last. Without any, it doesn't fire at all.
- A day without food takes half of a unit's comfort, and a day in the cold the other half. Its Morale falls with it, and up to one man in ten falls sick each day.
- Tanks without fuel stay where they are.
- The Finnish guns keep up to 2,400 shells beside them and the Soviet ones 4,000. The Soviet guns get 1,000 a day.
- Ammunition for two fire rations of 55 rounds a man comes each midnight, and 350 kg of fuel for each truck. That is what a truck burns that drives all day on the long roads of the Isthmus.

**What the player does**

- **Division General:** sets high, normal or low priority for each regiment, battalion or company on the map. Every day at 06:00 the Staff writes a Supply Report: what came, what was lost, who runs short, who is cut off, and which roads are full or cut. The map marks the cut roads.
- **Platoon Leader and Squad Leader:** see what the company still has, and can report that it needs supplies. If the Division General agrees, it gets them first. A leader who is punished with worse support is ignored, but the company's commander asks too.
- **Commanders** write when their company runs short, once a day at most. Those with a Trust below 30 write that it has 60% of what it has. Those who are afraid write that it has at least 60% of what it needs.
- Trucks can be seen on the ground around the player.

An AI General for the Finns wins 144 of 192 battles with these numbers.

## Trains to the front

This is how Supply and new men get to the divisions on the Isthmus. Both sides follow the same rules.

**The way there**

- Each midnight, what a division really got in a day reaches the national depots: Kouvola and Elisenvaara for the Finns, and Leningrad for the Soviets.
- Trains take it to the station closest to the division. Where a division's place has no railway, lorries go on from the last station.
- A train carries 300 tons and goes 25 km/h. Loading takes three hours and unloading two. A station unloads one train at a time.
- The Finns have 24 trains for the Isthmus and the Soviets 40. Each midnight, one that was lost is replaced.
- The tracks are single. A Finnish train can enter a stretch every 98 minutes in each direction, and a Soviet one every 80.
- A station holds as much as its division gets in a day, which lasts about three days without a great battle. The rest waits at the national depots. New men wait a day at most for their train.

**What cuts a railway or road**

| Cause | How | Repair |
| --- | --- | --- |
| Shells | The long Soviet guns reach [17.2 km from their positions](guns.md), fire at a track about every 16 hours, and hit it half of the time. Every other fire mission that falls on a track can cut it too. | 3 hours |
| Bombs | Each bomb of either side that lands within 5 m of a track cuts it. Bombs around a depot destroy some of what lies there. | 3 hours |
| Raiders | Men within 200 m of an enemy track blow it up with a chance of 10% each minute. Patrols and small groups of Soviets cut roads in the same way, and that stops the lorries that go by there. | 8 hours |
| Whoever leaves a station | They blow up the tracks to it. | 24 hours |

- Trains stop before a cut. They turn back if another way is faster. A train on the very spot, or in a station that is taken, is lost with everything on it.
- If a station has been cut off for a day, the supplies come to another one. It may be a station of another division within 60 km. If there is none, trucks and sleds live off the depots until the track is mended.
- Each night, an AI general who raids sends a Patrol to an enemy road or railway within 2.5 km, if his other raids leave a company free.

**Repair crews**

- Each division has two on each side, with 50 men each. Shells and bombs hit them at work, and new men take the place of the fallen. [Repairs](repairs.md) has what makes them slower. They go to the closest cut within 40 km, and first to one on their own division's railway. They wait until no enemy is within 600 m.
- The general can name the cut that they mend first, with "Repair" or M and a click on the map.

**What the general sees**

- The Supply Report says how many trains came, what was lost with others, what is on the way, whether the railway is full, and where it is cut, since when, by whom and until when.
- The map shows trains, repair crews and cuts.

**The books**

Every load is counted from the day it comes into the War until it is used or lost. What came equals what is there, was used and was lost, for each side and each kind of goods.

**Sources**

- Finland could send 44 pairs of trains a day to the Isthmus and the Soviet Union 36, from a [study of railways in the Winter War](https://history.rsuh.ru/jour/article/download/257/258). The pairs are split over three Finnish and two Soviet lines.
- The railways themselves: [Saint Petersburg to Hiitola](https://en.wikipedia.org/wiki/Saint_Petersburg-Hiitola_railroad) and [Viipuri to Joensuu](https://en.wikipedia.org/wiki/Viipuri%E2%80%93Joensuu_railroad).

**Chosen by Claude**

Andrew hasn't confirmed these yet: what a train carries, its speed, loading and unloading, the number of trains, how much a station holds, every chance, distance (also the 60 km to a station of another division) and repair time above, and two repair crews for each division.

## Horse sleds

Both sides send columns of horse sleds from the same depots as their trucks, and to the same units. Every load is in the same [books](#trains-to-the-front).

| | Truck | Column of sleds |
| --- | --- | --- |
| Carries | 1,500 kg | 1,500 kg, on five sleds with a horse each |
| Runs on | 1 kg of fuel for each km | 0.9 kg of oats for each km, out of the food at the depot |
| On a road | 5 m/s | 1.5 m/s |
| Open ground, woods, swamp, ice | 1.5, 1, 0.7 and 2.5 m/s | 1.2, 0.9, 0.8 and 1.4 m/s |
| Deep snow beside the roads | Down to 30% of that pace | Down to 75% |
| Snowstorm | Stands still | Goes on at 60% |
| Ice that bears it | From 40 cm | From 10 cm, like men |
| Furthest way to a unit | As far as its fuel lasts | 30 km |
| Sets out again | At once | After a rest, so that no horse goes more than 30 km a day |
| Each whole division | 36 on each side | 24 Finnish and 12 Soviet columns |
| A single Finnish battalion | 4 | 2 columns |
| Summa on its own | 12 Finnish and 6 Soviet | 8 Finnish and 4 Soviet columns |

- **Who goes:** the Staff loads trucks first, because they are faster. Sleds take what is left, and go to whoever trucks can't reach.
- **Danger:** enemies and shells stop a column like a truck, and both keep away from the same places. Of the lost ones, a twelfth of what the side began with is replaced each night.
- **Thaw:** sleds on ice that no longer bears them go ashore and look for another way.
- **Cut off:** a company is cut off only if neither trucks nor sleds can reach it.
- **What the player sees:** the Supply Report counts trucks and columns of sleds. The general's map shows each that is on its way with a sign of its own. Around the player, each sled can be seen with its horse and driver.

**Sources**

- All supply columns of a Finnish regiment [were horse-drawn](https://www.geocities.ws/finnmilpge/fmp_div_units39_40.html), with 125 vehicles and 135 horses.
- A horse at work [got up to 12 pounds of grain a day, and 30 km was the limit of a day](https://en.wikipedia.org/wiki/Horses_in_World_War_II).
- The smallest sled of the German army [carried 300 kg](https://lonesentry.com/articles/ttt07/sled.html).
- Ice of 4 inches [carries single horses](https://lonesentry.com/articles/ttt07/ice-crossing.html).

**Chosen by Claude**

Andrew hasn't confirmed these yet: how many columns each side has, five sleds to a column, and every pace above.

## Numbers from history

From the [Winter War](https://en.wikipedia.org/wiki/Winter_War):

- Finland had cartridges, shells and fuel for only 19 to 60 days.
- By February 1940, Finnish guns were ordered to fire only at attacks that directly threatened the line.
- Railways were the main bombing targets. They were cut thousands of times and usually repaired within hours.
- The Soviets extended a railway to the border, which could double Supply on the Ladoga front.
- Finns took ammunition from dead Soviet soldiers. Both sides used the same rifle cartridge.
