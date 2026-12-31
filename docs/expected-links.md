# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 48

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 1867 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 1867 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 0 of 3 |
| Company: gets supplies | Company: is less hungry or cold | 0 of 2240 |
| Company: no truck gets through | Company: runs short | 0 of 1 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 0 of 140 |
| Platoon: attacks | Company: runs short of rounds | 0 of 820 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 820 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 11201 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 0 of 197 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 0 of 588 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 61 |
| Squad: its leader writes a Report | Squad: the Report is lost | 0 of 588 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 43 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 95 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 1 |
| Squad: the player lets a job be | Squad: their Standing falls | 0 of 70 |
| Squad: the player leaves the squad | Squad: their Standing falls | 0 of 222 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 5 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 180 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 33 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 0 of 11201 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 0 of 95 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 0 of 43 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 33 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 33 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 352 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 37024 |
| Company: an Order has brought it here | Soviet group: a group from the next Sector joins in | 0 of 1174 |
| Company: obeys once its commander is punished | Soviet group: a group from the next Sector joins in | 0 of 6 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1271 |
| Platoon: a fight ends | Platoon: its leader's Standing changes | 0 of 11475 |
| Platoon: a fight ends | Squad: its leader's Standing changes | 0 of 11475 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 7087 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 852 |
| Company: obeys once its commander is punished | Company: goes back | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: attacks | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 6 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 6 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 6 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 0 of 6 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 6 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 6 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 190 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 138 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 138 |

## Never happened: 31

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: is hungry or cold | Platoon: loses Morale | 0 of 0 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 0 |
| Company: is fed and warm again | Platoon: gains Morale | 0 of 0 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 0 of 0 |
| Platoon: sends a squad more men | Squad: gets them | 0 of 0 |
| Platoon: someone hits a man of his own side | Squad: loses men or Morale | 0 of 0 |
| Platoon: someone hits a man of his own side | Platoon: loses men or Morale | 0 of 0 |
| Platoon: its leader hits a man of his own side | Platoon: the squads trust them less | 0 of 0 |
| Platoon: its leader hits a man of his own side | Branch General: punishes them | 0 of 0 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: are fed and warm again | Soviet group: gain Morale | 0 of 0 |
| Platoon: its leader answers an Order | Branch General: punishes them | 0 of 0 |
| Platoon: sends a squad to help another | Squad: gives men for it | 0 of 0 |
| Tank company: an Order arrives | Tank company: break down | 0 of 0 |
| Tank company: break down | Tank company: lose tanks | 0 of 0 |
| Tank company: a higher Post lends them | Tank company: there are more of them | 0 of 0 |
| Tank company: a higher Post wants them back | Tank company: there are fewer of them | 0 of 0 |
| Branch General: sends an Order to a tank company | Tank company: the Order arrives | 0 of 0 |
| Branch General: sends an Order to a tank company | Tank company: the Order is lost | 0 of 0 |
| Tank company: an Order arrives | Tank company: fire at enemy tanks | 0 of 0 |
| Tank company: an Order arrives | Tank company: shell infantry | 0 of 0 |
| Tank company: an Order arrives | Soviet group: their tanks fire at them | 0 of 0 |
| Tank company: a higher Post lends them | Tank company: fire at enemy tanks | 0 of 0 |
| Tank company: a higher Post lends them | Tank company: shell infantry | 0 of 0 |
| Tank company: a higher Post lends them | Soviet group: their tanks fire at them | 0 of 0 |
| Tank company: fire at enemy tanks | Soviet group: lose tanks | 0 of 0 |
| Soviet group: fire at enemy tanks | Tank company: lose tanks | 0 of 0 |
| Tank company: shell infantry | Soviet group: lose men | 0 of 0 |
| Tank company: shell infantry | Soviet group: lose Morale | 0 of 0 |
| Tank company: shell infantry | Soviet group: go back | 0 of 0 |

