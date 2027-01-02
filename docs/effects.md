# What helps and hurts a unit

**Plan only.** On 1 January 2027 Andrew asked for map information as in the Paradox games, for the next phase. Point at a place, and a small box tells what it does to attack, defense and so on. Choose a unit, and a tab tells what helps and hurts it now. Task: COC-118.

It is part of [phase 3](command-levels.md#when-each-level-comes), because that phase brings the commanders of regiments and battalions, the last sizes of unit that it has to cover.

On this page, an effect is anything that makes a unit better or worse than usual at something: ground, weather, Supply, experience, Morale, or a [Modifier](../CONTEXT.md) from phase 4. Other words in capitals are in the glossary too.

## How it looks

![The 1st Company is chosen. The box at the mouse compares the woods with where it stands, and the tab on the right shows what helps and hurts it.](pictures/effects-unit-chosen.webp)

![No unit is chosen. The box and the tab tell what the ground does for any unit.](pictures/effects-no-unit-chosen.webp)

These are drawings on a picture of the game. The state of the 1st Company is made up, and the numbers for the ground are those of the game today.

## Keeping the screen empty

Andrew doesn't want "the entire screen filled up with tons of different stats". So there are three depths, and the player asks for each one:

1. **Nothing** while the mouse moves. No numbers are written on the map itself.
2. **The box,** once the mouse rests on a place for a third of a second. It names the ground and tells only what changes, in five lines at most. It goes away when the mouse moves on.
3. **The reasons,** while Shift is held: each effect with its size. The box then stays where it is, so the mouse can move into it.

The tab works the same way. It has four lines, each with its two or three biggest reasons, and a button for all the others.

- **Four lines, never more:** Attack, Defense, Speed and Morale. Other facts appear only where they matter, such as ice that bears men but no tanks.
- **Nothing that is as usual** gets a line in the box.
- **Words with the numbers:** "is hit 42% less" instead of "Defense +72%".
- **Arrows, not only colors:** ▲ is better and ▼ is worse, so it can be read with color blindness. Better is light blue and worse is white, because gold and red [already mean something](screens.md#one-layout-for-every-post).
- **One box:** the names of stations, depots and units, which the map shows today, become its first line.
- It never covers the place it is about, and never leaves the screen.

## What the box tells

| Chosen | The mouse is on | The box tells |
| --- | --- | --- |
| Nothing | Any ground | What it does for infantry and for tanks, instead of open ground |
| A unit | Any ground | What would change for that unit there, instead of where it stands, at once and after digging in |
| A unit | An enemy the map shows | How much harder the ground makes that enemy to hit, and how old the Report about them is |
| A unit | Another of the player's units | Who it is, and what would change for the chosen unit there |

While the player picks a place for an Order, the box does the same. That is when it helps most.

Today a General's screen always has a unit chosen. Clicking that unit again, or Esc, will choose nothing.

## The Effects tab

It stands beside Orders, Reports and Overview. It is always about the chosen unit.

- **Attack:** how often it hits. Ammunition, experience and ground.
- **Defense:** how often it is hit. Cover, digging in and experience. Shells have a line of their own among the reasons.
- **Speed:** ground, snow, storms and skis.
- **Morale:** in a word, with what raises and lowers it: food and warmth, Trust, the general's Skill and recent losses.

With nothing chosen, it has a small table of what each kind of ground does, and what the weather does today.

### Larger units

A battalion or a division stands on many kinds of ground at once.

- Each line is the average of its men, not of its units.
- Under it stands who is worst off, such as "3rd Company: ammunition runs short". Clicking that name chooses the unit.
- The box tells about the ground that a unit of that size would take up, such as "mostly woods, with one road".

## At each Post

| Post | The box | The tab |
| --- | --- | --- |
| Supreme Commander, Army General and Corps General | On the map, for armies, corps and divisions | On the right |
| Division General | On the map, for regiments, battalions, companies and platoons | On the right |
| Platoon Leader | On the battlefield from above and on the map, for a squad or the platoon | In the list that I opens |
| Squad Leader and Soldier | Only on the map | In the list that I opens. Nothing is added to the view while they fight. |

## Rules

- **The same numbers as the battle:** each effect has a name and a size in the simulation. The battle multiplies that list, and the screen shows that list. No number is written a second time for the screen.
- **Only what the player could know:** ground and weather come from the map. What a unit lacks comes from its last Report, with its time, so it can be [old or wrong](orders-and-reports.md). The box never gives away an enemy whom nobody has seen.
- **Limits are shown:** where one effect replaces another, such as a trench in the woods, only the one that counts is in the list.
- **Nothing changes in the War:** pointing and choosing only read.
- **New effects join by themselves:** the [Modifiers of phase 4](new-ways-to-fight.md#consequences-on-all-eight-levels) become more lines in the same list, with their cause.

## What the ground does today

These are the rules that the game has now. No screen shows them yet. Each is compared with open ground.

| Ground | Infantry attacks from there | Infantry is hit by bullets | Finns, on skis | Soviets, on foot | Tanks |
| --- | --- | --- | --- | --- | --- |
| Woods | The same | 65% less | 33% slower | 40% slower | Only on roads |
| Village | 25% worse | 70% less | 33% faster | 40% faster | 40% worse at attacking, hit 50% more |
| Swamp | 30% worse | 40% less | 47% slower | 50% slower | Only on roads |
| On a hill | 20% worse | 25% less | The same | The same | 30% worse at attacking, hit 30% more |
| In a trench | The same | 80% less | The same | The same | Hit 40% less |

- Two hours of digging in leave 60% of the hits, down to what a trench leaves.
- [Weather](weather.md#what-it-does), [Supply](logistics.md), [Skill and experience](skill-and-experience.md) and [Morale](morale.md) have their own rules.

## What the Paradox games show

- **Say why:** the Hearts of Iron 4 [update of 10 December 2026](https://patched.gg/games/hearts-of-iron-iv/hoi-iv-patch-1202-open-beta-1203) made its box about air support easier to read, and lists what raises ground attack in it.
- **Boxes that stay:** Europa Universalis 5 has boxes that can be pinned. Its [update of 9 December 2026](https://patchbot.io/games/europa-universalis-v/articles/2598-patch-1410) repaired one that couldn't be.
- **Sum up:** the same update repaired a box that listed every single group of people and froze the game. It now sums them up. Another one ran off the screen.

## Steps

Each is a pull request of its own.

1. **One list of effects.** The battles use named effects from one place, and fights go exactly as before.
2. **The box for any unit,** on the Division General's map.
3. **The Effects tab** for the chosen unit, and choosing nothing.
4. **The box for the chosen unit,** which compares two places.
5. **Every Post and every size of unit,** with the new commanders of regiments and battalions.

**Limits:** the box and the tab are worked out again only when the place, the unit or its Report changes, and cost at most 1 millisecond of a frame.

**Tests:** each rule is tested by itself over random units and places. The effects that are shown, multiplied, give what the battle uses. Better cover never shows as a worse defense. Comparing a place with itself shows no change. An enemy whom nobody has seen changes nothing in the box.

**Done when:** at every Post, the player can choose a unit, see what helps and hurts it, point at another place and see what would change there.

## Left out

- **A forecast of who wins.** The General doesn't know enough to have one, and the box would give away what Reports hide.
- **Colors over the whole map** for attack or defense. They would hide the ground and its signs.
- **A list of every number in the game.** [Causes](causes.md) already tells what happened and why.
