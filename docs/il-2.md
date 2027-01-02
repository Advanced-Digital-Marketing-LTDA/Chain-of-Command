# Flying an Air Mission in IL-2

**Plan only.** On 2 January 2027 Andrew asked for air battles that can be flown without building cockpits and flight physics into this game, and put it into phase 3 (COC-128). The flight game is [IL-2 Sturmovik: 1946](https://store.steampowered.com/app/15320/), which Andrew owns. Terms are in the [glossary](../CONTEXT.md), and [the air](air.md) has the rules for Air Missions.

## How it plays

1. The Corps General plans an Air Mission in the Air tab, as today, and chooses to fly it.
2. This game stops the clock and writes the mission as a file for IL-2.
3. The player flies it in IL-2.
4. This game reads IL-2's log, and what happened there happened here.

Every Air Mission that the player doesn't fly is decided by the [rules of today](air.md#what-aircraft-do).

## What goes into the file

[Mission files are plain text](https://app.readthedocs.org/projects/il-2-missions-parser/downloads/pdf/latest/). Each part comes from what this game already knows:

| In the file | From this game |
| --- | --- |
| Map, time of day, clouds and their height | The place, the clock and the [weather](weather.md) |
| Flights of up to 4 aircraft, with type, skill, fuel and weapons | The aircraft of the Air Mission and its escort |
| Ways: take-off, route, attack, landing | The airfield where they stand, and the target |
| Enemy aircraft | The Soviets who are in the air there at that hour |
| Guns, trucks, trains and parked aircraft | What stands at the target |

## What comes back

The log names [who shot down whom, who landed, crashed or bailed out, and what was destroyed](https://pypi.org/project/il2fb-game-log-parser/), each with its time and place.

- **Aircraft** lost in IL-2 are gone from the corps, and Soviet ones from the Soviets.
- **Targets** destroyed there lose the same things here: goods, trucks, guns, parked aircraft.
- **The report** in the Air tab tells it as for any [other Air Mission](air.md#reports).
- **A log that is missing, or belongs to another mission,** changes nothing. The game says what is wrong, and the player flies again or leaves the Air Mission to the rules.

## Aircraft

| Aircraft | In IL-2 |
| --- | --- |
| Fokker D.XXI, Fiat G.50, I-15bis, I-16, I-153 | [The player can fly them](https://forum.il2sturmovik.com/topic/84206-il-2-1946-ue-plane-list/) |
| SB | [The player can fly it](https://steamcommunity.com/app/15320/discussions/0/351660338704116559/?l=japanese) since version 4.13.3 |
| Blenheim, Morane 406, Gladiator, DB-3 | [Only the computer flies them](https://forum.il2sturmovik.com/topic/84206-il-2-1946-ue-plane-list/) |

For the Finns, the player flies fighters: patrols, interceptions and the escort of Blenheims.

## Steps

1. **One test mission, written by hand:** an escort over the Isthmus. It answers the questions below.
2. **Writing the file** from a planned Air Mission
3. **Reading the log** and applying it
4. **The button** in the Air tab and the screens around it

## What the test has to answer

- Does the [Gulf of Finland map](https://forum.il2sturmovik.com/topic/37961-il-2-battle-of-finland/) cover the Isthmus, in winter, and where are our airfields and targets on it?
- Does a mission for one player write all of the events into the log? They are documented for the server that runs missions for several players.
- Does it run on Andrew's PC, which has Linux?

## Chosen by Claude

Andrew hasn't confirmed these: the clock stops while the player flies, only the Corps General can choose to fly, and the player can leave a mission to the rules if there is no log.

## The wider war

The same way serves the later Theaters. IL-2 1946 has [about 260 aircraft to fly](https://forum.il2sturmovik.com/topic/84206-il-2-1946-ue-plane-list/), and maps from the [Eastern Front to Normandy and the Pacific](https://en.wikipedia.org/wiki/IL-2_Sturmovik_(series)). Each Theater then needs its own list of maps, places and aircraft.
