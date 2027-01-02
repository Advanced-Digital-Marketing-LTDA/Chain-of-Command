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

1. **One test mission, written by hand:** an escort over the Isthmus. It is written and waits for Andrew to fly it. It answers the questions below.
2. **Writing the file** from a planned Air Mission
3. **Reading the log** and applying it
4. **The button** in the Air tab and the screens around it

## Ships of the Winter War

On 2 January 2027 Andrew asked to add whatever of the sea war fits the Winter War (COC-133). IL-2 fits best, because its Gulf of Finland map has the real ships:

| Ship | In the War | In IL-2 |
| --- | --- | --- |
| Battleships Marat and Oktyabrskaya Revolutsiya | [Shelled the forts of the Isthmus](https://en.wikipedia.org/wiki/Naval_warfare_in_the_Winter_War) in December 1939 | `Marat`, for both |
| Destroyers | Came with the battleships | `Destroyer_USSR_Type7` |

- **In this game,** the [battleships, the fort and Air Missions against them](battleships.md) are built.
- **In the air:** a second test mission, `CoC_ship_attack_test.mis`, has the player escort Blenheims against the Marat off Koivisto. Once the steps above are built, ships damaged or sunk in IL-2 are damaged or sunk here.
- **Left out:** the cruiser Kirov at Russarö, the destroyers at Utö, and the Finnish coastal ships at Turku. IL-2 has the Kirov and both coastal ships, but its map begins at Helsinki, farther east.
- **Left out too:** submarines. Soviet ones sank [five merchant ships](https://en.wikipedia.org/wiki/Naval_warfare_in_the_Winter_War), but the player is always Finnish.

War on the Sea and Silent Hunter III don't serve the Winter War: the first plays in the Pacific, with no Baltic mod found, and in the second the player always commands a German U-boat.

## Names and places

The file needs IL-2's own names. They are in the [database of Scorched Earth](https://sourceforge.net/projects/seow/files/sedb/), a free tool that runs campaigns in IL-2. Positions are in metres from the south-west corner of the map.

| What | In IL-2 |
| --- | --- |
| Gulf of Finland map in winter | `FinsGulf/load_w.ini` |
| Viipuri airfield | 254805, 185743 |
| Suulajärvi airfield | 297380, 150902 |
| Heinjoki airfield (Veschevo) | 284189, 176818 |
| Fokker D.XXI | `DXXI_SARJA3_EARLY` |
| Blenheim | `BLENHEIM1`, `BLENHEIM4` |
| I-16, I-153, SB | `I_16TYPE18`, `I_153_M62`, `SB_2M103` |
| Lentolaivue 24 and 44 | `fiLLv24fi`, `fiLLv44fi` |

The map covers the whole Isthmus, from Helsinki to Leningrad.

## What the test has to answer

- Does IL-2 load the file as it is written?
- Do the computer's Blenheims hit a moving ship, and is the sea at Koivisto open on the winter map?
- Does the log name a ship that was damaged and didn't sink?

Two questions are answered:

- **The log works for one player too.** The [Mission Log Reader](https://www.mission4today.com/index.php?name=Downloads&file=details&id=357) reads `eventlog.lst` after single missions, offline and online.
- **IL-2 runs on Linux.** Players rate it [platinum](https://www.protondb.com/app/15320), lately gold.

## Chosen by Claude

Andrew hasn't confirmed these: the clock stops while the player flies, only the Corps General can choose to fly, and the player can leave a mission to the rules if there is no log.

## The wider war

The same way serves the later Theaters. IL-2 1946 has [about 260 aircraft to fly](https://forum.il2sturmovik.com/topic/84206-il-2-1946-ue-plane-list/), and maps from the [Eastern Front to Normandy and the Pacific](https://en.wikipedia.org/wiki/IL-2_Sturmovik_(series)). Each Theater then needs its own list of maps, places and aircraft.
