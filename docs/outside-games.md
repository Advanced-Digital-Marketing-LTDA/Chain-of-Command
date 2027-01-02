# Other wars in outside games

**Plan only.** On 2 January 2027 Andrew said that after the Second World War he probably wants the First World War, Korea, Vietnam and modern wars, and asked which games can take our missions (COC-132). It works like [Air Missions in IL-2](il-2.md) and [ship battles in War on the Sea](war-on-the-sea.md). Terms are in the [glossary](../CONTEXT.md).

Nothing here is set up, bought or tested while the Winter War is being built.

Air and sea battles go to outside games. Tanks and infantry stay in our own.

## Which game for which war

| War | Air | Ships | Submarines |
| --- | --- | --- | --- |
| World War I | [IL-2 Flying Circus](https://store.steampowered.com/app/2731420) | [Rule the Waves 3 with Expanded Battles](https://www.slitherine.com/game/rule-the-waves-3-expanded-battles) | No finished game was found |
| World War II | [IL-2 1946](il-2.md) | [War on the Sea](war-on-the-sea.md) | [Silent Hunter III and 4](war-on-the-sea.md#submarines-and-destroyers-in-the-atlantic) |
| Korea | [IL-2 Korea](https://store.steampowered.com/app/247970) | [Command: Modern Operations](https://store.steampowered.com/app/1076160) | Command: Modern Operations |
| Vietnam | [DCS](https://store.steampowered.com/app/223750/DCS_World_Steam_Edition), on a [stand-in map](https://forum.dcs.world/topic/380376-vietnam-map-stand-in/) | [Sea Power](https://store.steampowered.com/app/1286220/Sea_Power/) | [Cold Waters](https://store.steampowered.com/app/541210/) |
| Modern | DCS | Sea Power to the 1980s, then Command: Modern Operations | Cold Waters |

## What is known

| Game | Can this game write a mission? | Can it read the result? |
| --- | --- | --- |
| DCS | Yes, as [pydcs](https://pypi.org/project/pydcs/) does | Yes, as [DCS Liberation](https://github.com/dcs-liberation/dcs_liberation/wiki/Getting-started) does |
| IL-2 Flying Circus | Yes, [text files](https://sites.google.com/view/il2-great-battles-emg) | Yes, [a text log](https://forum.il2sturmovik.com/topic/92528-pwcg-for-flying-circus/) |
| IL-2 Korea | Yes, [text files](https://forum.il2-series.com/topic/4675-resaver-function-question/) | To be tested |
| Sea Power | Yes, [.ini files](https://steamcommunity.com/app/1286220/discussions/0/592885093126668472) | To be tested |
| Cold Waters | Yes, [three text files a mission](https://combatace.com/forums/topic/91455-modding-guide-creating-custom-content-for-cold-waters-by-killerfish-games-cold-waters/) | To be tested |
| Rule the Waves 3 | To be tested: a scenario is four files | To be tested |
| Command: Modern Operations | Yes, with [Lua scripts](https://commandlua.github.io/oldsite/index.html) | To be tested |

## Why tanks stay here

Infantry, guns, mines, Supply and Morale decide a tank battle together, and this game simulates all of them. No tank game was found that covers all the wars, takes our missions and gives back a result.

## Steps, after the Winter War

1. **One DCS test mission,** with the aircraft and maps that come free
2. **One description of a battle and one of its result,** shared by all outside games. Each game gets its own translator.
3. **The game of each war,** when that war is built
