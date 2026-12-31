# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 55

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 1560 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 1560 |
| Branch General: reads a Report | Company: no truck gets through | 0 of 50779 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 0 of 12 |
| Company: gets supplies | Company: is less hungry or cold | 0 of 1912 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 0 of 114 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 9347 |
| Platoon: attacks | Company: runs short of rounds | 0 of 756 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 756 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 9347 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 0 of 51 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 0 of 626 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 39 |
| Squad: its leader writes a Report | Squad: the Report is lost | 0 of 626 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 43 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 81 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 1 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 14 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 14 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 26 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 0 of 81 |
| Platoon: someone hits a man of his own side | Squad: loses men or Morale | 0 of 1 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 26 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 26 |
| Platoon: its leader hits a man of his own side | Platoon: the squads trust them less | 0 of 1 |
| Platoon: its leader hits a man of his own side | Branch General: punishes them | 0 of 1 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 126 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 202 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 33394 |
| Company: an Order has brought it here | Soviet group: a group from the next Sector joins in | 0 of 1007 |
| Company: obeys once its commander is punished | Soviet group: a group from the next Sector joins in | 0 of 4 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1095 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 0 of 112 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 49 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 49 |
| Platoon: a fight ends | Platoon: its leader's Standing changes | 0 of 9733 |
| Platoon: a fight ends | Squad: its leader's Standing changes | 0 of 9733 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6566 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 542 |
| Company: obeys once its commander is punished | Company: goes back | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: attacks | 0 of 4 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 4 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 4 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 4 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 4 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 0 of 4 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 4 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 4 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 112 |
| Soviet group: tanks go on alone | Soviet group: they break down | 0 of 112 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 112 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 124 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 124 |

## Never happened: 28

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Company: is hungry or cold | Platoon: loses Morale | 0 of 0 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 0 |
| Company: is fed and warm again | Platoon: gains Morale | 0 of 0 |
| Platoon: sends a squad more men | Squad: gets them | 0 of 0 |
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