## Working: 376

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 1026 of 1271 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 187 of 1271 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 103 of 105 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 1 of 105 |
| Branch General: calls for shells | Branch General: the guns fire | 672 of 674 |
| Branch General: the guns fire | Soviet group: lose men | 1291 of 1867 |
| Branch General: the guns fire | Soviet group: lose Morale | 1662 of 1867 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 5 of 1867 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 4 of 1867 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 85 of 1867 |
| Branch General: the guns get shells | Branch General: the guns fire | 87 of 595 |
| Branch General: sends engineers | Company: the engineers arrive | 225 of 261 |
| Branch General: sends engineers | Platoon: the engineers arrive | 27 of 261 |
| Branch General: sends a radio or its man | Company: the radio works again | 265 of 290 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 16 of 290 |
| Branch General: sends the reserve | Platoon: new men arrive | 14 of 15 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 62 of 77 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 52 of 52 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 15 of 52 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 34 of 52 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 6 of 52 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 5 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 590 of 57003 |
| Branch General: reads of enemies | Branch General: calls for shells | 657 of 12398 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 243 of 285 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 271 of 537 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 43 of 186 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 15 of 564 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 2122 of 57003 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 57003 |
| Branch General: reads a Report | Company: no truck gets through | 13 of 57003 |
| Branch General: the day ends | Branch General: their Standing changes | 107 of 122 |
| Branch General: the day ends | Company: its commander's Trust changes | 94 of 122 |
| Branch General: the day ends | Company: its commander's Standing changes | 95 of 122 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 2 of 122 |
| Branch General: the day ends | Squad: its leader's Standing changes | 7 of 122 |
| Branch General: the day ends | Branch General: a side wins | 15 of 122 |
| Branch General: the day ends | Branch General: the next day begins | 95 of 122 |
| Branch General: a side wins | Branch General: their Standing changes | 15 of 15 |
| Branch General: a day begins | Branch General: the depots are filled | 95 of 95 |
| Branch General: a day begins | Branch General: sends the day's Orders | 84 of 95 |
| Branch General: a day begins | Branch General: resets who has priority | 12 of 95 |
| Branch General: a day begins | Branch General: the day ends | 79 of 95 |
| Branch General: a day begins | Soviet commander: makes a plan | 95 of 95 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 11 of 95 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 79 of 95 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 2 of 3 |
| Branch General: a truck is loaded | Company: gets supplies | 2240 of 2977 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 595 of 2977 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 146 of 2977 |
| Branch General: a truck is lost | Company: runs short | 30 of 177 |
| Branch General: the War begins | Soviet commander: makes a plan | 43 of 43 |
| Branch General: the War begins | Branch General: sends the first Orders | 26 of 43 |
| Company: an Order arrives | Company: reaches the place | 586 of 1174 |
| Company: an Order arrives | Company: its commander refuses | 19 of 1174 |
| Company: an Order arrives | Company: goes back | 320 of 1174 |
| Company: an Order arrives | Company: confirms it | 1138 of 1174 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 68 of 80 |
| Company: an Order arrives | Platoon: attacks | 196 of 1174 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 405 of 1174 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 47 of 1174 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 13 of 1174 |
| Company: passes on an Order | Platoon: the Order arrives | 23 of 33 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 4 of 33 |
| Company: a Runner takes an Order | Company: the Order arrives | 148 of 187 |
| Company: a Runner takes an Order | Company: the Order is lost | 34 of 187 |
| Company: its commander refuses | Company: the commander's Standing falls | 16 of 19 |
| Company: its commander refuses | Company: the company obeys once they are punished | 6 of 19 |
| Company: its commander lies | Company: the commander's Standing falls | 29 of 1214 |
| Company: goes back without an Order | Company: the commander's Standing falls | 221 of 301 |
| Company: its commander's Standing falls | Branch General: removes them | 28 of 198 |
| Company: goes back | Company: writes about it | 301 of 401 |
| Company: goes back | Company: reaches the place | 252 of 401 |
| Company: goes back | Platoon: is attacked where it went | 169 of 401 |
| Company: goes back | Company: tells the player's platoon to go back | 20 of 401 |
| Company: reaches a place | Company: writes about it | 1005 of 1005 |
| Company: writes a Report | Branch General: reads it | 56068 of 57573 |
| Company: writes a Report | Company: the Report is lost | 834 of 57573 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 485 of 57573 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 25 of 366 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 1045 of 1170 |
| Company: its commander is more afraid | Company: lies in a Report | 147 of 468 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 202 of 468 |
| Company: a wire is cut | Company: its Reports go by Runner | 227 of 268 |
| Company: a wire is cut | Company: its Orders come by Runner | 4 of 268 |
| Company: a wire is cut | Company: it is mended | 180 of 268 |
| Company: its radio is lost | Company: its Reports go by Runner | 378 of 464 |
| Company: its radio is lost | Company: its Orders come by Runner | 48 of 464 |
| Company: its radio is lost | Company: it works again | 160 of 464 |
| Company: engineers arrive | Company: the wire is mended | 128 of 225 |
| Company: engineers arrive | Company: a bunker is rebuilt | 53 of 225 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 215 of 225 |
| Company: a bunker is rebuilt | Company: the engineers go back | 37 of 179 |
| Company: the wire is mended | Company: the engineers go back | 83 of 180 |
| Company: sends a Patrol | Company: writes what it saw | 68 of 68 |
| Company: sends a Patrol | Company: raids Soviets who rest | 15 of 68 |
| Company: sends a Patrol | Company: the Patrol is caught | 14 of 68 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 68 of 68 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 15 of 15 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 15 of 15 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 10 of 15 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 30 of 30 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 23 of 30 |
| Company: gets supplies | Platoon: gets new men | 838 of 2240 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 12 of 2240 |
| Company: gets supplies | Company: has enough again | 43 of 2240 |
| Company: gets supplies | Company: runs short later | 20 of 2240 |
| Company: runs short | Company: asks for supplies | 115 of 142 |
| Company: runs short of rounds | Platoon: its fight ends another way | 2 of 2 |
| Company: runs short | Company: has enough again | 86 of 142 |
| Platoon: is attacked | Platoon: loses men | 6541 of 11201 |
| Platoon: is attacked | Platoon: loses Morale | 6219 of 11201 |
| Platoon: is attacked | Soviet group: lose men | 6169 of 11201 |
| Platoon: is attacked | Soviet group: lose tanks | 1247 of 11201 |
| Platoon: is attacked | Soviet group: lose Morale | 6100 of 11201 |
| Platoon: is attacked | Squad: loses men or Morale | 108 of 11201 |
| Platoon: is attacked | Squad: runs | 17 of 11201 |
| Platoon: is attacked | Platoon: a bunker is lost | 745 of 11201 |
| Platoon: is attacked | Company: a wire is cut | 268 of 11201 |
| Platoon: is attacked | Platoon: its own wire is cut | 17 of 11201 |
| Platoon: is attacked | Platoon: its radio is lost | 29 of 11201 |
| Platoon: is attacked | Platoon: its leader falls | 34 of 11201 |
| Platoon: is attacked | Company: runs short of rounds | 24 of 11201 |
| Platoon: is attacked | Platoon: the fight ends | 10297 of 11201 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4377 of 11201 |
| Platoon: attacks | Soviet group: lose men or Morale | 421 of 820 |
| Platoon: attacks | Platoon: loses men or Morale | 792 of 820 |
| Platoon: attacks | Platoon: the fight ends | 777 of 820 |
| Platoon: loses men | Platoon: men run | 6741 of 17248 |
| Platoon: loses Morale | Platoon: men run | 13940 of 49979 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 304 of 49979 |
| Platoon: loses men | Company: goes back without an Order | 3090 of 17248 |
| Platoon: loses men | Company: its commander's Trust changes | 2279 of 17248 |
| Platoon: loses men | Company: writes how many | 8527 of 17248 |
| Platoon: loses men | Company: the radio or its man is lost | 3538 of 17248 |
| Platoon: loses men | Branch General: the day ends worse | 4135 of 17248 |
| Platoon: men run | Platoon: fewer are left to fight | 2756 of 3717 |
| Platoon: runs | Platoon: others in the company lose Morale | 690 of 852 |
| Platoon: runs | Platoon: the rest of the company runs | 78 of 852 |
| Platoon: runs | Company: writes about it | 839 of 852 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 734 of 852 |
| Platoon: surrenders | Company: writes about it | 136 of 144 |
| Platoon: surrenders | Platoon: loses its men | 68 of 144 |
| Platoon: beats off an attack | Platoon: gains Morale | 3552 of 3564 |
| Platoon: beats off an attack | Soviet group: retreat | 3388 of 3564 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 136 of 3564 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 40 of 3564 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1008 of 3564 |
| Platoon: a fight ends | Company: writes about it | 5369 of 11475 |
| Platoon: loses its position | Platoon: loses Morale | 639 of 2196 |
| Platoon: loses its position | Soviet group: gain Morale | 2148 of 2196 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 85 of 2196 |
| Platoon: loses its position | Platoon: goes back to its post later | 915 of 2196 |
| Platoon: strikes back at once | Platoon: the second fight ends | 401 of 431 |
| Platoon: goes back to its post | Platoon: is attacked there | 307 of 2096 |
| Platoon: loses a bunker | Platoon: the fight ends | 900 of 1008 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 86 of 191 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 131 of 191 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 27 of 191 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 92 of 93 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 53 of 93 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 4 of 93 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 59 of 93 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 14 of 128 |
| Platoon: an Order arrives | Platoon: writes back | 112 of 128 |
| Platoon: an Order arrives | Platoon: goes back | 7 of 128 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 2 of 5 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 2 of 5 |
| Platoon: writes a Report | Branch General: reads it | 935 of 1027 |
| Platoon: writes a Report | Platoon: the Report is lost | 32 of 1027 |
| Platoon: its leader commands a squad | Squad: does it | 597 of 1639 |
| Platoon: its leader commands a squad | Squad: refuses | 536 of 1639 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 57 of 322 |
| Platoon: the squads trust their leader less | Squad: refuses | 24 of 52 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 58 of 68 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 61 of 133 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 1 of 133 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 33 of 43 |
| Platoon: its wire is cut | Platoon: it is mended | 26 of 43 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 61 of 66 |
| Platoon: its radio is lost | Platoon: it works again | 16 of 66 |
| Platoon: engineers arrive | Platoon: the wire is mended | 26 of 27 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 26 of 27 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 77 of 115 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 38 of 115 |
| Platoon: new men arrive | Platoon: there are more of them | 18 of 19 |
| Platoon: new men arrive | Squad: gets some of them | 18 of 19 |
| Platoon: goes back | Platoon: writes about it | 37 of 42 |
| Squad: loses men | Platoon: loses them too | 839 of 840 |
| Squad: loses Morale | Platoon: loses Morale too | 1398 of 2907 |
| Squad: loses men or Morale | Squad: runs | 289 of 5573 |
| Squad: loses men or Morale | Platoon: goes back | 29 of 5573 |
| Squad: loses men or Morale | Platoon: writes about it | 119 of 5573 |
| Squad: runs | Platoon: fewer are left to fight | 51 of 61 |
| Squad: an Order arrives | Squad: its leader answers | 16 of 61 |
| Squad: its leader answers | Squad: their Standing changes | 48 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 588 of 588 |
| Squad: its leader lies | Squad: their Standing falls | 8 of 76 |
| Squad: its leader's Standing falls | Platoon: punishes them | 1 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 68 of 99 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 31 of 99 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 2 of 108 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 43 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 95 |
| Squad: the player lets a job be | Platoon: punishes them | 25 of 70 |
| Squad: the player leaves the squad | Platoon: punishes them | 37 of 222 |
| Squad: the player runs from the enemy | Platoon: punishes them | 1 of 5 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 129 of 138 |
| Soviet commander: makes a plan | Soviet group: move | 93 of 138 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 25 of 138 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 76 of 138 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 171 of 171 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 20 of 533 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 43 of 180 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 64 of 180 |
| Soviet commander: the guns fire | Squad: its leader falls | 4 of 180 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1617 of 3411 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 533 of 3411 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 112 of 3411 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 2 of 4 |
| Soviet commander: a truck is lost | Soviet group: run short | 8 of 123 |
| Soviet group: new ones arrive | Soviet group: there are more men | 7087 of 7087 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 2634 of 7087 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 2587 of 7087 |
| Soviet group: gather | Soviet group: set out to attack | 6226 of 6894 |
| Soviet group: move | Company: writes that it sees them | 4151 of 29872 |
| Soviet group: attack | Platoon: is attacked | 3804 of 6850 |
| Soviet group: attack | Soviet group: take a Strategic Point | 131 of 6850 |
| Soviet group: move | Branch General: a truck is lost | 94 of 29872 |
| Soviet group: attack | Soviet group: hold what they took | 1718 of 6850 |
| Soviet group: move | Platoon: its anti-tank gun fires | 181 of 29872 |
| Soviet group: move | Soviet group: their tanks shell someone | 3375 of 29872 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 1300 of 29872 |
| Soviet group: move | Soviet group: a group joins another | 1422 of 29872 |
| Soviet group: move | Company: meets them on a Patrol | 12 of 29872 |
| Soviet group: move | Squad: loses men or Morale to them | 1132 of 29872 |
| Soviet group: move | Squad: runs | 197 of 29872 |
| Soviet group: hold a place | Platoon: attacks them | 37 of 1871 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17091 of 38645 |
| Soviet group: lose men or Morale | Soviet group: retreat | 3664 of 38645 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1343 of 4818 |
| Soviet group: retreat | Soviet group: leave | 3168 of 4818 |
| Soviet group: wait | Soviet group: gather again | 4307 of 6261 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 2943 of 29872 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 82 of 138 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 14 of 11201 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 3 of 95 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 10 of 43 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 27 of 33 |
| Platoon: is attacked | Squad: its leader tells them to fire | 11 of 11201 |
| Soviet group: move | Squad: its leader tells them to fire | 72 of 29872 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 826 of 826 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 10 of 826 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 190 of 190 |
| Soviet group: surrender | Soviet group: lose their men | 138 of 138 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 1398 of 26577 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 14611 of 26577 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 193 of 26577 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 179 of 190 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 76 of 190 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 3 of 190 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 3 of 190 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 133 of 190 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 82 of 190 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 68 of 93 |
| Soviet group: get supplies | Soviet group: run short later | 45 of 37024 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 8 of 352 |
| Soviet group: attack | Soviet group: go over into the next Sector | 481 of 29872 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 481 of 481 |
| Soviet commander: makes a plan | Soviet group: a group from the next Sector joins in | 9 of 138 |
| Soviet group: come from the next Sector | Soviet group: go for what their new commander wants | 481 of 481 |
| Soviet group: come from the next Sector | Soviet group: use up the food and winter equipment they came with | 116 of 481 |
| Platoon: a fight ends | Soviet group: a group from the next Sector joins in | 54 of 11475 |
| Soviet group: go over into the next Sector | Soviet group: are gone from here | 481 of 481 |
| Platoon: runs or surrenders | Company: goes no further, because it is thrown back | 259 of 996 |
| Branch General: the War begins | Company: those who cover the border go back when it is time to | 25 of 43 |
| Branch General: the War begins | Branch General: its first day ends | 43 of 43 |
| Branch General: the War begins | Platoon: its Morale settles | 43 of 43 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 43 |
| Branch General: the War begins | Company: writes for the first time | 43 of 43 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 43 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 6 of 122 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 10 of 122 |
| Company: writes a Report | Company: writes again when nothing new has happened | 34445 of 57573 |
| Company: goes back | Platoon: those who ran come back to it | 107 of 401 |
| Company: goes back | Platoon: its leader tells the squads | 7 of 401 |
| Platoon: gains Morale | Platoon: goes back to its post | 2099 of 26009 |
| Platoon: loses men | Platoon: the radio or its man is lost | 804 of 17248 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 722 of 11201 |
| Platoon: is attacked | Platoon: men run | 1917 of 11201 |
| Platoon: is attacked | Squad: its leader falls | 26 of 11201 |
| Platoon: is attacked | Platoon: its leader tells the squads | 14 of 11201 |
| Platoon: attacks | Soviet group: their tanks shell it | 277 of 820 |
| Platoon: a fight ends | Platoon: its Morale settles | 4602 of 11475 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 4208 of 11475 |
| Platoon: a fight ends | Platoon: is attacked again | 757 of 11475 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 25 of 11475 |
| Platoon: a fight ends | Platoon: goes back to its post | 1264 of 11475 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 151 of 11475 |
| Platoon: a fight ends | Soviet commander: calls for shells | 569 of 11475 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 596 of 11475 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 215 of 11475 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 62 of 144 |
| Platoon: another leader takes over | Squad: gets another leader too | 31 of 88 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 3300 of 5573 |
| Platoon: its leader lies | Branch General: punishes them | 36 of 197 |
| Squad: its leader lies | Platoon: punishes them | 13 of 76 |
| Squad: its leader answers an Order | Platoon: punishes them | 20 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 49 of 1174 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 6 of 138 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 7087 of 7087 |
| Soviet group: new ones arrive | Company: writes that it sees them | 52 of 7087 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 14 of 7087 |
| Soviet group: new ones arrive | Platoon: is attacked | 12 of 7087 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 93 of 7087 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 136 of 7087 |
| Soviet group: move | Soviet group: move on | 22507 of 29872 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 230 of 29872 |
| Soviet group: move | Soviet group: their tanks go on alone | 189 of 29872 |
| Soviet group: move | Soviet group: take a Strategic Point | 174 of 29872 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 18 of 29872 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1284 of 29872 |
| Soviet group: move | Platoon: is attacked where they are | 3960 of 29872 |
| Soviet group: move | Platoon: its leader falls | 527 of 29872 |
| Soviet group: move | Squad: its leader falls | 475 of 29872 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 7 of 1867 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 12 of 1174 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1153 of 1174 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 14 of 1174 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 269 of 1174 |
| Company: goes back | Company: goes no further, because it is thrown back | 140 of 401 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 849 of 11475 |
| Company: goes back | Platoon: takes a Strategic Point there | 6 of 401 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 8 of 2096 |
| Platoon: goes back to its post | Platoon: attacks | 3 of 2096 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 6 of 2096 |
| Company: goes back | Soviet commander: a truck is lost | 6 of 401 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 10 of 852 |
| Platoon: gets supplies | Platoon: its leader asks for more | 10 of 19 |
| Platoon: attacks | Platoon: men run | 172 of 820 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 59 of 11201 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 340 of 17248 |
| Platoon: loses men | Platoon: goes back | 205 of 17248 |
| Platoon: loses Morale | Platoon: goes back | 196 of 49979 |
| Platoon: is attacked | Platoon: goes back | 33 of 11201 |
| Platoon: attacks | Platoon: goes back | 7 of 820 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 19 of 38645 |
| Soviet group: move | Platoon: attacks them where they are | 135 of 29872 |
| Soviet group: get supplies | Soviet group: have enough again | 14 of 37024 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 190 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 2 of 190 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 1 of 88 |
| Platoon: another leader takes over | Platoon: men who were away are back | 1 of 88 |
| Soviet group: move | Platoon: men leave their line when they are too close | 642 of 29872 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 15 of 11475 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 33 of 29872 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 6 of 11475 |
| Branch General: the War begins | Company: reaches its first place | 9 of 43 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 3 of 7087 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 10 of 43 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 14 of 7087 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 4 of 5012 |
| Company: obeys once its commander is punished | Company: reaches the place | 1 of 6 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 3 of 190 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 1 of 190 |
| Soviet group: tanks go on alone | Soviet group: they break down | 2 of 190 |
| Soviet group: run short | Soviet group: have enough again | 34 of 352 |
| Soviet group: tanks go on alone | Soviet group: they move | 153 of 190 |
| Soviet group: move | Soviet group: their tanks break down | 149 of 29872 |
| Soviet group: their tanks break down | Soviet group: lose tanks | 161 of 161 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 178 of 190 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 16 of 190 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 58 of 190 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 9 of 190 |
| Soviet group: tanks go on alone | Squad: its leader falls | 7 of 190 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 84 of 190 |
