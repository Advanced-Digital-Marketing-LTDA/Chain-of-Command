# Every link between the levels

What should lead to what, and whether it has in 30 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 31

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 835 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 16 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 7957 |
| Platoon: attacks | Company: runs short of rounds | 0 of 645 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 645 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 86 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 20 |
| Soviet commander: the guns fire | Squad: its leader falls | 0 of 178 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 178 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 60 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 141 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 24 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 25 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 27009 |
| Company: goes back | Platoon: its leader tells the squads | 0 of 345 |
| Company: goes back | Soviet commander: a truck is lost | 0 of 345 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 32 |
| Branch General: the War begins | Company: reaches its first place | 0 of 28 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6308 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 719 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 28 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6308 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 5 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 5 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 5 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 115 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 342

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 994 of 1183 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 155 of 1183 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 66 of 69 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 3 of 69 |
| Branch General: calls for shells | Branch General: the guns fire | 801 of 802 |
| Branch General: the guns fire | Soviet group: lose men | 645 of 835 |
| Branch General: the guns fire | Soviet group: lose Morale | 665 of 835 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 3 of 835 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 135 of 835 |
| Branch General: the guns get shells | Branch General: the guns fire | 138 of 680 |
| Branch General: sends engineers | Company: the engineers arrive | 257 of 306 |
| Branch General: sends engineers | Platoon: the engineers arrive | 44 of 306 |
| Branch General: sends a radio or its man | Company: the radio works again | 561 of 582 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 11 of 582 |
| Branch General: sends the reserve | Platoon: new men arrive | 11 of 14 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 39 of 40 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 40 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 40 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 5 of 40 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 592 of 40013 |
| Branch General: reads of enemies | Branch General: calls for shells | 789 of 12255 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 294 of 333 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 570 of 780 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 72 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 14 of 571 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1829 of 40013 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 40013 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 1 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Trust changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Standing changes | 99 of 120 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 9 of 120 |
| Branch General: the day ends | Squad: its leader's Standing changes | 9 of 120 |
| Branch General: the day ends | Branch General: a side wins | 21 of 120 |
| Branch General: the day ends | Branch General: the next day begins | 99 of 120 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 99 of 99 |
| Branch General: a day begins | Branch General: sends the day's Orders | 96 of 99 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 99 |
| Branch General: a day begins | Branch General: the day ends | 86 of 99 |
| Branch General: a day begins | Soviet commander: makes a plan | 99 of 99 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 10 of 99 |
| Branch General: a day begins | Company: a radio breaks by itself | 84 of 99 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 5 of 99 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 86 of 99 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2085 of 2873 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 680 of 2873 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 47 of 2873 |
| Branch General: a truck is lost | Company: runs short | 2 of 51 |
| Branch General: the War begins | Soviet commander: makes a plan | 28 of 28 |
| Branch General: the War begins | Branch General: sends the first Orders | 17 of 28 |
| Company: an Order arrives | Company: reaches the place | 644 of 1118 |
| Company: an Order arrives | Company: its commander refuses | 21 of 1118 |
| Company: an Order arrives | Company: goes back | 275 of 1118 |
| Company: an Order arrives | Company: confirms it | 1088 of 1118 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 64 of 71 |
| Company: an Order arrives | Platoon: attacks | 146 of 1118 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 427 of 1118 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 50 of 1118 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 10 of 1118 |
| Company: passes on an Order | Platoon: the Order arrives | 12 of 14 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 1 of 14 |
| Company: a Runner takes an Order | Company: the Order arrives | 123 of 155 |
| Company: a Runner takes an Order | Company: the Order is lost | 27 of 155 |
| Company: its commander refuses | Company: the commander's Standing falls | 13 of 21 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 21 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 200 of 303 |
| Company: its commander's Standing falls | Branch General: removes them | 22 of 211 |
| Company: goes back | Company: writes about it | 303 of 345 |
| Company: goes back | Company: reaches the place | 177 of 345 |
| Company: goes back | Platoon: is attacked where it went | 148 of 345 |
| Company: goes back | Company: tells the player's platoon to go back | 4 of 345 |
| Company: reaches a place | Company: writes about it | 824 of 824 |
| Company: writes a Report | Branch General: reads it | 39088 of 40240 |
| Company: writes a Report | Company: the Report is lost | 883 of 40240 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 499 of 40240 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 30 of 331 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 748 of 851 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 351 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 351 |
| Company: a wire is cut | Company: its Reports go by Runner | 265 of 315 |
| Company: a wire is cut | Company: its Orders come by Runner | 8 of 315 |
| Company: a wire is cut | Company: it is mended | 219 of 315 |
| Company: its radio is lost | Company: its Reports go by Runner | 638 of 736 |
| Company: its radio is lost | Company: its Orders come by Runner | 58 of 736 |
| Company: its radio is lost | Company: it works again | 126 of 736 |
| Company: engineers arrive | Company: the wire is mended | 162 of 257 |
| Company: engineers arrive | Company: a bunker is rebuilt | 75 of 257 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 244 of 257 |
| Company: a bunker is rebuilt | Company: the engineers go back | 58 of 241 |
| Company: the wire is mended | Company: the engineers go back | 96 of 220 |
| Company: sends a Patrol | Company: writes what it saw | 64 of 64 |
| Company: sends a Patrol | Company: raids Soviets who rest | 13 of 64 |
| Company: sends a Patrol | Company: the Patrol is caught | 12 of 64 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 64 of 64 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 13 of 13 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 13 of 13 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 10 of 13 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 25 of 25 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 22 of 25 |
| Company: gets supplies | Platoon: gets new men | 1155 of 2090 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 16 of 2090 |
| Company: gets supplies | Company: has enough again | 31 of 2090 |
| Company: gets supplies | Company: runs short later | 31 of 2090 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6414 of 7957 |
| Platoon: is attacked | Platoon: loses Morale | 6281 of 7957 |
| Platoon: is attacked | Soviet group: lose men | 6562 of 7957 |
| Platoon: is attacked | Soviet group: lose tanks | 1071 of 7957 |
| Platoon: is attacked | Soviet group: lose Morale | 6520 of 7957 |
| Platoon: is attacked | Squad: loses men or Morale | 65 of 7957 |
| Platoon: is attacked | Squad: runs | 12 of 7957 |
| Platoon: is attacked | Platoon: a bunker is lost | 776 of 7957 |
| Platoon: is attacked | Company: a wire is cut | 315 of 7957 |
| Platoon: is attacked | Platoon: its own wire is cut | 15 of 7957 |
| Platoon: is attacked | Platoon: its radio is lost | 6 of 7957 |
| Platoon: is attacked | Platoon: its leader falls | 13 of 7957 |
| Platoon: is attacked | Platoon: the fight ends | 7285 of 7957 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4149 of 7957 |
| Platoon: attacks | Soviet group: lose men or Morale | 418 of 645 |
| Platoon: attacks | Platoon: loses men or Morale | 616 of 645 |
| Platoon: attacks | Platoon: the fight ends | 628 of 645 |
| Platoon: is attacked | Soviet group: run short of rounds | 12 of 7957 |
| Platoon: loses men | Platoon: men run | 5934 of 15723 |
| Platoon: loses Morale | Platoon: men run | 13340 of 48760 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 348 of 48760 |
| Platoon: loses men | Company: goes back without an Order | 3174 of 15723 |
| Platoon: loses men | Company: its commander's Trust changes | 2488 of 15723 |
| Platoon: loses men | Company: writes how many | 8583 of 15723 |
| Platoon: loses men | Company: the radio or its man is lost | 3776 of 15723 |
| Platoon: loses men | Branch General: the day ends worse | 4155 of 15723 |
| Platoon: men run | Platoon: fewer are left to fight | 2576 of 3350 |
| Platoon: runs | Platoon: others in the company lose Morale | 595 of 719 |
| Platoon: runs | Platoon: the rest of the company runs | 62 of 719 |
| Platoon: runs | Company: writes about it | 714 of 719 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 593 of 719 |
| Platoon: surrenders | Company: writes about it | 124 of 126 |
| Platoon: surrenders | Platoon: loses its men | 86 of 126 |
| Platoon: beats off an attack | Platoon: gains Morale | 3999 of 4000 |
| Platoon: beats off an attack | Soviet group: retreat | 3875 of 4000 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 88 of 4000 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 17 of 4000 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1115 of 4000 |
| Platoon: a fight ends | Company: writes about it | 5509 of 8343 |
| Platoon: loses its position | Platoon: loses Morale | 654 of 2238 |
| Platoon: loses its position | Soviet group: gain Morale | 2226 of 2238 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 76 of 2238 |
| Platoon: loses its position | Platoon: goes back to its post later | 976 of 2238 |
| Platoon: strikes back at once | Platoon: the second fight ends | 429 of 446 |
| Platoon: goes back to its post | Platoon: is attacked there | 252 of 1942 |
| Platoon: loses a bunker | Platoon: the fight ends | 940 of 1028 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 130 of 266 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 189 of 266 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 20 of 266 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 86 of 86 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 56 of 86 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 65 of 86 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 7 of 80 |
| Platoon: an Order arrives | Platoon: writes back | 67 of 80 |
| Platoon: an Order arrives | Platoon: goes back | 3 of 80 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 2 of 4 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 2 of 4 |
| Platoon: writes a Report | Branch General: reads it | 903 of 940 |
| Platoon: writes a Report | Platoon: the Report is lost | 12 of 940 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 12 of 161 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 2 of 4 |
| Platoon: its leader commands a squad | Squad: does it | 657 of 1663 |
| Platoon: its leader commands a squad | Squad: refuses | 465 of 1663 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 60 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 24 of 54 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 62 of 70 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 21 of 22 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 1 of 22 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 608 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 34 of 55 |
| Platoon: its wire is cut | Platoon: it is mended | 44 of 55 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 19 of 22 |
| Platoon: its radio is lost | Platoon: it works again | 12 of 22 |
| Platoon: engineers arrive | Platoon: the wire is mended | 44 of 44 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 44 of 44 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 5 of 21 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 16 of 21 |
| Platoon: new men arrive | Platoon: there are more of them | 19 of 19 |
| Platoon: new men arrive | Squad: gets some of them | 18 of 19 |
| Platoon: goes back | Platoon: writes about it | 9 of 9 |
| Squad: loses men | Platoon: loses them too | 262 of 263 |
| Squad: loses Morale | Platoon: loses Morale too | 751 of 2432 |
| Squad: loses men or Morale | Squad: runs | 149 of 4189 |
| Squad: loses men or Morale | Platoon: goes back | 8 of 4189 |
| Squad: loses men or Morale | Platoon: writes about it | 104 of 4189 |
| Squad: runs | Platoon: fewer are left to fight | 18 of 20 |
| Squad: an Order arrives | Squad: its leader answers | 10 of 21 |
| Squad: its leader answers | Squad: their Standing changes | 58 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 608 of 612 |
| Squad: its leader writes a Report | Squad: the Report is lost | 4 of 612 |
| Squad: its leader lies | Squad: their Standing falls | 17 of 87 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 8 of 11 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 3 of 11 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 99 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 24 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 86 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 24 of 634 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 55 of 178 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 56 of 178 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 973 of 1824 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 634 of 1824 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 48 of 1824 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6308 of 6308 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1885 of 6308 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1264 of 6308 |
| Soviet group: gather | Soviet group: set out to attack | 5203 of 5796 |
| Soviet group: move | Company: writes that it sees them | 4275 of 27009 |
| Soviet group: attack | Platoon: is attacked | 4109 of 5305 |
| Soviet group: attack | Soviet group: take a Strategic Point | 89 of 5305 |
| Soviet group: move | Branch General: a truck is lost | 34 of 27009 |
| Soviet group: attack | Soviet group: hold what they took | 550 of 5305 |
| Soviet group: move | Platoon: its anti-tank gun fires | 262 of 27009 |
| Soviet group: move | Soviet group: their tanks shell someone | 2632 of 27009 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 641 of 27009 |
| Soviet group: move | Soviet group: a group joins another | 1467 of 27009 |
| Soviet group: move | Company: meets them on a Patrol | 13 of 27009 |
| Soviet group: move | Squad: loses men or Morale to them | 857 of 27009 |
| Soviet group: move | Squad: runs | 94 of 27009 |
| Soviet group: hold a place | Platoon: attacks them | 82 of 657 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17512 of 34697 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2725 of 34697 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1362 of 5320 |
| Soviet group: retreat | Soviet group: leave | 3666 of 5320 |
| Soviet group: wait | Soviet group: gather again | 4532 of 6222 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 843 of 856 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 22 of 856 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 115 of 115 |
| Soviet group: surrender | Soviet group: lose their men | 92 of 92 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 929 of 19729 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 14799 of 19729 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 38 of 19729 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 137 of 141 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 51 of 141 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 141 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 94 of 141 |
| Soviet group: get supplies | Soviet group: run short later | 13 of 13169 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 1 of 1 |
| Branch General: the War begins | Platoon: its Morale settles | 28 of 28 |
| Branch General: the War begins | Squad: its Morale settles | 13 of 28 |
| Branch General: the War begins | Company: writes for the first time | 28 of 28 |
| Branch General: the War begins | Company: a radio breaks by itself | 25 of 28 |
| Branch General: the War begins | Platoon: its leader tells the squads | 5 of 28 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 4 of 120 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 2 of 120 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17749 of 40240 |
| Company: goes back | Platoon: those who ran come back to it | 113 of 345 |
| Platoon: gains Morale | Platoon: goes back to its post | 1927 of 19503 |
| Platoon: loses men | Platoon: the radio or its man is lost | 140 of 15723 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 363 of 7957 |
| Platoon: is attacked | Platoon: men run | 1700 of 7957 |
| Platoon: is attacked | Squad: its leader falls | 8 of 7957 |
| Platoon: is attacked | Platoon: its leader tells the squads | 2 of 7957 |
| Platoon: attacks | Soviet group: their tanks shell it | 311 of 645 |
| Platoon: a fight ends | Platoon: its Morale settles | 5117 of 8343 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3694 of 8343 |
| Platoon: a fight ends | Platoon: is attacked again | 765 of 8343 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 24 of 8343 |
| Platoon: a fight ends | Platoon: goes back to its post | 1221 of 8343 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8343 |
| Platoon: a fight ends | Soviet commander: calls for shells | 609 of 8343 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 543 of 8343 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 237 of 8343 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 63 of 126 |
| Platoon: another leader takes over | Squad: gets another leader too | 3 of 32 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 1800 of 4189 |
| Squad: its leader lies | Platoon: punishes them | 8 of 87 |
| Squad: its leader answers an Order | Platoon: punishes them | 10 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1118 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6308 of 6308 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6308 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6308 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6308 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6308 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 183 of 6308 |
| Soviet group: move | Soviet group: move on | 20898 of 27009 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 147 of 27009 |
| Soviet group: move | Soviet group: their tanks go on alone | 115 of 27009 |
| Soviet group: move | Soviet group: take a Strategic Point | 132 of 27009 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 19 of 27009 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1244 of 27009 |
| Soviet group: move | Platoon: is attacked where they are | 4279 of 27009 |
| Soviet group: move | Platoon: its leader falls | 197 of 27009 |
| Soviet group: move | Squad: its leader falls | 188 of 27009 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 9 of 835 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 22 of 1118 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1096 of 1118 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 6 of 1118 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1183 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 220 of 1118 |
| Company: goes back | Company: goes no further, because it is thrown back | 160 of 345 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 714 of 8343 |
| Company: goes back | Platoon: takes a Strategic Point there | 2 of 345 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 7 of 1942 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1942 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 1942 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 8 of 719 |
| Platoon: gets supplies | Platoon: its leader asks for more | 4 of 19 |
| Platoon: attacks | Platoon: men run | 117 of 645 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 45 of 7957 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 190 of 15723 |
| Platoon: loses men | Platoon: goes back | 22 of 15723 |
| Platoon: loses Morale | Platoon: goes back | 25 of 48760 |
| Platoon: is attacked | Platoon: goes back | 7 of 7957 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 26 of 34697 |
| Soviet group: move | Platoon: attacks them where they are | 147 of 27009 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13169 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 115 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 115 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 10 of 28 |
| Soviet group: move | Platoon: men leave their line when they are too close | 227 of 27009 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 1 of 8343 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 40 of 27009 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 1 of 8343 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 2 of 2191 |
| Company: obeys once its commander is punished | Company: goes back | 1 of 5 |
| Company: obeys once its commander is punished | Platoon: attacks | 1 of 5 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 1 of 5 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 3 of 115 |
| Soviet group: tanks go on alone | Soviet group: they move | 108 of 115 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 107 of 115 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 15 of 115 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 12 of 115 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 71 of 115 |
