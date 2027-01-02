# Ship battles in War on the Sea

**Plan only.** On 2 January 2027 Andrew asked for ship battles that can be fought in [War on the Sea](https://store.steampowered.com/app/1280780/), for the wider war (COC-129). It is [phase 6](planned-work.md#phase-6-war-on-the-sea), so it is ready before the larger Wars that use it. It works like [Air Missions in IL-2](il-2.md), and belongs to the [playable navy](command-levels.md#air-force-and-navy) (COC-31). Terms are in the [glossary](../CONTEXT.md).

It isn't for the Winter War. At sea that war was mostly [Soviet warships against Finnish coastal guns](https://en.wikipedia.org/wiki/Naval_warfare_in_the_Winter_War), such as the cruiser Kirov at Russarö on 1 December 1939. The part that can be played is [in IL-2](il-2.md#ships-of-the-winter-war).

## How it plays

1. Two fleets meet, and the player chooses to fight the battle.
2. This game stops the clock and writes the battle as a mission for War on the Sea.
3. The player commands the ships there.
4. The player saves the battle before leaving it, and this game reads the save. Ships sunk there are sunk here, and damaged ones go to a port for repairs.

Every battle that the player doesn't fight is decided by this game's own rules.

## What is known

| Question | Answer |
| --- | --- |
| Can this game write a battle? | Yes. [Missions are plain text files](https://steamcommunity.com/app/1280780/discussions/3/2952662888292179417/), and the developer adds new ones as [a text file and a line in the mission list](https://steamcommunity.com/app/1280780/discussions/0/3106890248084289510/?ctp=3). The game can be started with [a folder of our own files](https://steamcommunity.com/app/1280780/discussions/0/3106890248084289510/?ctp=3), so its own files stay as they are. |
| Can this game load one battle? | Yes. Our battle stands in the Single Battle list. No campaign is needed. |
| Can it read the result? | Yes, from a save. A battle outside a campaign is saved in the folder `save/combat`, as text with [one line for each ship](https://steamcommunity.com/app/1280780/discussions/3/2952662888292179417/). The player has to save before leaving the battle. The game's own report at the end is [shown on the screen](https://shared.steamstatic.com/store_item_assets/steam/apps/1280780/manuals/WarOnTheSea_Manual.pdf?t=1731023018), and no file of it was found. |
| Does the save know which ships were sunk? | Yes. Since version 1.08e6, [sunk ships are shown as sunk when a battle is loaded](https://steamcommunity.com/app/1280780/discussions/0/3106890248084289510/?ctp=2). |
| Does it run on Linux? | Yes. Players rate it [platinum](https://www.protondb.com/app/1280780), lately gold. |
| What is left for the test? | The name of the field that marks a ship as sunk |
| Where does it play? | The South Pacific. A [free mod](https://steamcommunity.com/app/1280780/discussions/3/598534283538227299/) adds the Atlantic, with the British, German, Italian and other navies. |

## Submarines and destroyers in the Atlantic

Andrew asked the same day whether single submarines and destroyers can be fought in games of their own.

| Game | Can it take our battles? |
| --- | --- |
| [Destroyer: The U-Boat Hunter](https://store.steampowered.com/app/1272010/) | No. Its developers [don't support mods](https://steamcommunity.com/app/1272010/discussions/0/3806156942402390444/). |
| [UBOAT](https://store.steampowered.com/app/494840/) | No mission file was found. It takes [mods written in C#](https://steamcommunity.com/app/494840/discussions/8/5717866822625599253/), so we would have to write one that sets up the battle and reports the result. |
| [Silent Hunter III](https://store.steampowered.com/app/15210/) | Yes, for U-boats. Its [campaign files open in Notepad](https://www.elite-games.ru/conference/viewtopic.php?p=2609184), and [a mission can be merged into them](https://www.subsim.com/radioroom/archive/index.php/t-179398.html). The [patrols and the log of a career](https://www.jeuxvideo.com/forums/1-9003-1240401-1-0-1-0-0.htm) are text files too. |

War on the Sea comes first. In it the player [steers submarines and destroyers](https://gamepretty.com/?p=26338), fires torpedoes and drops depth charges. Silent Hunter III is next, for commanding a single U-boat from the inside. Our convoy goes into its campaign, and the log of the career tells what was sunk. It records [that a ship was sunk, but not whose it was](https://www.subsim.com/radioroom/archive/index.php/t-147237-p-4.html), so our game has to match the ships itself. UBOAT comes only if that fails.

Andrew chose Silent Hunter III for the U-boats on 2 January 2027, and would like it to reach beyond the Atlantic. The free mod [Grey Wolves Expansion](http://www.silenthunter.cz/tgw/Manual_V3.0_Final.pdf) does: it has campaigns for the Atlantic, the Mediterranean, the Arctic, the Black Sea, and the Indian Ocean and Pacific from Penang. The player always commands a German U-boat. For American submarines in the Pacific there is [Silent Hunter 4](https://en.wikipedia.org/wiki/Silent_Hunter_4:_Wolves_of_the_Pacific).

## Steps

1. **One test battle.** Andrew makes a small one in the Battle Editor, saves it at the start and again after a ship is sunk, and sends both files. They show how the save marks the ship.
2. **Writing the mission** from a ship battle
3. **Reading the result** and applying it
4. **The button** and the screens around it
5. **Silent Hunter III:** one convoy, written by hand into its campaign, to find out what the log tells about it
