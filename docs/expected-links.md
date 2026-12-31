# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 60

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 1819 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 1819 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 0 of 4 |
| Company: gets supplies | Company: is less hungry or cold | 0 of 2004 |
| Company: no truck gets through | Company: runs short | 0 of 1 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 0 of 114 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 9553 |
| Platoon: attacks | Company: runs short of rounds | 0 of 697 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 697 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 9553 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 0 of 6 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 0 of 195 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 0 of 642 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 60 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 0 of 114 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 43 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 89 |
| Squad: the player lets a job be | Squad: their Standing falls | 0 of 112 |
| Squad: the player leaves the squad | Squad: their Standing falls | 0 of 351 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 11 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 11 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 207 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 25 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 0 of 9553 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 0 of 89 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 0 of 43 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 25 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 25 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 114 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 222 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 34223 |
| Company: an Order has brought it here | Soviet group: a group from the next Sector joins in | 0 of 976 |
| Company: obeys once its commander is punished | Soviet group: a group from the next Sector joins in | 0 of 4 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1058 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 75 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 75 |
| Platoon: a fight ends | Platoon: its leader's Standing changes | 0 of 9768 |
| Platoon: a fight ends | Squad: its leader's Standing changes | 0 of 9768 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 0 of 28010 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6953 |
| Company: obeys once its commander is punished | Company: goes back | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: attacks | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 4 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 4 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 4 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 0 of 4 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 4 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 4 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 73 |
| Soviet group: tanks go on alone | Soviet group: they break down | 0 of 73 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 73 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 132 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 132 |
| Branch General: a day begins | Branch General: is replaced | 0 of 89 |
| Branch General: the War begins | Branch General: the front moves to another line | 0 of 43 |
| Company: an Order arrives | Branch General: the front moves to another line | 0 of 976 |
| Company: goes back | Branch General: the front moves to another line | 0 of 277 |
| Branch General: the War begins | Soviet commander: is told what to do | 0 of 43 |
| Soviet commander: gets men from another division | Soviet commander: makes a plan | 0 of 8 |

## Never happened: 33

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Company: is hungry or cold | Platoon: loses Morale | 0 of 0 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 0 |
| Company: is fed and warm again | Platoon: gains Morale | 0 of 0 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 0 of 0 |
| Platoon: sends a squad more men | Squad: gets them | 0 of 0 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 0 |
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