## Working: 374

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 875 of 1095 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 171 of 1095 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 94 of 97 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 3 of 97 |
| Branch General: calls for shells | Branch General: the guns fire | 581 of 583 |
| Branch General: the guns fire | Soviet group: lose men | 1122 of 1560 |
| Branch General: the guns fire | Soviet group: lose Morale | 1364 of 1560 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 4 of 1560 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 2 of 1560 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 68 of 1560 |
| Branch General: the guns get shells | Branch General: the guns fire | 60 of 514 |
| Branch General: sends engineers | Company: the engineers arrive | 210 of 283 |
| Branch General: sends engineers | Platoon: the engineers arrive | 68 of 283 |
| Branch General: sends a radio or its man | Company: the radio works again | 147 of 161 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 6 of 161 |
| Branch General: sends the reserve | Platoon: new men arrive | 13 of 13 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 34 of 42 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 30 of 30 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 14 of 30 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 23 of 30 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 4 of 30 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 5 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 510 of 50779 |
| Branch General: reads of enemies | Branch General: calls for shells | 566 of 10307 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 266 of 299 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 143 of 407 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 20 of 151 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 13 of 565 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1867 of 50779 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 50779 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 1 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 93 of 109 |
| Branch General: the day ends | Company: its commander's Trust changes | 80 of 109 |
| Branch General: the day ends | Company: its commander's Standing changes | 81 of 109 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 6 of 109 |
| Branch General: the day ends | Squad: its leader's Standing changes | 8 of 109 |
| Branch General: the day ends | Branch General: a side wins | 16 of 109 |
| Branch General: the day ends | Branch General: the next day begins | 81 of 109 |
| Branch General: a side wins | Branch General: their Standing changes | 16 of 16 |
| Branch General: a day begins | Branch General: the depots are filled | 81 of 81 |
| Branch General: a day begins | Branch General: sends the day's Orders | 69 of 81 |
| Branch General: a day begins | Branch General: resets who has priority | 5 of 81 |
| Branch General: a day begins | Branch General: the day ends | 66 of 81 |
| Branch General: a day begins | Soviet commander: makes a plan | 81 of 81 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 5 of 81 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 66 of 81 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 3 of 3 |
| Branch General: a truck is loaded | Company: gets supplies | 1912 of 2582 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 514 of 2582 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 120 of 2582 |
| Branch General: a truck is lost | Company: runs short | 43 of 135 |
| Branch General: the War begins | Soviet commander: makes a plan | 43 of 43 |
| Branch General: the War begins | Branch General: sends the first Orders | 23 of 43 |
| Company: an Order arrives | Company: reaches the place | 478 of 1007 |
| Company: an Order arrives | Company: its commander refuses | 20 of 1007 |
| Company: an Order arrives | Company: goes back | 235 of 1007 |
| Company: an Order arrives | Company: confirms it | 970 of 1007 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 53 of 64 |
| Company: an Order arrives | Platoon: attacks | 181 of 1007 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 295 of 1007 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 23 of 1007 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 2 of 1007 |
| Company: passes on an Order | Platoon: the Order arrives | 10 of 12 |
| Company: a Runner takes an Order | Company: the Order arrives | 132 of 171 |
| Company: a Runner takes an Order | Company: the Order is lost | 34 of 171 |
| Company: its commander refuses | Company: the commander's Standing falls | 14 of 20 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 20 |
| Company: its commander lies | Company: the commander's Standing falls | 36 of 965 |
| Company: goes back without an Order | Company: the commander's Standing falls | 132 of 206 |
| Company: its commander's Standing falls | Branch General: removes them | 7 of 122 |
| Company: goes back | Company: writes about it | 206 of 295 |
| Company: goes back | Company: reaches the place | 172 of 295 |
| Company: goes back | Platoon: is attacked where it went | 105 of 295 |
| Company: goes back | Company: tells the player's platoon to go back | 10 of 295 |
| Company: reaches a place | Company: writes about it | 823 of 823 |
| Company: writes a Report | Branch General: reads it | 49850 of 51046 |
| Company: writes a Report | Company: the Report is lost | 668 of 51046 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 359 of 51046 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 20 of 272 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 951 of 1068 |
| Company: its commander is more afraid | Company: lies in a Report | 113 of 270 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 120 of 270 |
| Company: a wire is cut | Company: its Reports go by Runner | 203 of 224 |
| Company: a wire is cut | Company: its Orders come by Runner | 2 of 224 |
| Company: a wire is cut | Company: it is mended | 156 of 224 |
| Company: its radio is lost | Company: its Reports go by Runner | 245 of 299 |
| Company: its radio is lost | Company: its Orders come by Runner | 44 of 299 |
| Company: its radio is lost | Company: it works again | 113 of 299 |
| Company: engineers arrive | Company: the wire is mended | 132 of 210 |
| Company: engineers arrive | Company: a bunker is rebuilt | 59 of 210 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 194 of 210 |
| Company: a bunker is rebuilt | Company: the engineers go back | 42 of 191 |
| Company: the wire is mended | Company: the engineers go back | 74 of 156 |
| Company: sends a Patrol | Company: writes what it saw | 52 of 53 |
| Company: sends a Patrol | Company: raids Soviets who rest | 9 of 53 |
| Company: sends a Patrol | Company: the Patrol is caught | 10 of 53 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 53 of 53 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 9 of 9 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 9 of 9 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 6 of 9 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 22 of 22 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 13 of 22 |
| Company: gets supplies | Platoon: gets new men | 512 of 1912 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 19 of 1912 |
| Company: gets supplies | Company: has enough again | 28 of 1912 |
| Company: gets supplies | Company: runs short later | 6 of 1912 |
| Company: runs short | Company: asks for supplies | 90 of 114 |
| Company: runs short | Company: has enough again | 62 of 114 |
| Platoon: is attacked | Platoon: loses men | 5073 of 9347 |
| Platoon: is attacked | Platoon: loses Morale | 4834 of 9347 |
| Platoon: is attacked | Soviet group: lose men | 4848 of 9347 |
| Platoon: is attacked | Soviet group: lose tanks | 850 of 9347 |
| Platoon: is attacked | Soviet group: lose Morale | 4785 of 9347 |
| Platoon: is attacked | Squad: loses men or Morale | 94 of 9347 |
| Platoon: is attacked | Squad: runs | 21 of 9347 |
| Platoon: is attacked | Platoon: a bunker is lost | 588 of 9347 |
| Platoon: is attacked | Company: a wire is cut | 224 of 9347 |
| Platoon: is attacked | Platoon: its own wire is cut | 20 of 9347 |
| Platoon: is attacked | Platoon: its radio is lost | 19 of 9347 |
| Platoon: is attacked | Platoon: its leader falls | 26 of 9347 |
| Platoon: is attacked | Platoon: the fight ends | 8730 of 9347 |
| Platoon: is attacked | Soviet group: their tanks shell it | 3552 of 9347 |
| Platoon: attacks | Soviet group: lose men or Morale | 462 of 756 |
| Platoon: attacks | Platoon: loses men or Morale | 718 of 756 |
| Platoon: attacks | Platoon: the fight ends | 725 of 756 |
| Platoon: loses men | Platoon: men run | 5025 of 13021 |
| Platoon: loses Morale | Platoon: men run | 9866 of 36089 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 404 of 36089 |
| Platoon: loses men | Company: goes back without an Order | 2015 of 13021 |
| Platoon: loses men | Company: its commander's Trust changes | 1741 of 13021 |
| Platoon: loses men | Company: writes how many | 6529 of 13021 |
| Platoon: loses men | Company: the radio or its man is lost | 2527 of 13021 |
| Platoon: loses men | Branch General: the day ends worse | 3274 of 13021 |
| Platoon: men run | Platoon: fewer are left to fight | 2110 of 2722 |
| Platoon: runs | Platoon: others in the company lose Morale | 447 of 542 |
| Platoon: runs | Platoon: the rest of the company runs | 44 of 542 |
| Platoon: runs | Company: writes about it | 536 of 542 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 495 of 542 |
| Platoon: surrenders | Company: writes about it | 137 of 147 |
| Platoon: surrenders | Platoon: loses its men | 84 of 147 |
| Platoon: beats off an attack | Platoon: gains Morale | 3169 of 3170 |
| Platoon: beats off an attack | Soviet group: retreat | 3018 of 3170 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 98 of 3170 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 25 of 3170 |
| Platoon: beats off an attack | Soviet commander: plans something else | 836 of 3170 |
| Platoon: a fight ends | Company: writes about it | 4171 of 9733 |
| Platoon: loses its position | Platoon: loses Morale | 439 of 1418 |
| Platoon: loses its position | Soviet group: gain Morale | 1385 of 1418 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 71 of 1418 |
| Platoon: loses its position | Platoon: goes back to its post later | 667 of 1418 |
| Platoon: strikes back at once | Platoon: the second fight ends | 278 of 286 |
| Platoon: goes back to its post | Platoon: is attacked there | 229 of 1538 |
| Platoon: loses a bunker | Platoon: the fight ends | 765 of 843 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 122 of 260 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 184 of 260 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 23 of 260 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 44 of 45 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 29 of 45 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 3 of 45 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 36 of 45 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 5 of 105 |
| Platoon: an Order arrives | Platoon: writes back | 94 of 105 |
| Platoon: an Order arrives | Platoon: goes back | 6 of 105 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 1 of 3 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 2 of 3 |
| Platoon: writes a Report | Branch General: reads it | 929 of 978 |
| Platoon: writes a Report | Platoon: the Report is lost | 10 of 978 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 12 of 146 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 1 of 2 |
| Platoon: its leader commands a squad | Squad: does it | 596 of 1601 |
| Platoon: its leader commands a squad | Squad: refuses | 500 of 1601 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 57 of 322 |
| Platoon: the squads trust their leader less | Squad: refuses | 22 of 46 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 54 of 62 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 19 of 51 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 62 of 83 |
| Platoon: its wire is cut | Platoon: it is mended | 68 of 83 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 27 of 31 |
| Platoon: its radio is lost | Platoon: it works again | 7 of 31 |
| Platoon: engineers arrive | Platoon: the wire is mended | 68 of 68 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 68 of 68 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 16 of 39 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 23 of 39 |
| Platoon: new men arrive | Platoon: there are more of them | 18 of 19 |
| Platoon: new men arrive | Squad: gets some of them | 18 of 19 |
| Platoon: goes back | Platoon: writes about it | 15 of 20 |
| Squad: loses men | Platoon: loses them too | 533 of 533 |
| Squad: loses Morale | Platoon: loses Morale too | 1352 of 3373 |
| Squad: loses men or Morale | Squad: runs | 297 of 6196 |
| Squad: loses men or Morale | Platoon: goes back | 10 of 6196 |
| Squad: loses men or Morale | Platoon: writes about it | 135 of 6196 |
| Squad: runs | Platoon: fewer are left to fight | 38 of 39 |
| Squad: an Order arrives | Squad: its leader answers | 7 of 19 |
| Squad: its leader answers | Squad: their Standing changes | 50 of 125 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 626 of 626 |
| Squad: its leader lies | Squad: their Standing falls | 9 of 83 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 58 of 67 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 9 of 67 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 1 of 76 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 43 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 81 |
| Squad: the player lets a job be | Squad: their Standing falls | 2 of 125 |
| Squad: the player lets a job be | Platoon: punishes them | 23 of 125 |
| Squad: the player leaves the squad | Squad: their Standing falls | 10 of 382 |
| Squad: the player leaves the squad | Platoon: punishes them | 37 of 382 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 114 of 124 |
| Soviet commander: makes a plan | Soviet group: move | 79 of 124 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 30 of 124 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 63 of 124 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 180 of 180 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 29 of 428 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 83 of 224 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 73 of 224 |
| Soviet commander: the guns fire | Squad: its leader falls | 1 of 224 |
| Soviet commander: the guns fire | Platoon: its leader falls | 1 of 224 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1564 of 3062 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 428 of 3062 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 114 of 3062 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 2 of 3 |
| Soviet commander: a truck is lost | Soviet group: run short | 8 of 127 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6566 of 6566 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1925 of 6566 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 2584 of 6566 |
| Soviet group: gather | Soviet group: set out to attack | 5555 of 6181 |
| Soviet group: move | Company: writes that it sees them | 3366 of 26417 |
| Soviet group: attack | Platoon: is attacked | 3317 of 6096 |
| Soviet group: attack | Soviet group: take a Strategic Point | 83 of 6096 |
| Soviet group: move | Branch General: a truck is lost | 78 of 26417 |
| Soviet group: attack | Soviet group: hold what they took | 1636 of 6096 |
| Soviet group: move | Platoon: its anti-tank gun fires | 253 of 26417 |
| Soviet group: move | Soviet group: their tanks shell someone | 2314 of 26417 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 1244 of 26417 |
| Soviet group: move | Soviet group: a group joins another | 1246 of 26417 |
| Soviet group: move | Company: meets them on a Patrol | 9 of 26417 |
| Soviet group: move | Squad: loses men or Morale to them | 1506 of 26417 |
| Soviet group: move | Squad: runs | 244 of 26417 |
| Soviet group: hold a place | Platoon: attacks them | 63 of 1724 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 13544 of 32159 |
| Soviet group: lose men or Morale | Soviet group: retreat | 3093 of 32159 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1131 of 4204 |
| Soviet group: retreat | Soviet group: leave | 2829 of 4204 |
| Soviet group: wait | Soviet group: gather again | 3597 of 5376 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 2546 of 26417 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 68 of 124 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 11 of 9347 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 4 of 81 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 4 of 43 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 20 of 26 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 1 of 9347 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 1 of 43 |
| Platoon: someone hits a man of his own side | Platoon: loses men or Morale | 1 of 1 |
| Platoon: is attacked | Squad: its leader tells them to fire | 15 of 9347 |
| Soviet group: move | Squad: its leader tells them to fire | 198 of 26417 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 720 of 720 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 7 of 720 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 112 of 112 |
| Soviet group: surrender | Soviet group: lose their men | 103 of 103 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 1043 of 17476 |
| Soviet group: their tanks shell a platoon | Platoon: a leader falls | 2 of 17476 |
| Soviet group: their tanks shell a platoon | Squad: its leader falls | 2 of 17476 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 10172 of 17476 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 87 of 17476 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 119 of 126 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 51 of 126 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 3 of 126 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 97 of 126 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 36 of 126 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 18 of 45 |
| Soviet group: get supplies | Soviet group: run short later | 17 of 33394 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 11 of 202 |
| Soviet group: attack | Soviet group: go over into the next Sector | 405 of 26417 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 405 of 405 |
| Soviet commander: makes a plan | Soviet group: a group from the next Sector joins in | 10 of 124 |
| Soviet group: come from the next Sector | Soviet group: go for what their new commander wants | 405 of 405 |
| Soviet group: come from the next Sector | Soviet group: use up the food and winter equipment they came with | 69 of 405 |
| Platoon: a fight ends | Soviet group: a group from the next Sector joins in | 9 of 9733 |
| Soviet group: go over into the next Sector | Soviet group: are gone from here | 405 of 405 |
| Platoon: runs or surrenders | Company: goes no further, because it is thrown back | 222 of 689 |
| Branch General: the War begins | Company: those who cover the border go back when it is time to | 19 of 43 |
| Branch General: the War begins | Branch General: its first day ends | 43 of 43 |
| Branch General: the War begins | Platoon: its Morale settles | 43 of 43 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 43 |
| Branch General: the War begins | Company: writes for the first time | 43 of 43 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 43 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 5 of 109 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 7 of 109 |
| Company: writes a Report | Company: writes again when nothing new has happened | 32238 of 51046 |
| Company: goes back | Platoon: those who ran come back to it | 76 of 295 |
| Company: goes back | Platoon: its leader tells the squads | 4 of 295 |
| Platoon: gains Morale | Platoon: goes back to its post | 1542 of 22061 |
| Platoon: loses men | Platoon: the radio or its man is lost | 334 of 13021 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 625 of 9347 |
| Platoon: is attacked | Platoon: men run | 1380 of 9347 |
| Platoon: is attacked | Squad: its leader falls | 19 of 9347 |
| Platoon: is attacked | Platoon: its leader tells the squads | 6 of 9347 |
| Platoon: attacks | Soviet group: their tanks shell it | 301 of 756 |
| Platoon: a fight ends | Platoon: its Morale settles | 3865 of 9733 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3102 of 9733 |
| Platoon: a fight ends | Platoon: is attacked again | 477 of 9733 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 10 of 9733 |
| Platoon: a fight ends | Platoon: goes back to its post | 985 of 9733 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 165 of 9733 |
| Platoon: a fight ends | Soviet commander: calls for shells | 669 of 9733 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 262 of 9733 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 135 of 9733 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 73 of 147 |
| Platoon: another leader takes over | Squad: gets another leader too | 9 of 49 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 3094 of 6196 |
| Platoon: its leader lies | Branch General: punishes them | 24 of 146 |
| Squad: its leader lies | Platoon: punishes them | 16 of 83 |
| Squad: its leader answers an Order | Platoon: punishes them | 8 of 125 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 45 of 1007 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 6 of 124 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6566 of 6566 |
| Soviet group: new ones arrive | Company: writes that it sees them | 70 of 6566 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 29 of 6566 |
| Soviet group: new ones arrive | Platoon: is attacked | 17 of 6566 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 53 of 6566 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 196 of 6566 |
| Soviet group: move | Soviet group: move on | 19728 of 26417 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 245 of 26417 |
| Soviet group: move | Soviet group: their tanks go on alone | 110 of 26417 |
| Soviet group: move | Soviet group: take a Strategic Point | 113 of 26417 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 14 of 26417 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1031 of 26417 |
| Soviet group: move | Platoon: is attacked where they are | 3473 of 26417 |
| Soviet group: move | Platoon: its leader falls | 537 of 26417 |
| Soviet group: move | Squad: its leader falls | 452 of 26417 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 8 of 1560 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 14 of 1007 |
| Company: an Order has brought it here | Company: writes what it sees from there | 985 of 1007 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 1 of 1007 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 235 of 1007 |
| Company: goes back | Company: goes no further, because it is thrown back | 114 of 295 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 768 of 9733 |
| Company: goes back | Platoon: takes a Strategic Point there | 5 of 295 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 3 of 1538 |
| Platoon: goes back to its post | Platoon: attacks | 7 of 1538 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 5 of 1538 |
| Company: goes back | Soviet commander: a truck is lost | 2 of 295 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 4 of 542 |
| Platoon: gets supplies | Platoon: its leader asks for more | 7 of 19 |
| Platoon: attacks | Platoon: men run | 144 of 756 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 70 of 9347 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 380 of 13021 |
| Platoon: loses men | Platoon: goes back | 87 of 13021 |
| Platoon: loses Morale | Platoon: goes back | 83 of 36089 |
| Platoon: is attacked | Platoon: goes back | 14 of 9347 |
| Platoon: attacks | Platoon: goes back | 4 of 756 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 19 of 32159 |
| Soviet group: move | Platoon: attacks them where they are | 142 of 26417 |
| Soviet group: get supplies | Soviet group: have enough again | 23 of 33394 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 2 of 112 |
| Soviet group: move | Platoon: men leave their line when they are too close | 632 of 26417 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 3 of 9733 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 82 of 26417 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 12 of 9733 |
| Branch General: the War begins | Company: reaches its first place | 8 of 43 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 3 of 6566 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 8 of 43 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 14 of 6566 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 3 of 4673 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 2 of 112 |
| Soviet group: run short | Soviet group: have enough again | 48 of 202 |
| Soviet group: tanks go on alone | Soviet group: they move | 88 of 112 |
| Soviet group: move | Soviet group: their tanks break down | 87 of 26417 |
| Soviet group: their tanks break down | Soviet group: lose tanks | 95 of 95 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 106 of 112 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 10 of 112 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 28 of 112 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 3 of 112 |
| Soviet group: tanks go on alone | Squad: its leader falls | 3 of 112 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 63 of 112 |
