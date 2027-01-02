# Playing a special mission in Arma

**Plan only.** On 2 January 2027 Andrew asked for [special missions](new-ways-to-fight.md#special-missions) that can also be played in Arma (COC-137, phase 4). It works like [Air Missions in IL-2](il-2.md). Our own first person stays the normal way to play them, and Arma is an option beside it. Terms are in the [glossary](../CONTEXT.md).

## Which Arma

**Arma 3 first.** Free mods already have both armies of 1939 and winter maps of real battlefields. What it lacks is skis.

| | Arma 3 | Arma Reforger |
| --- | --- | --- |
| Finns and Soviets of 1939 | Yes, in [Northern Fronts](https://steamcommunity.com/sharedfiles/filedetails/?id=1507586063), with their weapons, uniforms and vehicles | No Finnish army of the time found, only [two Finnish guns](https://reforger.armaplatform.com/workshop/6984077BC2BD78DC). The [Red Army](https://reforger.armaplatform.com/workshop/696D2789DA813345) is there |
| Men on skis | No working mod found. Players [asked for one](https://forums.bohemia.net/forums/topic/228855-alpine-skiing-script-mod/) and got no answer | Yes, for the player, in two early mods |
| Real places in winter | [Summa, the Raate road, Suursaari and Ihantala](https://steamcommunity.com/sharedfiles/filedetails/?id=1630816076) | [Kuhmo](https://reforger.armaplatform.com/workshop/65FF30DDD0B458BA) and the [Raate road](https://reforger.armaplatform.com/workshop/696700F62DC6F638). [Winterize Terrain](https://reforger.armaplatform.com/workshop/6088438E8ED8BB2A) puts snow on maps |
| A mission from our game | Text files | A mod of our own that reads our file |
| A result for our game | A text log | A file that the same mod writes |
| Linux, through Proton | [Gold](https://caniplayonlinux.com/games/arma-3/) | [Gold](https://gamingpcguru.com/arma-reforger-on-linux-status/) |

Reforger is worth another look once somebody makes the Finnish army of 1939 for it. [Arma 4](https://www.pcgamesn.com/arma-4/guide) is announced for 2027.

## Skis

**In Reforger** there are two mods, both new:

- [SWAF Gears](https://reforger.armaplatform.com/workshop/FA44F39117409589) (December 2026) has white wooden skis with poles. They are carried on the back and put on. The player walks with the weapon in hand, and skis with the poles out and the weapon away. They are slow off the snow.
- [Military Ski Mobility System](https://reforger.armaplatform.com/workshop/A3D01D3FA6ACA4EB/changelog) (November 2026) has speed that follows the slope, falls and jumps, at about 11 km/h on the flat.

Neither says that soldiers of the computer can use them.

**In Arma 3** the exported mission has to bring its own skiing:

- **Speed:** a script makes a man on snow [move faster](https://community.bistudio.com/wiki/setAnimSpeedCoef). Whether it works on the computer's soldiers too is for the test.
- **The look:** men run instead of gliding. Real skiing needs a mod of our own with new animations, and comes only if the test shows that the rest is worth it.

## Missions that exist already

All are for Arma 3 and need Northern Fronts. No men on skis are mentioned in any of them.

| Mission | What it is |
| --- | --- |
| [1940: The Winter War](https://steamcommunity.com/sharedfiles/filedetails/?id=1641737427) (2019) | One player leads a small Finnish unit through the Soviet lines in February 1940, and kills an officer. It is the closest to our special missions |
| [Battle of Summa](https://steamcommunity.com/sharedfiles/filedetails?id=1697980323) (2019) | The player is a Finnish sergeant |
| [KP Liberation Winter War 1939](https://steamcommunity.com/sharedfiles/filedetails/?id=2234289736) (2020, updated 2022) | A campaign of several weeks for up to 41 players |

## How it plays

1. The commander orders a special mission as always, and the player chooses to play it in Arma.
2. This game stops the clock and writes the mission.
3. Arma starts with it. It can [open a mission by itself](https://community.bistudio.com/wiki/Arma_3_Startup_Parameters) when it starts.
4. The player plays it there.
5. This game reads the log, and what happened there happened here.

## What goes into the mission

An Arma 3 mission is a folder of [text files](https://community.bistudio.com/wiki/SQM) and scripts.

| In the mission | From this game |
| --- | --- |
| The team, man by man | The soldiers who were sent, with their weapons, rounds, Charges and skill |
| The enemy | The men, guns and vehicles that really stand in the area, with their patrols and sentries |
| The target | The bridge, depot, radio, gun or headquarters of the Order |
| Date, hour, clouds, fog and [snowfall](https://community.bohemia.net/wiki/setRain) | The clock and the [weather](weather.md) |
| How easily a man is [seen and heard](https://community.bistudio.com/wiki/setUnitTrait) | His fieldcraft |
| The way in and out | The plan of the mission |

**The ground** is the limit on copying a mission one to one. Arma can't take our ground from a file: a map is built by hand in its tools. So a mission goes to Arma only where a map of the real place exists, and the choice isn't shown anywhere else. Within that map, units stand at their real places.

| Place | Map |
| --- | --- |
| Summa | 6 by 6 km, winter |
| Raate road | 16 by 16 km, winter. Its makers call it very unfinished |
| [Kuhmo](https://steamcommunity.com/sharedfiles/filedetails/?id=3629033087) | 16 by 16 km, from Finnish height data. No winter version found |

## What comes back

Our script in the mission notes [who was killed and by whom](https://community.bistudio.com/wiki/Arma_3:_Mission_Event_Handlers), what was destroyed and how the mission ended, and writes it to [Arma's log](https://community.bistudio.com/wiki/diag_log), a text file.

- **Men** who fell there are dead here, on both sides.
- **Targets** destroyed there are destroyed here.
- **Rounds and Charges** used there are gone.
- **Time** goes on by as long as the mission took.
- **The Report** follows the rules of every other special mission.
- **A log that is missing, or belongs to another mission,** changes nothing. The game says what is wrong, and the player plays again or leaves the mission to the rules.

## Which missions fit

All of them, [clearing buildings and bunkers](new-ways-to-fight.md#going-into-buildings-and-bunkers) included, wherever a map of the place exists. Andrew, who has played a lot of Arma, says that the AI walking through walls is a glitch that patches and mods have solved. One such mod is [Enhanced Movement AI](https://steamcommunity.com/sharedfiles/filedetails/?id=3716471521) (September 2026): it puts a man who crosses a wall back on the right side, and lets the AI open doors and climb through windows.

## Steps

1. **One test mission, written by hand:** a raid on a Soviet camp at Summa with 8 men. It answers the questions below.
2. **Writing the mission** from a special mission, after [special missions](new-ways-to-fight.md#special-missions) themselves are built
3. **Reading the log** and applying it
4. **The button** and the screens around it
5. **Another look** at Reforger and Arma 4

## What the test has to answer

- Do Northern Fronts and its maps, last updated in 2024 and 2020, still run together?
- Does faster movement feel like skiing, and do the computer's soldiers keep up?
- Where is the log when Arma runs on Linux through Proton, and is it complete for one player?
- Does the computer's side notice men by night, in snowfall and in the woods about as it does in our own rules?

## What it needs

- [Arma 3](https://store.steampowered.com/app/107410/), $29.99 without a sale
- Free from the Steam Workshop: Northern Fronts, Northern Fronts Terrains, [CUP Terrains Core](https://steamcommunity.com/sharedfiles/filedetails/?id=583496184) and [IFA3](https://steamcommunity.com/workshop/filedetails/?id=660460283), and Enhanced Movement AI for missions in buildings

The player gets the mods from the Workshop. This game gives out only its own mission files.

## Chosen by Claude

Andrew hasn't confirmed these: Arma 3 before Reforger, no choice of Arma where no map of the place exists, and the clock that stops while the player is in Arma.

## Age of the sources

Nothing from the past six months was found about Winter War mods and missions for Arma 3, so those sources are from 2016 to March 2026. Bohemia's pages about missions, scripts and logs carry no date. What is said about Reforger's skis is from November and December 2026. Nothing here has been tried in either game.