## Working: 383

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 853 of 1058 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 156 of 1058 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 102 of 107 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 4 of 107 |
| Branch General: calls for shells | Branch General: the guns fire | 651 of 651 |
| Branch General: the guns fire | Soviet group: lose men | 1294 of 1819 |
| Branch General: the guns fire | Soviet group: lose Morale | 1622 of 1819 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 4 of 1819 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 1 of 1819 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 82 of 1819 |
| Branch General: the guns get shells | Branch General: the guns fire | 78 of 583 |
| Branch General: sends engineers | Company: the engineers arrive | 217 of 272 |
| Branch General: sends engineers | Platoon: the engineers arrive | 53 of 272 |
| Branch General: sends a radio or its man | Company: the radio works again | 171 of 184 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 7 of 184 |
| Branch General: sends the reserve | Platoon: new men arrive | 17 of 18 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 31 of 78 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 33 of 33 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 13 of 33 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 27 of 33 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 4 of 33 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 5 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 497 of 52874 |
| Branch General: reads of enemies | Branch General: calls for shells | 636 of 10445 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 255 of 292 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 166 of 388 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 58 of 93 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 18 of 580 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1935 of 52874 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 4 of 52874 |
| Branch General: reads a Report | Company: no truck gets through | 12 of 52874 |
| Branch General: the day ends | Branch General: their Standing changes | 89 of 116 |
| Branch General: the day ends | Company: its commander's Trust changes | 89 of 116 |
| Branch General: the day ends | Company: its commander's Standing changes | 89 of 116 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 5 of 116 |
| Branch General: the day ends | Squad: its leader's Standing changes | 8 of 116 |
| Branch General: the day ends | Branch General: a side wins | 15 of 116 |
| Branch General: the day ends | Branch General: the next day begins | 89 of 116 |
| Branch General: a side wins | Branch General: their Standing changes | 15 of 15 |
| Branch General: a day begins | Branch General: the depots are filled | 89 of 89 |
| Branch General: a day begins | Branch General: sends the day's Orders | 77 of 89 |
| Branch General: a day begins | Branch General: resets who has priority | 4 of 89 |
| Branch General: a day begins | Branch General: the day ends | 73 of 89 |
| Branch General: a day begins | Soviet commander: makes a plan | 89 of 89 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 11 of 89 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 73 of 89 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 2 of 2 |
| Branch General: a truck is loaded | Company: gets supplies | 2004 of 2702 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 583 of 2702 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 103 of 2702 |
| Branch General: a truck is lost | Company: runs short | 28 of 110 |
| Branch General: the War begins | Soviet commander: makes a plan | 43 of 43 |
| Branch General: the War begins | Branch General: sends the first Orders | 24 of 43 |
| Company: an Order arrives | Company: reaches the place | 519 of 976 |
| Company: an Order arrives | Company: its commander refuses | 13 of 976 |
| Company: an Order arrives | Company: goes back | 238 of 976 |
| Company: an Order arrives | Company: confirms it | 944 of 976 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 45 of 56 |
| Company: an Order arrives | Platoon: attacks | 173 of 976 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 300 of 976 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 22 of 976 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 12 of 976 |
| Company: passes on an Order | Platoon: the Order arrives | 15 of 20 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 2 of 20 |
| Company: a Runner takes an Order | Company: the Order arrives | 123 of 156 |
| Company: a Runner takes an Order | Company: the Order is lost | 30 of 156 |
| Company: its commander refuses | Company: the commander's Standing falls | 10 of 13 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 13 |
| Company: its commander lies | Company: the commander's Standing falls | 87 of 896 |
| Company: goes back without an Order | Company: the commander's Standing falls | 132 of 187 |
| Company: its commander's Standing falls | Branch General: removes them | 12 of 117 |
| Company: goes back | Company: writes about it | 187 of 277 |
| Company: goes back | Company: reaches the place | 185 of 277 |
| Company: goes back | Platoon: is attacked where it went | 96 of 277 |
| Company: goes back | Company: tells the player's platoon to go back | 8 of 277 |
| Company: reaches a place | Company: writes about it | 867 of 867 |
| Company: writes a Report | Branch General: reads it | 51897 of 52923 |
| Company: writes a Report | Company: the Report is lost | 542 of 52923 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 323 of 52923 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 17 of 261 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 1003 of 1125 |
| Company: its commander is more afraid | Company: lies in a Report | 129 of 297 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 140 of 297 |
| Company: a wire is cut | Company: its Reports go by Runner | 210 of 238 |
| Company: a wire is cut | Company: its Orders come by Runner | 4 of 238 |
| Company: a wire is cut | Company: it is mended | 169 of 238 |
| Company: its radio is lost | Company: its Reports go by Runner | 245 of 308 |
| Company: its radio is lost | Company: its Orders come by Runner | 52 of 308 |
| Company: its radio is lost | Company: it works again | 121 of 308 |
| Company: engineers arrive | Company: the wire is mended | 136 of 217 |
| Company: engineers arrive | Company: a bunker is rebuilt | 71 of 217 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 203 of 217 |
| Company: a bunker is rebuilt | Company: the engineers go back | 53 of 234 |
| Company: the wire is mended | Company: the engineers go back | 71 of 169 |
| Company: sends a Patrol | Company: writes what it saw | 44 of 45 |
| Company: sends a Patrol | Company: raids Soviets who rest | 7 of 45 |
| Company: sends a Patrol | Company: the Patrol is caught | 5 of 45 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 45 of 45 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 7 of 7 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 7 of 7 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 2 of 7 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 13 of 13 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 9 of 13 |
| Company: gets supplies | Platoon: gets new men | 582 of 2004 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 18 of 2004 |
| Company: gets supplies | Company: has enough again | 21 of 2004 |
| Company: gets supplies | Company: runs short later | 5 of 2004 |
| Company: runs short | Company: asks for supplies | 71 of 114 |
| Company: runs short | Company: has enough again | 42 of 114 |
| Platoon: is attacked | Platoon: loses men | 5126 of 9553 |
| Platoon: is attacked | Platoon: loses Morale | 4867 of 9553 |
| Platoon: is attacked | Soviet group: lose men | 5055 of 9553 |
| Platoon: is attacked | Soviet group: lose tanks | 961 of 9553 |
| Platoon: is attacked | Soviet group: lose Morale | 4978 of 9553 |
| Platoon: is attacked | Squad: loses men or Morale | 132 of 9553 |
| Platoon: is attacked | Squad: runs | 22 of 9553 |
| Platoon: is attacked | Platoon: a bunker is lost | 656 of 9553 |
| Platoon: is attacked | Company: a wire is cut | 238 of 9553 |
| Platoon: is attacked | Platoon: its own wire is cut | 19 of 9553 |
| Platoon: is attacked | Platoon: its radio is lost | 19 of 9553 |
| Platoon: is attacked | Platoon: its leader falls | 24 of 9553 |
| Platoon: is attacked | Platoon: the fight ends | 8912 of 9553 |
| Platoon: is attacked | Soviet group: their tanks shell it | 3683 of 9553 |
| Platoon: attacks | Soviet group: lose men or Morale | 412 of 697 |
| Platoon: attacks | Platoon: loses men or Morale | 664 of 697 |
| Platoon: attacks | Platoon: the fight ends | 665 of 697 |
| Platoon: loses men | Platoon: men run | 4137 of 12102 |
| Platoon: loses Morale | Platoon: men run | 7966 of 30791 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 301 of 30791 |
| Platoon: loses men | Company: goes back without an Order | 1828 of 12102 |
| Platoon: loses men | Company: its commander's Trust changes | 1803 of 12102 |
| Platoon: loses men | Company: writes how many | 7025 of 12102 |
| Platoon: loses men | Company: the radio or its man is lost | 2453 of 12102 |
| Platoon: loses men | Branch General: the day ends worse | 3439 of 12102 |
| Platoon: men run | Platoon: fewer are left to fight | 1653 of 2201 |
| Platoon: runs | Platoon: others in the company lose Morale | 390 of 472 |
| Platoon: runs | Platoon: the rest of the company runs | 43 of 472 |
| Platoon: runs | Company: writes about it | 470 of 472 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 426 of 472 |
| Platoon: surrenders | Company: writes about it | 103 of 103 |
| Platoon: surrenders | Platoon: loses its men | 70 of 103 |
| Platoon: beats off an attack | Platoon: gains Morale | 3569 of 3575 |
| Platoon: beats off an attack | Soviet group: retreat | 3469 of 3575 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 59 of 3575 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 24 of 3575 |
| Platoon: beats off an attack | Soviet commander: plans something else | 925 of 3575 |
| Platoon: a fight ends | Company: writes about it | 4272 of 9768 |
| Platoon: loses its position | Platoon: loses Morale | 352 of 1204 |
| Platoon: loses its position | Soviet group: gain Morale | 1173 of 1204 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 50 of 1204 |
| Platoon: loses its position | Platoon: goes back to its post later | 526 of 1204 |
| Platoon: strikes back at once | Platoon: the second fight ends | 191 of 203 |
| Platoon: goes back to its post | Platoon: is attacked there | 175 of 1285 |
| Platoon: loses a bunker | Platoon: the fight ends | 817 of 888 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 108 of 253 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 164 of 253 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 22 of 253 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 48 of 50 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 25 of 50 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 2 of 50 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 33 of 50 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 13 of 120 |
| Platoon: an Order arrives | Platoon: writes back | 106 of 120 |
| Platoon: an Order arrives | Platoon: goes back | 4 of 120 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 3 of 6 |
| Platoon: writes a Report | Branch General: reads it | 977 of 1055 |
| Platoon: writes a Report | Platoon: the Report is lost | 23 of 1055 |
| Platoon: its leader commands a squad | Squad: does it | 1007 of 1535 |
| Platoon: its leader commands a squad | Squad: refuses | 5 of 1535 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 109 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 22 of 93 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 103 of 120 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 38 of 95 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 1 of 95 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 50 of 67 |
| Platoon: its wire is cut | Platoon: it is mended | 52 of 67 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 41 of 48 |
| Platoon: its radio is lost | Platoon: it works again | 10 of 48 |
| Platoon: engineers arrive | Platoon: the wire is mended | 52 of 53 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 52 of 53 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 33 of 58 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 25 of 58 |
| Platoon: new men arrive | Platoon: there are more of them | 23 of 23 |
| Platoon: new men arrive | Squad: gets some of them | 23 of 23 |
| Platoon: goes back | Platoon: writes about it | 21 of 28 |
| Squad: loses men | Platoon: loses them too | 693 of 693 |
| Squad: loses Morale | Platoon: loses Morale too | 1478 of 3677 |
| Squad: loses men or Morale | Squad: runs | 353 of 7193 |
| Squad: loses men or Morale | Platoon: men run | 246 of 7193 |
| Squad: loses men or Morale | Platoon: goes back | 19 of 7193 |
| Squad: loses men or Morale | Platoon: writes about it | 190 of 7193 |
| Squad: runs | Platoon: fewer are left to fight | 50 of 60 |
| Squad: an Order arrives | Squad: its leader answers | 13 of 38 |
| Squad: its leader answers | Squad: their Standing changes | 51 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 642 of 647 |
| Squad: its leader writes a Report | Squad: the Report is lost | 4 of 647 |
| Squad: its leader lies | Squad: their Standing falls | 8 of 94 |
| Squad: its leader's Standing falls | Platoon: punishes them | 1 of 1 |
| Squad: its leader falls | Squad: the player becomes another leader | 71 of 105 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 34 of 105 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 43 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 89 |
| Squad: the player lets a job be | Platoon: punishes them | 26 of 112 |
| Squad: the player leaves the squad | Platoon: punishes them | 46 of 351 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 121 of 132 |
| Soviet commander: makes a plan | Soviet group: move | 87 of 132 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 26 of 132 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 71 of 132 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 158 of 158 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 18 of 485 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 67 of 207 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 74 of 207 |
| Soviet commander: the guns fire | Squad: its leader falls | 2 of 207 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1592 of 3085 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 485 of 3085 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 142 of 3085 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 2 of 2 |
| Soviet commander: a truck is lost | Soviet group: run short | 6 of 154 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6953 of 6953 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1969 of 6953 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 2591 of 6953 |
| Soviet group: gather | Soviet group: set out to attack | 5790 of 6288 |
| Soviet group: move | Company: writes that it sees them | 3653 of 28010 |
| Soviet group: attack | Platoon: is attacked | 3717 of 6368 |
| Soviet group: attack | Soviet group: take a Strategic Point | 87 of 6368 |
| Soviet group: move | Branch General: a truck is lost | 65 of 28010 |
| Soviet group: attack | Soviet group: hold what they took | 1366 of 6368 |
| Soviet group: move | Platoon: its anti-tank gun fires | 245 of 28010 |
| Soviet group: move | Soviet group: their tanks shell someone | 2200 of 28010 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 1183 of 28010 |
| Soviet group: move | Soviet group: a group joins another | 1398 of 28010 |
| Soviet group: move | Company: meets them on a Patrol | 4 of 28010 |
| Soviet group: move | Squad: loses men or Morale to them | 1638 of 28010 |
| Soviet group: move | Squad: runs | 304 of 28010 |
| Soviet group: hold a place | Platoon: attacks them | 63 of 1419 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 13935 of 33893 |
| Soviet group: lose men or Morale | Soviet group: retreat | 3627 of 33893 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1321 of 4807 |
| Soviet group: retreat | Soviet group: leave | 3160 of 4807 |
| Soviet group: wait | Soviet group: gather again | 3697 of 5957 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 2818 of 28010 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 76 of 132 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 14 of 9553 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 6 of 89 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 5 of 43 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 19 of 25 |
| Platoon: is attacked | Squad: its leader tells them to fire | 18 of 9553 |
| Soviet group: move | Squad: its leader tells them to fire | 216 of 28010 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 800 of 800 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 11 of 800 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 73 of 73 |
| Soviet group: surrender | Soviet group: lose their men | 63 of 63 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 834 of 15929 |
| Soviet group: their tanks shell a platoon | Platoon: a leader falls | 3 of 15929 |
| Soviet group: their tanks shell a platoon | Squad: its leader falls | 6 of 15929 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 8862 of 15929 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 105 of 15929 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 108 of 114 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 48 of 114 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 2 of 114 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 81 of 114 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 41 of 114 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 23 of 50 |
| Soviet group: get supplies | Soviet group: run short later | 35 of 34223 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 8 of 222 |
| Soviet group: attack | Soviet group: go over into the next Sector | 445 of 28010 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 445 of 445 |
| Soviet commander: makes a plan | Soviet group: a group from the next Sector joins in | 10 of 132 |
| Soviet group: come from the next Sector | Soviet group: go for what their new commander wants | 445 of 445 |
| Soviet group: come from the next Sector | Soviet group: use up the food and winter equipment they came with | 67 of 445 |
| Platoon: a fight ends | Soviet group: a group from the next Sector joins in | 35 of 9768 |
| Soviet group: go over into the next Sector | Soviet group: are gone from here | 445 of 445 |
| Platoon: runs or surrenders | Company: goes no further, because it is thrown back | 151 of 575 |
| Branch General: the War begins | Company: those who cover the border go back when it is time to | 17 of 43 |
| Branch General: the War begins | Branch General: its first day ends | 43 of 43 |
| Branch General: the War begins | Platoon: its Morale settles | 43 of 43 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 43 |
| Branch General: the War begins | Company: writes for the first time | 43 of 43 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 43 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 6 of 116 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 8 of 116 |
| Company: writes a Report | Company: writes again when nothing new has happened | 34135 of 52923 |
| Company: goes back | Platoon: those who ran come back to it | 69 of 277 |
| Company: goes back | Platoon: its leader tells the squads | 5 of 277 |
| Platoon: gains Morale | Platoon: goes back to its post | 1288 of 23372 |
| Platoon: loses men | Platoon: the radio or its man is lost | 569 of 12102 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 685 of 9553 |
| Platoon: is attacked | Platoon: men run | 1230 of 9553 |
| Platoon: is attacked | Squad: its leader falls | 29 of 9553 |
| Platoon: is attacked | Platoon: its leader tells the squads | 6 of 9553 |
| Platoon: attacks | Soviet group: their tanks shell it | 304 of 697 |
| Platoon: a fight ends | Platoon: its Morale settles | 4072 of 9768 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 2774 of 9768 |
| Platoon: a fight ends | Platoon: is attacked again | 386 of 9768 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 9 of 9768 |
| Platoon: a fight ends | Platoon: goes back to its post | 779 of 9768 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 178 of 9768 |
| Platoon: a fight ends | Soviet commander: calls for shells | 674 of 9768 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 443 of 9768 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 88 of 9768 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 58 of 103 |
| Platoon: another leader takes over | Squad: gets another leader too | 34 of 75 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 3647 of 7193 |
| Platoon: its leader lies | Branch General: punishes them | 36 of 195 |
| Squad: its leader lies | Platoon: punishes them | 17 of 94 |
| Squad: its leader answers an Order | Platoon: punishes them | 7 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 37 of 976 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 6 of 132 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6953 of 6953 |
| Soviet group: new ones arrive | Company: writes that it sees them | 74 of 6953 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 31 of 6953 |
| Soviet group: new ones arrive | Platoon: is attacked | 12 of 6953 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 58 of 6953 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 199 of 6953 |
| Soviet group: move | Soviet group: move on | 20931 of 28010 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 315 of 28010 |
| Soviet group: move | Soviet group: their tanks go on alone | 73 of 28010 |
| Soviet group: move | Soviet group: take a Strategic Point | 103 of 28010 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 19 of 28010 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1109 of 28010 |
| Soviet group: move | Platoon: is attacked where they are | 3782 of 28010 |
| Soviet group: move | Platoon: its leader falls | 426 of 28010 |
| Soviet group: move | Squad: its leader falls | 633 of 28010 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 7 of 1819 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 13 of 976 |
| Company: an Order has brought it here | Company: writes what it sees from there | 961 of 976 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 11 of 976 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 189 of 976 |
| Company: goes back | Company: goes no further, because it is thrown back | 87 of 277 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 585 of 9768 |
| Company: goes back | Platoon: takes a Strategic Point there | 3 of 277 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 9 of 1285 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1285 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 5 of 1285 |
| Company: goes back | Soviet commander: a truck is lost | 4 of 277 |
| Platoon: runs | Soviet commander: a truck is lost where the men come to rest | 7 of 472 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 10 of 472 |
| Platoon: gets supplies | Platoon: its leader asks for more | 7 of 23 |
| Platoon: attacks | Platoon: men run | 135 of 697 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 50 of 9553 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 245 of 12102 |
| Platoon: loses men | Platoon: goes back | 100 of 12102 |
| Platoon: loses Morale | Platoon: goes back | 99 of 30791 |
| Platoon: is attacked | Platoon: goes back | 21 of 9553 |
| Platoon: attacks | Platoon: goes back | 6 of 697 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 22 of 33893 |
| Soviet group: move | Platoon: attacks them where they are | 143 of 28010 |
| Soviet group: get supplies | Soviet group: have enough again | 17 of 34223 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 2 of 73 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 73 |
| Soviet group: move | Platoon: men leave their line when they are too close | 597 of 28010 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 11 of 9768 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 12 of 9768 |
| Branch General: the War begins | Company: reaches its first place | 8 of 43 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 2 of 6953 |
| Platoon: runs | Platoon: its leader tells the squads | 1 of 472 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 7 of 43 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 9 of 6953 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 1 of 4694 |
| Company: obeys once its commander is punished | Company: reaches the place | 1 of 4 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 1 of 4 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 1 of 73 |
| Soviet group: run short | Soviet group: have enough again | 36 of 222 |
| Soviet group: tanks go on alone | Soviet group: they move | 55 of 73 |
| Soviet group: move | Soviet group: their tanks break down | 70 of 28010 |
| Soviet group: their tanks break down | Soviet group: lose tanks | 72 of 72 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 64 of 73 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 8 of 73 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 22 of 73 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 1 of 73 |
| Soviet group: tanks go on alone | Squad: its leader falls | 7 of 73 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 38 of 73 |
| Branch General: a day begins | General above the division: orders the division to do something | 24 of 132 |
| Branch General: an Order from above arrives | General above the division: orders the division to do something | 12 of 24 |
| General above the division: orders the division to do something | Branch General: the Order from above arrives | 24 of 24 |
| Branch General: an Order from above arrives | Branch General: sends Orders for it | 4 of 24 |
| Soviet commander: makes a plan | Soviet commander: is told what to do | 7 of 132 |
| Soviet commander: makes a plan | Soviet commander: sends men to another division | 15 of 132 |
| Soviet commander: makes a plan | Soviet commander: gets men from another division | 2 of 132 |
| Platoon: beats off an attack | Soviet commander: is told what to do | 24 of 3575 |
| Platoon: beats off an attack | Soviet commander: sends men to another division | 27 of 3575 |
| Platoon: beats off an attack | Soviet commander: gets men from another division | 5 of 3575 |
| Soviet commander: is told what to do | Soviet commander: makes a plan | 5 of 9 |
