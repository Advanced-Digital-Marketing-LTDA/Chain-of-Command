# Logistics

Andrew's decisions of 27 December 2026 for how [Supply](../CONTEXT.md) works across the [command levels](command-levels.md). The trucks and depots of the pilot are [built](#what-the-pilot-uses), and the rest is a plan. Terms are in the [glossary](../CONTEXT.md).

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
- They can take enemy stocks from phase 5 on. [Captured supplies](phase-5.md#captured-supplies) has the rules.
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
- **After the pilot, with the higher levels:** trains, production, imports and the rest.

## What the pilot uses

On the whole Isthmus, everything comes to one station of each division instead, as in [the long war](long-war.md#supplies).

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
- Ammunition for two fire rations of 55 rounds a man comes each midnight.

**What the player does**

- **Division General:** sets high, normal or low priority for each regiment, battalion or company on the map. Every day at 06:00 the Staff writes a Supply Report: what came, what was lost, who runs short, who is cut off, and which roads are full or cut. The map marks the cut roads.
- **Platoon Leader and Squad Leader:** see what the company still has, and can report that it needs supplies. If the Division General agrees, it gets them first. A leader who is punished with worse support is ignored, but the company's commander asks too.
- **Commanders** write when their company runs short, once a day at most. Those with a Trust below 30 write that it has 60% of what it has. Those who are afraid write that it has at least 60% of what it needs.
- Trucks can be seen on the ground around the player.

An AI General for the Finns wins 144 of 192 battles with these numbers.

## Numbers from history

From the [Winter War](https://en.wikipedia.org/wiki/Winter_War):

- Finland had cartridges, shells and fuel for only 19 to 60 days.
- By February 1940, Finnish guns were ordered to fire only at attacks that directly threatened the line.
- Railways were the main bombing targets. They were cut thousands of times and usually repaired within hours.
- The Soviets extended a railway to the border, which could double Supply on the Ladoga front.
- Finns took ammunition from dead Soviet soldiers. Both sides used the same rifle cartridge.
