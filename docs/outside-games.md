# Other wars in outside games

**Plan only.** On 2 January 2027 Andrew said that after the Second World War he probably wants the First World War, Korea, Vietnam and modern wars, and asked which games can take our missions (COC-132). It works like [Air Missions in IL-2](il-2.md) and [ship battles in War on the Sea](war-on-the-sea.md). Terms are in the [glossary](../CONTEXT.md).

Nothing here is set up, bought or tested while the Winter War is being built.

Air and sea battles go to outside games. Tanks and infantry stay in our own.

## Which game for which war

| War | Air | Ships | Submarines |
| --- | --- | --- | --- |
| World War I | **IL-2 Flying Circus** | [None](#what-stays-with-our-own-rules) | [None](#what-stays-with-our-own-rules) |
| World War II | **[IL-2 1946](il-2.md)** | **[War on the Sea](war-on-the-sea.md)** | **[Silent Hunter III](war-on-the-sea.md#submarines-and-destroyers-in-the-atlantic)**, German U-boats only |
| Korea | **IL-2 Korea** | [Not needed](#what-stays-with-our-own-rules) | [Not needed](#what-stays-with-our-own-rules) |
| Vietnam | **Sea Power**, with [a mod to fly the aircraft](#flying-over-vietnam) | **Sea Power** | **Sea Power** |
| Modern | **DCS** | **Sea Power**, with [a mod for the US Navy from 1991 on](https://steamcommunity.com/sharedfiles/filedetails/?id=3390330875) | **Sea Power**, with [a mod for modern American submarines](https://steamcommunity.com/workshop/filedetails/?id=3433957933) |

Bold means both halves are documented: a mission file goes in, and a result comes out.

The games have to be simulators. Andrew left out Command: Modern Operations for that reason, and Rule the Waves 3 is out for the same one: both are played on a map from above.

## Flying over Vietnam

Andrew chose Sea Power over DCS for the flights on 2 January 2027, until DCS has a good map. DCS has no map of Vietnam, and its [stand-ins](https://forum.dcs.world/topic/380376-vietnam-map-stand-in/) are maps of other places, such as the Caucasus, the Marianas and Kola.

- **Flying:** the free mod [Direct Flight](https://steamcommunity.com/sharedfiles/filedetails/?id=3827181796) lets the player fly planes and helicopters with the mouse, as in War Thunder, or with a joystick. The view is from outside the aircraft; its author has switched the cockpit view off for now.
- **The place:** players have made missions over North Vietnam, such as [a strike on an airfield](https://steamcommunity.com/sharedfiles/filedetails/?id=3365959120) and [dogfights at Hanoi](https://steamcommunity.com/sharedfiles/filedetails/?id=3368291077).
- **The result:** sp-cli, which reads it, and Direct Flight both run on the mod loader Keel. Keel [runs mods for the older loader, Anchor Chain, side by side](https://steamcommunity.com/sharedfiles/filedetails/?id=3835527459), and Direct Flight names [only other flying mods](https://steamcommunity.com/sharedfiles/filedetails/?id=3827181796) as ones it clashes with. sp-cli lists [every unit with whether it is destroyed](https://github.com/SEARATS/sp-cli), and has to read it before the player returns to the main menu.

## What stays with our own rules

- **Korea, ships:** the only battle between warships that was found is [on 2 July 1950](https://history.navy.mil/research/library/online-reading-room/title-list-alphabetically/e/essay-on-naval-battles-of-the-korean-war.html), three Allied ships against six North Korean boats. Otherwise ships shelled the coast and hunted small supply craft.
- **Korea, submarines:** American ones [scouted and landed raiders](https://archive.navalsubleague.org/1994/u-s-submarine-operations-during-the-korean-war), and no submarine battle was found.
- **World War I, ships:** no game does both halves. Ultimate Admiral: Dreadnoughts keeps [its ships as text](https://steamcommunity.com/app/1069660/discussions/0/592895271730416481/), but players [can't save during a battle](https://steamcommunity.com/app/1069660/discussions/0/3320862598756355157/), and no result file was found. A [Gallipoli mod for War on the Sea](https://steamcommunity.com/app/1280780/discussions/3/598531396876767593/) was begun in July 2025 and isn't out.
- **World War I, submarines:** the mod Wolves of the Kaiser for Silent Hunter 4 is the only one found, and no finished release of it.

## What is known

| Game | Mission in | Result out |
| --- | --- | --- |
| DCS | [pydcs](https://pypi.org/project/pydcs/) writes the file | [DCS Liberation](https://github.com/dcs-liberation/dcs_liberation/wiki/Getting-started) records the events |
| IL-2 Flying Circus | [Text files](https://sites.google.com/view/il2-great-battles-emg) | [A text log](https://forum.il2sturmovik.com/topic/92528-pwcg-for-flying-circus/) |
| IL-2 Korea | [CDG](https://github.com/luftmanu123-tech/CDG2) writes single-player missions | CDG reads kills, ground targets and losses from the game's text log |
| Sea Power | [.ini files](https://steamcommunity.com/app/1286220/discussions/0/592885093126668472), loaded by [sp-cli](https://github.com/SEARATS/sp-cli) | sp-cli gives every unit and whether it is destroyed, through a mod in the game |
| War on the Sea | [Text files](https://steamcommunity.com/app/1280780/discussions/3/2952662888292179417/) | The player saves the battle before leaving it; the save is text with [one line for each ship](https://steamcommunity.com/app/1280780/discussions/3/2952662888292179417/) |
| Cold Waters | [Three text files a mission](https://combatace.com/forums/topic/91455-modding-guide-creating-custom-content-for-cold-waters-by-killerfish-games-cold-waters/) | None found |

## Why tanks stay here

Infantry, guns, mines, Supply and Morale decide a tank battle together, and this game simulates all of them. No tank game was found that covers all the wars, takes our missions and gives back a result.

## Steps, after the Winter War

1. **One Sea Power test battle** over Vietnam, flown with Direct Flight and read with sp-cli
2. **One DCS test mission** for the modern wars, with the aircraft and maps that come free
3. **One description of a battle and one of its result,** shared by all outside games. Each game gets its own translator.
4. **The game of each war,** when that war is built
