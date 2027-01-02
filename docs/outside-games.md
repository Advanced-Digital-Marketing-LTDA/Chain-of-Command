# Other wars in outside games

**Plan only.** On 2 January 2027 Andrew said that after the Second World War he probably wants the First World War, Korea, Vietnam and modern wars, and asked which games can take our missions (COC-132). It works like [Air Missions in IL-2](il-2.md) and [ship battles in War on the Sea](war-on-the-sea.md). Terms are in the [glossary](../CONTEXT.md).

Nothing here is set up, bought or tested while the Winter War is being built.

Air and sea battles go to outside games. Tanks and infantry stay in our own.

## Which game for which war

| War | Air | Ships | Submarines |
| --- | --- | --- | --- |
| World War I | **IL-2 Flying Circus** | None proven. Rule the Waves 3 is the closest | None |
| World War II | [IL-2 1946](il-2.md) | [War on the Sea](war-on-the-sea.md) | **[Silent Hunter III](war-on-the-sea.md#submarines-and-destroyers-in-the-atlantic)**, German U-boats only |
| Korea | **IL-2 Korea** | **Command: Modern Operations** | **Command: Modern Operations** |
| Vietnam | **DCS**, on a [stand-in map](https://forum.dcs.world/topic/380376-vietnam-map-stand-in/) | **Sea Power** | **Sea Power** |
| Modern | **DCS** | **Sea Power** to the 1980s, then **Command: Modern Operations** | The same two |

Bold means both halves are documented: a mission file goes in, and a result comes out.

## What is known

| Game | Mission in | Result out |
| --- | --- | --- |
| DCS | [pydcs](https://pypi.org/project/pydcs/) writes the file | [DCS Liberation](https://github.com/dcs-liberation/dcs_liberation/wiki/Getting-started) records the events |
| IL-2 Flying Circus | [Text files](https://sites.google.com/view/il2-great-battles-emg) | [A text log](https://forum.il2sturmovik.com/topic/92528-pwcg-for-flying-circus/) |
| IL-2 Korea | [CDG](https://github.com/luftmanu123-tech/CDG2) writes single-player missions | CDG reads kills, ground targets and losses from the game's text log |
| Sea Power | [.ini files](https://steamcommunity.com/app/1286220/discussions/0/592885093126668472), loaded by [sp-cli](https://github.com/SEARATS/sp-cli) | sp-cli gives every unit and whether it is destroyed, through a mod in the game |
| Command: Modern Operations | [Lua scripts](https://commandlua.github.io/oldsite/index.html) or unit files | The player saves the log as text and the surviving units as a file, as [the manual](https://ftp.matrixgames.com/pub/CommandModernOperations/CMO%20manual%20EBOOK.pdf) describes |
| Rule the Waves 3 | A scenario is four files; the format of the main one is unknown | [Battles are saved as text](https://steamcommunity.com/app/2008100/discussions/0/596285421871371304/), one player says |
| Cold Waters | [Three text files a mission](https://combatace.com/forums/topic/91455-modding-guide-creating-custom-content-for-cold-waters-by-killerfish-games-cold-waters/) | None found |

## Why tanks stay here

Infantry, guns, mines, Supply and Morale decide a tank battle together, and this game simulates all of them. No tank game was found that covers all the wars, takes our missions and gives back a result.

## Steps, after the Winter War

1. **One DCS test mission,** with the aircraft and maps that come free
2. **One description of a battle and one of its result,** shared by all outside games. Each game gets its own translator.
3. **The game of each war,** when that war is built
