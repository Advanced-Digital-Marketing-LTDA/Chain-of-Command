# Every link between the levels

What should lead to what, and whether it has in 30 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 32

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 836 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 16 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 7904 |
| Platoon: attacks | Company: runs short of rounds | 0 of 647 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 647 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 84 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 23 |
| Soviet commander: the guns fire | Squad: its leader falls | 0 of 198 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 198 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 61 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 137 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 24 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 25 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 27096 |
| Company: goes back | Platoon: its leader tells the squads | 0 of 341 |
| Company: goes back | Soviet commander: a truck is lost | 0 of 341 |
| Branch General: the War begins | Company: reaches its first place | 0 of 28 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6311 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6311 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 704 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 28 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6311 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 5 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 5 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 5 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 125 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 125 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 343

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 988 of 1171 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 155 of 1171 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 67 of 76 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 9 of 76 |
| Branch General: calls for shells | Branch General: the guns fire | 800 of 801 |
| Branch General: the guns fire | Soviet group: lose men | 648 of 836 |
| Branch General: the guns fire | Soviet group: lose Morale | 668 of 836 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 3 of 836 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 137 of 836 |
| Branch General: the guns get shells | Branch General: the guns fire | 137 of 682 |
| Branch General: sends engineers | Company: the engineers arrive | 255 of 306 |
| Branch General: sends engineers | Platoon: the engineers arrive | 44 of 306 |
| Branch General: sends a radio or its man | Company: the radio works again | 558 of 578 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 12 of 578 |
| Branch General: sends the reserve | Platoon: new men arrive | 14 of 17 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 41 of 42 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 42 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 42 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 5 of 42 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 592 of 39855 |
| Branch General: reads of enemies | Branch General: calls for shells | 788 of 12304 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 294 of 329 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 566 of 774 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 68 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 17 of 549 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1840 of 39855 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 39855 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 2 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Trust changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Standing changes | 99 of 120 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 9 of 120 |
| Branch General: the day ends | Squad: its leader's Standing changes | 8 of 120 |
| Branch General: the day ends | Branch General: a side wins | 21 of 120 |
| Branch General: the day ends | Branch General: the next day begins | 99 of 120 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 99 of 99 |
| Branch General: a day begins | Branch General: sends the day's Orders | 96 of 99 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 99 |
| Branch General: a day begins | Branch General: the day ends | 86 of 99 |
| Branch General: a day begins | Soviet commander: makes a plan | 99 of 99 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 8 of 99 |
| Branch General: a day begins | Company: a radio breaks by itself | 84 of 99 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 5 of 99 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 86 of 99 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2093 of 2886 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 682 of 2886 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 49 of 2886 |
| Branch General: a truck is lost | Company: runs short | 2 of 53 |
| Branch General: the War begins | Soviet commander: makes a plan | 28 of 28 |
| Branch General: the War begins | Branch General: sends the first Orders | 17 of 28 |
| Company: an Order arrives | Company: reaches the place | 636 of 1112 |
| Company: an Order arrives | Company: its commander refuses | 24 of 1112 |
| Company: an Order arrives | Company: goes back | 270 of 1112 |
| Company: an Order arrives | Company: confirms it | 1082 of 1112 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 68 of 75 |
| Company: an Order arrives | Platoon: attacks | 146 of 1112 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 415 of 1112 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 49 of 1112 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 9 of 1112 |
| Company: passes on an Order | Platoon: the Order arrives | 6 of 12 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 6 of 12 |
| Company: a Runner takes an Order | Company: the Order arrives | 123 of 155 |
| Company: a Runner takes an Order | Company: the Order is lost | 27 of 155 |
| Company: its commander refuses | Company: the commander's Standing falls | 16 of 24 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 24 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 196 of 299 |
| Company: its commander's Standing falls | Branch General: removes them | 24 of 210 |
| Company: goes back | Company: writes about it | 299 of 341 |
| Company: goes back | Company: reaches the place | 172 of 341 |
| Company: goes back | Platoon: is attacked where it went | 142 of 341 |
| Company: goes back | Company: tells the player's platoon to go back | 3 of 341 |
| Company: reaches a place | Company: writes about it | 811 of 811 |
| Company: writes a Report | Branch General: reads it | 38964 of 40119 |
| Company: writes a Report | Company: the Report is lost | 878 of 40119 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 493 of 40119 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 33 of 331 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 748 of 853 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 369 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 369 |
| Company: a wire is cut | Company: its Reports go by Runner | 265 of 314 |
| Company: a wire is cut | Company: its Orders come by Runner | 10 of 314 |
| Company: a wire is cut | Company: it is mended | 214 of 314 |
| Company: its radio is lost | Company: its Reports go by Runner | 637 of 729 |
| Company: its radio is lost | Company: its Orders come by Runner | 58 of 729 |
| Company: its radio is lost | Company: it works again | 122 of 729 |
| Company: engineers arrive | Company: the wire is mended | 157 of 255 |
| Company: engineers arrive | Company: a bunker is rebuilt | 77 of 255 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 245 of 255 |
| Company: a bunker is rebuilt | Company: the engineers go back | 63 of 244 |
| Company: the wire is mended | Company: the engineers go back | 89 of 215 |
| Company: sends a Patrol | Company: writes what it saw | 68 of 68 |
| Company: sends a Patrol | Company: raids Soviets who rest | 11 of 68 |
| Company: sends a Patrol | Company: the Patrol is caught | 10 of 68 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 68 of 68 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 11 of 11 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 11 of 11 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 8 of 11 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 21 of 21 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 20 of 21 |
| Company: gets supplies | Platoon: gets new men | 1152 of 2098 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 11 of 2098 |
| Company: gets supplies | Company: has enough again | 31 of 2098 |
| Company: gets supplies | Company: runs short later | 31 of 2098 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6354 of 7904 |
| Platoon: is attacked | Platoon: loses Morale | 6226 of 7904 |
| Platoon: is attacked | Soviet group: lose men | 6542 of 7904 |
| Platoon: is attacked | Soviet group: lose tanks | 1060 of 7904 |
| Platoon: is attacked | Soviet group: lose Morale | 6501 of 7904 |
| Platoon: is attacked | Squad: loses men or Morale | 71 of 7904 |
| Platoon: is attacked | Squad: runs | 15 of 7904 |
| Platoon: is attacked | Platoon: a bunker is lost | 790 of 7904 |
| Platoon: is attacked | Company: a wire is cut | 314 of 7904 |
| Platoon: is attacked | Platoon: its own wire is cut | 12 of 7904 |
| Platoon: is attacked | Platoon: its radio is lost | 7 of 7904 |
| Platoon: is attacked | Platoon: its leader falls | 13 of 7904 |
| Platoon: is attacked | Platoon: the fight ends | 7241 of 7904 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4216 of 7904 |
| Platoon: attacks | Soviet group: lose men or Morale | 420 of 647 |
| Platoon: attacks | Platoon: loses men or Morale | 616 of 647 |
| Platoon: attacks | Platoon: the fight ends | 629 of 647 |
| Platoon: is attacked | Soviet group: run short of rounds | 12 of 7904 |
| Platoon: loses men | Platoon: men run | 5859 of 15664 |
| Platoon: loses Morale | Platoon: men run | 13264 of 48657 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 351 of 48657 |
| Platoon: loses men | Company: goes back without an Order | 3137 of 15664 |
| Platoon: loses men | Company: its commander's Trust changes | 2499 of 15664 |
| Platoon: loses men | Company: writes how many | 8671 of 15664 |
| Platoon: loses men | Company: the radio or its man is lost | 3730 of 15664 |
| Platoon: loses men | Branch General: the day ends worse | 4147 of 15664 |
| Platoon: men run | Platoon: fewer are left to fight | 2541 of 3299 |
| Platoon: runs | Platoon: others in the company lose Morale | 586 of 704 |
| Platoon: runs | Platoon: the rest of the company runs | 59 of 704 |
| Platoon: runs | Company: writes about it | 699 of 704 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 580 of 704 |
| Platoon: surrenders | Company: writes about it | 121 of 123 |
| Platoon: surrenders | Platoon: loses its men | 85 of 123 |
| Platoon: beats off an attack | Platoon: gains Morale | 3992 of 3994 |
| Platoon: beats off an attack | Soviet group: retreat | 3873 of 3994 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 84 of 3994 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 24 of 3994 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1115 of 3994 |
| Platoon: a fight ends | Company: writes about it | 5453 of 8292 |
| Platoon: loses its position | Platoon: loses Morale | 657 of 2209 |
| Platoon: loses its position | Soviet group: gain Morale | 2199 of 2209 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 73 of 2209 |
| Platoon: loses its position | Platoon: goes back to its post later | 968 of 2209 |
| Platoon: strikes back at once | Platoon: the second fight ends | 421 of 437 |
| Platoon: goes back to its post | Platoon: is attacked there | 249 of 1917 |
| Platoon: loses a bunker | Platoon: the fight ends | 970 of 1054 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 130 of 268 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 195 of 268 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 20 of 268 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 84 of 84 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 56 of 84 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 65 of 84 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 5 of 81 |
| Platoon: an Order arrives | Platoon: writes back | 67 of 81 |
| Platoon: an Order arrives | Platoon: goes back | 3 of 81 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 8 of 15 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 6 of 15 |
| Platoon: writes a Report | Branch General: reads it | 869 of 920 |
| Platoon: writes a Report | Platoon: the Report is lost | 24 of 920 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 24 of 137 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 2 of 3 |
| Platoon: its leader commands a squad | Squad: does it | 657 of 1658 |
| Platoon: its leader commands a squad | Squad: refuses | 474 of 1658 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 66 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 26 of 56 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 68 of 74 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 25 of 27 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 1 of 27 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 656 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 30 of 55 |
| Platoon: its wire is cut | Platoon: it is mended | 44 of 55 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 21 of 25 |
| Platoon: its radio is lost | Platoon: it works again | 13 of 25 |
| Platoon: engineers arrive | Platoon: the wire is mended | 44 of 44 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 44 of 44 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 12 of 26 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 14 of 26 |
| Platoon: new men arrive | Platoon: there are more of them | 19 of 19 |
| Platoon: new men arrive | Squad: gets some of them | 19 of 19 |
| Platoon: goes back | Platoon: writes about it | 11 of 12 |
| Squad: loses men | Platoon: loses them too | 282 of 284 |
| Squad: loses Morale | Platoon: loses Morale too | 822 of 2593 |
| Squad: loses men or Morale | Squad: runs | 139 of 4453 |
| Squad: loses men or Morale | Platoon: goes back | 11 of 4453 |
| Squad: loses men or Morale | Platoon: writes about it | 99 of 4453 |
| Squad: runs | Platoon: fewer are left to fight | 22 of 23 |
| Squad: an Order arrives | Squad: its leader answers | 11 of 25 |
| Squad: its leader answers | Squad: their Standing changes | 51 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 656 of 660 |
| Squad: its leader writes a Report | Squad: the Report is lost | 4 of 660 |
| Squad: its leader lies | Squad: their Standing falls | 17 of 87 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 10 of 15 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 5 of 15 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 99 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 26 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 86 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 28 of 634 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 55 of 198 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 55 of 198 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 973 of 1821 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 634 of 1821 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 49 of 1821 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6311 of 6311 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1851 of 6311 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1264 of 6311 |
| Soviet group: gather | Soviet group: set out to attack | 5216 of 5813 |
| Soviet group: move | Company: writes that it sees them | 4267 of 27096 |
| Soviet group: attack | Platoon: is attacked | 4103 of 5318 |
| Soviet group: attack | Soviet group: take a Strategic Point | 86 of 5318 |
| Soviet group: move | Branch General: a truck is lost | 35 of 27096 |
| Soviet group: attack | Soviet group: hold what they took | 544 of 5318 |
| Soviet group: move | Platoon: its anti-tank gun fires | 264 of 27096 |
| Soviet group: move | Soviet group: their tanks shell someone | 2670 of 27096 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 633 of 27096 |
| Soviet group: move | Soviet group: a group joins another | 1503 of 27096 |
| Soviet group: move | Company: meets them on a Patrol | 12 of 27096 |
| Soviet group: move | Squad: loses men or Morale to them | 950 of 27096 |
| Soviet group: move | Squad: runs | 109 of 27096 |
| Soviet group: hold a place | Platoon: attacks them | 83 of 661 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17484 of 34773 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2787 of 34773 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1389 of 5341 |
| Soviet group: retreat | Soviet group: leave | 3668 of 5341 |
| Soviet group: wait | Soviet group: gather again | 4549 of 6251 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 862 of 875 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 23 of 875 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 125 of 125 |
| Soviet group: surrender | Soviet group: lose their men | 88 of 88 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 941 of 20141 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 14743 of 20141 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 35 of 20141 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 134 of 137 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 49 of 137 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 137 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 92 of 137 |
| Soviet group: get supplies | Soviet group: run short later | 13 of 13259 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 1 of 1 |
| Branch General: the War begins | Platoon: its Morale settles | 28 of 28 |
| Branch General: the War begins | Squad: its Morale settles | 13 of 28 |
| Branch General: the War begins | Company: writes for the first time | 28 of 28 |
| Branch General: the War begins | Company: a radio breaks by itself | 24 of 28 |
| Branch General: the War begins | Platoon: its leader tells the squads | 5 of 28 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 2 of 120 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 3 of 120 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17667 of 40119 |
| Company: goes back | Platoon: those who ran come back to it | 112 of 341 |
| Platoon: gains Morale | Platoon: goes back to its post | 1904 of 19449 |
| Platoon: loses men | Platoon: the radio or its man is lost | 161 of 15664 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 362 of 7904 |
| Platoon: is attacked | Platoon: men run | 1674 of 7904 |
| Platoon: is attacked | Squad: its leader falls | 10 of 7904 |
| Platoon: is attacked | Platoon: its leader tells the squads | 4 of 7904 |
| Platoon: attacks | Soviet group: their tanks shell it | 311 of 647 |
| Platoon: a fight ends | Platoon: its Morale settles | 5103 of 8292 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3638 of 8292 |
| Platoon: a fight ends | Platoon: is attacked again | 757 of 8292 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 23 of 8292 |
| Platoon: a fight ends | Platoon: goes back to its post | 1213 of 8292 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8292 |
| Platoon: a fight ends | Soviet commander: calls for shells | 687 of 8292 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 560 of 8292 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 235 of 8292 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 63 of 123 |
| Platoon: another leader takes over | Squad: gets another leader too | 5 of 33 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 1878 of 4453 |
| Squad: its leader lies | Platoon: punishes them | 8 of 87 |
| Squad: its leader answers an Order | Platoon: punishes them | 19 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1112 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6311 of 6311 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6311 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6311 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6311 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6311 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 184 of 6311 |
| Soviet group: move | Soviet group: move on | 20972 of 27096 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 163 of 27096 |
| Soviet group: move | Soviet group: their tanks go on alone | 125 of 27096 |
| Soviet group: move | Soviet group: take a Strategic Point | 128 of 27096 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 18 of 27096 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1255 of 27096 |
| Soviet group: move | Platoon: is attacked where they are | 4268 of 27096 |
| Soviet group: move | Platoon: its leader falls | 199 of 27096 |
| Soviet group: move | Squad: its leader falls | 201 of 27096 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 9 of 836 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 23 of 1112 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1090 of 1112 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 5 of 1112 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1171 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 217 of 1112 |
| Company: goes back | Company: goes no further, because it is thrown back | 161 of 341 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 711 of 8292 |
| Company: goes back | Platoon: takes a Strategic Point there | 2 of 341 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 7 of 1917 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1917 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 1917 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 8 of 704 |
| Platoon: gets supplies | Platoon: its leader asks for more | 4 of 19 |
| Platoon: attacks | Platoon: men run | 117 of 647 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 45 of 7904 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 187 of 15664 |
| Platoon: loses men | Platoon: goes back | 39 of 15664 |
| Platoon: loses Morale | Platoon: goes back | 37 of 48657 |
| Platoon: is attacked | Platoon: goes back | 10 of 7904 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 26 of 34773 |
| Soviet group: move | Platoon: attacks them where they are | 149 of 27096 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13259 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 125 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 125 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 9 of 28 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 1 of 33 |
| Soviet group: move | Platoon: men leave their line when they are too close | 250 of 27096 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 2 of 8292 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 40 of 27096 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 1 of 8292 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 2 of 2177 |
| Company: obeys once its commander is punished | Company: goes back | 1 of 5 |
| Company: obeys once its commander is punished | Platoon: attacks | 1 of 5 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 1 of 5 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 3 of 125 |
| Soviet group: tanks go on alone | Soviet group: they move | 118 of 125 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 117 of 125 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 16 of 125 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 17 of 125 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 74 of 125 |
